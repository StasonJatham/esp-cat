use crate::logbuf::Buf;
use crate::pet::Id;
use core::fmt::Write;

mod runtime;
mod state;

pub use runtime::{Composition, V2ActiveView, evaluate};
pub use state::{
    BoundedText, BubbleState, EffectState, TrackState, TransitionState, V2ParseError, V2State,
    parse_pipe_state, parse_simple_react,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V2WireError {
    Forbidden,
    Malformed,
    Reject(V2Reason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V2Reason {
    Started,
    Meeting,
    Offline,
    Cooldown,
    Priority,
    Touch,
    NoReaction,
    UnknownAnimation,
    UnknownToken,
    LimitExceeded,
    UnsupportedSchema,
    UnsupportedFeature,
    Timeout,
}

impl V2Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Meeting => "meeting",
            Self::Offline => "offline",
            Self::Cooldown => "cooldown",
            Self::Priority => "priority",
            Self::Touch => "touch",
            Self::NoReaction => "no_reaction",
            Self::UnknownAnimation => "unknown_animation",
            Self::UnknownToken => "unknown_token",
            Self::LimitExceeded => "limit_exceeded",
            Self::UnsupportedSchema => "unsupported_schema",
            Self::UnsupportedFeature => "unsupported_feature",
            Self::Timeout => "timeout",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V2Outcome {
    Accepted,
    Played,
    NoReaction,
    Rejected(V2Reason),
}

impl V2Outcome {
    pub fn status_code(self) -> u16 {
        match self {
            Self::Accepted | Self::Played | Self::NoReaction => 200,
            Self::Rejected(_) => 409,
        }
    }
    pub fn reason(self) -> &'static str {
        match self {
            Self::Accepted => "suppressed",
            Self::Played => "started",
            Self::NoReaction => "no_reaction",
            Self::Rejected(r) => r.as_str(),
        }
    }
    pub fn accepted(self) -> bool {
        matches!(self, Self::Accepted | Self::Played)
    }
    pub fn played(self) -> bool {
        matches!(self, Self::Played)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Look {
    pub hat: u8,
    pub glasses: u8,
    pub mouth_item: u8,
    pub fur: u8,
    pub build: u8,
    pub tail: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Face {
    pub eyes: u8,
    pub mouth: u8,
    pub ears: u8,
    pub gaze: u8,
    pub brows: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2BubbleDef {
    pub kind: u8,
    pub style: u8,
    pub icon: u8,
    pub text: &'static str,
    pub value: &'static str,
    pub secondary: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2EffectDef {
    pub kind: u8,
    pub intensity: u8,
    pub duration_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Node {
    pub kind: u8,
    pub channel: u8,
    pub value: i16,
    pub to: i16,
    pub has_to: bool,
    pub delay_ms: u32,
    pub duration_ms: u32,
    pub repeat: u8,
    pub speed_pct: u16,
    pub intensity: bool,
    pub transition_ms: u16,
    pub first: u16,
    pub count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Animation {
    pub name: &'static str,
    pub clip: Id,
    pub emotion: u8,
    pub action: u8,
    pub default_duration_ms: u32,
    pub priority: u16,
    pub cooldown_ms: u32,
    pub expression: u8,
    pub look: V2Look,
    pub face: V2Face,
    pub props: &'static [u8],
    pub effects: &'static [V2EffectDef],
    pub bubble: V2BubbleDef,
    pub transition_ms: u16,
    pub restore: bool,
    pub start_ms: u16,
    pub end_ms: u16,
    pub loop_anim: bool,
    pub root: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Motion {
    pub target: u8,
    pub motion: u8,
    pub default_duration_ms: u32,
    pub root: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2TransitionDefaults {
    pub enter: u8,
    pub exit: u8,
    pub restore_previous: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2Defaults {
    pub emotion: u8,
    pub action: u8,
    pub intensity: u8,
    pub duration_ms: u32,
    pub speed_pct: u16,
    pub look: V2Look,
    pub face: V2Face,
    pub transition: V2TransitionDefaults,
    pub priority: u16,
    pub cooldown_ms: u32,
}

include!(concat!(env!("OUT_DIR"), "/animation_tables.rs"));

pub const CHANNEL_COUNT: usize = 40;

pub const fn channel_rest(ch: u8) -> i16 {
    match ch {
        20 => 4,
        _ => 0,
    }
}

pub fn channel_is_token(ch: u8) -> bool {
    token_channel_list(ch).is_some()
}

pub fn token_channel_list(ch: u8) -> Option<&'static [&'static str]> {
    Some(match ch {
        0 => V2_BODY_POSE_TOKENS,
        8 | 9 => V2_PAW_TOKENS,
        10 | 11 => V2_HIND_TOKENS,
        12 => V2_TAIL_POS_TOKENS,
        14 => V2_TAIL_MOTION_TOKENS,
        15 => V2_FUR_TOKENS,
        16 => V2_FUR_MARKING_TOKENS,
        18 => V2_BUILD_TOKENS,
        19 => V2_FACE_EYES_TOKENS,
        21 => V2_FACE_GAZE_TOKENS,
        24 => V2_FACE_BROWS_TOKENS,
        25 => V2_FACE_MOUTH_TOKENS,
        27 => V2_FACE_EARS_TOKENS,
        28 | 29 => V2_EAR_MOTION_TOKENS,
        30 => V2_WHISKER_TOKENS,
        31 => V2_HAT_TOKENS,
        32 => V2_GLASSES_TOKENS,
        33 => V2_NECK_TOKENS,
        34 => V2_ITEM_TOKENS,
        35 | 36 => V2_HELD_ITEM_TOKENS,
        37 => V2_PROP_TOKENS,
        38 => V2_EFFECT_TOKENS,
        39 => V2_BUBBLE_TYPE_TOKENS,
        _ => return None,
    })
}

pub fn token_id(tokens: &[&str], s: &str) -> Option<u8> {
    tokens.iter().position(|t| *t == s).map(|i| i as u8)
}

pub fn token_str(tokens: &'static [&'static str], id: u8) -> &'static str {
    match tokens.get(id as usize) {
        Some(s) => s,
        None => "-",
    }
}

pub fn animation_name(id: u8) -> &'static str {
    match V2_ANIMATIONS.get(id as usize) {
        Some(a) => a.name,
        None => "unknown",
    }
}

pub fn lookup_animation(name: &str) -> Option<u8> {
    v2_animation_lookup(name)
}

pub fn motion_index(target: u8, motion: u8) -> Option<u8> {
    V2_MOTIONS
        .iter()
        .position(|m| m.target == target && m.motion == motion)
        .map(|i| i as u8)
}

pub fn caps_json() -> &'static str {
    V2_CAPS_JSON
}

pub fn response_json(animation: &str, outcome: V2Outcome) -> Buf<192> {
    let mut buf = Buf::<192>::new();
    let accepted = outcome.accepted();
    let played = outcome.played();
    let (quote, name) = if animation.is_empty() {
        ("", "null")
    } else {
        ("\"", animation)
    };
    if write!(
        &mut buf,
        "{{\"received\":true,\"accepted\":{accepted},\"played\":{played},\"reason\":\"{}\",\"animation\":{quote}{name}{quote},\"version\":2}}",
        outcome.reason()
    ).is_err() {
        return Buf::overflow();
    }
    buf
}

pub fn v2_default_animation() -> u8 {
    V2_DEFAULT_ANIMATION
}

pub fn v2_no_reaction_token() -> &'static str {
    "no_reaction"
}

pub struct V2Request {
    pub id: u32,
    state: V2State,
    deadline: u64,
}

impl V2Request {
    pub fn new(id: u32, state: V2State, deadline: u64) -> Self {
        Self {
            id,
            state,
            deadline,
        }
    }
    pub fn dispatch(self, engine: &mut crate::pet::Engine, now: u64) -> V2Outcome {
        if now >= self.deadline {
            V2Outcome::Rejected(V2Reason::Timeout)
        } else {
            engine.react_v2(self.state, now)
        }
    }
}
