mod auth;
mod data;
pub mod framing;
mod parse;
mod speech;
pub use speech::Speech;
mod timer;
pub mod visitor;
pub(crate) use parse::value;

pub use auth::{
    PanelKey, allow_log_peer, authorized, log_level, parse_ipv4, parse_log_client, theme_tap,
};
pub use data::{Data, Idle, MISSING, Mood, Room, Theme, Weather};
pub use parse::{parse, parse_react, parse_v2_react, parse_v2_state, parse_v2_state_body};
pub use timer::Timer;

pub use crate::widgets_v2::{self as widgets_v2, WidgetKind, WidgetProfile, WidgetSlot};
