//! Parametric power-brick / USB hub cradle aligned to 28 mm openGrid cells.

use serde_json::{Value, json};

use super::common::{OPENGRID_PITCH, PlanError, boolean, box_call, field, integer, number, round};

pub const BODY: &str = "Power-Brick Cradle";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub brick_width: f64,
    pub brick_thickness: f64,
    pub grid_length: usize,
    pub wall: f64,
    pub open_ends: bool,
    pub clearance: f64,
    pub total_length: f64,
    pub outer_width: f64,
    pub flange_w: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let brick_width = number(params, "brick_width", 52.0, (25.0, 120.0))?;
    let brick_thickness = number(params, "brick_thickness", 30.0, (18.0, 65.0))?;
    let grid_length = integer(params, "grid_length", 3, (2, 8))?;
    let wall = number(params, "wall", 3.2, (2.4, 6.0))?;
    let open_ends = boolean(params, "open_ends", true)?;
    let clearance = number(params, "clearance", 0.3, (0.0, 0.8))?;
    let total_length = round((grid_length as f64) * OPENGRID_PITCH);
    let inner_w = brick_width + 2.0 * clearance;
    let outer_width = round(inner_w + 2.0 * wall);
    let flange_w = 14.0;

    Ok(Request {
        brick_width,
        brick_thickness,
        grid_length,
        wall,
        open_ends,
        clearance,
        total_length,
        outer_width,
        flange_w,
    })
}

pub fn build_boxes(r: &Request, origin_x: f64) -> Vec<Value> {
    let t = r.wall;
    let l = r.total_length;
    let w = r.outer_width;
    let h = round(r.brick_thickness + r.clearance + t);
    let fw = r.flange_w;

    let mut out = vec![
        // Floor
        box_call(Some(BODY), [origin_x, fw, 0.0], [l, w, t], None, None),
        // Left & right side walls
        box_call(
            None,
            [origin_x, fw, t],
            [l, t, round(h - t)],
            Some("join"),
            Some(BODY),
        ),
        box_call(
            None,
            [origin_x, round(fw + w - t), t],
            [l, t, round(h - t)],
            Some("join"),
            Some(BODY),
        ),
        // Left & right mounting flanges on Z = 0
        box_call(
            None,
            [origin_x, 0.0, 0.0],
            [l, round(fw + 0.2), t],
            Some("join"),
            Some(BODY),
        ),
        box_call(
            None,
            [origin_x, round(fw + w - 0.2), 0.0],
            [l, round(fw + 0.2), t],
            Some("join"),
            Some(BODY),
        ),
    ];

    if !r.open_ends {
        let stop_h = round((h - t) * 0.55);
        out.push(box_call(
            None,
            [origin_x, round(fw + t), t],
            [t, round(w - 2.0 * t), stop_h],
            Some("join"),
            Some(BODY),
        ));
        out.push(box_call(
            None,
            [round(origin_x + l - t), round(fw + t), t],
            [t, round(w - 2.0 * t), stop_h],
            Some("join"),
            Some(BODY),
        ));
    }

    out
}

pub fn flange_hole_calls(r: &Request, body: &str, origin_x: f64) -> Vec<Value> {
    let fw = r.flange_w;
    let ys = [round(fw / 2.0), round(fw + r.outer_width + fw / 2.0)];
    let mut out = Vec::with_capacity(r.grid_length * 2);
    for i in 0..r.grid_length {
        let cx = round(origin_x + OPENGRID_PITCH * 0.5 + (i as f64) * OPENGRID_PITCH);
        for cy in ys {
            out.push(json!({
                "base": [cx, cy, -0.2],
                "diameter": 4.2,
                "height": round(r.wall + 0.4),
                "axis": "Z",
                "operation": "cut",
                "targets": [body],
            }));
        }
    }
    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "grid_length": r.grid_length,
        "total_length": r.total_length,
        "brick_width": r.brick_width,
        "brick_thickness": r.brick_thickness,
        "open_ends": r.open_ends,
        "notes": [
            format!(
                "Created {0}×{1} mm power-brick cradle ({2}×28 mm openGrid cells).",
                r.brick_width, r.brick_thickness, r.grid_length
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_brick_cradle() {
        let r = request(&json!({"grid_length": 3, "open_ends": false})).unwrap();
        assert_eq!(r.total_length, 84.0);
        assert_eq!(build_boxes(&r, 0.0).len(), 7);
        assert_eq!(flange_hole_calls(&r, BODY, 0.0).len(), 6);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"brick_width": 10.0}),
            json!({"grid_length": 1}),
            json!({"open_ends": "yes"}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
