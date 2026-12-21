//! Direct SKÅDIS-compatible hook grid joined onto picked flat faces.

use serde_json::{Value, json};

use super::common::{
    FaceFrame, HookStyle, PITCH, Pick, PlanError, STAGGER_X, STAGGER_Y, boolean, choice, field,
    hook_side_polygon, hook_thickness, integer, number, offset_point, parse_picks, round,
    sketch_plane_call, stabilizer_peg_polygon,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stabilizer {
    Aligned40,
    Staggered20,
    None,
}

impl Stabilizer {
    pub fn as_str(self) -> &'static str {
        match self {
            Stabilizer::Aligned40 => "aligned-40",
            Stabilizer::Staggered20 => "staggered-20",
            Stabilizer::None => "none",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub picks: Vec<Pick>,
    pub columns: usize,
    pub rows: usize,
    pub hook_style: HookStyle,
    pub stabilizer: Stabilizer,
    pub board_thickness: f64,
    pub clearance: f64,
    pub hook_t: f64,
    pub board_gap: f64,
    pub angle: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let picks = parse_picks(params, 16, "at most 16 faces at once")?;
    let columns = integer(params, "columns", 2, (1, 6))?;
    let rows = integer(params, "rows", 1, (1, 3))?;
    let hook_style = match choice(
        params,
        "hook_style",
        "reinforced",
        &["reinforced", "classic"],
    )?
    .as_str()
    {
        "classic" => HookStyle::Classic,
        _ => HookStyle::Reinforced,
    };
    let stabilizer = match choice(
        params,
        "stabilizer",
        "aligned-40",
        &["aligned-40", "staggered-20", "none"],
    )?
    .as_str()
    {
        "staggered-20" => Stabilizer::Staggered20,
        "none" => Stabilizer::None,
        _ => Stabilizer::Aligned40,
    };
    let board_thickness = number(params, "board_thickness", 5.0, (3.5, 8.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 1.0))?;
    let hook_t = hook_thickness(clearance)?;
    let board_gap = round(board_thickness + clearance);
    let angle = number(params, "angle", 0.0, (0.0, 360.0))?;

    // Check unused boolean key doesn't sneak in? No, schema validation handles unknown fields if needed.
    let _ = boolean(params, "unused", false);

    Ok(Request {
        picks,
        columns,
        rows,
        hook_style,
        stabilizer,
        board_thickness,
        clearance,
        hook_t,
        board_gap,
        angle,
    })
}

pub fn hook_offsets(columns: usize, rows: usize) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(columns * rows);
    for r in 0..rows {
        let v_off = ((rows - 1) as f64 / 2.0 - r as f64) * PITCH;
        for c in 0..columns {
            let u_off = (c as f64 - (columns - 1) as f64 / 2.0) * PITCH;
            out.push([round(u_off), round(v_off)]);
        }
    }
    out
}

pub fn stabilizer_offsets(columns: usize, rows: usize, mode: Stabilizer) -> Vec<[f64; 2]> {
    let v_bot = -((rows - 1) as f64 / 2.0) * PITCH;
    match mode {
        Stabilizer::None => Vec::new(),
        Stabilizer::Aligned40 => (0..columns)
            .map(|c| {
                let u_off = (c as f64 - (columns - 1) as f64 / 2.0) * PITCH;
                [round(u_off), round(v_bot - PITCH)]
            })
            .collect(),
        Stabilizer::Staggered20 => {
            if columns == 1 {
                vec![[STAGGER_X, round(v_bot - STAGGER_Y)]]
            } else {
                (0..(columns - 1))
                    .map(|c| {
                        let u_off = (c as f64 - (columns - 2) as f64 / 2.0) * PITCH;
                        [round(u_off), round(v_bot - STAGGER_Y)]
                    })
                    .collect()
            }
        }
    }
}

pub fn extrude_sketch_origin(center: [f64; 3], u: [f64; 3], hook_t: f64) -> [f64; 3] {
    let half = hook_t / 2.0;
    [
        center[0] - u[0] * half,
        center[1] - u[1] * half,
        center[2] - u[2] * half,
    ]
}

pub fn join_sketch_calls(
    pick: &Pick,
    frame: &FaceFrame,
    offset: [f64; 2],
    hook_t: f64,
    poly: &[[f64; 2]],
    label: &str,
) -> (Value, Value, Value) {
    let center = offset_point(pick.point, frame.u, offset[0], frame.v, offset[1]);
    let origin = extrude_sketch_origin(center, frame.u, hook_t);
    let sk = sketch_plane_call(origin, frame.v, frame.n, label);
    let lines = json!({
        "points": poly,
        "closed": true,
    });
    let ext = json!({
        "distance": round(hook_t),
        "direction": "positive",
        "operation": "join",
        "targets": [pick.body],
    });
    (sk, lines, ext)
}

pub fn hook_count(r: &Request) -> usize {
    r.picks.len() * r.columns * r.rows
}

pub fn stabilizer_count(r: &Request) -> usize {
    r.picks.len() * stabilizer_offsets(r.columns, r.rows, r.stabilizer).len()
}

pub fn reply(r: &Request) -> Value {
    let hooks = hook_count(r);
    let stabs = stabilizer_count(r);
    json!({
        "hooks": hooks,
        "stabilizers": stabs,
        "columns": r.columns,
        "rows": r.rows,
        "hook_style": r.hook_style.as_str(),
        "stabilizer": r.stabilizer.as_str(),
        "hook_thickness": r.hook_t,
        "board_gap": r.board_gap,
        "pitch_mm": PITCH,
        "notes": [
            format!(
                "Joined {hooks} SKÅDIS-compatible hook(s) and {stabs} stabilizer peg(s) ({0}×{1}, 40 mm pitch).",
                r.columns, r.rows
            )
        ]
    })
}

pub fn build_hook_poly(r: &Request) -> Vec<[f64; 2]> {
    hook_side_polygon(r.board_gap, r.hook_style)
}

pub fn build_peg_poly(r: &Request) -> Vec<[f64; 2]> {
    stabilizer_peg_polygon(r.board_thickness)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick() -> Value {
        json!({"type": "face", "body": "Plate", "index": 0, "point": [150.0, 150.0, 10.0]})
    }

    #[test]
    fn plans_hook_grid_and_stabilizers() {
        let r = request(&json!({"faces": [pick()], "columns": 2, "rows": 1})).unwrap();
        assert_eq!(
            hook_offsets(r.columns, r.rows),
            vec![[-20.0, 0.0], [20.0, 0.0]]
        );
        assert_eq!(
            stabilizer_offsets(r.columns, r.rows, r.stabilizer),
            vec![[-20.0, -40.0], [20.0, -40.0]]
        );
        assert_eq!(
            stabilizer_offsets(2, 1, Stabilizer::Staggered20),
            vec![[0.0, -20.0]]
        );
        assert_eq!(reply(&r)["hooks"], 2);
        assert_eq!(reply(&r)["stabilizers"], 2);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({}),
            json!({"faces": []}),
            json!({"faces": [pick()], "columns": 0}),
            json!({"faces": [pick()], "rows": 5}),
            json!({"faces": [pick()], "hook_style": "invalid"}),
            json!({"faces": [pick()], "stabilizer": "invalid"}),
            json!({"faces": [pick()], "board_thickness": 2.0}),
            json!({"faces": [pick()], "clearance": 1.5}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
