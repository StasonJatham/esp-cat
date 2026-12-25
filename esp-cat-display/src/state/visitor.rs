pub const FRAME_BYTES: usize = Format::Replay.bytes();
pub const MAX_PACKET: usize = FRAME_BYTES + 128;
pub const TCP_RX_BYTES: usize = 6 * 1460;
pub const QUEUE_BYTES: usize = 52 * 1024 + 2 * 1460 - TCP_RX_BYTES;
const _: () = assert!(MAX_PACKET + 2 <= QUEUE_BYTES);
pub const TOKEN_BYTES: usize = 64;
pub const STALE_MS: u64 = 2_500;

pub fn visitor_length(head: &str) -> Option<usize> {
    let mut lines = head.lines();
    let max = match lines.next()? {
        "POST /v2/visitor HTTP/1.1" => TOKEN_BYTES,
        "POST /v2/watch HTTP/1.1" | "POST /v2/bell HTTP/1.1" | "POST /v2/bell/quiet HTTP/1.1" => 0,
        _ => return None,
    };
    let mut size = None;
    for line in lines.take_while(|line| !line.is_empty()) {
        let (key, value) = line.split_once(':')?;
        if key.trim() != key || key.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
        if key.eq_ignore_ascii_case("content-length") {
            if size.is_some() || !value.trim().bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            size = Some(value.trim().parse::<usize>().ok()?);
        }
    }
    size.filter(|&n| n == 0 || n == max)
}

pub fn valid_token(token: &[u8]) -> bool {
    token.len() == TOKEN_BYTES && token.iter().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Format {
    Original,
    Compact,
    Replay,
    DeltaLive,
    DeltaReplay,
}

impl Format {
    pub const fn dimensions(self) -> (usize, usize) {
        match self {
            Self::Original => (240, 216),
            Self::Compact | Self::DeltaLive => (160, 144),
            Self::Replay | Self::DeltaReplay => (192, 128),
        }
    }

    pub fn buffered_at_eof(self, pending: &[u8]) -> bool {
        match self {
            Self::DeltaLive | Self::DeltaReplay => queued_frames(pending) > 0,
            _ => pending.len() >= self.bytes(),
        }
    }

    pub const fn bytes(self) -> usize {
        let (w, h) = self.dimensions();
        w * h * 9 / 8
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Stream(usize, Format),
    Denied,
    Invalid,
}

pub fn response(bytes: &[u8]) -> Option<Reply> {
    let end = bytes.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let Ok(header) = core::str::from_utf8(&bytes[..end]) else {
        return Some(Reply::Invalid);
    };
    let mut lines = header.lines();
    let mut status = lines.next()?.split_ascii_whitespace();
    if !matches!(status.next(), Some("HTTP/1.0" | "HTTP/1.1")) {
        return Some(Reply::Invalid);
    }
    match status.next() {
        Some("401" | "403" | "410") => return Some(Reply::Denied),
        Some("200") => {}
        _ => return Some(Reply::Invalid),
    }
    let mut raw = false;
    let mut format = None;
    for line in lines.take_while(|line| !line.is_empty()) {
        let Some((name, value)) = line.split_once(':') else {
            return Some(Reply::Invalid);
        };
        if name.trim().eq_ignore_ascii_case("content-type") {
            if raw
                || !value
                    .trim()
                    .eq_ignore_ascii_case("application/octet-stream")
            {
                return Some(Reply::Invalid);
            }
            raw = true;
        }
        if name.eq_ignore_ascii_case("x-esp-cat-video") {
            format = match (format, value.trim()) {
                (None, "delta-live") => Some(Format::DeltaLive),
                (None, "delta-replay") => Some(Format::DeltaReplay),
                (None, "compact") => Some(Format::Compact),
                (None, "replay") => Some(Format::Replay),
                _ => return Some(Reply::Invalid),
            };
        }
        if ["transfer-encoding", "content-encoding", "content-length"]
            .iter()
            .any(|key| name.trim().eq_ignore_ascii_case(key))
        {
            return Some(Reply::Invalid);
        }
    }
    Some(if raw {
        Reply::Stream(end, format.unwrap_or(Format::Original))
    } else {
        Reply::Invalid
    })
}

pub fn inflate_block(data: &[u8], output: &mut [u8]) -> bool {
    use miniz_oxide::inflate::{
        TINFLStatus,
        core::{
            DecompressorOxide, decompress,
            inflate_flags::{
                TINFL_FLAG_PARSE_ZLIB_HEADER, TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
            },
        },
    };
    let (status, read, written) = decompress(
        &mut DecompressorOxide::new(),
        data,
        output,
        0,
        TINFL_FLAG_PARSE_ZLIB_HEADER | TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    );
    status == TINFLStatus::Done && read == data.len() && written == output.len()
}

pub fn queued_frames(mut pending: &[u8]) -> usize {
    let mut ready = 0;
    while pending.len() >= 2 && ready < 14 {
        let size = usize::from(u16::from_be_bytes([pending[0], pending[1]]));
        if size == 0 || size > MAX_PACKET || pending.len() < size + 2 {
            break;
        }
        pending = &pending[size + 2..];
        ready += 1;
    }
    ready
}

pub fn replay_interval(ready: usize) -> u64 {
    match ready {
        0..=2 => 230,
        3..=6 => 210,
        7..=10 => 190,
        11..=12 => 176,
        13 => 167,
        _ => 160,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_reserve_bridges_a_two_second_delivery_gap() {
        let reserve_ms: u64 = (0..10).map(replay_interval).sum();
        assert!(reserve_ms >= 2000);
        for n in 0..14 {
            let interval = replay_interval(n);
            assert!((160..=230).contains(&interval));
            assert!(interval >= replay_interval(n + 1));
        }
        assert!(replay_interval(14) <= 167);
    }

    #[test]
    fn eof_drains_complete_packets_only() {
        let pending = [0, 2, 1, 2, 0, 1, 3, 0, 2, 4];
        for format in [Format::DeltaReplay, Format::DeltaLive] {
            assert!(format.buffered_at_eof(&pending));
            assert!(format.buffered_at_eof(&pending[4..]));
            assert!(!format.buffered_at_eof(&pending[7..]));
            assert!(!format.buffered_at_eof(&[]));
        }
        static REPLAY: [u8; FRAME_BYTES] = [0; FRAME_BYTES];
        assert!(Format::Replay.buffered_at_eof(&REPLAY));
        assert!(!Format::Replay.buffered_at_eof(&REPLAY[1..]));
    }

    #[test]
    fn pacing_counts_only_complete_frames() {
        assert_eq!(queued_frames(&[0, 2, 1]), 0);
        assert_eq!(queued_frames(&[0, 0]), 0);
        assert_eq!(queued_frames(&vec![255; 65_537]), 0);
        for (n, interval) in [
            (1, 230),
            (3, 210),
            (7, 190),
            (12, 176),
            (13, 167),
            (18, 160),
        ] {
            let ready = queued_frames(&[0, 1, 1].repeat(n));
            assert_eq!(ready, n.min(14));
            assert_eq!(replay_interval(ready), interval);
        }
    }

    #[test]
    fn token_has_no_header_delimiters() {
        assert!(valid_token(&[b'a'; 64]));
        for invalid in [b'F', b'g', b' ', b'\r', b'\n'] {
            let mut value = [b'1'; 64];
            value[32] = invalid;
            assert!(!valid_token(&value));
        }
        assert!(!valid_token(&[b'0'; 63]));
    }

    #[test]
    fn split_headers_do_not_consume_first_frame_bytes() {
        let head = b"HTTP/1.0 200 OK\r\nContent-Type: application/octet-stream\r\n\r\n";
        for i in 0..head.len() {
            assert_eq!(response(&head[..i]), None);
        }
        assert_eq!(
            response(&[head.as_slice(), &[255, 0, 1]].concat()),
            Some(Reply::Stream(head.len(), Format::Original))
        );
        for (tag, format, size) in [
            ("compact", Format::Compact, 25920),
            ("replay", Format::Replay, 27648),
        ] {
            let video = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: application/octet-stream\r\nX-ESP-Cat-Video: {tag}\r\n\r\n"
            );
            assert_eq!(
                response(video.as_bytes()),
                Some(Reply::Stream(video.len(), format))
            );
            assert_eq!(format.bytes(), size);
            assert!(size <= FRAME_BYTES);
        }
        for field in [
            "X-ESP-Cat-Video: unsupported",
            "X-ESP-Cat-Video: replay\r\nX-ESP-Cat-Video: compact",
            "Transfer-Encoding: chunked",
            "Content-Encoding: gzip",
            "Content-Length: 1",
            "Content-Type: text/html",
        ] {
            let bad = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: application/octet-stream\r\n{field}\r\n\r\n"
            );
            assert_eq!(response(bad.as_bytes()), Some(Reply::Invalid));
        }
        assert_eq!(
            response(b"HTTP/1.1 403 Forbidden\r\n\r\n"),
            Some(Reply::Denied)
        );
        assert_eq!(
            response(b"HTTP/1.1 302 Found\r\n\r\n"),
            Some(Reply::Invalid)
        );
    }

    #[test]
    fn only_a_complete_token_or_explicit_stop_is_admitted() {
        for path in ["/v2/bell", "/v2/bell/quiet"] {
            let parse = |size| {
                visitor_length(&format!(
                    "POST {path} HTTP/1.1\r\nContent-Length: {size}\r\n\r\n"
                ))
            };
            assert_eq!(parse(0), Some(0));
            assert_eq!(parse(64), None);
        }
        assert_eq!(
            visitor_length("POST /v2/watch HTTP/1.1\r\nContent-Length: 0\r\n\r\n"),
            Some(0)
        );
        assert_eq!(
            visitor_length("POST /v2/watch HTTP/1.1\r\nContent-Length: 64\r\n\r\n"),
            None
        );
        let parse =
            |headers| visitor_length(&format!("POST /v2/visitor HTTP/1.1\r\n{headers}\r\n\r\n"));
        assert_eq!(parse("Content-Length: 64"), Some(TOKEN_BYTES));
        assert_eq!(parse("content-length: 0"), Some(0));
        for bad in [
            "",
            "Content-Length: +0",
            "Content-Length: 63",
            "Content-Length: 65",
            "Content-Length: 0\r\nContent-Length: 0",
            "Transfer-Encoding: chunked\r\nContent-Length: 0",
        ] {
            assert_eq!(parse(bad), None);
        }
        assert_eq!(
            visitor_length("GET /v2/visitor HTTP/1.1\r\nContent-Length: 0\r\n\r\n"),
            None
        );
    }
}
