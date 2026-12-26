//! Hex Wall Mounts for SolidCraft: HSW-compatible plugs/inserts and GOEWS 42 mm hex tiles & cleats.
use crate::component::craft::plugin::commands;
use crate::component::craft::plugin::types::{FieldFailure, PluginError};
use crate::names;
use serde_json::{Value, json};

use super::attach_goews_cleat;
use super::attach_hsw_plug;
use super::common::{self, FaceFrame, PlanError, rotated_frame};
use super::goews_tile;
use super::hsw_insert;

/// Runs one of this wall system's entries, or gives `None` for an entry of another system.
pub fn execute(entry: &str, params: &Value) -> Option<Result<String, PluginError>> {
    Some(match entry {
        "attach-hsw-plug" => run_attach_hsw_plug(params),
        "hsw-insert" => run_hsw_insert(params),
        "attach-goews-cleat" => run_attach_goews_cleat(params),
        "goews-tile" => run_goews_tile(params),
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

fn run_attach_hsw_plug(params: &Value) -> Result<String, PluginError> {
    let r = attach_hsw_plug::request(params).map_err(from_plan)?;
    let offs = attach_hsw_plug::grid_offsets(&r);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (hi, off) in offs.iter().enumerate() {
            let (sk, lines, ext) = attach_hsw_plug::plug_calls(
                &r,
                pick,
                &frame,
                *off,
                &format!("HSW plug {}_{}", pi + 1, hi + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_hsw_plug::reply(&r).to_string())
}

fn run_hsw_insert(params: &Value) -> Result<String, PluginError> {
    let r = hsw_insert::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let (sk, lines, ext) = hsw_insert::base_plug_calls(&r, origin);
    let out = run_sketch_extrude(&sk, &lines, &ext)?;
    let body = created_body(&out, hsw_insert::BODY);

    let (f_sk, f_lines, f_ext) = hsw_insert::flange_calls(&r, &body, origin);
    run_sketch_extrude(&f_sk, &f_lines, &f_ext)?;

    match r.insert_type {
        hsw_insert::InsertType::Hollow => {
            let (c_sk, c_lines, c_ext) = hsw_insert::hollow_cut_calls(&r, &body, origin);
            run_sketch_extrude(&c_sk, &c_lines, &c_ext)?;
        }
        hsw_insert::InsertType::Screw => {
            commands::run(
                "solid.cylinder",
                &hsw_insert::screw_cut_call(&r, &body, origin).to_string(),
            )?;
        }
        hsw_insert::InsertType::Hook => {
            let (h_sk, h_lines, h_ext) = hsw_insert::hook_arm_calls(&r, &body, origin);
            run_sketch_extrude(&h_sk, &h_lines, &h_ext)?;
        }
    }
    Ok(hsw_insert::reply(&r, &body).to_string())
}

fn run_attach_goews_cleat(params: &Value) -> Result<String, PluginError> {
    let r = attach_goews_cleat::request(params).map_err(from_plan)?;
    let offs = attach_goews_cleat::cleat_offsets(r.columns);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (ci, du) in offs.iter().enumerate() {
            let (sk, lines, ext) = attach_goews_cleat::cleat_calls(
                &r,
                pick,
                &frame,
                *du,
                &format!("GOEWS cleat {}_{}", pi + 1, ci + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_goews_cleat::reply(&r).to_string())
}

fn run_goews_tile(params: &Value) -> Result<String, PluginError> {
    let r = goews_tile::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let out = commands::run(
        "solid.box",
        &goews_tile::base_plate_box(&r, origin).to_string(),
    )?;
    let body = created_body(&out, goews_tile::BODY);

    for (i, [cx, cy]) in goews_tile::cell_centers(&r, origin).iter().enumerate() {
        let (sk, lines, ext) = goews_tile::hex_cut_calls(&r, &body, *cx, *cy, i);
        run_sketch_extrude(&sk, &lines, &ext)?;
    }
    for screw in goews_tile::corner_screw_calls(&r, &body, origin) {
        commands::run("solid.cylinder", &screw.to_string())?;
    }
    Ok(goews_tile::reply(&r, &body).to_string())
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
