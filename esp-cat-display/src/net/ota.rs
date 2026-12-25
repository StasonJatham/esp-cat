use core::{
    fmt::Write,
    sync::atomic::{AtomicU8, Ordering},
};
use embassy_net::tcp::TcpSocket;
use embassy_time::{Duration, Instant, with_timeout};
use esp_cat::{
    logbuf::Buf,
    ota::{BLOCK, Failure, HEADER, Image, MAX_LENGTH, VERSION, key_id},
};
use sha2::{Digest, Sha256};
mod boot;
use super::{Request, body, send_json_body};
pub(crate) use boot::Device;
use esp_cat::ota::{Progress, Throughput};

type Keys = (&'static [u8; 32], &'static [u8; 32]);
include!(concat!(env!("OUT_DIR"), "/ota.rs"));
static DISPLAY: AtomicU8 = AtomicU8::new(0);

pub(crate) static PROGRESS: super::Mutex<super::CriticalSectionRawMutex, Option<Progress>> =
    super::Mutex::new(None);

fn progress(value: Option<Progress>) {
    if PROGRESS.lock(|p| core::mem::replace(p, value)) != value {
        crate::visitor::CHANGED.signal(());
    }
}

pub(crate) fn displayed(online: bool, meeting: bool) {
    DISPLAY.store(
        if !online {
            0
        } else if meeting {
            2
        } else {
            1
        },
        Ordering::Relaxed,
    );
}

pub(super) fn request(method: &str, head: &str, start: usize, end: usize) -> Request {
    if method == "GET" {
        return Request::Ota(None);
    }
    let mut types = head
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(k, _)| k.eq_ignore_ascii_case("content-type"));
    if method == "POST"
        && types
            .next()
            .is_some_and(|(_, v)| v.trim().eq_ignore_ascii_case("application/octet-stream"))
        && types.next().is_none()
        && let Some(n) = body::content_length(head, false)
        && (HEADER..=MAX_LENGTH).contains(&n)
        && end - start <= n
    {
        return Request::Ota(Some((start, end, n)));
    }
    Request::BadRequest
}

fn ready(device: &Option<Device>) -> bool {
    device.as_ref().is_some_and(|d| !d.trial) && DISPLAY.load(Ordering::Relaxed) == 1
}

pub(super) fn confirm(device: &mut Option<Device>) {
    if DISPLAY.load(Ordering::Relaxed) != 0
        && Instant::now().as_secs() >= 10
        && let Some(d) = device
        && d.trial
    {
        d.confirm();
        progress(None);
    }
}

async fn take(sock: &mut TcpSocket<'_>, prefix: &mut &[u8], dst: &mut [u8]) -> Result<(), Failure> {
    let n = prefix.len().min(dst.len());
    dst[..n].copy_from_slice(&prefix[..n]);
    *prefix = &prefix[n..];
    let mut at = n;
    while at < dst.len() {
        let Ok(Ok(n)) = with_timeout(Duration::from_secs(8), sock.read(&mut dst[at..])).await
        else {
            return Err(Failure::Invalid);
        };
        if n == 0 {
            return Err(Failure::Invalid);
        }
        at += n;
    }
    Ok(())
}

async fn install(
    sock: &mut TcpSocket<'_>,
    mut prefix: &[u8],
    length: usize,
    device: &mut Device,
) -> Result<(), Failure> {
    let (secret, public) = KEYS.ok_or(Failure::Conflict)?;
    let mut header = [0; HEADER];
    take(sock, &mut prefix, &mut header).await?;
    let image = Image::parse(&header, length, public)?;
    let mut hash = Sha256::new();
    let started = Instant::now();
    let mut meter = Throughput::default();
    progress(Some(meter.sample(0, 0, image.length())));
    for offset in (0..image.length()).step_by(BLOCK) {
        let n = (image.length() - offset).min(BLOCK);
        let mut tag = [0; 16];
        take(sock, &mut prefix, &mut device.buffer[..n]).await?;
        take(sock, &mut prefix, &mut tag).await?;
        image.open(secret, offset, &mut device.buffer[..n], &tag)?;
        device.write(offset as u32, n)?;
        hash.update(&device.buffer[..n]);
        progress(Some(meter.sample(
            started.elapsed().as_millis(),
            offset + n,
            image.length(),
        )));
        embassy_futures::yield_now().await;
    }
    image.verify(hash)?;
    device.activate()
}

pub(super) async fn serve(
    sock: &mut TcpSocket<'_>,
    device: &mut Option<Device>,
    buf: &[u8],
    upload: Option<(usize, usize, usize)>,
) {
    let available = ready(device);
    let Some((start, end, n)) = upload else {
        let confirmed = device.as_ref().is_some_and(|d| !d.trial);
        let mut out = Buf::<144>::new();
        let _ = write!(
            out,
            r#"{{"version":"{VERSION}","ready":{available},"confirmed":{confirmed},"key_id":""#
        );
        if let Some((_, public)) = KEYS {
            for b in key_id(public) {
                let _ = write!(out, "{b:02x}");
            }
        }
        let _ = write!(out, "\"}}");
        send_json_body(sock, 200, out.as_bytes()).await;
        return;
    };
    let result = if available && let Some(d) = device {
        let result = with_timeout(
            Duration::from_secs(170),
            install(sock, &buf[start..end], n, d),
        )
        .await
        .unwrap_or(Err(Failure::Invalid));
        body::clear(d.buffer);
        progress(result.is_ok().then_some(Progress::REBOOT));
        result
    } else {
        Err(Failure::Conflict)
    };
    let code = match result {
        Ok(()) => 200,
        Err(Failure::Invalid) => 400,
        Err(Failure::Conflict) => 409,
        Err(Failure::Flash) => 500,
    };
    esp_cat::info!("OTA upload {}", code);
    send_json_body(
        sock,
        code,
        if code == 200 {
            br#"{"accepted":true}"#
        } else {
            br#"{"accepted":false}"#
        },
    )
    .await;
    if code == 200 {
        esp_hal::system::software_reset()
    }
}
