//! Hex Wall Mounts for SolidCraft: HSW-compatible plugs/inserts and GOEWS 42 mm hex tiles & cleats.

mod attach_goews_cleat;
mod attach_hsw_plug;
mod common;
mod goews_tile;
mod hsw_insert;
#[cfg(target_arch = "wasm32")]
pub(crate) mod run;
