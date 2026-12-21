//! Euro-pegboard hooks (10×10 mm square holes, 38 mm pitch) joined onto picked flat faces.

use serde_json::{Value, json};

use super::common::{
    EURO_HOLE_SIZE, EURO_PITCH, FaceFrame, Pick, PlanError, boolean, field, grid_offsets, integer,
    number, offset_point, parse_picks, round, sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub columns: usize,
    pub rows: usize,
    pub panel_thickness: f64,
    pub stabilizer: bool,
    pub clearance: f64,
    pub hook_w: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 6))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let panel_thickness = number(params, "panel_thickness", 1.5, (1.0, 4.0))?;
    let stabilizer = boolean(params, "stabilizer", true)?;
    let clearance = number(params, "clearance", 0.25, (0.0, 0.8))?;
    let hook_w = round(EURO_HOLE_SIZE - 2.0 * clearance);
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        columns,
        rows,
        panel_thickness,
        stabilizer,
        clearance,
        hook_w,
        angle,
    })
}

pub fn hook_polygon(r: &Request) -> Vec<[f64; 2]> {
    let gap = round(r.panel_thickness + r.clearance);
    let y_back = round(gap + 3.0);
    vec![
        [0.0, -0.2],
        [4.0, -0.2],
        [4.0, y_back],
        [-5.0, y_back],
        [-5.0, gap],
        [0.0, gap],
    ]
}

pub fn peg_polygon(r: &Request) -> Vec<[f64; 2]> {
    let y_tip = round(r.panel_thickness + 2.0);
    vec![[-3.2, -0.2], [3.2, -0.2], [3.2, y_tip], [-3.2, y_tip]]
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
    let half = r.hook_w / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({ "points": poly, "closed": true });
    let ext = json!({
        "distance": r.hook_w,
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn hook_offsets(r: &Request) -> Vec<[f64; 2]> {
    grid_offsets(r.columns, r.rows, EURO_PITCH)
}

pub fn peg_offsets(r: &Request) -> Vec<[f64; 2]> {
    if !r.stabilizer {
        return Vec::new();
    }
    let v_bot = -((r.rows - 1) as f64 / 2.0) * EURO_PITCH - EURO_PITCH;
    (0..r.columns)
        .map(|c| {
            let du = (c as f64 - (r.columns - 1) as f64 / 2.0) * EURO_PITCH;
            [round(du), round(v_bot)]
        })
        .collect()
}

pub fn reply(r: &Request) -> Value {
    let hooks = r.picks.len() * r.columns * r.rows;
    let pegs = if r.stabilizer {
        r.picks.len() * r.columns
    } else {
        0
    };
    json!({
        "hooks": hooks,
        "stabilizers": pegs,
        "hook_width": r.hook_w,
        "pitch_mm": EURO_PITCH,
        "notes": [
            format!(
                "Joined {hooks} Euro-pegboard hook(s) and {pegs} stabilizer(s) (10×10 mm, 38 mm pitch)."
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
    fn plans_euro_hooks() {
        let r = request(&json!({"faces": [pick()], "columns": 2})).unwrap();
        assert_eq!(r.hook_w, 9.5);
        assert_eq!(hook_offsets(&r).len(), 2);
        assert_eq!(peg_offsets(&r).len(), 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "panel_thickness": 8.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
