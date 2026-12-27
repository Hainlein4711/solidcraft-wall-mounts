//! Wall Mounts for SolidCraft: SKÅDIS, openGrid / Multiconnect / Underware, HSW / GOEWS hex walls,
//! French cleats and pegboards in one plugin.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod hex_wall;
mod host;
mod names;
mod opengrid;
mod skadis;
mod workshop_wall;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::Value;

    use crate::host::commands;

    const STANDALONE: &[&str] = &[
        "skadis-hook",
        "skadis-shelf-tray",
        "cable-channel",
        "brick-cradle",
        "hsw-insert",
        "goews-tile",
        "french-cleat-rail",
    ];

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        let result = crate::skadis::run::execute(entry, &params)
            .or_else(|| crate::opengrid::run::execute(entry, &params))
            .or_else(|| crate::hex_wall::run::execute(entry, &params))
            .or_else(|| crate::workshop_wall::run::execute(entry, &params))
            .unwrap_or_else(|| Err(invalid("entry", format!("unknown entry: {entry}"))));
        if result.is_ok() && STANDALONE.contains(&entry) {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
