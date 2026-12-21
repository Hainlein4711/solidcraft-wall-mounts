//! Support-free Multiconnect slots cut into picked faces + flat-printed snap connectors on Z = 0.

use serde_json::{Value, json};

use super::common::{
    BoardProfile, FaceFrame, OPENGRID_PITCH, Pick, PlanError, boolean, field,
    flat_snap_connector_polygon, grid_offsets, integer, multiconnect_slot_polygon, number,
    offset_point, parse_board_profile, parse_picks, round, sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub board_profile: BoardProfile,
    pub columns: usize,
    pub rows: usize,
    pub generate_snaps: bool,
    pub clearance: f64,
    pub slot_w: f64,
    pub conn_t: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 6))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let board_profile = parse_board_profile(params)?;
    let generate_snaps = boolean(params, "generate_snaps", true)?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let conn_t = round(6.0 - 2.0 * clearance);
    let slot_w = round(conn_t + 2.0 * clearance);
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        board_profile,
        columns,
        rows,
        generate_snaps,
        clearance,
        slot_w,
        conn_t,
        angle,
    })
}

pub fn slot_calls(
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
        "points": multiconnect_slot_polygon(r.clearance),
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

pub fn flat_snap_calls(r: &Request, origin_x: f64, idx: usize) -> (Value, Value, Value, String) {
    let name = format!("openGrid Snap {}", idx + 1);
    let x = round(origin_x + 6.0 + (idx as f64) * 24.0);
    let sk = sketch_plane_call([x, 6.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], &name);
    let lines = json!({
        "points": flat_snap_connector_polygon(r.board_profile.thickness()),
        "closed": true,
    });
    let ext = json!({
        "distance": r.conn_t,
        "direction": "positive",
        "operation": "new",
        "body_name": name,
    });
    (sk, lines, ext, name)
}

pub fn offsets(r: &Request) -> Vec<[f64; 2]> {
    grid_offsets(r.columns, r.rows)
}

pub fn reply(r: &Request, snap_bodies: &[String]) -> Value {
    let slots = r.picks.len() * r.columns * r.rows;
    json!({
        "slots": slots,
        "snaps_generated": snap_bodies.len(),
        "snap_bodies": snap_bodies,
        "board_profile": r.board_profile.as_str(),
        "pitch_mm": OPENGRID_PITCH,
        "notes": [
            format!(
                "Cut {slots} Multiconnect slot(s) and generated {0} flat-printed openGrid snap(s).",
                snap_bodies.len()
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
    fn plans_multiconnect_slots() {
        let r = request(&json!({"faces": [pick()], "columns": 2})).unwrap();
        assert_eq!(offsets(&r).len(), 2);
        let rep = reply(&r, &["openGrid Snap 1".into(), "openGrid Snap 2".into()]);
        assert_eq!(rep["slots"], 2);
        assert_eq!(rep["snaps_generated"], 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "generate_snaps": "nope"}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
