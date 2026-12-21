//! 28 mm pitch openGrid-compatible snap bosses joined onto picked flat faces.

use serde_json::{Value, json};

use super::common::{
    BoardProfile, FaceFrame, OPENGRID_PITCH, Pick, PlanError, SNAP_WIDTH, field, grid_offsets,
    integer, number, offset_point, parse_board_profile, parse_picks, round, sketch_plane_call,
    snap_side_polygon,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub board_profile: BoardProfile,
    pub columns: usize,
    pub rows: usize,
    pub clearance: f64,
    pub snap_w: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let board_profile = parse_board_profile(params)?;
    let columns = integer(params, "columns", 2, (1, 6))?;
    let rows = integer(params, "rows", 1, (1, 4))?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let snap_w = round(SNAP_WIDTH - 2.0 * clearance);
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        board_profile,
        columns,
        rows,
        clearance,
        snap_w,
        angle,
    })
}

pub fn snap_calls(
    r: &Request,
    pick: &Pick,
    frame: &FaceFrame,
    offset: [f64; 2],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, offset[0], frame.v, offset[1]);
    let half = r.snap_w / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({
        "points": snap_side_polygon(r.board_profile.thickness(), r.snap_w),
        "closed": true,
    });
    let ext = json!({
        "distance": r.snap_w,
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn reply(r: &Request) -> Value {
    let snaps = r.picks.len() * r.columns * r.rows;
    json!({
        "snaps": snaps,
        "board_profile": r.board_profile.as_str(),
        "board_thickness": r.board_profile.thickness(),
        "snap_width": r.snap_w,
        "columns": r.columns,
        "rows": r.rows,
        "pitch_mm": OPENGRID_PITCH,
        "notes": [
            format!(
                "Joined {snaps} openGrid-compatible snap(s) ({0} board, 28 mm pitch).",
                r.board_profile.as_str()
            )
        ]
    })
}

pub fn offsets(r: &Request) -> Vec<[f64; 2]> {
    grid_offsets(r.columns, r.rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Plate", "index": 0, "point": [150.0, 150.0, 10.0]})
    }

    #[test]
    fn plans_snaps() {
        let r = request(&json!({"faces": [pick()], "columns": 2, "rows": 2})).unwrap();
        assert_eq!(offsets(&r).len(), 4);
        assert_eq!(reply(&r)["snaps"], 4);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "board_profile": "bad"}),
            json!({"faces": [pick()], "columns": 9}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
