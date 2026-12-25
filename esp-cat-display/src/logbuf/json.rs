use core::fmt::{self, Write};

use super::Entry;

pub const OTLP_HEAD: &str = concat!(
    "{\"resourceLogs\":[{\"resource\":{\"attributes\":[{\"key\":\"service.name\",\"value\":{\"stringValue\":\"esp-cat\"}},{\"key\":\"host.name\",\"value\":{\"stringValue\":\"esp32s3\"}}]},\"scopeLogs\":[{\"scope\":{\"name\":\"esp-cat\",\"version\":\"",
    env!("CARGO_PKG_VERSION"),
    "\"},\"logRecords\":["
);
pub const OTLP_TAIL: &str = "]}]}]}\n";

fn write_json_str(out: &mut impl Write, text: &str) -> fmt::Result {
    for ch in text.chars() {
        match ch {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\n' => out.write_str("\\n")?,
            '\r' => out.write_str("\\r")?,
            '\t' => out.write_str("\\t")?,
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32)?,
            c => out.write_char(c)?,
        }
    }
    Ok(())
}

pub fn write_record(entry: &Entry, out: &mut impl Write) -> fmt::Result {
    out.write_char('{')?;
    if entry.wall_ms != 0 {
        let ns = (entry.wall_ms as u128) * 1_000_000;
        write!(
            out,
            "\"timeUnixNano\":\"{ns}\",\"observedTimeUnixNano\":\"{ns}\","
        )?;
    }
    write!(
        out,
        "\"severityNumber\":{},\"severityText\":\"{}\",\"body\":{{\"stringValue\":\"",
        entry.level.severity_number(),
        entry.level.name()
    )?;
    write_json_str(out, entry.message())?;
    write!(
        out,
        "\"}},\"attributes\":[{{\"key\":\"uptime_ms\",\"value\":{{\"intValue\":\"{}\"}}}},{{\"key\":\"seq\",\"value\":{{\"intValue\":\"{}\"}}}}]}}",
        entry.uptime_ms, entry.seq
    )
}

pub struct Buf<const N: usize> {
    len: usize,
    data: [u8; N],
}
impl<const N: usize> Default for Buf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Buf<N> {
    pub const fn new() -> Self {
        Self {
            len: 0,
            data: [0; N],
        }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }
    pub fn try_push_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        if N - self.len < bytes.len() {
            return Err(fmt::Error);
        }
        self.data[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }

    pub fn overflow() -> Self {
        const ERROR: &[u8] = br#"{"error":"response_too_large"}"#;
        const { assert!(N >= ERROR.len()) };
        let mut buf = Self::new();
        buf.data[..ERROR.len()].copy_from_slice(ERROR);
        buf.len = ERROR.len();
        buf
    }
}
impl<const N: usize> Write for Buf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.try_push_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logbuf::ring::format_msg;
    use crate::logbuf::{Level, MSG_LEN};

    fn entry_from(text: &str) -> Entry {
        let mut msg = [0u8; MSG_LEN];
        let len = format_msg(&mut msg, format_args!("{}", text));
        Entry {
            seq: 7,
            uptime_ms: 1234,
            wall_ms: 1_700_000_000_000,
            level: Level::Info,
            len,
            msg,
        }
    }

    fn valid_json(s: &str) -> bool {
        let mut stack = Vec::new();
        let mut in_str = false;
        let mut escape = false;
        for ch in s.chars() {
            if in_str {
                if escape {
                    escape = false;
                } else if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    in_str = false;
                } else if (ch as u32) < 0x20 {
                    return false;
                }
                continue;
            }
            match ch {
                '"' => in_str = true,
                '{' | '[' => stack.push(ch),
                '}' => {
                    if stack.pop() != Some('{') {
                        return false;
                    }
                }
                ']' if stack.pop() != Some('[') => {
                    return false;
                }
                _ => {}
            }
        }
        !in_str && stack.is_empty()
    }

    fn repeated(unit: &str, n: usize) -> String {
        let mut s = String::new();
        for _ in 0..n {
            s.push_str(unit);
        }
        s
    }

    #[test]
    fn json_escaping_handles_quotes_controls_and_unicode() {
        let entry = entry_from("q\"b\\n\n\t\r\u{0001}é");
        let mut out = String::new();
        write_record(&entry, &mut out).unwrap();
        assert!(out.contains(r#"q\"b\\n\n\t\r\u0001é"#), "{out}");
        assert!(valid_json(&out));
    }

    #[test]
    fn worst_case_record_and_comma_fit_buf_768() {
        let entry = Entry {
            seq: u32::MAX,
            uptime_ms: u64::MAX,
            wall_ms: u64::MAX,
            level: Level::Error,
            len: MSG_LEN as u8,
            msg: [1u8; MSG_LEN],
        };
        const { assert!(MSG_LEN * 6 + 294 <= 768) };

        let mut out = Buf::<768>::new();
        out.try_push_str(",").unwrap();
        write_record(&entry, &mut out).unwrap();
        let record = core::str::from_utf8(out.as_bytes()).unwrap().to_string();
        assert!(record.contains(&repeated("\\u0001", MSG_LEN)));

        let mut head_buf = Buf::<768>::new();
        head_buf.write_str(OTLP_HEAD).unwrap();
        let mut tail_buf = Buf::<768>::new();
        tail_buf.write_str(OTLP_TAIL).unwrap();

        let full = format!(
            "{}{}{}",
            core::str::from_utf8(head_buf.as_bytes()).unwrap(),
            record,
            core::str::from_utf8(tail_buf.as_bytes()).unwrap()
        );
        assert!(valid_json(&full), "invalid envelope JSON");
        assert!(full.contains("\"severityText\":\"ERROR\""));
        assert!(full.contains("\"timeUnixNano\":\"18446744073709551615000000\""));
    }

    #[test]
    fn buf_write_str_errors_without_partial_write() {
        let mut buf = Buf::<8>::new();
        buf.write_str("12345678").unwrap();
        assert_eq!(buf.as_bytes(), b"12345678");
        buf.clear();
        assert!(buf.write_str("123456789").is_err());
        assert_eq!(buf.as_bytes(), b"");

        assert!(buf.write_str("1234567é").is_err());
        assert_eq!(buf.as_bytes(), b"");

        buf.try_push_str("12345678").unwrap();
        assert!(buf.try_push_str("x").is_err());
        assert_eq!(buf.as_bytes(), b"12345678");
    }
}
