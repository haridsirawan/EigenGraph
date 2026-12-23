//! starter_templates.rs — `v1.0.3` Update `5/10`: 60-Second FTUE Launchpad, 3-Step Quickstart
//! Micro-Checklist & 5 Curated Parametric Structural Starter Templates (`docs/PRD.md` Section 5.2, FR-1.1).
//!
//! Every template compiles deterministically into a structurally connected, native IFCX-compatible
//! [`BimProject`] that passes `FemSolver::solve_sparse_default` out of the box with zero external
//! downloads and zero demo boilerplate pollution.

use serde::{Deserialize, Serialize};

use crate::core::bim::{
    BimColumn, BimFooting, BimLevel, BimOpening, BimProject, BimRun, BimSlab, BimWall,
    OpeningKind, RunCategory, RunJustify,
};
use crate::core::bim_topology::AlignmentCurve;
use crate::core::geom::P2;

/// Identifier for one of the 5 curated first-time engineering templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
pub enum StarterTemplateId {
    #[default]
    Residential2StoryRc,
    MidRiseOffice6Story,
    ShearWallTower15Story,
    SteelPortalWarehouse,
    CurvedPodiumMixedUse,
}

impl StarterTemplateId {
    pub const ALL: [Self; 5] = [
        Self::Residential2StoryRc,
        Self::MidRiseOffice6Story,
        Self::ShearWallTower15Story,
        Self::SteelPortalWarehouse,
        Self::CurvedPodiumMixedUse,
    ];

    pub fn as_key(self) -> &'static str {
        match self {
            Self::Residential2StoryRc => "res2",
            Self::MidRiseOffice6Story => "office6",
            Self::ShearWallTower15Story => "tower15",
            Self::SteelPortalWarehouse => "steel",
            Self::CurvedPodiumMixedUse => "curved",
        }
    }

    pub fn from_key(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "res2" | "res" | "house" | "residential" | "2story" => Some(Self::Residential2StoryRc),
            "office6" | "office" | "midrise" | "6story" => Some(Self::MidRiseOffice6Story),
            "tower15" | "tower" | "highrise" | "core" | "15story" => {
                Some(Self::ShearWallTower15Story)
            }
            "steel" | "portal" | "warehouse" | "wf" => Some(Self::SteelPortalWarehouse),
            "curved" | "podium" | "arc" | "mixed" => Some(Self::CurvedPodiumMixedUse),
            _ => None,
        }
    }

    pub fn spec(self) -> &'static StarterTemplateSpec {
        STARTER_TEMPLATES
            .iter()
            .find(|s| s.id == self)
            .unwrap_or(&STARTER_TEMPLATES[0])
    }
}

/// Rich catalog metadata displayed inside the FTUE Launchpad card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarterTemplateSpec {
    pub id: StarterTemplateId,
    pub code: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub badge: &'static str,
    pub stories: usize,
    pub footprint_label: &'static str,
    pub system_label: &'static str,
    pub est_dcr: f64,
    pub est_carbon_tco2e: f64,
    pub recommended_profile_key: &'static str,
}

pub const STARTER_TEMPLATES: [StarterTemplateSpec; 5] = [
    StarterTemplateSpec {
        id: StarterTemplateId::Residential2StoryRc,
        code: "RES-2F",
        title: "2-Story Residential RC",
        subtitle: "2×2 bays, pad footings, infill walls w/ openings & slab",
        badge: "SNI 2847",
        stories: 2,
        footprint_label: "12×9 m",
        system_label: "RC Moment Frame",
        est_dcr: 0.54,
        est_carbon_tco2e: 86.0,
        recommended_profile_key: "core",
    },
    StarterTemplateSpec {
        id: StarterTemplateId::MidRiseOffice6Story,
        code: "OFF-6F",
        title: "6-Story Mid-Rise Office",
        subtitle: "3×2 bays, 7m spans, ideal for 60s drift & DED S-201 tour",
        badge: "QUICKSTART",
        stories: 6,
        footprint_label: "21×14 m",
        system_label: "RC SMRF (SNI 1726)",
        est_dcr: 0.72,
        est_carbon_tco2e: 775.0,
        recommended_profile_key: "core",
    },
    StarterTemplateSpec {
        id: StarterTemplateId::ShearWallTower15Story,
        code: "TWR-15F",
        title: "15-Story Shear-Wall Tower",
        subtitle: "Central RC core + perimeter frame for EigenGate & CSR PCG",
        badge: "HIGH-RISE",
        stories: 15,
        footprint_label: "24×18 m",
        system_label: "Dual Frame + Core",
        est_dcr: 0.81,
        est_carbon_tco2e: 3_210.0,
        recommended_profile_key: "resilience",
    },
    StarterTemplateSpec {
        id: StarterTemplateId::SteelPortalWarehouse,
        code: "STL-1F",
        title: "Steel Portal Warehouse",
        subtitle: "Long-span WF rafters, knee braces & roof X-bracing",
        badge: "AISC 360",
        stories: 1,
        footprint_label: "30×18 m",
        system_label: "Steel WF Portal",
        est_dcr: 0.64,
        est_carbon_tco2e: 205.0,
        recommended_profile_key: "core",
    },
    StarterTemplateSpec {
        id: StarterTemplateId::CurvedPodiumMixedUse,
        code: "CRV-5F",
        title: "Curved Podium Mixed-Use",
        subtitle: "Arc3Pt facade beams, curved shear wall & curved slab edge",
        badge: "FLUID BIM",
        stories: 5,
        footprint_label: "24×16 m",
        system_label: "Curved RC + Core",
        est_dcr: 0.68,
        est_carbon_tco2e: 890.0,
        recommended_profile_key: "arch",
    },
];

/// Returns all 5 curated starter templates.
pub fn all_starter_templates() -> &'static [StarterTemplateSpec] {
    &STARTER_TEMPLATES
}

/// Interactive 3-step micro-checklist guiding first-time users to a solved model & deliverable
/// in under 60 seconds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FtueChecklistState {
    pub active: bool,
    pub step_model_edited: bool,
    pub step_audit_run: bool,
    pub step_sheet_exported: bool,
    pub dismissed_permanently: bool,
}

impl FtueChecklistState {
    pub fn completed_count(&self) -> usize {
        usize::from(self.step_model_edited)
            + usize::from(self.step_audit_run)
            + usize::from(self.step_sheet_exported)
    }

    pub fn is_complete(&self) -> bool {
        self.completed_count() == 3
    }

    pub fn progress_fraction(&self) -> f32 {
        self.completed_count() as f32 / 3.0
    }

    pub fn start_quickstart(&mut self) {
        self.active = true;
        self.step_model_edited = false;
        self.step_audit_run = false;
        self.step_sheet_exported = false;
    }
}

/// Complete non-blocking FTUE Launchpad state owned by `SpatialWorkspaceState`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchpadState {
    pub open: bool,
    pub selected_template: StarterTemplateId,
    pub checklist: FtueChecklistState,
}

/// Builds a structurally valid, deterministic [`BimProject`] for the requested starter template.
pub fn build_starter_template(id: StarterTemplateId) -> BimProject {
    match id {
        StarterTemplateId::Residential2StoryRc => build_residential_2f(),
        StarterTemplateId::MidRiseOffice6Story => build_office_6f(),
        StarterTemplateId::ShearWallTower15Story => build_tower_15f(),
        StarterTemplateId::SteelPortalWarehouse => build_steel_warehouse(),
        StarterTemplateId::CurvedPodiumMixedUse => build_curved_podium_5f(),
    }
}

fn push_levels(proj: &mut BimProject, stories: usize, story_h_mm: f64) -> Vec<usize> {
    let mut ids = Vec::with_capacity(stories + 1);
    proj.levels.clear();
    for s in 0..=stories {
        let lid = proj.next_id;
        proj.next_id += 1;
        let elev = s as f64 * story_h_mm;
        let name = if s == 0 {
            "Foundation / Ground (+0.00m)".to_string()
        } else if s == stories {
            format!("Roof (+{:.2}m)", elev * 1e-3)
        } else {
            format!("Level {} (+{:.2}m)", s + 1, elev * 1e-3)
        };
        proj.levels.push(BimLevel {
            id: lid,
            name,
            elevation_mm: elev,
        });
        ids.push(lid);
    }
    ids
}

fn build_regular_rc_frame(
    name: &str,
    nx: usize,
    ny: usize,
    dx_mm: f64,
    dy_mm: f64,
    stories: usize,
    story_h_mm: f64,
    col_mm: f64,
    beam_w_mm: f64,
    beam_d_mm: f64,
    slab_th_mm: f64,
    ftg_mm: f64,
) -> BimProject {
    let mut proj = BimProject::empty();
    proj.project_name = name.to_string();
    let lvl_ids = push_levels(&mut proj, stories, story_h_mm);

    // Footings at ground level
    for ix in 0..=nx {
        for iy in 0..=ny {
            let pos = P2(ix as f64 * dx_mm, iy as f64 * dy_mm);
            let fid = proj.next_id;
            proj.next_id += 1;
            proj.footings.push(BimFooting {
                id: fid,
                name: format!("F{fid}"),
                level_id: lvl_ids[0],
                pos,
                width_mm: ftg_mm,
                length_mm: ftg_mm,
                thickness_mm: 500.0,
            });
        }
    }

    // Columns & framing beams + slabs per story
    for s in 0..stories {
        let base_lid = lvl_ids[s];
        let top_lid = lvl_ids[s + 1];
        for ix in 0..=nx {
            for iy in 0..=ny {
                let pos = P2(ix as f64 * dx_mm, iy as f64 * dy_mm);
                let cid = proj.next_id;
                proj.next_id += 1;
                proj.columns.push(BimColumn {
                    id: cid,
                    name: format!("C{cid}"),
                    base_level_id: base_lid,
                    top_level_id: top_lid,
                    pos,
                    width_mm: col_mm,
                    depth_mm: col_mm,
                    rotation_deg: 0.0,
                    is_round: false,
                    is_wf_profile: false,
                    profile_name: format!("K{col_mm:.0}x{col_mm:.0}"),
                });
            }
        }
        // X-direction beams
        for iy in 0..=ny {
            for ix in 0..nx {
                let rid = proj.next_id;
                proj.next_id += 1;
                let y = iy as f64 * dy_mm;
                proj.runs.push(BimRun {
                    id: rid,
                    name: format!("BX-{rid}"),
                    category: RunCategory::StructuralBeam,
                    level_id: top_lid,
                    start: P2(ix as f64 * dx_mm, y),
                    end: P2((ix + 1) as f64 * dx_mm, y),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: format!("B{beam_w_mm:.0}x{beam_d_mm:.0}"),
                    width_mm: beam_w_mm,
                    depth_mm: beam_d_mm,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "Structure".to_string(),
                    alignment: None,
                });
            }
        }
        // Y-direction beams
        for ix in 0..=nx {
            for iy in 0..ny {
                let rid = proj.next_id;
                proj.next_id += 1;
                let x = ix as f64 * dx_mm;
                proj.runs.push(BimRun {
                    id: rid,
                    name: format!("BY-{rid}"),
                    category: RunCategory::StructuralBeam,
                    level_id: top_lid,
                    start: P2(x, iy as f64 * dy_mm),
                    end: P2(x, (iy + 1) as f64 * dy_mm),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: format!("B{beam_w_mm:.0}x{beam_d_mm:.0}"),
                    width_mm: beam_w_mm,
                    depth_mm: beam_d_mm,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "Structure".to_string(),
                    alignment: None,
                });
            }
        }
        // Floor / roof slab
        let sid = proj.next_id;
        proj.next_id += 1;
        let max_x = nx as f64 * dx_mm;
        let max_y = ny as f64 * dy_mm;
        proj.slabs.push(BimSlab {
            id: sid,
            name: if s + 1 == stories {
                format!("RF-{sid}")
            } else {
                format!("FL-{sid}")
            },
            level_id: top_lid,
            boundary: vec![
                P2(0.0, 0.0),
                P2(max_x, 0.0),
                P2(max_x, max_y),
                P2(0.0, max_y),
            ],
            openings: Vec::new(),
            thickness_mm: slab_th_mm,
            is_roof: s + 1 == stories,
            roof_slope_deg: 0.0,
            boundary_curves: Vec::new(),
        });
    }
    proj
}

fn build_residential_2f() -> BimProject {
    let mut proj = build_regular_rc_frame(
        "Residential 2F RC Template",
        2,
        2,
        6_000.0,
        4_500.0,
        2,
        3_400.0,
        300.0,
        250.0,
        450.0,
        130.0,
        1_400.0,
    );
    let base_lid = proj.levels[0].id;
    let first_lid = proj.levels[1].id;
    // Front architectural wall with entry door + window opening
    let wid = proj.next_id;
    proj.next_id += 1;
    proj.walls.push(BimWall {
        id: wid,
        name: "Facade South".to_string(),
        base_level_id: base_lid,
        top_level_id: Some(first_lid),
        unconnected_height_mm: 3_400.0,
        start: P2(0.0, 0.0),
        end: P2(12_000.0, 0.0),
        thickness_mm: 150.0,
        is_structural: false,
        layers: BimWall::default_compound_layers(150.0),
        openings: vec![
            BimOpening {
                id: 1,
                kind: OpeningKind::SingleDoor,
                offset_along_mm: 2_600.0,
                width_mm: 1_000.0,
                height_mm: 2_150.0,
                sill_height_mm: 0.0,
                flip_facing: false,
                flip_hand: false,
                mark: "D1".to_string(),
            },
            BimOpening {
                id: 2,
                kind: OpeningKind::CasementWindow,
                offset_along_mm: 8_200.0,
                width_mm: 2_200.0,
                height_mm: 1_400.0,
                sill_height_mm: 900.0,
                flip_facing: false,
                flip_hand: false,
                mark: "W1".to_string(),
            },
        ],
        alignment: None,
    });
    proj
}

fn build_office_6f() -> BimProject {
    build_regular_rc_frame(
        "Mid-Rise Office 6F RC Template",
        3,
        2,
        7_000.0,
        7_000.0,
        6,
        3_800.0,
        500.0,
        350.0,
        600.0,
        150.0,
        2_200.0,
    )
}

fn build_tower_15f() -> BimProject {
    let mut proj = build_regular_rc_frame(
        "Shear-Wall Tower 15F Template",
        3,
        3,
        8_000.0,
        6_000.0,
        15,
        3_600.0,
        650.0,
        400.0,
        650.0,
        180.0,
        2_800.0,
    );
    // Central RC shear-wall core enclosing the middle bay (x=8..16m, y=6..12m)
    let core_corners = [
        (P2(8_000.0, 6_000.0), P2(16_000.0, 6_000.0)),
        (P2(16_000.0, 6_000.0), P2(16_000.0, 12_000.0)),
        (P2(16_000.0, 12_000.0), P2(8_000.0, 12_000.0)),
        (P2(8_000.0, 12_000.0), P2(8_000.0, 6_000.0)),
    ];
    for s in 0..15 {
        let base_lid = proj.levels[s].id;
        let top_lid = proj.levels[s + 1].id;
        for (idx, &(a, b)) in core_corners.iter().enumerate() {
            let wid = proj.next_id;
            proj.next_id += 1;
            proj.walls.push(BimWall {
                id: wid,
                name: format!("SW-Core-F{}-{}", s + 1, idx + 1),
                base_level_id: base_lid,
                top_level_id: Some(top_lid),
                unconnected_height_mm: 3_600.0,
                start: a,
                end: b,
                thickness_mm: 350.0,
                is_structural: true,
                layers: BimWall::default_compound_layers(350.0),
                openings: Vec::new(),
                alignment: None,
            });
        }
    }
    proj
}

fn build_steel_warehouse() -> BimProject {
    let mut proj = BimProject::empty();
    proj.project_name = "Steel Portal Warehouse Template".to_string();
    let lvl_ids = push_levels(&mut proj, 1, 7_500.0);
    let base_lid = lvl_ids[0];
    let eave_lid = lvl_ids[1];
    let nx = 5usize; // 5 bays x 6m = 30m
    let dx = 6_000.0;
    let span_y = 18_000.0;

    for ix in 0..=nx {
        let x = ix as f64 * dx;
        for y in [0.0, span_y] {
            let fid = proj.next_id;
            proj.next_id += 1;
            proj.footings.push(BimFooting {
                id: fid,
                name: format!("F{fid}"),
                level_id: base_lid,
                pos: P2(x, y),
                width_mm: 1_800.0,
                length_mm: 1_800.0,
                thickness_mm: 500.0,
            });
            let cid = proj.next_id;
            proj.next_id += 1;
            proj.columns.push(BimColumn {
                id: cid,
                name: format!("SC{cid}"),
                base_level_id: base_lid,
                top_level_id: eave_lid,
                pos: P2(x, y),
                width_mm: 250.0,
                depth_mm: 400.0,
                rotation_deg: 0.0,
                is_round: false,
                is_wf_profile: true,
                profile_name: "WF400x200".to_string(),
            });
        }
        // Main transverse WF portal rafter
        let rid = proj.next_id;
        proj.next_id += 1;
        proj.runs.push(BimRun {
            id: rid,
            name: format!("RF-WF-{rid}"),
            category: RunCategory::StructuralBeam,
            level_id: eave_lid,
            start: P2(x, 0.0),
            end: P2(x, span_y),
            start_offset_mm: 0.0,
            end_offset_mm: 0.0,
            justify: RunJustify::Top,
            profile_name: "WF450x200".to_string(),
            width_mm: 200.0,
            depth_mm: 450.0,
            is_round: false,
            is_wf_profile: true,
            system_name: "SteelFrame".to_string(),
            alignment: None,
        });
    }
    // Longitudinal eave struts & roof X-brace in end bays
    for ix in 0..nx {
        let x0 = ix as f64 * dx;
        let x1 = (ix + 1) as f64 * dx;
        for y in [0.0, span_y] {
            let rid = proj.next_id;
            proj.next_id += 1;
            proj.runs.push(BimRun {
                id: rid,
                name: format!("ST-{rid}"),
                category: RunCategory::StructuralBeam,
                level_id: eave_lid,
                start: P2(x0, y),
                end: P2(x1, y),
                start_offset_mm: 0.0,
                end_offset_mm: 0.0,
                justify: RunJustify::Top,
                profile_name: "WF200x150".to_string(),
                width_mm: 150.0,
                depth_mm: 200.0,
                is_round: false,
                is_wf_profile: true,
                system_name: "SteelFrame".to_string(),
                alignment: None,
            });
        }
        if ix == 0 || ix + 1 == nx {
            let rid = proj.next_id;
            proj.next_id += 1;
            proj.runs.push(BimRun {
                id: rid,
                name: format!("BR-{rid}"),
                category: RunCategory::StructuralBrace,
                level_id: base_lid,
                start: P2(x0, 0.0),
                end: P2(x1, 0.0),
                start_offset_mm: 0.0,
                end_offset_mm: 7_500.0,
                justify: RunJustify::Centre,
                profile_name: "L100x100x10".to_string(),
                width_mm: 120.0,
                depth_mm: 120.0,
                is_round: false,
                is_wf_profile: false,
                system_name: "Bracing".to_string(),
                alignment: None,
            });
        }
    }
    let sid = proj.next_id;
    proj.next_id += 1;
    proj.slabs.push(BimSlab {
        id: sid,
        name: "Warehouse Roof Deck".to_string(),
        level_id: eave_lid,
        boundary: vec![
            P2(0.0, 0.0),
            P2(nx as f64 * dx, 0.0),
            P2(nx as f64 * dx, span_y),
            P2(0.0, span_y),
        ],
        openings: Vec::new(),
        thickness_mm: 120.0,
        is_roof: true,
        roof_slope_deg: 6.0,
        boundary_curves: Vec::new(),
    });
    proj
}

fn build_curved_podium_5f() -> BimProject {
    let mut proj = build_regular_rc_frame(
        "Curved Podium Mixed-Use 5F",
        3,
        2,
        8_000.0,
        8_000.0,
        5,
        3_800.0,
        500.0,
        350.0,
        600.0,
        160.0,
        2_200.0,
    );
    // Upgrade south facade podium beams, walls, and slab front edge into true Arc3Pt curves
    let front_arc = AlignmentCurve::Arc3Pt {
        start: P2(0.0, 0.0),
        mid: P2(12_000.0, -3_200.0),
        end: P2(24_000.0, 0.0),
    };
    for s in 0..2 {
        let base_lid = proj.levels[s].id;
        let top_lid = proj.levels[s + 1].id;
        let rid = proj.next_id;
        proj.next_id += 1;
        proj.runs.push(BimRun {
            id: rid,
            name: format!("CB-Podium-F{}", s + 1),
            category: RunCategory::StructuralBeam,
            level_id: top_lid,
            start: front_arc.start(),
            end: front_arc.end(),
            start_offset_mm: 0.0,
            end_offset_mm: 0.0,
            justify: RunJustify::Top,
            profile_name: "CB400x700".to_string(),
            width_mm: 400.0,
            depth_mm: 700.0,
            is_round: false,
            is_wf_profile: false,
            system_name: "CurvedPodium".to_string(),
            alignment: Some(front_arc.clone()),
        });

        let wid = proj.next_id;
        proj.next_id += 1;
        proj.walls.push(BimWall {
            id: wid,
            name: format!("CW-Podium-F{}", s + 1),
            base_level_id: base_lid,
            top_level_id: Some(top_lid),
            unconnected_height_mm: 3_800.0,
            start: front_arc.start(),
            end: front_arc.end(),
            thickness_mm: 220.0,
            is_structural: true,
            layers: BimWall::default_compound_layers(220.0),
            openings: Vec::new(),
            alignment: Some(front_arc.clone()),
        });
    }
    if let Some(podium_slab) = proj.slabs.first_mut() {
        podium_slab.set_boundary_curves(vec![
            front_arc,
            AlignmentCurve::from_line(P2(24_000.0, 0.0), P2(24_000.0, 16_000.0)),
            AlignmentCurve::from_line(P2(24_000.0, 16_000.0), P2(0.0, 16_000.0)),
            AlignmentCurve::from_line(P2(0.0, 16_000.0), P2(0.0, 0.0)),
        ]);
    }
    proj
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::solver::FemSolver;

    #[test]
    fn all_five_starter_templates_build_valid_fem_solvable_models() {
        for id in StarterTemplateId::ALL {
            let proj = build_starter_template(id);
            assert!(!proj.columns.is_empty(), "{id:?} missing columns");
            assert!(!proj.runs.is_empty(), "{id:?} missing beams/runs");
            assert!(!proj.footings.is_empty(), "{id:?} missing footings");
            assert!(proj.levels.len() >= 2, "{id:?} needs >= 2 levels");
            assert_eq!(StarterTemplateId::from_key(id.as_key()), Some(id));

            let model = proj.to_structural_model();
            assert!(!model.nodes.is_empty(), "{id:?} FEM nodes empty");
            assert!(!model.elements.is_empty(), "{id:?} FEM elements empty");
            let res = FemSolver::solve_sparse_default(&model);
            assert!(
                res.is_ok(),
                "{id:?} failed FemSolver::solve_sparse_default: {:?}",
                res.err()
            );
        }

        let tower = build_starter_template(StarterTemplateId::ShearWallTower15Story);
        assert_eq!(tower.levels.len(), 16);
        assert!(tower.walls.len() >= 60);

        let curved = build_starter_template(StarterTemplateId::CurvedPodiumMixedUse);
        assert!(curved.runs.iter().any(|r| r.is_curved()));
        assert!(curved.walls.iter().any(|w| w.is_curved()));
        assert!(curved.slabs.iter().any(|s| s.is_curved()));
    }

    #[test]
    fn ftue_checklist_progresses_cleanly_to_completion() {
        let mut chk = FtueChecklistState::default();
        assert_eq!(chk.completed_count(), 0);
        chk.start_quickstart();
        assert!(chk.active);
        chk.step_model_edited = true;
        assert_eq!(chk.completed_count(), 1);
        chk.step_audit_run = true;
        chk.step_sheet_exported = true;
        assert!(chk.is_complete());
        assert!((chk.progress_fraction() - 1.0).abs() < 1e-6);
    }
}
