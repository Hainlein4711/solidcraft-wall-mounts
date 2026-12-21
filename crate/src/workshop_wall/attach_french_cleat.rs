//! 45° downward-beveled French Cleat hanger bar + optional lower plumb spacer joined onto flat faces.

use serde_json::{Value, json};

use super::common::{
    FaceFrame, Pick, PlanError, boolean, field, number, offset_point, parse_picks, round,
    sketch_plane_call,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub cleat_length: f64,
    pub cleat_thickness: f64,
    pub cleat_height: f64,
    pub lower_spacer: bool,
    pub spacer_offset: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let cleat_length = number(params, "cleat_length", 100.0, (30.0, 300.0))?;
    let cleat_thickness = number(params, "cleat_thickness", 15.0, (8.0, 25.0))?;
    let cleat_height = number(params, "cleat_height", 36.0, (20.0, 80.0))?;
    let lower_spacer = boolean(params, "lower_spacer", true)?;
    let spacer_offset = number(params, "spacer_offset", 60.0, (30.0, 200.0))?;
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    if cleat_height <= cleat_thickness + 2.0 {
        return Err(field(
            "cleat_height",
            "must exceed cleat_thickness by at least 2 mm for a 45° bevel",
        ));
    }

    Ok(Request {
        picks,
        cleat_length,
        cleat_thickness,
        cleat_height,
        lower_spacer,
        spacer_offset,
        angle,
    })
}

/// 45° French cleat hanger cross-section in `(x = v_up, y = n_out)`:
/// flat top at `+h/2`, 45° downward-pointing inner bevel on `-h/2` side.
pub fn cleat_polygon(r: &Request) -> Vec<[f64; 2]> {
    let top = round(r.cleat_height / 2.0);
    let bot = round(-r.cleat_height / 2.0);
    let bot_out = round(bot + r.cleat_thickness);
    let t = r.cleat_thickness;
    vec![[bot, -0.2], [top, -0.2], [top, t], [bot_out, t]]
}

pub fn spacer_polygon(r: &Request) -> Vec<[f64; 2]> {
    let half_h = 8.0;
    vec![
        [-half_h, -0.2],
        [half_h, -0.2],
        [half_h, r.cleat_thickness],
        [-half_h, r.cleat_thickness],
    ]
}

pub fn join_bar_calls(
    pick: &Pick,
    frame: &FaceFrame,
    dv: f64,
    length: f64,
    poly: &[[f64; 2]],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, 0.0, frame.v, dv);
    let half = length / 2.0;
    let origin = [
        center[0] - frame.u[0] * half,
        center[1] - frame.u[1] * half,
        center[2] - frame.u[2] * half,
    ];
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({ "points": poly, "closed": true });
    let ext = json!({
        "distance": round(length),
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn reply(r: &Request) -> Value {
    json!({
        "cleats": r.picks.len(),
        "spacers": if r.lower_spacer { r.picks.len() } else { 0 },
        "cleat_length": r.cleat_length,
        "cleat_thickness": r.cleat_thickness,
        "cleat_height": r.cleat_height,
        "notes": [
            format!(
                "Joined {0} 45° French Cleat hanger(s) ({1}×{2}×{3} mm).",
                r.picks.len(), r.cleat_length, r.cleat_height, r.cleat_thickness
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
    fn plans_french_cleat() {
        let r = request(&json!({"faces": [pick()], "cleat_length": 120.0})).unwrap();
        assert_eq!(cleat_polygon(&r).len(), 4);
        assert_eq!(reply(&r)["cleats"], 1);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "cleat_height": 20.0, "cleat_thickness": 20.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
