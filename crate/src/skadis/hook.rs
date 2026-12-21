//! Standalone flat-printed SKÅDIS hooks lying on Z = 0 for maximum XY layer strength.

use serde_json::{Value, json};

use super::common::{
    HOOK_WALL, PITCH, PlanError, boolean, box_call, choice, field, hook_thickness, number, round,
    sketch_plane_call,
};

pub const BODY: &str = "Skadis Hook";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookType {
    JHook,
    LHook,
    DoubleProng,
}

impl HookType {
    pub fn as_str(self) -> &'static str {
        match self {
            HookType::JHook => "j-hook",
            HookType::LHook => "l-hook",
            HookType::DoubleProng => "double-prong",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub hook_type: HookType,
    pub arm_length: f64,
    pub lip_height: f64,
    pub arm_thickness: f64,
    pub prong_spacing: f64,
    pub stabilizer: bool,
    pub board_thickness: f64,
    pub clearance: f64,
    pub hook_t: f64,
    pub board_gap: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let hook_type = match choice(
        params,
        "hook_type",
        "j-hook",
        &["j-hook", "l-hook", "double-prong"],
    )?
    .as_str()
    {
        "l-hook" => HookType::LHook,
        "double-prong" => HookType::DoubleProng,
        _ => HookType::JHook,
    };
    let arm_length = number(params, "arm_length", 35.0, (10.0, 120.0))?;
    let lip_height = number(params, "lip_height", 14.0, (0.0, 40.0))?;
    let arm_thickness = number(params, "arm_thickness", 6.0, (3.5, 12.0))?;
    let prong_spacing = number(params, "prong_spacing", 24.0, (12.0, 60.0))?;
    let stabilizer = boolean(params, "stabilizer", true)?;
    let board_thickness = number(params, "board_thickness", 5.0, (3.5, 8.0))?;
    let clearance = number(params, "clearance", 0.25, (0.0, 1.0))?;
    let hook_t = hook_thickness(clearance)?;
    let board_gap = round(board_thickness + clearance);

    if arm_length < arm_thickness + 4.0 {
        return Err(field("arm_length", "must be at least arm_thickness + 4 mm"));
    }
    if hook_type == HookType::DoubleProng && prong_spacing < arm_thickness + 4.0 {
        return Err(field(
            "prong_spacing",
            "must be at least arm_thickness + 4 mm",
        ));
    }

    Ok(Request {
        hook_type,
        arm_length,
        lip_height,
        arm_thickness,
        prong_spacing,
        stabilizer,
        board_thickness,
        clearance,
        hook_t,
        board_gap,
    })
}

/// Single continuous closed XY polygon (Z = 0 .. hook_t) for J-hook or L-hook.
/// Spine at X = 0..-arm_thickness, SKÅDIS hook on +X, arm on -X.
pub fn single_hook_polygon(r: &Request) -> Vec<[f64; 2]> {
    let spine_t = r.arm_thickness;
    let arm_t = r.arm_thickness;
    let arm_x = -round(r.arm_length);
    let bg = r.board_gap;
    let y_back = round(bg + HOOK_WALL);
    let spine_bot = if r.stabilizer { -44.0 } else { -10.0 };
    let y_arm_top = round(spine_bot + arm_t);

    let mut pts = vec![
        [0.0, 0.0],
        [bg, 0.0],
        [bg, -5.0],
        [y_back, -5.0],
        [y_back, 5.0],
        [3.5, 5.0],
        [0.0, 8.5],
        [-spine_t, 8.5],
        [-spine_t, y_arm_top],
    ];

    if r.lip_height >= 1.0 {
        match r.hook_type {
            HookType::JHook => {
                let tip_y = round(spine_bot + r.lip_height);
                let top_x = round(arm_x - r.lip_height * 0.35);
                let inner_x = round(top_x + arm_t);
                pts.push([round(arm_x + arm_t * 0.3), y_arm_top]);
                pts.push([inner_x, tip_y]);
                pts.push([top_x, tip_y]);
                pts.push([arm_x, spine_bot]);
            }
            HookType::LHook | HookType::DoubleProng => {
                let tip_y = round(spine_bot + r.lip_height);
                let inner_x = round(arm_x + arm_t);
                pts.push([inner_x, y_arm_top]);
                pts.push([inner_x, tip_y]);
                pts.push([arm_x, tip_y]);
                pts.push([arm_x, spine_bot]);
            }
        }
    } else {
        pts.push([arm_x, y_arm_top]);
        pts.push([arm_x, spine_bot]);
    }

    if r.stabilizer {
        let peg_tip = round(r.board_thickness);
        let peg_cham = round((peg_tip - 1.2).max(0.5));
        pts.push([0.0, spine_bot]);
        pts.push([peg_cham, spine_bot]);
        pts.push([peg_tip, round(spine_bot + 1.2)]);
        pts.push([peg_tip, round(spine_bot + 6.8)]);
        pts.push([peg_cham, round(spine_bot + 8.0)]);
        pts.push([0.0, round(spine_bot + 8.0)]);
    } else {
        pts.push([0.0, spine_bot]);
    }

    pts
}

pub fn single_hook_calls(r: &Request, origin_x: f64) -> (Value, Value, Value) {
    let shift_x = round(origin_x + r.arm_length + r.lip_height * 0.4 + 4.0);
    let shift_y = if r.stabilizer { 46.0 } else { 12.0 };
    let sk = sketch_plane_call(
        [shift_x, shift_y, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        BODY,
    );
    let lines = json!({
        "points": single_hook_polygon(r),
        "closed": true,
    });
    let ext = json!({
        "distance": r.hook_t,
        "direction": "positive",
        "operation": "new",
        "body_name": BODY,
    });
    (sk, lines, ext)
}

/// Side-profile polygon for one prong of `double-prong` in (X = forward, Y = Z_up).
pub fn double_prong_side_polygon(r: &Request) -> Vec<[f64; 2]> {
    let arm_t = r.arm_thickness;
    let arm_x = round(r.arm_length);
    let mut pts = vec![[0.0, 0.0]];
    if r.lip_height >= 1.0 {
        let tip_y = round(arm_t + r.lip_height);
        pts.push([arm_x, 0.0]);
        pts.push([arm_x, tip_y]);
        pts.push([round(arm_x - arm_t), tip_y]);
        pts.push([round(arm_x - arm_t), arm_t]);
    } else {
        pts.push([arm_x, 0.0]);
        pts.push([arm_x, arm_t]);
    }
    pts.push([0.0, arm_t]);
    pts
}

pub fn double_prong_hook_xs(bar_w: f64, origin_x: f64, hook_t: f64) -> Vec<f64> {
    if bar_w >= 52.0 {
        let cx = origin_x + bar_w / 2.0;
        vec![
            round(cx - PITCH / 2.0 - hook_t / 2.0),
            round(cx + PITCH / 2.0 - hook_t / 2.0),
        ]
    } else {
        vec![round(origin_x + (bar_w - hook_t) / 2.0)]
    }
}

pub fn double_prong_backplate_box(r: &Request, origin_x: f64) -> Value {
    let bar_w = round(r.prong_spacing + 2.0 * r.arm_thickness);
    let bar_h = if r.stabilizer { 52.0 } else { 18.0 };
    box_call(
        Some(BODY),
        [origin_x, 0.0, 0.0],
        [bar_w, r.arm_thickness, bar_h],
        None,
        None,
    )
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "hook_type": r.hook_type.as_str(),
        "arm_length": r.arm_length,
        "lip_height": r.lip_height,
        "stabilizer": r.stabilizer,
        "hook_thickness": r.hook_t,
        "board_gap": r.board_gap,
        "notes": [
            format!(
                "Created SKÅDIS-compatible {0} ({1} mm arm, {2} mm hook thickness).",
                r.hook_type.as_str(),
                r.arm_length,
                r.hook_t
            )
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_j_l_and_double_prong() {
        let j = request(&json!({"hook_type": "j-hook"})).unwrap();
        assert!(single_hook_polygon(&j).len() >= 15);

        let l = request(&json!({"hook_type": "l-hook", "stabilizer": false, "lip_height": 0.0}))
            .unwrap();
        assert_eq!(single_hook_polygon(&l).len(), 12);

        let dp = request(&json!({"hook_type": "double-prong", "prong_spacing": 40.0})).unwrap();
        assert_eq!(double_prong_hook_xs(52.0, 0.0, 4.5).len(), 2);
        assert_eq!(double_prong_side_polygon(&dp).len(), 6);
    }

    #[test]
    fn hostile_params_never_panic() {
        for v in [
            json!(null),
            json!({"hook_type": "bad"}),
            json!({"arm_length": 10.0, "arm_thickness": 8.0}),
            json!({"hook_type": "double-prong", "prong_spacing": 12.0, "arm_thickness": 10.0}),
            json!({"clearance": 1.4}),
        ] {
            assert!(request(&v).is_err(), "{v}");
        }
    }
}
