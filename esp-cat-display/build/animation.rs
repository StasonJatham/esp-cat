use crate::duration;
use crate::json::{self, Json};

pub struct RustRegistry<'a> {
    pub hat: &'a [&'a str],
    pub glasses: &'a [&'a str],
    pub item: &'a [&'a str],
    pub fur: &'a [&'a str],
    pub build: &'a [&'a str],
    pub tail: &'a [&'a str],
    pub eyes: &'a [&'a str],
    pub mouth: &'a [&'a str],
    pub arms: &'a [&'a str],
    pub ears: &'a [&'a str],
    pub head: &'a [&'a str],
    pub neck: &'a [&'a str],
    pub props: &'a [&'a str],
    pub clips: &'a [&'a str],
    pub expressions: &'a [&'a str],
    pub emotions: &'a [&'a str],
    pub actions: &'a [&'a str],
}

const LAYER_ORDER: &[&str] = &[
    "tail",
    "body",
    "arms",
    "head",
    "face",
    "eyes",
    "mouth",
    "glasses",
    "hat",
    "neck",
    "item",
    "front_props",
    "effects",
    "bubble",
];

const TOKEN_KEYS: &[&str] = &[
    "targets",
    "motions",
    "body_poses",
    "paws",
    "hind_legs",
    "tails",
    "tail_motions",
    "tail_styles",
    "fur_colors",
    "fur_markings",
    "gaze",
    "brows",
    "whiskers",
    "eyes",
    "mouth",
    "ears",
    "ear_motions",
    "hat",
    "glasses",
    "clothing",
    "item",
    "held_items",
    "props",
    "effects",
    "bubble_types",
    "bubble_styles",
    "bubble_icons",
    "transitions",
    "build",
];

const TARGETS: &[&str] = &[
    "body",
    "head",
    "paw_left",
    "paw_right",
    "hind_left",
    "hind_right",
    "tail",
    "ears",
    "eyes",
    "mouth",
    "whiskers",
    "fur",
    "hat",
    "glasses",
    "neck",
    "item_mouth",
    "item_paw_left",
    "item_paw_right",
    "prop",
    "effect",
    "bubble",
];

const CHANNELS: &[ChannelDef] = &[
    ChannelDef::tok("body_pose", "body_poses"),
    ChannelDef::int("body_x", -8, 8),
    ChannelDef::int("body_y", -8, 8),
    ChannelDef::int("body_breath", 0, 4),
    ChannelDef::int("body_tilt", -4, 4),
    ChannelDef::int("head_tilt", -4, 4),
    ChannelDef::int("head_x", -4, 4),
    ChannelDef::int("head_y", -4, 4),
    ChannelDef::tok("paw_left", "paws"),
    ChannelDef::tok("paw_right", "paws"),
    ChannelDef::tok("hind_left", "hind_legs"),
    ChannelDef::tok("hind_right", "hind_legs"),
    ChannelDef::tok("tail_position", "tails"),
    ChannelDef::int("tail_curl", -4, 4),
    ChannelDef::tok("tail_motion", "tail_motions"),
    ChannelDef::tok("fur_color", "fur_colors"),
    ChannelDef::tok("fur_markings", "fur_markings"),
    ChannelDef::int("fur_fluff", 0, 4),
    ChannelDef::tok("fur_build", "build"),
    ChannelDef::tok("eyes", "eyes"),
    ChannelDef::int("eye_open", 0, 4),
    ChannelDef::tok("gaze", "gaze"),
    ChannelDef::int("gaze_x", -4, 4),
    ChannelDef::int("gaze_y", -4, 4),
    ChannelDef::tok("brows", "brows"),
    ChannelDef::tok("mouth", "mouth"),
    ChannelDef::int("mouth_open", 0, 4),
    ChannelDef::tok("ears", "ears"),
    ChannelDef::tok("ear_left", "ear_motions"),
    ChannelDef::tok("ear_right", "ear_motions"),
    ChannelDef::tok("whiskers", "whiskers"),
    ChannelDef::tok("hat", "hat"),
    ChannelDef::tok("glasses", "glasses"),
    ChannelDef::tok("neck", "clothing"),
    ChannelDef::tok("item_mouth", "item"),
    ChannelDef::tok("item_paw_left", "held_items"),
    ChannelDef::tok("item_paw_right", "held_items"),
    ChannelDef::tok("prop", "props"),
    ChannelDef::tok("effect", "effects"),
    ChannelDef::tok("bubble", "bubble_types"),
];

const TARGET_CHANNELS: &[(&str, &[&str])] = &[
    (
        "body",
        &["body_pose", "body_x", "body_y", "body_breath", "body_tilt"],
    ),
    ("head", &["head_tilt", "head_x", "head_y"]),
    ("paw_left", &["paw_left", "item_paw_left"]),
    ("paw_right", &["paw_right", "item_paw_right"]),
    ("hind_left", &["hind_left"]),
    ("hind_right", &["hind_right"]),
    ("tail", &["tail_position", "tail_curl", "tail_motion"]),
    ("ears", &["ears", "ear_left", "ear_right"]),
    (
        "eyes",
        &["eyes", "eye_open", "gaze", "gaze_x", "gaze_y", "brows"],
    ),
    ("mouth", &["mouth", "mouth_open"]),
    ("whiskers", &["whiskers"]),
    (
        "fur",
        &["fur_color", "fur_markings", "fur_fluff", "fur_build"],
    ),
    ("hat", &["hat"]),
    ("glasses", &["glasses"]),
    ("neck", &["neck"]),
    ("item_mouth", &["item_mouth"]),
    ("item_paw_left", &["item_paw_left"]),
    ("item_paw_right", &["item_paw_right"]),
    ("prop", &["prop"]),
    ("effect", &["effect"]),
    ("bubble", &["bubble"]),
];

const LIMIT_KEYS: &[&str] = &[
    "max_tracks",
    "max_effects",
    "max_steps",
    "max_depth",
    "max_repeat",
    "max_animations",
    "max_text_len",
    "max_value_len",
    "max_secondary_len",
    "max_wire_len",
    "min_duration_ms",
    "max_duration_ms",
    "min_speed_pct",
    "max_speed_pct",
    "max_intensity",
    "max_priority",
    "max_cooldown_ms",
    "max_track_delay_ms",
    "max_track_duration_ms",
    "max_transition_ms",
    "max_delay_ms",
    "max_tracks_per_motion",
];

#[derive(Clone, Copy)]
struct ChannelDef {
    token: &'static str,
    token_list: Option<&'static str>,
    min: i32,
    max: i32,
}
impl ChannelDef {
    const fn tok(token: &'static str, list: &'static str) -> Self {
        Self {
            token,
            token_list: Some(list),
            min: 0,
            max: 0,
        }
    }
    const fn int(token: &'static str, min: i32, max: i32) -> Self {
        Self {
            token,
            token_list: None,
            min,
            max,
        }
    }
    fn index(self) -> Option<usize> {
        CHANNELS.iter().position(|c| c.token == self.token)
    }
}

#[derive(Clone, Debug)]
pub struct Limits {
    pub max_tracks: u64,
    pub max_effects: u64,
    pub max_steps: u64,
    pub max_depth: u64,
    pub max_repeat: u64,
    pub max_animations: u64,
    pub max_text_len: u64,
    pub max_value_len: u64,
    pub max_secondary_len: u64,
    pub max_wire_len: u64,
    pub min_duration_ms: u64,
    pub max_duration_ms: u64,
    pub min_speed_pct: u64,
    pub max_speed_pct: u64,
    pub max_intensity: u64,
    pub max_priority: u64,
    pub max_cooldown_ms: u64,
    pub max_track_delay_ms: u64,
    pub max_track_duration_ms: u64,
    pub max_transition_ms: u64,
    pub max_delay_ms: u64,
    pub max_tracks_per_motion: u64,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub z: u64,
    pub slot: String,
    pub tokens: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Attachment {
    pub name: String,
    pub layer: String,
    pub anchor: String,
    pub independent: bool,
}

#[derive(Clone, Debug)]
pub struct Character {
    pub id: String,
    pub species: String,
    pub description: String,
    pub materials: Vec<String>,
    pub layers: Vec<Layer>,
    pub occlusion: Vec<(String, String)>,
    pub attachments: Vec<Attachment>,
    pub tokens: Vec<(String, Vec<String>)>,
    pub limits: Limits,
    pub exclusive_groups: Vec<Vec<String>>,
    pub target_channels: Vec<(String, Vec<String>)>,
    pub max_props: u64,
}

impl Character {
    fn tokens(&self, key: &str) -> Result<&[String], String> {
        self.tokens
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_slice())
            .ok_or_else(|| format!("character: missing token list '{key}'"))
    }
}

#[derive(Clone, Debug)]
pub struct Look {
    pub hat: u8,
    pub glasses: u8,
    pub mouth_item: u8,
    pub fur: u8,
    pub build: u8,
    pub tail: u8,
}

#[derive(Clone, Debug)]
pub struct Face {
    pub eyes: u8,
    pub mouth: u8,
    pub ears: u8,
    pub gaze: u8,
    pub brows: u8,
}

#[derive(Clone, Debug)]
pub struct Bubble {
    pub kind: u8,
    pub style: u8,
    pub icon: u8,
    pub text: String,
    pub value: String,
    pub secondary: String,
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub kind: u8,
    pub intensity: u8,
    pub duration_ms: u32,
}

#[derive(Clone, Debug)]
pub enum Node {
    Leaf {
        channel: u8,
        value: i16,
        to: Option<i16>,
        delay_ms: u64,
        duration_ms: u64,
        repeat: u64,
        speed_pct: u64,
        intensity: bool,
        transition_ms: u64,
    },
    Parallel {
        children: Vec<Node>,
        delay_ms: u64,
        repeat: u64,
        speed_pct: u64,
        intensity: bool,
    },
    Sequence {
        children: Vec<Node>,
        delay_ms: u64,
        repeat: u64,
        speed_pct: u64,
        intensity: bool,
    },
}

#[derive(Debug)]
pub struct Motion {
    pub target: u8,
    pub motion: u8,
    pub default_duration_ms: u32,
    pub root: Node,
}

#[derive(Debug)]
pub struct Animation {
    pub name: String,
    pub clip: String,
    pub clip_variant: String,
    pub emotion: u8,
    pub action: u8,
    pub default_duration_ms: u32,
    pub priority: u16,
    pub cooldown_ms: u32,
    pub expression: u8,
    pub look: Look,
    pub face: Face,
    pub props: Vec<u8>,
    pub effects: Vec<Effect>,
    pub bubble: Bubble,
    pub transition_ms: u16,
    pub restore: bool,
    pub start_ms: u16,
    pub end_ms: u16,
    pub loop_anim: bool,
    pub root: Node,
}

#[derive(Debug)]
pub struct Registry {
    pub character: Character,
    pub limits: Limits,
    pub tokens: Vec<(String, Vec<String>)>,
    pub defaults: Defaults,
    pub emotions: Vec<String>,
    pub actions: Vec<String>,
    pub aliases: Vec<(String, u8)>,
    pub motions: Vec<Motion>,
    pub animations: Vec<Animation>,
}

impl Registry {
    fn tokens(&self, key: &str) -> Result<&[String], String> {
        self.character.tokens(key)
    }
}

#[derive(Clone, Debug)]
pub struct Defaults {
    pub emotion: u8,
    pub action: u8,
    pub intensity: u8,
    pub duration_ms: u32,
    pub speed_pct: u16,
    pub look: Look,
    pub face: Face,
    pub transition_enter: u8,
    pub transition_exit: u8,
    pub restore_previous: bool,
    pub priority: u16,
    pub cooldown_ms: u32,
}

fn obj<'a>(v: &'a Json, ctx: &str) -> Result<&'a [(String, Json)], String> {
    match v {
        Json::Obj(o) => Ok(o),
        _ => Err(format!("{ctx}: expected object")),
    }
}
fn arr<'a>(v: &'a Json, ctx: &str) -> Result<&'a [Json], String> {
    match v {
        Json::Arr(a) => Ok(a),
        _ => Err(format!("{ctx}: expected array")),
    }
}
fn text<'a>(v: &'a Json, ctx: &str) -> Result<&'a str, String> {
    match v {
        Json::Str(s) => Ok(s),
        _ => Err(format!("{ctx}: expected string")),
    }
}
fn boolean(v: &Json, ctx: &str) -> Result<bool, String> {
    match v {
        Json::Bool(b) => Ok(*b),
        _ => Err(format!("{ctx}: expected boolean")),
    }
}
fn uint(v: &Json, ctx: &str) -> Result<u64, String> {
    match v {
        Json::Num(n) if n.is_finite() && *n >= 0.0 && n.fract() == 0.0 && *n <= u64::MAX as f64 => {
            Ok(*n as u64)
        }
        _ => Err(format!("{ctx}: expected non-negative integer")),
    }
}
fn sint(v: &Json, ctx: &str) -> Result<i64, String> {
    match v {
        Json::Num(n) if n.is_finite() && n.fract() == 0.0 && n.abs() <= 1e9 => Ok(*n as i64),
        _ => Err(format!("{ctx}: expected integer")),
    }
}
fn field<'a>(o: &'a [(String, Json)], key: &str, ctx: &str) -> Result<&'a Json, String> {
    o.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| format!("{ctx}: missing '{key}'"))
}
fn opt<'a>(o: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    o.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}
fn only(o: &[(String, Json)], allowed: &[&str], ctx: &str) -> Result<(), String> {
    for (k, _) in o {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{ctx}: unknown key '{k}'"));
        }
    }
    Ok(())
}
fn token(s: &str, ctx: &str) -> Result<(), String> {
    if s.is_empty() || s.len() > 32 {
        return Err(format!("{ctx}: invalid token '{s}'"));
    }
    if !s.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.' || b == b'-'
    }) || s.as_bytes()[0] == b'.'
        || s.as_bytes()[0] == b'-'
    {
        return Err(format!("{ctx}: invalid token '{s}'"));
    }
    Ok(())
}
fn unique_token(v: &Json, ctx: &str) -> Result<String, String> {
    let s = text(v, ctx)?;
    token(s, ctx)?;
    if s == "no_reaction" {
        return Err(format!("{ctx}: reserved token 'no_reaction'"));
    }
    Ok(s.to_string())
}
fn ascii_text(s: &str, max: usize, ctx: &str, allow_empty: bool) -> Result<(), String> {
    if s.len() > max {
        return Err(format!("{ctx}: text exceeds {max} bytes"));
    }
    if !allow_empty && s.is_empty() {
        return Err(format!("{ctx}: text must not be empty"));
    }
    if !s.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return Err(format!("{ctx}: non-ASCII or control character"));
    }
    Ok(())
}
fn list_of_tokens(o: &[(String, Json)], key: &str, ctx: &str) -> Result<Vec<String>, String> {
    let items = arr(field(o, key, ctx)?, &format!("{ctx}.{key}"))?;
    let mut out = Vec::new();
    for (i, v) in items.iter().enumerate() {
        let s = unique_token(v, &format!("{ctx}.{key}[{i}]"))?;
        if out.contains(&s) {
            return Err(format!("{ctx}.{key}: duplicate token '{s}'"));
        }
        out.push(s);
    }
    Ok(out)
}
fn require_superset(actual: &[String], required: &[&str], ctx: &str) -> Result<(), String> {
    for &r in required {
        if !actual.iter().any(|a| a == r) {
            return Err(format!("{ctx}: missing Rust token '{r}'"));
        }
    }
    Ok(())
}
fn require_equal(actual: &[String], required: &[&str], ctx: &str) -> Result<(), String> {
    require_superset(actual, required, ctx)?;
    for a in actual {
        if !required.contains(&a.as_str()) {
            return Err(format!("{ctx}: unknown Rust token '{a}'"));
        }
    }
    Ok(())
}

#[path = "animation/character.rs"]
mod character;
pub use character::*;

#[path = "animation/tracks.rs"]
mod tracks;
use tracks::*;

#[path = "animation/registry.rs"]
mod registry;
pub use registry::*;

#[path = "animation/emit.rs"]
mod emit;
pub use emit::*;
