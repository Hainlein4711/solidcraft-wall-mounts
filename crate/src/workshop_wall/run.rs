//! Workshop Wall Mounts for SolidCraft: 45° French Cleats, Euro-pegboard & 1/4" pegboard hooks.
use crate::component::craft::plugin::commands;
use crate::component::craft::plugin::types::{FieldFailure, PluginError};
use crate::names;
use serde_json::{Value, json};

use super::attach_euro_hooks;
use super::attach_french_cleat;
use super::attach_pegboard_hooks;
use super::common::{self, FaceFrame, PlanError, rotated_frame};
use super::french_cleat_rail;

/// Runs one of this wall system's entries, or gives `None` for an entry of another system.
pub fn execute(entry: &str, params: &Value) -> Option<Result<String, PluginError>> {
    Some(match entry {
        "attach-french-cleat" => run_attach_french_cleat(params),
        "french-cleat-rail" => run_french_cleat_rail(params),
        "attach-euro-hooks" => run_attach_euro_hooks(params),
        "attach-pegboard-hooks" => run_attach_pegboard_hooks(params),
        _ => return None,
    })
}

type RawFrame = ([f64; 3], [f64; 3], [f64; 3]);

fn flat_face_frame(
    body: &str,
    index: u64,
    field_name: &'static str,
) -> Result<RawFrame, PluginError> {
    let faces = parse(&commands::run(
        "model.faces",
        &json!({ "body": body }).to_string(),
    )?)?;
    let n = common::face_normal(&faces, index)
        .ok_or_else(|| invalid(field_name, "pick flat faces only"))?;
    let (x, y) = common::frame(n).ok_or_else(|| invalid(field_name, "pick flat faces only"))?;
    Ok((n, x, y))
}

fn run_sketch_extrude(sk: &Value, lines: &Value, ext: &Value) -> Result<String, PluginError> {
    let reply = parse(&names::run("sketch.create", &sk.to_string())?)?;
    let id = reply.get("sketch").cloned().unwrap_or(Value::Null);
    let mut line_call = lines.clone();
    line_call["sketch"] = id.clone();
    commands::run("sketch.line", &line_call.to_string())?;
    commands::run("sketch.finish", "{}")?;
    let mut ext_call = ext.clone();
    ext_call["sketch"] = id;
    let out = commands::run("solid.extrude", &ext_call.to_string())?;
    Ok(out)
}

fn created_body(reply: &str, fallback: &str) -> String {
    serde_json::from_str::<Value>(reply)
        .ok()
        .and_then(|v| {
            v.get("created_bodies")?
                .get(0)?
                .as_str()
                .map(str::to_string)
        })
        .unwrap_or_else(|| fallback.to_string())
}

fn run_attach_french_cleat(params: &Value) -> Result<String, PluginError> {
    let r = attach_french_cleat::request(params).map_err(from_plan)?;
    let cleat_poly = attach_french_cleat::cleat_polygon(&r);
    let spacer_poly = attach_french_cleat::spacer_polygon(&r);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        let (sk, lines, ext) = attach_french_cleat::join_bar_calls(
            pick,
            &frame,
            0.0,
            r.cleat_length,
            &cleat_poly,
            &format!("French Cleat {}", pi + 1),
        );
        run_sketch_extrude(&sk, &lines, &ext)?;
        if r.lower_spacer {
            let (s_sk, s_lines, s_ext) = attach_french_cleat::join_bar_calls(
                pick,
                &frame,
                -r.spacer_offset,
                r.cleat_length,
                &spacer_poly,
                &format!("Spacer {}", pi + 1),
            );
            run_sketch_extrude(&s_sk, &s_lines, &s_ext)?;
        }
    }
    Ok(attach_french_cleat::reply(&r).to_string())
}

fn run_french_cleat_rail(params: &Value) -> Result<String, PluginError> {
    let r = french_cleat_rail::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let (sk, lines, ext) = french_cleat_rail::wall_rail_calls(&r, origin);
    let out = run_sketch_extrude(&sk, &lines, &ext)?;
    let wall_body = created_body(&out, french_cleat_rail::WALL_BODY);

    for call in french_cleat_rail::screw_hole_calls(&r, &wall_body, origin) {
        let cmd = if call.get("top_diameter").is_some() {
            "solid.cone"
        } else {
            "solid.cylinder"
        };
        commands::run(cmd, &call.to_string())?;
    }

    let hanger_body = if r.include_hanger {
        let (h_sk, h_lines, h_ext) = french_cleat_rail::hanger_rail_calls(&r, origin);
        let h_out = run_sketch_extrude(&h_sk, &h_lines, &h_ext)?;
        Some(created_body(&h_out, french_cleat_rail::HANGER_BODY))
    } else {
        None
    };
    Ok(french_cleat_rail::reply(&r, &wall_body, hanger_body.as_deref()).to_string())
}

fn run_attach_euro_hooks(params: &Value) -> Result<String, PluginError> {
    let r = attach_euro_hooks::request(params).map_err(from_plan)?;
    let hook_poly = attach_euro_hooks::hook_polygon(&r);
    let peg_poly = attach_euro_hooks::peg_polygon(&r);
    let h_offs = attach_euro_hooks::hook_offsets(&r);
    let p_offs = attach_euro_hooks::peg_offsets(&r);

    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (hi, off) in h_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_euro_hooks::hook_calls(
                &r,
                pick,
                &frame,
                *off,
                &hook_poly,
                &format!("Euro hook {}_{}", pi + 1, hi + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
        for (si, off) in p_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_euro_hooks::hook_calls(
                &r,
                pick,
                &frame,
                *off,
                &peg_poly,
                &format!("Euro peg {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_euro_hooks::reply(&r).to_string())
}

fn run_attach_pegboard_hooks(params: &Value) -> Result<String, PluginError> {
    let r = attach_pegboard_hooks::request(params).map_err(from_plan)?;
    let hook_poly = attach_pegboard_hooks::hook_polygon(&r);
    let pin_poly = attach_pegboard_hooks::pin_polygon(&r);
    let h_offs = attach_pegboard_hooks::hook_offsets(&r);
    let p_offs = attach_pegboard_hooks::pin_offsets(&r);

    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (hi, off) in h_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_pegboard_hooks::hook_calls(
                &r,
                pick,
                &frame,
                *off,
                &hook_poly,
                &format!("Pegboard hook {}_{}", pi + 1, hi + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
        for (si, off) in p_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_pegboard_hooks::hook_calls(
                &r,
                pick,
                &frame,
                *off,
                &pin_poly,
                &format!("Pegboard pin {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_pegboard_hooks::reply(&r).to_string())
}

fn parse(text: &str) -> Result<Value, PluginError> {
    serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
}

fn from_plan(e: PlanError) -> PluginError {
    match e {
        PlanError::Field { field, reason } => invalid(field, reason),
    }
}

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.into(),
    })
}
