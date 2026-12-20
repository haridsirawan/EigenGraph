//! Sheets `S-109`–`S-113`: Steel Connection, Prestress Tendon, Composite Deck,
//! Reliability FORM/SORM & Deep Foundation Pure-Vector Annex SVGs.

use super::*;

/// Pure-Vector Steel Seismic Connection, Bolt Group & Panel Zone Annex SVG (`S-109`).
pub fn build_steel_connection_annex_svg(
    project_name: &str,
    studio: &crate::core::connection_studio::ConnectionStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_STEEL_CONN_S109_SHA256__";
    let r = &studio.report;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH STEEL SEISMIC CONNECTION, BOLTS &amp; PANEL ZONE ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • AISC 358-16 / 360-16 / SNI 1729 &amp; 7860 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Connection Elevation & Bolt Pattern Detail (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. BEAM-TO-COLUMN CONNECTION DETAIL &amp; HIGH-STRENGTH BOLT GRID",
        &format!(
            "{} • {} M{:.0} ({} bolts) • tp={:.0} mm • Weld a={:.0} mm",
            escape_xml(&truncate_clean(r.connection_type.label(), 36)),
            escape_xml(&truncate_clean(r.bolt_grade.label(), 22)),
            r.bolt_diameter_mm,
            r.bolt_count_n,
            r.plate_thickness_mm,
            r.weld_size_mm,
        ),
    );
    // Left half: side elevation (Column + Beam + Plate); Right half: front plate view with bolt circles
    let col_x = p1x + 92.0;
    let col_y = p1y + 84.0;
    let col_w = 110.0;
    let col_h = 330.0;
    let beam_x = col_x + col_w + 18.0;
    let beam_y = col_y + 78.0;
    let beam_w = 195.0;
    let beam_h = 174.0;
    let pl_x = col_x + col_w;
    let pl_y = beam_y - 42.0;
    let pl_w = 18.0;
    let pl_h = beam_h + 84.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{col_x:.1}" y="{col_y:.1}" width="{col_w:.1}" height="{col_h:.1}" fill="#cbd5e1" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{col_x:.1}" y1="{beam_y:.1}" x2="{:.1}" y2="{beam_y:.1}" stroke="#0284c7" stroke-width="3.0"/>
<line x1="{col_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="3.0"/>
<rect x="{pl_x:.1}" y="{pl_y:.1}" width="{pl_w:.1}" height="{pl_h:.1}" fill="#93c5fd" stroke="#1e3a8a" stroke-width="1.8"/>
<rect x="{beam_x:.1}" y="{beam_y:.1}" width="{beam_w:.1}" height="{beam_h:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{beam_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="2.2"/>
<line x1="{beam_x:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#334155" stroke-width="2.2"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0f172a">SIDE ELEVATION (d_beam={:.0}mm, d_col={:.0}mm)</text>"##,
        col_x + col_w,
        beam_y + beam_h,
        col_x + col_w,
        beam_y + beam_h,
        beam_y + 14.0,
        beam_x + beam_w,
        beam_y + 14.0,
        beam_y + beam_h - 14.0,
        beam_x + beam_w,
        beam_y + beam_h - 14.0,
        p1x + 225.0,
        p1y + 448.0,
        studio.config.beam_depth_mm,
        studio.config.col_depth_mm,
    );
    let fp_x = p1x + 485.0;
    let fp_y = p1y + 92.0;
    let fp_w = 190.0;
    let fp_h = 310.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{fp_x:.1}" y="{fp_y:.1}" width="{fp_w:.1}" height="{fp_h:.1}" rx="4" fill="#f8fafc" stroke="#1e3a8a" stroke-width="2.2"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#1e3a8a">PLATE FRONT VIEW ({:.0}x{:.0}mm)</text>"##,
        fp_x + fp_w * 0.5,
        fp_y + fp_h + 24.0,
        studio.config.plate_width_mm,
        r.plate_thickness_mm,
    );
    let b_rows = r.bolt_rows.clamp(2, 8);
    let b_cols = r.bolt_cols.clamp(1, 2);
    for ri in 0..b_rows {
        let by = fp_y + 34.0 + (ri as f64) * ((fp_h - 68.0) / (b_rows.saturating_sub(1).max(1) as f64));
        for ci in 0..b_cols {
            let bx = if b_cols == 1 {
                fp_x + fp_w * 0.5
            } else {
                fp_x + 54.0 + (ci as f64) * (fp_w - 108.0)
            };
            let _ = writeln!(
                svg,
                r##"<circle cx="{bx:.1}" cy="{by:.1}" r="10.5" fill="#0284c7" stroke="#0f172a" stroke-width="1.6"/>
<circle cx="{bx:.1}" cy="{by:.1}" r="4.0" fill="#ffffff"/>"##,
            );
        }
    }

    // Panel 2: Column Panel Zone Shear Audit & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. COLUMN PANEL ZONE SHEAR AUDIT (AISC 360 §J10.6) &amp; SEAL",
        &format!(
            "Mu={:.0} kNm • Vu={:.0} kN • Governing: {} (DCR={:.2})",
            r.applied_moment_mu_knm,
            r.applied_shear_vu_kn,
            escape_xml(&truncate_clean(&r.governing_limit_state, 32)),
            r.governing_dcr
        ),
    );
    let pz_cards = if let Some(ref pz) = r.panel_zone {
        vec![
            ("Panel Zone Shear Demand Vpz vs phi*Vn", format!("{:.1} kN vs {:.1} kN (DCR = {:.2})", pz.applied_shear_vpz_kn, pz.design_shear_capacity_phi_vn_kn, pz.panel_zone_dcr), if pz.is_panel_zone_safe { "#059669" } else { "#d97706" }),
            ("Column Web Doubler Plate Requirement", if pz.doubler_plate_required { format!("REQUIRED: +{:.1} mm Doubler Plate", pz.recommended_doubler_thickness_mm) } else { "NOT REQUIRED (Web Adequate)".to_string() }, if pz.doubler_plate_required { "#d97706" } else { "#059669" }),
            ("Continuity (Transverse Stiffener) Plates", if pz.continuity_plates_required { "REQUIRED at Beam Flanges (AISC J10.1/J10.2)".to_string() } else { "NOT REQUIRED".to_string() }, if pz.continuity_plates_required { "#0284c7" } else { "#059669" }),
            ("Web Local Yielding / Web Crippling phi*Rn", format!("{:.0} kN / {:.0} kN", pz.web_local_yielding_phi_rn_kn, pz.web_crippling_phi_rn_kn), "#0369a1"),
            ("Total High-Strength Bolts in Building", format!("{} Bolts across {} Beam-Column Joints", studio.total_bolts_building, studio.joints_3d.len()), "#0f172a"),
        ]
    } else {
        vec![
            ("Connection Shear Mode", "Pinned Single-Plate Shear Tab (Mu = 0 kNm)".to_string(), "#0284c7"),
            ("Applied Gravity/Seismic Shear Vu", format!("{:.1} kN | Axial Pu = {:.1} kN", r.applied_shear_vu_kn, r.applied_axial_pu_kn), "#0369a1"),
            ("Panel Zone Moment Transfer", "N/A — Pinned Web Shear Release Only".to_string(), "#475569"),
            ("Plate Yield & Fu Grade", format!("Fy={:.0} MPa / Fu={:.0} MPa (tp={:.0} mm)", r.plate_fy_mpa, r.plate_fu_mpa, r.plate_thickness_mm), "#0f172a"),
            ("Total High-Strength Bolts in Building", format!("{} Bolts across {} Beam-Column Joints", studio.total_bolts_building, studio.joints_3d.len()), "#059669"),
        ]
    };
    for (idx, (lbl, val, col)) in pz_cards.iter().enumerate() {
        let ry = p2y + 54.0 + (idx as f64) * 60.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 29.0,
            p2x + p2w - 26.0,
            ry + 29.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="118" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 382.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 404.0,
        p2x + 26.0,
        p2y + 428.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 454.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Steel Connection Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 478.0,
    );

    // Panel 3: AISC 358/360 Limit States Verification Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. AISC 358-16 / 360-16 / SNI 1729 LIMIT STATES VERIFICATION",
        &format!(
            "{} Limit States Audited • Overall Status: {}",
            r.limit_states.len(),
            if r.is_compliant { "COMPLIANT" } else { "REVIEW REQUIRED" }
        ),
    );
    for (idx, ls) in r.limit_states.iter().take(7).enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 62.0;
        let badge = if ls.is_safe { "#059669" } else { "#dc2626" };
        let st = if ls.is_safe { "PASS" } else { "FAIL" };
        let bar_w = (ls.demand_capacity_ratio.clamp(0.0, 1.25) / 1.25) * 140.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="52" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{} ({})</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">Demand {:.1} vs phi*Rn {:.1} | DCR = {:.2} — {}</text>
<rect x="{:.1}" y="{:.1}" width="140" height="10" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bar_w:.1}" height="10" rx="3" fill="{badge}"/>
<rect x="{:.1}" y="{:.1}" width="60" height="22" rx="4" fill="{badge}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 19.0,
            escape_xml(&truncate_clean(&ls.limit_state_name, 42)),
            escape_xml(&truncate_clean(&ls.standard_code_ref, 22)),
            p3x + 22.0,
            ry + 39.0,
            ls.factored_demand,
            ls.design_capacity,
            ls.demand_capacity_ratio,
            escape_xml(&truncate_clean(&ls.technical_notes, 34)),
            p3x + p3w - 246.0,
            ry + 21.0,
            p3x + p3w - 246.0,
            ry + 21.0,
            p3x + p3w - 90.0,
            ry + 15.0,
            p3x + p3w - 60.0,
            ry + 29.5,
        );
    }

    // Panel 4: 3D Beam-Column Joint ENU Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D BEAM-COLUMN JOINT SCHEDULE &amp; BOLT QUANTITY SUMMARY",
        &format!(
            "{} Joints • {} Total Bolts • Plate {:.0}x{:.0}x{:.0} mm",
            studio.joints_3d.len(),
            studio.total_bolts_building,
            r.plate_thickness_mm,
            studio.config.plate_width_mm,
            studio.config.beam_depth_mm,
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">JOINT       ENU (E, N, Z) m       BOLTS   PLATE(m)    GOV DCR   PANEL ZONE   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, j) in studio.joints_3d.iter().take(9).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 47.0;
        let hex = if j.is_compliant { "#059669" } else { "#dc2626" };
        let st = if j.is_compliant { "PASS" } else { "CHECK" };
        let pz_lbl = if j.doubler_required { "DOUBLER" } else { "OK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<10} ({:>5.1},{:>5.1},{:>4.1})   {:>3}    {:.2}x{:.2}    {:>5.2}     {:<7}</text>
<rect x="{:.1}" y="{:.1}" width="62" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 23.0,
            escape_xml(&truncate_clean(&j.joint_id, 10)),
            j.pos_enu_m[0],
            j.pos_enu_m[1],
            j.pos_enu_m[2],
            j.bolt_count,
            j.plate_width_m,
            j.plate_height_m,
            j.governing_dcr,
            pz_lbl,
            p4x + p4w - 90.0,
            ry + 8.0,
            p4x + p4w - 59.0,
            ry + 22.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_STEEL_CONN_S109");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.joints_3d.len() + studio.bolts_3d.len();
    let summary = format!(
        "Exported Steel Seismic Connection & Panel Zone Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Post-Tensioned & Prestressed Concrete Tendon Drape & Losses Annex SVG (`S-110`).
pub fn build_prestress_tendon_annex_svg(
    project_name: &str,
    studio: &crate::core::prestress_studio::PrestressStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_PRESTRESS_S110_SHA256__";
    let r = &studio.report;
    let ls = &r.losses;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH POST-TENSIONED &amp; PRESTRESSED TENDON DRAPE ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ACI 318-19 Ch. 24 / SNI 2847 / PCI 8th Ed. • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Longitudinal Girder Elevation & Draped Tendon Profile (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. LONGITUDINAL GIRDER ELEVATION &amp; DRAPED TENDON PROFILE",
        &format!(
            "{} • L={:.1} m • h={:.0} mm • {}x{:.1}mm (Aps={:.0} mm2)",
            escape_xml(&truncate_clean(r.profile_kind.label(), 28)),
            r.span_length_m,
            r.depth_h_mm,
            r.num_strands,
            r.strand_dia_mm,
            r.total_aps_mm2,
        ),
    );
    let gx0 = p1x + 56.0;
    let gy0 = p1y + 92.0;
    let gw = p1w - 112.0;
    let gh = 200.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{gx0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="1.2" stroke-dasharray="5,3"/>"##,
        gy0 + gh * 0.5,
        gx0 + gw,
        gy0 + gh * 0.5,
    );
    let span_l = r.span_length_m.max(1.0);
    let max_e = (r.y_bot_mm.max(r.y_top_mm)).max(200.0);
    let tendon_poly: String = r
        .tendon_profile_points
        .iter()
        .map(|pt| {
            let x = gx0 + (pt.x_m / span_l).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh * 0.5 + (pt.e_mm / max_e).clamp(-0.46, 0.46) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#d97706" stroke-width="4.2" points="{tendon_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#b45309">Tendon Drape Profile: e_end={:.0} mm | e_mid={:.0} mm | Initial Net Camber={:+.1} mm | Long-Term={:+.1} mm</text>"##,
        gx0 + 4.0,
        gy0 + gh + 28.0,
        studio.config.eccentricity_end_mm,
        studio.config.eccentricity_mid_mm,
        r.net_camber_transfer_mm,
        r.long_term_camber_mm,
    );
    let geom_cards = [
        ("Concrete Grades f'ci -> f'c", format!("{:.1} MPa -> {:.1} MPa (Ec={:.0} MPa)", r.fci_prime_mpa, r.fc_prime_mpa, r.ec_mpa)),
        ("Jacking Force -> Effective Force", format!("{:.1} kN -> {:.1} kN (Aci {})", ls.p_jack_kn, ls.p_effective_kn, escape_xml(&truncate_clean(r.aci_class.label(), 24)))),
        ("Flexural Cracking Mcr / Min 1.2*Mcr", format!("{:.1} kNm / Min {:.1} kNm", r.m_cracking_knm, r.min_flexure_req_knm)),
    ];
    for (idx, (lbl, val)) in geom_cards.iter().enumerate() {
        let ry = p1y + 346.0 + (idx as f64) * 52.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 25.0,
            p1x + p1w - 26.0,
            ry + 25.0,
        );
    }

    // Panel 2: Prestress Loss Breakdown Waterfall & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. IMMEDIATE &amp; TIME-DEPENDENT PRESTRESS LOSS WATERFALL &amp; SEAL",
        &format!(
            "fpj={:.0} -> fpi={:.0} -> fse={:.0} MPa (Total Loss {:.1} MPa / {:.1}%)",
            ls.f_pj_mpa, ls.f_pi_mpa, ls.f_se_mpa, ls.total_loss_mpa, ls.loss_percentage
        ),
    );
    let loss_items = [
        ("Curvature & Wobble Friction (df_pF)", ls.friction_loss_mpa, "#0284c7"),
        ("Anchorage Seating Draw-In (df_pA)", ls.anchorage_slip_mpa, "#0369a1"),
        ("Elastic Shortening Concrete (df_pES)", ls.elastic_shortening_mpa, "#0891b2"),
        ("Concrete Creep (df_pCR)", ls.concrete_creep_mpa, "#d97706"),
        ("Concrete Shrinkage (df_pSH)", ls.concrete_shrinkage_mpa, "#ea580c"),
        ("Strand Relaxation (df_pRE)", ls.steel_relaxation_mpa, "#dc2626"),
    ];
    let max_l = loss_items
        .iter()
        .map(|(_, v, _)| *v)
        .fold(40.0_f64, f64::max)
        * 1.15;
    for (idx, (lbl, val, col)) in loss_items.iter().enumerate() {
        let ry = p2y + 52.0 + (idx as f64) * 52.0;
        let pct = (val / ls.f_pj_mpa.max(1.0)) * 100.0;
        let bw = (val / max_l).clamp(0.02, 1.0) * 210.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{lbl}</text>
<rect x="{:.1}" y="{:.1}" width="210" height="12" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="12" rx="3" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val:.1} MPa ({pct:.1}%)</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 25.0,
            p2x + p2w - 390.0,
            ry + 15.0,
            p2x + p2w - 390.0,
            ry + 15.0,
            p2x + p2w - 26.0,
            ry + 25.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="124" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 378.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 400.0,
        p2x + 26.0,
        p2y + 424.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Prestressed / PT Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 476.0,
    );

    // Panel 3: Fiber Stress Checks at Transfer & Service + Tension Class (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FIBER STRESS AUDIT (TRANSFER &amp; SERVICE) &amp; ULTIMATE STRENGTH",
        &format!(
            "Flexure Mu={:.0}/{:.0} kNm (DCR={:.2}) • Shear Vu={:.0}/{:.0} kN (DCR={:.2})",
            r.m_ultimate_knm, r.phi_mn_knm, r.flexure_dcr, r.v_ultimate_kn, r.phi_vn_kn, r.shear_dcr
        ),
    );
    let stress_rows = [
        ("Transfer Stage Top Fiber Stress", format!("{:+.2} MPa vs Tens Lim {:+.2} MPa", r.transfer_stress.sigma_top_mpa, r.transfer_stress.allowable_tens_mpa), r.transfer_stress.top_dcr),
        ("Transfer Stage Bottom Fiber Stress", format!("{:+.2} MPa vs Comp Lim {:+.2} MPa", r.transfer_stress.sigma_bot_mpa, r.transfer_stress.allowable_comp_mpa), r.transfer_stress.bot_dcr),
        ("Service Stage Top Fiber Compression", format!("{:+.2} MPa vs Comp Lim {:+.2} MPa", r.service_stress.sigma_top_mpa, r.service_stress.allowable_comp_mpa), r.service_stress.top_dcr),
        ("Service Stage Bottom Fiber Tension", format!("{:+.2} MPa vs Tens Lim {:+.2} MPa", r.service_stress.sigma_bot_mpa, r.service_stress.allowable_tens_mpa), r.service_stress.bot_dcr),
        ("Ultimate Flexural Capacity (Mu / phi*Mn)", format!("{:.1} / {:.1} kNm (fps={:.0} MPa)", r.m_ultimate_knm, r.phi_mn_knm, r.fps_mpa), r.flexure_dcr),
        ("Web/Flexure-Shear Strength (Vu / phi*Vn)", format!("{:.1} / {:.1} kN (Vci={:.0}, Vcw={:.0})", r.v_ultimate_kn, r.phi_vn_kn, r.v_ci_kn, r.v_cw_kn), r.shear_dcr),
    ];
    for (idx, (lbl, detail, dcr)) in stress_rows.iter().enumerate() {
        let ry = p3y + 54.0 + (idx as f64) * 70.0;
        let ok = *dcr <= 1.0;
        let col = if ok { "#059669" } else { "#dc2626" };
        let st = if ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="58" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{detail} | DCR = {dcr:.2}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 21.0,
            p3x + 22.0,
            ry + 43.0,
            p3x + p3w - 92.0,
            ry + 18.0,
            p3x + p3w - 60.0,
            ry + 32.5,
        );
    }

    // Panel 4: 3D Post-Tensioned Bay & Anchorage Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D POST-TENSIONED GIRDER BAY &amp; ANCHORAGE SCHEDULE",
        &format!(
            "{} Girder Bays • {} End Anchorages • Governing DCR = {:.2}",
            studio.bays_3d.len(),
            studio.anchorages_3d.len(),
            r.governing_dcr
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">BAY       START (E,N,Z)m -> END (E,N,Z)m      DEPTH   TENDON PTS   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, bay) in studio.bays_3d.iter().take(6).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 68.0;
        let hex = if bay.is_compliant { "#059669" } else { "#dc2626" };
        let st = if bay.is_compliant { "PASS" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<8} ({:>4.1},{:>4.1},{:>4.1}) -> ({:>4.1},{:>4.1},{:>4.1})   {:.2}m      {:>3} pts</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 32.0,
            escape_xml(&truncate_clean(&bay.bay_id, 8)),
            bay.p0_enu_m[0],
            bay.p0_enu_m[1],
            bay.p0_enu_m[2],
            bay.p1_enu_m[0],
            bay.p1_enu_m[1],
            bay.p1_enu_m[2],
            bay.depth_m,
            bay.tendon_pts_enu_m.len(),
            p4x + p4w - 92.0,
            ry + 17.0,
            p4x + p4w - 60.0,
            ry + 31.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_PRESTRESS_S110");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.bays_3d.len() + studio.anchorages_3d.len();
    let summary = format!(
        "Exported Post-Tensioned Tendon Drape & Losses Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Composite Steel-Concrete Deck, Shear Studs & AISC DG11 Floor Vibration Annex SVG (`S-111`).
pub fn build_composite_deck_annex_svg(
    project_name: &str,
    studio: &crate::core::composite_studio::CompositeStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_COMPOSITE_S111_SHA256__";
    let r = &studio.report;
    let vib = &studio.vibration;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH COMPOSITE DECK, SHEAR STUDS &amp; AISC DG11 VIBRATION ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • AISC 360-16 Ch. I / AISC DG11 / SNI 1729 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Composite Section Cross-Section & PNA Location (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. COMPOSITE DECK CROSS-SECTION, SHEAR STUDS &amp; PLASTIC NEUTRAL AXIS",
        &format!(
            "{} • beff={:.0} mm • {} Studs (Qn={:.1} kN, {:.0}% Composite)",
            escape_xml(&r.steel_beam_name),
            r.effective_slab_width_beff_mm,
            r.total_studs_provided,
            r.stud_single_shear_capacity_qn_kn,
            r.degree_of_composite_action_pct,
        ),
    );
    let sx0 = p1x + 120.0;
    let sy0 = p1y + 92.0;
    let sw = 520.0;
    let slab_h = 84.0;
    let beam_w = 180.0;
    let beam_h = 180.0;
    let beam_x = sx0 + (sw - beam_w) * 0.5;
    let pna_y = sy0 + (r.pna_depth_from_slab_top_mm / (studio.config.total_slab_h_mm + r.steel_depth_d_mm).max(300.0)).clamp(0.05, 0.90) * (slab_h + beam_h);
    let _ = writeln!(
        svg,
        r##"<rect x="{sx0:.1}" y="{sy0:.1}" width="{sw:.1}" height="{slab_h:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<rect x="{beam_x:.1}" y="{:.1}" width="{beam_w:.1}" height="18" fill="#0284c7" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{:.1}" y="{:.1}" width="18" height="{:.1}" fill="#38bdf8" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{beam_x:.1}" y="{:.1}" width="{beam_w:.1}" height="18" fill="#0284c7" stroke="#0f172a" stroke-width="1.5"/>
<rect x="{:.1}" y="{:.1}" width="14" height="46" fill="#f59e0b" stroke="#0f172a" stroke-width="1.4"/>
<line x1="{:.1}" y1="{pna_y:.1}" x2="{:.1}" y2="{pna_y:.1}" stroke="#dc2626" stroke-width="2.2" stroke-dasharray="6,3"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#b91c1c">PNA ({}) @ {:.1} mm from slab top</text>"##,
        sy0 + slab_h,
        beam_x + beam_w * 0.5 - 9.0,
        sy0 + slab_h + 18.0,
        beam_h - 36.0,
        sy0 + slab_h + beam_h - 18.0,
        beam_x + beam_w * 0.5 - 7.0,
        sy0 + slab_h - 46.0,
        sx0 - 16.0,
        sx0 + sw + 16.0,
        sx0,
        sy0 + slab_h + beam_h + 34.0,
        escape_xml(r.pna_location.label()),
        r.pna_depth_from_slab_top_mm,
    );
    let sec_cards = [
        ("Deck Factors Rg / Rp & Stud Qn", format!("Rg={:.2} | Rp={:.2} | Qn={:.1} kN/stud | Total={:.0} kN", r.rg_factor, r.rp_factor, r.stud_single_shear_capacity_qn_kn, r.total_shear_transfer_v_kn)),
        ("Lower-Bound Ieff & LL Deflection", format!("Ieff={:.0} cm4 | delta_LL={:.2} mm (Lim L/360 = {:.2} mm)", r.lower_bound_effective_inertia_ieff_cm4, r.live_load_deflection_delta_ll_mm, r.live_load_deflection_limit_mm)),
    ];
    for (idx, (lbl, val)) in sec_cards.iter().enumerate() {
        let ry = p1y + 404.0 + (idx as f64) * 50.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.3" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 24.0,
            p1x + p1w - 26.0,
            ry + 24.0,
        );
    }

    // Panel 2: AISC Design Guide 11 Floor Walking Vibration Curve & Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. AISC DESIGN GUIDE 11 WALKING VIBRATION &amp; GOVERNANCE SEAL",
        &format!(
            "fn={:.2} Hz • Peak Accel={:.2}% g vs Limit {:.2}% g (beta={:.1}%) • {}",
            vib.fundamental_freq_fn_hz,
            vib.peak_accel_pct_g,
            vib.tolerance_limit_pct_g,
            vib.damping_ratio * 100.0,
            if vib.is_vibration_ok { "COMFORT OK" } else { "STIFFEN BAY" }
        ),
    );
    let gx0 = p2x + 76.0;
    let gy0 = p2y + 56.0;
    let gw = p2w - 116.0;
    let gh = 220.0;
    let lim_y = gy0 + gh - (0.50 / 1.20) * gh;
    let pt_x = gx0 + ((vib.fundamental_freq_fn_hz.clamp(2.0, 14.0) - 2.0) / 12.0) * gw;
    let pt_y = gy0 + gh - (vib.peak_accel_pct_g / 1.20).clamp(0.0, 1.0) * gh;
    let pt_col = if vib.is_vibration_ok { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{lim_y:.1}" x2="{:.1}" y2="{lim_y:.1}" stroke="#d97706" stroke-width="2.0" stroke-dasharray="6,3"/>
<circle cx="{pt_x:.1}" cy="{pt_y:.1}" r="7.0" fill="{pt_col}" stroke="#ffffff" stroke-width="1.6"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Operating Floor Mode: fn={:.2} Hz, ap={:.3}% g (AISC DG11 Limit = 0.50% g)</text>"##,
        gx0 + gw,
        gx0 + 4.0,
        gy0 + gh + 22.0,
        vib.fundamental_freq_fn_hz,
        vib.peak_accel_pct_g,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="156" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0369a1">Total Building Headed Studs: {} ({} stud/rib • {} Floor Bays)</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 344.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 368.0,
        p2x + 26.0,
        p2y + 394.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 422.0,
        studio.total_studs_building,
        studio.config.studs_per_rib,
        studio.bays_3d.len(),
        p2x + 26.0,
        p2y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Composite Deck & Studs Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 478.0,
    );

    // Panel 3: AISC 360-16 Ch. I Limit States Verification Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. AISC 360-16 CHAPTER I / SNI 1729 COMPOSITE LIMIT STATES",
        &format!(
            "Degree={:.0}% ({}) • Overall={}",
            r.degree_of_composite_action_pct,
            if r.is_full_composite { "FULL COMPOSITE" } else { "PARTIAL COMPOSITE" },
            if r.is_overall_compliant && vib.is_vibration_ok { "PASS" } else { "REVIEW" }
        ),
    );
    let comp_rows = [
        ("Composite Positive Moment (Mu / phi*Mn)", format!("{:.1} / {:.1} kNm", r.applied_factored_moment_mu_knm, r.design_flexural_strength_phi_mn_knm), r.flexure_dcr, r.flexure_dcr <= 1.0),
        ("Unshored Wet Concrete Stage (Mu_c / phi*Mn_bare)", format!("{:.1} / {:.1} kNm", r.wet_concrete_moment_mu_const_knm, r.bare_steel_phi_mn_knm), r.construction_stage_dcr, r.is_construction_stage_safe),
        ("Minimum 25% Partial Composite Action", format!("{:.1}% >= 25.0%", r.degree_of_composite_action_pct), 25.0 / r.degree_of_composite_action_pct.max(1.0), r.is_composite_action_adequate),
        ("Live Load Deflection Serviceability (L/360)", format!("{:.2} / {:.2} mm", r.live_load_deflection_delta_ll_mm, r.live_load_deflection_limit_mm), r.live_load_deflection_delta_ll_mm / r.live_load_deflection_limit_mm.max(0.1), r.is_deflection_ll_ok),
        ("Total Long-Term Creep Deflection (L/240)", format!("{:.2} / {:.2} mm", r.total_creep_deflection_delta_total_mm, r.total_deflection_limit_mm), r.total_creep_deflection_delta_total_mm / r.total_deflection_limit_mm.max(0.1), r.is_deflection_total_ok),
        ("AISC DG11 Walking Floor Vibration (<= 0.50%g)", format!("{:.2}%g @ fn={:.2} Hz", vib.peak_accel_pct_g, vib.fundamental_freq_fn_hz), vib.peak_accel_pct_g / 0.50, vib.is_vibration_ok),
    ];
    for (idx, (nm, det, dcr, ok)) in comp_rows.iter().enumerate() {
        let ry = p3y + 54.0 + (idx as f64) * 70.0;
        let col = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="58" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{det} (D/C = {dcr:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 21.0,
            p3x + 22.0,
            ry + 43.0,
            p3x + p3w - 92.0,
            ry + 18.0,
            p3x + p3w - 60.0,
            ry + 32.5,
        );
    }

    // Panel 4: 3D Composite Floor Bays & Headed Stud Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D COMPOSITE FLOOR BAYS &amp; HEADED SHEAR STUD SCHEDULE",
        &format!(
            "{} Bays • {} Studs Total • {} Studs/Rib",
            studio.bays_3d.len(),
            studio.total_studs_building,
            studio.config.studs_per_rib
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">BAY        START -> END (ENU m)              BEFF(m)   SLAB(m)   ACTION%   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, b) in studio.bays_3d.iter().take(6).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 68.0;
        let hex = if b.is_compliant { "#059669" } else { "#dc2626" };
        let st = if b.is_compliant { "PASS" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="56" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<9} ({:>4.1},{:>4.1},{:>4.1})->({:>4.1},{:>4.1},{:>4.1})   {:.2}      {:.2}      {:>5.1}%</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 32.0,
            escape_xml(&truncate_clean(&b.bay_id, 9)),
            b.p0_enu_m[0],
            b.p0_enu_m[1],
            b.p0_enu_m[2],
            b.p1_enu_m[0],
            b.p1_enu_m[1],
            b.p1_enu_m[2],
            b.eff_width_m,
            b.slab_thick_m,
            b.degree_pct,
            p4x + p4w - 92.0,
            ry + 17.0,
            p4x + p4w - 60.0,
            ry + 31.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_COMPOSITE_S111");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.bays_3d.len() + studio.studs_3d.len();
    let summary = format!(
        "Exported Composite Deck, Studs & DG11 Vibration Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Structural Reliability (`FORM/SORM` Beta-Index, Sensitivity & FEMA P-58 Fragility) Annex SVG (`S-112`).
pub fn build_reliability_form_annex_svg(
    project_name: &str,
    studio: &crate::core::reliability_studio::ReliabilityStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(26_000);
    let seal_token = "__EIGENGRAPH_RELIABILITY_S112_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#ea580c" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH STRUCTURAL RELIABILITY FORM/SORM &amp; FEMA P-58 FRAGILITY ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#c2410c">SHEET {} • ASCE 7-22 / EN 1990 / ISO 2394 / FEMA P-58 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: FORM/SORM Standard-Normal U-Space Beta-Sphere & Design Point MPP (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. FORM/SORM U-SPACE BETA-SPHERE &amp; DESIGN POINT (MPP)",
        &format!(
            "{} • {} • Active beta={:.2} (Target {:.2}, Pf={:.2e})",
            escape_xml(studio.config.method.label()),
            escape_xml(studio.config.limit_state.label()),
            studio.active_beta,
            studio.config.target_beta,
            studio.active_pf,
        ),
    );
    let ucx = p1x + 380.0;
    let ucy = p1y + 224.0;
    let r_px = (studio.active_beta.clamp(1.2, 5.5) * 26.0).clamp(38.0, 142.0);
    let ang = -std::f64::consts::FRAC_PI_4;
    let mpp_x = ucx + r_px * ang.cos();
    let mpp_y = ucy + r_px * ang.sin();
    let tx = -ang.sin() * 110.0;
    let ty = ang.cos() * 110.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="540" height="296" rx="6" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{:.1}" y1="{ucy:.1}" x2="{:.1}" y2="{ucy:.1}" stroke="#94a3b8" stroke-width="1.1"/>
<line x1="{ucx:.1}" y1="{:.1}" x2="{ucx:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="1.1"/>
<circle cx="{ucx:.1}" cy="{ucy:.1}" r="{r_px:.1}" fill="none" stroke="#0284c7" stroke-width="2.0" stroke-dasharray="6,4"/>
<path d="M {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}" fill="none" stroke="#ea580c" stroke-width="2.4"/>
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#64748b" stroke-width="1.4" stroke-dasharray="4,3"/>
<line x1="{ucx:.1}" y1="{ucy:.1}" x2="{mpp_x:.1}" y2="{mpp_y:.1}" stroke="#0f172a" stroke-width="2.2"/>
<circle cx="{ucx:.1}" cy="{ucy:.1}" r="4.5" fill="#0f172a"/>
<circle cx="{mpp_x:.1}" cy="{mpp_y:.1}" r="6.5" fill="#dc2626" stroke="#ffffff" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#b91c1c">MPP Design Point u* (beta = {:.2})</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#475569">Safe Domain g(u) &gt; 0</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#c2410c">Failure Boundary g(u) = 0</text>"##,
        p1x + 110.0,
        p1y + 62.0,
        ucx - 240.0,
        ucx + 240.0,
        ucy - 135.0,
        ucy + 135.0,
        mpp_x - tx,
        mpp_y - ty + 18.0,
        mpp_x - 10.0,
        mpp_y - 10.0,
        mpp_x + tx,
        mpp_y + ty + 18.0,
        mpp_x - tx,
        mpp_y - ty,
        mpp_x + tx,
        mpp_y + ty,
        mpp_x + 10.0,
        mpp_y - 8.0,
        studio.active_beta,
        ucx - 190.0,
        ucy + 108.0,
        ucx + 70.0,
        ucy - 112.0,
    );
    let method_cards = [
        ("Method Comparison (FOSM / FORM / SORM)", format!("FOSM={:.2} (Pf {:.2e}) | FORM={:.2} ({} it) | SORM={:.2}", studio.fosm_beta, studio.fosm_pf, studio.form_beta, studio.iterations, studio.sorm_beta)),
        ("Breitung Curvature & Target Check", format!("kappa={:+.4} | Min Member beta={:.2} | Below Target={}/{}", studio.curvature_kappa, studio.min_member_beta, studio.below_target_count, studio.members_3d.len())),
    ];
    for (idx, (lbl, val)) in method_cards.iter().enumerate() {
        let ry = p1y + 392.0 + (idx as f64) * 54.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.3" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 26.0,
            p1x + p1w - 26.0,
            ry + 26.0,
        );
    }

    // Panel 2: Sensitivity Importance Tornado (alpha^2 %) & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. SENSITIVITY IMPORTANCE TORNADO (ALPHA^2 %) &amp; GOVERNANCE SEAL",
        &format!(
            "DCR={:.2} • V_R={:.0}% • V_D={:.0}% • V_L={:.0}% • V_E={:.0}%",
            studio.config.demand_to_capacity_ratio,
            studio.config.resistance_cov * 100.0,
            studio.config.dead_load_cov * 100.0,
            studio.config.live_load_cov * 100.0,
            studio.config.seismic_load_cov * 100.0,
        ),
    );
    let max_bar_w = 420.0;
    for (idx, s) in studio.sensitivities.iter().enumerate() {
        let ry = p2y + 72.0 + (idx as f64) * 76.0;
        let bw = (s.importance_pct / 100.0).clamp(0.02, 1.0) * max_bar_w;
        let bar_col = if s.alpha < 0.0 { "#0284c7" } else { "#ea580c" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="62" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#0f172a">{} [{}]</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">alpha = {:+.3} | u* = {:+.2} | x* = {:.3}</text>
<rect x="{:.1}" y="{:.1}" width="{max_bar_w:.1}" height="18" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="18" rx="3" fill="{bar_col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{:.1}%</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 22.0,
            escape_xml(&s.variable_name),
            escape_xml(&s.symbol),
            p2x + 26.0,
            ry + 44.0,
            s.alpha,
            s.design_point_u,
            s.design_point_x,
            p2x + 260.0,
            ry + 22.0,
            p2x + 260.0,
            ry + 22.0,
            p2x + p2w - 26.0,
            ry + 35.0,
            s.importance_pct,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="92" rx="5" fill="#fff7ed" stroke="#fdba74" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="10.0" font-weight="bold" fill="#9a3412">VERDICT: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">{}</text>"##,
        p2x + 16.0,
        p2y + 402.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 426.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 452.0,
        p2x + 26.0,
        p2y + 476.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Structural Reliability Studio".to_string()),
        ),
    );

    // Panel 3: FEMA P-58 Multi-State Seismic Fragility Curves (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FEMA P-58 MULTI-STATE SEISMIC FRAGILITY CURVES",
        "Exceedance Probability P(DS >= ds | PGA) across Slight / Moderate / Extensive / Collapse",
    );
    let gx = p3x + 76.0;
    let gy = p3y + 70.0;
    let gw = p3w - 116.0;
    let gh = 340.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    for tick in 0..=4 {
        let frac = (tick as f64) * 0.25;
        let ty = gy + gh * (1.0 - frac);
        let _ = writeln!(
            svg,
            r##"<line x1="{gx:.1}" y1="{ty:.1}" x2="{:.1}" y2="{ty:.1}" stroke="#e2e8f0" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" text-anchor="end" fill="#475569">{:.0}%</text>"##,
            gx + gw,
            gx - 8.0,
            ty + 3.0,
            frac * 100.0,
        );
    }
    let build_pts = |extract: fn(&crate::core::reliability_studio::FragilityPointDto) -> f64| -> String {
        studio
            .fragility_curve
            .iter()
            .map(|pt| {
                let px = gx + ((pt.pga_g - 0.05) / 1.45).clamp(0.0, 1.0) * gw;
                let py = gy + (1.0 - extract(pt).clamp(0.0, 1.0)) * gh;
                format!("{px:.1},{py:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let curves = [
        ("Slight", "#10b981", build_pts(|p| p.prob_slight)),
        ("Moderate", "#0284c7", build_pts(|p| p.prob_moderate)),
        ("Extensive", "#f59e0b", build_pts(|p| p.prob_extensive)),
        ("Collapse", "#dc2626", build_pts(|p| p.prob_complete_collapse)),
    ];
    for (idx, (lbl, col, pts)) in curves.iter().enumerate() {
        let _ = writeln!(
            svg,
            r##"<polyline fill="none" stroke="{col}" stroke-width="2.4" points="{pts}"/>
<rect x="{:.1}" y="{:.1}" width="16" height="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-weight="bold" fill="#0f172a">{lbl}</text>"##,
            gx + (idx as f64) * 155.0,
            gy + gh + 32.0,
            gx + 22.0 + (idx as f64) * 155.0,
            gy + gh + 37.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" text-anchor="middle" fill="#475569">Peak Ground Acceleration PGA (0.05g -> 1.50g)</text>"##,
        gx + gw * 0.5,
        gy + gh + 64.0,
    );

    // Panel 4: Member Reliability Audit Table & Code Compliance (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. 3D STRUCTURAL MEMBER RELIABILITY AUDIT &amp; CODE COMPLIANCE",
        &format!(
            "{} Members • Target beta >= {:.2} • Below Target: {}",
            studio.members_3d.len(),
            studio.config.target_beta,
            studio.below_target_count
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#c2410c">MEMBER       ENU (m)             DCR      BETA     PF             STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in studio.members_3d.iter().take(7).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 58.0;
        let ok = !m.is_below_target;
        let hex = if ok { "#059669" } else { "#dc2626" };
        let st = if ok { "PASS" } else { "REVIEW" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{:<11} ({:>4.1},{:>4.1},{:>4.1})   {:.2}     {:.2}     {:.2e}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 28.0,
            escape_xml(&truncate_clean(&m.member_id, 11)),
            m.p0_enu_m[0],
            m.p0_enu_m[1],
            m.p0_enu_m[2],
            m.dcr,
            m.beta_index,
            m.failure_probability,
            p4x + p4w - 92.0,
            ry + 13.0,
            p4x + p4w - 60.0,
            ry + 27.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_RELIABILITY_S112");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.members_3d.len() + studio.hotspots_3d.len() + studio.sensitivities.len();
    let summary = format!(
        "Exported Structural Reliability FORM/SORM & Fragility Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

/// Pure-Vector Deep Foundation Pile Group, 6-DOF Winkler Springs & Two-Way Punching Shear Annex SVG (`S-113`).
pub fn build_deep_foundation_annex_svg(
    project_name: &str,
    studio: &crate::core::foundation_studio::FoundationStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(28_000);
    let seal_token = "__EIGENGRAPH_FOUNDATION_S113_SHA256__";
    let pg = &studio.pile_group;
    let ps = &studio.punching_shear;
    let ws = &studio.winkler_springs;
    let ssi = &studio.ssi_modal_shift;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#059669" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH DEEP FOUNDATION PILE GROUP, WINKLER SSI &amp; PUNCHING SHEAR ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#047857">SHEET {} • ACI 318-19 §22.6 / SNI 8460:2017 / SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Pile Cap Plan, Critical Punching Perimeter (bo) & Pile Grid (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. PILE CAP PLAN, CRITICAL PUNCHING PERIMETER (bo) &amp; PILE GRID",
        &format!(
            "{}x{} Piles (D={:.0}mm, s={:.2}m, L={:.1}m) • Cap {:.2}x{:.2}x{:.2}m • Eg={:.3}",
            pg.piles_count_x,
            pg.piles_count_y,
            pg.pile_diameter_m * 1000.0,
            pg.pile_spacing_m,
            studio.config.pile_length_m,
            pg.cap_width_m,
            pg.cap_length_m,
            pg.cap_thickness_m,
            pg.converse_labarre_efficiency,
        ),
    );
    let box_cx = p1x + p1w * 0.5;
    let box_cy = p1y + 230.0;
    let scale = (260.0 / pg.cap_width_m.max(pg.cap_length_m).max(2.0)).clamp(16.0, 72.0);
    let cw_px = pg.cap_width_m * scale;
    let cl_px = pg.cap_length_m * scale;
    let col_w_px = (ps.column_dim_c1_mm * 0.001 * scale).clamp(18.0, cw_px * 0.45);
    let col_h_px = (ps.column_dim_c2_mm * 0.001 * scale).clamp(18.0, cl_px * 0.45);
    let bo_w_px = ((ps.column_dim_c1_mm + ps.slab_effective_depth_d_mm) * 0.001 * scale).min(cw_px * 0.88);
    let bo_h_px = ((ps.column_dim_c2_mm + ps.slab_effective_depth_d_mm) * 0.001 * scale).min(cl_px * 0.88);
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{cw_px:.1}" height="{cl_px:.1}" rx="6" fill="#ecfdf5" stroke="#065f46" stroke-width="2.2"/>
<rect x="{:.1}" y="{:.1}" width="{bo_w_px:.1}" height="{bo_h_px:.1}" fill="none" stroke="#dc2626" stroke-width="1.8" stroke-dasharray="6,4"/>
<rect x="{:.1}" y="{:.1}" width="{col_w_px:.1}" height="{col_h_px:.1}" fill="#94a3b8" stroke="#0f172a" stroke-width="1.6"/>"##,
        box_cx - cw_px * 0.5,
        box_cy - cl_px * 0.5,
        box_cx - bo_w_px * 0.5,
        box_cy - bo_h_px * 0.5,
        box_cx - col_w_px * 0.5,
        box_cy - col_h_px * 0.5,
    );
    let pile_r_px = (pg.pile_diameter_m * 0.5 * scale).clamp(9.0, 24.0);
    for p in &pg.pile_details {
        let px = box_cx + p.x_coord_m * scale;
        let py = box_cy - p.y_coord_m * scale;
        let pcol = if !p.is_safe {
            "#dc2626"
        } else if p.factored_axial_demand_pu_kn < 0.0 {
            "#0284c7"
        } else {
            "#059669"
        };
        let _ = writeln!(
            svg,
            r##"<circle cx="{px:.1}" cy="{py:.1}" r="{pile_r_px:.1}" fill="{pcol}" fill-opacity="0.22" stroke="{pcol}" stroke-width="2.0"/>
<text x="{px:.1}" y="{:.1}" font-size="8.0" font-weight="bold" font-family="monospace" text-anchor="middle" fill="#0f172a">P{:02}</text>"##,
            py + 3.0,
            p.pile_id,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="82" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#0f172a">Biaxial Demand Envelope: Pu={:.0} kN | Mux={:.0} kNm | Muy={:.0} kNm</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Max Pile={:.1} kN | Min Pile={:.1} kN | Governing Pile DCR={:.3} [{}]</text>"##,
        p1x + 16.0,
        p1y + 414.0,
        p1w - 32.0,
        p1x + 26.0,
        p1y + 442.0,
        pg.applied_pu_kn,
        pg.applied_mux_knm,
        pg.applied_muy_knm,
        p1x + 26.0,
        p1y + 468.0,
        pg.max_pile_axial_load_kn,
        pg.min_pile_axial_load_kn,
        pg.governing_dcr,
        if pg.is_group_safe { "SAFE" } else { "OVERSTRESS" },
    );

    // Panel 2: Biaxial Pile Axial Demands & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. BIAXIAL PILE AXIAL DEMANDS &amp; GOVERNANCE SEAL",
        &format!(
            "Soil: {} • Qall={:.0} kN/pile • Tuplift={:.0} kN",
            escape_xml(studio.soil_layer.soil_type.label()),
            pg.pile_details.first().map(|p| p.allowable_compression_all_kn).unwrap_or(0.0),
            pg.pile_details.first().map(|p| p.allowable_tension_uplift_kn).unwrap_or(0.0),
        ),
    );
    let max_bar_w = 390.0;
    for (idx, p) in pg.pile_details.iter().take(6).enumerate() {
        let ry = p2y + 68.0 + (idx as f64) * 52.0;
        let frac = p.axial_dcr.clamp(0.03, 1.0);
        let bw = frac * max_bar_w;
        let bar_col = if p.is_safe { "#059669" } else { "#dc2626" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" font-family="monospace" fill="#0f172a">P{:02} ({:+.2},{:+.2})m</text>
<rect x="{:.1}" y="{:.1}" width="{max_bar_w:.1}" height="16" rx="3" fill="#e2e8f0"/>
<rect x="{:.1}" y="{:.1}" width="{bw:.1}" height="16" rx="3" fill="{bar_col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{:.0} kN (DCR {:.2})</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 24.0,
            ry + 27.0,
            p.pile_id,
            p.x_coord_m,
            p.y_coord_m,
            p2x + 190.0,
            ry + 14.0,
            p2x + 190.0,
            ry + 14.0,
            p2x + p2w - 24.0,
            ry + 27.0,
            p.factored_axial_demand_pu_kn,
            p.axial_dcr,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="96" rx="5" fill="#ecfdf5" stroke="#6ee7b7" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" fill="#065f46">VERDICT: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.7" font-family="monospace" fill="#334155">SHA-256 SEAL: {seal_token}</text>
<text x="{:.1}" y="{:.1}" font-size="8.5" font-family="monospace" fill="#475569">{}</text>"##,
        p2x + 16.0,
        p2y + 398.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 422.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 84)),
        p2x + 26.0,
        p2y + 448.0,
        p2x + 26.0,
        p2y + 474.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Deep Foundation & Winkler Studio".to_string()),
        ),
    );

    // Panel 3: 6-DOF Winkler Subgrade Springs & Wolf / Veletsos-Meek SSI (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. 6-DOF WINKLER SUBGRADE SPRINGS &amp; WOLF / VELETSOS-MEEK SSI",
        &format!(
            "ks={:.0} kN/m3 • T_fixed={:.3}s -> T_tilde={:.3}s ({:.3}x) • Damping beta_ssi={:.1}%",
            ws.subgrade_modulus_ks,
            ssi.fixed_base_period_t_s,
            ssi.flexible_ssi_period_t_tilde_s,
            ssi.period_lengthening_ratio,
            ssi.foundation_damping_factor * 100.0,
        ),
    );
    let spring_rows = [
        ("Vertical Subgrade Spring Kz", format!("{:.1} MN/m", ws.kz_trans_kn_m / 1000.0), "BOWLES / VESIC"),
        ("Lateral Translational Springs Kx / Ky", format!("{:.1} / {:.1} MN/m", ws.kx_trans_kn_m / 1000.0, ws.ky_trans_kn_m / 1000.0), "82% KZ"),
        ("Rocking Rotational Stiffness K_rx / K_ry", format!("{:.1} / {:.1} MNm/rad", ws.k_theta_x_knm_rad / 1000.0, ws.k_theta_y_knm_rad / 1000.0), "OVERTURNING"),
        ("Torsional Rotational Stiffness K_rz", format!("{:.1} MNm/rad", ws.k_theta_z_knm_rad / 1000.0), "TWIST"),
        ("ASCE 7-22 Ch. 19 Base Shear & Drift Shift", format!("V_ssi={:.1}% V_fixed | Drift Ratio={:.2}x", ssi.base_shear_reduction_ratio * 100.0, ssi.lateral_drift_amplification_ratio), "SSI MODAL"),
    ];
    for (idx, (nm, val, tag)) in spring_rows.iter().enumerate() {
        let ry = p3y + 62.0 + (idx as f64) * 82.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="68" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#047857">{val}</text>
<rect x="{:.1}" y="{:.1}" width="110" height="22" rx="4" fill="#0284c7"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{tag}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 25.0,
            p3x + 24.0,
            ry + 49.0,
            p3x + p3w - 134.0,
            ry + 22.0,
            p3x + p3w - 79.0,
            ry + 36.5,
        );
    }

    // Panel 4: ACI 318-19 / SNI 2847 Two-Way Punching Shear & Quantity Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. TWO-WAY PUNCHING SHEAR AUDIT (ACI 318 / SNI 2847) &amp; QUANTITIES",
        &format!(
            "{} Pile Caps • {} Building Piles • Total Concrete = {:.1} m3",
            studio.caps_3d.len(),
            studio.total_piles_building,
            studio.total_concrete_m3,
        ),
    );
    let audit_rows = [
        ("Critical Shear Perimeter bo (d/2)", format!("{:.0} mm | Acrit = {:.2} m2", ps.critical_perimeter_bo_mm, ps.critical_area_acrit_m2), true),
        ("Punching Shear Stress vu vs phi*Vc", format!("{:.3} MPa vs {:.3} MPa (DCR = {:.3})", ps.punching_stress_vu_mpa, ps.concrete_capacity_phi_vc_mpa, ps.punching_dcr), ps.is_punching_safe),
        ("Pile Group Governing Axial DCR", format!("DCR = {:.3} (Eg = {:.3})", pg.governing_dcr, pg.converse_labarre_efficiency), pg.is_group_safe),
        ("Building Foundation Quantity Take-Off", format!("{} Caps + {} Piles = {:.1} m3 Concrete (fc'={:.0} MPa)", studio.caps_3d.len(), studio.total_piles_building, studio.total_concrete_m3, ps.concrete_fc_mpa), studio.is_overall_compliant),
    ];
    for (idx, (nm, det, ok)) in audit_rows.iter().enumerate() {
        let ry = p4y + 66.0 + (idx as f64) * 98.0;
        let hex = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "REVIEW" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="80" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#0f172a">{nm}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#475569">{det}</text>
<rect x="{:.1}" y="{:.1}" width="66" height="24" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 24.0,
            ry + 28.0,
            p4x + 24.0,
            ry + 55.0,
            p4x + p4w - 94.0,
            ry + 28.0,
            p4x + p4w - 61.0,
            ry + 43.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_FOUNDATION_S113");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.caps_3d.len() + studio.piles_3d.len() + studio.springs_3d.len();
    let summary = format!(
        "Exported Deep Foundation, Winkler SSI & Punching Annex A3 SVG ({}, SHA-256 {}...)",
        sheet_code,
        &sha256_seal[..12]
    );
    VectorDossierExport {
        svg_content: final_svg,
        sha256_seal,
        panel_count: 4,
        element_count,
        summary,
    }
}

