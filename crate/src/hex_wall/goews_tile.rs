//! Standalone open-source GOEWS-style 42 mm Gridfinity-pitch hexagonal wall tile on Z = 0.

use serde_json::{Value, json};

use super::common::{
    GOEWS_PITCH_X, GOEWS_PITCH_Y, PlanError, field, hex_polygon, integer, number, round,
    sketch_plane_call,
};

pub const BODY: &str = "GOEWS Hex Tile";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub columns: usize,
    pub rows: usize,
    pub tile_thickness: f64,
    pub cell_wall: f64,
    pub screw_diameter: f64,
    pub width: f64,
    pub height: f64,
    pub inner_f2f: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let columns = integer(params, "columns", 3, (2, 5))?;
    let rows = integer(params, "rows", 2, (2, 4))?;
    let tile_thickness = number(params, "tile_thickness", 8.0, (6.0, 12.0))?;
    let cell_wall = number(params, "cell_wall", 3.2, (2.4, 5.0))?;
    let screw_diameter = number(params, "screw_diameter", 4.5, (3.5, 6.0))?;

    let inner_f2f = round(GOEWS_PITCH_X - 2.0 * cell_wall);
    let width =
        round((columns as f64) * GOEWS_PITCH_X + GOEWS_PITCH_X * 0.5 + 2.0 * cell_wall + 10.0);
    let height =
        round(((rows - 1) as f64) * GOEWS_PITCH_Y + GOEWS_PITCH_X + 2.0 * cell_wall + 10.0);

    Ok(Request {
        columns,
        rows,
        tile_thickness,
        cell_wall,
        screw_diameter,
        width,
        height,
        inner_f2f,
    })
}

pub fn base_plate_box(r: &Request, origin_x: f64) -> Value {
    json!({
        "length": r.width,
        "width": r.height,
        "height": r.tile_thickness,
        "corner": [origin_x, 0.0, 0.0],
        "body_name": BODY,
    })
}

pub fn cell_centers(r: &Request, origin_x: f64) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(r.columns * r.rows);
    let x0 = origin_x + 5.0 + r.cell_wall + GOEWS_PITCH_X / 2.0;
    let y0 = 5.0 + r.cell_wall + GOEWS_PITCH_X / 2.0;
    for row in 0..r.rows {
        let cy = round(y0 + (row as f64) * GOEWS_PITCH_Y);
        let stagger = if row % 2 == 1 {
            GOEWS_PITCH_X / 2.0
        } else {
            0.0
        };
        for col in 0..r.columns {
            let cx = round(x0 + (col as f64) * GOEWS_PITCH_X + stagger);
            out.push([cx, cy]);
        }
    }
    out
}

pub fn hex_cut_calls(
    r: &Request,
    body: &str,
    cx: f64,
    cy: f64,
    idx: usize,
) -> (Value, Value, Value) {
    let sk = sketch_plane_call(
        [cx, cy, -0.2],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        &format!("Hex cell {}", idx + 1),
    );
    let lines = json!({
        "points": hex_polygon(0.0, 0.0, r.inner_f2f),
        "closed": true,
    });
    let ext = json!({
        "distance": round(r.tile_thickness + 0.4),
        "direction": "positive",
        "operation": "cut",
        "targets": [body],
    });
    (sk, lines, ext)
}

pub fn corner_screw_calls(r: &Request, body: &str, origin_x: f64) -> Vec<Value> {
    let off = 4.5;
    let xs = [round(origin_x + off), round(origin_x + r.width - off)];
    let ys = [off, round(r.height - off)];
    let mut out = Vec::with_capacity(4);
    for x in xs {
        for y in ys {
            out.push(json!({
                "base": [x, y, -0.2],
                "diameter": r.screw_diameter,
                "height": round(r.tile_thickness + 0.4),
                "axis": "Z",
                "operation": "cut",
                "targets": [body],
            }));
        }
    }
    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let cells = r.columns * r.rows;
    json!({
        "body": body,
        "columns": r.columns,
        "rows": r.rows,
        "cells": cells,
        "width": r.width,
        "height": r.height,
        "tile_thickness": r.tile_thickness,
        "notes": [
            format!(
                "Created {0}×{1} GOEWS-compatible 42 mm hex wall tile ({2}×{3} mm).",
                r.columns, r.rows, r.width, r.height
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_goews_tile() {
        let r = request(&json!({"columns": 3, "rows": 2})).unwrap();
        assert_eq!(cell_centers(&r, 0.0).len(), 6);
        assert_eq!(corner_screw_calls(&r, BODY, 0.0).len(), 4);
        assert_eq!(reply(&r, BODY)["cells"], 6);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"columns": 1}),
            json!({"rows": 1}),
            json!({"cell_wall": 8.0}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
