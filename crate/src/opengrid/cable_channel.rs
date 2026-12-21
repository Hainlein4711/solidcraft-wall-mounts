//! Standalone Underware-style cable channels in 28 mm openGrid increments on Z = 0.

use serde_json::{Value, json};

use super::common::{
    BoardProfile, OPENGRID_PITCH, PlanError, boolean, box_call, choice, field, integer, number,
    parse_board_profile, round,
};

pub const BODY: &str = "Underware Cable Channel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Straight,
    Elbow90,
    TJunction,
}

impl Shape {
    pub fn as_str(self) -> &'static str {
        match self {
            Shape::Straight => "straight",
            Shape::Elbow90 => "elbow-90",
            Shape::TJunction => "t-junction",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub shape: Shape,
    pub grid_length: usize,
    pub channel_width: f64,
    pub channel_height: f64,
    pub wall: f64,
    pub snap_lips: bool,
    pub board_profile: BoardProfile,
    pub clearance: f64,
    pub total_length: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let shape = match choice(
        params,
        "shape",
        "straight",
        &["straight", "elbow-90", "t-junction"],
    )?
    .as_str()
    {
        "elbow-90" => Shape::Elbow90,
        "t-junction" => Shape::TJunction,
        _ => Shape::Straight,
    };
    let grid_length = integer(params, "grid_length", 4, (2, 8))?;
    let channel_width = number(params, "channel_width", 20.0, (12.0, 45.0))?;
    let channel_height = number(params, "channel_height", 18.0, (10.0, 40.0))?;
    let wall = number(params, "wall", 2.4, (2.0, 5.0))?;
    let snap_lips = boolean(params, "snap_lips", true)?;
    let board_profile = parse_board_profile(params)?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let total_length = round((grid_length as f64) * OPENGRID_PITCH);

    Ok(Request {
        shape,
        grid_length,
        channel_width,
        channel_height,
        wall,
        snap_lips,
        board_profile,
        clearance,
        total_length,
    })
}

pub fn build_boxes(r: &Request, origin_x: f64) -> Vec<Value> {
    let w = round(r.channel_width + 2.0 * r.wall);
    let h = round(r.channel_height + r.wall);
    let t = r.wall;
    let l = r.total_length;

    let mut out = vec![
        // Main run floor along X
        box_call(Some(BODY), [origin_x, 0.0, 0.0], [l, w, t], None, None),
        // Front wall (Y = 0)
        box_call(
            None,
            [origin_x, 0.0, t],
            [l, t, r.channel_height],
            Some("join"),
            Some(BODY),
        ),
        // Back wall (Y = w - t)
        box_call(
            None,
            [origin_x, round(w - t), t],
            [l, t, r.channel_height],
            Some("join"),
            Some(BODY),
        ),
    ];

    if r.snap_lips {
        let lip = 1.8_f64.min(r.channel_width * 0.15);
        out.push(box_call(
            None,
            [origin_x, t, round(h - 2.0)],
            [l, lip, 2.0],
            Some("join"),
            Some(BODY),
        ));
        out.push(box_call(
            None,
            [origin_x, round(w - t - lip), round(h - 2.0)],
            [l, lip, 2.0],
            Some("join"),
            Some(BODY),
        ));
    }

    if r.shape == Shape::Elbow90 || r.shape == Shape::TJunction {
        let branch_l = round((l * 0.5).max(OPENGRID_PITCH * 2.0));
        let bx = if r.shape == Shape::Elbow90 {
            origin_x
        } else {
            round(origin_x + (l - w) / 2.0)
        };
        // Branch floor in +Y
        out.push(box_call(
            None,
            [bx, w, 0.0],
            [w, branch_l, t],
            Some("join"),
            Some(BODY),
        ));
        // Branch left/right walls
        out.push(box_call(
            None,
            [bx, w, t],
            [t, branch_l, r.channel_height],
            Some("join"),
            Some(BODY),
        ));
        out.push(box_call(
            None,
            [round(bx + w - t), w, t],
            [t, branch_l, r.channel_height],
            Some("join"),
            Some(BODY),
        ));
        // Cut opening in main back wall where branch meets it
        out.push(box_call(
            None,
            [round(bx + t), round(w - t - 0.2), t],
            [
                r.channel_width,
                round(t + 0.4),
                round(r.channel_height + 0.2),
            ],
            Some("cut"),
            Some(BODY),
        ));
    }

    out
}

pub fn mounting_hole_calls(r: &Request, body: &str, origin_x: f64) -> Vec<Value> {
    let w = round(r.channel_width + 2.0 * r.wall);
    let cy = round(w / 2.0);
    (0..r.grid_length)
        .map(|i| {
            let cx = round(origin_x + OPENGRID_PITCH * 0.5 + (i as f64) * OPENGRID_PITCH);
            json!({
                "base": [cx, cy, -0.2],
                "diameter": 4.2,
                "height": round(r.wall + 0.4),
                "axis": "Z",
                "operation": "cut",
                "targets": [body],
            })
        })
        .collect()
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "shape": r.shape.as_str(),
        "grid_length": r.grid_length,
        "total_length": r.total_length,
        "channel_width": r.channel_width,
        "channel_height": r.channel_height,
        "notes": [
            format!(
                "Created Underware {0} cable channel ({1} mm, {2}×28 mm cells).",
                r.shape.as_str(), r.total_length, r.grid_length
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_all_channel_shapes() {
        for s in ["straight", "elbow-90", "t-junction"] {
            let r = request(&json!({"shape": s, "grid_length": 4})).unwrap();
            assert_eq!(r.total_length, 112.0);
            assert!(build_boxes(&r, 0.0).len() >= 3);
            assert_eq!(mounting_hole_calls(&r, BODY, 0.0).len(), 4);
        }
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"shape": "bad"}),
            json!({"grid_length": 1}),
            json!({"snap_lips": "yes"}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
