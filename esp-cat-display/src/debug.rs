use crate::animation::V2Reason;
use crate::logbuf::Buf;
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    All,
    Identity,
    Runtime,
    Display,
    Reactions,
    Network,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidTarget;

impl Section {
    pub fn parse_target(target: &str) -> Result<Self, InvalidTarget> {
        if target == "/debug" {
            return Ok(Self::All);
        }
        let query = target.strip_prefix("/debug?").ok_or(InvalidTarget)?;
        if query.is_empty() {
            return Err(InvalidTarget);
        }
        let mut section: Option<Self> = None;
        for pair in query.split('&') {
            let (k, v) = pair.split_once('=').ok_or(InvalidTarget)?;
            if k != "section" || section.is_some() {
                return Err(InvalidTarget);
            }
            section = Some(match v {
                "all" => Self::All,
                "identity" => Self::Identity,
                "runtime" => Self::Runtime,
                "display" => Self::Display,
                "reactions" => Self::Reactions,
                "network" => Self::Network,
                _ => return Err(InvalidTarget),
            });
        }
        section.ok_or(InvalidTarget)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Identity => "identity",
            Self::Runtime => "runtime",
            Self::Display => "display",
            Self::Reactions => "reactions",
            Self::Network => "network",
        }
    }
}

static UPTIME_MS: AtomicU32 = AtomicU32::new(0);
static MODE: AtomicU8 = AtomicU8::new(0);
static ANIMATION: AtomicU8 = AtomicU8::new(255);
static TRACKS: AtomicU8 = AtomicU8::new(0);
static CLIP: AtomicU8 = AtomicU8::new(0);
static FRAME: AtomicU8 = AtomicU8::new(0);
static REACTION_KIND: AtomicU8 = AtomicU8::new(0);
static LAST_STATE_MS: AtomicU32 = AtomicU32::new(0);
static STATE_POSTS: AtomicU32 = AtomicU32::new(0);
static LAST_POST_STATUS: AtomicU32 = AtomicU32::new(0);
static LAST_POST_MS: AtomicU32 = AtomicU32::new(0);
static IP_V4: AtomicU32 = AtomicU32::new(0);
static MAC_HI: AtomicU32 = AtomicU32::new(0);
static MAC_LO: AtomicU32 = AtomicU32::new(0);
static HAS_MAC: AtomicBool = AtomicBool::new(false);

static RENDER_CYCLES: AtomicU32 = AtomicU32::new(0);
static PLAN_US: AtomicU32 = AtomicU32::new(0);
static FILL_US: AtomicU32 = AtomicU32::new(0);
static WAIT_US: AtomicU32 = AtomicU32::new(0);
static RENDER_LAST_US: AtomicU32 = AtomicU32::new(0);
static RENDER_MAX_US: AtomicU32 = AtomicU32::new(0);
static SPI_STRIPS: AtomicU32 = AtomicU32::new(0);
static SPI_BYTES: AtomicU32 = AtomicU32::new(0);
static FULL_UPDATES: AtomicU32 = AtomicU32::new(0);
static DIRTY_UPDATES: AtomicU32 = AtomicU32::new(0);
static SKIPPED_REDRAWS: AtomicU32 = AtomicU32::new(0);
static EVENT_LAST_US: AtomicU32 = AtomicU32::new(0);
static EVENT_MAX_US: AtomicU32 = AtomicU32::new(0);

static RX_RECEIVED: AtomicU32 = AtomicU32::new(0);
static RX_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static RX_REJECTED: AtomicU32 = AtomicU32::new(0);
static RX_PLAYED: AtomicU32 = AtomicU32::new(0);
static LAST_REJECTION: AtomicU8 = AtomicU8::new(0);

pub const MODE_OFFLINE: u8 = 0;
pub const MODE_NORMAL: u8 = 1;
pub const MODE_MEETING: u8 = 2;
pub const MODE_DOOR: u8 = 3;
pub const MODE_GUARD: u8 = 4;
pub const MODE_COLD: u8 = 5;

pub fn reset_for_test() {
    UPTIME_MS.store(0, Relaxed);
    MODE.store(0, Relaxed);
    ANIMATION.store(255, Relaxed);
    TRACKS.store(0, Relaxed);
    CLIP.store(0, Relaxed);
    FRAME.store(0, Relaxed);
    REACTION_KIND.store(0, Relaxed);
    LAST_STATE_MS.store(0, Relaxed);
    STATE_POSTS.store(0, Relaxed);
    LAST_POST_STATUS.store(0, Relaxed);
    LAST_POST_MS.store(0, Relaxed);
    IP_V4.store(0, Relaxed);
    MAC_HI.store(0, Relaxed);
    MAC_LO.store(0, Relaxed);
    HAS_MAC.store(false, Relaxed);
    RENDER_CYCLES.store(0, Relaxed);
    PLAN_US.store(0, Relaxed);
    FILL_US.store(0, Relaxed);
    WAIT_US.store(0, Relaxed);
    RENDER_LAST_US.store(0, Relaxed);
    RENDER_MAX_US.store(0, Relaxed);
    SPI_STRIPS.store(0, Relaxed);
    SPI_BYTES.store(0, Relaxed);
    FULL_UPDATES.store(0, Relaxed);
    DIRTY_UPDATES.store(0, Relaxed);
    SKIPPED_REDRAWS.store(0, Relaxed);
    EVENT_LAST_US.store(0, Relaxed);
    EVENT_MAX_US.store(0, Relaxed);
    RX_RECEIVED.store(0, Relaxed);
    RX_ACCEPTED.store(0, Relaxed);
    RX_REJECTED.store(0, Relaxed);
    RX_PLAYED.store(0, Relaxed);
    LAST_REJECTION.store(0, Relaxed);
}

fn sat_add(counter: &AtomicU32, value: u32) {
    let mut current = counter.load(Relaxed);
    loop {
        let next = current.saturating_add(value);
        if next == current {
            break;
        }
        match counter.compare_exchange_weak(current, next, Relaxed, Relaxed) {
            Ok(_) => break,
            Err(actual) => current = actual,
        }
    }
}

fn bump_max(counter: &AtomicU32, value: u32) {
    let mut current = counter.load(Relaxed);
    while value > current {
        match counter.compare_exchange_weak(current, value, Relaxed, Relaxed) {
            Ok(_) => break,
            Err(next) => current = next,
        }
    }
}

fn low32(ms: u64) -> u32 {
    ms as u32
}

pub fn record_tick(now_ms: u64) {
    UPTIME_MS.store(low32(now_ms), Relaxed);
}

pub fn record_ip(ip: [u8; 4]) {
    let packed = u32::from_be_bytes(ip);
    IP_V4.store(packed, Relaxed);
}

pub fn record_mac(mac: [u8; 6]) {
    let hi =
        ((mac[0] as u32) << 24) | ((mac[1] as u32) << 16) | ((mac[2] as u32) << 8) | mac[3] as u32;
    let lo = ((mac[4] as u32) << 8) | mac[5] as u32;
    MAC_HI.store(hi, Relaxed);
    MAC_LO.store(lo, Relaxed);
    HAS_MAC.store(true, Relaxed);
}

pub fn record_mode(mode: u8) {
    MODE.store(mode, Relaxed);
}

pub fn record_clip(clip: u8, frame: u8) {
    CLIP.store(clip, Relaxed);
    FRAME.store(frame, Relaxed);
}

pub fn record_animation(animation: Option<u8>, tracks: u8, reaction_kind: u8) {
    ANIMATION.store(animation.unwrap_or(255), Relaxed);
    TRACKS.store(tracks, Relaxed);
    REACTION_KIND.store(reaction_kind, Relaxed);
}

pub fn record_state_post(now_ms: u64, status: u16) {
    LAST_STATE_MS.store(low32(now_ms), Relaxed);
    LAST_POST_MS.store(low32(now_ms), Relaxed);
    LAST_POST_STATUS.store(status as u32, Relaxed);
    STATE_POSTS.fetch_add(1, Relaxed);
}

pub fn record_state_post_failed(status: u16) {
    LAST_POST_STATUS.store(status as u32, Relaxed);
    STATE_POSTS.fetch_add(1, Relaxed);
}

pub fn record_render(duration_us: u32, strips: usize, plan: u32, fill: u32, wait: u32) {
    PLAN_US.store(plan, Relaxed);
    FILL_US.store(fill, Relaxed);
    WAIT_US.store(wait, Relaxed);
    sat_add(&RENDER_CYCLES, 1);
    RENDER_LAST_US.store(duration_us, Relaxed);
    bump_max(&RENDER_MAX_US, duration_us);
    if strips == crate::screen::FRAME_STRIPS {
        sat_add(&FULL_UPDATES, 1);
    } else {
        sat_add(&DIRTY_UPDATES, 1);
    }
    SPI_STRIPS.store(strips as u32, Relaxed);
    SPI_BYTES.store((strips * crate::screen::STRIP_BYTES) as u32, Relaxed);
}

pub fn record_event(event_us: u32) {
    EVENT_LAST_US.store(event_us, Relaxed);
    bump_max(&EVENT_MAX_US, event_us);
}

pub fn record_skipped_redraw() {
    sat_add(&SKIPPED_REDRAWS, 1);
}

pub fn reaction_received() {
    RX_RECEIVED.fetch_add(1, Relaxed);
}

pub fn reaction_accepted() {
    RX_ACCEPTED.fetch_add(1, Relaxed);
}

pub fn reaction_played() {
    RX_PLAYED.fetch_add(1, Relaxed);
}

fn reason_code(reason: V2Reason) -> u8 {
    match reason {
        V2Reason::Started => 1,
        V2Reason::Meeting => 2,
        V2Reason::Offline => 3,
        V2Reason::Cooldown => 4,
        V2Reason::Priority => 5,
        V2Reason::Touch => 6,
        V2Reason::NoReaction => 7,
        V2Reason::UnknownAnimation => 8,
        V2Reason::UnknownToken => 9,
        V2Reason::LimitExceeded => 10,
        V2Reason::UnsupportedSchema => 11,
        V2Reason::UnsupportedFeature => 12,
        V2Reason::Timeout => 13,
    }
}

fn reason_name(code: u8) -> &'static str {
    match code {
        0 => "none",
        1 => "started",
        2 => "meeting",
        3 => "offline",
        4 => "cooldown",
        5 => "priority",
        6 => "touch",
        7 => "no_reaction",
        8 => "unknown_animation",
        9 => "unknown_token",
        10 => "limit_exceeded",
        11 => "unsupported_schema",
        12 => "unsupported_feature",
        13 => "timeout",
        _ => "unknown",
    }
}

pub fn reaction_rejected(reason: V2Reason) {
    RX_REJECTED.fetch_add(1, Relaxed);
    LAST_REJECTION.store(reason_code(reason), Relaxed);
}

fn mode_name(code: u8) -> &'static str {
    match code {
        MODE_OFFLINE => "offline",
        MODE_NORMAL => "normal",
        MODE_MEETING => "meeting",
        MODE_DOOR => "door",
        MODE_GUARD => "guard",
        MODE_COLD => "cold",
        _ => "unknown",
    }
}

fn reaction_name(code: u8) -> &'static str {
    match code {
        1 => "v1",
        2 => "v2",
        _ => "none",
    }
}

fn write_ip(buf: &mut Buf<1024>) -> Result<(), core::fmt::Error> {
    let packed = IP_V4.load(Relaxed);
    if packed == 0 {
        return buf.try_push_str("-");
    }
    let b = packed.to_be_bytes();
    write!(buf, "{}.{}.{}.{}", b[0], b[1], b[2], b[3])
}

fn write_mac(buf: &mut Buf<1024>) -> Result<(), core::fmt::Error> {
    if !HAS_MAC.load(Relaxed) {
        return buf.try_push_str("-");
    }
    let hi = MAC_HI.load(Relaxed);
    let lo = MAC_LO.load(Relaxed);
    write!(
        buf,
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        (hi >> 24) & 0xff,
        (hi >> 16) & 0xff,
        (hi >> 8) & 0xff,
        hi & 0xff,
        (lo >> 8) & 0xff,
        lo & 0xff
    )
}

fn write_identity(buf: &mut Buf<1024>, close: bool) -> Result<(), core::fmt::Error> {
    write!(
        buf,
        "{{\"firmware\":\"{}\",\"build\":\"{}\",\"chip\":\"esp32s3\",\"revision\":\"-\",\"mac\":\"",
        env!("CARGO_PKG_VERSION"),
        option_env!("ESP_CAT_BUILD_ID").unwrap_or("dev")
    )?;
    write_mac(buf)?;
    let uptime = UPTIME_MS.load(Relaxed);
    write!(
        buf,
        "\",\"short_id\":\"-\",\"boot_reason\":\"unknown\",\"uptime_ms\":{}{}",
        uptime,
        if close { "}" } else { "," }
    )
}

fn write_runtime(buf: &mut Buf<1024>, close: bool) -> Result<(), core::fmt::Error> {
    let clip_idx = CLIP.load(Relaxed) as usize;
    let clip_name = crate::pet::ALL
        .get(clip_idx)
        .map(|id| id.name())
        .unwrap_or("-");
    let anim = ANIMATION.load(Relaxed);
    let anim_name = if anim == 255 {
        "-"
    } else {
        crate::animation::animation_name(anim)
    };
    let last_state = LAST_STATE_MS.load(Relaxed);
    let uptime = UPTIME_MS.load(Relaxed);
    let heartbeat = if last_state == 0 {
        None
    } else {
        Some(uptime.wrapping_sub(last_state))
    };
    write!(
        buf,
        "{{\"mode\":\"{}\",\"animation\":\"{}\",\"clip\":\"{}\",\"frame\":{},\"tracks\":{},\"reaction\":\"{}\",\"heap_used_bytes\":null,\"heap_free_bytes\":null,\"heartbeat_age_ms\":",
        mode_name(MODE.load(Relaxed)),
        anim_name,
        clip_name,
        FRAME.load(Relaxed),
        TRACKS.load(Relaxed),
        reaction_name(REACTION_KIND.load(Relaxed))
    )?;
    match heartbeat {
        Some(v) => write!(buf, "{}", v)?,
        None => buf.try_push_str("null")?,
    }
    buf.try_push_str(if close { "}" } else { "," })
}

fn write_display(buf: &mut Buf<1024>, close: bool) -> Result<(), core::fmt::Error> {
    write!(
        buf,
        "{{\"render_cycles\":{},\"last_render_us\":{},\"max_render_us\":{},\"spi_strips\":{},\"spi_bytes\":{},\"full_updates\":{},\"dirty_updates\":{},\"skipped_redraws\":{},\"event_last_us\":{},\"event_max_us\":{}{}",
        RENDER_CYCLES.load(Relaxed),
        RENDER_LAST_US.load(Relaxed),
        RENDER_MAX_US.load(Relaxed),
        SPI_STRIPS.load(Relaxed),
        SPI_BYTES.load(Relaxed),
        FULL_UPDATES.load(Relaxed),
        DIRTY_UPDATES.load(Relaxed),
        SKIPPED_REDRAWS.load(Relaxed),
        EVENT_LAST_US.load(Relaxed),
        EVENT_MAX_US.load(Relaxed),
        if close { "}" } else { "," }
    )
}

fn write_reactions(buf: &mut Buf<1024>, close: bool) -> Result<(), core::fmt::Error> {
    write!(
        buf,
        "{{\"received\":{},\"accepted\":{},\"rejected\":{},\"played\":{},\"last_rejection\":\"{}\"{}",
        RX_RECEIVED.load(Relaxed),
        RX_ACCEPTED.load(Relaxed),
        RX_REJECTED.load(Relaxed),
        RX_PLAYED.load(Relaxed),
        reason_name(LAST_REJECTION.load(Relaxed)),
        if close { "}" } else { "," }
    )
}

fn write_network(buf: &mut Buf<1024>) -> Result<(), core::fmt::Error> {
    let status = LAST_POST_STATUS.load(Relaxed);
    let last_post = LAST_POST_MS.load(Relaxed);
    let uptime = UPTIME_MS.load(Relaxed);
    let age = if last_post == 0 {
        None
    } else {
        Some(uptime.wrapping_sub(last_post))
    };
    buf.try_push_str("{\"ip\":\"")?;
    write_ip(buf)?;
    write!(
        buf,
        "\",\"rssi\":null,\"last_post_status\":{},\"last_post_count\":{},\"last_post_age_ms\":",
        status,
        STATE_POSTS.load(Relaxed)
    )?;
    match age {
        Some(v) => write!(buf, "{}", v)?,
        None => buf.try_push_str("null")?,
    }
    buf.try_push_str("}")
}

pub fn render(section: Section) -> Buf<1024> {
    let mut buf = Buf::<1024>::new();
    if write_section(&mut buf, section).is_err() {
        return Buf::overflow();
    }
    buf
}

fn write_section(buf: &mut Buf<1024>, section: Section) -> core::fmt::Result {
    write!(buf, "{{\"section\":\"{}\"", section.as_str())?;
    if matches!(section, Section::All | Section::Identity) {
        buf.try_push_str(",\"identity\":")?;
        write_identity(buf, true)?;
    }
    if matches!(section, Section::All | Section::Runtime) {
        buf.try_push_str(",\"runtime\":")?;
        write_runtime(buf, true)?;
    }
    if matches!(section, Section::All | Section::Display) {
        buf.try_push_str(",\"display\":")?;
        let detail = matches!(section, Section::Display);
        write_display(buf, !detail)?;
        if detail {
            write!(
                buf,
                "\"plan_us\":{},\"fill_us\":{},\"wait_us\":{}}}",
                PLAN_US.load(Relaxed),
                FILL_US.load(Relaxed),
                WAIT_US.load(Relaxed)
            )?;
        }
    }
    if matches!(section, Section::All | Section::Reactions) {
        buf.try_push_str(",\"reactions\":")?;
        write_reactions(buf, true)?;
    }
    if matches!(section, Section::All | Section::Network) {
        buf.try_push_str(",\"network\":")?;
        write_network(buf)?;
    }
    buf.try_push_str("}")
}
