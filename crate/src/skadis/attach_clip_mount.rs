//! Two-piece support-free SKÅDIS clip slots cut into picked faces + flat-printed clips on Z = 0.

use serde_json::{Value, json};

use super::attach_hooks::hook_offsets;
use super::common::{
    FRONT_WALL, FaceFrame, HEAD_DEPTH, PITCH, Pick, PlanError, SLOT_WIDTH, boolean,
    clip_slot_cutout_polygon, field, flat_clip_polygon, hook_thickness, integer, number,
    offset_point, parse_picks, round, sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub columns: usize,
    pub rows: usize,
    pub board_thickness: f64,
    pub clearance: f64,
    pub hook_t: f64,
    pub slot_w: f64,
    pub slot_depth: f64,
    pub board_gap: f64,
    pub generate_clips: bool,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 6))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let board_thickness = number(params, "board_thickness", 5.0, (3.5, 8.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 1.0))?;
    let hook_t = hook_thickness(clearance)?;
    let slot_w = round(hook_t + 2.0 * clearance);
    let slot_depth = round(FRONT_WALL + HEAD_DEPTH + clearance);
    let board_gap = round(board_thickness + clearance);
    let generate_clips = boolean(params, "generate_clips", true)?;
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        columns,
        rows,
        board_thickness,
        clearance,
        hook_t,
        slot_w,
        slot_depth,
        board_gap,
        generate_clips,
        angle,
    })
}

pub fn slot_cut_calls(
    r: &Request,
    pick: &Pick,
    frame: &FaceFrame,
    offset: [f64; 2],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, offset[0], frame.v, offset[1]);
    let half = r.slot_w / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({
        "points": clip_slot_cutout_polygon(r.clearance),
        "closed": true,
    });
    let ext = json!({
        "distance": r.slot_w,
        "direction": "positive",
        "operation": "cut",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn flat_clip_calls(r: &Request, origin_x: f64, index: usize) -> (Value, Value, Value, String) {
    let name = format!("Skadis Clip {}", index + 1);
    let x = round(origin_x + 6.0 + (index as f64) * 24.0);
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

pub fn grid_offsets(r: &Request) -> Vec<[f64; 2]> {
    hook_offsets(r.columns, r.rows)
}

pub fn reply(r: &Request, clip_bodies: &[String]) -> Value {
    let slots = r.picks.len() * r.columns * r.rows;
    json!({
        "slots": slots,
        "clips_generated": clip_bodies.len(),
        "clip_bodies": clip_bodies,
        "columns": r.columns,
        "rows": r.rows,
        "slot_width": r.slot_w,
        "slot_depth": r.slot_depth,
        "hook_thickness": r.hook_t,
        "board_gap": r.board_gap,
        "pitch_mm": PITCH,
        "notes": [
            format!(
                "Cut {slots} support-free locking clip slot(s) (nominal {0} mm SKÅDIS slot) and generated {1} flat-printed clip(s) on Z = 0.",
                SLOT_WIDTH,
                clip_bodies.len()
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Plate", "index": 0, "point": [150.0, 150.0, 10.0]})
    }

    #[test]
    fn plans_slots_and_flat_clips() {
        let r = request(&json!({"faces": [pick()], "columns": 2, "rows": 1})).unwrap();
        assert_eq!(r.slot_w, 5.0);
        assert_eq!(r.slot_depth, 5.25);
        assert_eq!(grid_offsets(&r).len(), 2);
        let (_, _, ext, name) = flat_clip_calls(&r, 300.0, 0);
        assert_eq!(name, "Skadis Clip 1");
        assert_eq!(ext["operation"], "new");
        let rep = reply(&r, &["Skadis Clip 1".into(), "Skadis Clip 2".into()]);
        assert_eq!(rep["slots"], 2);
        assert_eq!(rep["clips_generated"], 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "columns": 9}),
            json!({"faces": [pick()], "generate_clips": "yes"}),
            json!({"faces": [pick()], "clearance": 2.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
