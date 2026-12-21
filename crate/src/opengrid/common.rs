//! Shared validation, face-frame math, and 28 mm openGrid / Multiconnect geometry primitives.

use serde_json::{Value, json};

pub const OPENGRID_PITCH: f64 = 28.0;
pub const FULL_BOARD_THICKNESS: f64 = 6.8;
pub const LITE_BOARD_THICKNESS: f64 = 4.0;
pub const SNAP_WIDTH: f64 = 21.0;
pub const FRONT_WALL: f64 = 2.4;
pub const HEAD_DEPTH: f64 = 2.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardProfile {
    Full,
    Lite,
}

impl BoardProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            BoardProfile::Full => "full",
            BoardProfile::Lite => "lite",
        }
    }

    pub fn thickness(self) -> f64 {
        match self {
            BoardProfile::Full => FULL_BOARD_THICKNESS,
            BoardProfile::Lite => LITE_BOARD_THICKNESS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Field { field: &'static str, reason: String },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    let r = (v * 1e6).round() / 1e6;
    if r == 0.0 { 0.0 } else { r }
}

pub fn rounded(a: [f64; 3]) -> [f64; 3] {
    a.map(round)
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn integer(
    params: &Value,
    key: &'static str,
    default: i64,
    range: (i64, i64),
) -> Result<usize, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default as usize),
        Some(v) => {
            let n = v
                .as_i64()
                .ok_or_else(|| field(key, "must be a whole number"))?;
            if n >= range.0 && n <= range.1 {
                Ok(n as usize)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field(key, "must be a string"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(
                    key,
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

pub fn parse_board_profile(params: &Value) -> Result<BoardProfile, PlanError> {
    match choice(params, "board_profile", "full", &["full", "lite"])?.as_str() {
        "lite" => Ok(BoardProfile::Lite),
        _ => Ok(BoardProfile::Full),
    }
}

pub fn origin_x(measure: &Value) -> f64 {
    let max_x = measure
        .get("bodies")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .filter_map(|b| b.get("bbox")?.get("max")?.get(0)?.as_f64())
                .reduce(f64::max)
        });
    round(max_x.map(|x| x + 12.0).unwrap_or(0.0))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub body: String,
    pub index: u64,
    pub point: [f64; 3],
}

pub fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let x = a[0].as_f64()?;
    let y = a[1].as_f64()?;
    let z = a[2].as_f64()?;
    if x.is_finite() && y.is_finite() && z.is_finite() {
        Some([x, y, z])
    } else {
        None
    }
}

pub fn parse_picks(
    params: &Value,
    max: usize,
    max_err: &'static str,
) -> Result<Vec<Pick>, PlanError> {
    let faces = params
        .get("faces")
        .and_then(Value::as_array)
        .ok_or_else(|| field("faces", "pick at least one point on a flat face"))?;
    if faces.is_empty() {
        return Err(field("faces", "pick at least one point on a flat face"));
    }
    if faces.len() > max {
        return Err(field("faces", max_err));
    }
    let mut picks = Vec::with_capacity(faces.len());
    for pick in faces {
        if pick.get("type").and_then(Value::as_str) != Some("face") {
            return Err(field("faces", "pick flat faces only"));
        }
        let body = pick
            .get("body")
            .and_then(Value::as_str)
            .filter(|b| !b.is_empty())
            .ok_or_else(|| field("faces", "the selection has no valid body"))?;
        let index = pick
            .get("index")
            .and_then(Value::as_u64)
            .ok_or_else(|| field("faces", "the selection has no valid face"))?;
        let point = vec3(pick.get("point"))
            .ok_or_else(|| field("faces", "the selection has no valid point"))?;
        picks.push(Pick {
            body: body.to_string(),
            index,
            point,
        });
    }
    Ok(picks)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(a, a).sqrt();
    if len < 1e-12 || !len.is_finite() {
        None
    } else {
        Some([a[0] / len, a[1] / len, a[2] / len])
    }
}

pub fn face_normal(faces: &Value, index: u64) -> Option<[f64; 3]> {
    let f = faces
        .get("faces")?
        .as_array()?
        .iter()
        .find(|f| f.get("index").and_then(Value::as_u64) == Some(index))?;
    unit(vec3(f.get("plane_normal"))?)
}

pub fn frame(n: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
    let x = if n[2].abs() > 0.999 {
        let k = n[0];
        unit([1.0 - k * n[0], -k * n[1], -k * n[2]])?
    } else {
        unit(cross([0.0, 0.0, 1.0], n))?
    };
    let y = cross(n, x);
    Some((x, y))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceFrame {
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub n: [f64; 3],
}

pub fn rotated_frame(x: [f64; 3], y: [f64; 3], angle_deg: f64) -> ([f64; 3], [f64; 3]) {
    let rad = angle_deg.to_radians();
    let (s, c) = (rad.sin(), rad.cos());
    let u = [
        x[0] * c + y[0] * s,
        x[1] * c + y[1] * s,
        x[2] * c + y[2] * s,
    ];
    let v = [
        -x[0] * s + y[0] * c,
        -x[1] * s + y[1] * c,
        -x[2] * s + y[2] * c,
    ];
    (u, v)
}

pub fn grid_offsets(columns: usize, rows: usize) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(columns * rows);
    for r in 0..rows {
        let dv = ((rows - 1) as f64 / 2.0 - r as f64) * OPENGRID_PITCH;
        for c in 0..columns {
            let du = (c as f64 - (columns - 1) as f64 / 2.0) * OPENGRID_PITCH;
            out.push([round(du), round(dv)]);
        }
    }
    out
}

pub fn snap_side_polygon(board_t: f64, width: f64) -> Vec<[f64; 2]> {
    let hw = round(width / 2.0);
    let neck_h = round((hw - 1.2).max(4.0));
    let y_tip = round(board_t + 1.4);
    let y_latch = round(board_t);
    vec![
        [-hw, -0.2],
        [hw, -0.2],
        [hw, y_latch],
        [neck_h, y_latch],
        [hw, y_tip],
        [-hw, y_tip],
        [-neck_h, y_latch],
        [-hw, y_latch],
    ]
}

pub fn multiconnect_slot_polygon(clearance: f64) -> Vec<[f64; 2]> {
    let n_front = round(-(FRONT_WALL - clearance));
    let n_back = round(-(FRONT_WALL + HEAD_DEPTH + clearance));
    vec![
        [-7.5, 0.2],
        [2.7, 0.2],
        [2.7, n_front],
        [7.0, n_front],
        [7.0, n_back],
        [-7.5, n_back],
    ]
}

pub fn flat_snap_connector_polygon(board_t: f64) -> Vec<[f64; 2]> {
    let y_back = round(board_t + 2.0);
    let x_stem = -FRONT_WALL;
    let x_head = round(-(FRONT_WALL + HEAD_DEPTH));
    vec![
        [x_head, -2.5],
        [0.0, -2.5],
        [0.0, 0.0],
        [board_t, 0.0],
        [board_t, -4.5],
        [y_back, -4.5],
        [y_back, 4.5],
        [2.5, 4.5],
        [0.0, 7.0],
        [0.0, 2.5],
        [x_stem, 2.5],
        [x_stem, 6.5],
        [x_head, 6.5],
    ]
}

pub fn box_call(
    body_name: Option<&str>,
    corner: [f64; 3],
    size: [f64; 3],
    op: Option<&str>,
    target: Option<&str>,
) -> Value {
    let mut params = json!({
        "length": round(size[0]),
        "width": round(size[1]),
        "height": round(size[2]),
        "corner": rounded(corner),
    });
    if let Some(name) = body_name {
        params["body_name"] = json!(name);
    }
    if let Some(op) = op {
        params["operation"] = json!(op);
    }
    if let Some(t) = target {
        params["targets"] = json!([t]);
    }
    params
}

pub fn sketch_plane_call(origin: [f64; 3], x_dir: [f64; 3], y_dir: [f64; 3], name: &str) -> Value {
    json!({
        "plane": {
            "origin": rounded(origin),
            "x_dir": rounded(x_dir),
            "y_dir": rounded(y_dir),
        },
        "name": name,
    })
}

pub fn offset_point(p: [f64; 3], u: [f64; 3], du: f64, v: [f64; 3], dv: f64) -> [f64; 3] {
    [
        p[0] + u[0] * du + v[0] * dv,
        p[1] + u[1] * du + v[1] * dv,
        p[2] + u[2] * du + v[2] * dv,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygons_and_grid_valid() {
        assert_eq!(grid_offsets(2, 1), vec![[-14.0, 0.0], [14.0, 0.0]]);
        assert_eq!(snap_side_polygon(6.8, 20.6).len(), 8);
        assert_eq!(multiconnect_slot_polygon(0.2).len(), 6);
        assert_eq!(flat_snap_connector_polygon(6.8).len(), 13);
    }
}
