use crate::net::{HA, HA_PORT, tcp_send};
use embassy_futures::select::{Either, select};
use embassy_net::{Ipv4Address, Stack};
use embassy_time::{Duration, Instant, Timer, with_timeout};
use esp_cat::state::visitor::{self, FRAME_BYTES, Format, Reply, STALE_MS, TOKEN_BYTES};
use esp_cat::{info, warn};
use esp_println::println;

use embassy_net::tcp::TcpSocket;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex, signal::Signal};

pub static CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
pub static SLOT: Mutex<CriticalSectionRawMutex, Slot> = Mutex::new(Slot {
    pending: false,
    format: Format::Original,
    pixels: [0; FRAME_BYTES],
    until: 0,
    watch_until: 0,
    quiet_until: 0,
    bell_until: 0,
});

pub struct Slot {
    pub pending: bool,
    pub format: Format,
    pub pixels: [u8; FRAME_BYTES],
    pub until: u64,
    pub watch_until: u64,
    pub quiet_until: u64,
    pub bell_until: u64,
}

pub async fn watch(path: &str) {
    let mut slot = SLOT.lock().await;
    let now = Instant::now().as_millis();
    if path == "/v2/bell/quiet" {
        slot.quiet_until = now + esp_cat::screen::Bell::DURATION;
    } else {
        slot.watch_until = now + 10_000;
        if path == "/v2/bell" {
            slot.bell_until = slot.watch_until;
        }
    }
    drop(slot);
    CHANGED.signal(());
}

type Token = [u8; TOKEN_BYTES];
static COMMAND: Signal<CriticalSectionRawMutex, Option<Token>> = Signal::new();
pub static PRESENTED: Signal<CriticalSectionRawMutex, ()> = Signal::new();

pub fn stop() {
    COMMAND.signal(None);
}

pub async fn command(sock: &mut TcpSocket<'_>, prefix: &[u8], len: usize) -> bool {
    if prefix.len() > len {
        return false;
    }
    if len == 0 {
        stop();
        return true;
    }
    if len != TOKEN_BYTES {
        return false;
    }
    let mut token = [0; TOKEN_BYTES];
    token[..prefix.len()].copy_from_slice(prefix);
    if !read_exact(sock, &mut token[prefix.len()..]).await || !visitor::valid_token(&token) {
        return false;
    }
    COMMAND.signal(Some(token));
    true
}

async fn read_exact(sock: &mut TcpSocket<'_>, mut rest: &mut [u8]) -> bool {
    while !rest.is_empty() {
        match sock.read(rest).await {
            Ok(n) if n > 0 => rest = &mut rest[n..],
            _ => return false,
        }
    }
    true
}

async fn open(sock: &mut TcpSocket<'_>, token: &Token, head: &mut [u8]) -> Reply {
    let host = Ipv4Address::new(HA[0], HA[1], HA[2], HA[3]);
    if sock.connect((host, HA_PORT)).await.is_err() {
        return Reply::Invalid;
    }
    for part in [
        b"GET /api/esp_cat/visitor HTTP/1.0\r\nAuthorization: Bearer ".as_slice(),
        token.as_slice(),
        b"\r\nX-ESP-Cat-Delta: 1\r\nX-ESP-Cat-Video: 2\r\nConnection: close\r\n\r\n".as_slice(),
    ] {
        if !tcp_send(sock, part).await {
            return Reply::Invalid;
        }
    }
    let mut used = 0;
    while used < head.len() {
        let Ok(n) = sock.read(&mut head[used..]).await else {
            return Reply::Invalid;
        };
        if n == 0 {
            return Reply::Invalid;
        }
        used += n;
        if let Some(reply) = visitor::response(&head[..used]) {
            if let Reply::Stream(start, format) = reply {
                head.copy_within(start..used, 0);
                return Reply::Stream(used - start, format);
            }
            return reply;
        }
    }
    Reply::Invalid
}

struct JitterBuffer(allocator_api2::vec::Vec<u8, esp_alloc::ExternalMemory>);

impl Drop for JitterBuffer {
    fn drop(&mut self) {
        self.0.fill(0);
    }
}

struct Queue<'a> {
    start: usize,
    buf: &'a mut [u8],
    used: usize,
}

impl Queue<'_> {
    fn pending(&self) -> &[u8] {
        &self.buf[self.start..self.used]
    }

    fn compact(&mut self) {
        self.buf.copy_within(self.start..self.used, 0);
        self.used -= self.start;
        self.start = 0;
    }

    async fn fill(&mut self, sock: &mut TcpSocket<'_>, deadline: Instant, format: Format) -> bool {
        if self.buf.len() - self.used < 1460 && self.start > 0 {
            self.compact();
        }
        while self.used < self.buf.len() && Instant::now() < deadline {
            let wait = deadline.saturating_duration_since(Instant::now());
            match with_timeout(wait, sock.read(&mut self.buf[self.used..])).await {
                Ok(Ok(0)) => return format.buffered_at_eof(self.pending()),
                Ok(Ok(n)) => self.used += n,
                Err(_) => break,
                _ => return false,
            }
        }
        true
    }

    async fn ensure(&mut self, sock: &mut TcpSocket<'_>, n: usize) -> bool {
        if self.start + n > self.buf.len() {
            self.compact();
        }
        let n = self.start + n;
        if self.used < n {
            if !read_exact(sock, &mut self.buf[self.used..n]).await {
                return false;
            }
            self.used = n;
        }
        true
    }
}

async fn frame(
    sock: &mut TcpSocket<'_>,
    queue: &mut Queue<'_>,
    format: Format,
    incoming: &mut [u8; FRAME_BYTES],
    first: bool,
    earliest: Instant,
) -> Option<()> {
    let delta = matches!(format, Format::DeltaLive | Format::DeltaReplay);
    let dst = &mut incoming[..format.bytes()];
    if !queue.fill(sock, earliest, format).await {
        return None;
    }
    let bytes = if delta {
        if !queue.ensure(sock, 2).await {
            return None;
        }
        let n = usize::from(u16::from_be_bytes([queue.pending()[0], queue.pending()[1]]));
        if n == 0
            || n > visitor::MAX_PACKET
            || !queue.ensure(sock, n + 2).await
            || !visitor::inflate_block(&queue.pending()[2..n + 2], dst)
        {
            return None;
        }
        n + 2
    } else {
        if !queue.ensure(sock, dst.len()).await {
            return None;
        }
        dst.copy_from_slice(&queue.pending()[..dst.len()]);
        dst.len()
    };
    queue.start += bytes;
    Timer::at(earliest).await;
    let mut slot = SLOT.lock().await;
    let pixels = &mut slot.pixels[..dst.len()];
    if delta && !first {
        for (prev, diff) in pixels.iter_mut().zip(dst.iter()) {
            *prev ^= *diff;
        }
    } else {
        pixels.copy_from_slice(dst);
    }
    slot.pending = true;
    slot.format = format;
    slot.until = Instant::now().as_millis() + STALE_MS;
    PRESENTED.reset();
    CHANGED.signal(());
    Some(())
}

async fn clear() {
    let mut slot = SLOT.lock().await;
    slot.pixels.fill(0);
    slot.until = 0;
    CHANGED.signal(());
}

async fn session(
    stack: Stack<'static>,
    token: &Token,
    incoming: &mut [u8; FRAME_BYTES],
    compressed: &mut [u8],
) {
    let mut rx = [0; visitor::TCP_RX_BYTES];
    let mut tx = [0; 512];
    let mut head = [0; 1024];
    let mut failures = 0;
    while failures < 5 {
        let mut sock = TcpSocket::new(stack, &mut rx, &mut tx);
        sock.set_nagle_enabled(false);
        let reply = with_timeout(Duration::from_secs(8), open(&mut sock, token, &mut head)).await;
        match reply {
            Ok(Reply::Denied) => {
                warn!("Visitor denied");
                return;
            }
            Ok(Reply::Stream(n, format)) => {
                if format.bytes() > FRAME_BYTES {
                    warn!("Visitor requires HA plugin 2.4");
                    return;
                }
                let mut external =
                    JitterBuffer(allocator_api2::vec::Vec::new_in(esp_alloc::ExternalMemory));
                let buf = if format == Format::DeltaReplay
                    && external.0.try_reserve_exact(128 * 1024).is_ok()
                {
                    external.0.resize(128 * 1024, 0);
                    &mut external.0[..]
                } else {
                    &mut compressed[..]
                };
                info!("Video receive bytes {}", buf.len());
                buf[..n].copy_from_slice(&head[..n]);
                let mut queue = Queue {
                    start: 0,
                    buf,
                    used: n,
                };
                let mut count = 0u32;
                let mut last = None;
                let mut worst = 0;
                let mut shown = 0u32;
                let started = Instant::now();
                let mut earliest = started
                    + Duration::from_millis(if format == Format::DeltaReplay {
                        2100
                    } else {
                        0
                    });
                loop {
                    let timeout = if count == 0 { 8000 } else { 5000 };
                    let Ok(Some(())) = with_timeout(
                        Duration::from_millis(timeout),
                        frame(
                            &mut sock,
                            &mut queue,
                            format,
                            incoming,
                            count == 0,
                            earliest,
                        ),
                    )
                    .await
                    else {
                        break;
                    };
                    let interval = match format {
                        Format::DeltaReplay => {
                            visitor::replay_interval(visitor::queued_frames(queue.pending()))
                        }
                        Format::DeltaLive => 246,
                        Format::Replay => 320,
                        _ => 465,
                    };
                    let now = Instant::now();
                    earliest = if format == Format::DeltaReplay {
                        (earliest + Duration::from_millis(interval))
                            .max(now + Duration::from_millis(155))
                    } else {
                        now + Duration::from_millis(interval)
                    };
                    count = count.saturating_add(1);
                    failures = 0;

                    if with_timeout(Duration::from_millis(400), PRESENTED.wait())
                        .await
                        .is_ok()
                    {
                        shown += 1;
                        let elapsed = started.elapsed().as_millis();
                        if let Some(previous) = last.replace(elapsed) {
                            worst = worst.max(elapsed.saturating_sub(previous));
                        }
                        if shown == 1 || shown.is_multiple_of(30) {
                            info!(
                                "Visitor LCD {:?} {} ms {} gap {} queued {}",
                                format,
                                shown,
                                elapsed,
                                worst,
                                queue.pending().len()
                            );
                        }
                        if shown == 1 || shown.is_multiple_of(5) {
                            println!(
                                "Visitor LCD {:?} {} ms {} gap {} queued {}",
                                format,
                                shown,
                                elapsed,
                                worst,
                                queue.pending().len()
                            );
                        }
                    }
                }
                info!("Visitor received {} shown {}", count, shown);
            }
            _ => warn!("Visitor unavailable"),
        }
        sock.abort();
        failures += 1;
        Timer::after_millis(500 * failures).await;
    }
}

#[embassy_executor::task]
pub async fn pull(stack: Stack<'static>) {
    static INPUT: static_cell::ConstStaticCell<[u8; FRAME_BYTES]> =
        static_cell::ConstStaticCell::new([0; FRAME_BYTES]);
    static PACKET: static_cell::ConstStaticCell<[u8; visitor::QUEUE_BYTES]> =
        static_cell::ConstStaticCell::new([0; visitor::QUEUE_BYTES]);
    let compressed = PACKET.take();
    let incoming = INPUT.take();
    let mut next = None;
    loop {
        let Some(token) = next else {
            next = COMMAND.wait().await;
            continue;
        };
        next = match select(COMMAND.wait(), session(stack, &token, incoming, compressed)).await {
            Either::First(command) => command,
            Either::Second(()) => None,
        };
        compressed.fill(0);
        incoming.fill(0);
        clear().await;
    }
}
