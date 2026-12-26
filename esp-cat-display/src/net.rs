use core::cell::RefCell;
use core::fmt::Write;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use embassy_futures::select::{Either, select};
use embassy_net::Runner;
use embassy_sync::{
    blocking_mutex::{Mutex, raw::CriticalSectionRawMutex},
    signal::Signal,
};
use embassy_time::{Duration, Instant, with_timeout};
use esp_cat::animation::{self, V2Outcome, V2Reason, V2Request, V2State};
use esp_cat::logbuf::Buf;
use esp_cat::notice::{Presentation, Status};
use esp_cat::pet::Reaction;
use esp_cat::state::Data;
use esp_cat::{debug, info, logbuf, state, warn};
use esp_println::println;
use esp_radio::wifi::Interface;
mod body;
pub(crate) mod ota;
pub(crate) mod wifi;

include!(concat!(env!("OUT_DIR"), "/network.rs"));
const PANEL_KEY: state::PanelKey = state::PanelKey(*include_bytes!(env!("ESP_CAT_KEY_DIGEST")));

pub(crate) static PRESENTATION: Mutex<CriticalSectionRawMutex, RefCell<Presentation>> =
    Mutex::new(RefCell::new(Presentation::new()));
pub(crate) static UPDATES: Signal<CriticalSectionRawMutex, Data> = Signal::new();
pub(crate) static REACTIONS: Signal<CriticalSectionRawMutex, Reaction> = Signal::new();

#[derive(Clone, Copy)]
pub(crate) struct V2Ack {
    pub id: u32,
    pub outcome: V2Outcome,
}

pub(crate) static V2_REQUESTS: Signal<CriticalSectionRawMutex, V2Request> = Signal::new();
static V2_ACK: Signal<CriticalSectionRawMutex, V2Ack> = Signal::new();
pub(crate) static PAGE_TURNS: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
pub(crate) static TAPS: AtomicU32 = AtomicU32::new(0);
pub(crate) static MEALS: AtomicU32 = AtomicU32::new(0);
pub(crate) static NAPS: AtomicU32 = AtomicU32::new(0);
static V2_NEXT_ID: AtomicU32 = AtomicU32::new(1);

pub(crate) fn ack_v2(ack: V2Ack) {
    V2_ACK.signal(ack);
}

enum Request {
    Ota(Option<(usize, usize, usize)>),
    Documentation(bool),
    NoContent,
    Notification(Status),
    State(Data, bool),
    StateInvalid,
    React(Reaction),
    Caps,
    V2State(V2State),
    V2Reject(V2Reason),
    Logs(logbuf::Level),
    #[cfg(feature = "debug-api")]
    Debug(esp_cat::debug::Section),
    #[cfg(not(feature = "debug-api"))]
    NotFound,
    BadRequest,
    Forbidden,
}
#[embassy_executor::task]
pub(crate) async fn runner(mut r: Runner<'static, Interface>) {
    r.run().await
}
const IO_TIMEOUT: Duration = Duration::from_secs(2);
const LOG_TIMEOUT: Duration = Duration::from_secs(2);
const V2_ACK_TIMEOUT_MS: u64 = 700;
const RESP_400: &[u8] =
    b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const RESP_403: &[u8] = b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
#[cfg(not(feature = "debug-api"))]
const RESP_404: &[u8] = b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

pub(crate) async fn tcp_send(sock: &mut embassy_net::tcp::TcpSocket<'_>, data: &[u8]) -> bool {
    with_timeout(IO_TIMEOUT, async {
        let mut sent = 0;
        while sent < data.len() {
            match sock.write(&data[sent..]).await {
                Ok(0) | Err(_) => return false,
                Ok(n) => sent += n,
            }
        }
        true
    })
    .await
    .unwrap_or(false)
}

async fn send_json_body(sock: &mut embassy_net::tcp::TcpSocket<'_>, status: u16, body: &[u8]) {
    let mut head = Buf::<160>::new();
    let _ = write!(
        &mut head,
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        match status {
            200 => "OK",
            400 => "Bad Request",
            500 => "Internal Server Error",
            _ => "Conflict",
        },
        body.len()
    );
    if !tcp_send(sock, head.as_bytes()).await || !tcp_send(sock, body).await {
        warn!("panel response incomplete");
    }
    sock.close();
    let _ = with_timeout(Duration::from_millis(300), sock.flush()).await;
}

async fn send_caps(sock: &mut embassy_net::tcp::TcpSocket<'_>) {
    send_json_body(sock, 200, animation::caps_json().as_bytes()).await;
}

#[cfg(feature = "debug-api")]
async fn serve_debug(sock: &mut embassy_net::tcp::TcpSocket<'_>, section: esp_cat::debug::Section) {
    let body = debug::render(section);
    send_json_body(sock, 200, body.as_bytes()).await;
}

async fn wait_v2_ack(id: u32, deadline: u64) -> Option<V2Outcome> {
    loop {
        let remaining = deadline.saturating_sub(Instant::now().as_millis());
        if remaining == 0 {
            return None;
        }
        match with_timeout(Duration::from_millis(remaining), V2_ACK.wait()).await {
            Ok(ack) if ack.id == id => return Some(ack.outcome),
            Ok(_) => continue,
            Err(_) => return None,
        }
    }
}

async fn serve_logs(sock: &mut embassy_net::tcp::TcpSocket<'_>, level: logbuf::Level) {
    const HTTP_HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    let _ = with_timeout(LOG_TIMEOUT, async {
        if !tcp_send(sock, HTTP_HEAD).await || !tcp_send(sock, logbuf::OTLP_HEAD.as_bytes()).await {
            return;
        }
        let (first, count) = logbuf::window();
        let mut first_entry = true;
        let mut out = logbuf::Buf::<768>::new();
        for i in 0..count {
            let seq = first.wrapping_add(i as u32);
            let Some(entry) = logbuf::entry_by_seq(seq) else {
                continue;
            };
            if !logbuf::passes(entry.level, level) {
                continue;
            }
            out.clear();
            if !first_entry && out.try_push_str(",").is_err() {
                return;
            }
            if logbuf::write_record(&entry, &mut out).is_err() {
                return;
            }
            if !tcp_send(sock, out.as_bytes()).await {
                return;
            }
            first_entry = false;
        }
        let _ = tcp_send(sock, logbuf::OTLP_TAIL.as_bytes()).await;
    })
    .await;
    sock.close();
    let _ = with_timeout(Duration::from_millis(500), sock.flush()).await;
}

#[embassy_executor::task]
pub(crate) async fn receive(stack: embassy_net::Stack<'static>, mut device: Option<ota::Device>) {
    let log_client = match state::parse_log_client(option_env!("LOG_CLIENT_IP")) {
        Ok(ip) => ip,
        Err(_) => {
            warn!("invalid LOG_CLIENT_IP ignored");
            println!("invalid LOG_CLIENT_IP ignored");
            None
        }
    };
    loop {
        stack.wait_config_up().await;
        let Some(config) = stack.config_v4() else {
            continue;
        };
        let address = config.address;
        println!("IP {:?}", address);
        info!("ip {:?}", address);
        #[cfg(feature = "debug-api")]
        debug::record_ip(address.address().octets());
        #[cfg(not(feature = "debug-api"))]
        let _ = address;

        let mut last_seen = Instant::now();
        let (mut rx, mut tx) = ([0; 1460], [0; 1460]);
        let mut buf = [0u8; 1280];
        let ha = HA;
        let ha_addr = embassy_net::Ipv4Address::new(ha[0], ha[1], ha[2], ha[3]);
        let mut announce = true;
        let mut silent = false;
        let mut rates = Data::OFF.wan;
        let mut sampled = Instant::now();
        while stack.is_config_up() {
            ota::confirm(&mut device);
            if announce || last_seen.elapsed().as_secs() > 25 {
                if !announce {
                    if !silent {
                        warn!("ha heartbeat lost");
                        crate::visitor::stop();
                        UPDATES.signal(Data::OFF);
                        silent = true;
                    } else {
                        debug!("ha heartbeat still lost");
                    }
                }

                let mut s = embassy_net::tcp::TcpSocket::new(stack, &mut rx, &mut tx);
                let _ = with_timeout(Duration::from_secs(3), s.connect((ha_addr, HA_PORT))).await;
                s.close();
                let _ = with_timeout(Duration::from_millis(300), s.flush()).await;
                last_seen = Instant::now();
                announce = false;
            }
            let mut sock = embassy_net::tcp::TcpSocket::new(stack, &mut rx, &mut tx);
            if !matches!(
                embassy_time::with_deadline(
                    last_seen + Duration::from_secs(26),
                    select(stack.wait_config_down(), sock.accept(8080))
                )
                .await,
                Ok(Either::Second(Ok(())))
            ) {
                continue;
            }
            let remote = sock
                .remote_endpoint()
                .map(|ep| ep.addr)
                .and_then(|a| match a {
                    embassy_net::IpAddress::Ipv4(v4) => Some(v4.octets()),
                });
            let request = with_timeout(Duration::from_millis(1700), async {
                let mut n = 0usize;
                loop {
                    if n == buf.len() {
                        return Some(Request::BadRequest);
                    }
                    let count =
                        match with_timeout(Duration::from_millis(400), sock.read(&mut buf[n..]))
                            .await
                        {
                            Ok(Ok(count)) if count > 0 => count,
                            _ => return Some(Request::BadRequest),
                        };
                    n += count;
                    let Some(end) = buf[..n].windows(4).position(|s| s == b"\r\n\r\n") else {
                        continue;
                    };
                    let (notify, content_length);
                    {
                        let Ok(head) = core::str::from_utf8(&buf[..end + 4]) else {
                            return Some(Request::BadRequest);
                        };
                        let first_line = head.lines().next().unwrap_or("");
                        let mut parts = first_line.split_ascii_whitespace();
                        let method = parts.next().unwrap_or("");
                        let target = parts.next().unwrap_or("");
                        if target == "/ota" {
                            if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                return Some(Request::Forbidden);
                            }
                            return Some(ota::request(method, head, end + 4, n));
                        }
                        if method == "GET" && matches!(target, "/" | "/openapi.json") {
                            return Some(Request::Documentation(target == "/"));
                        }
                        if method == "GET" && target != "/v2/caps" && !target.starts_with("/logs") {
                            debug!("non-caps GET length {}", target.len());
                        }
                        if matches!(
                            target,
                            "/v2/visitor" | "/v2/watch" | "/v2/bell" | "/v2/bell/quiet"
                        ) {
                            if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                return Some(Request::Forbidden);
                            }
                            let Some(len) = state::visitor::visitor_length(head) else {
                                return Some(Request::BadRequest);
                            };
                            if target != "/v2/visitor" {
                                if n != end + 4 {
                                    return Some(Request::BadRequest);
                                }
                                crate::visitor::watch(target).await;
                                return Some(Request::NoContent);
                            }
                            return Some(
                                if crate::visitor::command(&mut sock, &buf[end + 4..n], len).await {
                                    Request::NoContent
                                } else {
                                    Request::BadRequest
                                },
                            );
                        }
                        notify = target == "/v2/notify";
                        if notify || target == "/v2/state" {
                            if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                return Some(Request::Forbidden);
                            }
                            if method != "POST" {
                                return Some(Request::BadRequest);
                            }
                            let Some(len) = body::content_length(head, notify) else {
                                return Some(Request::BadRequest);
                            };
                            content_length = len;
                        } else {
                            if method == "GET"
                                && (target == "/logs" || target.starts_with("/logs?"))
                            {
                                if !state::allow_log_peer(remote, ha, log_client)
                                    || !state::authorized(head, PANEL_KEY)
                                {
                                    return Some(Request::Forbidden);
                                }
                                return Some(match state::log_level(target) {
                                    Some(level) => Request::Logs(level),
                                    None => Request::BadRequest,
                                });
                            }
                            if target == "/debug" || target.starts_with("/debug?") {
                                #[cfg(feature = "debug-api")]
                                {
                                    if !state::allow_log_peer(remote, ha, log_client)
                                        || !state::authorized(head, PANEL_KEY)
                                    {
                                        return Some(Request::Forbidden);
                                    }
                                    if method != "GET" {
                                        return Some(Request::BadRequest);
                                    }
                                    return Some(
                                        match esp_cat::debug::Section::parse_target(target) {
                                            Ok(section) => Request::Debug(section),
                                            Err(_) => Request::BadRequest,
                                        },
                                    );
                                }
                                #[cfg(not(feature = "debug-api"))]
                                {
                                    return Some(Request::NotFound);
                                }
                            }
                            if target == "/v2/caps" || target.starts_with("/v2/caps?") {
                                if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                    return Some(Request::Forbidden);
                                }
                                if method != "GET" || target != "/v2/caps" {
                                    return Some(Request::BadRequest);
                                }
                                return Some(Request::Caps);
                            }
                            if target == "/react" || target.starts_with("/react/") {
                                if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                    return Some(Request::Forbidden);
                                }
                                return Some(match state::parse_react(head, PANEL_KEY) {
                                    Some(reaction) => Request::React(reaction),
                                    None => Request::BadRequest,
                                });
                            }
                            if target == "/v2/react" || target.starts_with("/v2/react/") {
                                if remote != Some(ha) || !state::authorized(head, PANEL_KEY) {
                                    return Some(Request::Forbidden);
                                }
                                if method != "POST" {
                                    return Some(Request::BadRequest);
                                }
                                return Some(match state::parse_v2_react(head, PANEL_KEY) {
                                    Ok(st) => Request::V2State(st),
                                    Err(esp_cat::animation::V2WireError::Forbidden) => {
                                        Request::Forbidden
                                    }
                                    Err(esp_cat::animation::V2WireError::Malformed) => {
                                        Request::BadRequest
                                    }
                                    Err(esp_cat::animation::V2WireError::Reject(r)) => {
                                        Request::V2Reject(r)
                                    }
                                });
                            }
                            if remote != Some(ha) {
                                return Some(Request::Forbidden);
                            }
                            return state::parse(head, PANEL_KEY)
                                .map(|(data, keep)| Request::State(data, keep))
                                .or(Some(Request::StateInvalid));
                        }
                    }
                    if content_length > 1024 {
                        return Some(Request::V2Reject(V2Reason::LimitExceeded));
                    }
                    let total = end + 4 + content_length;
                    if total > buf.len() || (notify && n > total) {
                        return Some(Request::BadRequest);
                    }
                    while n < total {
                        let count = match with_timeout(
                            Duration::from_millis(400),
                            sock.read(&mut buf[n..total]),
                        )
                        .await
                        {
                            Ok(Ok(count)) if count > 0 => count,
                            _ => return Some(Request::BadRequest),
                        };
                        n += count;
                    }
                    let Ok(body) = core::str::from_utf8(&buf[end + 4..total]) else {
                        return Some(Request::BadRequest);
                    };
                    if notify {
                        let now = Instant::now().as_millis();
                        let status = PRESENTATION.lock(|cell| cell.borrow_mut().command(body, now));
                        let Some(status) = status else {
                            return Some(Request::BadRequest);
                        };
                        if (body != "?" && !body.starts_with('+')) || status.status == "expired" {
                            crate::visitor::CHANGED.signal(());
                        }
                        return Some(Request::Notification(status));
                    }
                    return Some(match animation::parse_pipe_state(body) {
                        Ok(st) => Request::V2State(st),
                        Err(animation::V2ParseError::Malformed) => Request::BadRequest,
                        Err(animation::V2ParseError::Reject(r)) => Request::V2Reject(r),
                    });
                }
            })
            .await
            .unwrap_or_else(|_| {
                crate::visitor::CHANGED.signal(());
                Some(Request::BadRequest)
            });
            match request {
                Some(Request::Documentation(true)) => {
                    let page = include_bytes!(concat!(env!("OUT_DIR"), "/swagger.html"));
                    let mut head = Buf::<192>::new();
                    let _ = write!(
                        &mut head,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nX-Frame-Options: DENY\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        page.len()
                    );
                    if tcp_send(&mut sock, head.as_bytes()).await {
                        let _ = tcp_send(&mut sock, page).await;
                    }
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(300), sock.flush()).await;
                }
                Some(Request::Ota(upload)) => {
                    ota::serve(&mut sock, &mut device, &buf, upload).await
                }
                Some(Request::Documentation(false)) => {
                    let spec = include_bytes!(concat!(env!("OUT_DIR"), "/openapi.json"));
                    send_json_body(&mut sock, 200, spec).await;
                }
                Some(Request::NoContent) => {
                    let _ = tcp_send(
                        &mut sock,
                        b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n",
                    )
                    .await;
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(300), sock.flush()).await;
                }
                Some(Request::State(mut data, keep_rates)) => {
                    let mut response = Buf::<768>::new();
                    let _ = response.write_str("HTTP/1.1 204 No Content\r\nConnection: close\r\n");
                    if data.speech.is_some_and(|s| s.touch)
                        || data
                            .idle
                            .is_some_and(|tile| tile.kind == b'Z' && tile.level & 128 != 0)
                    {
                        let _ = response.write_str("X-Paul-Pages: ");
                        for counter in &PAGE_TURNS {
                            let _ = write!(response, "{:08x}", counter.load(Relaxed));
                        }
                        let _ = response.write_str("\r\n");
                    }
                    let mut sent = None;
                    if data.needs.is_some() {
                        let _ = write!(
                            response,
                            "X-Paul-Events: {:08x}{:08x}{:08x}\r\n",
                            TAPS.load(Relaxed),
                            MEALS.load(Relaxed),
                            NAPS.load(Relaxed)
                        );
                        sent = esp_cat::screen::activity::header(&mut response);
                    }
                    let _ = response.write_str("\r\n");
                    let ok = tcp_send(&mut sock, response.as_bytes()).await;
                    sock.close();
                    if matches!(
                        with_timeout(Duration::from_millis(300), sock.flush()).await,
                        Ok(Ok(()))
                    ) && ok
                        && let Some(seq) = sent
                    {
                        esp_cat::screen::activity::ack(seq);
                    }

                    if keep_rates {
                        if sampled.elapsed().as_secs() < 15 {
                            data.wan = rates;
                        }
                    } else {
                        rates = data.wan;
                        sampled = Instant::now();
                    }
                    last_seen = Instant::now();
                    silent = false;
                    if let Some(wall) = data.wall_ms() {
                        logbuf::set_wall_ms(Some(wall));
                    }
                    #[cfg(feature = "debug-api")]
                    debug::record_state_post(Instant::now().as_millis(), 204);
                    if data.active || !data.online {
                        crate::visitor::stop();
                    }
                    UPDATES.signal(data);
                }
                Some(Request::StateInvalid) => {
                    let _ = tcp_send(&mut sock, RESP_400).await;
                    #[cfg(feature = "debug-api")]
                    debug::record_state_post_failed(400);
                    debug!("state path invalid");
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(200), sock.flush()).await;
                }
                Some(Request::React(reaction)) => {
                    #[cfg(feature = "debug-api")]
                    debug::reaction_received();
                    let _ = tcp_send(
                        &mut sock,
                        b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n",
                    )
                    .await;
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(300), sock.flush()).await;
                    REACTIONS.signal(reaction);
                }
                Some(Request::Caps) => {
                    debug!("sending panel capabilities");
                    send_caps(&mut sock).await;
                }
                Some(Request::V2State(st)) => {
                    #[cfg(feature = "debug-api")]
                    debug::reaction_received();
                    let anim = animation::animation_name(st.animation);
                    let id = V2_NEXT_ID.fetch_add(1, Relaxed);
                    let deadline = Instant::now().as_millis() + V2_ACK_TIMEOUT_MS;
                    V2_REQUESTS.signal(V2Request::new(id, st, deadline));
                    let outcome = match wait_v2_ack(id, deadline).await {
                        Some(outcome) => outcome,
                        None => {
                            #[cfg(feature = "debug-api")]
                            debug::reaction_rejected(V2Reason::Timeout);
                            V2Outcome::Rejected(V2Reason::Timeout)
                        }
                    };
                    send_json_body(
                        &mut sock,
                        outcome.status_code(),
                        animation::response_json(anim, outcome).as_bytes(),
                    )
                    .await;
                }
                Some(Request::V2Reject(reason)) => {
                    #[cfg(feature = "debug-api")]
                    {
                        debug::reaction_received();
                        debug::reaction_rejected(reason);
                    }
                    let outcome = V2Outcome::Rejected(reason);
                    send_json_body(
                        &mut sock,
                        outcome.status_code(),
                        animation::response_json("", outcome).as_bytes(),
                    )
                    .await;
                }
                Some(Request::Logs(level)) => {
                    serve_logs(&mut sock, level).await;
                }
                #[cfg(feature = "debug-api")]
                Some(Request::Debug(section)) => {
                    serve_debug(&mut sock, section).await;
                }
                #[cfg(not(feature = "debug-api"))]
                Some(Request::NotFound) => {
                    let _ = tcp_send(&mut sock, RESP_404).await;
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(200), sock.flush()).await;
                }
                Some(Request::Notification(status)) => {
                    let payload = body::status_json(
                        status.id,
                        status.status,
                        status.remaining_ms,
                        status.page,
                        status.cached,
                    );
                    send_json_body(&mut sock, 200, payload.as_bytes()).await;
                }
                Some(Request::BadRequest) => {
                    let _ = tcp_send(&mut sock, RESP_400).await;
                    debug!("http request bad");
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(200), sock.flush()).await;
                }
                Some(Request::Forbidden) => {
                    let _ = tcp_send(&mut sock, RESP_403).await;
                    debug!("http request forbidden");
                    sock.close();
                    let _ = with_timeout(Duration::from_millis(200), sock.flush()).await;
                }
                _ => sock.close(),
            }
            drop(sock);
            body::clear(&mut buf);
            body::clear(&mut rx);
        }
        warn!("network config down");
        crate::visitor::stop();
        UPDATES.signal(Data::OFF);
    }
}
