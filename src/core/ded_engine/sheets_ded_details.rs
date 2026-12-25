//! DED 2D Detail, Foundation, Section & Schedule Generators (`S-202` – `S-205`).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::core::bim::{BimProject, RunCategory};
use crate::core::ded_engine::layout_2d::{
    draw_chained_dimensions, draw_grid_axes_and_bubbles, AntiCollisionPlacer,
};
use crate::core::ded_engine::projection::{
    project_point_to_2d, CutPlaneKind, DedScale, Iso128LineWeight, OrthogonalViewport2D,
};
use crate::core::ded_engine::rebar_detail::{
    draw_footing_section_detail_1_20, draw_rc_section_detail_1_20, RcSectionDetailSpec,
};
use crate::core::ded_engine::{
    begin_a3_ded_svg, compute_sha256_hex, draw_a3_title_block_with_profile, escape_xml,
    DedPlanConfig,
    DedSheetExport,
};
use crate::core::geom::P2;

/// Generates **Sheet `S-202`**: True-Scale `1:20` Column Cross-Section Details & Confinement Schedule.
pub fn build_ded_sheet_s202_column_details(
    project: &BimProject,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let mut svg = String::with_capacity(16_384);
    let title = "Column Reinforcement Details & Splices (1:20)".to_string();
    begin_a3_ded_svg(&mut svg, &title);
    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">COLUMN REINFORCEMENT DETAILS — TRUE SCALE 1:20</text>
  <text x="18.0" y="24.2" font-size="2.2" fill="#64748b">SNI 2847:2019 §18.7 SPECIAL MOMENT FRAME CONFINEMENT &amp; 135° SEISMIC HOOPS</text>"##,
    );

    // Deduplicate column types by (width, depth)
    let mut unique: BTreeMap<(i64, i64), (String, usize, f64, f64)> = BTreeMap::new();
    for c in &project.columns {
        let key = (c.width_mm.round() as i64, c.depth_mm.round() as i64);
        let e = unique
            .entry(key)
            .or_insert_with(|| (c.name.clone(), 0, c.width_mm, c.depth_mm));
        e.1 += 1;
    }
    let specs: Vec<(RcSectionDetailSpec, usize)> = if unique.is_empty() {
        vec![(RcSectionDetailSpec::column_default("C1-TYP", 500.0, 500.0), 1)]
    } else {
        unique
            .into_values()
            .take(6)
            .map(|(nm, cnt, w, d)| (RcSectionDetailSpec::column_default(nm, w, d), cnt))
            .collect()
    };

    for (idx, (spec, _cnt)) in specs.iter().enumerate() {
        let col = idx % 3;
        let row = idx / 3;
        let cx = 72.0 + col as f64 * 98.0;
        let cy = 78.0 + row as f64 * 92.0;
        draw_rc_section_detail_1_20(&mut svg, cx, cy, 20.0, spec);
    }

    // Column summary table (bottom left)
    let ty = 224.0;
    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="{ty:.1}" width="296.0" height="50.0" fill="#f8fafc" stroke="#334155" stroke-width="0.28"/>
  <rect x="20.0" y="{ty:.1}" width="296.0" height="7.0" fill="#0b1427"/>
  <text x="24.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">MARK</text>
  <text x="72.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">SIZE (mm)</text>
  <text x="128.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">QTY</text>
  <text x="160.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">LONGITUDINAL</text>
  <text x="228.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">HOOPS (Lo)</text>
  <text x="278.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#d0ebe1">COVER</text>"##,
        ty + 4.8,
        ty + 4.8,
        ty + 4.8,
        ty + 4.8,
        ty + 4.8,
        ty + 4.8,
    );
    let mut ry = ty + 12.2;
    for (spec, cnt) in &specs {
        let total_bars = spec.top_bars * 2 + spec.top_bars.saturating_sub(2) * 2;
        let _ = writeln!(
            svg,
            r##"  <text x="24.0" y="{ry:.1}" font-size="2.1" font-weight="bold" fill="#0f172a">{}</text>
  <text x="72.0" y="{ry:.1}" font-size="2.1" fill="#334155">{:.0} x {:.0}</text>
  <text x="128.0" y="{ry:.1}" font-size="2.1" fill="#334155">{cnt}</text>
  <text x="160.0" y="{ry:.1}" font-size="2.1" fill="#0f172a">{total_bars} D{:.0} (fy 420 MPa)</text>
  <text x="228.0" y="{ry:.1}" font-size="2.1" fill="#b91c1c">D{:.0}-{:.0} mm</text>
  <text x="278.0" y="{ry:.1}" font-size="2.1" fill="#334155">{:.0} mm</text>"##,
            escape_xml(&spec.mark),
            spec.width_mm,
            spec.depth_mm,
            spec.main_bar_dia_mm,
            spec.stirrup_dia_mm,
            spec.stirrup_spacing_mm,
            spec.cover_mm,
        );
        ry += 5.4;
    }

    let notes = vec![
        "Confinement zone Lo = max(h, Hn/6, 450 mm) at both ends.".to_string(),
        "Lap splices located strictly within mid-half of clear height.".to_string(),
        "All hoop hooks bent 135° with min 6db (>=75 mm) extension.".to_string(),
        "Cross-check column axial-moment ratios with Sheet S-100.".to_string(),
    ];
    if let Some(ref ctx) = config.site_context {
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }
    let site_sig = config
        .site_context
        .as_ref()
        .map(|c| format!("{:.5},{:.5}", c.origin_lat_lon.0, c.origin_lat_lon.1))
        .unwrap_or_default();
    let seal = compute_sha256_hex(&format!(
        "S-202|{}|{}|{}|{site_sig}",
        project.project_name,
        config.revision,
        specs.len()
    ));
    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-202",
        "COLUMN DETAILS",
        "All Levels (Typical)",
        20.0,
        &config.revision,
        &config.drawn_by,
        &notes,
        &seal[..16],
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-202".to_string(),
        title,
        scale_label: "1:20".to_string(),
        scale_denom: 20.0,
        svg_content: svg,
        sha256_seal: seal,
        element_count: specs.len(),
        summary: format!("Sheet S-202 Column Details (1:20, {} column types, 0% raster)", specs.len()),
    }
}

/// Generates **Sheet `S-203`**: Foundation Layout Plan & True-Scale `1:20` Pad Footing Detail.
pub fn build_ded_sheet_s203_foundation_plan(
    project: &BimProject,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let mut svg = String::with_capacity(16_384);
    let title = "Foundation Layout Plan & Footing Detail".to_string();
    begin_a3_ded_svg(&mut svg, &title);

    // Compute plan bounds from footings / columns / grids
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut gx = Vec::new();
    let mut gy = Vec::new();
    for f in &project.footings {
        min_x = min_x.min(f.pos.0 - f.width_mm);
        max_x = max_x.max(f.pos.0 + f.width_mm);
        min_y = min_y.min(f.pos.1 - f.length_mm);
        max_y = max_y.max(f.pos.1 + f.length_mm);
        gx.push(f.pos.0);
        gy.push(f.pos.1);
    }
    for g in &project.grids {
        min_x = min_x.min(g.start.0).min(g.end.0);
        max_x = max_x.max(g.start.0).max(g.end.0);
        min_y = min_y.min(g.start.1).min(g.end.1);
        max_y = max_y.max(g.start.1).max(g.end.1);
    }
    if !min_x.is_finite() {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 12_000.0;
        max_y = 9_000.0;
    }

    let vp = OrthogonalViewport2D::fit(22.0, 28.0, 200.0, 220.0, P2(min_x, min_y), P2(max_x, max_y), DedScale::Auto, 18.0);
    let mut placer = AntiCollisionPlacer::new();

    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">FOUNDATION PLAN ({}) &amp; FOOTING DETAIL (1:20)</text>"##,
        DedScale::format_label(vp.scale_denom),
    );

    if config.show_grid_bubbles {
        draw_grid_axes_and_bubbles(&mut svg, &vp, &project.grids, &mut placer);
    }

    for f in &project.footings {
        let ring = f.footprint_ring();
        let mut pts = String::new();
        for (i, &p) in ring.iter().enumerate() {
            let pp = vp.world_to_paper(p);
            if i > 0 {
                pts.push(' ');
            }
            let _ = write!(pts, "{:.2},{:.2}", pp.0, pp.1);
        }
        let pc = vp.world_to_paper(f.pos);
        let _ = writeln!(
            svg,
            r##"  <polygon points="{pts}" fill="url(#iso_cut_hatch)" stroke="#0f172a" stroke-width="{:.2}"/>
  <text x="{:.2}" y="{:.2}" font-size="1.9" font-weight="bold" text-anchor="middle" fill="#0b1427">{}</text>"##,
            Iso128LineWeight::Cut.stroke_mm(),
            pc.0,
            pc.1 + 0.8,
            escape_xml(&f.name),
        );
    }

    if config.show_dimensions {
        draw_chained_dimensions(&mut svg, &vp, &gx, &gy);
    }

    // Typical footing 1:20 cross-section detail on right half of drawing area
    let (typ_name, typ_w, typ_t) = project
        .footings
        .first()
        .map(|f| (f.name.clone(), f.width_mm, f.thickness_mm))
        .unwrap_or_else(|| ("F1-TYP".to_string(), 1_600.0, 450.0));
    draw_footing_section_detail_1_20(&mut svg, 272.0, 148.0, 20.0, &typ_name, typ_w, typ_t, 450.0);

    if let Some(ref ctx) = config.site_context {
        super::draw_site_context_overlay_svg(&mut svg, &vp, ctx, false);
        super::draw_true_north_arrow_svg(&mut svg, 212.0, 40.0, 6.5, ctx.true_north_deg);
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }
    let site_sig = config
        .site_context
        .as_ref()
        .map(|c| format!("{:.5},{:.5}", c.origin_lat_lon.0, c.origin_lat_lon.1))
        .unwrap_or_default();
    let notes = vec![
        format!("Total pad footings: {}.", project.footings.len()),
        "Minimum bearing depth: verify against Sheet S-113 geotech log.".to_string(),
        "Provide 50mm lean concrete blinding (fc' 10 MPa) under footings.".to_string(),
        "Minimum concrete cover against cast-in-earth: 75mm.".to_string(),
    ];
    let seal = compute_sha256_hex(&format!(
        "S-203|{}|{}|{}|{site_sig}",
        project.project_name,
        config.revision,
        project.footings.len()
    ));
    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-203",
        "FOUNDATION PLAN",
        "Substructure & Detail",
        vp.scale_denom,
        &config.revision,
        &config.drawn_by,
        &notes,
        &seal[..16],
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-203".to_string(),
        title,
        scale_label: DedScale::format_label(vp.scale_denom),
        scale_denom: vp.scale_denom,
        svg_content: svg,
        sha256_seal: seal,
        element_count: project.footings.len(),
        summary: format!(
            "Sheet S-203 Foundation Plan ({}, {} footings + 1:20 detail, 0% raster)",
            DedScale::format_label(vp.scale_denom),
            project.footings.len()
        ),
    }
}

/// Generates **Sheet `S-204`**: Orthogonal Building Cross-Sections `A-A` (`SectionY`) & `B-B` (`SectionX`).
pub fn build_ded_sheet_s204_sections(
    project: &BimProject,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let mut svg = String::with_capacity(16_384);
    let title = "Building Structural Cross-Sections A-A & B-B".to_string();
    begin_a3_ded_svg(&mut svg, &title);
    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">STRUCTURAL CROSS-SECTIONS — A-A (X-Z) &amp; B-B (Y-Z)</text>"##,
    );

    let level_z = |id: usize| -> f64 {
        project
            .levels
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.elevation_mm)
            .unwrap_or(0.0)
    };
    let z_min = project.levels.iter().map(|l| l.elevation_mm).fold(0.0_f64, f64::min) - 1_200.0;
    let z_max = project.levels.iter().map(|l| l.elevation_mm).fold(3_600.0_f64, f64::max) + 1_200.0;

    let draw_section = |svg: &mut String, plane: CutPlaneKind, label: &str, py: f64, ph: f64| {
        let mut h_min = f64::INFINITY;
        let mut h_max = f64::NEG_INFINITY;
        for c in &project.columns {
            let p = project_point_to_2d([c.pos.0, c.pos.1, 0.0], plane);
            h_min = h_min.min(p.0);
            h_max = h_max.max(p.0);
        }
        if !h_min.is_finite() {
            h_min = 0.0;
            h_max = 12_000.0;
        }
        let vp = OrthogonalViewport2D::fit(36.0, py, 280.0, ph, P2(h_min, z_min), P2(h_max, z_max), DedScale::Auto, 12.0);
        let _ = writeln!(
            svg,
            r##"  <text x="20.0" y="{:.1}" font-size="2.8" font-weight="bold" fill="#0b1427">{label} ({})</text>"##,
            py + 6.0,
            DedScale::format_label(vp.scale_denom),
        );

        // Datum level lines
        for lv in &project.levels {
            let p0 = vp.world_to_paper(P2(h_min, lv.elevation_mm));
            let p1 = vp.world_to_paper(P2(h_max, lv.elevation_mm));
            let _ = writeln!(
                svg,
                r##"  <line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#64748b" stroke-width="0.14" stroke-dasharray="3.0,1.2"/>
  <text x="{:.2}" y="{:.2}" font-size="1.9" text-anchor="end" fill="#334155">{} ({:+.2}m)</text>"##,
                p0.0 - 4.0,
                p0.1,
                p1.0 + 4.0,
                p1.1,
                p0.0 - 5.0,
                p0.1 + 0.6,
                escape_xml(&lv.name),
                lv.elevation_mm / 1000.0,
            );
        }

        // Columns in elevation
        for c in &project.columns {
            let zb = level_z(c.base_level_id);
            let zt = level_z(c.top_level_id);
            let a = vp.world_to_paper(project_point_to_2d([c.pos.0, c.pos.1, zb], plane));
            let b = vp.world_to_paper(project_point_to_2d([c.pos.0, c.pos.1, zt], plane));
            let hw = vp.len_to_paper(c.width_mm * 0.5).max(0.7);
            let _ = writeln!(
                svg,
                r##"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#cbd5e1" stroke="#0f172a" stroke-width="{:.2}"/>"##,
                a.0 - hw,
                b.1.min(a.1),
                hw * 2.0,
                (a.1 - b.1).abs(),
                Iso128LineWeight::Cut.stroke_mm(),
            );
        }

        // Slabs
        for s in &project.slabs {
            let z = level_z(s.level_id);
            let th = vp.len_to_paper(s.thickness_mm).max(0.6);
            let mut sx_min = f64::INFINITY;
            let mut sx_max = f64::NEG_INFINITY;
            for &pt in &s.boundary {
                let p = vp.world_to_paper(project_point_to_2d([pt.0, pt.1, z], plane));
                sx_min = sx_min.min(p.0);
                sx_max = sx_max.max(p.0);
            }
            if sx_min.is_finite() {
                let py_top = vp.world_to_paper(P2(h_min, z)).1;
                let _ = writeln!(
                    svg,
                    r##"  <rect x="{sx_min:.2}" y="{py_top:.2}" width="{:.2}" height="{th:.2}" fill="#1e293b" stroke="#0f172a" stroke-width="0.25"/>"##,
                    (sx_max - sx_min).max(1.0),
                );
            }
        }
        vp.scale_denom
    };

    let s_aa = draw_section(&mut svg, CutPlaneKind::SectionY(0.0), "SECTION A-A", 28.0, 118.0);
    let _s_bb = draw_section(&mut svg, CutPlaneKind::SectionX(0.0), "SECTION B-B", 156.0, 118.0);

    let notes = vec![
        "Datum levels shown in meters relative to EL. +0.00m.".to_string(),
        "Refer to Sheet S-200/S-201 for plan cut locations.".to_string(),
        "Verify story drift limits against Sheet S-122.".to_string(),
    ];
    if let Some(ref ctx) = config.site_context {
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }
    let site_sig = config
        .site_context
        .as_ref()
        .map(|c| format!("{:.5},{:.5}", c.origin_lat_lon.0, c.origin_lat_lon.1))
        .unwrap_or_default();
    let seal = compute_sha256_hex(&format!(
        "S-204|{}|{}|{}|{site_sig}",
        project.project_name,
        config.revision,
        project.levels.len()
    ));
    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-204",
        "SECTIONS A-A / B-B",
        "Orthogonal Elevations",
        s_aa,
        &config.revision,
        &config.drawn_by,
        &notes,
        &seal[..16],
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-204".to_string(),
        title,
        scale_label: DedScale::format_label(s_aa),
        scale_denom: s_aa,
        svg_content: svg,
        sha256_seal: seal,
        element_count: project.columns.len() + project.slabs.len(),
        summary: format!(
            "Sheet S-204 Sections A-A & B-B ({}, {} levels, 0% raster)",
            DedScale::format_label(s_aa),
            project.levels.len()
        ),
    }
}

/// Generates **Sheet `S-205`**: Structural Member Schedules & SNI 2847 Rebar BBS Summary.
pub fn build_ded_sheet_s205_schedules_and_bbs(
    project: &BimProject,
    config: &DedPlanConfig,
) -> DedSheetExport {
    let mut svg = String::with_capacity(16_384);
    let title = "Structural Member Schedule & Rebar BBS Summary".to_string();
    begin_a3_ded_svg(&mut svg, &title);
    let _ = writeln!(
        svg,
        r##"  <text x="18.0" y="20.0" font-size="3.4" font-weight="bold" fill="#0b1427">STRUCTURAL MEMBER SCHEDULE &amp; REBAR BBS SUMMARY</text>"##,
    );

    // Table 1: Member Count & Quantities
    let beam_count = project
        .runs
        .iter()
        .filter(|r| matches!(r.category, RunCategory::StructuralBeam | RunCategory::StructuralBrace))
        .count();
    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="30.0" width="296.0" height="72.0" fill="#f8fafc" stroke="#334155" stroke-width="0.28"/>
  <rect x="20.0" y="30.0" width="296.0" height="7.5" fill="#0b1427"/>
  <text x="24.0" y="35.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">CATEGORY</text>
  <text x="115.0" y="35.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">COUNT</text>
  <text x="160.0" y="35.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">PRIMARY DESIGN REFERENCE</text>"##,
    );
    let mut y = 44.0;
    for (cat, cnt, ref_note) in [
        ("Datum Levels", project.levels.len(), "Section A-A / B-B (S-204)"),
        ("Structural Grids", project.grids.len(), "Floor & Framing Plans (S-200 / S-201)"),
        ("Structural Columns", project.columns.len(), "Column Details 1:20 (S-202)"),
        ("Beams & Braces", beam_count, "Framing Plan (S-201)"),
        ("Floor & Roof Slabs", project.slabs.len(), "Punching Audit (S-122)"),
        ("Pad Footings", project.footings.len(), "Foundation Plan (S-203)"),
        ("Rebar Bar Entries", project.rebars.len(), "SNI 2847 BBS Annex (S-120)"),
    ] {
        let _ = writeln!(
            svg,
            r##"  <text x="24.0" y="{y:.1}" font-size="2.2" font-weight="bold" fill="#0f172a">{cat}</text>
  <text x="115.0" y="{y:.1}" font-size="2.2" fill="#0284c7">{cnt}</text>
  <text x="160.0" y="{y:.1}" font-size="2.1" fill="#475569">{ref_note}</text>"##,
        );
        y += 8.0;
    }

    // Table 2: Aggregated Rebar BBS by Diameter & Grade
    let mut bbs: BTreeMap<(String, i64), (usize, f64, f64)> = BTreeMap::new();
    let mut total_steel_kg = 0.0_f64;
    for bar in &project.rebars {
        let key = (bar.grade.clone(), bar.diameter_mm.round() as i64);
        let len_m = (bar.single_length_mm() * bar.count as f64) / 1000.0;
        let wt_kg = bar.total_weight_kg();
        total_steel_kg += wt_kg;
        let e = bbs.entry(key).or_insert((0, 0.0, 0.0));
        e.0 += bar.count;
        e.1 += len_m;
        e.2 += wt_kg;
    }

    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="114.0" width="296.0" height="146.0" fill="#f8fafc" stroke="#334155" stroke-width="0.28"/>
  <rect x="20.0" y="114.0" width="296.0" height="7.5" fill="#0b1427"/>
  <text x="24.0" y="119.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">GRADE</text>
  <text x="80.0" y="119.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">DIA (mm)</text>
  <text x="132.0" y="119.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">BAR COUNT</text>
  <text x="188.0" y="119.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">TOTAL LEN (m)</text>
  <text x="252.0" y="119.1" font-size="2.5" font-weight="bold" fill="#d0ebe1">MASS (kg)</text>"##,
    );
    let mut by = 128.0;
    for ((grade, dia), (cnt, len_m, wt_kg)) in bbs.iter().take(16) {
        let _ = writeln!(
            svg,
            r##"  <text x="24.0" y="{by:.1}" font-size="2.2" fill="#0f172a">{}</text>
  <text x="80.0" y="{by:.1}" font-size="2.2" fill="#0f172a">D{dia}</text>
  <text x="132.0" y="{by:.1}" font-size="2.2" fill="#334155">{cnt}</text>
  <text x="188.0" y="{by:.1}" font-size="2.2" fill="#334155">{len_m:.2}</text>
  <text x="252.0" y="{by:.1}" font-size="2.2" font-weight="bold" fill="#b91c1c">{wt_kg:.1}</text>"##,
            escape_xml(grade),
        );
        by += 7.0;
    }
    let _ = writeln!(
        svg,
        r##"  <line x1="20.0" y1="248.0" x2="316.0" y2="248.0" stroke="#0f172a" stroke-width="0.35"/>
  <text x="24.0" y="255.0" font-size="2.7" font-weight="bold" fill="#0b1427">TOTAL REINFORCING STEEL MASS</text>
  <text x="310.0" y="255.0" font-size="2.9" font-weight="bold" text-anchor="end" fill="#b91c1c">{total_steel_kg:.1} kg</text>"##,
    );

    if let Some(ref ctx) = config.site_context {
        super::draw_site_geodetic_stamp_svg(&mut svg, ctx);
    }
    let mut notes = vec![
        format!("Total reinforcing steel mass: {total_steel_kg:.1} kg."),
        "Cutting-stock bar optimization (12m/6m): see Sheet S-103.".to_string(),
        "Steel unit weight based on 7,850 kg/m³ nominal density.".to_string(),
        "Confirm laps & hooks before shop bending fabrication.".to_string(),
    ];
    let site_sig = if let Some(ref ctx) = config.site_context {
        if let Some(ref verdict) = ctx.audit_verdict {
            notes.push(format!("Audit: {verdict}"));
        }
        format!("{:.5},{:.5}", ctx.origin_lat_lon.0, ctx.origin_lat_lon.1)
    } else {
        String::new()
    };
    let seal = compute_sha256_hex(&format!(
        "S-205|{}|{}|{total_steel_kg:.1}|{site_sig}",
        project.project_name, config.revision
    ));
    draw_a3_title_block_with_profile(
        &mut svg,
        &project.project_name,
        "S-205",
        "SCHEDULES & BBS",
        "Project Quantities",
        1.0,
        &config.revision,
        &config.drawn_by,
        &notes,
        &seal[..16],
        config.title_block.as_ref(),
    );

    DedSheetExport {
        sheet_code: "S-205".to_string(),
        title,
        scale_label: "N.T.S.".to_string(),
        scale_denom: 1.0,
        svg_content: svg,
        sha256_seal: seal,
        element_count: project.columns.len() + beam_count + project.footings.len() + project.rebars.len(),
        summary: format!("Sheet S-205 Schedules & BBS ({total_steel_kg:.1} kg steel, 0% raster)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ded_sheets_s202_through_s205_are_pure_vector_and_sealed() {
        let project = BimProject::sample_bimcraft_building();
        let cfg = DedPlanConfig::default();

        let s202 = build_ded_sheet_s202_column_details(&project, &cfg);
        let s203 = build_ded_sheet_s203_foundation_plan(&project, &cfg);
        let s204 = build_ded_sheet_s204_sections(&project, &cfg);
        let s205 = build_ded_sheet_s205_schedules_and_bbs(&project, &cfg);

        for (sheet, code) in [
            (&s202, "S-202"),
            (&s203, "S-203"),
            (&s204, "S-204"),
            (&s205, "S-205"),
        ] {
            assert_eq!(sheet.sheet_code, code);
            assert!(!sheet.svg_content.contains("<image"), "{code} must stay 0% raster");
            assert!(sheet.svg_content.contains(code));
            assert!(sheet.svg_content.contains("SHA-256:"));
            assert_eq!(sheet.sha256_seal.len(), 64);
        }
        assert!(s202.svg_content.contains("SCALE 1:20"));
        assert!(s204.svg_content.contains("SECTION A-A"));
        assert!(s204.svg_content.contains("SECTION B-B"));
        assert!(s205.svg_content.contains("TOTAL REINFORCING STEEL MASS"));
    }
}
