//! Shared JSON argument parsers, level lookup & FEM summary helpers for agent tools.

use super::*;

pub(super) fn evaluate_project_fem_summary(
    project: &crate::core::bim::BimProject,
) -> Result<(f64, f64, usize, usize, bool), String> {
    if project.is_empty() {
        return Err("Active BIM project is empty.".to_string());
    }
    let model = project.to_structural_model();
    if model.elements.is_empty() {
        return Err("No analytical 3D frame elements found.".to_string());
    }
    let eval = EigenGateEngine::evaluate_redundancy(&model)?;
    let max_dcr = eval
        .member_results
        .iter()
        .map(|m| m.utilization_initial)
        .fold(0.0_f64, f64::max);
    Ok((
        max_dcr,
        eval.min_system_eigengate,
        eval.critical_members_count,
        eval.member_results.len(),
        eval.kinematic_guard.is_stable,
    ))
}

pub(super) fn arg_f64(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(|v| {
        v.as_f64()
            .or_else(|| v.as_i64().map(|i| i as f64))
            .or_else(|| v.as_u64().map(|u| u as f64))
            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
    })
}

pub(super) fn arg_usize(args: &Value, key: &str) -> Option<usize> {
    args.get(key).and_then(|v| {
        v.as_u64()
            .map(|u| u as usize)
            .or_else(|| v.as_i64().filter(|&i| i >= 0).map(|i| i as usize))
            .or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f.round() as usize))
            .or_else(|| v.as_str().and_then(|s| s.trim().parse::<usize>().ok()))
    })
}

pub(super) fn arg_vec3(args: &Value, key: &str) -> Option<[f32; 3]> {
    let arr = args.get(key)?.as_array()?;
    if arr.len() != 3 {
        return None;
    }
    let x = arr[0].as_f64()? as f32;
    let y = arr[1].as_f64()? as f32;
    let z = arr[2].as_f64()? as f32;
    if x.is_finite() && y.is_finite() && z.is_finite() {
        Some([x, y, z])
    } else {
        None
    }
}

pub(super) fn arg_bool(args: &Value, key: &str) -> Option<bool> {
    args.get(key).and_then(|v| {
        v.as_bool().or_else(|| {
            v.as_str().and_then(|s| match s.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => Some(true),
                "false" | "0" | "no" => Some(false),
                _ => None,
            })
        })
    })
}

pub(super) fn parse_pair_val(val: &Value) -> Option<(f64, f64)> {
    if let Some(arr) = val.as_array() {
        if arr.len() >= 2 {
            let x = arr[0].as_f64()?;
            let y = arr[1].as_f64()?;
            if x.is_finite() && y.is_finite() {
                return Some((x, y));
            }
        }
    } else if let Some(s) = val.as_str() {
        let clean = s.replace(['(', ')', '[', ']'], "");
        let parts: Vec<f64> = clean
            .split([',', ';', ' '])
            .filter_map(|p| p.trim().parse::<f64>().ok())
            .collect();
        if parts.len() >= 2 && parts[0].is_finite() && parts[1].is_finite() {
            return Some((parts[0], parts[1]));
        }
    }
    None
}

pub(super) fn arg_p2_mm(args: &Value, key_m: &str, key_mm: &str) -> Option<P2> {
    if let Some((x_m, y_m)) = args.get(key_m).and_then(parse_pair_val) {
        return Some(P2(x_m * 1000.0, y_m * 1000.0));
    }
    if let Some((x_mm, y_mm)) = args.get(key_mm).and_then(parse_pair_val) {
        return Some(P2(x_mm, y_mm));
    }
    None
}

pub(super) fn arg_polygon_mm(args: &Value, key_m: &str, key_mm: &str) -> Option<Vec<P2>> {
    if let Some(arr) = args.get(key_m).and_then(|v| v.as_array()) {
        let pts: Vec<P2> = arr
            .iter()
            .filter_map(parse_pair_val)
            .map(|(x, y)| P2(x * 1000.0, y * 1000.0))
            .collect();
        if pts.len() >= 3 {
            return Some(pts);
        }
    }
    if let Some(arr) = args.get(key_mm).and_then(|v| v.as_array()) {
        let pts: Vec<P2> = arr
            .iter()
            .filter_map(parse_pair_val)
            .map(|(x, y)| P2(x, y))
            .collect();
        if pts.len() >= 3 {
            return Some(pts);
        }
    }
    None
}

pub(super) fn resolve_level_id(
    project: &crate::core::bim::BimProject,
    explicit_level_id: Option<usize>,
    story_idx: Option<usize>,
    default_idx: usize,
) -> usize {
    if let Some(lid) = explicit_level_id {
        if project.levels.iter().any(|l| l.id == lid) {
            return lid;
        }
    }
    let mut lvls = project.levels.clone();
    lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
    let idx = story_idx.unwrap_or(default_idx).min(lvls.len().saturating_sub(1));
    lvls.get(idx).map(|l| l.id).unwrap_or(1)
}

pub(super) fn parse_opening_kind(raw: Option<&str>, fallback_kind: &str) -> OpeningKind {
    let key = raw
        .unwrap_or(fallback_kind)
        .trim()
        .to_ascii_lowercase();
    match key.as_str() {
        "double_door" | "doubledoor" | "double" => OpeningKind::DoubleDoor,
        "sliding_door" | "slidingdoor" => OpeningKind::SlidingDoor,
        "fixed_window" | "fixedwindow" => OpeningKind::FixedWindow,
        "sliding_window" | "slidingwindow" => OpeningKind::SlidingWindow,
        "casement_window" | "casementwindow" | "window" | "jendela" => OpeningKind::CasementWindow,
        _ => OpeningKind::SingleDoor,
    }
}

pub(super) fn bim_element_exists(project: &crate::core::bim::BimProject, element_id: usize) -> bool {
    project.walls.iter().any(|w| w.id == element_id)
        || project.columns.iter().any(|c| c.id == element_id)
        || project.runs.iter().any(|r| r.id == element_id)
        || project.footings.iter().any(|f| f.id == element_id)
        || project.slabs.iter().any(|s| s.id == element_id)
}

pub(super) fn normalize_bim_vg_category(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "column" | "columns" | "col" | "cols" => Some("columns"),
        "beam" | "beams" | "run" | "runs" | "girder" | "girders" => Some("beams"),
        "wall" | "walls" => Some("walls"),
        "slab" | "slabs" | "floor" | "floors" | "roof" => Some("slabs"),
        "footing" | "footings" | "foundation" | "foundations" => Some("footings"),
        "grid" | "grids" | "axis" | "axes" => Some("grid"),
        _ => None,
    }
}

pub(super) fn parse_hex_rgb_or_default(hex: Option<&str>, default: [u8; 3]) -> [u8; 3] {
    let Some(raw) = hex.map(|s| s.trim().trim_start_matches('#')) else {
        return default;
    };
    if raw.len() != 6 {
        return default;
    }
    let r = u8::from_str_radix(&raw[0..2], 16);
    let g = u8::from_str_radix(&raw[2..4], 16);
    let b = u8::from_str_radix(&raw[4..6], 16);
    match (r, g, b) {
        (Ok(r), Ok(g), Ok(b)) => [r, g, b],
        _ => default,
    }
}
