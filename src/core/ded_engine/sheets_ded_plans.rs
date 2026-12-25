//! DED 2D Sheet Generators: Sheet `S-200` (Floor Plan `1:100`) & Sheet `S-201` (Framing Plan `1:50`).

use std::fmt::Write as _;

use crate::core::bim::{BimProject, RunCategory};
use crate::core::ded_engine::layout_2d::{
    draw_chained_dimensions, draw_grid_axes_and_bubbles, AntiCollisionPlacer,
};
use crate::core::ded_engine::projection::{DedScale, Iso128LineWeight, OrthogonalViewport2D};
use crate::core::ded_engine::{
    begin_a3_ded_svg, compute_sha256_hex, draw_a3_title_block_with_profile, escape_xml,
    DedPlanConfig,
    DedSheetExport,
};
use crate::core::geom::P2;

fn ring_to_svg_points(vp: &OrthogonalViewport2D, ring: &[P2]) -> String {
    let mut out = String::new();
    for (i, &p) in ring.iter().enumerate() {
        let pp = vp.world_to_paper(p);
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{:.2},{:.2}", pp.0, pp.1);
    }
    out
}

fn project_world_bounds(project: &BimProject) -> (P2, P2, Vec<f64>, Vec<f64>) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut gx = Vec::new();
    let mut gy = Vec::new();

    let mut include = |p: P2| {
        if p.0.is_finite() && p.1.is_finite() {
            min_x = min_x.min(p.0);
            max_x = max_x.max(p.0);
            min_y = min_y.min(p.1);
            max_y = max_y.max(p.1);
        }
    };

    for g in &project.grids {
        include(g.start);
        include(g.end);
        if (g.start.0 - g.end.0).abs() < 10.0 {
            gx.push(g.start.0);
        }
        if (g.start.1 - g.end.1).abs() < 10.0 {
            gy.push(g.start.1);
        }
    }
    for w in &project.walls {
        include(w.start);
        include(w.end);
    }
    for c in &project.columns {
        include(c.pos);
        if gx.len() < 2 {
            gx.push(c.pos.0);
        }
        if gy.len() < 2 {
            gy.push(c.pos.1);
        }
    }
    for r in &project.runs {
        include(r.start);
        include(r.end);
    }
    for s in &project.slabs {
        for &p in &s.boundary {
            include(p);
        }
    }

    if !min_x.is_finite() {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 12_000.0;
        max_y = 9_000.0;
    }
    (P2(min_x, min_y), P2(max_x, max_y), gx, gy)
}

fn resolve_level(project: &BimProject, level_id: Option<usize>) -> (usize, String, f64) {
    if let Some(lid) = level_id {
        if let Some(l) = project.levels.iter().find(|lv| lv.id == lid) {
            return (l.id, l.name.clone(), l.elevation_mm);
        }
    }
    project
        .levels
        .first()
        .map(|l| (l.id, l.name.clone(), l.elevation_mm))
        .unwrap_or((1, "Level 1".to_string(), 0.0))
}

/// Generates **Sheet `S-200`**: True-Scale Architectural & Structural Floor Plan (`1:100` target).
pub fn build_ded_sheet_s200_floor_plan(
    project: &BimProject,
    level_id: Option<usize>,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let (lvl_id, lvl_name, lvl_elev_mm) = resolve_level(project, level_id);
    let (mut w_min, mut w_max, gx, gy) = project_world_bounds(project);
    if let Some(ref ctx) = config.site_context {
        for &[ex, ey] in &ctx.parcel_enu_m {
            let x = ex * 1000.0;
            let y = ey * 1000.0;
            w_min = P2(w_min.0.min(x), w_min.1.min(y));
            w_max = P2(w_max.0.max(x), w_max.1.max(y));
        }
        for nb in &ctx.neighbor_footprints {
            for &[ex, ey] in &nb.polygon_enu_m {
                if ex.abs() <= 28.0 && ey.abs() <= 28.0 {
                    let x = ex * 1000.0;
                    let y = ey * 1000.0;
                    w_min = P2(w_min.0.min(x), w_min.1.min(y));
                    w_max = P2(w_max.0.max(x), w_max.1.max(y));
                }
            }
        }
    }
    let req_scale = match config.scale {
        DedScale::Auto => DedScale::S1_100,
        other => other,
    };
    let vp = OrthogonalViewport2D::fit(22.0, 26.0, 298.0, 246.0, w_min, w_max, req_scale, 22.0);
    let mut svg = String::with_capacity(16_384);
    let mut placer = AntiCollisionPlacer::new();
    let title = format!("Architectural & Structural Floor Plan — {lvl_name}");
    begin_a3_ded_svg(&mut svg, &title);

    // Drawing header label
    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">PLAN VIEW — {} (EL. {:+.2} m)</text>
  <text x="18.0" y="24.2" font-size="2.2" fill="#64748b">DIMENSIONS IN MILLIMETERS • TRUE SCALE {}</text>"##,
        escape_xml(&lvl_name),
        lvl_elev_mm / 1000.0,
        DedScale::format_label(vp.scale_denom),
    );

    // 0. Pure-vector Site Parcel, GSB Setback & Real OSM Neighbor Context (0% raster)
    if let Some(ref ctx) = config.site_context {
        super::draw_site_context_overlay_svg(&mut svg, &vp, ctx, true);
        super::draw_true_north_arrow_svg(&mut svg, 314.0, 38.0, 7.5, ctx.true_north_deg);
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }

    // 1. Slabs & shaft opening voids (projection weight)
    let mut element_count = 0usize;
    for s in project.slabs.iter().filter(|s| s.level_id == lvl_id && !s.is_roof) {
        let slab_ring = s.effective_boundary_ring(8.0, 48);
        if slab_ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &slab_ring);
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="#f8fafc" stroke="#475569" stroke-width="{:.2}"/>"##,
                Iso128LineWeight::Projection.stroke_mm(),
            );
            for op in &s.openings {
                if op.len() >= 3 {
                    let op_pts = ring_to_svg_points(&vp, op);
                    let p0 = vp.world_to_paper(op[0]);
                    let p2 = vp.world_to_paper(op[2 % op.len()]);
                    let _ = writeln!(
                        svg,
                        r##"  <polygon points="{op_pts}" fill="#ffffff" stroke="#0f172a" stroke-width="{:.2}"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#64748b" stroke-width="0.14"/>"##,
                        Iso128LineWeight::Projection.stroke_mm(),
                        p0.0,
                        p0.1,
                        p2.0,
                        p2.1,
                    );
                }
            }
            element_count += 1;
        }
    }

    // 2. Grid lines & bubbles
    if config.show_grid_bubbles {
        draw_grid_axes_and_bubbles(&mut svg, &vp, &project.grids, &mut placer);
    }

    // 3. Cut walls (ISO 128 0.50mm + hatch) and hosted openings
    for w in project.walls.iter().filter(|w| w.base_level_id == lvl_id) {
        let ring = w.footprint_ring();
        if ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &ring);
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="url(#iso_cut_hatch)" stroke="#0f172a" stroke-width="{:.2}"/>"##,
                Iso128LineWeight::Cut.stroke_mm(),
            );
            element_count += 1;
        }
    }

    // 4. Cut structural columns (filled hatch + 0.50mm border + anti-collision tag)
    for c in project
        .columns
        .iter()
        .filter(|c| c.base_level_id == lvl_id || c.top_level_id == lvl_id)
    {
        let ring = c.footprint_ring();
        if ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &ring);
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="#1e293b" stroke="#0f172a" stroke-width="{:.2}"/>"##,
                Iso128LineWeight::Cut.stroke_mm(),
            );
            if config.show_member_tags {
                let pc = vp.world_to_paper(c.pos);
                let tag = format!("{} ({:.0}x{:.0})", c.name, c.width_mm, c.depth_mm);
                let tw = (tag.len() as f64 * 1.15).clamp(8.0, 22.0);
                if let Some(rect) = placer.place_centered(pc.0 + 4.5, pc.1 - 3.5, tw, 2.8, 0.4) {
                    let _ = writeln!(
                        svg,
                        r##"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="0.4" fill="#ffffff" fill-opacity="0.90"/>
  <text x="{:.2}" y="{:.2}" font-size="1.9" font-weight="bold" text-anchor="middle" fill="#0f172a">{}</text>"##,
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        rect.x + rect.w * 0.5,
                        rect.y + 2.0,
                        escape_xml(&tag),
                    );
                }
            }
            element_count += 1;
        }
    }

    // 5. Room labels (if auto-detected rooms exist on this level)
    for rm in project.rooms.iter().filter(|r| r.level_id == lvl_id) {
        let p = vp.world_to_paper(rm.seed_point);
        let label = format!("{} ({:.1} m²)", rm.name, rm.area_m2);
        let tw = (label.len() as f64 * 1.3).clamp(12.0, 28.0);
        if let Some(rect) = placer.place_centered(p.0, p.1, tw, 3.6, 0.6) {
            let _ = writeln!(
                svg,
                r##"  <text x="{:.2}" y="{:.2}" font-size="2.3" font-weight="bold" text-anchor="middle" fill="#0c4a6e">{}</text>"##,
                rect.x + rect.w * 0.5,
                rect.y + 2.5,
                escape_xml(&label),
            );
        }
    }

    // 6. Chained two-tier dimensions
    if config.show_dimensions {
        draw_chained_dimensions(&mut svg, &vp, &gx, &gy);
    }

    let mut notes = vec![
        "All dimensions in millimeters (mm); elevations in meters (m).".to_string(),
        "Cut walls & columns drawn with ISO 128 0.50mm line weight.".to_string(),
        "Verify slab shaft openings against MEP coordination sheet S-116.".to_string(),
        "Do not scale directly from printed sheet; follow figured dimensions.".to_string(),
        format!("Bidirectionally generated from IFCX ECS ({element_count} plan entities)."),
    ];
    let site_sig = if let Some(ref ctx) = config.site_context {
        notes.push(format!(
            "Site WGS84 {:.5}°, {:.5}° | SNI 1726 {} Sds {:.2}g / SDC {}.",
            ctx.origin_lat_lon.0, ctx.origin_lat_lon.1, ctx.site_class, ctx.sds_g, ctx.sdc
        ));
        format!(
            "{:.5},{:.5},{}",
            ctx.origin_lat_lon.0,
            ctx.origin_lat_lon.1,
            ctx.neighbor_footprints.len()
        )
    } else {
        String::new()
    };
    let seal = compute_sha256_hex(&format!(
        "S-200|{}|{}|{}|{element_count}|{site_sig}",
        project.project_name, lvl_name, config.revision
    ));
    let seal_short = &seal[..16];

    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-200",
        "FLOOR PLAN",
        &format!("{lvl_name} ({:+.2}m)", lvl_elev_mm / 1000.0),
        vp.scale_denom,
        &config.revision,
        &config.drawn_by,
        &notes,
        seal_short,
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-200".to_string(),
        title,
        scale_label: DedScale::format_label(vp.scale_denom),
        scale_denom: vp.scale_denom,
        svg_content: svg,
        sha256_seal: seal,
        element_count,
        summary: format!(
            "Sheet S-200 Floor Plan ({lvl_name}, {}, {element_count} elements, 0% raster)",
            DedScale::format_label(vp.scale_denom)
        ),
    }
}

/// Generates **Sheet `S-201`**: True-Scale Structural Beam & Slab Framing Plan (`1:50` target).
pub fn build_ded_sheet_s201_framing_plan(
    project: &BimProject,
    level_id: Option<usize>,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let (lvl_id, lvl_name, lvl_elev_mm) = resolve_level(project, level_id);
    let (w_min, w_max, gx, gy) = project_world_bounds(project);
    let req_scale = match config.scale {
        DedScale::Auto => DedScale::S1_50,
        other => other,
    };
    let vp = OrthogonalViewport2D::fit(22.0, 26.0, 298.0, 246.0, w_min, w_max, req_scale, 22.0);
    let mut svg = String::with_capacity(16_384);
    let mut placer = AntiCollisionPlacer::new();
    let title = format!("Structural Beam & Slab Framing Plan — {lvl_name}");
    begin_a3_ded_svg(&mut svg, &title);

    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">FRAMING PLAN — {} (EL. {:+.2} m)</text>
  <text x="18.0" y="24.2" font-size="2.2" fill="#64748b">STRUCTURAL BEAMS, COLUMNS &amp; SLABS • TRUE SCALE {}</text>"##,
        escape_xml(&lvl_name),
        lvl_elev_mm / 1000.0,
        DedScale::format_label(vp.scale_denom),
    );

    let mut element_count = 0usize;
    let mut beam_count = 0usize;
    let mut col_count = 0usize;
    let mut slab_count = 0usize;

    // 1. Slab boundaries + thickness callout
    for s in project.slabs.iter().filter(|s| s.level_id == lvl_id && !s.is_roof) {
        let slab_ring = s.effective_boundary_ring(8.0, 48);
        if slab_ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &slab_ring);
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="#f1f5f9" stroke="#64748b" stroke-width="{:.2}"/>"##,
                Iso128LineWeight::Projection.stroke_mm(),
            );
            let cx = slab_ring.iter().map(|p| p.0).sum::<f64>() / slab_ring.len() as f64;
            let cy = slab_ring.iter().map(|p| p.1).sum::<f64>() / slab_ring.len() as f64;
            let cp = vp.world_to_paper(P2(cx, cy));
            let tag = format!("{} t={:.0}mm", s.name, s.thickness_mm);
            if let Some(rect) = placer.place_centered(cp.0, cp.1, 20.0, 3.2, 0.5) {
                let _ = writeln!(
                    svg,
                    r##"  <text x="{:.2}" y="{:.2}" font-size="2.1" font-weight="bold" text-anchor="middle" fill="#475569">{}</text>"##,
                    rect.x + rect.w * 0.5,
                    rect.y + 2.2,
                    escape_xml(&tag),
                );
            }
            slab_count += 1;
            element_count += 1;
        }
    }

    // 2. Structural grids & bubbles
    if config.show_grid_bubbles {
        draw_grid_axes_and_bubbles(&mut svg, &vp, &project.grids, &mut placer);
    }

    // 3. Beams & braces (hidden soffit outline 0.18mm dashed + centerline + member mark)
    let hidden_dash = Iso128LineWeight::Hidden.dash_array().unwrap_or("1.8,1.0");
    for r in project.runs.iter().filter(|r| {
        r.level_id == lvl_id
        && matches!(
            r.category,
            RunCategory::StructuralBeam | RunCategory::StructuralBrace | RunCategory::StripFooting
        )
    }) {
        let ring = r.footprint_ring();
        if ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &ring);
            let cl_chords = r.centerline_chords(8.0, 48);
            let (mid_x, mid_y) = if r.is_curved() && cl_chords.len() >= 2 {
                let cl_pts = ring_to_svg_points(&vp, &cl_chords);
                let _ = writeln!(
                    svg,
                    r##"  <polygon points="{pts}" fill="#dbeafe" fill-opacity="0.32" stroke="#1e3a8a" stroke-width="{:.2}" stroke-dasharray="{hidden_dash}"/>
  <polyline points="{cl_pts}" fill="none" stroke="#1e40af" stroke-width="0.16"/>"##,
                    Iso128LineWeight::Hidden.stroke_mm(),
                );
                let mp = vp.world_to_paper(r.effective_alignment().point_at(0.5));
                (mp.0, mp.1)
            } else {
                let a = vp.world_to_paper(r.start);
                let b = vp.world_to_paper(r.end);
                let _ = writeln!(
                    svg,
                    r##"  <polygon points="{pts}" fill="#dbeafe" fill-opacity="0.32" stroke="#1e3a8a" stroke-width="{:.2}" stroke-dasharray="{hidden_dash}"/>
  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#1e40af" stroke-width="0.16"/>"##,
                    Iso128LineWeight::Hidden.stroke_mm(),
                    a.0,
                    a.1,
                    b.0,
                    b.1,
                );
                (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1))
            };
            if config.show_member_tags {
                let span_m = r.length_mm(lvl_elev_mm) / 1000.0;
                let tag = format!("{} {:.0}x{:.0} ({span_m:.1}m)", r.name, r.width_mm, r.depth_mm);
                let tw = (tag.len() as f64 * 1.05).clamp(10.0, 26.0);
                if let Some(rect) = placer.place_centered(mid_x, mid_y, tw, 2.7, 0.35) {
                    let _ = writeln!(
                        svg,
                        r##"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="0.3" fill="#ffffff" fill-opacity="0.92"/>
  <text x="{:.2}" y="{:.2}" font-size="1.8" font-weight="bold" text-anchor="middle" fill="#1e3a8a">{}</text>"##,
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        rect.x + rect.w * 0.5,
                        rect.y + 1.9,
                        escape_xml(&tag),
                    );
                }
            }
            beam_count += 1;
            element_count += 1;
        }
    }

    // 4. Columns (cut solid 0.50mm border)
    for c in project
        .columns
        .iter()
        .filter(|c| c.base_level_id == lvl_id || c.top_level_id == lvl_id)
    {
        let ring = c.footprint_ring();
        if ring.len() >= 3 {
            let pts = ring_to_svg_points(&vp, &ring);
            let _ = writeln!(
                svg,
                r##"  <polygon points="{pts}" fill="url(#iso_col_hatch)" stroke="#0f172a" stroke-width="{:.2}"/>"##,
                Iso128LineWeight::Cut.stroke_mm(),
            );
            col_count += 1;
            element_count += 1;
        }
    }

    // 5. Chained dimensions
    if config.show_dimensions {
        draw_chained_dimensions(&mut svg, &vp, &gx, &gy);
    }

    if let Some(ref ctx) = config.site_context {
        super::draw_site_context_overlay_svg(&mut svg, &vp, ctx, false);
        super::draw_true_north_arrow_svg(&mut svg, 314.0, 38.0, 7.5, ctx.true_north_deg);
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }

    let site_sig = config
        .site_context
        .as_ref()
        .map(|c| format!("{:.5},{:.5}", c.origin_lat_lon.0, c.origin_lat_lon.1))
        .unwrap_or_default();
    let notes = vec![
        format!("Beams on level: {beam_count} | Columns: {col_count} | Slabs: {slab_count}."),
        "Beam edges shown dashed (ISO 128 0.18mm hidden soffit line).".to_string(),
        "Refer to Sheet S-202 for column splices & S-120 for rebar BBS.".to_string(),
        "Concrete cover: 40mm beams/columns, 20mm slabs (SNI 2847:2019).".to_string(),
        "Verify punching shear b0 perimeters against Sheet S-122.".to_string(),
    ];
    let seal = compute_sha256_hex(&format!(
        "S-201|{}|{}|{}|{element_count}|{site_sig}",
        project.project_name, lvl_name, config.revision
    ));
    let seal_short = &seal[..16];

    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-201",
        "FRAMING & SLABS",
        &format!("{lvl_name} ({:+.2}m)", lvl_elev_mm / 1000.0),
        vp.scale_denom,
        &config.revision,
        &config.drawn_by,
        &notes,
        seal_short,
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-201".to_string(),
        title,
        scale_label: DedScale::format_label(vp.scale_denom),
        scale_denom: vp.scale_denom,
        svg_content: svg,
        sha256_seal: seal,
        element_count,
        summary: format!(
            "Sheet S-201 Framing Plan ({lvl_name}, {}, {beam_count} beams / {col_count} cols / {slab_count} slabs, 0% raster)",
            DedScale::format_label(vp.scale_denom)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::csg::P3;
    use crate::core::ded_engine::projection::{project_point_to_2d, CutPlaneKind};

    #[test]
    fn ded_projection_and_iso128_weights_are_exact() {
        let p: P3 = [3_000.0, 4_000.0, 7_200.0];
        assert_eq!(project_point_to_2d(p, CutPlaneKind::PlanZ(1_500.0)), P2(3_000.0, 4_000.0));
        assert_eq!(project_point_to_2d(p, CutPlaneKind::SectionX(0.0)), P2(4_000.0, 7_200.0));
        assert_eq!(project_point_to_2d(p, CutPlaneKind::SectionY(0.0)), P2(3_000.0, 7_200.0));

        assert!((Iso128LineWeight::Cut.stroke_mm() - 0.50).abs() < 1e-9);
        assert!((Iso128LineWeight::Projection.stroke_mm() - 0.25).abs() < 1e-9);
        assert!((Iso128LineWeight::Hidden.stroke_mm() - 0.18).abs() < 1e-9);
        assert!((Iso128LineWeight::Dimension.stroke_mm() - 0.13).abs() < 1e-9);
        assert!(Iso128LineWeight::Hidden.dash_array().is_some());
        assert!(Iso128LineWeight::GridCenter.dash_array().is_some());
        assert!(Iso128LineWeight::Cut.dash_array().is_none());

        // True scale 1:100 maps 10,000 mm world length -> exact 100.0 mm paper length
        let vp = OrthogonalViewport2D::fit(
            0.0,
            0.0,
            298.0,
            246.0,
            P2(0.0, 0.0),
            P2(10_000.0, 8_000.0),
            DedScale::S1_100,
            10.0,
        );
        assert_eq!(vp.scale_denom, 100.0);
        assert!((vp.len_to_paper(10_000.0) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn ded_anti_collision_placer_prevents_overlaps() {
        let mut placer = AntiCollisionPlacer::new();
        let a = placer.place_centered(50.0, 50.0, 10.0, 4.0, 0.5).expect("First tag fits");
        let b = placer.place_centered(50.0, 50.0, 10.0, 4.0, 0.5).expect("Second tag shifts cleanly");
        assert!(!a.intersects(&b, 0.4), "Anti-collision tags must not overlap");
        assert_eq!(placer.placed_count(), 2);
    }

    #[test]
    fn ded_sheets_s200_and_s201_are_pure_vector_and_deterministic() {
        let project = BimProject::sample_bimcraft_building();
        let cfg = DedPlanConfig::default();

        let s200_a = build_ded_sheet_s200_floor_plan(&project, None, &cfg);
        let s200_b = build_ded_sheet_s200_floor_plan(&project, None, &cfg);
        assert_eq!(s200_a.sheet_code, "S-200");
        assert_eq!(s200_a.sha256_seal, s200_b.sha256_seal);
        assert!(!s200_a.svg_content.contains("<image"), "S-200 must stay strictly 0% raster");
        assert!(s200_a.svg_content.contains("viewBox=\"0 0 420.0 297.0\""));
        assert!(s200_a.svg_content.contains("ISO 128 LINE WEIGHTS"));
        assert!(s200_a.element_count > 0);

        let s201_a = build_ded_sheet_s201_framing_plan(&project, None, &cfg);
        let s201_b = build_ded_sheet_s201_framing_plan(&project, None, &cfg);
        assert_eq!(s201_a.sheet_code, "S-201");
        assert_eq!(s201_a.sha256_seal, s201_b.sha256_seal);
        assert!(!s201_a.svg_content.contains("<image"), "S-201 must stay strictly 0% raster");
        assert!(s201_a.svg_content.contains("FRAMING PLAN"));
        assert!(s201_a.svg_content.contains("S-201"));
    }
}
