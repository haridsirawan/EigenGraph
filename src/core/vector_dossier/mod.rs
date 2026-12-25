//! core/vector_dossier.rs — Publication-Grade 100% Pure-Vector SVG Engineering Calculation Dossier Exporter (Phase 72 / v0.7.2).
//!
//! Synthesizes an archival A3 landscape (`1600 x 1131`) pure-vector drafting & engineering sheet
//! uniting structural framing plans, storey elevation + 3D subsurface borehole stratigraphy,
//! EigenGate / LRFD DCR% governing charts, coupled multi-physics scorecards, multi-layer IFCX
//! diff manifests, and a SHA-256 verification seal — strictly 0% raster pixels and 0 `<image>` tags.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::core::bim::{BimProject, RunCategory};
use crate::core::cascade::TwoStageCrcCascadeReport;
use crate::core::geotech::{BoreholePreset, GeotechEngine, SubsurfaceSsiAnalysisReport};
use crate::core::gis::district_hazard::DistrictMultiHazardReport;
use crate::core::ifcx::{IfcxDiffKind, IfcxVisualDiffReport};
use crate::core::interop::Sha256Hasher;
use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
use crate::core::retrofit::StructuralRetrofitReport;
use crate::models::StructuralMember;

/// Input bundle for generating a 100% pure-vector A3 engineering calculation dossier SVG.
pub struct VectorDossierInput<'a> {
    pub project: &'a BimProject,
    pub members: &'a [StructuralMember],
    pub site: &'a SiteEnvironmentalCoupling,
    pub lat_lon: (f64, f64),
    pub retrofit_report: Option<&'a StructuralRetrofitReport>,
    pub crc_report: Option<&'a TwoStageCrcCascadeReport>,
    pub ssi_report: Option<&'a SubsurfaceSsiAnalysisReport>,
    pub hazard_report: Option<&'a DistrictMultiHazardReport>,
    pub diff_report: Option<&'a IfcxVisualDiffReport>,
    pub portfolio_report: Option<&'a crate::core::portfolio_retrofit::DistrictPortfolioRetrofitReport>,
    pub replay_report: Option<&'a crate::core::ground_motion_replay::GroundMotionReplayReport>,
    pub shm_report: Option<&'a crate::core::shm_twin::ShmDigitalTwinReport>,
    pub evacuation_report: Option<&'a crate::core::evacuation_routing::EvacuationLifelineReport>,
    pub watchdog_state: Option<&'a crate::core::shm_watchdog::ShmWatchdogState>,
    pub monte_carlo_report: Option<&'a crate::core::gpu_fragility_mc::MonteCarloFragilityReport>,
    pub collab_state: Option<&'a crate::core::ifcx_collab::IfcxCollabState>,
    pub sheet_code: &'a str,
    pub revision: &'a str,
}

/// Verified publication-grade pure-vector SVG dossier export payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorDossierExport {
    pub svg_content: String,
    pub sha256_seal: String,
    pub panel_count: usize,
    pub element_count: usize,
    pub summary: String,
}

pub(super) fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub(super) fn truncate_clean(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut cut: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        cut.push_str("...");
        cut
    }
}

pub(super) fn rgba_to_svg_hex(rgba: [f32; 4]) -> String {
    let r = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub(super) fn dcr_hex_color(dcr: f64) -> &'static str {
    if dcr > 1.0 {
        "#dc2626"
    } else if dcr >= 0.85 {
        "#d97706"
    } else if dcr >= 0.55 {
        "#0284c7"
    } else {
        "#059669"
    }
}

pub(super) fn draw_panel_chrome(svg: &mut String, x: f64, y: f64, w: f64, h: f64, title: &str, subtitle: &str) {
    let _ = writeln!(
        svg,
        r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="#f8fafc" stroke="#94a3b8" stroke-width="1.1"/>
<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="28" rx="6" fill="#0b1427"/>
<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="6" fill="#0b1427"/>
<text x="{:.1}" y="{:.1}" font-size="11.5" font-weight="bold" fill="#d0ebe1">{}</text>
<text x="{:.1}" y="{:.1}" font-size="9.5" text-anchor="end" fill="#5b92a5">{}</text>"##,
        y + 22.0,
        x + 10.0,
        y + 18.0,
        escape_xml(title),
        x + w - 10.0,
        y + 18.0,
        escape_xml(subtitle),
    );
}


mod sheet_s100_general;
mod sheets_core_structural;
mod sheets_advanced_structural;
mod sheets_aec_infra;
mod sheets_modern_and_binder;

pub use sheet_s100_general::build_pure_vector_engineering_dossier_svg;
pub use sheets_advanced_structural::{
    build_composite_deck_annex_svg, build_deep_foundation_annex_svg,
    build_prestress_tendon_annex_svg, build_reliability_form_annex_svg,
    build_steel_connection_annex_svg,
};
pub use sheets_aec_infra::{
    build_clash_bcf_annex_svg, build_construction_lca_annex_svg,
    build_feasibility_brief_annex_svg, build_mep_systems_annex_svg,
    build_urban_utilities_intersections_annex_svg,
};
pub use sheets_core_structural::{
    build_eigenflow_nonlinear_annex_svg, build_extreme_events_annex_svg,
    build_fabrication_bbs_shop_svg, build_permit_compliance_annex_svg,
    build_seismic_isolation_annex_svg, build_shear_wall_annex_svg, build_wind_aero_annex_svg,
};
pub use sheets_modern_and_binder::{
    build_drift_and_slab_audit_dossier_svg, build_eigen_fusion_proof_svg,
    build_force_diagrams_dossier_svg, build_master_dossier_index_svg,
    build_rebar_bbs_dossier_svg, build_site_to_code_audit_dossier_svg,
    build_unified_dossier_binder_html, evaluate_master_dossier_entries, DossierBinderSheet,
    MasterDossierSheetEntry, UnifiedDossierBinderExport,
};

#[cfg(test)]
mod tests;
