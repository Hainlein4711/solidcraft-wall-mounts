//! Standalone HSW-compatible 20 mm hex inserts on Z = 0 (hollow, screw mount, or J-hook).

use serde_json::{Value, json};

use super::common::{
    HSW_INSERT_FLAT_TO_FLAT, HSW_WALL_FLAT_TO_FLAT, PlanError, choice, field, hex_polygon, number,
    round, sketch_plane_call,
};

pub const BODY: &str = "HSW Hex Insert";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertType {
    Hollow,
    Screw,
    Hook,
}

impl InsertType {
    pub fn as_str(self) -> &'static str {
        match self {
            InsertType::Hollow => "hollow",
            InsertType::Screw => "screw",
            InsertType::Hook => "hook",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub insert_type: InsertType,
    pub wall_depth: f64,
    pub bore_diameter: f64,
    pub arm_length: f64,
    pub clearance: f64,
    pub outer_f2f: f64,
    pub flange_f2f: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let insert_type = match choice(
        params,
        "insert_type",
        "hollow",
        &["hollow", "screw", "hook"],
    )?
    .as_str()
    {
        "screw" => InsertType::Screw,
        "hook" => InsertType::Hook,
        _ => InsertType::Hollow,
    };
    let wall_depth = number(params, "wall_depth", 8.0, (5.0, 15.0))?;
    let bore_diameter = number(params, "bore_diameter", 4.2, (2.5, 10.0))?;
    let arm_length = number(params, "arm_length", 30.0, (12.0, 80.0))?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let outer_f2f = round(HSW_WALL_FLAT_TO_FLAT - 2.0 * clearance);
    let flange_f2f = round(outer_f2f + 2.0);

    Ok(Request {
        insert_type,
        wall_depth,
        bore_diameter,
        arm_length,
        clearance,
        outer_f2f,
        flange_f2f,
    })
}

pub fn base_plug_calls(r: &Request, origin_x: f64) -> (Value, Value, Value) {
    let cx = round(origin_x + r.flange_f2f / 2.0 + 2.0);
    let cy = round(r.flange_f2f / 2.0 + 2.0);
    let sk = sketch_plane_call([cx, cy, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], "Base plug");
    let lines = json!({ "points": hex_polygon(0.0, 0.0, r.outer_f2f), "closed": true });
    let ext = json!({
        "distance": r.wall_depth,
        "direction": "positive",
        "operation": "new",
        "body_name": BODY,
    });
    (sk, lines, ext)
}

pub fn flange_calls(r: &Request, body: &str, origin_x: f64) -> (Value, Value, Value) {
    let cx = round(origin_x + r.flange_f2f / 2.0 + 2.0);
    let cy = round(r.flange_f2f / 2.0 + 2.0);
    let sk = sketch_plane_call(
        [cx, cy, r.wall_depth],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        "Front flange",
    );
    let lines = json!({ "points": hex_polygon(0.0, 0.0, r.flange_f2f), "closed": true });
    let ext = json!({
        "distance": 2.0,
        "direction": "positive",
        "operation": "join",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn hollow_cut_calls(r: &Request, body: &str, origin_x: f64) -> (Value, Value, Value) {
    let cx = round(origin_x + r.flange_f2f / 2.0 + 2.0);
    let cy = round(r.flange_f2f / 2.0 + 2.0);
    let sk = sketch_plane_call(
        [cx, cy, -0.2],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        "Inner hex",
    );
    let lines = json!({
        "points": hex_polygon(0.0, 0.0, HSW_INSERT_FLAT_TO_FLAT),
        "closed": true,
    });
    let ext = json!({
        "distance": round(r.wall_depth + 2.4),
        "direction": "positive",
        "operation": "cut",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn screw_cut_call(r: &Request, body: &str, origin_x: f64) -> Value {
    let cx = round(origin_x + r.flange_f2f / 2.0 + 2.0);
    let cy = round(r.flange_f2f / 2.0 + 2.0);
    json!({
        "base": [cx, cy, -0.2],
        "diameter": r.bore_diameter,
        "height": round(r.wall_depth + 2.4),
        "axis": "Z",
        "operation": "cut",
        "targets": [body],
    })
}

pub fn hook_arm_calls(r: &Request, body: &str, origin_x: f64) -> (Value, Value, Value) {
    let cx = round(origin_x + r.flange_f2f / 2.0 + 2.0);
    let cy = round(r.flange_f2f / 2.0 + 2.0);
    let arm_w = 6.0;
    let z0 = round(r.wall_depth + 1.8);
    let sk = sketch_plane_call(
        [round(cx - arm_w / 2.0), cy, z0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        "Hook arm",
    );
    let l = r.arm_length;
    let pts = vec![
        [-4.0, 0.0],
        [4.0, 0.0],
        [4.0, round(l)],
        [-7.0, round(l)],
        [-7.0, round(l - 4.0)],
        [-1.0, round(l - 4.0)],
        [-1.0, 5.0],
        [-4.0, 5.0],
    ];
    let lines = json!({ "points": pts, "closed": true });
    let ext = json!({
        "distance": arm_w,
        "direction": "positive",
        "operation": "join",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "insert_type": r.insert_type.as_str(),
        "outer_flat_to_flat": r.outer_f2f,
        "wall_depth": r.wall_depth,
        "notes": [
            format!(
                "Created HSW-compatible {0} insert ({1} mm flat-to-flat, {2} mm depth).",
                r.insert_type.as_str(), r.outer_f2f, r.wall_depth
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_all_insert_variants() {
        for kind in ["hollow", "screw", "hook"] {
            let r = request(&json!({"insert_type": kind})).unwrap();
            assert_eq!(r.outer_f2f, 19.6);
            assert_eq!(reply(&r, BODY)["insert_type"], kind);
        }
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"insert_type": "bad"}),
            json!({"wall_depth": 2.0}),
            json!({"clearance": 1.5}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
