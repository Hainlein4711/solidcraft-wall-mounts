//! Skadis Mounts for SolidCraft: parametric IKEA SKÅDIS-compatible pegboard attachments.

mod attach_clip_mount;
mod attach_hooks;
mod common;
mod hook;
#[cfg(target_arch = "wasm32")]
pub(crate) mod run;
mod shelf_tray;
