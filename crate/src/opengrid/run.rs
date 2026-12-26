//! openGrid & Underware Mounts for SolidCraft.
use crate::component::craft::plugin::commands;
use crate::component::craft::plugin::types::{FieldFailure, PluginError};
use crate::names;
use serde_json::{Value, json};

use super::attach_snap;
use super::brick_cradle;
use super::cable_channel;
use super::common::{self, FaceFrame, PlanError, rotated_frame};
use super::multiconnect_slot;

/// Runs one of this wall system's entries, or gives `None` for an entry of another system.
pub fn execute(entry: &str, params: &Value) -> Option<Result<String, PluginError>> {
    Some(match entry {
        "attach-snap" => run_attach_snap(params),
        "multiconnect-slot" => run_multiconnect_slot(params),
        "cable-channel" => run_cable_channel(params),
        "brick-cradle" => run_brick_cradle(params),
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

fn run_attach_snap(params: &Value) -> Result<String, PluginError> {
    let r = attach_snap::request(params).map_err(from_plan)?;
    let offs = attach_snap::offsets(&r);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (si, off) in offs.iter().enumerate() {
            let (sk, lines, ext) = attach_snap::snap_calls(
                &r,
                pick,
                &frame,
                *off,
                &format!("openGrid snap {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_snap::reply(&r).to_string())
}

fn run_multiconnect_slot(params: &Value) -> Result<String, PluginError> {
    let r = multiconnect_slot::request(params).map_err(from_plan)?;
    let offs = multiconnect_slot::offsets(&r);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (si, off) in offs.iter().enumerate() {
            let (sk, lines, ext) = multiconnect_slot::slot_calls(
                &r,
                pick,
                &frame,
                *off,
                &format!("Multiconnect slot {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }

    let mut snap_bodies = Vec::new();
    if r.generate_snaps {
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let total = r.picks.len() * offs.len();
        for i in 0..total {
            let (sk, lines, ext, fallback) = multiconnect_slot::flat_snap_calls(&r, origin, i);
            let out = run_sketch_extrude(&sk, &lines, &ext)?;
            snap_bodies.push(created_body(&out, &fallback));
        }
    }
    Ok(multiconnect_slot::reply(&r, &snap_bodies).to_string())
}

fn run_cable_channel(params: &Value) -> Result<String, PluginError> {
    let r = cable_channel::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let boxes = cable_channel::build_boxes(&r, origin);
    let mut body = cable_channel::BODY.to_string();
    for (i, b) in boxes.iter().enumerate() {
        let mut call = b.clone();
        if i > 0 {
            call["targets"] = json!([body]);
        }
        let out = commands::run("solid.box", &call.to_string())?;
        if i == 0 {
            body = created_body(&out, cable_channel::BODY);
        }
    }
    for hole in cable_channel::mounting_hole_calls(&r, &body, origin) {
        commands::run("solid.cylinder", &hole.to_string())?;
    }
    Ok(cable_channel::reply(&r, &body).to_string())
}

fn run_brick_cradle(params: &Value) -> Result<String, PluginError> {
    let r = brick_cradle::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let boxes = brick_cradle::build_boxes(&r, origin);
    let mut body = brick_cradle::BODY.to_string();
    for (i, b) in boxes.iter().enumerate() {
        let mut call = b.clone();
        if i > 0 {
            call["targets"] = json!([body]);
        }
        let out = commands::run("solid.box", &call.to_string())?;
        if i == 0 {
            body = created_body(&out, brick_cradle::BODY);
        }
    }
    for hole in brick_cradle::flange_hole_calls(&r, &body, origin) {
        commands::run("solid.cylinder", &hole.to_string())?;
    }
    Ok(brick_cradle::reply(&r, &body).to_string())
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
