//! Standalone printable 45° French Cleat wall rail (+ optional matching hanger rail) on Z = 0.

use serde_json::{Value, json};

use super::common::{PlanError, boolean, field, integer, number, round, sketch_plane_call};

pub const WALL_BODY: &str = "French Cleat Wall Rail";
pub const HANGER_BODY: &str = "French Cleat Hanger Rail";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub length: f64,
    pub thickness: f64,
    pub height: f64,
    pub screw_holes: usize,
    pub screw_diameter: f64,
    pub countersink: bool,
    pub include_hanger: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let length = number(params, "length", 180.0, (60.0, 300.0))?;
    let thickness = number(params, "thickness", 15.0, (8.0, 25.0))?;
    let height = number(params, "height", 40.0, (24.0, 80.0))?;
    let screw_holes = integer(params, "screw_holes", 3, (2, 6))?;
    let screw_diameter = number(params, "screw_diameter", 5.0, (3.5, 8.0))?;
    let countersink = boolean(params, "countersink", true)?;
    let include_hanger = boolean(params, "include_hanger", true)?;

    if height <= thickness + 4.0 {
        return Err(field("height", "must exceed thickness by at least 4 mm"));
    }

    Ok(Request {
        length,
        thickness,
        height,
        screw_holes,
        screw_diameter,
        countersink,
        include_hanger,
    })
}

pub fn wall_rail_calls(r: &Request, origin_x: f64) -> (Value, Value, Value) {
    let sk = sketch_plane_call(
        [origin_x, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        WALL_BODY,
    );
    let pts = vec![
        [0.0, 0.0],
        [r.thickness, 0.0],
        [r.thickness, r.height],
        [0.0, round(r.height - r.thickness)],
    ];
    let lines = json!({ "points": pts, "closed": true });
    let ext = json!({
        "distance": r.length,
        "direction": "positive",
        "operation": "new",
        "body_name": WALL_BODY,
    });
    (sk, lines, ext)
}

pub fn hanger_rail_calls(r: &Request, origin_x: f64) -> (Value, Value, Value) {
    let y0 = round(r.thickness + 10.0);
    let sk = sketch_plane_call(
        [origin_x, y0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        HANGER_BODY,
    );
    let pts = vec![
        [0.0, 0.0],
        [r.thickness, r.thickness],
        [r.thickness, r.height],
        [0.0, r.height],
    ];
    let lines = json!({ "points": pts, "closed": true });
    let ext = json!({
        "distance": r.length,
        "direction": "positive",
        "operation": "new",
        "body_name": HANGER_BODY,
    });
    (sk, lines, ext)
}

pub fn screw_hole_calls(r: &Request, body: &str, origin_x: f64) -> Vec<Value> {
    let margin = 18.0_f64.min(r.length * 0.2);
    let span = r.length - 2.0 * margin;
    let z_hole = round((r.height - r.thickness) * 0.5);
    let mut out = Vec::new();
    for i in 0..r.screw_holes {
        let frac = if r.screw_holes == 1 {
            0.5
        } else {
            (i as f64) / ((r.screw_holes - 1) as f64)
        };
        let cx = round(origin_x + margin + frac * span);
        out.push(json!({
            "base": [cx, -0.2, z_hole],
            "diameter": r.screw_diameter,
            "height": round(r.thickness + 0.4),
            "axis": "Y",
            "operation": "cut",
            "targets": [body],
        }));
        if r.countersink {
            let cs_d = round(r.screw_diameter * 1.9);
            let cs_h = round((cs_d - r.screw_diameter) / 2.0 + 0.2);
            out.push(json!({
                "base": [cx, round(r.thickness - cs_h + 0.2), z_hole],
                "diameter": r.screw_diameter,
                "top_diameter": cs_d,
                "height": cs_h,
                "axis": "Y",
                "operation": "cut",
                "targets": [body],
            }));
        }
    }
    out
}

pub fn reply(r: &Request, wall_body: &str, hanger_body: Option<&str>) -> Value {
    json!({
        "wall_body": wall_body,
        "hanger_body": hanger_body,
        "length": r.length,
        "thickness": r.thickness,
        "height": r.height,
        "screw_holes": r.screw_holes,
        "notes": [
            format!(
                "Created {0} mm 45° French Cleat wall rail ({1} screw holes).",
                r.length, r.screw_holes
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_french_cleat_rail() {
        let r = request(&json!({"length": 180.0, "include_hanger": true})).unwrap();
        assert_eq!(screw_hole_calls(&r, WALL_BODY, 0.0).len(), 6);
        assert_eq!(reply(&r, WALL_BODY, Some(HANGER_BODY))["screw_holes"], 3);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"length": 20.0}),
            json!({"height": 24.0, "thickness": 22.0}),
            json!({"screw_holes": 1}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
