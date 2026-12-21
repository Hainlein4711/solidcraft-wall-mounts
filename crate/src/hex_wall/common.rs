//! Shared validation, face-frame math, and hex-wall geometry primitives.

use serde_json::{Value, json};

pub const HSW_WALL_FLAT_TO_FLAT: f64 = 20.0;
pub const HSW_INSERT_FLAT_TO_FLAT: f64 = 13.0;
pub const GOEWS_PITCH_X: f64 = 42.0;
pub const GOEWS_PITCH_Y: f64 = 36.373067;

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

/// Regular hexagon centered at `[cx, cy]` with given `flat_to_flat` distance (pointy-top in Y).
pub fn hex_polygon(cx: f64, cy: f64, flat_to_flat: f64) -> Vec<[f64; 2]> {
    let r = flat_to_flat / 3.0_f64.sqrt();
    (0..6)
        .map(|k| {
            let a = (k as f64) * std::f64::consts::FRAC_PI_3 + std::f64::consts::FRAC_PI_6;
            [round(cx + r * a.cos()), round(cy + r * a.sin())]
        })
        .collect()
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
    fn hex_polygon_has_expected_flat_to_flat() {
        let pts = hex_polygon(0.0, 0.0, 20.0);
        assert_eq!(pts.len(), 6);
        let max_x = pts.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let min_x = pts.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        assert!(((max_x - min_x) - 20.0).abs() < 1e-4);
    }
}
