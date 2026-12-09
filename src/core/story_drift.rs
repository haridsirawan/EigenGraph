//! story_drift.rs — SNI 1726:2019 / ASCE 7-22 Story Drift, Torsional Irregularity,
//! Soft-Story Stiffness & P-Delta Stability Auditor (`Update 2/10 -> v0.9.5`).

use serde::{Deserialize, Serialize};

use crate::core::bim::BimProject;
use crate::core::model::{LoadCombinationPreset, StructuralModel};
use crate::core::solver::FemSolver;

/// Seismic Risk Category governing allowable inelastic story drift (`SNI 1726 Table 20` / `ASCE 7 Table 12.12-1`).
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DriftRiskCategory {
    #[default]
    CatI_II,
    CatIII,
    CatIV,
}

impl DriftRiskCategory {
    /// Allowable story drift ratio `Δ_a / h_sx` (e.g. `0.020`, `0.015`, `0.010`).
    pub fn allowable_drift_ratio(self) -> f64 {
        match self {
            Self::CatI_II => 0.020,
            Self::CatIII => 0.015,
            Self::CatIV => 0.010,
        }
    }

    /// Seismic importance factor `I_e` (`SNI 1726 Table 4`).
    pub fn importance_factor_ie(self) -> f64 {
        match self {
            Self::CatI_II => 1.00,
            Self::CatIII => 1.25,
            Self::CatIV => 1.50,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CatI_II => "Risk Cat I/II (Δa = 2.0% h, Ie = 1.00)",
            Self::CatIII => "Risk Cat III (Δa = 1.5% h, Ie = 1.25)",
            Self::CatIV => "Risk Cat IV (Δa = 1.0% h, Ie = 1.50)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::CatI_II => "Cat I/II",
            Self::CatIII => "Cat III",
            Self::CatIV => "Cat IV",
        }
    }
}

/// Horizontal Torsional Irregularity classification (`SNI 1726 Table 13` / `ASCE 7 Table 12.3-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TorsionalIrregularityStatus {
    #[default]
    Regular,
    Torsional1a,
    ExtremeTorsional1b,
}

impl TorsionalIrregularityStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::Torsional1a => "Torsion 1a",
            Self::ExtremeTorsional1b => "Extreme 1b",
        }
    }
}

/// Vertical Stiffness Soft-Story classification (`SNI 1726 Table 14` / `ASCE 7 Table 12.3-2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SoftStoryStatus {
    #[default]
    Regular,
    SoftStory1a,
    ExtremeSoftStory1b,
}

impl SoftStoryStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::SoftStory1a => "Soft 1a",
            Self::ExtremeSoftStory1b => "Ext Soft 1b",
        }
    }
}

/// Second-order P-Delta stability classification (`SNI 1726 §7.8.7` / `ASCE 7 §12.8.7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PDeltaStatus {
    #[default]
    Negligible,
    Amplified,
    Unstable,
}

impl PDeltaStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Negligible => "OK (≤0.10)",
            Self::Amplified => "Amplify P-Δ",
            Self::Unstable => "Unstable",
        }
    }
}

/// Overall compliance badge per story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum StoryComplianceStatus {
    #[default]
    Pass,
    Warning,
    Fail,
}

impl StoryComplianceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warning => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

/// Input parameters for SNI 1726 / ASCE 7 story drift & irregularity evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StoryDriftConfig {
    pub risk_category: DriftRiskCategory,
    pub cd_factor: f64,
    pub load_combo: LoadCombinationPreset,
}

impl Default for StoryDriftConfig {
    fn default() -> Self {
        Self {
            risk_category: DriftRiskCategory::CatI_II,
            cd_factor: 5.5,
            load_combo: LoadCombinationPreset::Lc4_12D10E10L,
        }
    }
}

/// Computed drift, torsion, lateral stiffness, and P-Delta telemetry for a single story.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryDriftEntry {
    pub story_index: usize,
    pub level_name: String,
    pub base_elev_m: f64,
    pub top_elev_m: f64,
    pub story_height_m: f64,
    pub elastic_drift_avg_mm: f64,
    pub elastic_drift_max_mm: f64,
    pub design_drift_avg_mm: f64,
    pub design_drift_max_mm: f64,
    pub design_drift_min_mm: f64,
    pub drift_ratio: f64,
    pub allowable_drift_ratio: f64,
    pub drift_utilization: f64,
    pub torsional_ratio: f64,
    pub torsional_ax: f64,
    pub torsional_status: TorsionalIrregularityStatus,
    pub story_shear_kn: f64,
    pub story_gravity_kn: f64,
    pub lateral_stiffness_kn_m: f64,
    pub stiffness_ratio_above: Option<f64>,
    pub stiffness_ratio_avg3: Option<f64>,
    pub soft_story_status: SoftStoryStatus,
    pub pdelta_theta: f64,
    pub pdelta_theta_max: f64,
    pub pdelta_status: PDeltaStatus,
    pub status: StoryComplianceStatus,
    pub min_xz_m: [f64; 2],
    pub max_xz_m: [f64; 2],
    pub mean_drift_dir_xz: [f64; 2],
}

/// Complete building story drift, torsional irregularity, soft-story, and P-Delta audit report.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoryDriftAuditReport {
    pub config: StoryDriftConfig,
    pub stories: Vec<StoryDriftEntry>,
    pub max_drift_ratio: f64,
    pub allowable_drift_ratio: f64,
    pub max_torsional_ratio: f64,
    pub max_pdelta_theta: f64,
    pub soft_story_count: usize,
    pub torsional_irregular_count: usize,
    pub overall_pass: bool,
    pub summary_line: String,
}

fn evaluate_single_combo_drift(
    model: &StructuralModel,
    bim_project: Option<&BimProject>,
    config: StoryDriftConfig,
    combo: LoadCombinationPreset,
) -> Result<StoryDriftAuditReport, String> {
    let mut scaled = FemSolver::scale_model_for_combination(model, combo);
    let res = FemSolver::solve(&scaled)?;

    if scaled.nodes.len() < 2 {
        return Err("At least 2 structural nodes are required for story drift evaluation.".to_string());
    }

    // Group nodes by Y elevation (within 0.35 m tolerance)
    let mut node_order: Vec<usize> = (0..scaled.nodes.len()).collect();
    node_order.sort_by(|&a, &b| {
        scaled.nodes[a]
            .y
            .partial_cmp(&scaled.nodes[b].y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    #[derive(Clone)]
    struct ElevBin {
        elev_m: f64,
        node_indices: Vec<usize>,
    }

    let mut bins: Vec<ElevBin> = Vec::new();
    for idx in node_order {
        let y = scaled.nodes[idx].y;
        if let Some(last) = bins.last_mut() {
            if (y - last.elev_m).abs() <= 0.35 {
                let n = last.node_indices.len() as f64;
                last.elev_m = (last.elev_m * n + y) / (n + 1.0);
                last.node_indices.push(idx);
                continue;
            }
        }
        bins.push(ElevBin {
            elev_m: y,
            node_indices: vec![idx],
        });
    }

    if bins.len() < 2 {
        return Err(
            "Model requires at least two distinct floor/base elevations to compute inter-story drift."
                .to_string(),
        );
    }

    // Map node_id -> (fx, fy, fz) in Newtons
    let mut nodal_fx = vec![0.0_f64; scaled.nodes.len()];
    let mut nodal_fy = vec![0.0_f64; scaled.nodes.len()];
    let mut nodal_fz = vec![0.0_f64; scaled.nodes.len()];
    let mut id_to_idx = std::collections::HashMap::with_capacity(scaled.nodes.len());
    for (idx, n) in scaled.nodes.iter().enumerate() {
        id_to_idx.insert(n.id, idx);
    }
    for ld in scaled.loads.drain(..) {
        if let Some(&idx) = id_to_idx.get(&ld.node_id) {
            nodal_fx[idx] += ld.fx;
            nodal_fy[idx] += ld.fy;
            nodal_fz[idx] += ld.fz;
        }
    }

    // Average horizontal displacement per bin
    let mut bin_avg_ux = Vec::with_capacity(bins.len());
    let mut bin_avg_uz = Vec::with_capacity(bins.len());
    for bin in &bins {
        let cnt = bin.node_indices.len().max(1) as f64;
        let sx: f64 = bin
            .node_indices
            .iter()
            .map(|&i| res.nodal_displacements[i][0])
            .sum();
        let sz: f64 = bin
            .node_indices
            .iter()
            .map(|&i| res.nodal_displacements[i][2])
            .sum();
        bin_avg_ux.push(sx / cnt);
        bin_avg_uz.push(sz / cnt);
    }

    let ie = config.risk_category.importance_factor_ie().max(1.0);
    let cd = config.cd_factor.clamp(1.0, 10.0);
    let amp = cd / ie;
    let allowable = config.risk_category.allowable_drift_ratio();
    let theta_max = (0.5 / cd).min(0.25);

    let mut stories = Vec::with_capacity(bins.len() - 1);
    for b_idx in 1..bins.len() {
        let base_elev_m = bins[b_idx - 1].elev_m;
        let top_elev_m = bins[b_idx].elev_m;
        let story_height_m = (top_elev_m - base_elev_m).max(0.5);
        let story_index = b_idx;

        let level_name = bim_project
            .and_then(|proj| {
                proj.levels
                    .iter()
                    .min_by(|a, b| {
                        let da = (a.elevation_mm * 1e-3 - top_elev_m).abs();
                        let db = (b.elevation_mm * 1e-3 - top_elev_m).abs();
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .filter(|l| (l.elevation_mm * 1e-3 - top_elev_m).abs() <= 0.45)
                    .map(|l| l.name.clone())
            })
            .unwrap_or_else(|| format!("Story {story_index} (+{top_elev_m:.2}m)"));

        let base_ux = bin_avg_ux[b_idx - 1];
        let base_uz = bin_avg_uz[b_idx - 1];

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;

        let mut e_drifts_m = Vec::with_capacity(bins[b_idx].node_indices.len());
        let mut sum_du_x = 0.0_f64;
        let mut sum_du_z = 0.0_f64;

        for &n_idx in &bins[b_idx].node_indices {
            let n = &scaled.nodes[n_idx];
            min_x = min_x.min(n.x);
            max_x = max_x.max(n.x);
            min_z = min_z.min(n.z);
            max_z = max_z.max(n.z);

            let du_x = res.nodal_displacements[n_idx][0] - base_ux;
            let du_z = res.nodal_displacements[n_idx][2] - base_uz;
            sum_du_x += du_x;
            sum_du_z += du_z;
            e_drifts_m.push(du_x.hypot(du_z));
        }

        let cnt = e_drifts_m.len().max(1) as f64;
        let elastic_drift_avg_m = e_drifts_m.iter().sum::<f64>() / cnt;
        let elastic_drift_max_m = e_drifts_m.iter().copied().fold(0.0_f64, f64::max);
        let elastic_drift_min_m = e_drifts_m
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
            .min(elastic_drift_max_m);

        let elastic_drift_avg_mm = elastic_drift_avg_m * 1000.0;
        let elastic_drift_max_mm = elastic_drift_max_m * 1000.0;
        let design_drift_avg_mm = elastic_drift_avg_mm * amp;
        let design_drift_max_mm = elastic_drift_max_mm * amp;
        let design_drift_min_mm = elastic_drift_min_m * 1000.0 * amp;

        let drift_ratio = (design_drift_max_mm * 0.001) / story_height_m;
        let drift_utilization = drift_ratio / allowable;

        let torsional_ratio = if elastic_drift_avg_mm > 1e-4 {
            elastic_drift_max_mm / elastic_drift_avg_mm
        } else {
            1.0
        };
        let torsional_status = if torsional_ratio > 1.40 {
            TorsionalIrregularityStatus::ExtremeTorsional1b
        } else if torsional_ratio > 1.20 {
            TorsionalIrregularityStatus::Torsional1a
        } else {
            TorsionalIrregularityStatus::Regular
        };
        let torsional_ax = if torsional_ratio > 1.20 {
            (torsional_ratio / 1.20).powi(2).clamp(1.0, 3.0)
        } else {
            1.0
        };

        // Cumulative story shear & gravity above base of this story
        let mut vx_sum = 0.0_f64;
        let mut vz_sum = 0.0_f64;
        let mut py_sum = 0.0_f64;
        for above_bin in &bins[b_idx..] {
            for &n_idx in &above_bin.node_indices {
                vx_sum += nodal_fx[n_idx];
                vz_sum += nodal_fz[n_idx];
                if nodal_fy[n_idx] < 0.0 {
                    py_sum += -nodal_fy[n_idx];
                }
            }
        }
        let story_shear_kn = vx_sum.hypot(vz_sum) * 0.001;
        let story_gravity_kn = py_sum * 0.001;
        let lateral_stiffness_kn_m = if elastic_drift_avg_m > 1e-7 {
            story_shear_kn / elastic_drift_avg_m
        } else {
            0.0
        };

        let pdelta_theta = if story_shear_kn > 1e-3 && story_height_m > 0.1 {
            (story_gravity_kn * elastic_drift_avg_m) / (story_shear_kn * story_height_m)
        } else {
            0.0
        };
        let pdelta_status = if pdelta_theta > theta_max || pdelta_theta > 0.25 {
            PDeltaStatus::Unstable
        } else if pdelta_theta > 0.10 {
            PDeltaStatus::Amplified
        } else {
            PDeltaStatus::Negligible
        };

        let mean_len = sum_du_x.hypot(sum_du_z);
        let mean_drift_dir_xz = if mean_len > 1e-9 {
            [sum_du_x / mean_len, sum_du_z / mean_len]
        } else {
            [1.0, 0.0]
        };

        if !min_x.is_finite() {
            min_x = -3.0;
            max_x = 3.0;
            min_z = -3.0;
            max_z = 3.0;
        }

        stories.push(StoryDriftEntry {
            story_index,
            level_name,
            base_elev_m,
            top_elev_m,
            story_height_m,
            elastic_drift_avg_mm,
            elastic_drift_max_mm,
            design_drift_avg_mm,
            design_drift_max_mm,
            design_drift_min_mm,
            drift_ratio,
            allowable_drift_ratio: allowable,
            drift_utilization,
            torsional_ratio,
            torsional_ax,
            torsional_status,
            story_shear_kn,
            story_gravity_kn,
            lateral_stiffness_kn_m,
            stiffness_ratio_above: None,
            stiffness_ratio_avg3: None,
            soft_story_status: SoftStoryStatus::Regular,
            pdelta_theta,
            pdelta_theta_max: theta_max,
            pdelta_status,
            status: StoryComplianceStatus::Pass,
            min_xz_m: [min_x, min_z],
            max_xz_m: [max_x, max_z],
            mean_drift_dir_xz,
        });
    }

    // Second pass: Soft-Story Stiffness Check (SNI 1726 Table 14: K_i < 0.70 K_{i+1} or < 0.80 avg(K_{i+1..i+3}))
    let n_stories = stories.len();
    for i in 0..n_stories {
        let ki = stories[i].lateral_stiffness_kn_m;
        if ki > 0.0 && i + 1 < n_stories {
            let k_above = stories[i + 1].lateral_stiffness_kn_m;
            if k_above > 1e-6 {
                stories[i].stiffness_ratio_above = Some(ki / k_above);
            }
            if i + 3 < n_stories {
                let avg3 = (stories[i + 1].lateral_stiffness_kn_m
                    + stories[i + 2].lateral_stiffness_kn_m
                    + stories[i + 3].lateral_stiffness_kn_m)
                    / 3.0;
                if avg3 > 1e-6 {
                    stories[i].stiffness_ratio_avg3 = Some(ki / avg3);
                }
            }
        }

        let r_abv = stories[i].stiffness_ratio_above.unwrap_or(1.0);
        let r_avg3 = stories[i].stiffness_ratio_avg3.unwrap_or(1.0);
        stories[i].soft_story_status = if r_abv < 0.60 || r_avg3 < 0.70 {
            SoftStoryStatus::ExtremeSoftStory1b
        } else if r_abv < 0.70 || r_avg3 < 0.80 {
            SoftStoryStatus::SoftStory1a
        } else {
            SoftStoryStatus::Regular
        };

        let s = &mut stories[i];
        s.status = if s.drift_utilization > 1.0
            || s.torsional_status == TorsionalIrregularityStatus::ExtremeTorsional1b
            || s.soft_story_status == SoftStoryStatus::ExtremeSoftStory1b
            || s.pdelta_status == PDeltaStatus::Unstable
        {
            StoryComplianceStatus::Fail
        } else if s.drift_utilization > 0.80
            || s.torsional_status == TorsionalIrregularityStatus::Torsional1a
            || s.soft_story_status == SoftStoryStatus::SoftStory1a
            || s.pdelta_status == PDeltaStatus::Amplified
        {
            StoryComplianceStatus::Warning
        } else {
            StoryComplianceStatus::Pass
        };
    }

    let max_drift_ratio = stories
        .iter()
        .map(|s| s.drift_ratio)
        .fold(0.0_f64, f64::max);
    let max_torsional_ratio = stories
        .iter()
        .map(|s| s.torsional_ratio)
        .fold(1.0_f64, f64::max);
    let max_pdelta_theta = stories
        .iter()
        .map(|s| s.pdelta_theta)
        .fold(0.0_f64, f64::max);
    let soft_story_count = stories
        .iter()
        .filter(|s| s.soft_story_status != SoftStoryStatus::Regular)
        .count();
    let torsional_irregular_count = stories
        .iter()
        .filter(|s| s.torsional_status != TorsionalIrregularityStatus::Regular)
        .count();
    let overall_pass = stories
        .iter()
        .all(|s| s.status != StoryComplianceStatus::Fail);

    let summary_line = format!(
        "{} ({}, Cd={:.1}): Δmax={:.2}% vs {:.2}% | ηT={:.2} | θ={:.3} | Soft={} | {}",
        if overall_pass { "COMPLIANT" } else { "NON-COMPLIANT" },
        config.risk_category.short_label(),
        cd,
        max_drift_ratio * 100.0,
        allowable * 100.0,
        max_torsional_ratio,
        max_pdelta_theta,
        soft_story_count,
        combo.short_label(),
    );

    Ok(StoryDriftAuditReport {
        config: StoryDriftConfig {
            load_combo: combo,
            ..config
        },
        stories,
        max_drift_ratio,
        allowable_drift_ratio: allowable,
        max_torsional_ratio,
        max_pdelta_theta,
        soft_story_count,
        torsional_irregular_count,
        overall_pass,
        summary_line,
    })
}

/// Evaluates SNI 1726:2019 / ASCE 7-22 inter-story drift, torsional irregularity (`1a`/`1b`),
/// soft-story lateral stiffness (`1a`/`1b`), and second-order P-Delta (`θ`) stability.
pub fn evaluate_story_drift_and_irregularity(
    model: &StructuralModel,
    bim_project: Option<&BimProject>,
    config: StoryDriftConfig,
) -> Result<StoryDriftAuditReport, String> {
    if config.load_combo != LoadCombinationPreset::EnvelopeMax {
        return evaluate_single_combo_drift(model, bim_project, config, config.load_combo);
    }
    let eq = evaluate_single_combo_drift(
        model,
        bim_project,
        config,
        LoadCombinationPreset::Lc4_12D10E10L,
    )?;
    let wind = evaluate_single_combo_drift(
        model,
        bim_project,
        config,
        LoadCombinationPreset::Lc3_12D10W10L,
    )?;
    let mut best = if wind.max_drift_ratio > eq.max_drift_ratio {
        wind
    } else {
        eq
    };
    best.config.load_combo = LoadCombinationPreset::EnvelopeMax;
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D};

    fn build_two_bay_two_story_frame(
        col_l1_sec: CrossSection,
        col_l2_sec: CrossSection,
        eccentric_right_sec: Option<CrossSection>,
    ) -> StructuralModel {
        let mut model = StructuralModel::new("Drift Test Frame");
        let rc = Material::reinforced_concrete_fc30();
        let beam_sec = CrossSection::rectangular_rc("B300x550", 0.30, 0.55, 0.35);

        // Base nodes (y = 0) at x in {0, 6}, z in {0, 6}
        let mut nid = 0usize;
        for &y in &[0.0_f64, 3.5, 7.0] {
            for &z in &[0.0_f64, 6.0] {
                for &x in &[0.0_f64, 6.0] {
                    let mut n = Node3D::new(nid, x, y, z);
                    if y < 0.1 {
                        n = n.with_fixity(BoundaryFixity::fixed());
                    }
                    model.add_node(n);
                    nid += 1;
                }
            }
        }
        // Story 1 columns: base (0..4) -> L1 (4..8)
        // Story 2 columns: L1 (4..8) -> L2 (8..12)
        let mut eid = 1usize;
        for c in 0..4usize {
            let sec1 = if c % 2 == 1 {
                eccentric_right_sec.clone().unwrap_or_else(|| col_l1_sec.clone())
            } else {
                col_l1_sec.clone()
            };
            model.add_element(
                Element3D::new(eid, format!("C1-{c}"), c, c + 4)
                    .with_type(ElementType::Frame3D)
                    .with_section(sec1)
                    .with_material(rc.clone()),
            );
            eid += 1;

            let sec2 = if c % 2 == 1 {
                eccentric_right_sec.clone().unwrap_or_else(|| col_l2_sec.clone())
            } else {
                col_l2_sec.clone()
            };
            model.add_element(
                Element3D::new(eid, format!("C2-{c}"), c + 4, c + 8)
                    .with_type(ElementType::Frame3D)
                    .with_section(sec2)
                    .with_material(rc.clone()),
            );
            eid += 1;
        }
        // Beams on L1 (4..8) and L2 (8..12)
        for base in [4usize, 8] {
            for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
                model.add_element(
                    Element3D::new(eid, format!("B-{base}-{a}-{b}"), base + a, base + b)
                        .with_type(ElementType::Frame3D)
                        .with_section(beam_sec.clone())
                        .with_material(rc.clone()),
                );
                eid += 1;
            }
        }

        // Apply gravity + lateral seismic forces in Z direction so torsion around Y shows up when X-columns differ
        for i in 4..8usize {
            model.add_load(NodalLoad::new(i, 0.0, -90_000.0, 25_000.0, 0.0, 0.0, 0.0));
        }
        for i in 8..12usize {
            model.add_load(NodalLoad::new(i, 0.0, -90_000.0, 50_000.0, 0.0, 0.0, 0.0));
        }
        model
    }

    #[test]
    fn test_v0942_story_drift_torsion_soft_story_and_pdelta() {
        // 1. Symmetric regular frame
        let col_reg = CrossSection::rectangular_rc("C450x450", 0.45, 0.45, 0.70);
        let sym_model = build_two_bay_two_story_frame(col_reg.clone(), col_reg, None);
        let rep_sym = evaluate_story_drift_and_irregularity(
            &sym_model,
            None,
            StoryDriftConfig::default(),
        )
        .expect("Symmetric frame drift audit should succeed");
        assert_eq!(rep_sym.stories.len(), 2);
        assert_eq!(rep_sym.torsional_irregular_count, 0);
        assert_eq!(rep_sym.soft_story_count, 0);
        assert!(rep_sym.max_torsional_ratio < 1.05);
        assert!(rep_sym.stories[0].pdelta_theta >= 0.0);

        // 2. Eccentric frame (right side columns much stiffer than left side) -> catches Torsional Irregularity
        let col_weak = CrossSection::rectangular_rc("C220x220", 0.22, 0.22, 0.70);
        let col_stiff = CrossSection::rectangular_rc("C900x900", 0.90, 0.90, 0.70);
        let tor_model = build_two_bay_two_story_frame(col_weak.clone(), col_weak, Some(col_stiff));
        let rep_tor = evaluate_story_drift_and_irregularity(
            &tor_model,
            None,
            StoryDriftConfig::default(),
        )
        .expect("Torsional frame drift audit should succeed");
        assert!(
            rep_tor.max_torsional_ratio > 1.20,
            "Expected torsional ratio > 1.20, got {:.3}",
            rep_tor.max_torsional_ratio
        );
        assert!(rep_tor.torsional_irregular_count >= 1);
        assert!(rep_tor.stories.iter().any(|s| s.torsional_ax > 1.0));

        // 3. Soft first story (L1 slender 220x220 vs L2 heavy 850x850) -> catches Soft-Story
        let col_l1_soft = CrossSection::rectangular_rc("C220x220", 0.22, 0.22, 0.70);
        let col_l2_stiff = CrossSection::rectangular_rc("C850x850", 0.85, 0.85, 0.70);
        let soft_model = build_two_bay_two_story_frame(col_l1_soft, col_l2_stiff, None);
        let rep_soft = evaluate_story_drift_and_irregularity(
            &soft_model,
            None,
            StoryDriftConfig::default(),
        )
        .expect("Soft-story frame drift audit should succeed");
        assert!(
            rep_soft.soft_story_count >= 1,
            "Expected >= 1 soft story, stiffness_ratio_above = {:?}",
            rep_soft.stories[0].stiffness_ratio_above
        );
        assert_ne!(rep_soft.stories[0].soft_story_status, SoftStoryStatus::Regular);
    }
}
