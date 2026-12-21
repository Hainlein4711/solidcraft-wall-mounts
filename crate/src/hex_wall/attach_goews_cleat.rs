//! GOEWS-compatible 45° downward-locking cleats joined onto picked flat faces (42 mm Gridfinity pitch).

use serde_json::{Value, json};

use super::common::{
    FaceFrame, GOEWS_PITCH_X, Pick, PlanError, field, integer, number, offset_point, parse_picks,
    round, sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub columns: usize,
    pub cleat_width: f64,
    pub cleat_depth: f64,
    pub cleat_height: f64,
    pub clearance: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 5))?;
    let cleat_width = number(params, "cleat_width", 24.0, (16.0, 36.0))?;
    let cleat_depth = number(params, "cleat_depth", 6.0, (4.0, 10.0))?;
    let cleat_height = number(params, "cleat_height", 16.0, (12.0, 24.0))?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        columns,
        cleat_width,
        cleat_depth,
        cleat_height,
        clearance,
        angle,
    })
}

pub fn cleat_polygon(r: &Request) -> Vec<[f64; 2]> {
    let top_x = round(r.cleat_height * 0.5);
    let bot_x = round(-r.cleat_height * 0.5);
    let gap = round(r.cleat_depth + r.clearance);
    let y_back = round(gap + 3.5);
    vec![
        [0.0, -0.2],
        [round(top_x + 3.0), -0.2],
        [top_x, 2.8],
        [top_x, y_back],
        [bot_x, y_back],
        [bot_x, gap],
        [0.0, gap],
    ]
}

pub fn cleat_offsets(columns: usize) -> Vec<f64> {
    (0..columns)
        .map(|c| round((c as f64 - (columns - 1) as f64 / 2.0) * GOEWS_PITCH_X))
        .collect()
}

pub fn cleat_calls(
    r: &Request,
    pick: &Pick,
    frame: &FaceFrame,
    du: f64,
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, du, frame.v, 0.0);
    let half = r.cleat_width / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({ "points": cleat_polygon(r), "closed": true });
    let ext = json!({
        "distance": r.cleat_width,
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn reply(r: &Request) -> Value {
    let count = r.picks.len() * r.columns;
    json!({
        "cleats": count,
        "columns": r.columns,
        "cleat_width": r.cleat_width,
        "cleat_depth": r.cleat_depth,
        "pitch_mm": GOEWS_PITCH_X,
        "notes": [
            format!(
                "Joined {count} GOEWS-compatible 45° cleat(s) on a 42 mm Gridfinity pitch."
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
    fn plans_goews_cleats() {
        let r = request(&json!({"faces": [pick()], "columns": 3})).unwrap();
        assert_eq!(cleat_offsets(r.columns), vec![-42.0, 0.0, 42.0]);
        assert_eq!(cleat_polygon(&r).len(), 7);
        assert_eq!(reply(&r)["cleats"], 3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "columns": 9}),
            json!({"faces": [pick()], "cleat_width": 5.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
