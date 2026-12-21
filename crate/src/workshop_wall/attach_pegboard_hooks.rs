//! 1/4" imperial pegboard hooks (6.35 mm holes, 25.4 mm pitch) joined onto picked flat faces.

use serde_json::{Value, json};

use super::common::{
    FaceFrame, Pick, PlanError, boolean, field, grid_offsets, integer, number, offset_point,
    parse_picks, round, sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub columns: usize,
    pub rows: usize,
    pub hole_diameter: f64,
    pub board_thickness: f64,
    pub pitch: f64,
    pub stabilizer: bool,
    pub clearance: f64,
    pub pin_w: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 8))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let hole_diameter = number(params, "hole_diameter", 6.35, (4.5, 8.0))?;
    let board_thickness = number(params, "board_thickness", 6.35, (3.0, 10.0))?;
    let pitch = number(params, "pitch", 25.4, (20.0, 38.0))?;
    let stabilizer = boolean(params, "stabilizer", true)?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let pin_w = round(((hole_diameter - 2.0 * clearance) * 0.85).max(3.0));
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        columns,
        rows,
        hole_diameter,
        board_thickness,
        pitch,
        stabilizer,
        clearance,
        pin_w,
        angle,
    })
}

pub fn hook_polygon(r: &Request) -> Vec<[f64; 2]> {
    let gap = round(r.board_thickness + r.clearance);
    let y_back = round(gap + r.pin_w);
    let hw = round(r.pin_w / 2.0);
    vec![
        [-hw, -0.2],
        [hw, -0.2],
        [hw, y_back],
        [round(-hw - 5.0), y_back],
        [round(-hw - 5.0), gap],
        [-hw, gap],
    ]
}

pub fn pin_polygon(r: &Request) -> Vec<[f64; 2]> {
    let hw = round(r.pin_w / 2.0);
    let y_tip = round(r.board_thickness + 1.5);
    vec![[-hw, -0.2], [hw, -0.2], [hw, y_tip], [-hw, y_tip]]
}

pub fn hook_calls(
    r: &Request,
    pick: &Pick,
    frame: &FaceFrame,
    offset: [f64; 2],
    poly: &[[f64; 2]],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, offset[0], frame.v, offset[1]);
    let half = r.pin_w / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({ "points": poly, "closed": true });
    let ext = json!({
        "distance": r.pin_w,
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn hook_offsets(r: &Request) -> Vec<[f64; 2]> {
    grid_offsets(r.columns, r.rows, r.pitch)
}

pub fn pin_offsets(r: &Request) -> Vec<[f64; 2]> {
    if !r.stabilizer {
        return Vec::new();
    }
    let v_bot = -((r.rows - 1) as f64 / 2.0) * r.pitch - r.pitch;
    (0..r.columns)
        .map(|c| {
            let du = (c as f64 - (r.columns - 1) as f64 / 2.0) * r.pitch;
            [round(du), round(v_bot)]
        })
        .collect()
}

pub fn reply(r: &Request) -> Value {
    let hooks = r.picks.len() * r.columns * r.rows;
    let pins = if r.stabilizer {
        r.picks.len() * r.columns
    } else {
        0
    };
    json!({
        "hooks": hooks,
        "stabilizers": pins,
        "pin_width": r.pin_w,
        "pitch_mm": r.pitch,
        "notes": [
            format!(
                "Joined {hooks} pegboard hook(s) and {pins} alignment pin(s) ({0} mm pitch).",
                r.pitch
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
    fn plans_pegboard_hooks() {
        let r = request(&json!({"faces": [pick()], "columns": 2})).unwrap();
        assert_eq!(hook_offsets(&r).len(), 2);
        assert_eq!(pin_offsets(&r).len(), 2);
        assert_eq!(reply(&r)["hooks"], 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "hole_diameter": 2.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
