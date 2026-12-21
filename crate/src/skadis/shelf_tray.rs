//! Standalone parametric SKÅDIS-compatible shelf / tray with clip slots or direct hooks.

use serde_json::{Value, json};

use super::common::{
    HookStyle, PITCH, PlanError, box_call, choice, clip_slot_cutout_polygon, field,
    flat_clip_polygon, hook_side_polygon, hook_thickness, number, round, sketch_plane_call,
    stabilizer_peg_polygon,
};

pub const BODY: &str = "Skadis Shelf Tray";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountStyle {
    ClipSlots,
    DirectHooks,
}

impl MountStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            MountStyle::ClipSlots => "clip-slots",
            MountStyle::DirectHooks => "direct-hooks",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub width: f64,
    pub depth: f64,
    pub back_height: f64,
    pub front_height: f64,
    pub wall: f64,
    pub back_wall: f64,
    pub mount_style: MountStyle,
    pub board_thickness: f64,
    pub clearance: f64,
    pub hook_t: f64,
    pub slot_w: f64,
    pub board_gap: f64,
    pub columns: usize,
}

pub fn columns_for_width(width: f64) -> usize {
    (((width - 16.0) / PITCH).floor() as isize + 1).clamp(1, 5) as usize
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let width = number(params, "width", 88.0, (40.0, 240.0))?;
    let depth = number(params, "depth", 55.0, (25.0, 120.0))?;
    let back_height = number(params, "back_height", 48.0, (30.0, 120.0))?;
    let front_height = number(params, "front_height", 22.0, (10.0, 80.0))?;
    let wall = number(params, "wall", 3.2, (2.4, 8.0))?;
    let mount_style = match choice(
        params,
        "mount_style",
        "clip-slots",
        &["clip-slots", "direct-hooks"],
    )?
    .as_str()
    {
        "direct-hooks" => MountStyle::DirectHooks,
        _ => MountStyle::ClipSlots,
    };
    let board_thickness = number(params, "board_thickness", 5.0, (3.5, 8.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 1.0))?;
    let hook_t = hook_thickness(clearance)?;
    let slot_w = round(hook_t + 2.0 * clearance);
    let board_gap = round(board_thickness + clearance);

    if front_height > back_height {
        return Err(field("front_height", "cannot exceed back_height"));
    }
    if width < 2.0 * wall + 20.0 {
        return Err(field(
            "width",
            "too narrow for the requested wall thickness",
        ));
    }
    if back_height < wall + 24.0 {
        return Err(field(
            "back_height",
            "must be at least wall + 24 mm for SKÅDIS mounting",
        ));
    }

    let back_wall = match mount_style {
        MountStyle::ClipSlots => round(wall.max(6.8)),
        MountStyle::DirectHooks => round(wall.max(4.0)),
    };
    if depth < back_wall + wall + 12.0 {
        return Err(field(
            "depth",
            "too shallow for the back wall and front lip",
        ));
    }

    let columns = columns_for_width(width);

    Ok(Request {
        width,
        depth,
        back_height,
        front_height,
        wall,
        back_wall,
        mount_style,
        board_thickness,
        clearance,
        hook_t,
        slot_w,
        board_gap,
        columns,
    })
}

pub fn column_xs(r: &Request, origin_x: f64) -> Vec<f64> {
    let cx = origin_x + r.width / 2.0;
    (0..r.columns)
        .map(|c| round(cx + (c as f64 - (r.columns - 1) as f64 / 2.0) * PITCH))
        .collect()
}

pub fn tray_box_calls(r: &Request, origin_x: f64) -> Vec<Value> {
    let w = r.width;
    let d = r.depth;
    let t = r.wall;
    let bw = r.back_wall;
    let inner_d = round(d - bw - t);

    vec![
        // Floor
        box_call(Some(BODY), [origin_x, 0.0, 0.0], [w, d, t], None, None),
        // Back wall at Y = d - bw .. d
        box_call(
            None,
            [origin_x, round(d - bw), t],
            [w, bw, round(r.back_height - t)],
            Some("join"),
            Some(BODY),
        ),
        // Front lip at Y = 0 .. t
        box_call(
            None,
            [origin_x, 0.0, t],
            [w, t, round(r.front_height - t)],
            Some("join"),
            Some(BODY),
        ),
        // Left side wall
        box_call(
            None,
            [origin_x, t, t],
            [t, inner_d, round(r.front_height - t)],
            Some("join"),
            Some(BODY),
        ),
        // Right side wall
        box_call(
            None,
            [round(origin_x + w - t), t, t],
            [t, inner_d, round(r.front_height - t)],
            Some("join"),
            Some(BODY),
        ),
    ]
}

/// Mounting Z center on the back face (`Y = depth`, normal `+Y`).
/// `x_dir = +Z` (up), `y_dir = +Y` (outward), extrude along `-X` (`u = [-1, 0, 0]`).
pub fn back_mount_z(r: &Request) -> f64 {
    round(r.back_height - 14.0)
}

pub fn clip_slot_calls(r: &Request, body: &str, cx: f64, idx: usize) -> (Value, Value, Value) {
    let z = back_mount_z(r);
    let x_start = round(cx + r.slot_w / 2.0);
    let sk = sketch_plane_call(
        [x_start, r.depth, z],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        &format!("Slot {}", idx + 1),
    );
    let lines = json!({
        "points": clip_slot_cutout_polygon(r.clearance),
        "closed": true,
    });
    let ext = json!({
        "distance": r.slot_w,
        "direction": "positive",
        "operation": "cut",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn direct_hook_calls(r: &Request, body: &str, cx: f64, idx: usize) -> (Value, Value, Value) {
    let z = back_mount_z(r);
    let x_start = round(cx + r.hook_t / 2.0);
    let sk = sketch_plane_call(
        [x_start, r.depth, z],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        &format!("Hook {}", idx + 1),
    );
    let lines = json!({
        "points": hook_side_polygon(r.board_gap, HookStyle::Reinforced),
        "closed": true,
    });
    let ext = json!({
        "distance": r.hook_t,
        "direction": "positive",
        "operation": "join",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn stabilizer_peg_calls(r: &Request, body: &str, cx: f64, idx: usize) -> (Value, Value, Value) {
    let z = round(back_mount_z(r) - 20.0);
    let x_start = round(cx + r.hook_t / 2.0);
    let sk = sketch_plane_call(
        [x_start, r.depth, z],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        &format!("Peg {}", idx + 1),
    );
    let lines = json!({
        "points": stabilizer_peg_polygon(r.board_thickness),
        "closed": true,
    });
    let ext = json!({
        "distance": r.hook_t,
        "direction": "positive",
        "operation": "join",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn flat_clip_calls(r: &Request, origin_x: f64, idx: usize) -> (Value, Value, Value, String) {
    let name = format!("Skadis Clip {}", idx + 1);
    let x = round(origin_x + r.width + 14.0 + (idx as f64) * 24.0);
    let sk = sketch_plane_call([x, 6.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &name);
    let lines = json!({
        "points": flat_clip_polygon(r.board_gap),
        "closed": true,
    });
    let ext = json!({
        "distance": r.hook_t,
        "direction": "positive",
        "operation": "new",
        "body_name": name,
    });
    (sk, lines, ext, name)
}

pub fn reply(r: &Request, body: &str, clip_bodies: &[String]) -> Value {
    json!({
        "body": body,
        "clip_bodies": clip_bodies,
        "columns": r.columns,
        "mount_style": r.mount_style.as_str(),
        "width": r.width,
        "depth": r.depth,
        "back_height": r.back_height,
        "front_height": r.front_height,
        "hook_thickness": r.hook_t,
        "notes": [
            format!(
                "Created {0}×{1}×{2} mm SKÅDIS shelf/tray ({3} columns, {4}).",
                r.width,
                r.depth,
                r.back_height,
                r.columns,
                r.mount_style.as_str()
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_tray_with_clips_and_direct_hooks() {
        let r = request(&json!({"width": 88.0, "mount_style": "clip-slots"})).unwrap();
        assert_eq!(r.columns, 2);
        assert_eq!(tray_box_calls(&r, 0.0).len(), 5);
        assert_eq!(column_xs(&r, 0.0), vec![24.0, 64.0]);

        let d = request(&json!({"width": 128.0, "mount_style": "direct-hooks"})).unwrap();
        assert_eq!(d.columns, 3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"width": 40.0, "front_height": 60.0, "back_height": 40.0}),
            json!({"width": 40.0, "depth": 25.0, "wall": 8.0}),
            json!({"back_height": 30.0, "wall": 8.0}),
            json!({"mount_style": "invalid"}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
