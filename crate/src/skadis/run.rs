//! Skadis Mounts for SolidCraft: parametric IKEA SKÅDIS-compatible pegboard attachments.
use crate::component::craft::plugin::commands;
use crate::component::craft::plugin::types::{FieldFailure, PluginError};
use crate::names;
use serde_json::{Value, json};

use super::attach_clip_mount;
use super::attach_hooks;
use super::common::{self, FaceFrame, PITCH, PlanError, hook_side_polygon, rotated_frame, round};
use super::hook;
use super::shelf_tray;

/// Runs one of this wall system's entries, or gives `None` for an entry of another system.
pub fn execute(entry: &str, params: &Value) -> Option<Result<String, PluginError>> {
    Some(match entry {
        "attach-skadis-hooks" => run_attach_hooks(params),
        "attach-skadis-clip-mount" => run_attach_clip_mount(params),
        "skadis-hook" => run_hook(params),
        "skadis-shelf-tray" => run_shelf_tray(params),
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

fn run_attach_hooks(params: &Value) -> Result<String, PluginError> {
    let r = attach_hooks::request(params).map_err(from_plan)?;
    let hook_poly = attach_hooks::build_hook_poly(&r);
    let peg_poly = attach_hooks::build_peg_poly(&r);
    let hooks_offs = attach_hooks::hook_offsets(r.columns, r.rows);
    let stabs_offs = attach_hooks::stabilizer_offsets(r.columns, r.rows, r.stabilizer);

    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (hi, off) in hooks_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_hooks::join_sketch_calls(
                pick,
                &frame,
                *off,
                r.hook_t,
                &hook_poly,
                &format!("Skadis hook {}_{}", pi + 1, hi + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
        for (si, off) in stabs_offs.iter().enumerate() {
            let (sk, lines, ext) = attach_hooks::join_sketch_calls(
                pick,
                &frame,
                *off,
                r.hook_t,
                &peg_poly,
                &format!("Skadis peg {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }
    Ok(attach_hooks::reply(&r).to_string())
}

fn run_attach_clip_mount(params: &Value) -> Result<String, PluginError> {
    let r = attach_clip_mount::request(params).map_err(from_plan)?;
    let offs = attach_clip_mount::grid_offsets(&r);
    for (pi, pick) in r.picks.iter().enumerate() {
        let (n, x, y) = flat_face_frame(&pick.body, pick.index, "faces")?;
        let (u, v) = rotated_frame(x, y, r.angle);
        let frame = FaceFrame { u, v, n };
        for (si, off) in offs.iter().enumerate() {
            let (sk, lines, ext) = attach_clip_mount::slot_cut_calls(
                &r,
                pick,
                &frame,
                *off,
                &format!("Skadis slot {}_{}", pi + 1, si + 1),
            );
            run_sketch_extrude(&sk, &lines, &ext)?;
        }
    }

    let mut clip_bodies = Vec::new();
    if r.generate_clips {
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let total = r.picks.len() * offs.len();
        for i in 0..total {
            let (sk, lines, ext, fallback) = attach_clip_mount::flat_clip_calls(&r, origin, i);
            let out = run_sketch_extrude(&sk, &lines, &ext)?;
            clip_bodies.push(created_body(&out, &fallback));
        }
    }
    Ok(attach_clip_mount::reply(&r, &clip_bodies).to_string())
}

fn run_hook(params: &Value) -> Result<String, PluginError> {
    let r = hook::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let body = match r.hook_type {
        hook::HookType::JHook | hook::HookType::LHook => {
            let (sk, lines, ext) = hook::single_hook_calls(&r, origin);
            let out = run_sketch_extrude(&sk, &lines, &ext)?;
            created_body(&out, hook::BODY)
        }
        hook::HookType::DoubleProng => {
            let base_reply = commands::run(
                "solid.box",
                &hook::double_prong_backplate_box(&r, origin).to_string(),
            )?;
            let body = created_body(&base_reply, hook::BODY);
            let bar_w = round(r.prong_spacing + 2.0 * r.arm_thickness);
            let prong_poly = hook::double_prong_side_polygon(&r);
            let prong_xs = [round(origin + r.arm_thickness), round(origin + bar_w)];
            for (i, px) in prong_xs.iter().enumerate() {
                let sk = common::sketch_plane_call(
                    [*px, 0.2, 0.0],
                    [0.0, -1.0, 0.0],
                    [0.0, 0.0, 1.0],
                    &format!("Prong {}", i + 1),
                );
                let lines = json!({ "points": prong_poly, "closed": true });
                let ext = json!({
                    "distance": round(r.arm_thickness),
                    "direction": "positive",
                    "operation": "join",
                    "targets": [body],
                });
                run_sketch_extrude(&sk, &lines, &ext)?;
            }
            let hook_poly = hook_side_polygon(r.board_gap, common::HookStyle::Reinforced);
            let top_z = if r.stabilizer { 44.0 } else { 10.0 };
            for (i, hx) in hook::double_prong_hook_xs(bar_w, origin, r.hook_t)
                .iter()
                .enumerate()
            {
                let sk = common::sketch_plane_call(
                    [round(hx + r.hook_t), round(r.arm_thickness), top_z],
                    [0.0, 0.0, 1.0],
                    [0.0, 1.0, 0.0],
                    &format!("Back hook {}", i + 1),
                );
                let lines = json!({ "points": hook_poly, "closed": true });
                let ext = json!({
                    "distance": r.hook_t,
                    "direction": "positive",
                    "operation": "join",
                    "targets": [body],
                });
                run_sketch_extrude(&sk, &lines, &ext)?;
            }
            if r.stabilizer {
                let peg_poly = common::stabilizer_peg_polygon(r.board_thickness);
                let peg_xs = if bar_w >= 52.0 {
                    vec![round(origin + bar_w / 2.0 - r.hook_t / 2.0)]
                } else {
                    hook::double_prong_hook_xs(bar_w, origin, r.hook_t)
                };
                for (i, px) in peg_xs.iter().enumerate() {
                    let sk = common::sketch_plane_call(
                        [round(px + r.hook_t), round(r.arm_thickness), 4.0],
                        [0.0, 0.0, 1.0],
                        [0.0, 1.0, 0.0],
                        &format!("Back peg {}", i + 1),
                    );
                    let lines = json!({ "points": peg_poly, "closed": true });
                    let ext = json!({
                        "distance": r.hook_t,
                        "direction": "positive",
                        "operation": "join",
                        "targets": [body],
                    });
                    run_sketch_extrude(&sk, &lines, &ext)?;
                }
            }
            body
        }
    };
    Ok(hook::reply(&r, &body).to_string())
}

fn run_shelf_tray(params: &Value) -> Result<String, PluginError> {
    let r = shelf_tray::request(params).map_err(from_plan)?;
    let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
    let boxes = shelf_tray::tray_box_calls(&r, origin);
    let mut body = shelf_tray::BODY.to_string();
    for (i, b) in boxes.iter().enumerate() {
        let mut call = b.clone();
        if i > 0 {
            call["targets"] = json!([body]);
        }
        let out = commands::run("solid.box", &call.to_string())?;
        if i == 0 {
            body = created_body(&out, shelf_tray::BODY);
        }
    }

    let col_xs = shelf_tray::column_xs(&r, origin);
    let mut clip_bodies = Vec::new();
    match r.mount_style {
        shelf_tray::MountStyle::ClipSlots => {
            for (i, cx) in col_xs.iter().enumerate() {
                let (sk, lines, ext) = shelf_tray::clip_slot_calls(&r, &body, *cx, i);
                run_sketch_extrude(&sk, &lines, &ext)?;
                let (c_sk, c_lines, c_ext, fallback) = shelf_tray::flat_clip_calls(&r, origin, i);
                let out = run_sketch_extrude(&c_sk, &c_lines, &c_ext)?;
                clip_bodies.push(created_body(&out, &fallback));
            }
        }
        shelf_tray::MountStyle::DirectHooks => {
            for (i, cx) in col_xs.iter().enumerate() {
                let (sk, lines, ext) = shelf_tray::direct_hook_calls(&r, &body, *cx, i);
                run_sketch_extrude(&sk, &lines, &ext)?;
            }
            if r.back_height >= 42.0 && col_xs.len() >= 2 {
                for (i, w) in col_xs.windows(2).enumerate() {
                    let mx = round(w[0] + PITCH / 2.0);
                    let (sk, lines, ext) = shelf_tray::stabilizer_peg_calls(&r, &body, mx, i);
                    run_sketch_extrude(&sk, &lines, &ext)?;
                }
            }
        }
    }
    Ok(shelf_tray::reply(&r, &body, &clip_bodies).to_string())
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
