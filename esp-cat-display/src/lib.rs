#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod animation;
pub mod environment;
#[path = "../art/tabby/live.rs"]
pub mod live;
pub mod logbuf;
pub mod notice;
pub mod ota;
pub mod pet;
pub mod reconnect;
pub mod screen;
pub mod state;
pub mod widgets_v2;

#[cfg(feature = "debug-api")]
pub mod debug;

pub const fn debug_endpoint_enabled() -> bool {
    cfg!(feature = "debug-api")
}

#[cfg(feature = "firmware")]
pub mod display;
