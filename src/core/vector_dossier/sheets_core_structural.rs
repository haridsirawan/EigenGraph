//! Sheets `S-102`–`S-108`: Permit Compliance, Fabrication BBS, EigenFlow, Extreme Events,
//! Seismic Isolation, Wind Aeroelasticity & RC Shear Wall Pure-Vector Annex SVGs.

use super::*;

/// Phase 81 (`v0.8.1`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Engineering Permit Compliance & Parametric Trade-Study Annex SVG (`S-102`).
pub fn build_permit_compliance_annex_svg(
    project: &BimProject,
    permit: &crate::core::trade_study::PermitComplianceReport,
    trade_study: Option<&crate::core::trade_study::TradeStudyReport>,
    collab_state: Option<&crate::core::ifcx_collab::IfcxCollabState>,
    sheet_code: &str,
    revision: &str,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(20_480);
    let seal_token = "__EIGENGRAPH_PERMIT_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#5b92a5" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH PERMIT COMPLIANCE &amp; TRADE-STUDY ANNEX — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#2b4963">SHEET {} • {} • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
        escape_xml(sheet_code),
        escape_xml(revision),
    );

    // Panel 1: 10-Clause SNI / ASCE / UFC Permit Compliance Matrix (Left column full height)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 1042.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. AUTOMATED SNI / ASCE / UFC / FEMA P-58 PERMIT COMPLIANCE MATRIX",
        &format!(
            "{}/10 PASS • {:.0}% READY",
            permit.pass_count, permit.readiness_pct
        ),
    );
    for (idx, cl) in permit.clauses.iter().take(10).enumerate() {
        let ry = p1y + 44.0 + (idx as f64) * 96.0;
        let col = cl.status.svg_hex();
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="84" rx="5" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>
<text x="{:.1}" y="{:.1}" font-size="10.5" font-weight="bold" fill="#0f172a">{} — {}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-family="monospace" fill="#1e293b">Demand: {}   |   Code Limit: {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" fill="#64748b">{}</text>"##,
            p1x + 14.0,
            p1w - 28.0,
            p1x + 24.0,
            ry + 12.0,
            p1x + 56.0,
            ry + 26.5,
            cl.status.short_label(),
            p1x + 100.0,
            ry + 26.5,
            escape_xml(&cl.code_ref),
            escape_xml(&cl.title),
            p1x + 24.0,
            ry + 50.0,
            escape_xml(&cl.demand_value),
            escape_xml(&cl.limit_value),
            p1x + 24.0,
            ry + 70.0,
            escape_xml(&truncate_clean(&cl.notes, 82)),
        );
    }

    // Panel 2: Parametric Trade-Study Comparison Table (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 412.0);
    let ts_sub = trade_study
        .and_then(|ts| ts.recommended())
        .map(|r| format!("WINNER: {} ({:.1})", r.archetype.short_label(), r.weighted_utility_score))
        .unwrap_or_else(|| "NO MATRIX RUN".to_string());
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. PARAMETRIC MULTI-SCENARIO TRADE-STUDY COMPARISON",
        &ts_sub,
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#2b4963">SCENARIO              EigenGate   DCR%  DRIFT  T1(s)  COST($k)  CO2(t)  SCORE</text>"##,
        p2x + 18.0,
        p2y + 48.0,
    );
    if let Some(ts) = trade_study {
        for (idx, s) in ts.scenarios.iter().take(6).enumerate() {
            let ry = p2y + 58.0 + (idx as f64) * 54.0;
            let fill = if s.is_recommended { "#ecfdf5" } else { "#ffffff" };
            let stroke = if s.is_recommended { "#059669" } else { "#cbd5e1" };
            let badge = if s.is_recommended { " *" } else { "" };
            let _ = writeln!(
                svg,
                r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="44" rx="4" fill="{fill}" stroke="{stroke}" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" font-weight="bold" fill="#0f172a">{:<18}{}  {:.2}  {:>4.0}%  {:>4.2}%  {:>4.2}s   {:>6.0}k  {:>5.1}   {:>5.1}</text>"##,
                p2x + 14.0,
                p2w - 28.0,
                p2x + 22.0,
                ry + 26.0,
                escape_xml(&truncate_clean(s.archetype.short_label(), 18)),
                badge,
                s.min_eigengate,
                s.max_dcr_pct,
                s.max_drift_pct,
                s.fundamental_period_s,
                s.estimated_cost_usd * 0.001,
                s.embodied_carbon_tco2e,
                s.weighted_utility_score,
            );
        }
    }

    // Panel 3: Pure-Vector Trade-Study Utility & EigenGate Chart (Middle Right)
    let (p3x, p3y, p3w, p3h) = (808.0, 484.0, 760.0, 324.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. MULTI-CRITERIA UTILITY & REDUNDANCY COMPARISON",
        "PURE VECTOR BAR CHART",
    );
    if let Some(ts) = trade_study {
        let bar_x0 = p3x + 150.0;
        let max_bw = p3w - 250.0;
        for (idx, s) in ts.scenarios.iter().take(6).enumerate() {
            let by = p3y + 48.0 + (idx as f64) * 43.0;
            let bw = ((s.weighted_utility_score / 100.0).clamp(0.05, 1.0)) * max_bw;
            let col = if s.is_recommended { "#059669" } else { "#2b4963" };
            let _ = writeln!(
                svg,
                r##"<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="end" fill="#0f172a">{}</text>
<rect x="{bar_x0:.1}" y="{by:.1}" width="{bw:.1}" height="24" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#0f172a">{:.1}/100 (EigenGate {:.2})</text>"##,
                bar_x0 - 10.0,
                by + 16.0,
                escape_xml(s.archetype.short_label()),
                bar_x0 + bw + 8.0,
                by + 16.0,
                s.weighted_utility_score,
                s.min_eigengate,
            );
        }
    }

    // Panel 4: Certification Seal & Checkpoint Governance Stamp (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 824.0, 760.0, 274.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. PERMIT CERTIFICATION & SHA-256 GOVERNANCE SEAL",
        &format!("REV {}", revision),
    );
    let gov_line = collab_state
        .and_then(|cs| cs.active_checkpoint())
        .map(|cp| {
            format!(
                "GOVERNANCE CHECKPOINT: {} [{}] ({}) • Chain SHA {}",
                cp.checkpoint_id,
                cp.approval_status.short_label(),
                cp.discipline.short_label(),
                cp.short_sha256(),
            )
        })
        .unwrap_or_else(|| "GOVERNANCE CHECKPOINT: Pending Team Sign-Off".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="202" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="12" font-weight="bold" fill="#065f46">EIGENGRAPH DETERMINISTIC PERMIT CERTIFICATION</text>
<text x="{:.1}" y="{:.1}" font-size="10" fill="#0f172a">{} • Overall Permit Verdict: {}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-family="monospace" fill="#065f46">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#047857">SHA-256: {seal_token}</text>"##,
        p4x + 16.0,
        p4y + 48.0,
        p4w - 32.0,
        p4x + 30.0,
        p4y + 82.0,
        p4x + 30.0,
        p4y + 114.0,
        escape_xml(&permit.summary),
        if permit.overall_ready { "READY FOR SUBMITTAL" } else { "ACTION REQUIRED" },
        p4x + 30.0,
        p4y + 148.0,
        escape_xml(&gov_line),
        p4x + 30.0,
        p4y + 186.0,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_PERMIT_ANNEX_A3");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count =
        project.columns.len() + project.runs.len() + project.walls.len() + project.slabs.len();
    let summary = format!(
        "Exported Permit Compliance & Trade-Study Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Phase 82 (`v0.8.2`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Rebar BBS, 1D Master Stock Cut-List & Field QA/QC Shop-Drawing Annex SVG (`S-103`).
pub fn build_fabrication_bbs_shop_svg(
    project: &BimProject,
    report: &crate::core::field_fabrication::FieldFabricationReport,
    collab_state: Option<&crate::core::ifcx_collab::IfcxCollabState>,
    sheet_code: &str,
    revision: &str,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(22_000);
    let seal_token = "__EIGENGRAPH_SHOP_BBS_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#5b92a5" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH REBAR BBS, 1D CUT-LIST &amp; FIELD QA/QC SHOP ANNEX — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#2b4963">SHEET {} • {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(&project.project_name),
        escape_xml(sheet_code),
        escape_xml(revision),
    );

    // Panel 1: Bar Bending Schedule (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 560.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. SNI 2847 / BS 8666 BAR BENDING SCHEDULE (BBS)",
        &format!(
            "{} Marks • {:.0} kg Total • {}",
            report.bbs_items.len(),
            report.total_rebar_weight_kg,
            escape_xml(&report.source_mode)
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#2b4963">MARK        ELEMENT                 DIA   GRADE       SHAPE                      QTY   CUT(mm)   MASS(kg)</text>"##,
        p1x + 16.0,
        p1y + 46.0,
    );
    for (idx, b) in report.bbs_items.iter().take(12).enumerate() {
        let ry = p1y + 56.0 + (idx as f64) * 39.0;
        let fill = if idx % 2 == 0 { "#f8fafc" } else { "#ffffff" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="32" rx="3" fill="{fill}" stroke="#e2e8f0" stroke-width="0.8"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{:<10}  {:<22} D{:<3.0} {:<10}  {:<24} {:>4}   {:>6.0}    {:>7.1}</text>"##,
            p1x + 12.0,
            p1w - 24.0,
            p1x + 18.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&b.mark, 10)),
            escape_xml(&truncate_clean(&b.element, 22)),
            b.bar_size_mm,
            escape_xml(&truncate_clean(&b.grade, 10)),
            escape_xml(&truncate_clean(&b.shape_code, 24)),
            b.count,
            b.cut_length_mm,
            b.total_weight_kg,
        );
    }

    // Panel 2: 1D Master Stock Bar Cutting-Pattern Diagram (Bottom Left)
    let (p2x, p2y, p2w, p2h) = (32.0, 632.0, 760.0, 466.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. 1D MASTER STOCK BAR CUTTING-STOCK PATTERNS (BFD)",
        &format!(
            "Yield {:.1}% • Scrap {:.1}% • {} x {:.0}m Bars • Est Savings ${:.0}",
            report.cso_report.material_yield_pct,
            report.cso_report.scrap_waste_pct,
            report.cso_report.master_bars_used,
            report.cso_report.stock_length_m,
            report.estimated_savings_usd
        ),
    );
    let diag_x0 = p2x + 76.0;
    let diag_w = p2w - 150.0;
    let stock_m = report.cso_report.stock_length_m.max(1.0);
    let cut_palette = ["#1d4ed8", "#0284c7", "#0f766e", "#2563eb", "#0369a1"];
    for (idx, bar) in report.cso_report.bars.iter().take(11).enumerate() {
        let by = p2y + 46.0 + (idx as f64) * 35.0;
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" font-weight="bold" fill="#1e293b">Bar #{:<2}</text>
<rect x="{diag_x0:.1}" y="{by:.1}" width="{diag_w:.1}" height="22" rx="3" fill="#f1f5f9" stroke="#94a3b8" stroke-width="0.9"/>"##,
            p2x + 14.0,
            by + 14.5,
            bar.bar_index,
        );
        for (c_idx, cut) in bar.cuts.iter().enumerate() {
            let cx = diag_x0 + (cut.start_m / stock_m).clamp(0.0, 1.0) * diag_w;
            let cw = ((cut.length_m / stock_m).clamp(0.01, 1.0) * diag_w).max(2.0);
            let fill = cut_palette[c_idx % cut_palette.len()];
            let _ = writeln!(
                svg,
                r##"<rect x="{cx:.1}" y="{:.1}" width="{cw:.1}" height="18" rx="2" fill="{fill}"/>"##,
                by + 2.0,
            );
            if cw >= 34.0 {
                let _ = writeln!(
                    svg,
                    r##"<text x="{:.1}" y="{:.1}" font-size="7.4" font-family="monospace" text-anchor="middle" fill="#ffffff">{:.2}m</text>"##,
                    cx + cw * 0.5,
                    by + 14.0,
                    cut.length_m,
                );
            }
        }
        if bar.remainder_m > 0.02 {
            let rx = diag_x0 + (bar.used_length_m / stock_m).clamp(0.0, 1.0) * diag_w;
            let rw = ((bar.remainder_m / stock_m) * diag_w).clamp(1.0, diag_w);
            let r_fill = if bar.is_reusable_offcut { "#22d3ee" } else { "#f97316" };
            let _ = writeln!(
                svg,
                r##"<rect x="{rx:.1}" y="{:.1}" width="{rw:.1}" height="18" rx="2" fill="{r_fill}"/>"##,
                by + 2.0,
            );
        }
        let _ = writeln!(
            svg,
            r##"<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#0f172a">{:.1}%</text>"##,
            diag_x0 + diag_w + 8.0,
            by + 14.5,
            bar.yield_pct,
        );
    }

    // Panel 3: Field QA/QC Scorecard & Spatial Waypoint Register (Top Right)
    let (p3x, p3y, p3w, p3h) = (808.0, 56.0, 760.0, 750.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. FIELD QA/QC SCORECARD, POUR-STRIPS & SPATIAL ENU WAYPOINTS",
        &format!(
            "f'c Pass {:.0}% • ITP {}/{} • Open NCR {}",
            report.fc_pass_rate_pct,
            report.itp_cleared_count,
            report.itp_total_count,
            report.open_ncr_count
        ),
    );
    for (idx, wp) in report.waypoints.iter().take(9).enumerate() {
        let ry = p3y + 48.0 + (idx as f64) * 56.0;
        let [br, bg, bb] = wp.status.badge_color_rgb();
        let hex = format!("#{br:02x}{bg:02x}{bb:02x}");
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<rect x="{:.1}" y="{:.1}" width="54" height="20" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" text-anchor="middle" fill="#ffffff">{}</text>
<text x="{:.1}" y="{:.1}" font-size="10" font-weight="bold" fill="#0f172a">{} — {} ({})</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">ENU ({:.1}, {:.1}, {:.1})m • {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 8.0,
            p3x + 49.0,
            ry + 21.5,
            wp.status.short_label(),
            p3x + 86.0,
            ry + 21.5,
            escape_xml(&wp.code),
            escape_xml(&truncate_clean(&wp.title, 44)),
            escape_xml(&wp.element_ref),
            p3x + 22.0,
            ry + 39.0,
            wp.local_x_m,
            wp.local_y_m,
            wp.local_z_m,
            escape_xml(&truncate_clean(&wp.notes, 54)),
        );
    }
    let ps_y0 = p3y + 566.0;
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{ps_y0:.1}" font-size="9.5" font-weight="bold" fill="#2b4963">CONCRETE POUR-STRIP &amp; 28-DAY CYLINDER TRACKER</text>"##,
        p3x + 16.0,
    );
    for (idx, ps) in report.pour_strips.iter().take(4).enumerate() {
        let ry = ps_y0 + 12.0 + (idx as f64) * 38.0;
        let [pr, pg, pb] = ps.status.color_rgb();
        let hex = format!("#{pr:02x}{pg:02x}{pb:02x}");
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="31" rx="3" fill="#f8fafc" stroke="{hex}" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">{:<34} | Target {:.0} MPa -> 28d {:.1} MPa | {:.1} m3 | {}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&ps.label, 34)),
            ps.target_fc_mpa,
            ps.measured_28d_mpa,
            ps.concrete_volume_m3,
            escape_xml(ps.status.label()),
        );
    }

    // Panel 4: Fabrication Seal & IFCX Governance Stamp (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 824.0, 760.0, 274.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. SHOP-DRAWING CERTIFICATION & SHA-256 GOVERNANCE SEAL",
        &format!("REV {} • EigenGate + EigenFlow", revision),
    );
    let gov_line = collab_state
        .and_then(|cs| cs.active_checkpoint())
        .map(|cp| {
            format!(
                "CHECKPOINT: {} [{}] ({}) • Chain SHA {}",
                cp.checkpoint_id,
                cp.approval_status.short_label(),
                cp.discipline.short_label(),
                cp.short_sha256(),
            )
        })
        .unwrap_or_else(|| "CHECKPOINT: Live Local Engineering Baseline".to_string());
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="202" rx="6" fill="#ecfdf5" stroke="#059669" stroke-width="1.2"/>
<text x="{:.1}" y="{:.1}" font-size="12" font-weight="bold" fill="#065f46">EIGENGRAPH FIELD FABRICATION &amp; QA/QC CERTIFICATION (SHEET S-103)</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-family="monospace" fill="#065f46">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#047857">SHA-256: {seal_token}</text>"##,
        p4x + 16.0,
        p4y + 48.0,
        p4w - 32.0,
        p4x + 30.0,
        p4y + 84.0,
        p4x + 30.0,
        p4y + 118.0,
        escape_xml(&truncate_clean(&report.summary, 94)),
        p4x + 30.0,
        p4y + 152.0,
        escape_xml(&gov_line),
        p4x + 30.0,
        p4y + 188.0,
    );

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_SHOP_BBS_S103");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = report.bbs_items.len() + report.waypoints.len();
    let summary = format!(
        "Exported Fabrication BBS & Field QA/QC Shop Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Phase 83 (`v0.8.3`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector EigenFlow Non-Linear Pushover, ADRS Capacity Spectrum & Woodbury `P1 -> P2` Annex (`S-104`).
pub fn build_eigenflow_nonlinear_annex_svg(
    project_name: &str,
    report: &crate::core::eigenflow::EigenFlowStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_EIGENFLOW_S104_SHA256__";
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH EIGENFLOW NON-LINEAR PUSHOVER, ADRS &amp; WOODBURY ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Pushover Capacity Curve Vb vs Roof Drift (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    let raw = &report.pushover_csm.raw_pushover;
    let perf = &report.pushover_csm.performance_point;
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. INCREMENTAL P-DELTA PUSHOVER CAPACITY CURVE (Vb vs ROOF DRIFT)",
        &format!(
            "{} • Vy={:.0} kN • Vu={:.0} kN • Omega0={:.2} • mu={:.2}",
            escape_xml(report.pushover_csm.load_pattern.label()),
            raw.yield_base_shear_kn,
            raw.ultimate_base_shear_kn,
            raw.overstrength_factor_omega0,
            raw.ductility_ratio_mu
        ),
    );
    let gx0 = p1x + 76.0;
    let gy0 = p1y + 56.0;
    let gw = p1w - 112.0;
    let gh = p1h - 116.0;
    let max_drift = raw
        .steps
        .iter()
        .map(|s| s.roof_drift_mm)
        .fold(raw.ultimate_drift_mm.max(perf.target_displacement_dt_mm), f64::max)
        .max(10.0)
        * 1.12;
    let max_shear = raw
        .steps
        .iter()
        .map(|s| s.base_shear_kn)
        .fold(raw.ultimate_base_shear_kn.max(perf.target_base_shear_vt_kn), f64::max)
        .max(20.0)
        * 1.15;

    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    // Performance zone vertical guides: IO (yield*1.05) and LS (yield*1.85)
    let io_x = gx0 + ((raw.yield_drift_mm * 1.05) / max_drift).clamp(0.0, 1.0) * gw;
    let ls_x = gx0 + ((raw.yield_drift_mm * 1.85) / max_drift).clamp(0.0, 1.0) * gw;
    let _ = writeln!(
        svg,
        r##"<line x1="{io_x:.1}" y1="{gy0:.1}" x2="{io_x:.1}" y2="{:.1}" stroke="#0ea5e9" stroke-width="1.1" stroke-dasharray="5,4"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" fill="#0284c7">IO</text>
<line x1="{ls_x:.1}" y1="{gy0:.1}" x2="{ls_x:.1}" y2="{:.1}" stroke="#f59e0b" stroke-width="1.1" stroke-dasharray="5,4"/>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-weight="bold" fill="#d97706">LS / CP</text>"##,
        gy0 + gh,
        io_x + 4.0,
        gy0 + 14.0,
        gy0 + gh,
        ls_x + 4.0,
        gy0 + 14.0,
    );
    let mut push_pts = format!("{gx0:.1},{:.1}", gy0 + gh);
    for st in &raw.steps {
        let sx = gx0 + (st.roof_drift_mm / max_drift).clamp(0.0, 1.0) * gw;
        let sy = gy0 + gh - (st.base_shear_kn / max_shear).clamp(0.0, 1.0) * gh;
        push_pts.push_str(&format!(" {sx:.1},{sy:.1}"));
    }
    let perf_px = gx0 + (perf.target_displacement_dt_mm / max_drift).clamp(0.0, 1.0) * gw;
    let perf_py = gy0 + gh - (perf.target_base_shear_vt_kn / max_shear).clamp(0.0, 1.0) * gh;
    let yld_px = gx0 + (raw.yield_drift_mm / max_drift).clamp(0.0, 1.0) * gw;
    let yld_py = gy0 + gh - (raw.yield_base_shear_kn / max_shear).clamp(0.0, 1.0) * gh;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#0369a1" stroke-width="2.8" points="{push_pts}"/>
<circle cx="{yld_px:.1}" cy="{yld_py:.1}" r="5.5" fill="#f59e0b" stroke="#0f172a" stroke-width="1.1"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" fill="#b45309">Yield ({:.1} mm, {:.0} kN)</text>
<circle cx="{perf_px:.1}" cy="{perf_py:.1}" r="6.5" fill="#10b981" stroke="#0f172a" stroke-width="1.3"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#047857">Target (Dt={:.1} mm, Vt={:.0} kN)</text>
<text x="{:.1}" y="{:.1}" font-size="9" font-family="monospace" fill="#334155">Roof Drift Delta (mm) [0 .. {:.0} mm] • Max Vb = {:.0} kN</text>"##,
        yld_px + 8.0,
        (yld_py - 8.0).max(gy0 + 26.0),
        raw.yield_drift_mm,
        raw.yield_base_shear_kn,
        (perf_px + 9.0).min(gx0 + gw - 175.0),
        (perf_py + 14.0).min(gy0 + gh - 8.0),
        perf.target_displacement_dt_mm,
        perf.target_base_shear_vt_kn,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_drift,
        max_shear,
    );

    // Panel 2: ADRS Capacity vs Inelastic Demand Spectrum (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ATC-40 / ASCE 41-17 ADRS CAPACITY VS INELASTIC DEMAND SPECTRUM",
        &format!(
            "Sd*={:.1} mm • Sa*={:.3}g • Teff={:.2}s • Beta_eff={:.1}%",
            perf.sd_star_m * 1000.0,
            perf.sa_star_g,
            perf.effective_period_teff_s,
            perf.effective_damping_pct
        ),
    );
    let ax0 = p2x + 76.0;
    let ay0 = p2y + 56.0;
    let aw = p2w - 112.0;
    let ah = p2h - 116.0;
    let cap_pts = &report.pushover_csm.capacity_spectrum.points;
    let el_pts = &report.pushover_csm.demand_spectrum.elastic_5pct_points;
    let red_pts = &report.pushover_csm.demand_spectrum.reduced_inelastic_points;
    let max_sd_mm = cap_pts
        .iter()
        .chain(el_pts.iter())
        .map(|p| p.sd_mm())
        .fold(perf.sd_star_m * 1000.0, f64::max)
        .max(30.0)
        * 1.08;
    let max_sa_g = cap_pts
        .iter()
        .chain(el_pts.iter())
        .map(|p| p.sa_g)
        .fold(perf.sa_star_g, f64::max)
        .max(0.25)
        * 1.12;
    let _ = writeln!(
        svg,
        r##"<rect x="{ax0:.1}" y="{ay0:.1}" width="{aw:.1}" height="{ah:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let build_adrs_poly = |pts: &[crate::core::pushover::AdrsPoint]| -> String {
        pts.iter()
            .map(|p| {
                let x = ax0 + (p.sd_mm() / max_sd_mm).clamp(0.0, 1.0) * aw;
                let y = ay0 + ah - (p.sa_g / max_sa_g).clamp(0.0, 1.0) * ah;
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let el_poly = build_adrs_poly(el_pts);
    let red_poly = build_adrs_poly(red_pts);
    let cap_poly = build_adrs_poly(cap_pts);
    let sx = ax0 + ((perf.sd_star_m * 1000.0) / max_sd_mm).clamp(0.0, 1.0) * aw;
    let sy = ay0 + ah - (perf.sa_star_g / max_sa_g).clamp(0.0, 1.0) * ah;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#94a3b8" stroke-width="1.6" stroke-dasharray="6,4" points="{el_poly}"/>
<polyline fill="none" stroke="#ef4444" stroke-width="2.2" stroke-dasharray="4,3" points="{red_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.8" points="{cap_poly}"/>
<line x1="{ax0:.1}" y1="{:.1}" x2="{sx:.1}" y2="{sy:.1}" stroke="#0f766e" stroke-width="1.1" stroke-dasharray="3,3"/>
<circle cx="{sx:.1}" cy="{sy:.1}" r="7.0" fill="#10b981" stroke="#0b1427" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" fill="#065f46">Performance Pt ({:.1} mm, {:.3}g)</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Blue: Capacity | Red Dash: Inelastic Demand | Grey Dash: 5% Elastic • SDS={:.2}g SD1={:.2}g</text>"##,
        ay0 + ah,
        (sx + 10.0).min(ax0 + aw - 190.0),
        (sy - 8.0).max(ay0 + 22.0),
        perf.sd_star_m * 1000.0,
        perf.sa_star_g,
        ax0 + 4.0,
        ay0 + ah + 24.0,
        report.site_sds_g,
        report.site_sd1_g,
    );

    // Panel 3: EigenGate (Linear) vs EigenFlow (Non-Linear) Comparative Scorecard (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 620.0, 506.0);
    let wb = &report.woodbury;
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. EIGENGATE (LINEAR) VS EIGENFLOW (NON-LINEAR) COMPARATIVE SCORECARD",
        &format!(
            "P1 Disrupted: #{} ({}) • lambda = {:.2}",
            wb.disrupted_element_id,
            escape_xml(&truncate_clean(&wb.disrupted_element_name, 20)),
            wb.lambda_val
        ),
    );
    let kpis = [
        (
            "Linear EigenGate System Index",
            format!("{:.3}", report.linear_eigengate_system),
            "#0284c7",
        ),
        (
            "Non-Linear EigenFlow System Index",
            format!("{:.3}", report.non_linear_eigenflow_system),
            "#059669",
        ),
        (
            "Delta (EigenFlow NL - EigenGate Lin)",
            format!("{:+.3}", report.delta_score_nl_minus_lin),
            if report.delta_score_nl_minus_lin >= 0.0 {
                "#0f766e"
            } else {
                "#d97706"
            },
        ),
        (
            "Topological Stability Margin m_s",
            format!("{:.3} (h_e = {:.3})", wb.stability_margin_ms, wb.svd_leverage_he),
            if wb.is_mechanism { "#dc2626" } else { "#1e293b" },
        ),
        (
            "Woodbury Residual Reserve Ratio (RRR)",
            format!("{:.3} (CI_nl = {:.3})", wb.residual_reserve_ratio_rrr, wb.non_linear_ci),
            "#1e293b",
        ),
        (
            "Max Ductility Demand mu / Shed Force",
            format!("{:.2} / {:.1} kN", wb.max_ductility_mu, wb.total_shed_force_kn),
            "#1e293b",
        ),
        (
            "ASCE 41-17 Pushover Performance Level",
            escape_xml(&truncate_clean(perf.performance_level.label(), 44)),
            "#0369a1",
        ),
    ];
    for (idx, (lbl, val, col)) in kpis.iter().enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 44.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="36" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.8" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 22.0,
            p3x + p3w - 24.0,
            ry + 22.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="120" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">PRESCRIPTIVE NON-LINEAR &amp; CASCADE VERDICT</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#9a3412">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.0" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p3x + 14.0,
        p3y + 368.0,
        p3w - 28.0,
        p3x + 24.0,
        p3y + 388.0,
        p3x + 24.0,
        p3y + 408.0,
        escape_xml(&truncate_clean(&wb.prescriptive_recommendation, 84)),
        p3x + 24.0,
        p3y + 428.0,
        escape_xml(&truncate_clean(
            &format!(
                "CASCADE: {} | {}w, {}/{} ({:.1}%), UFC DIF={:.2}x, m_s={:.2}",
                report.cascade.verdict.label(),
                report.cascade.waves.len(),
                report.cascade.total_failed_elements,
                report.cascade.total_elements,
                report.cascade.damage_ratio_pct,
                report.cascade.ufc_dynamic_increase_factor,
                report.cascade.final_stability_margin_ms,
            ),
            92,
        )),
        p3x + 24.0,
        p3y + 450.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Local EigenFlow Baseline".to_string()),
        ),
        p3x + 24.0,
        p3y + 470.0,
    );

    // Panel 4: Woodbury P1 -> P2 Load-Path Redistribution Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (668.0, 592.0, 900.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. WOODBURY RANK-1 P1 -> P2 SURVIVING LOAD-PATH REDISTRIBUTION SCHEDULE",
        &format!(
            "{} Surviving Backup Members • 3D Hinge Markers: {}",
            wb.redistributed_p2.len(),
            report.hinges_3d.len()
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">ID    SURVIVING MEMBER              INTACT(kN)   SHED dN(kN)   SHARE(%)   POST-DCR   MU      STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in wb.redistributed_p2.iter().take(8).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let (badge_hex, status_txt) = if m.is_critical_overload {
            ("#dc2626", "OVERLOAD")
        } else if m.post_yield_dcr > 0.72 {
            ("#d97706", "HIGH UTIL")
        } else {
            ("#059669", "ELASTIC OK")
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#0f172a">#{:<4} {:<28} {:>8.1}     {:>8.1}      {:>5.1}%     {:>5.2}    {:>4.2}</text>
<rect x="{:.1}" y="{:.1}" width="84" height="22" rx="4" fill="{badge_hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{status_txt}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 26)),
            m.intact_axial_kn,
            m.delta_n_kn,
            m.share_pct,
            m.post_yield_dcr,
            m.ductility_mu,
            p4x + p4w - 110.0,
            ry + 10.0,
            p4x + p4w - 68.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_EIGENFLOW_S104");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = wb.redistributed_p2.len() + report.hinges_3d.len() + 1;
    let summary = format!(
        "Exported EigenFlow Non-Linear Pushover, ADRS & Woodbury Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Phase 84 (`v0.8.4`): Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Extreme Events Blast (`UFC 3-340-02`) & Structural Fire (`ISO 834/EC`) Annex SVG (`S-105`).
pub fn build_extreme_events_annex_svg(
    project_name: &str,
    report: &crate::core::extreme_events::ExtremeEventsReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_EXTREME_EVENTS_S105_SHA256__";
    let bw = &report.blast_report.blast_wave;
    let fc = &report.fire_compartment;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#dc2626" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH EXTREME EVENTS (BLAST UFC 3-340-02 &amp; FIRE ISO 834/EC) ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#b91c1c">SHEET {} • EigenGate + EigenFlow • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Blast Pressure-Time & SDOF Response (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. UFC 3-340-02 KINGERY-BULMASH BLAST WAVEFORM & SDOF RESPONSE",
        &format!(
            "{:.0} kg {} @ {:.1} m | Z={:.2} m/kg^(1/3) | Pso={:.0} kPa | Pr={:.0} kPa | ir={:.0} kPa-ms",
            report.config.explosive_mass_kg,
            escape_xml(report.config.explosive_type.label()),
            report.config.standoff_distance_m,
            bw.scaled_distance_z,
            bw.peak_incident_overpressure_kpa,
            bw.peak_reflected_overpressure_kpa,
            bw.reflected_impulse_kpa_ms
        ),
    );
    let gx0 = p1x + 74.0;
    let gy0 = p1y + 58.0;
    let gw = p1w - 110.0;
    let gh = p1h - 120.0;
    let th = &report.blast_report.time_history_samples;
    let max_t = th.iter().map(|s| s.time_ms).fold(1.0_f64, f64::max).max(1.0);
    let max_p = th
        .iter()
        .map(|s| s.blast_pressure_kpa.max(0.0))
        .fold(bw.peak_reflected_overpressure_kpa, f64::max)
        .max(10.0);
    let max_y = th
        .iter()
        .map(|s| s.displacement_mm.abs())
        .fold(report.blast_report.max_displacement_mm.abs(), f64::max)
        .max(1.0);
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let p_poly: String = th
        .iter()
        .map(|s| {
            let x = gx0 + (s.time_ms / max_t).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (s.blast_pressure_kpa.max(0.0) / max_p).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let d_poly: String = th
        .iter()
        .map(|s| {
            let x = gx0 + (s.time_ms / max_t).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (s.displacement_mm.abs() / max_y).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#dc2626" stroke-width="2.4" points="{p_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.2" stroke-dasharray="5,3" points="{d_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Red Solid: Blast Overpressure P(t) [0..{:.0} kPa] | Blue Dash: Midspan Deflection y(t) [max {:.1} mm, mu={:.2}] • Damage: {}</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_p,
        report.blast_report.max_displacement_mm,
        report.blast_report.dynamic_ductility_ratio,
        escape_xml(report.worst_blast_damage.label()),
    );

    // Panel 2: Structural Fire Time-Temperature & kE Retention Curves (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ISO 834 / EUROCODE STRUCTURAL FIRE THERMAL & kE(T) DEGRADATION",
        &format!(
            "{} • FRR {:.0} min • @ {:.0} min: Tg={:.0}C Tm={:.0}C kE={:.2} ky={:.2}",
            escape_xml(report.config.fire_curve.label()),
            fc.frr_minutes,
            report.config.exposure_minutes,
            fc.gas_temp_c,
            fc.member_temp_c,
            fc.ke_factor,
            fc.ky_factor
        ),
    );
    let fx0 = p2x + 74.0;
    let fy0 = p2y + 58.0;
    let fw = p2w - 110.0;
    let fh = p2h - 120.0;
    let f_samples = &report.fire_report.time_history_samples;
    let max_ft = f_samples.iter().map(|s| s.time_minutes).fold(180.0_f64, f64::max).max(30.0);
    let max_temp = f_samples
        .iter()
        .map(|s| s.gas_temp_c)
        .fold(1150.0_f64, f64::max)
        .max(600.0);
    let _ = writeln!(
        svg,
        r##"<rect x="{fx0:.1}" y="{fy0:.1}" width="{fw:.1}" height="{fh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##
    );
    let tg_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - (s.gas_temp_c / max_temp).clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let tm_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - (s.member_temp_c / max_temp).clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let ke_poly: String = f_samples
        .iter()
        .map(|s| {
            let x = fx0 + (s.time_minutes / max_ft).clamp(0.0, 1.0) * fw;
            let y = fy0 + fh - s.ke_factor.clamp(0.0, 1.0) * fh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let cur_fx = fx0 + (report.config.exposure_minutes / max_ft).clamp(0.0, 1.0) * fw;
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#ef4444" stroke-width="2.4" points="{tg_poly}"/>
<polyline fill="none" stroke="#f59e0b" stroke-width="2.4" points="{tm_poly}"/>
<polyline fill="none" stroke="#0284c7" stroke-width="2.0" stroke-dasharray="5,3" points="{ke_poly}"/>
<line x1="{cur_fx:.1}" y1="{fy0:.1}" x2="{cur_fx:.1}" y2="{:.1}" stroke="#0b1427" stroke-width="1.4" stroke-dasharray="4,3"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" fill="#0b1427">t={:.0} min</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Red: Gas Tg(t) | Amber: Core Tm(t) [0..{:.0}C] | Blue Dash: Stiffness kE(T) [0..1.0]</text>"##,
        fy0 + fh,
        (cur_fx + 4.0).min(fx0 + fw - 70.0),
        fy0 + 14.0,
        report.config.exposure_minutes,
        fx0 + 4.0,
        fy0 + fh + 24.0,
        max_temp,
    );

    // Panel 3: Closed-Loop Blast & Fire -> EigenFlow Progressive Collapse Audit (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 620.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. CLOSED-LOOP EXTREME HAZARD -> EIGENFLOW WOODBURY (UFC 4-023-03)",
        "Triggered P1 Stiffness Loss & P2 Load-Path Survival Index",
    );
    let be = &report.blast_eigenflow;
    let fe = &report.fire_eigenflow;
    let rows = [
        ("Blast Trigger Target P1", format!("#{} ({})", be.critical_p1_element_id, escape_xml(&truncate_clean(&be.critical_p1_element_name, 18))), "#dc2626"),
        ("Blast Derived lambda / m_s / RRR", format!("lam={:.2} | m_s={:.3} | RRR={:.2}", be.derived_lambda, be.woodbury_ms, be.woodbury_rrr), "#1e293b"),
        ("Blast EigenFlow Score & Risk", format!("{:.3} ({})", be.eigenflow_score, if be.is_progressive_collapse_risk { "AT RISK" } else { "ARRESTED" }), if be.is_progressive_collapse_risk { "#dc2626" } else { "#059669" }),
        ("Fire Compartment Target P1", format!("#{} ({} @ L{})", fe.critical_p1_element_id, escape_xml(&truncate_clean(&fe.critical_p1_element_name, 12)), fc.story_idx + 1), "#d97706"),
        ("Fire Thermal lambda=kE(T) / m_s", format!("lam={:.2} | m_s={:.3} | RRR={:.2}", fe.derived_lambda, fe.woodbury_ms, fe.woodbury_rrr), "#1e293b"),
        ("Fire EigenFlow Score & Risk", format!("{:.3} ({})", fe.eigenflow_score, if fe.is_progressive_collapse_risk { "AT RISK" } else { "STABLE" }), if fe.is_progressive_collapse_risk { "#dc2626" } else { "#059669" }),
    ];
    for (idx, (lbl, val, col)) in rows.iter().enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 46.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 24.0,
            ry + 23.0,
            p3x + p3w - 24.0,
            ry + 23.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="156" rx="5" fill="#fef2f2" stroke="#dc2626" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#991b1b">EXTREME EVENTS PRESCRIPTIVE ACTION &amp; SHA-256 SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#b91c1c">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p3x + 14.0,
        p3y + 334.0,
        p3w - 28.0,
        p3x + 24.0,
        p3y + 358.0,
        p3x + 24.0,
        p3y + 382.0,
        escape_xml(&truncate_clean(&be.recommendation, 84)),
        p3x + 24.0,
        p3y + 404.0,
        escape_xml(&truncate_clean(&fe.recommendation, 84)),
        p3x + 24.0,
        p3y + 432.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Extreme Events Baseline".to_string()),
        ),
        p3x + 24.0,
        p3y + 462.0,
    );

    // Panel 4: Perimeter Blast Impact & Fire Exposed Member Triage Table (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (668.0, 592.0, 900.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. PERIMETER BLAST & THERMAL EXPOSURE MEMBER TRIAGE SCHEDULE",
        &format!(
            "{} Blast-Audited Elements • {} Fire-Exposed Compartment Members",
            report.blast_member_impacts.len(),
            report.exposed_fire_members.len()
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#b91c1c">ID    MEMBER NAME                  DIST(m)   Pr(kPa)   ir(kPa-ms)   mu     lambda    UFC DAMAGE</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, m) in report.blast_member_impacts.iter().take(8).enumerate() {
        use crate::core::blast::UfcDamageLevel;
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let (cr, cg, cb) = m.damage_level.color_rgb();
        let hex = format!("#{cr:02x}{cg:02x}{cb:02x}");
        let short_dmg = match m.damage_level {
            UfcDamageLevel::Superficial => "B1 SUPERF",
            UfcDamageLevel::Low => "B2 LOW",
            UfcDamageLevel::Medium => "B3 MEDIUM",
            UfcDamageLevel::High => "B4 HIGH",
            UfcDamageLevel::Hazardous => "B5 HAZARD",
        };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.0" font-family="monospace" fill="#0f172a">#{:<4} {:<26} {:>6.1}    {:>7.0}    {:>8.0}   {:>5.2}   {:>5.2}</text>
<rect x="{:.1}" y="{:.1}" width="92" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-weight="bold" text-anchor="middle" fill="#ffffff">{short_dmg}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            m.element_id,
            escape_xml(&truncate_clean(&m.element_name, 25)),
            m.distance_m,
            m.reflected_overpressure_kpa,
            m.reflected_impulse_kpa_ms,
            m.ductility_ratio,
            m.residual_stiffness_lambda,
            p4x + p4w - 118.0,
            ry + 10.0,
            p4x + p4w - 72.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_EXTREME_S105");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = report.blast_member_impacts.len() + report.exposed_fire_members.len();
    let summary = format!(
        "Exported Extreme Events Blast & Fire Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Update `v0.8.4.1`: Generates an archival A3 landscape (`1600 x 1131`, 0% raster pixels)
/// Pure-Vector Seismic Base Isolation & Damper Annex SVG (`S-106`).
pub fn build_seismic_isolation_annex_svg(
    project_name: &str,
    studio: &crate::core::base_isolation_studio::IsolationStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(22_000);
    let seal_token = "__EIGENGRAPH_ISOLATION_S106_SHA256__";
    let r = &studio.report;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH SEISMIC BASE ISOLATION &amp; DAMPER ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ASCE 7-22 Ch. 17-18 / SNI 1726 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Bilinear Hysteresis Loop F vs D (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. ISOLATOR BILINEAR HYSTERESIS LOOP (FORCE vs LATERAL DISPLACEMENT)",
        &format!(
            "Qd={:.0} kN • Dy={:.1} mm • DM={:.0} mm • DTM={:.0} mm • ED={:.1} kJ/cycle",
            r.characteristic_strength_qd_kn,
            r.yield_displacement_dy_mm,
            r.max_displacement_dm_mm,
            r.total_max_displacement_dtm_mm,
            r.energy_dissipated_per_cycle_kj
        ),
    );
    let gx0 = p1x + 74.0;
    let gy0 = p1y + 58.0;
    let gw = p1w - 110.0;
    let gh = p1h - 120.0;
    let max_d = r
        .hysteresis_loop
        .iter()
        .map(|p| p.displacement_mm.abs())
        .fold(r.total_max_displacement_dtm_mm, f64::max)
        .max(50.0)
        * 1.12;
    let max_f = r
        .hysteresis_loop
        .iter()
        .map(|p| p.lateral_force_kn.abs())
        .fold(100.0_f64, f64::max)
        * 1.15;
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="0.9" stroke-dasharray="4,3"/>
<line x1="{:.1}" y1="{gy0:.1}" x2="{:.1}" y2="{:.1}" stroke="#94a3b8" stroke-width="0.9" stroke-dasharray="4,3"/>"##,
        gy0 + gh * 0.5,
        gx0 + gw,
        gy0 + gh * 0.5,
        gx0 + gw * 0.5,
        gx0 + gw * 0.5,
        gy0 + gh,
    );
    let hys_poly: String = r
        .hysteresis_loop
        .iter()
        .map(|pt| {
            let x = gx0 + ((pt.displacement_mm / max_d) * 0.5 + 0.5).clamp(0.0, 1.0) * gw;
            let y = gy0 + (0.5 - (pt.lateral_force_kn / max_f) * 0.5).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="rgba(2,132,199,0.10)" stroke="#0284c7" stroke-width="2.6" points="{hys_poly}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Displacement +/-{:.0} mm | Lateral Force +/-{:.0} kN • Total Damping beta = {:.1}%</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_d,
        max_f,
        r.combined_total_damping * 100.0,
    );

    // Panel 2: Fixed-Base vs Base-Isolated Comparative Metrics (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. FIXED-BASE VS BASE-ISOLATED DYNAMIC PERFORMANCE & MOAT DESIGN",
        &format!(
            "T_fixed={:.2}s -> T_M={:.2}s ({:.1}x) • Shear Reduction {:.1}%",
            studio.input_used.fixed_base_period_s,
            r.effective_period_tm_s,
            studio.period_shift_ratio,
            studio.shear_reduction_pct
        ),
    );
    let cards = [
        ("Seismic Weight W / Isolator Bearings", format!("{:.0} kN / {} Pads ({:.0} kN/pad)", studio.input_used.seismic_weight_w_kn, studio.input_used.num_bearings, studio.input_used.axial_load_per_bearing_kn), "#0f172a"),
        ("Period Lengthening T_fixed -> T_M", format!("{:.2} s -> {:.2} s (x{:.2})", studio.input_used.fixed_base_period_s, r.effective_period_tm_s, studio.period_shift_ratio), "#0284c7"),
        ("Base Shear V_fixed -> Isolated V_s", format!("{:.0} kN -> {:.0} kN (-{:.1}%)", studio.fixed_base_shear_kn, r.superstructure_design_base_shear_vs_kn, studio.shear_reduction_pct), "#059669"),
        ("MCE_R Displacement DM / Torsional DTM", format!("{:.0} mm / {:.0} mm", r.max_displacement_dm_mm, r.total_max_displacement_dtm_mm), "#0369a1"),
        ("Required Seismic Moat Clear Gap", format!("{:.0} mm (+10% safety margin)", r.required_moat_gap_mm), "#d97706"),
        ("Effective Damping beta_total / B_M", format!("{:.1}% / B_M = {:.2}", r.combined_total_damping * 100.0, r.damping_reduction_bm), "#0f766e"),
        ("Buckling Safety Factor P_cr(DM) / P_v", format!("{:.2} ({})", r.buckling_safety_factor, if r.buckling_safety_factor >= 1.1 { "SAFE" } else { "CHECK" }), if r.buckling_safety_factor >= 1.1 { "#059669" } else { "#dc2626" }),
    ];
    for (idx, (lbl, val, col)) in cards.iter().enumerate() {
        let ry = p2y + 52.0 + (idx as f64) * 48.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.6" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 24.0,
            p2x + p2w - 26.0,
            ry + 24.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="104" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 394.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 416.0,
        p2x + 26.0,
        p2y + 438.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 462.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Base Isolation Studio Baseline".to_string()),
        ),
        p2x + 26.0,
        p2y + 484.0,
    );

    // Panel 3: ASCE 7-22 / SNI 1726 Regulatory Compliance Matrix (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. ASCE 7-22 CH. 17-18 / SNI 1726 PASAL 12-13 REGULATORY COMPLIANCE",
        &format!(
            "Overall Status: {} • Governing D/C = {:.2}",
            if r.is_design_acceptable { "COMPLIANT" } else { "REVIEW REQUIRED" },
            r.governing_demand_capacity_ratio
        ),
    );
    for (idx, chk) in r.regulatory_checks.iter().take(7).enumerate() {
        let ry = p3y + 52.0 + (idx as f64) * 60.0;
        let badge = if chk.is_passed { "#059669" } else { "#dc2626" };
        let btxt = if chk.is_passed { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="50" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{} — {}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">Demand {:.2} vs Limit {:.2} {} (D/C = {:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{badge}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{btxt}</text>"##,
            p3x + 14.0,
            p3w - 28.0,
            p3x + 22.0,
            ry + 20.0,
            escape_xml(&truncate_clean(&chk.code_clause, 24)),
            escape_xml(&truncate_clean(&chk.description, 44)),
            p3x + 22.0,
            ry + 39.0,
            chk.demand_val,
            chk.capacity_val,
            escape_xml(&chk.unit),
            chk.demand_capacity_ratio,
            p3x + p3w - 92.0,
            ry + 14.0,
            p3x + p3w - 60.0,
            ry + 28.5,
        );
    }

    // Panel 4: Base Isolator Pad & Moat ENU Coordinate Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. BASE ISOLATOR PAD ENU COORDINATES & MOAT CLEARANCE SCHEDULE",
        &format!(
            "{} Base Pads • {} Perimeter FVD Struts • Moat {:.2}m",
            studio.pads_3d.len(),
            studio.dampers_3d.len(),
            studio.moat_3d.moat_gap_m
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">PAD   GRID     ENU (E, N, Z) m       DIAM(m)   AXIAL(kN)   BUCKL SF   STATUS</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, pad) in studio.pads_3d.iter().take(8).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 52.0;
        let hex = if pad.is_safe { "#059669" } else { "#dc2626" };
        let st = if pad.is_safe { "SAFE" } else { "CHECK" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">B{:<3} {:<8} ({:>5.1},{:>5.1},{:>4.1})   {:.2}     {:>8.0}     {:>5.2}</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{hex}"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 25.0,
            pad.id,
            escape_xml(&truncate_clean(&pad.label, 8)),
            pad.pos_enu_m[0],
            pad.pos_enu_m[1],
            pad.pos_enu_m[2],
            pad.diameter_m,
            pad.axial_load_kn,
            pad.buckling_sf,
            p4x + p4w - 92.0,
            ry + 10.0,
            p4x + p4w - 60.0,
            ry + 24.5,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_ISOLATION_S106");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.pads_3d.len() + studio.dampers_3d.len();
    let summary = format!(
        "Exported Seismic Base Isolation & Damper Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Pure-Vector Wind Aeroelasticity, Facade Pressure & ISO 10137 Comfort Annex SVG (`S-107`).
pub fn build_wind_aero_annex_svg(
    project_name: &str,
    studio: &crate::core::wind_studio::WindStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_WIND_AERO_S107_SHA256__";
    let r = &studio.report;
    let c = &r.comfort_audit;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH WIND AEROELASTICITY, FACADE PRESSURE &amp; ISO 10137 COMFORT ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ASCE 7-22 Ch. 26-30 / SNI 1727:2020 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Velocity Pressure qz(z) & Windward/Leeward Pressure Profile (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. VELOCITY PRESSURE qz(z) &amp; MWFRS FACADE PRESSURE PROFILE",
        &format!(
            "V={:.1} m/s ({:.0} deg) • qh={:.0} Pa • Gf={:.3} • H={:.1} m",
            r.basic_wind_speed_v_ms,
            studio.config.wind_azimuth_deg,
            r.qh_mean_roof_velocity_pressure_pa,
            c.gust_effect_factor_g,
            r.building_height_h_m
        ),
    );
    let gx0 = p1x + 76.0;
    let gy0 = p1y + 56.0;
    let gw = p1w - 116.0;
    let gh = p1h - 122.0;
    let max_p = r
        .story_levels
        .iter()
        .map(|l| l.net_mwfrs_pressure_pa.max(l.qz_velocity_pressure_pa))
        .fold(200.0_f64, f64::max)
        * 1.15;
    let max_z = r.building_height_h_m.max(3.6);
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>"##,
    );
    let qz_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.qz_velocity_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let net_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.net_mwfrs_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let ww_pts: String = r
        .story_levels
        .iter()
        .map(|l| {
            let x = gx0 + (l.windward_pressure_pa / max_p).clamp(0.0, 1.0) * gw;
            let y = gy0 + gh - (l.height_z_m / max_z).clamp(0.0, 1.0) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        svg,
        r##"<polyline fill="none" stroke="#0284c7" stroke-width="2.6" points="{qz_pts}"/>
<polyline fill="none" stroke="#059669" stroke-width="2.2" stroke-dasharray="6,3" points="{ww_pts}"/>
<polyline fill="none" stroke="#d97706" stroke-width="2.6" points="{net_pts}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Blue: Velocity Pressure qz(z) | Dashed Green: Windward +p | Amber: Net MWFRS (max {:.0} Pa)</text>"##,
        gx0 + 4.0,
        gy0 + gh + 24.0,
        max_p / 1.15,
    );

    // Panel 2: ISO 10137 Human Comfort & Lateral Envelope (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. ISO 10137 OCCUPANT COMFORT AUDIT &amp; LATERAL GOVERNING ENVELOPE",
        &format!(
            "f1={:.3} Hz (T1={:.2} s) • a_res={:.2} mg vs {:.1} mg limit • {}",
            c.fundamental_frequency_hz,
            c.fundamental_period_t1_s,
            c.resultant_acceleration_mg,
            studio.comfort_limit_mg,
            if r.wind_governs_lateral_system {
                "WIND GOVERNS"
            } else {
                "SEISMIC GOVERNS"
            }
        ),
    );
    let cx0 = p2x + 76.0;
    let cy0 = p2y + 56.0;
    let cw = p2w - 116.0;
    let ch = 175.0;
    let max_acc_plot = studio.comfort_limit_mg.max(c.resultant_acceleration_mg).max(25.0) * 1.25;
    let y_res_lim = cy0 + ch - (15.0 / max_acc_plot).clamp(0.0, 1.0) * ch;
    let y_off_lim = cy0 + ch - (20.0 / max_acc_plot).clamp(0.0, 1.0) * ch;
    let px_f = cx0 + ((c.fundamental_frequency_hz.clamp(0.08, 2.5) - 0.08) / 2.42) * cw;
    let py_a = cy0 + ch - (c.resultant_acceleration_mg / max_acc_plot).clamp(0.0, 1.0) * ch;
    let pt_col = if studio.comfort_acceptable { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{cx0:.1}" y="{cy0:.1}" width="{cw:.1}" height="{ch:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{cx0:.1}" y1="{y_off_lim:.1}" x2="{:.1}" y2="{y_off_lim:.1}" stroke="#d97706" stroke-width="1.6" stroke-dasharray="6,3"/>
<line x1="{cx0:.1}" y1="{y_res_lim:.1}" x2="{:.1}" y2="{y_res_lim:.1}" stroke="#dc2626" stroke-width="1.4" stroke-dasharray="4,3"/>
<circle cx="{px_f:.1}" cy="{py_a:.1}" r="6.5" fill="{pt_col}" stroke="#ffffff" stroke-width="1.5"/>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#334155">Operating Point: f1={:.3} Hz, a_along={:.2} mg, a_cross={:.2} mg, a_res={:.2} mg (Limits: 15 Res / 20 Off mg)</text>"##,
        cx0 + cw,
        cx0 + cw,
        cx0 + 6.0,
        cy0 + ch + 18.0,
        c.fundamental_frequency_hz,
        c.peak_acceleration_along_wind_mg,
        c.peak_acceleration_cross_wind_mg,
        c.resultant_acceleration_mg,
    );

    let env_cards = [
        ("Wind MWFRS Base Shear V_w / Overturning M", format!("{:.0} kN / {:.0} kNm", r.total_base_shear_wind_kn, r.total_overturning_moment_wind_knm), "#0284c7"),
        ("Reference Seismic Base Shear V_s", format!("{:.0} kN ({})", r.seismic_base_shear_ref_kn, if r.wind_governs_lateral_system { "WIND GOVERNS" } else { "SEISMIC GOVERNS" }), if r.wind_governs_lateral_system { "#d97706" } else { "#059669" }),
        ("ISO 10137 Comfort Verdict", format!("{:.2} / {:.1} mg ({})", c.resultant_acceleration_mg, studio.comfort_limit_mg, if studio.comfort_acceptable { "COMPLIANT" } else { "REVIEW" }), pt_col),
    ];
    for (idx, (lbl, val, col)) in env_cards.iter().enumerate() {
        let ry = p2y + 272.0 + (idx as f64) * 44.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="36" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" font-family="monospace" text-anchor="end" fill="{col}">{val}</text>"##,
            p2x + 16.0,
            p2w - 32.0,
            p2x + 26.0,
            ry + 22.0,
            p2x + p2w - 26.0,
            ry + 22.0,
        );
    }
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="96" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 408.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 428.0,
        p2x + 26.0,
        p2y + 448.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 470.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Wind Aeroelasticity Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 492.0,
    );

    // Panel 3: Directional Plan Facade Pressure Map (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. PLAN FACADE CLADDING PRESSURE MAP &amp; WIND AZIMUTH VECTOR",
        &format!(
            "Exposure: {} • Enclosure: {}",
            escape_xml(&truncate_clean(r.exposure_category.label(), 32)),
            escape_xml(&truncate_clean(r.enclosure.label(), 28))
        ),
    );
    let plan_cx = p3x + 260.0;
    let plan_cy = p3y + 270.0;
    let b_w = 180.0;
    let b_d = 140.0;
    let az_rad = studio.config.wind_azimuth_deg.to_radians();
    let fdx = -az_rad.sin();
    let fdy = az_rad.cos(); // screen Y is down (+Y down vs +Y North up)
    let arr_x0 = plan_cx - fdx * 165.0;
    let arr_y0 = plan_cy - fdy * 165.0;
    let arr_x1 = plan_cx - fdx * 105.0;
    let arr_y1 = plan_cy - fdy * 105.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{b_w:.1}" height="{b_d:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.0"/>
<line x1="{arr_x0:.1}" y1="{arr_y0:.1}" x2="{arr_x1:.1}" y2="{arr_y1:.1}" stroke="#0284c7" stroke-width="4.2"/>
<circle cx="{arr_x1:.1}" cy="{arr_y1:.1}" r="5.5" fill="#0284c7"/>
<text x="{plan_cx:.1}" y="{:.1}" font-size="10" font-weight="bold" text-anchor="middle" fill="#0f172a">PLAN ({:.1}m x {:.1}m)</text>
<text x="{plan_cx:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0369a1">Azimuth {:.0} deg (Blowing From)</text>"##,
        plan_cx - b_w * 0.5,
        plan_cy - b_d * 0.5,
        plan_cy - 4.0,
        studio.footprint_size_xy[0],
        studio.footprint_size_xy[1],
        plan_cy + 14.0,
        studio.config.wind_azimuth_deg,
    );
    // Show roof-level panel pressures by face on right half of Panel 3
    let top_story = r.story_levels.last().map(|l| l.story_num).unwrap_or(1);
    let roof_panels: Vec<_> = studio
        .panels_3d
        .iter()
        .filter(|p| p.story_num == top_story)
        .collect();
    for (idx, pan) in roof_panels.iter().take(4).enumerate() {
        let rx = p3x + 470.0;
        let ry = p3y + 78.0 + (idx as f64) * 96.0;
        let badge = if pan.is_windward { "#0284c7" } else { "#d97706" };
        let kind = if pan.is_windward { "+POS" } else { "-SUCT" };
        let _ = writeln!(
            svg,
            r##"<rect x="{rx:.1}" y="{ry:.1}" width="268" height="78" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-family="monospace" fill="{badge}">{:.1} Pa ({kind})</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">Panel {:.1}m x {:.1}m @ z={:.1}m</text>"##,
            rx + 12.0,
            ry + 22.0,
            escape_xml(&truncate_clean(&pan.face_label, 28)),
            rx + 12.0,
            ry + 44.0,
            pan.pressure_pa,
            rx + 12.0,
            ry + 64.0,
            pan.width_m,
            pan.height_m,
            pan.center_enu_m[2],
        );
    }

    // Panel 4: Story Wind Force, Pressure & Shear Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. STORY WIND PRESSURE, FORCE &amp; CUMULATIVE SHEAR SCHEDULE",
        &format!(
            "{} Stories • Total Base Shear Vw={:.1} kN • OTM={:.0} kNm",
            r.story_levels.len(),
            r.total_base_shear_wind_kn,
            r.total_overturning_moment_wind_knm
        ),
    );
    let _ = writeln!(
        svg,
        r##"<text x="{:.1}" y="{:.1}" font-size="9" font-weight="bold" font-family="monospace" fill="#0369a1">STORY    z(m)    Kz      qz(Pa)   WW(Pa)   LW(Pa)   NET(Pa)   Fx(kN)    Vx(kN)</text>"##,
        p4x + 18.0,
        p4y + 48.0,
    );
    for (idx, lvl) in r.story_levels.iter().take(9).enumerate() {
        let ry = p4y + 58.0 + (idx as f64) * 47.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="38" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#0f172a">L{:<3}   {:>5.1}   {:.3}   {:>6.1}   {:>6.1}   {:>6.1}    {:>6.1}   {:>6.1}   {:>7.1}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 20.0,
            ry + 23.0,
            lvl.story_num,
            lvl.height_z_m,
            lvl.kz_exposure_coef,
            lvl.qz_velocity_pressure_pa,
            lvl.windward_pressure_pa,
            lvl.leeward_pressure_pa,
            lvl.net_mwfrs_pressure_pa,
            lvl.tributary_force_fx_kn,
            lvl.cumulative_shear_vx_kn,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_WIND_AERO_S107");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.panels_3d.len() + studio.arrows_3d.len();
    let summary = format!(
        "Exported Wind Aeroelasticity & ISO 10137 Comfort Annex A3 SVG ({}, SHA-256 {}...)",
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

/// Pure-Vector Special RC Shear Wall, Boundary Element (SBE) & Diagonal Coupling Beam Annex SVG (`S-108`).
pub fn build_shear_wall_annex_svg(
    project_name: &str,
    studio: &crate::core::shear_wall_studio::ShearWallStudioReport,
    sheet_code: &str,
    checkpoint_hash: Option<&str>,
) -> VectorDossierExport {
    let mut svg = String::with_capacity(24_000);
    let seal_token = "__EIGENGRAPH_SHEAR_WALL_S108_SHA256__";
    let r = &studio.report;
    let be = &r.boundary_element;
    let sh = &r.in_plane_shear;
    let cb = &r.coupling_beam;
    let _ = writeln!(
        svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1131" width="1600" height="1131" style="background:#ffffff;font-family:'Segoe UI',Arial,sans-serif;">
<rect x="14" y="14" width="1572" height="1103" fill="#ffffff" stroke="#0b1427" stroke-width="2.4"/>
<rect x="19" y="19" width="1562" height="1093" fill="none" stroke="#0284c7" stroke-width="0.9"/>
<text x="32" y="42" font-size="15" font-weight="bold" fill="#0b1427">EIGENGRAPH SPECIAL RC SHEAR WALL, SBE &amp; DIAGONAL COUPLING BEAM ANNEX (SHEET {}) — {}</text>
<text x="1568" y="42" font-size="11" font-weight="bold" text-anchor="end" fill="#0369a1">SHEET {} • ACI 318-19 §18.10 / SNI 2847:2019 • 100% PURE VECTOR</text>"##,
        escape_xml(sheet_code),
        escape_xml(project_name),
        escape_xml(sheet_code),
    );

    // Panel 1: Shear Wall Cross-Section & Special Boundary Element (SBE) Detailing (Top Left)
    let (p1x, p1y, p1w, p1h) = (32.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p1x,
        p1y,
        p1w,
        p1h,
        "1. WALL PIER CROSS-SECTION &amp; SPECIAL BOUNDARY ELEMENT (SBE) DETAILING",
        &format!(
            "Pier {} • lw={:.0} mm x tw={:.0} mm • f'c={:.0} MPa • SBE {} (bE={:.0} mm, s={:.0} mm)",
            escape_xml(&r.wall_id),
            r.geometry.length_lw_mm,
            r.geometry.thickness_tw_mm,
            r.materials.fc_mpa,
            if be.is_sbe_required { "REQUIRED" } else { "OPTIONAL" },
            be.provided_length_be_mm,
            be.provided_tie_spacing_s_mm,
        ),
    );
    let wx0 = p1x + 70.0;
    let wy0 = p1y + 150.0;
    let ww = p1w - 140.0;
    let wh = 94.0;
    let sbe_frac = (be.provided_length_be_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.10, 0.35);
    let sbe_w = ww * sbe_frac;
    let c_frac = (be.neutral_axis_c_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.05, 0.65);
    let c_x = wx0 + ww * c_frac;
    let clim_frac = (be.c_limit_mm / r.geometry.length_lw_mm.max(500.0)).clamp(0.05, 0.75);
    let clim_x = wx0 + ww * clim_frac;
    let sbe_fill = if be.is_confinement_adequate { "#dcfce7" } else { "#fee2e2" };
    let sbe_stroke = if be.is_confinement_adequate { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{wx0:.1}" y="{wy0:.1}" width="{ww:.1}" height="{wh:.1}" fill="#e2e8f0" stroke="#0f172a" stroke-width="2.2"/>
<rect x="{wx0:.1}" y="{wy0:.1}" width="{sbe_w:.1}" height="{wh:.1}" fill="{sbe_fill}" stroke="{sbe_stroke}" stroke-width="2.2"/>
<rect x="{:.1}" y="{wy0:.1}" width="{sbe_w:.1}" height="{wh:.1}" fill="{sbe_fill}" stroke="{sbe_stroke}" stroke-width="2.2"/>
<line x1="{c_x:.1}" y1="{:.1}" x2="{c_x:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="2.2" stroke-dasharray="6,3"/>
<line x1="{clim_x:.1}" y1="{:.1}" x2="{clim_x:.1}" y2="{:.1}" stroke="#d97706" stroke-width="1.8" stroke-dasharray="3,3"/>
<text x="{wx0:.1}" y="{:.1}" font-size="9.5" font-weight="bold" fill="{sbe_stroke}">SBE L (bE={:.0} mm)</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="end" fill="{sbe_stroke}">SBE R (bE={:.0} mm)</text>
<text x="{c_x:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#0369a1">c={:.0} mm</text>
<text x="{clim_x:.1}" y="{:.1}" font-size="9" font-family="monospace" text-anchor="middle" fill="#b45309">c_lim={:.0} mm</text>"##,
        wx0 + ww - sbe_w,
        wy0 - 24.0,
        wy0 + wh + 24.0,
        wy0 - 16.0,
        wy0 + wh + 16.0,
        wy0 - 8.0,
        be.provided_length_be_mm,
        wx0 + ww,
        wy0 - 8.0,
        be.provided_length_be_mm,
        wy0 + wh + 38.0,
        be.neutral_axis_c_mm,
        wy0 - 22.0,
        be.c_limit_mm,
    );
    let sbe_rows = [
        ("Extreme Compression Stress / Limit", format!("{:.2} MPa vs {:.2} MPa (0.20 f'c)", be.extreme_comp_stress_mpa, be.stress_limit_mpa)),
        ("SBE Hoop Confinement Ash/s Req -> Prov", format!("{:.2} -> {:.2} mm2/mm @ s={:.0} mm", be.req_ash_over_s_mm2_per_mm, be.provided_ash_over_s_mm2_per_mm, be.provided_tie_spacing_s_mm)),
        ("In-Plane Web Shear Vu vs phi*Vn", format!("{:.0} kN vs {:.0} kN (DCR={:.2}, alpha_c={:.2})", sh.factored_shear_vu_kn, sh.phi_vn_kn, sh.shear_dcr, sh.alpha_c)),
        ("Double Curtain Web Reinforcement", format!("{} (rho_h={:.3}%, min={:.3}%)", if sh.is_double_curtain_required { "MANDATORY (2 Curtains)" } else { "Standard" }, sh.provided_rho_horizontal * 100.0, sh.min_rho_web * 100.0)),
    ];
    for (idx, (lbl, val)) in sbe_rows.iter().enumerate() {
        let ry = p1y + 304.0 + (idx as f64) * 48.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="40" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p1x + 16.0,
            p1w - 32.0,
            p1x + 26.0,
            ry + 24.0,
            p1x + p1w - 26.0,
            ry + 24.0,
        );
    }

    // Panel 2: Axial-Flexural P-M Interaction Envelope & Governance Seal (Top Right)
    let (p2x, p2y, p2w, p2h) = (808.0, 56.0, 760.0, 520.0);
    draw_panel_chrome(
        &mut svg,
        p2x,
        p2y,
        p2w,
        p2h,
        "2. WALL PIER P-M INTERACTION ENVELOPE &amp; GOVERNANCE SEAL",
        &format!(
            "Demand (Mu={:.0} kNm, Pu={:.0} kN) vs phi*Mn={:.0} kNm (Flexure DCR={:.2})",
            r.demands.mu_knm, r.demands.pu_kn, r.flexure_phi_mn_knm, r.flexure_dcr
        ),
    );
    let gx0 = p2x + 76.0;
    let gy0 = p2y + 56.0;
    let gw = p2w - 116.0;
    let gh = 260.0;
    let max_m = studio
        .pm_curve
        .iter()
        .map(|p| p.moment_knm)
        .fold(r.demands.mu_knm, f64::max)
        .max(1_000.0)
        * 1.15;
    let max_p_pos = studio
        .pm_curve
        .iter()
        .map(|p| p.axial_kn)
        .fold(r.demands.pu_kn, f64::max)
        .max(1_000.0)
        * 1.12;
    let min_p_neg = studio
        .pm_curve
        .iter()
        .map(|p| p.axial_kn)
        .fold(0.0_f64, f64::min)
        .min(-500.0)
        * 1.12;
    let span_p = (max_p_pos - min_p_neg).max(1.0);
    let pm_poly: String = studio
        .pm_curve
        .iter()
        .map(|pt| {
            let x = gx0 + (pt.moment_knm / max_m).clamp(0.0, 1.0) * gw;
            let y = gy0 + (1.0 - ((pt.axial_kn - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let dem_x = gx0 + (r.demands.mu_knm / max_m).clamp(0.0, 1.0) * gw;
    let dem_y = gy0 + (1.0 - ((r.demands.pu_kn - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
    let zero_p_y = gy0 + (1.0 - ((0.0 - min_p_neg) / span_p).clamp(0.0, 1.0)) * gh;
    let dem_col = if r.is_flexure_adequate { "#059669" } else { "#dc2626" };
    let _ = writeln!(
        svg,
        r##"<rect x="{gx0:.1}" y="{gy0:.1}" width="{gw:.1}" height="{gh:.1}" fill="#f8fafc" stroke="#cbd5e1" stroke-width="1.0"/>
<line x1="{gx0:.1}" y1="{zero_p_y:.1}" x2="{:.1}" y2="{zero_p_y:.1}" stroke="#94a3b8" stroke-width="1.0" stroke-dasharray="4,3"/>
<polyline fill="rgba(2,132,199,0.10)" stroke="#0284c7" stroke-width="2.6" points="{pm_poly}"/>
<circle cx="{dem_x:.1}" cy="{dem_y:.1}" r="6.5" fill="{dem_col}" stroke="#ffffff" stroke-width="1.6"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-family="monospace" fill="#334155">Operating Demand: Mu={:.0} kNm, Pu={:.0} kN (Governing DCR={:.2})</text>"##,
        gx0 + gw,
        gx0 + 4.0,
        gy0 + gh + 22.0,
        r.demands.mu_knm,
        r.demands.pu_kn,
        r.governing_dcr,
    );
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="106" rx="5" fill="#eff6ff" stroke="#3b82f6" stroke-width="1.0"/>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" fill="#1e3a8a">ARCHITECTURAL &amp; GOVERNANCE SEAL</text>
<text x="{:.1}" y="{:.1}" font-size="8.4" font-family="monospace" fill="#0f172a">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#1d4ed8">{}</text>
<text x="{:.1}" y="{:.1}" font-size="8.2" font-family="monospace" fill="#475569">SHA-256 SEAL: {seal_token}</text>"##,
        p2x + 16.0,
        p2y + 394.0,
        p2w - 32.0,
        p2x + 26.0,
        p2y + 416.0,
        p2x + 26.0,
        p2y + 438.0,
        escape_xml(&truncate_clean(&studio.summary_verdict, 86)),
        p2x + 26.0,
        p2y + 462.0,
        escape_xml(
            &checkpoint_hash
                .map(|h| format!("IFCX CHECKPOINT SEAL: {h}"))
                .unwrap_or_else(|| "IFCX CHECKPOINT SEAL: Live Shear Wall & SBE Studio".to_string()),
        ),
        p2x + 26.0,
        p2y + 486.0,
    );

    // Panel 3: Diagonally Reinforced Coupling Beam X-Cage Elevation (Bottom Left)
    let (p3x, p3y, p3w, p3h) = (32.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p3x,
        p3y,
        p3w,
        p3h,
        "3. COUPLING BEAM ELEVATION &amp; DIAGONAL X-CAGE BUNDLES (ACI §18.10.7)",
        &format!(
            "{} • ln/h={:.2} • Diagonal Angle={:.1} deg • {} Bars D{:.0}mm/diag",
            escape_xml(&truncate_clean(cb.coupling_type.label(), 40)),
            cb.aspect_ratio_ln_over_h,
            cb.diagonal_angle_deg,
            cb.num_bars_per_diagonal,
            cb.bar_dia_mm,
        ),
    );
    let bx0 = p3x + 120.0;
    let by0 = p3y + 84.0;
    let bw = 520.0;
    let bh = 180.0;
    let _ = writeln!(
        svg,
        r##"<rect x="{:.1}" y="{:.1}" width="56" height="{:.1}" fill="#cbd5e1" stroke="#334155" stroke-width="1.6"/>
<rect x="{:.1}" y="{:.1}" width="56" height="{:.1}" fill="#cbd5e1" stroke="#334155" stroke-width="1.6"/>
<rect x="{bx0:.1}" y="{by0:.1}" width="{bw:.1}" height="{bh:.1}" fill="#f8fafc" stroke="#0f172a" stroke-width="2.2"/>
<line x1="{bx0:.1}" y1="{by0:.1}" x2="{:.1}" y2="{:.1}" stroke="#0284c7" stroke-width="4.5"/>
<line x1="{bx0:.1}" y1="{:.1}" x2="{:.1}" y2="{by0:.1}" stroke="#059669" stroke-width="4.5"/>
<text x="{:.1}" y="{:.1}" font-size="9.5" font-weight="bold" text-anchor="middle" fill="#0f172a">Clear Span ln={:.0} mm x Depth h={:.0} mm x Width bw={:.0} mm (alpha={:.1} deg)</text>"##,
        bx0 - 56.0,
        by0 - 20.0,
        bh + 40.0,
        bx0 + bw,
        by0 - 20.0,
        bh + 40.0,
        bx0 + bw,
        by0 + bh,
        by0 + bh,
        bx0 + bw,
        bx0 + bw * 0.5,
        by0 + bh + 34.0,
        cb.clear_span_ln_mm,
        cb.total_depth_h_mm,
        cb.width_bw_mm,
        cb.diagonal_angle_deg,
    );
    let cb_cards = [
        ("Diagonal Area Avd / Hoop Spacing s_max", format!("{:.0} mm2/diag | Ash={:.0} mm2 @ s <= {:.0} mm", cb.total_diagonal_area_avd_mm2, cb.req_diagonal_confinement_ash_mm2, cb.max_hoop_spacing_s_mm)),
        ("Coupling Beam Shear Vu vs phi*Vn", format!("{:.0} kN vs {:.0} kN (Cap 0.83*sqrt(fc)*Acw = {:.0} kN)", cb.factored_shear_vu_kn, cb.phi_vn_kn, cb.max_allowable_vn_kn)),
        ("Coupling Beam Status / DCR", format!("DCR = {:.2} ({})", cb.coupling_dcr, if cb.is_coupling_adequate { "PASS" } else { "INCREASE Avd/fc" })),
    ];
    for (idx, (lbl, val)) in cb_cards.iter().enumerate() {
        let ry = p3y + 324.0 + (idx as f64) * 52.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="42" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#334155">{lbl}</text>
<text x="{:.1}" y="{:.1}" font-size="9.2" font-weight="bold" font-family="monospace" text-anchor="end" fill="#0f172a">{val}</text>"##,
            p3x + 16.0,
            p3w - 32.0,
            p3x + 26.0,
            ry + 25.0,
            p3x + p3w - 26.0,
            ry + 25.0,
        );
    }

    // Panel 4: ACI 318-19 / SNI 2847 Compliance Ledger & 3D Wall Pier Schedule (Bottom Right)
    let (p4x, p4y, p4w, p4h) = (808.0, 592.0, 760.0, 506.0);
    draw_panel_chrome(
        &mut svg,
        p4x,
        p4y,
        p4w,
        p4h,
        "4. ACI 318-19 §18.10 / SNI 2847 COMPLIANCE &amp; 3D PIER SCHEDULE",
        &format!(
            "{} Piers • {} Coupling Beams • Governing DCR = {:.2}",
            studio.piers_3d.len(),
            studio.coupling_beams_3d.len(),
            r.governing_dcr,
        ),
    );
    let checks = [
        ("ACI §18.10.5 Wall Flexural Capacity (Mu / phi*Mn)", format!("{:.0}/{:.0} kNm", r.demands.mu_knm, r.flexure_phi_mn_knm), r.flexure_dcr, r.is_flexure_adequate),
        ("ACI §18.10.4 In-Plane Web Shear (Vu / phi*Vn)", format!("{:.0}/{:.0} kN", sh.factored_shear_vu_kn, sh.phi_vn_kn), sh.shear_dcr, sh.is_shear_adequate),
        ("ACI §18.10.6 SBE Confinement Ash/s", format!("{:.2}/{:.2} mm2/mm", be.req_ash_over_s_mm2_per_mm, be.provided_ash_over_s_mm2_per_mm), be.dcr_confinement, be.is_confinement_adequate),
        ("ACI §18.10.6 SBE Section Width & Length", format!("{:.0}x{:.0} mm", be.provided_length_be_mm, be.provided_thickness_b_mm), if be.is_geometry_adequate { 0.85 } else { 1.15 }, be.is_geometry_adequate),
        ("ACI §18.10.7 Coupling Beam Shear (Vu / phi*Vn)", format!("{:.0}/{:.0} kN", cb.factored_shear_vu_kn, cb.phi_vn_kn), cb.coupling_dcr, cb.is_coupling_adequate),
    ];
    for (idx, (name, metric, dcr, ok)) in checks.iter().enumerate() {
        let ry = p4y + 52.0 + (idx as f64) * 58.0;
        let col = if *ok { "#059669" } else { "#dc2626" };
        let st = if *ok { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#ffffff" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="9.4" font-weight="bold" fill="#0f172a">{name}</text>
<text x="{:.1}" y="{:.1}" font-size="8.6" font-family="monospace" fill="#475569">{metric} (D/C = {dcr:.2})</text>
<rect x="{:.1}" y="{:.1}" width="64" height="22" rx="4" fill="{col}"/>
<text x="{:.1}" y="{:.1}" font-size="8.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{st}</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 19.0,
            p4x + 22.0,
            ry + 38.0,
            p4x + p4w - 92.0,
            ry + 13.0,
            p4x + p4w - 60.0,
            ry + 27.5,
        );
    }
    for (idx, pier) in studio.piers_3d.iter().take(2).enumerate() {
        let ry = p4y + 356.0 + (idx as f64) * 58.0;
        let _ = writeln!(
            svg,
            r##"<rect x="{:.1}" y="{ry:.1}" width="{:.1}" height="48" rx="4" fill="#f8fafc" stroke="#cbd5e1" stroke-width="0.9"/>
<text x="{:.1}" y="{:.1}" font-size="8.9" font-family="monospace" fill="#0f172a">PIER {} : ({:.1},{:.1})->({:.1},{:.1})m | H={:.1}m | tw={:.2}m | SBE={:.2}m (h_pl={:.1}m)</text>"##,
            p4x + 14.0,
            p4w - 28.0,
            p4x + 22.0,
            ry + 28.0,
            escape_xml(&truncate_clean(&pier.wall_id, 18)),
            pier.p0_enu_m[0],
            pier.p0_enu_m[1],
            pier.p1_enu_m[0],
            pier.p1_enu_m[1],
            pier.height_m,
            pier.thickness_m,
            pier.sbe_length_m,
            pier.sbe_plastic_height_m,
        );
    }

    svg.push_str("</svg>\n");
    let canonical_bytes = svg.replace(seal_token, "EIGENGRAPH_SHEAR_WALL_S108");
    let digest = Sha256Hasher::digest(canonical_bytes.as_bytes());
    let sha256_seal: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let final_svg = svg.replace(seal_token, &sha256_seal);

    let element_count = studio.piers_3d.len() + studio.coupling_beams_3d.len();
    let summary = format!(
        "Exported Special RC Shear Wall & SBE Annex A3 SVG ({}, SHA-256 {}...)",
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

