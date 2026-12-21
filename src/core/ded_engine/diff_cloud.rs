//! Automated IFCX Diff Revision Clouds & Unified 6-Sheet DED Drawing Set Bundler (`S-200`–`S-205`).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::bim::BimProject;
use crate::core::ded_engine::sheets_ded_details::{
    build_ded_sheet_s202_column_details, build_ded_sheet_s203_foundation_plan,
    build_ded_sheet_s204_sections, build_ded_sheet_s205_schedules_and_bbs,
};
use crate::core::ded_engine::sheets_ded_plans::{
    build_ded_sheet_s200_floor_plan, build_ded_sheet_s201_framing_plan,
};
use crate::core::ded_engine::{compute_sha256_hex, escape_xml, DedPlanConfig, DedSheetExport};
use crate::core::ifcx::{IfcxDiffKind, IfcxVisualDiffReport};

/// Scalloped vector revision cloud marker emitted from an `IfcxVisualDiffReport`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RevisionCloudMarker {
    pub revision_label: String,
    pub target_path: String,
    pub change_kind: String,
    pub reason: String,
    pub paper_x: f64,
    pub paper_y: f64,
    pub paper_w: f64,
    pub paper_h: f64,
}

/// Unified 6-sheet standalone A3 landscape HTML5/SVG construction drawing package (`S-200`–`S-205`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedDrawingSetExport {
    pub project_name: String,
    pub sheet_count: usize,
    pub revision_cloud_count: usize,
    pub master_sha256: String,
    pub html_content: String,
    pub sheets: Vec<DedSheetExport>,
    pub summary: String,
}

/// Deterministically derives revision cloud markers from added/modified/deleted IFCX diff entries.
pub fn extract_revision_clouds_from_diff(
    diff: &IfcxVisualDiffReport,
    revision: &str,
) -> Vec<RevisionCloudMarker> {
    let mut clouds = Vec::new();
    for (idx, entry) in diff
        .entries
        .iter()
        .filter(|e| !matches!(e.kind, IfcxDiffKind::Unchanged))
        .take(6)
        .enumerate()
    {
        let col = idx % 3;
        let row = idx / 3;
        let kind_label = match entry.kind {
            IfcxDiffKind::Added => "ADDED",
            IfcxDiffKind::Modified => "MODIFIED",
            IfcxDiffKind::Deleted => "DELETED",
            IfcxDiffKind::Unchanged => "UNCHANGED",
        };
        clouds.push(RevisionCloudMarker {
            revision_label: revision.to_string(),
            target_path: entry.path.clone(),
            change_kind: kind_label.to_string(),
            reason: if entry.detail.is_empty() {
                format!("{kind_label} {}", entry.class_code)
            } else {
                entry.detail.clone()
            },
            paper_x: 24.0 + col as f64 * 96.0,
            paper_y: 230.0 + row as f64 * 24.0,
            paper_w: 88.0,
            paper_h: 18.0,
        });
    }
    clouds
}

/// Draws a scalloped ISO revision cloud rectangle and delta revision triangle into an SVG stream.
pub fn draw_revision_cloud_svg(svg: &mut String, cloud: &RevisionCloudMarker) {
    let x = cloud.paper_x;
    let y = cloud.paper_y;
    let w = cloud.paper_w;
    let h = cloud.paper_h;
    let mut d = String::new();
    let seg = 8.0_f64;

    // Top scalloped edge
    let nx = ((w / seg).round() as usize).max(2);
    let step_x = w / nx as f64;
    let _ = write!(d, "M {x:.2} {y:.2}");
    for i in 0..nx {
        let tx = x + (i + 1) as f64 * step_x;
        let _ = write!(d, " A {:.2} {:.2} 0 0 1 {tx:.2} {y:.2}", step_x * 0.55, 2.2);
    }
    // Right scalloped edge
    let ny = ((h / seg).round() as usize).max(2);
    let step_y = h / ny as f64;
    for i in 0..ny {
        let ty = y + (i + 1) as f64 * step_y;
        let _ = write!(d, " A {:.2} {:.2} 0 0 1 {:.2} {ty:.2}", 2.2, step_y * 0.55, x + w);
    }
    // Bottom scalloped edge
    for i in 0..nx {
        let tx = x + w - (i + 1) as f64 * step_x;
        let _ = write!(d, " A {:.2} {:.2} 0 0 1 {tx:.2} {:.2}", step_x * 0.55, 2.2, y + h);
    }
    // Left scalloped edge
    for i in 0..ny {
        let ty = y + h - (i + 1) as f64 * step_y;
        let _ = write!(d, " A {:.2} {:.2} 0 0 1 {x:.2} {ty:.2}", 2.2, step_y * 0.55);
    }
    d.push_str(" Z");

    let _ = writeln!(
        svg,
        r##"  <path d="{d}" fill="#fef2f2" fill-opacity="0.35" stroke="#dc2626" stroke-width="0.28"/>
  <polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="#dc2626"/>
  <text x="{:.2}" y="{:.2}" font-size="1.9" font-weight="bold" text-anchor="middle" fill="#ffffff">Δ</text>
  <text x="{:.2}" y="{:.2}" font-size="2.0" font-weight="bold" fill="#991b1b">{} [{}]</text>
  <text x="{:.2}" y="{:.2}" font-size="1.7" fill="#7f1d1d">{}</text>"##,
        x + 4.0,
        y + 1.8,
        x + 1.6,
        y + 5.8,
        x + 6.4,
        y + 5.8,
        x + 4.0,
        y + 5.1,
        x + 8.5,
        y + 5.2,
        escape_xml(&cloud.revision_label),
        escape_xml(&cloud.change_kind),
        x + 3.5,
        y + 10.6,
        escape_xml(&cloud.reason),
    );
}

/// Builds all 6 DED 2D sheets (`S-200`–`S-205`) as standalone exports, injecting revision clouds
/// from `diff_report` into `S-200` when available.
pub fn build_all_ded_sheets(
    project: &BimProject,
    config: &DedPlanConfig,
    diff_report: Option<&IfcxVisualDiffReport>,
) -> (Vec<DedSheetExport>, Vec<RevisionCloudMarker>) {
    let mut s200 = build_ded_sheet_s200_floor_plan(project, None, config);
    let clouds = diff_report
        .map(|d| extract_revision_clouds_from_diff(d, &config.revision))
        .unwrap_or_default();

    if !clouds.is_empty() {
        let mut cloud_svg = String::new();
        for c in &clouds {
            draw_revision_cloud_svg(&mut cloud_svg, c);
        }
        if let Some(pos) = s200.svg_content.rfind("</svg>") {
            s200.svg_content.insert_str(pos, &cloud_svg);
            s200.sha256_seal = compute_sha256_hex(&s200.svg_content);
        }
    }

    let s201 = build_ded_sheet_s201_framing_plan(project, None, config);
    let s202 = build_ded_sheet_s202_column_details(project, config);
    let s203 = build_ded_sheet_s203_foundation_plan(project, config);
    let s204 = build_ded_sheet_s204_sections(project, config);
    let s205 = build_ded_sheet_s205_schedules_and_bbs(project, config);

    (vec![s200, s201, s202, s203, s204, s205], clouds)
}

/// Bundles all 6 true-scale A3 DED sheets (`S-200`–`S-205`) into a print-ready HTML5/SVG drawing set.
pub fn build_ded_drawing_set_html(
    project: &BimProject,
    config: &DedPlanConfig,
    diff_report: Option<&IfcxVisualDiffReport>,
) -> DedDrawingSetExport {
    let (sheets, clouds) = build_all_ded_sheets(project, config, diff_report);
    let mut digest_input = String::new();
    for sh in &sheets {
        let _ = writeln!(digest_input, "{}:{}", sh.sheet_code, sh.sha256_seal);
    }
    let master_sha256 = compute_sha256_hex(&digest_input);

    let mut html = String::with_capacity(65_536);
    let _ = writeln!(
        html,
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<title>{} — Auto DED 2D Drawing Set (S-200 to S-205)</title>
<style>
  @page {{ size: A3 landscape; margin: 0; }}
  body {{ margin: 0; padding: 12px; background: #0f172a; font-family: Helvetica, Arial, sans-serif; }}
  .sheet {{ width: 420mm; height: 297mm; margin: 0 auto 16px auto; background: #fff; box-shadow: 0 12px 32px rgba(0,0,0,0.45); page-break-after: always; }}
  .sheet svg {{ width: 420mm; height: 297mm; display: block; }}
  @media print {{ body {{ padding: 0; background: #fff; }} .sheet {{ margin: 0; box-shadow: none; }} }}
</style>
</head>
<body>"##,
        escape_xml(&project.project_name),
    );
    for sh in &sheets {
        let body_svg = sh
            .svg_content
            .strip_prefix("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n")
            .unwrap_or(&sh.svg_content);
        let _ = writeln!(html, r#"<section class="sheet" data-sheet="{}">{body_svg}</section>"#, sh.sheet_code);
    }
    html.push_str("</body>\n</html>\n");

    let summary = format!(
        "DED 2D Drawing Set exported: {} sheets (S-200–S-205), {} revision clouds, 0% raster, SHA-256 {}...",
        sheets.len(),
        clouds.len(),
        &master_sha256[..12],
    );

    DedDrawingSetExport {
        project_name: project.project_name.clone(),
        sheet_count: sheets.len(),
        revision_cloud_count: clouds.len(),
        master_sha256,
        html_content: html,
        sheets,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use crate::core::ifcx::IfcxVisualDiffEntry;

    #[test]
    fn ded_revision_clouds_and_6sheet_html_set_are_valid() {
        let project = BimProject::sample_bimcraft_building();
        let cfg = DedPlanConfig::default();

        let diff = IfcxVisualDiffReport {
            baseline_label: "v1".to_string(),
            target_label: "v2".to_string(),
            baseline_node_count: 10,
            target_node_count: 11,
            added: 1,
            modified: 1,
            deleted: 0,
            unchanged: 9,
            layer_counts: BTreeMap::new(),
            entries: vec![IfcxVisualDiffEntry {
                path: "/building/col_1".to_string(),
                class_code: "IfcColumn".to_string(),
                layer_namespace: "bsi::ifc".to_string(),
                kind: IfcxDiffKind::Modified,
                bim_element: None,
                changed_attributes: vec!["width_mm".to_string()],
                detail: "Column C1 enlarged 400 -> 500mm".to_string(),
            }],
            added_bim_elements: Vec::new(),
            modified_bim_elements: Vec::new(),
            deleted_bim_elements: Vec::new(),
            deleted_ghost_boxes_m: Vec::new(),
            summary: "1 modified".to_string(),
        };

        let set = build_ded_drawing_set_html(&project, &cfg, Some(&diff));
        assert_eq!(set.sheet_count, 6);
        assert_eq!(set.revision_cloud_count, 1);
        assert_eq!(set.master_sha256.len(), 64);
        assert!(!set.html_content.contains("<image"), "DED HTML set must stay 0% raster");
        for code in ["S-200", "S-201", "S-202", "S-203", "S-204", "S-205"] {
            assert!(set.html_content.contains(code), "Missing {code} in DED set");
        }
        assert!(set.html_content.contains("Column C1 enlarged 400 -&gt; 500mm"));
    }
}
