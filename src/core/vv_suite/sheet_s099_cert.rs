//! Pure-Vector A3 Landscape **Sheet `S-099`**: Open V&V Trust Lab Certificate.

use std::fmt::Write as _;

use crate::core::ded_engine::{
    begin_a3_ded_svg, compute_sha256_hex, draw_a3_title_block, escape_xml, DedSheetExport,
};
use crate::core::vv_suite::VvSuiteManifest;

/// Renders pure-vector A3 landscape **Sheet `S-099` (V&V Trust Certificate)** with SHA-256 seal.
pub fn build_vv_certificate_sheet_s099(
    project_name: &str,
    manifest: &VvSuiteManifest,
    revision: &str,
) -> DedSheetExport {
    let mut svg = String::with_capacity(16_384);
    let title = format!("Open V&V Trust Lab Certificate — {}/{} PASS", manifest.passed_cases, manifest.total_cases);
    begin_a3_ded_svg(&mut svg, &title);

    let status_hex = if manifest.failed_cases == 0 { "#059669" } else { "#dc2626" };
    let status_txt = if manifest.failed_cases == 0 { "VERIFIED — ALL CHECKS PASSED" } else { "REVIEW REQUIRED" };

    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="18.0" width="298.0" height="22.0" rx="2.0" fill="#0b1427"/>
  <text x="26.0" y="27.2" font-size="4.4" font-weight="bold" fill="#d0ebe1">EIGENGRAPH OPEN V&amp;V TRUST CERTIFICATE (SHEET S-099)</text>
  <text x="26.0" y="34.2" font-size="2.4" fill="#93c5fd">PLATFORM v{} • CLOSED-FORM, SNI 1726/2847, EIGENGATE &amp; OPENSEESPY PARITY</text>
  <rect x="252.0" y="22.5" width="60.0" height="12.5" rx="1.6" fill="{status_hex}"/>
  <text x="282.0" y="30.2" font-size="2.8" font-weight="bold" text-anchor="middle" fill="#ffffff">{}/{} PASS</text>"##,
        escape_xml(&manifest.platform_version),
        manifest.passed_cases,
        manifest.total_cases,
    );

    // Table header
    let ty = 48.0;
    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="{ty:.1}" width="298.0" height="196.0" fill="#f8fafc" stroke="#334155" stroke-width="0.28"/>
  <rect x="20.0" y="{ty:.1}" width="298.0" height="8.0" fill="#1e293b"/>
  <text x="24.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#f1f5f9">ID</text>
  <text x="41.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#f1f5f9">CATEGORY</text>
  <text x="77.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#f1f5f9">VERIFICATION BENCHMARK</text>
  <text x="172.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#f1f5f9">EXPECTED</text>
  <text x="230.0" y="{:.1}" font-size="2.3" font-weight="bold" fill="#f1f5f9">MEASURED</text>
  <text x="296.0" y="{:.1}" font-size="2.3" font-weight="bold" text-anchor="end" fill="#f1f5f9">STATUS</text>"##,
        ty + 5.4,
        ty + 5.4,
        ty + 5.4,
        ty + 5.4,
        ty + 5.4,
        ty + 5.4,
    );

    let row_step = (182.0 / manifest.cases.len().max(1) as f64).min(17.8);
    let band_h = (row_step - 0.3).max(10.0);
    let mut ry = ty + 15.0;
    for (i, c) in manifest.cases.iter().enumerate() {
        if i % 2 == 1 {
            let _ = writeln!(
                svg,
                r##"  <rect x="20.2" y="{:.1}" width="297.6" height="{band_h:.1}" fill="#f1f5f9"/>"##,
                ry - band_h * 0.48,
            );
        }
        let badge_col = if c.passed { "#059669" } else { "#dc2626" };
        let badge_lbl = if c.passed { "PASS" } else { "FAIL" };
        let _ = writeln!(
            svg,
            r##"  <text x="24.0" y="{ry:.1}" font-size="2.1" font-weight="bold" fill="#0b1427">{}</text>
  <text x="41.0" y="{ry:.1}" font-size="1.9" fill="#475569">{}</text>
  <text x="77.0" y="{ry:.1}" font-size="2.0" font-weight="bold" fill="#0f172a">{}</text>
  <text x="77.0" y="{:.1}" font-size="1.6" fill="#64748b">Ref: {}</text>
  <text x="172.0" y="{ry:.1}" font-size="1.9" fill="#334155">{}</text>
  <text x="230.0" y="{ry:.1}" font-size="1.9" fill="#0c4a6e">{}</text>
  <rect x="284.0" y="{:.1}" width="24.0" height="6.0" rx="1.0" fill="{badge_col}"/>
  <text x="296.0" y="{:.1}" font-size="1.9" font-weight="bold" text-anchor="middle" fill="#ffffff">{badge_lbl}</text>"##,
            escape_xml(&c.id),
            escape_xml(c.category.label()),
            escape_xml(&c.title),
            ry + 3.8,
            escape_xml(&c.reference_source),
            escape_xml(&c.expected_summary),
            escape_xml(&c.measured_summary),
            ry - 4.2,
            ry - 0.5,
        );
        ry += row_step;
    }

    // Bottom provenance summary band
    let _ = writeln!(
        svg,
        r##"  <rect x="20.0" y="252.0" width="298.0" height="22.0" rx="1.6" fill="#ecfdf5" stroke="{status_hex}" stroke-width="0.35"/>
  <text x="26.0" y="261.0" font-size="2.8" font-weight="bold" fill="{status_hex}">{status_txt}</text>
  <text x="26.0" y="267.8" font-size="2.0" fill="#334155">Max Relative Error: {:.3e} | Manifest SHA-256: {}...</text>"##,
        manifest.max_rel_error,
        &manifest.sha256_seal[..24.min(manifest.sha256_seal.len())],
    );

    let notes = vec![
        format!("Verified {}/{} canonical benchmarks.", manifest.passed_cases, manifest.total_cases),
        "OpenSeesPy scripts: verification/opensees_ref/".to_string(),
        "Analytical tolerance: < 0.5% | OpenSeesPy: < 2.0%.".to_string(),
        "Zero-raster pure-vector certificate for peer review.".to_string(),
    ];
    let seal = compute_sha256_hex(&format!("S-099|{}|{}", project_name, manifest.sha256_seal));
    draw_a3_title_block(
        &mut svg,
        project_name,
        "S-099",
        "V&V CERTIFICATE",
        "Open Trust Lab",
        1.0,
        revision,
        "EigenGraph V&V Suite",
        &notes,
        &seal[..16],
    );

    DedSheetExport {
        sheet_code: "S-099".to_string(),
        title,
        scale_label: "CERT".to_string(),
        scale_denom: 1.0,
        svg_content: svg,
        sha256_seal: seal,
        element_count: manifest.total_cases,
        summary: format!(
            "Sheet S-099 V&V Certificate: {}/{} PASS (max err {:.2e}, 0% raster)",
            manifest.passed_cases, manifest.total_cases, manifest.max_rel_error
        ),
    }
}
