//! HSW-compatible hexagonal plugs joined onto picked flat faces.

use serde_json::{Value, json};

use super::common::{
    FaceFrame, HSW_INSERT_FLAT_TO_FLAT, HSW_WALL_FLAT_TO_FLAT, Pick, PlanError, choice, field,
    hex_polygon, integer, number, offset_point, parse_picks, round, sketch_plane_call,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlugSize {
    WallCell,
    Insert13,
}

impl PlugSize {
    pub fn as_str(self) -> &'static str {
        match self {
            PlugSize::WallCell => "wall-cell",
            PlugSize::Insert13 => "insert-13",
        }
    }

    pub fn nominal_flat_to_flat(self) -> f64 {
        match self {
            PlugSize::WallCell => HSW_WALL_FLAT_TO_FLAT,
            PlugSize::Insert13 => HSW_INSERT_FLAT_TO_FLAT,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub plug_size: PlugSize,
    pub depth: f64,
    pub columns: usize,
    pub rows: usize,
    pub pitch: f64,
    pub clearance: f64,
    pub eff_flat_to_flat: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let plug_size = match choice(
        params,
        "plug_size",
        "wall-cell",
        &["wall-cell", "insert-13"],
    )?
    .as_str()
    {
        "insert-13" => PlugSize::Insert13,
        _ => PlugSize::WallCell,
    };
    let depth = number(params, "depth", 8.0, (5.0, 15.0))?;
    let columns = integer(params, "columns", 2, (1, 4))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let pitch = number(params, "pitch", 23.6, (20.0, 50.0))?;
    let clearance = number(params, "clearance", 0.2, (0.0, 0.8))?;
    let eff_flat_to_flat = round(plug_size.nominal_flat_to_flat() - 2.0 * clearance);
    if eff_flat_to_flat < 8.0 {
        return Err(field("clearance", "too large for the chosen hex plug"));
    }
    if (columns > 1 || rows > 1) && pitch <= eff_flat_to_flat + 0.5 {
        return Err(field(
            "pitch",
            "must be larger than the hex plug width when using multiple columns or rows",
        ));
    }
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    Ok(Request {
        picks,
        plug_size,
        depth,
        columns,
        rows,
        pitch,
        clearance,
        eff_flat_to_flat,
        angle,
    })
}

pub fn grid_offsets(r: &Request) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(r.columns * r.rows);
    let dy = r.pitch * 3.0_f64.sqrt() / 2.0;
    for row in 0..r.rows {
        let dv = ((r.rows - 1) as f64 / 2.0 - row as f64) * dy;
        let stagger = if row % 2 == 1 { r.pitch / 2.0 } else { 0.0 };
        for col in 0..r.columns {
            let du = (col as f64 - (r.columns - 1) as f64 / 2.0) * r.pitch + stagger;
            out.push([round(du), round(dv)]);
        }
    }
    out
}

pub fn plug_calls(
    r: &Request,
    pick: &Pick,
    frame: &FaceFrame,
    offset: [f64; 2],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, offset[0], frame.v, offset[1]);
    let origin = [
        center[0] - frame.n[0] * 0.2,
        center[1] - frame.n[1] * 0.2,
        center[2] - frame.n[2] * 0.2,
    ];
    let sk = sketch_plane_call(origin, frame.u, frame.v, label);
    let lines = json!({
        "points": hex_polygon(0.0, 0.0, r.eff_flat_to_flat),
        "closed": true,
    });
    let ext = json!({
        "distance": round(r.depth + 0.2),
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn reply(r: &Request) -> Value {
    let count = r.picks.len() * r.columns * r.rows;
    json!({
        "plugs": count,
        "plug_size": r.plug_size.as_str(),
        "flat_to_flat": r.eff_flat_to_flat,
        "depth": r.depth,
        "columns": r.columns,
        "rows": r.rows,
        "notes": [
            format!(
                "Joined {count} HSW-compatible hex plug(s) ({0} mm flat-to-flat, {1} mm depth).",
                r.eff_flat_to_flat, r.depth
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
    fn plans_hsw_plugs() {
        let r = request(&json!({"faces": [pick()], "columns": 2, "rows": 1})).unwrap();
        assert_eq!(r.eff_flat_to_flat, 19.6);
        assert_eq!(grid_offsets(&r).len(), 2);
        assert_eq!(reply(&r)["plugs"], 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"faces": []}),
            json!({"faces": [pick()], "plug_size": "bad"}),
            json!({"faces": [pick()], "columns": 2, "pitch": 20.0, "clearance": 0.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
