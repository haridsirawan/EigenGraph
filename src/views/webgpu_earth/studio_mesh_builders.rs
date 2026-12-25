//! studio_mesh_builders.rs — Pure-vector 3D WebGPU mesh builders for specialized engineering
//! studios (EigenFlow, Extreme Events, Isolation, Wind, Shear Wall, Connection, Prestress,
//! Composite, Reliability, Foundation, Construction LCA, Zoning, Program, Massing, Solar,
//! Daylight, MEP, Clash, Urban Utilities, Coastal Water, City Ambience, Eigen-Fusion, Direct Manip,
//! Rebar Cage, Ground Shadows, Force Diagrams, Section Box, 3D Measure, Load Arrows, Story Drift,
//! Grid Datum & Slab Audit). Extracted from `mesh_builders.rs` (`Update 9/10 -> v1.0.6`).

use crate::core::bim::BimProject;
use crate::core::gis::city_builder::IfcxCityScene;
use crate::core::gis::tin_surface::TinSurfaceMesh;
use crate::views::universal_canvas::{SpatialMeasure3DState, SpatialMeasureMode};

use super::mesh_builders::{push_animated_flow_strut_enu, push_box_prism_enu, push_octahedron_beacon_enu};
use super::{GpuEarthVertex, GpuMeshPayload};

/// GPU input payload for Phase 83 EigenFlow Woodbury `P1 -> P2` Load-Path & Pushover Hinges (`material_kind = 12.0`).
pub struct EigenFlowGpuInput<'a> {
    pub report: &'a crate::core::eigenflow::EigenFlowStudioReport,
    pub active_step_idx: usize,
    pub active_cascade_wave: usize,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU EigenFlow disrupted `P1` ghost strut, surviving `P2` animated
/// load-redistribution conduits, and Pushover plastic hinge beacons (`material_kind = 12.0`, 0% raster).
pub fn build_rtc_eigenflow_mesh(input: &EigenFlowGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::nonlinear::PlasticHingeState;

    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let wb = &input.report.woodbury;
    let mut verts = Vec::with_capacity(
        128 + wb.redistributed_p2.len() * 64 + input.report.hinges_3d.len() * 32,
    );
    let mut idxs = Vec::with_capacity(
        256 + wb.redistributed_p2.len() * 96 + input.report.hinges_3d.len() * 48,
    );

    // 1. Disrupted primary load-path member P1 (pulsing crimson disruption sleeve + midpoint beacon)
    let p1_a = rot_enu(wb.disrupted_p0_enu_m);
    let p1_b = rot_enu(wb.disrupted_p1_enu_m);
    let sev_p1 = (1.0 - wb.lambda_val as f32).clamp(0.25, 1.0);
    push_animated_flow_strut_enu(
        &mut verts,
        &mut idxs,
        p1_a,
        p1_b,
        0.44,
        0.44,
        [0.98, 0.22, 0.28, 0.90],
        sev_p1,
        12.0,
    );
    push_octahedron_beacon_enu(
        &mut verts,
        &mut idxs,
        [
            (0.5 * (p1_a[0] + p1_b[0])) as f32,
            (0.5 * (p1_a[1] + p1_b[1])) as f32,
            (0.5 * (p1_a[2] + p1_b[2])) as f32,
        ],
        0.58,
        [1.0, 0.24, 0.30, 0.96],
        sev_p1,
        12.0,
    );

    // 2. Surviving P2 backup conduits with animated flow phase along member length
    for m in &wb.redistributed_p2 {
        let a = rot_enu(m.p0_enu_m);
        let b = rot_enu(m.p1_enu_m);
        let w_m = 0.20 + (m.share_pct / 100.0).clamp(0.05, 0.6) * 0.26;
        let (col, sev) = if m.is_critical_overload {
            ([1.0_f32, 0.28, 0.24, 0.94], 0.95_f32)
        } else if m.post_yield_dcr > 0.72 {
            ([1.0_f32, 0.68, 0.16, 0.92], 0.65_f32)
        } else {
            ([0.16_f32, 0.86, 0.96, 0.88], 0.30_f32)
        };
        push_animated_flow_strut_enu(&mut verts, &mut idxs, a, b, w_m, w_m, col, sev, 12.0);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [
                (0.5 * (a[0] + b[0])) as f32,
                (0.5 * (a[1] + b[1])) as f32,
                (0.5 * (a[2] + b[2])) as f32,
            ],
            0.30,
            col,
            sev,
            12.0,
        );
    }

    // 2B. Sequential Progressive Collapse Cascade Waves (Wave 1 orange, Wave 2+ violet) up to active scrubbed wave
    for wave in &input.report.cascade.waves {
        if wave.wave_index == 0 || wave.wave_index > input.active_cascade_wave {
            continue;
        }
        let (w_col, w_sev) = if wave.wave_index == 1 {
            ([1.0_f32, 0.45, 0.14, 0.94], 0.85_f32)
        } else {
            ([0.82_f32, 0.28, 0.98, 0.96], 0.98_f32)
        };
        for &(raw_a, raw_b) in &wave.failed_segments_enu_m {
            let a = rot_enu(raw_a);
            let b = rot_enu(raw_b);
            push_animated_flow_strut_enu(&mut verts, &mut idxs, a, b, 0.36, 0.36, w_col, w_sev, 12.0);
            push_octahedron_beacon_enu(
                &mut verts,
                &mut idxs,
                [
                    (0.5 * (a[0] + b[0])) as f32,
                    (0.5 * (a[1] + b[1])) as f32,
                    (0.5 * (a[2] + b[2])) as f32,
                ],
                0.46,
                w_col,
                w_sev,
                12.0,
            );
        }
    }

    // 3. Pushover Step Plastic Hinges up to active scrubbed step
    for h in &input.report.hinges_3d {
        if h.formed_at_step <= input.active_step_idx {
            let p = rot_enu(h.pos_enu_m);
            let (col, sev, rad_m) = match h.state {
                PlasticHingeState::Elastic => ([0.18, 0.82, 0.45, 0.85], 0.15, 0.28),
                PlasticHingeState::ImmediateOccupancy => ([0.10, 0.54, 1.0, 0.92], 0.40, 0.36),
                PlasticHingeState::LifeSafety => ([1.0, 0.64, 0.12, 0.94], 0.70, 0.44),
                PlasticHingeState::CollapsePrevention => ([1.0, 0.26, 0.22, 0.96], 0.90, 0.52),
                PlasticHingeState::Mechanism => ([0.78, 0.34, 0.98, 0.98], 1.0, 0.60),
            };
            push_octahedron_beacon_enu(
                &mut verts,
                &mut idxs,
                [p[0] as f32, p[1] as f32, p[2] as f32],
                rad_m,
                col,
                sev,
                12.0,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Phase 84 Extreme Events (Blast Shockwave Rings & Structural Fire Plumes, `material_kind = 13.0`).
pub struct ExtremeEventsGpuInput<'a> {
    pub report: &'a crate::core::extreme_events::ExtremeEventsReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU Extreme Events detonation shockwave rings, blast standoff/damage sleeves,
/// incandescent fire compartment volume, and thermally weakened column/beam halos (`material_kind = 13.0`, 0% raster).
pub fn build_rtc_extreme_events_mesh(input: &ExtremeEventsGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::extreme_events::ExtremeEventMode;

    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let rep = input.report;
    let show_blast = matches!(rep.config.mode, ExtremeEventMode::Blast | ExtremeEventMode::Combined);
    let show_fire = matches!(
        rep.config.mode,
        ExtremeEventMode::StructuralFire | ExtremeEventMode::Combined
    );

    let mut verts = Vec::with_capacity(512);
    let mut idxs = Vec::with_capacity(1024);

    if show_blast {
        let charge = rot_enu(rep.charge_pos_enu_m);
        let face = rot_enu(rep.target_face_enu_m);
        // Detonation beacon + standoff vector
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [charge[0] as f32, charge[1] as f32, charge[2] as f32],
            0.85,
            [1.0, 0.28, 0.14, 0.96],
            1.0,
            13.0,
        );
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            charge,
            face,
            0.22,
            0.22,
            [1.0, 0.62, 0.16, 0.88],
            0.85,
            13.0,
        );

        // 3 Concentric Kingery-Bulmash Shockwave Rings on ground plane (z = 0.22 m)
        let r_base = rep.config.standoff_distance_m.clamp(3.0, 60.0);
        for (ring_idx, (frac, alpha)) in [(0.38_f64, 0.84_f32), (0.72, 0.62), (1.06, 0.42)]
            .iter()
            .enumerate()
        {
            let rad_m = (r_base * frac).max(1.8);
            let segs = 16usize;
            for s in 0..segs {
                let a0 = (s as f64 / segs as f64) * std::f64::consts::TAU;
                let a1 = ((s + 1) as f64 / segs as f64) * std::f64::consts::TAU;
                let q0 = [charge[0] + rad_m * a0.cos(), charge[1] + rad_m * a0.sin(), 0.22];
                let q1 = [charge[0] + rad_m * a1.cos(), charge[1] + rad_m * a1.sin(), 0.22];
                let sev = (1.0 - (ring_idx as f32) * 0.25).clamp(0.25, 1.0);
                push_animated_flow_strut_enu(
                    &mut verts,
                    &mut idxs,
                    q0,
                    q1,
                    0.26,
                    0.20,
                    [1.0, 0.36 + (ring_idx as f32) * 0.16, 0.12, *alpha],
                    sev,
                    13.0,
                );
            }
        }

        // Blast-damaged perimeter members color-coded by UFC Damage Level
        for m in &rep.blast_member_impacts {
            let (cr_u, cg_u, cb_u) = m.damage_level.color_rgb();
            let col = [
                cr_u as f32 / 255.0,
                cg_u as f32 / 255.0,
                cb_u as f32 / 255.0,
                0.92,
            ];
            let sev = (1.0 - m.residual_stiffness_lambda as f32).clamp(0.15, 1.0);
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                rot_enu(m.p0_enu_m),
                rot_enu(m.p1_enu_m),
                0.38,
                0.38,
                col,
                sev,
                13.0,
            );
        }
    }

    if show_fire {
        let fc = &rep.fire_compartment;
        let heat_norm = ((fc.gas_temp_c - 100.0) / 900.0).clamp(0.15, 1.0) as f32;
        let fire_col = [
            1.0_f32,
            (0.68 - 0.38 * heat_norm).clamp(0.20, 0.72),
            0.10,
            0.28 + 0.16 * heat_norm,
        ];
        let hw = fc.width_m * 0.5;
        let hd = fc.depth_m * 0.5;
        let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
        let fp = [
            rot_xy(fc.center_x_m - hw, fc.center_y_m - hd),
            rot_xy(fc.center_x_m + hw, fc.center_y_m - hd),
            rot_xy(fc.center_x_m + hw, fc.center_y_m + hd),
            rot_xy(fc.center_x_m - hw, fc.center_y_m + hd),
        ];
        push_box_prism_enu(
            &mut verts,
            &mut idxs,
            &fp,
            (fc.z_bottom_m + 0.15) as f32,
            (fc.z_top_m - 0.15).max(fc.z_bottom_m + 1.0) as f32,
            fire_col,
            13.0,
        );

        for &(p0, p1, sev) in &rep.exposed_fire_members {
            let sev_f = sev as f32;
            let m_col = [1.0, (0.72 - 0.45 * sev_f).clamp(0.18, 0.75), 0.12, 0.90];
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                rot_enu(p0),
                rot_enu(p1),
                0.34,
                0.34,
                m_col,
                sev_f,
                13.0,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.1` Seismic Base Isolation Pads, Moat Ring & FVD Dampers (`material_kind = 14.0`).
pub struct IsolationGpuInput<'a> {
    pub report: &'a crate::core::base_isolation_studio::IsolationStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU base isolator pads beneath each column, perimeter seismic moat clearance ring,
/// and diagonal Fluid Viscous Damper struts (`material_kind = 14.0`, 0% raster).
pub fn build_rtc_isolation_mesh(input: &IsolationGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.pads_3d.len() * 48 + 128 + rep.dampers_3d.len() * 24);
    let mut idxs = Vec::with_capacity(rep.pads_3d.len() * 64 + 192 + rep.dampers_3d.len() * 36);

    // 1. Base Isolation Bearing Pads + Core Beacons at each column base
    for pad in &rep.pads_3d {
        let (col, sev) = if pad.buckling_sf >= 1.5 {
            ([0.14_f32, 0.84, 0.94, 0.92], 0.25_f32)
        } else if pad.buckling_sf >= 1.1 {
            ([1.0_f32, 0.68, 0.16, 0.94], 0.65_f32)
        } else {
            ([1.0_f32, 0.26, 0.24, 0.96], 0.95_f32)
        };
        let hw = pad.diameter_m * 0.55;
        let fp = [
            rot_xy(pad.pos_enu_m[0] - hw, pad.pos_enu_m[1] - hw),
            rot_xy(pad.pos_enu_m[0] + hw, pad.pos_enu_m[1] - hw),
            rot_xy(pad.pos_enu_m[0] + hw, pad.pos_enu_m[1] + hw),
            rot_xy(pad.pos_enu_m[0] - hw, pad.pos_enu_m[1] + hw),
        ];
        let z0 = pad.pos_enu_m[2] as f32;
        let z1 = z0 + pad.height_m as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 14.0);
        let cxy = rot_xy(pad.pos_enu_m[0], pad.pos_enu_m[1]);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, z1 + 0.12],
            (pad.diameter_m as f32) * 0.28,
            col,
            sev,
            14.0,
        );
    }

    // 2. Perimeter Seismic Moat Clearance Ring around building base
    let m = &rep.moat_3d;
    let ow = m.inner_width_m * 0.5 + m.moat_gap_m;
    let od = m.inner_depth_m * 0.5 + m.moat_gap_m;
    let corners = [
        [m.center_x_m - ow, m.center_y_m - od, m.z_m],
        [m.center_x_m + ow, m.center_y_m - od, m.z_m],
        [m.center_x_m + ow, m.center_y_m + od, m.z_m],
        [m.center_x_m - ow, m.center_y_m + od, m.z_m],
    ];
    for i in 0..4 {
        let p0 = rot_enu(corners[i]);
        let p1 = rot_enu(corners[(i + 1) % 4]);
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            p0,
            p1,
            0.26,
            0.16,
            [1.0, 0.72, 0.18, 0.88],
            0.5,
            14.0,
        );
    }

    // 3. Perimeter Fluid Viscous Damper Struts
    for d in &rep.dampers_3d {
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            rot_enu(d.p0_enu_m),
            rot_enu(d.p1_enu_m),
            0.22,
            0.22,
            [0.24, 0.90, 0.62, 0.92],
            0.4,
            14.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.2` Wind Aeroelasticity Facade Pressure Panels & Directional Flow Vectors (`material_kind = 15.0`).
pub struct WindGpuInput<'a> {
    pub report: &'a crate::core::wind_studio::WindStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU facade cladding pressure panels (`Windward` cyan vs `Leeward/Sidewall` amber-crimson)
/// and animated directional wind flow vector shafts (`material_kind = 15.0`, 0% raster).
pub fn build_rtc_wind_mesh(input: &WindGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let rep = input.report;
    let max_p = rep
        .panels_3d
        .iter()
        .map(|p| p.pressure_pa.abs())
        .fold(400.0_f64, f64::max);

    let mut verts = Vec::with_capacity(rep.panels_3d.len() * 24 + rep.arrows_3d.len() * 32);
    let mut idxs = Vec::with_capacity(rep.panels_3d.len() * 36 + rep.arrows_3d.len() * 48);

    // 1. Extruded facade cladding pressure slabs slightly offset outward along face normal
    for pan in &rep.panels_3d {
        let ratio = (pan.pressure_pa.abs() / max_p).clamp(0.15, 1.0) as f32;
        let col = if pan.is_windward {
            [0.10_f32, 0.72 + 0.24 * ratio, 1.0, 0.34 + 0.22 * ratio]
        } else if pan.face_label.contains("Leeward") {
            [1.0_f32, 0.32 + 0.16 * (1.0 - ratio), 0.22, 0.34 + 0.22 * ratio]
        } else {
            [1.0_f32, 0.68, 0.16, 0.28 + 0.18 * ratio]
        };

        let nx = pan.normal_xy[0];
        let ny = pan.normal_xy[1];
        let tx = -ny;
        let ty = nx;
        let offset = 0.22 + (ratio as f64) * 0.24;
        let cx = pan.center_enu_m[0] + nx * offset;
        let cy = pan.center_enu_m[1] + ny * offset;
        let hw = pan.width_m * 0.44;
        let th = 0.14;

        let fp = [
            rot_xy(cx - tx * hw - nx * th, cy - ty * hw - ny * th),
            rot_xy(cx + tx * hw - nx * th, cy + ty * hw - ny * th),
            rot_xy(cx + tx * hw + nx * th, cy + ty * hw + ny * th),
            rot_xy(cx - tx * hw + nx * th, cy - ty * hw + ny * th),
        ];
        let z0 = (pan.center_enu_m[2] - pan.height_m * 0.45) as f32;
        let z1 = (pan.center_enu_m[2] + pan.height_m * 0.45) as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 15.0);
    }

    // 2. Directional inflow streamlines & leeward suction wake arrows
    for arr in &rep.arrows_3d {
        let p0 = rot_enu(arr.p0_enu_m);
        let p1 = rot_enu(arr.p1_enu_m);
        let (col, sev) = if arr.is_suction {
            ([1.0_f32, 0.44, 0.18, 0.88], 0.75_f32)
        } else {
            ([0.16_f32, 0.88, 1.0, 0.90], 0.55_f32)
        };
        push_animated_flow_strut_enu(&mut verts, &mut idxs, p0, p1, 0.24, 0.14, col, sev, 15.0);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [p1[0] as f32, p1[1] as f32, p1[2] as f32],
            0.34,
            col,
            sev,
            15.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.3` Special RC Shear Wall SBE Zones & Diagonal X-Cage Coupling Beams (`material_kind = 16.0`).
pub struct ShearWallGpuInput<'a> {
    pub report: &'a crate::core::shear_wall_studio::ShearWallStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU shear wall webs, end Special Boundary Element (SBE) plastic hinge zones,
/// and per-story crossed Diagonal X-Cage coupling beams (`material_kind = 16.0`, 0% raster).
pub fn build_rtc_shear_wall_mesh(input: &ShearWallGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.piers_3d.len() * 96 + rep.coupling_beams_3d.len() * 64);
    let mut idxs = Vec::with_capacity(rep.piers_3d.len() * 144 + rep.coupling_beams_3d.len() * 96);

    // 1. Shear wall webs & end Special Boundary Element (SBE) confinement zones
    for pier in &rep.piers_3d {
        let dx = pier.p1_enu_m[0] - pier.p0_enu_m[0];
        let dy = pier.p1_enu_m[1] - pier.p0_enu_m[1];
        let len = dx.hypot(dy).max(0.5);
        let ux = dx / len;
        let uy = dy / len;
        let nx = -uy;
        let ny = ux;
        let ht = pier.thickness_m * 0.54;
        let z0 = pier.base_z_m as f32;
        let z_top = (pier.base_z_m + pier.height_m) as f32;
        let z_sbe = (pier.base_z_m + pier.sbe_plastic_height_m) as f32;

        // Translucent structural wall web envelope
        let fp_web = [
            rot_xy(pier.p0_enu_m[0] - nx * ht, pier.p0_enu_m[1] - ny * ht),
            rot_xy(pier.p1_enu_m[0] - nx * ht, pier.p1_enu_m[1] - ny * ht),
            rot_xy(pier.p1_enu_m[0] + nx * ht, pier.p1_enu_m[1] + ny * ht),
            rot_xy(pier.p0_enu_m[0] + nx * ht, pier.p0_enu_m[1] + ny * ht),
        ];
        push_box_prism_enu(
            &mut verts,
            &mut idxs,
            &fp_web,
            z0,
            z_top,
            [0.45, 0.72, 0.96, 0.34],
            16.0,
        );

        // Two end Special Boundary Element (SBE) confinement cages
        let sbe_col = if pier.is_compliant {
            [0.16_f32, 0.90, 0.60, 0.78]
        } else {
            [1.0_f32, 0.36, 0.24, 0.84]
        };
        let sbe_ht = ht * 1.18;
        let sbe_len = pier.sbe_length_m.min(len * 0.42);
        for (a_xy, b_xy) in [
            (
                pier.p0_enu_m,
                [pier.p0_enu_m[0] + ux * sbe_len, pier.p0_enu_m[1] + uy * sbe_len],
            ),
            (
                [pier.p1_enu_m[0] - ux * sbe_len, pier.p1_enu_m[1] - uy * sbe_len],
                pier.p1_enu_m,
            ),
        ] {
            let fp_sbe = [
                rot_xy(a_xy[0] - nx * sbe_ht, a_xy[1] - ny * sbe_ht),
                rot_xy(b_xy[0] - nx * sbe_ht, b_xy[1] - ny * sbe_ht),
                rot_xy(b_xy[0] + nx * sbe_ht, b_xy[1] + ny * sbe_ht),
                rot_xy(a_xy[0] + nx * sbe_ht, a_xy[1] + ny * sbe_ht),
            ];
            push_box_prism_enu(&mut verts, &mut idxs, &fp_sbe, z0, z_sbe, sbe_col, 16.0);
        }
    }

    // 2. Per-story Coupling Beams & Diagonal X-Cage reinforcement struts
    for cb in &rep.coupling_beams_3d {
        let dx = cb.p1_enu_m[0] - cb.p0_enu_m[0];
        let dy = cb.p1_enu_m[1] - cb.p0_enu_m[1];
        let len = dx.hypot(dy).max(0.4);
        let nx = -dy / len;
        let ny = dx / len;
        let hw = cb.width_m * 0.48;
        let z_top = cb.p0_enu_m[2] as f32;
        let z_bot = z_top - cb.depth_m as f32;
        let fp_cb = [
            rot_xy(cb.p0_enu_m[0] - nx * hw, cb.p0_enu_m[1] - ny * hw),
            rot_xy(cb.p1_enu_m[0] - nx * hw, cb.p1_enu_m[1] - ny * hw),
            rot_xy(cb.p1_enu_m[0] + nx * hw, cb.p1_enu_m[1] + ny * hw),
            rot_xy(cb.p0_enu_m[0] + nx * hw, cb.p0_enu_m[1] + ny * hw),
        ];
        push_box_prism_enu(
            &mut verts,
            &mut idxs,
            &fp_cb,
            z_bot,
            z_top,
            [0.95, 0.78, 0.24, 0.36],
            16.0,
        );

        let diag_col = if cb.coupling_dcr <= 1.0 {
            [0.14_f32, 0.86, 0.98, 0.92]
        } else {
            [1.0_f32, 0.28, 0.24, 0.94]
        };
        let z_d0 = cb.p0_enu_m[2] - cb.depth_m * 0.88;
        let z_d1 = cb.p0_enu_m[2] - cb.depth_m * 0.12;
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            rot_enu([cb.p0_enu_m[0], cb.p0_enu_m[1], z_d0]),
            rot_enu([cb.p1_enu_m[0], cb.p1_enu_m[1], z_d1]),
            0.16,
            0.16,
            diag_col,
            (cb.coupling_dcr as f32).clamp(0.1, 1.0),
            16.0,
        );
        if cb.is_diagonal_x_cage {
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                rot_enu([cb.p0_enu_m[0], cb.p0_enu_m[1], z_d1]),
                rot_enu([cb.p1_enu_m[0], cb.p1_enu_m[1], z_d0]),
                0.16,
                0.16,
                diag_col,
                (cb.coupling_dcr as f32).clamp(0.1, 1.0),
                16.0,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.4` Steel Seismic Connection Joint Plates, Panel Zones & Bolt Pins (`material_kind = 17.0`).
pub struct ConnectionGpuInput<'a> {
    pub report: &'a crate::core::connection_studio::ConnectionStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU steel end-plate / shear-tab boxes, column panel-zone halos,
/// and high-strength bolt pin clusters (`material_kind = 17.0`, 0% raster).
pub fn build_rtc_connection_mesh(input: &ConnectionGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.joints_3d.len() * 48 + rep.bolts_3d.len() * 16);
    let mut idxs = Vec::with_capacity(rep.joints_3d.len() * 72 + rep.bolts_3d.len() * 24);

    // 1. Beam-column joint plates & panel zone envelopes
    for j in &rep.joints_3d {
        let (col, sev) = if !j.is_compliant {
            ([1.0_f32, 0.26, 0.24, 0.94], 0.95_f32)
        } else if j.doubler_required {
            ([1.0_f32, 0.70, 0.16, 0.90], 0.65_f32)
        } else {
            ([0.16_f32, 0.88, 0.96, 0.88], 0.30_f32)
        };
        let hw = j.plate_width_m * 0.65;
        let ht = j.plate_thick_m.max(0.08);
        let fp = [
            rot_xy(j.pos_enu_m[0] - ht, j.pos_enu_m[1] - hw),
            rot_xy(j.pos_enu_m[0] + ht, j.pos_enu_m[1] - hw),
            rot_xy(j.pos_enu_m[0] + ht, j.pos_enu_m[1] + hw),
            rot_xy(j.pos_enu_m[0] - ht, j.pos_enu_m[1] + hw),
        ];
        let z0 = (j.pos_enu_m[2] - j.plate_height_m * 0.5) as f32;
        let z1 = (j.pos_enu_m[2] + j.plate_height_m * 0.5) as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 17.0);

        let cxy = rot_xy(j.pos_enu_m[0], j.pos_enu_m[1]);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, j.pos_enu_m[2] as f32],
            0.22,
            col,
            sev,
            17.0,
        );
    }

    // 2. High-strength bolt head beacons around primary joints
    for b in &rep.bolts_3d {
        let col = if b.is_tension_zone {
            [0.24_f32, 0.92, 1.0, 0.96]
        } else {
            [0.98_f32, 0.82, 0.24, 0.94]
        };
        let cxy = rot_xy(b.pos_enu_m[0], b.pos_enu_m[1]);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, b.pos_enu_m[2] as f32],
            (b.diameter_m as f32 * 2.2).clamp(0.05, 0.12),
            col,
            0.5,
            17.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.5` Post-Tensioned Girder Tendon Drape & Anchorage Blocks (`material_kind = 18.0`).
pub struct PrestressGpuInput<'a> {
    pub report: &'a crate::core::prestress_studio::PrestressStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU girder envelopes, parabolic/harped post-tensioning tendon ducts,
/// and live/dead anchorage blocks (`material_kind = 18.0`, 0% raster).
pub fn build_rtc_prestress_mesh(input: &PrestressGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.bays_3d.len() * 140 + rep.anchorages_3d.len() * 16);
    let mut idxs = Vec::with_capacity(rep.bays_3d.len() * 210 + rep.anchorages_3d.len() * 24);

    for bay in &rep.bays_3d {
        let dx = bay.p1_enu_m[0] - bay.p0_enu_m[0];
        let dy = bay.p1_enu_m[1] - bay.p0_enu_m[1];
        let len = dx.hypot(dy).max(0.5);
        let nx = -dy / len;
        let ny = dx / len;
        let hw = bay.width_m * 0.45;
        let z_top = bay.p0_enu_m[2] as f32;
        let z_bot = z_top - bay.depth_m as f32;
        let fp = [
            rot_xy(bay.p0_enu_m[0] - nx * hw, bay.p0_enu_m[1] - ny * hw),
            rot_xy(bay.p1_enu_m[0] - nx * hw, bay.p1_enu_m[1] - ny * hw),
            rot_xy(bay.p1_enu_m[0] + nx * hw, bay.p1_enu_m[1] + ny * hw),
            rot_xy(bay.p0_enu_m[0] + nx * hw, bay.p0_enu_m[1] + ny * hw),
        ];
        push_box_prism_enu(
            &mut verts,
            &mut idxs,
            &fp,
            z_bot,
            z_top,
            [0.56, 0.78, 0.96, 0.24],
            18.0,
        );

        let tendon_col = if bay.is_compliant {
            [1.0_f32, 0.78, 0.18, 0.95]
        } else {
            [1.0_f32, 0.30, 0.24, 0.95]
        };
        for seg in bay.tendon_pts_enu_m.windows(2) {
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                rot_enu(seg[0]),
                rot_enu(seg[1]),
                0.14,
                0.14,
                tendon_col,
                0.75,
                18.0,
            );
        }
    }

    for anc in &rep.anchorages_3d {
        let col = if anc.is_live_end {
            [0.14_f32, 0.90, 1.0, 0.96]
        } else {
            [0.98_f32, 0.56, 0.16, 0.94]
        };
        let p = rot_enu(anc.pos_enu_m);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [p[0] as f32, p[1] as f32, p[2] as f32],
            0.28,
            col,
            0.85,
            18.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.6` Composite Deck Strips & Headed Shear Studs (`material_kind = 19.0`).
pub struct CompositeGpuInput<'a> {
    pub report: &'a crate::core::composite_studio::CompositeStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU composite concrete-metal deck strips and headed shear stud pins
/// (`material_kind = 19.0`, 0% raster).
pub fn build_rtc_composite_mesh(input: &CompositeGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.bays_3d.len() * 32 + rep.studs_3d.len() * 16);
    let mut idxs = Vec::with_capacity(rep.bays_3d.len() * 48 + rep.studs_3d.len() * 24);

    for bay in &rep.bays_3d {
        let dx = bay.p1_enu_m[0] - bay.p0_enu_m[0];
        let dy = bay.p1_enu_m[1] - bay.p0_enu_m[1];
        let len = dx.hypot(dy).max(0.5);
        let nx = -dy / len;
        let ny = dx / len;
        let hw = bay.eff_width_m * 0.45;
        let z0 = bay.p0_enu_m[2] as f32;
        let z1 = z0 + bay.slab_thick_m as f32;
        let col = if bay.is_compliant {
            [0.14_f32, 0.84, 0.72, 0.36]
        } else {
            [1.0_f32, 0.38, 0.24, 0.44]
        };
        let fp = [
            rot_xy(bay.p0_enu_m[0] - nx * hw, bay.p0_enu_m[1] - ny * hw),
            rot_xy(bay.p1_enu_m[0] - nx * hw, bay.p1_enu_m[1] - ny * hw),
            rot_xy(bay.p1_enu_m[0] + nx * hw, bay.p1_enu_m[1] + ny * hw),
            rot_xy(bay.p0_enu_m[0] + nx * hw, bay.p0_enu_m[1] + ny * hw),
        ];
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 19.0);
    }

    for st in &rep.studs_3d {
        let cxy = rot_xy(st.pos_enu_m[0], st.pos_enu_m[1]);
        let col = if st.is_double_rib {
            [1.0_f32, 0.78, 0.16, 0.96]
        } else {
            [0.24_f32, 0.92, 1.0, 0.94]
        };
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, st.pos_enu_m[2] as f32],
            (st.height_m as f32 * 0.8).clamp(0.08, 0.16),
            col,
            0.55,
            19.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.7` Structural Reliability `FORM/SORM` Member Beta & Hotspots (`material_kind = 20.0`).
pub struct ReliabilityGpuInput<'a> {
    pub report: &'a crate::core::reliability_studio::ReliabilityStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU structural reliability member contours & critical beta hotspot beacons
/// (`material_kind = 20.0`, 0% raster).
pub fn build_rtc_reliability_mesh(input: &ReliabilityGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let target = rep.config.target_beta;
    let mut verts = Vec::with_capacity(rep.members_3d.len() * 24 + rep.hotspots_3d.len() * 16);
    let mut idxs = Vec::with_capacity(rep.members_3d.len() * 36 + rep.hotspots_3d.len() * 24);

    for m in &rep.members_3d {
        let p0_xy = rot_xy(m.p0_enu_m[0], m.p0_enu_m[1]);
        let p1_xy = rot_xy(m.p1_enu_m[0], m.p1_enu_m[1]);
        let (col, severity) = if m.is_below_target {
            ([1.0_f32, 0.22, 0.28, 0.92], 0.95_f32)
        } else if m.beta_index < target + 0.5 {
            ([1.0_f32, 0.72, 0.16, 0.86], 0.55_f32)
        } else {
            ([0.16_f32, 0.88, 0.68, 0.78], 0.25_f32)
        };
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            [p0_xy[0], p0_xy[1], m.p0_enu_m[2]],
            [p1_xy[0], p1_xy[1], m.p1_enu_m[2]],
            0.22,
            0.22,
            col,
            severity,
            20.0,
        );
    }

    for hs in &rep.hotspots_3d {
        let cxy = rot_xy(hs.pos_enu_m[0], hs.pos_enu_m[1]);
        let (col, severity) = if hs.is_critical {
            ([1.0_f32, 0.20, 0.26, 0.96], 0.98_f32)
        } else {
            ([1.0_f32, 0.76, 0.18, 0.92], 0.58_f32)
        };
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, hs.pos_enu_m[2] as f32],
            if hs.is_critical { 0.42 } else { 0.28 },
            col,
            severity,
            20.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.8` Deep Foundation Pile Group, Pile Caps & Winkler Springs (`material_kind = 21.0`).
pub struct FoundationGpuInput<'a> {
    pub report: &'a crate::core::foundation_studio::FoundationStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU deep foundation pile caps, subsurface pile shafts, and 6-DOF Winkler spring nodes
/// (`material_kind = 21.0`, 0% raster).
pub fn build_rtc_foundation_mesh(input: &FoundationGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let mut verts = Vec::with_capacity(
        rep.caps_3d.len() * 32 + rep.piles_3d.len() * 24 + rep.springs_3d.len() * 16,
    );
    let mut idxs = Vec::with_capacity(
        rep.caps_3d.len() * 48 + rep.piles_3d.len() * 36 + rep.springs_3d.len() * 24,
    );

    for cap in &rep.caps_3d {
        let hw = cap.width_m * 0.5;
        let hl = cap.length_m * 0.5;
        let cx = cap.center_enu_m[0];
        let cy = cap.center_enu_m[1];
        let z0 = (cap.center_enu_m[2] - cap.thickness_m * 0.5) as f32;
        let z1 = (cap.center_enu_m[2] + cap.thickness_m * 0.5) as f32;
        let col = if cap.is_compliant {
            [0.18_f32, 0.78, 0.56, 0.44]
        } else {
            [1.0_f32, 0.28, 0.24, 0.52]
        };
        let fp = [
            rot_xy(cx - hw, cy - hl),
            rot_xy(cx + hw, cy - hl),
            rot_xy(cx + hw, cy + hl),
            rot_xy(cx - hw, cy + hl),
        ];
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 21.0);
    }

    for pile in &rep.piles_3d {
        let top_xy = rot_xy(pile.top_enu_m[0], pile.top_enu_m[1]);
        let tip_xy = rot_xy(pile.tip_enu_m[0], pile.tip_enu_m[1]);
        let (col, severity) = if !pile.is_safe {
            ([1.0_f32, 0.20, 0.26, 0.94], 0.95_f32)
        } else if pile.is_uplift {
            ([0.22_f32, 0.68, 1.0, 0.88], 0.60_f32)
        } else {
            ([0.14_f32, 0.86, 0.74, 0.84], 0.35_f32)
        };
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            [top_xy[0], top_xy[1], pile.top_enu_m[2]],
            [tip_xy[0], tip_xy[1], pile.tip_enu_m[2]],
            pile.diameter_m,
            pile.diameter_m,
            col,
            severity,
            21.0,
        );
    }

    for sp in &rep.springs_3d {
        let cxy = rot_xy(sp.pos_enu_m[0], sp.pos_enu_m[1]);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cxy[0] as f32, cxy[1] as f32, sp.pos_enu_m[2] as f32],
            0.24,
            [0.98_f32, 0.78, 0.22, 0.90],
            0.50,
            21.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.4.9` 4D/5D/6D Construction Sequence & Slewing Crane (`material_kind = 22.0`).
pub struct ConstructionLcaGpuInput<'a> {
    pub report: &'a crate::core::construction_lca_studio::ConstructionLcaStudioReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU 4D story progress prisms & slewing tower crane mast/jib
/// (`material_kind = 22.0`, 0% raster).
pub fn build_rtc_construction_lca_mesh(input: &ConstructionLcaGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.story_zones_3d.len() * 32 + 64);
    let mut idxs = Vec::with_capacity(rep.story_zones_3d.len() * 48 + 96);

    for z in &rep.story_zones_3d {
        let ratio = (z.completion_pct / 100.0).clamp(0.18, 1.0);
        let z0 = z.min_enu_m[2] as f32;
        let z1 = z0 + ((z.max_enu_m[2] - z.min_enu_m[2]) * ratio) as f32;
        let col = if z.completion_pct >= 99.5 {
            [0.14_f32, 0.84, 0.62, 0.42]
        } else if z.completion_pct > 0.5 {
            [1.0_f32, 0.68, 0.14, 0.56]
        } else {
            [0.22_f32, 0.64, 1.0, 0.22]
        };
        let fp = [
            rot_xy(z.min_enu_m[0], z.min_enu_m[1]),
            rot_xy(z.max_enu_m[0], z.min_enu_m[1]),
            rot_xy(z.max_enu_m[0], z.max_enu_m[1]),
            rot_xy(z.min_enu_m[0], z.max_enu_m[1]),
        ];
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 22.0);
    }

    // Tower crane mast & slewing jib
    let c = &rep.crane_3d;
    let bxy = rot_xy(c.base_enu_m[0], c.base_enu_m[1]);
    let mast_top = [bxy[0], bxy[1], c.base_enu_m[2] + c.mast_height_m];
    let jib_ang = (c.slew_deg + input.heading_deg).to_radians();
    let jib_tip = [
        bxy[0] + c.jib_length_m * jib_ang.cos(),
        bxy[1] + c.jib_length_m * jib_ang.sin(),
        mast_top[2],
    ];
    let crane_col = [1.0_f32, 0.82, 0.12, 0.94];
    push_animated_flow_strut_enu(
        &mut verts,
        &mut idxs,
        [bxy[0], bxy[1], c.base_enu_m[2]],
        mast_top,
        0.9,
        0.9,
        crane_col,
        0.65,
        22.0,
    );
    push_animated_flow_strut_enu(
        &mut verts,
        &mut idxs,
        mast_top,
        jib_tip,
        0.7,
        0.7,
        crane_col,
        0.80,
        22.0,
    );
    push_octahedron_beacon_enu(
        &mut verts,
        &mut idxs,
        [jib_tip[0] as f32, jib_tip[1] as f32, (jib_tip[2] - 2.2) as f32],
        0.55,
        [1.0_f32, 0.42, 0.16, 0.96],
        0.90,
        22.0,
    );

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.5.6` Site Zoning & 3D Buildable Envelope + Sun Path (`material_kind = 23.0`).
pub struct ZoningEnvelopeGpuInput<'a> {
    pub report: &'a crate::core::zoning_agent::SiteZoningReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU Site Zoning Buildable Envelope prisms, wireframe setback cages,
/// and analytical diurnal Sun Path arc + active solar beacon (`material_kind = 23.0`, 0% raster).
pub fn build_rtc_zoning_envelope_mesh(input: &ZoningEnvelopeGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_3 = |p: [f64; 3]| -> [f64; 3] {
        let xy = rot_xy(p[0], p[1]);
        [xy[0], xy[1], p[2]]
    };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.envelope_prisms_3d.len() * 64 + 128);
    let mut idxs = Vec::with_capacity(rep.envelope_prisms_3d.len() * 96 + 192);

    for p in &rep.envelope_prisms_3d {
        let (fill_col, edge_col) = match p.tier_kind {
            0 => (
                [0.24_f32, 0.42, 0.56, 0.34],
                [0.36_f32, 0.78, 0.96, 0.88],
            ),
            1 => (
                [0.14_f32, 0.72, 0.88, 0.24],
                [0.26_f32, 0.88, 1.00, 0.92],
            ),
            2 => (
                [0.16_f32, 0.84, 0.64, 0.20],
                [0.22_f32, 0.95, 0.72, 0.94],
            ),
            _ => (
                [0.94_f32, 0.24, 0.24, 0.26],
                [1.00_f32, 0.36, 0.32, 0.96],
            ),
        };
        let fp = [
            rot_xy(p.min_enu_m[0], p.min_enu_m[1]),
            rot_xy(p.max_enu_m[0], p.min_enu_m[1]),
            rot_xy(p.max_enu_m[0], p.max_enu_m[1]),
            rot_xy(p.min_enu_m[0], p.max_enu_m[1]),
        ];
        let z0 = p.min_enu_m[2] as f32;
        let z1 = p.max_enu_m[2] as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, fill_col, 23.0);

        let corners_bot = [
            [fp[0][0], fp[0][1], p.min_enu_m[2]],
            [fp[1][0], fp[1][1], p.min_enu_m[2]],
            [fp[2][0], fp[2][1], p.min_enu_m[2]],
            [fp[3][0], fp[3][1], p.min_enu_m[2]],
        ];
        let corners_top = [
            [fp[0][0], fp[0][1], p.max_enu_m[2]],
            [fp[1][0], fp[1][1], p.max_enu_m[2]],
            [fp[2][0], fp[2][1], p.max_enu_m[2]],
            [fp[3][0], fp[3][1], p.max_enu_m[2]],
        ];
        let edge_r = if p.tier_kind == 0 { 0.16 } else { 0.22 };
        for i in 0..4 {
            let next = (i + 1) % 4;
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                corners_top[i],
                corners_top[next],
                edge_r,
                edge_r,
                edge_col,
                0.75,
                23.0,
            );
            if p.tier_kind > 0 {
                push_animated_flow_strut_enu(
                    &mut verts,
                    &mut idxs,
                    corners_bot[i],
                    corners_top[i],
                    edge_r,
                    edge_r,
                    edge_col,
                    0.65,
                    23.0,
                );
            }
        }
    }

    if rep.config.show_sun_path && rep.sun_path_arc_3d.len() >= 2 {
        let arc_col = [1.0_f32, 0.80, 0.24, 0.90];
        for win in rep.sun_path_arc_3d.windows(2) {
            push_animated_flow_strut_enu(
                &mut verts,
                &mut idxs,
                rot_3(win[0].enu_pos_m),
                rot_3(win[1].enu_pos_m),
                0.35,
                0.35,
                arc_col,
                0.85,
                23.0,
            );
        }
        let sun_p = rot_3(rep.active_sun_pos_3d);
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [sun_p[0] as f32, sun_p[1] as f32, sun_p[2] as f32],
            2.1,
            [1.0_f32, 0.88, 0.28, 0.98],
            0.95,
            23.0,
        );
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            sun_p,
            [0.0, 0.0, 0.5],
            0.18,
            0.18,
            [1.0_f32, 0.84, 0.36, 0.42],
            0.60,
            23.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.5.7` Spatial Program Stacked & Packed 3D Space Blocks (`material_kind = 24.0`).
pub struct SpatialProgramGpuInput<'a> {
    pub report: &'a crate::core::program_agent::SpatialProgramReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU department-colored stacked & packed space blocks (`material_kind = 24.0`, 0% raster).
pub fn build_rtc_spatial_program_mesh(input: &SpatialProgramGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let rep = input.report;
    let mut verts = Vec::with_capacity(rep.packed_blocks_3d.len() * 48);
    let mut idxs = Vec::with_capacity(rep.packed_blocks_3d.len() * 72);

    for blk in &rep.packed_blocks_3d {
        let is_focused = rep
            .config
            .selected_story_filter
            .is_none_or(|f| f == blk.story_index);
        let mut col = blk.color_rgba;
        if !is_focused {
            col[3] = 0.14;
        }
        let fp = [
            rot_xy(blk.min_enu_m[0], blk.min_enu_m[1]),
            rot_xy(blk.max_enu_m[0], blk.min_enu_m[1]),
            rot_xy(blk.max_enu_m[0], blk.max_enu_m[1]),
            rot_xy(blk.min_enu_m[0], blk.max_enu_m[1]),
        ];
        let z0 = blk.min_enu_m[2] as f32;
        let z1 = blk.max_enu_m[2] as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 24.0);

        if is_focused {
            let rim_col = [
                (col[0] + 0.18).min(1.0),
                (col[1] + 0.18).min(1.0),
                (col[2] + 0.18).min(1.0),
                0.88,
            ];
            let top_pts = [
                [fp[0][0], fp[0][1], blk.max_enu_m[2]],
                [fp[1][0], fp[1][1], blk.max_enu_m[2]],
                [fp[2][0], fp[2][1], blk.max_enu_m[2]],
                [fp[3][0], fp[3][1], blk.max_enu_m[2]],
            ];
            for i in 0..4 {
                let next = (i + 1) % 4;
                push_animated_flow_strut_enu(
                    &mut verts,
                    &mut idxs,
                    top_pts[i],
                    top_pts[next],
                    0.09,
                    0.09,
                    rim_col,
                    0.55,
                    24.0,
                );
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.5.8` Multi-Option Massing Explorer (`material_kind = 25.0`).
pub struct MassingStudyGpuInput<'a> {
    pub report: &'a crate::core::massing_agent::MassingStudyReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU architectural massing tiers, story floor-plate ribbons, shear-wall core,
/// optional structural grid preview struts, and roof EigenGate ARI beacon (`material_kind = 25.0`, 0% raster).
pub fn build_rtc_massing_study_mesh(input: &MassingStudyGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let Some(opt) = input.report.active_option() else {
        return GpuMeshPayload::default();
    };
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let mut verts = Vec::with_capacity(opt.blocks_3d.len() * 64 + opt.stories * 32);
    let mut idxs = Vec::with_capacity(opt.blocks_3d.len() * 96 + opt.stories * 48);
    let story_h = input.report.story_height_m.clamp(2.8, 6.0);

    for blk in &opt.blocks_3d {
        let fp = [
            rot_xy(blk.min_enu_m[0], blk.min_enu_m[1]),
            rot_xy(blk.max_enu_m[0], blk.min_enu_m[1]),
            rot_xy(blk.max_enu_m[0], blk.max_enu_m[1]),
            rot_xy(blk.min_enu_m[0], blk.max_enu_m[1]),
        ];
        let z0 = blk.min_enu_m[2] as f32;
        let z1 = blk.max_enu_m[2] as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, blk.color_rgba, 25.0);

        let rim_col = if blk.is_core {
            [0.92, 0.96, 1.0, 0.90]
        } else {
            [
                (blk.color_rgba[0] + 0.22).min(1.0),
                (blk.color_rgba[1] + 0.22).min(1.0),
                (blk.color_rgba[2] + 0.22).min(1.0),
                0.86,
            ]
        };

        // Render clean horizontal floor-plate outline ribbons at every story slice inside the block
        let end_s = if blk.is_core { opt.stories } else { blk.end_story };
        let start_s = if blk.is_core { 1 } else { blk.start_story + 1 };
        for s in start_s..=end_s {
            let sz = (s as f64) * story_h;
            if sz > blk.max_enu_m[2] + 0.05 {
                break;
            }
            let pts = [
                [fp[0][0], fp[0][1], sz],
                [fp[1][0], fp[1][1], sz],
                [fp[2][0], fp[2][1], sz],
                [fp[3][0], fp[3][1], sz],
            ];
            for i in 0..4 {
                let next = (i + 1) % 4;
                push_animated_flow_strut_enu(
                    &mut verts,
                    &mut idxs,
                    pts[i],
                    pts[next],
                    if s == end_s { 0.14 } else { 0.07 },
                    if s == end_s { 0.14 } else { 0.07 },
                    rim_col,
                    0.45 + (s as f32) * 0.05,
                    25.0,
                );
            }
        }
    }

    // Optional structural grid preview columns along base bay grid
    if input.report.config.show_structural_grid_preview {
        let bay_x = input.report.config.bay_x_m.clamp(4.8, 10.8);
        let bay_y = input.report.config.bay_y_m.clamp(4.8, 10.8);
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for b in opt.blocks_3d.iter().filter(|b| !b.is_core && b.start_story == 0) {
            min_x = min_x.min(b.min_enu_m[0]);
            max_x = max_x.max(b.max_enu_m[0]);
            min_y = min_y.min(b.min_enu_m[1]);
            max_y = max_y.max(b.max_enu_m[1]);
        }
        if min_x.is_finite() {
            let nx = (((max_x - min_x) / bay_x).round() as usize).clamp(1, 12);
            let ny = (((max_y - min_y) / bay_y).round() as usize).clamp(1, 12);
            let col_col = [0.95, 0.97, 1.0, 0.65];
            let podium_top = (opt.podium_stories.max(1) as f64) * story_h;
            for ix in 0..=nx {
                let xm = min_x + (ix as f64) * ((max_x - min_x) / (nx as f64));
                for iy in 0..=ny {
                    let ym = min_y + (iy as f64) * ((max_y - min_y) / (ny as f64));
                    let p_rot = rot_xy(xm, ym);
                    push_animated_flow_strut_enu(
                        &mut verts,
                        &mut idxs,
                        [p_rot[0], p_rot[1], 0.0],
                        [p_rot[0], p_rot[1], podium_top],
                        0.12,
                        0.12,
                        col_col,
                        0.3,
                        25.0,
                    );
                }
            }
        }
    }

    // Roof crown EigenGate ARI Beacon
    let ari_col = if opt.estimated_eigengate_ari >= 0.78 {
        [0.13, 0.84, 0.56, 0.95]
    } else if opt.estimated_eigengate_ari >= 0.65 {
        [0.98, 0.72, 0.16, 0.95]
    } else {
        [0.94, 0.30, 0.30, 0.95]
    };
    let crown_z = (opt.total_height_m + 3.2) as f32;
    push_octahedron_beacon_enu(&mut verts, &mut idxs, [0.0, 0.0, crown_z], 1.15, ari_col, 0.45, 25.0);

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.6.1` 3D Solar Irradiation, Shadow & OTTV Heatmap (`material_kind = 26.0`).
pub struct SolarEnvelopeGpuInput<'a> {
    pub report: &'a crate::core::solar_envelope::SolarEnvelopeReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU thermal irradiance facade/roof heatmap panels, cast ground shadows,
/// and incoming solar vector beam (`material_kind = 26.0`, 0% raster).
pub fn build_rtc_solar_envelope_mesh(input: &SolarEnvelopeGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rep = input.report;
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };
    let rot_n = |n: [f32; 3]| -> [f32; 3] {
        let nx = (n[0] as f64) * cr - (n[1] as f64) * sr;
        let ny = (n[0] as f64) * sr + (n[1] as f64) * cr;
        [nx as f32, ny as f32, n[2]]
    };

    let mut verts = Vec::with_capacity(rep.heatmap_panels_3d.len() * 4 + 32);
    let mut idxs = Vec::with_capacity(rep.heatmap_panels_3d.len() * 6 + 48);

    for p in &rep.heatmap_panels_3d {
        let base = verts.len() as u32;
        let norm = rot_n(p.normal_enu);
        let phase = (p.story_index as f32) * 0.25 + p.intensity_norm;
        for c in p.corners_enu_m {
            let rxy = rot_xy(c[0], c[1]);
            verts.push(GpuEarthVertex {
                pos: [rxy[0] as f32, rxy[1] as f32, c[2] as f32],
                normal: norm,
                color: p.color_rgba,
                meta: [26.0, p.intensity_norm, 1.0, phase],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    if rep.config.show_shadow_polygon {
        let shadow_col = [0.05_f32, 0.08, 0.14, 0.52];
        for sq in &rep.shadow_quads_3d {
            let base = verts.len() as u32;
            for c in sq.corners_enu_m {
                let rxy = rot_xy(c[0], c[1]);
                verts.push(GpuEarthVertex {
                    pos: [rxy[0] as f32, rxy[1] as f32, c[2] as f32],
                    normal: [0.0, 0.0, 1.0],
                    color: shadow_col,
                    meta: [26.0, 0.05, 1.0, 0.0],
                });
            }
            idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    // Incoming solar beam indicator toward building crown
    if rep.sun_altitude_deg > 2.5 {
        let beam_start = [
            rep.sun_dir_enu[0] * 38.0,
            rep.sun_dir_enu[1] * 38.0,
            rep.building_height_m * 0.6 + rep.sun_dir_enu[2] * 38.0,
        ];
        let b0 = rot_xy(beam_start[0], beam_start[1]);
        let roof_mid = [
            0.5 * (rep.min_enu_xy_m[0] + rep.max_enu_xy_m[0]),
            0.5 * (rep.min_enu_xy_m[1] + rep.max_enu_xy_m[1]),
        ];
        let rc = rot_xy(roof_mid[0], roof_mid[1]);
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            [b0[0], b0[1], beam_start[2]],
            [rc[0], rc[1], rep.building_height_m + 0.5],
            0.22,
            0.22,
            [1.0, 0.85, 0.25, 0.90],
            0.8,
            26.0,
        );
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [b0[0] as f32, b0[1] as f32, beam_start[2] as f32],
            1.4,
            [1.0, 0.88, 0.30, 0.95],
            0.65,
            26.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.6.4` Interior Daylight Autonomy & Work-Plane Lux Grid (`material_kind = 27.0`).
pub struct DaylightInteriorGpuInput<'a> {
    pub report: &'a crate::core::daylight_interior::DaylightInteriorReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU interior work-plane lux heatmap cells, perimeter rails,
/// and a LEED v4.1 daylight credit status beacon (`material_kind = 27.0`, 0% raster).
pub fn build_rtc_daylight_interior_mesh(input: &DaylightInteriorGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rep = input.report;
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let mut verts = Vec::with_capacity(rep.cells_3d.len() * 4 + 48);
    let mut idxs = Vec::with_capacity(rep.cells_3d.len() * 6 + 64);

    for cell in &rep.cells_3d {
        let base = verts.len() as u32;
        let norm_lux = (cell.mean_lux / 1200.0).clamp(0.05, 1.0) as f32;
        let phase = (cell.ix as f32) * 0.22 + (cell.iy as f32) * 0.17;
        for c in cell.corners_enu_m {
            let rxy = rot_xy(c[0], c[1]);
            verts.push(GpuEarthVertex {
                pos: [rxy[0] as f32, rxy[1] as f32, c[2] as f32],
                normal: [0.0, 0.0, 1.0],
                color: cell.color_rgba,
                meta: [27.0, norm_lux, 1.0, phase],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let wz = rep.story_elev_m + rep.config.work_plane_height_m + 0.04;
    let corners = [
        [rep.min_enu_xy_m[0], rep.min_enu_xy_m[1]],
        [rep.max_enu_xy_m[0], rep.min_enu_xy_m[1]],
        [rep.max_enu_xy_m[0], rep.max_enu_xy_m[1]],
        [rep.min_enu_xy_m[0], rep.max_enu_xy_m[1]],
    ];
    let rim_col = if rep.en_17037_compliant {
        [0.16, 0.88, 0.56, 0.90]
    } else {
        [0.98, 0.68, 0.18, 0.90]
    };
    for i in 0..4 {
        let p0 = rot_xy(corners[i][0], corners[i][1]);
        let p1 = rot_xy(corners[(i + 1) % 4][0], corners[(i + 1) % 4][1]);
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            [p0[0], p0[1], wz],
            [p1[0], p1[1], wz],
            0.12,
            0.12,
            rim_col,
            0.4,
            27.0,
        );
    }

    let mid = rot_xy(
        0.5 * (rep.min_enu_xy_m[0] + rep.max_enu_xy_m[0]),
        0.5 * (rep.min_enu_xy_m[1] + rep.max_enu_xy_m[1]),
    );
    push_octahedron_beacon_enu(
        &mut verts,
        &mut idxs,
        [mid[0] as f32, mid[1] as f32, (wz + 1.45) as f32],
        0.95,
        rim_col,
        0.65,
        27.0,
    );

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.7.5` (`5/10` -> `v0.8.8`) 3D Building MEP Conduits, Risers & Plant (`material_kind = 31.0`).
#[derive(Clone, Copy)]
pub struct MepSystemsGpuInput<'a> {
    pub report: &'a crate::core::mep_engine::MepSystemsReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU MEP ducts, plumbing headers, cable trays, NFPA 13 sprinkler mains,
/// vertical core risers, and rooftop/ground plant equipment (`material_kind = 31.0`, 0% raster).
pub fn build_rtc_mep_systems_mesh(input: &MepSystemsGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::mep_engine::MepDiscipline;

    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rep = input.report;
    let cfg = &rep.config;
    let is_disc_visible = |disc: MepDiscipline| match disc {
        MepDiscipline::Hvac => cfg.show_hvac,
        MepDiscipline::Plumbing => cfg.show_plumbing,
        MepDiscipline::Electrical => cfg.show_electrical,
        MepDiscipline::FireSprinkler => cfg.show_fire,
    };

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_enu = |p: [f64; 3]| -> [f64; 3] {
        [p[0] * cr - p[1] * sr, p[0] * sr + p[1] * cr, p[2]]
    };

    let mut verts = Vec::with_capacity(2_048);
    let mut idxs = Vec::with_capacity(3_072);

    for seg in &rep.segments_3d {
        if !is_disc_visible(seg.discipline) {
            continue;
        }
        let col = seg.discipline.rgba();
        let p0 = rot_enu(seg.start_enu_m);
        let p1 = rot_enu(seg.end_enu_m);
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            p0,
            p1,
            seg.width_m,
            seg.height_m,
            col,
            seg.discipline.discipline_code(),
            31.0,
        );
    }

    for eq in &rep.equipment_3d {
        if !is_disc_visible(eq.discipline) {
            continue;
        }
        let col = eq.discipline.rgba();
        let c = rot_enu(eq.center_enu_m);
        let hx = eq.size_enu_m[0] * 0.5;
        let hy = eq.size_enu_m[1] * 0.5;
        let rot_pt = |[lx, ly]: [f64; 2]| [c[0] + lx * cr - ly * sr, c[1] + lx * sr + ly * cr];
        let fp: [[f64; 2]; 4] = [
            rot_pt([-hx, -hy]),
            rot_pt([hx, -hy]),
            rot_pt([hx, hy]),
            rot_pt([-hx, hy]),
        ];
        let z0 = (c[2] - eq.size_enu_m[2] * 0.5) as f32;
        let z1 = (c[2] + eq.size_enu_m[2] * 0.5) as f32;
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 31.0);
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.7.6` (`6/10` -> `v0.8.8`) Unified 3D Clash Beacons (`material_kind = 32.0`).
#[derive(Clone, Copy)]
pub struct ClashGuardrailGpuInput<'a> {
    pub report: &'a crate::core::clash_engine::SpatialClashReport,
    pub heading_deg: f64,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU pulsing clash octahedron beacons & interference highlight volumes (`material_kind = 32.0`).
pub fn build_rtc_clash_guardrail_mesh(input: &ClashGuardrailGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::clash_engine::SpatialClashSeverity;

    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rep = input.report;
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());

    let mut verts = Vec::with_capacity(1_024);
    let mut idxs = Vec::with_capacity(1_536);

    for (idx, clash) in rep.clashes.iter().enumerate() {
        if rep.config.show_hard_only && clash.severity != SpatialClashSeverity::HardClash {
            continue;
        }
        let cx = clash.center_enu_m[0] * cr - clash.center_enu_m[1] * sr;
        let cy = clash.center_enu_m[0] * sr + clash.center_enu_m[1] * cr;
        let cz = clash.center_enu_m[2];
        let rgba = clash.severity.rgba();
        let beacon_r = match clash.severity {
            SpatialClashSeverity::HardClash => 0.42_f32,
            SpatialClashSeverity::ClearanceWarning => 0.30_f32,
            SpatialClashSeverity::SleeveAdvisory => 0.22_f32,
        };
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cx as f32, cy as f32, cz as f32],
            beacon_r,
            rgba,
            clash.severity.severity_norm(),
            32.0,
        );

        let hx = (clash.overlap_size_enu_m[0] * 0.5).clamp(0.10, 0.85);
        let hy = (clash.overlap_size_enu_m[1] * 0.5).clamp(0.10, 0.85);
        let hz = (clash.overlap_size_enu_m[2] * 0.5).clamp(0.10, 0.65);
        let rot_pt = |[lx, ly]: [f64; 2]| [cx + lx * cr - ly * sr, cy + lx * sr + ly * cr];
        let fp: [[f64; 2]; 4] = [
            rot_pt([-hx, -hy]),
            rot_pt([hx, -hy]),
            rot_pt([hx, hy]),
            rot_pt([-hx, hy]),
        ];
        let box_col = [rgba[0], rgba[1], rgba[2], (rgba[3] * 0.45).clamp(0.25, 0.60)];
        let mut v_start = verts.len();
        push_box_prism_enu(
            &mut verts,
            &mut idxs,
            &fp,
            (cz - hz) as f32,
            (cz + hz) as f32,
            box_col,
            32.0,
        );
        for v in &mut verts[v_start..] {
            v.meta[1] = clash.severity.severity_norm();
            v.meta[3] = (idx as f32) * 0.7;
        }
        let _ = &mut v_start;
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.8.7.7` (`7/10` -> `v0.8.8`) Subsurface Urban Utilities (`material_kind = 33.0`).
#[derive(Clone, Copy)]
pub struct UrbanUtilitiesGpuInput<'a> {
    pub report: &'a crate::core::gis::UrbanUtilitiesReport,
    pub visible: bool,
}

/// Builds 3D Pure WebGPU road-following potable water mains, sanitary/storm sewers, MV power
/// conduits, lateral service drops, and municipal plant stations (`material_kind = 33.0`).
pub fn build_rtc_urban_utilities_mesh(input: &UrbanUtilitiesGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::gis::UrbanUtilityDiscipline;

    if !input.visible {
        return GpuMeshPayload::default();
    }
    let rep = input.report;
    let cfg = &rep.config;
    let is_disc_visible = |disc: UrbanUtilityDiscipline| match disc {
        UrbanUtilityDiscipline::WaterSupply => cfg.show_water,
        UrbanUtilityDiscipline::SanitaryStormSewer => cfg.show_sewer,
        UrbanUtilityDiscipline::UndergroundPower => cfg.show_power,
    };

    let mut verts = Vec::with_capacity(rep.segments_3d.len() * 24 + rep.plants_3d.len() * 48);
    let mut idxs = Vec::with_capacity(rep.segments_3d.len() * 36 + rep.plants_3d.len() * 72);

    for (seg_idx, seg) in rep.segments_3d.iter().enumerate() {
        if !is_disc_visible(seg.discipline) {
            continue;
        }
        let mut rgba = seg.discipline.rgba();
        if seg.is_lateral {
            rgba[3] = 0.86;
        }
        let vis_diam = ((seg.diameter_mm * 0.001) * 1.45).clamp(0.24, 0.95);
        let v_start = verts.len();
        push_animated_flow_strut_enu(
            &mut verts,
            &mut idxs,
            seg.start_enu_m,
            seg.end_enu_m,
            vis_diam,
            vis_diam,
            rgba,
            seg.discipline.discipline_code(),
            33.0,
        );
        let phase_base = (seg_idx as f32) * 0.35;
        for v in &mut verts[v_start..] {
            v.meta[3] += phase_base;
        }
    }

    for (p_idx, plant) in rep.plants_3d.iter().enumerate() {
        if !is_disc_visible(plant.discipline) {
            continue;
        }
        let rgba = plant.discipline.rgba();
        let hx = plant.size_enu_m[0] * 0.5;
        let hy = plant.size_enu_m[1] * 0.5;
        let cx = plant.center_enu_m[0];
        let cy = plant.center_enu_m[1];
        let fp: [[f64; 2]; 4] = [
            [cx - hx, cy - hy],
            [cx + hx, cy - hy],
            [cx + hx, cy + hy],
            [cx - hx, cy + hy],
        ];
        let z0 = (plant.center_enu_m[2] - plant.size_enu_m[2] * 0.5) as f32;
        let z1 = (plant.center_enu_m[2] + plant.size_enu_m[2] * 0.5) as f32;
        let body_col = [rgba[0], rgba[1], rgba[2], 0.82];
        let v_start = verts.len();
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, body_col, 33.0);
        for v in &mut verts[v_start..] {
            v.meta[1] = plant.discipline.discipline_code();
            v.meta[3] = (p_idx as f32) * 0.9;
        }
        push_octahedron_beacon_enu(
            &mut verts,
            &mut idxs,
            [cx as f32, cy as f32, z1 + 1.4],
            1.15,
            rgba,
            plant.discipline.discipline_code(),
            33.0,
        );
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input parameters for realistic coastal ocean & river water surface rendering (`material_kind = 29.0`).
#[derive(Clone, Copy)]
pub struct CoastalWaterGpuInput<'a> {
    pub tin: &'a TinSurfaceMesh,
    pub sea_level_m: f32,
    pub visible: bool,
}

/// Builds the translucent 3D coastal ocean & river water mesh (`material_kind = 29.0`) around `input.tin`.
///
/// Each vertex encodes `[29.0, depth_m, 1.0, shore_phase]` in `meta` so `EARTH_WGSL` can synthesize
/// Beer-Lambert optical water depth absorption, multi-octave Gerstner ripples, and animated surf foam.
pub fn build_rtc_coastal_water_mesh(input: &CoastalWaterGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible || input.tin.points.is_empty() || input.tin.min_elevation >= input.sea_level_m {
        return GpuMeshPayload::default();
    }
    let tin = input.tin;
    let (ref_z, _) = tin.sample_elevation_and_slope(0.0, 0.0);
    let z_water_rel = input.sea_level_m - ref_z;

    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for p in &tin.points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    let skirt_m = 220.0_f32;
    let w_min_x = min_x - skirt_m;
    let w_max_x = max_x + skirt_m;
    let w_min_y = min_y - skirt_m;
    let w_max_y = max_y + skirt_m;
    let span_x = (w_max_x - w_min_x).max(10.0);
    let span_y = (w_max_y - w_min_y).max(10.0);

    let cols = 44usize;
    let rows = 44usize;
    let mut depths = Vec::with_capacity(cols * rows);
    let mut verts = Vec::with_capacity(cols * rows);

    for r in 0..rows {
        let v = r as f32 / (rows - 1) as f32;
        let wy = w_min_y + v * span_y;
        for c in 0..cols {
            let u = c as f32 / (cols - 1) as f32;
            let wx = w_min_x + u * span_x;
            let cx = wx.clamp(min_x, max_x);
            let cy = wy.clamp(min_y, max_y);
            let outside_dist = (wx - cx).hypot(wy - cy);
            let (sampled_z, _) = tin.sample_elevation_and_slope(cx, cy);
            let bed_z = if outside_dist <= 0.1 {
                sampled_z
            } else if sampled_z < input.sea_level_m + 1.2 {
                // Smooth bathymetry deepening into open ocean horizon outside coastal edges
                let t_far = (outside_dist / skirt_m).clamp(0.0, 1.0);
                sampled_z * (1.0 - t_far) + (-14.0) * t_far
            } else {
                // Dry highland edge: do not extend ocean beneath mountain cliffs
                sampled_z
            };
            let depth_m = (input.sea_level_m - bed_z).max(0.0);
            let shore_phase = (wx * 0.017 + wy * 0.013).sin() * 0.5 + 0.5;
            depths.push(depth_m);
            verts.push(GpuEarthVertex {
                pos: [wx, wy, z_water_rel],
                normal: [0.0, 0.0, 1.0],
                color: [0.06, 0.44, 0.62, 0.86],
                meta: [29.0, depth_m, 1.0, shore_phase],
            });
        }
    }

    let mut idxs = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            let i00 = r * cols + c;
            let i10 = r * cols + (c + 1);
            let i01 = (r + 1) * cols + c;
            let i11 = (r + 1) * cols + (c + 1);
            if depths[i00] > 0.01 || depths[i10] > 0.01 || depths[i01] > 0.01 {
                idxs.extend_from_slice(&[i00 as u32, i10 as u32, i01 as u32]);
            }
            if depths[i10] > 0.01 || depths[i11] > 0.01 || depths[i01] > 0.01 {
                idxs.extend_from_slice(&[i10 as u32, i11 as u32, i01 as u32]);
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input parameters for Cities: Skylines II dynamic building sun shadows & animated traffic.
#[derive(Clone, Copy)]
pub struct CityAmbienceGpuInput<'a> {
    pub city: &'a IfcxCityScene,
    pub tin: Option<&'a TinSurfaceMesh>,
    pub sea_level_m: f32,
    pub sun_dir_site: [f32; 3],
    pub time_secs: f32,
    pub visible: bool,
}

/// Builds translucent dynamic ground cast shadows and animated 3D traffic vehicles with emissive
/// headlights & taillights (`material_kind = 30.0`) along straight/curved roads and bridges.
pub fn build_rtc_city_ambience_mesh(input: &CityAmbienceGpuInput<'_>) -> GpuMeshPayload {
    if !input.visible || input.city.is_empty() {
        return GpuMeshPayload::default();
    }
    let shadows = input
        .city
        .compute_dynamic_building_shadows(input.tin, input.sun_dir_site);
    let vehicles = input
        .city
        .sample_animated_traffic(input.tin, input.sea_level_m, input.time_secs);
    if shadows.is_empty() && vehicles.is_empty() {
        return GpuMeshPayload::default();
    }

    let mut verts = Vec::with_capacity(shadows.len() * 4 + vehicles.len() * 48);
    let mut idxs = Vec::with_capacity(shadows.len() * 6 + vehicles.len() * 72);

    // 1. Dynamic sun-azimuth cast shadows beneath zoned towers (uses WGSL material_kind = 39.0)
    let sh_col = [0.04_f32, 0.07, 0.14, 0.36];
    for sh in &shadows {
        let base = verts.len() as u32;
        for &c in &sh.corners_enu_m {
            verts.push(GpuEarthVertex {
                pos: c,
                normal: [0.0, 0.0, 1.0],
                color: sh_col,
                meta: [39.0, 0.0, 1.0, 0.85],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    // 2. Animated 3D cars/buses/trucks with warm headlights & crimson taillights (`material_kind = 30.0`)
    let push_oriented_box = |v: &mut Vec<GpuEarthVertex>,
                             idx_out: &mut Vec<u32>,
                             center: [f64; 2],
                             fwd: [f64; 2],
                             left: [f64; 2],
                             hl: f64,
                             hw: f64,
                             z0: f32,
                             z1: f32,
                             col: [f32; 4],
                             kind: f32,
                             meta_y: f32| {
        let pts2 = [
            [
                center[0] - fwd[0] * hl - left[0] * hw,
                center[1] - fwd[1] * hl - left[1] * hw,
            ],
            [
                center[0] + fwd[0] * hl - left[0] * hw,
                center[1] + fwd[1] * hl - left[1] * hw,
            ],
            [
                center[0] + fwd[0] * hl + left[0] * hw,
                center[1] + fwd[1] * hl + left[1] * hw,
            ],
            [
                center[0] - fwd[0] * hl + left[0] * hw,
                center[1] - fwd[1] * hl + left[1] * hw,
            ],
        ];
        let base = v.len() as u32;
        for &p in &pts2 {
            v.push(GpuEarthVertex {
                pos: [p[0] as f32, p[1] as f32, z0],
                normal: [0.0, 0.0, 1.0],
                color: col,
                meta: [kind, meta_y, 0.88, 0.0],
            });
        }
        for &p in &pts2 {
            v.push(GpuEarthVertex {
                pos: [p[0] as f32, p[1] as f32, z1],
                normal: [0.0, 0.0, 1.0],
                color: col,
                meta: [kind, meta_y, 1.0, 0.0],
            });
        }
        for &tri in &[
            [0_u32, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [2, 3, 7],
            [2, 7, 6],
            [1, 2, 6],
            [1, 6, 5],
            [3, 0, 4],
            [3, 4, 7],
        ] {
            idx_out.extend_from_slice(&[base + tri[0], base + tri[1], base + tri[2]]);
        }
    };

    for veh in &vehicles {
        let cx = veh.pos_enu_m[0] as f64;
        let cy = veh.pos_enu_m[1] as f64;
        let z0 = veh.pos_enu_m[2];
        let hl = veh.length_m * 0.5;
        let hw = veh.width_m * 0.5;
        push_oriented_box(
            &mut verts,
            &mut idxs,
            [cx, cy],
            veh.tangent,
            veh.normal,
            hl,
            hw,
            z0,
            z0 + veh.height_m,
            veh.body_rgba,
            3.0,
            veh.height_m,
        );
        // Front headlights (meta.y = 1.0)
        for side in [-0.62_f64, 0.62] {
            let hx = cx + veh.tangent[0] * (hl + 0.14) + veh.normal[0] * hw * side;
            let hy = cy + veh.tangent[1] * (hl + 0.14) + veh.normal[1] * hw * side;
            push_oriented_box(
                &mut verts,
                &mut idxs,
                [hx, hy],
                veh.tangent,
                veh.normal,
                0.24,
                0.20,
                z0 + 0.35,
                z0 + 0.72,
                [1.0, 0.96, 0.78, 0.96],
                30.0,
                1.0,
            );
        }
        // Rear taillights (meta.y = 0.0)
        for side in [-0.62_f64, 0.62] {
            let rx = cx - veh.tangent[0] * (hl + 0.12) + veh.normal[0] * hw * side;
            let ry = cy - veh.tangent[1] * (hl + 0.12) + veh.normal[1] * hw * side;
            push_oriented_box(
                &mut verts,
                &mut idxs,
                [rx, ry],
                veh.tangent,
                veh.normal,
                0.20,
                0.18,
                z0 + 0.38,
                z0 + 0.70,
                [0.98, 0.18, 0.16, 0.96],
                30.0,
                0.0,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update v0.9.1.5 3D WebGPU Eigen-Fusion 4-Pillar Lens (`material_kind = 36.0`).
pub struct EigenFusionGpuInput<'a> {
    pub project: &'a BimProject,
    pub report: &'a crate::core::eigen_fusion::EigenFusionReport,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU Eigen-Fusion 4-Pillar sleeves (`material_kind = 36.0`):
/// - Bottleneck escalated columns/beams glow amber-crimson
/// - Gatekeeper-cleared columns emit translucent emerald envelopes
/// - Converged/retrofitted structures display a cyan-gold rooftop convergence crown & corner beacons
pub fn build_rtc_eigen_fusion_mesh(input: &EigenFusionGpuInput<'_>) -> GpuMeshPayload {
    let proj = input.project;
    if proj.is_empty() {
        return GpuMeshPayload::default();
    }
    let mut verts = Vec::with_capacity(1024);
    let mut idxs = Vec::with_capacity(2048);

    let level_elev_m = |lvl_id: usize| -> f64 {
        proj.levels
            .iter()
            .find(|l| l.id == lvl_id)
            .map(|l| l.elevation_mm * 0.001)
            .unwrap_or(0.0)
    };
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x_m: f64, y_m: f64| -> [f64; 2] { [x_m * cr - y_m * sr, x_m * sr + y_m * cr] };

    for c in &proj.columns {
        let is_bottleneck = input.report.bottleneck_member_ids.contains(&c.id);
        let col = if is_bottleneck {
            [0.98, 0.44, 0.14, 0.72]
        } else {
            [0.14, 0.86, 0.52, 0.26]
        };
        let pad = if is_bottleneck { 0.10 } else { 0.05 };
        let z0 = level_elev_m(c.base_level_id) as f32;
        let z1 = (level_elev_m(c.top_level_id) as f32).max(z0 + 0.4);
        let hw = c.width_mm * 0.0005 + pad;
        let hd = c.depth_mm * 0.0005 + pad;
        let cx = c.pos.0 * 0.001;
        let cy = c.pos.1 * 0.001;
        let fp = [
            rot_xy(cx - hw, cy - hd),
            rot_xy(cx + hw, cy - hd),
            rot_xy(cx + hw, cy + hd),
            rot_xy(cx - hw, cy + hd),
        ];
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z0, z1, col, 36.0);
    }

    for r in &proj.runs {
        if !input.report.bottleneck_member_ids.contains(&r.id) {
            continue;
        }
        let col = [0.98, 0.36, 0.12, 0.72];
        let z_top = (level_elev_m(r.level_id) + r.start_offset_mm * 0.001 + 0.06) as f32;
        let z_bot = z_top - (r.depth_mm * 0.001).max(0.20) as f32 - 0.12;
        let ax = r.start.0 * 0.001;
        let ay = r.start.1 * 0.001;
        let bx = r.end.0 * 0.001;
        let by = r.end.1 * 0.001;
        let dx = bx - ax;
        let dy = by - ay;
        let len = dx.hypot(dy).max(0.05);
        let hw = (r.width_mm * 0.0005).max(0.10) + 0.08;
        let nx = -dy / len * hw;
        let ny = dx / len * hw;
        let fp = [
            rot_xy(ax - nx, ay - ny),
            rot_xy(bx - nx, by - ny),
            rot_xy(bx + nx, by + ny),
            rot_xy(ax + nx, ay + ny),
        ];
        push_box_prism_enu(&mut verts, &mut idxs, &fp, z_bot, z_top, col, 36.0);
    }

    if input.report.converged || input.report.total_retrofit_steps > 0 {
        if let Some((bmin, bmax)) = proj.plan_extents_mm() {
            let x0 = bmin[0] * 0.001 - 0.35;
            let x1 = bmax[0] * 0.001 + 0.35;
            let y0 = bmin[1] * 0.001 - 0.35;
            let y1 = bmax[1] * 0.001 + 0.35;
            let top_z = proj
                .levels
                .iter()
                .map(|l| l.elevation_mm * 0.001)
                .fold(3.4_f64, f64::max) as f32;
            let crown_col = if input.report.converged {
                [0.18, 0.88, 0.96, 0.78]
            } else {
                [0.98, 0.68, 0.16, 0.78]
            };
            let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            for i in 0..4 {
                let a = corners[i];
                let b = corners[(i + 1) % 4];
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let len = dx.hypot(dy).max(0.1);
                let nx = -dy / len * 0.11;
                let ny = dx / len * 0.11;
                let fp = [
                    rot_xy(a[0] - nx, a[1] - ny),
                    rot_xy(b[0] - nx, b[1] - ny),
                    rot_xy(b[0] + nx, b[1] + ny),
                    rot_xy(a[0] + nx, a[1] + ny),
                ];
                push_box_prism_enu(&mut verts, &mut idxs, &fp, top_z + 0.35, top_z + 0.60, crown_col, 36.0);

                let bfp = [
                    rot_xy(a[0] - 0.18, a[1] - 0.18),
                    rot_xy(a[0] + 0.18, a[1] - 0.18),
                    rot_xy(a[0] + 0.18, a[1] + 0.18),
                    rot_xy(a[0] - 0.18, a[1] + 0.18),
                ];
                push_box_prism_enu(&mut verts, &mut idxs, &bfp, 0.0, top_z + 0.85, crown_col, 36.0);
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// Interactive 3D translation gizmo axis / handle under hover or active drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GizmoAxis {
    #[default]
    None,
    AxisX,
    AxisY,
    AxisZ,
    PlaneXY,
    RotZ,
}

impl GizmoAxis {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "",
            Self::AxisX => "X",
            Self::AxisY => "Y",
            Self::AxisZ => "Z",
            Self::PlaneXY => "XY",
            Self::RotZ => "Rot Z",
        }
    }
}

/// Synchronized 3D hover/selection halo & gizmo overlay state passed from `UniversalCanvasState`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DirectManipOverlayState {
    pub selected: Option<(crate::core::BimElementKind, usize)>,
    pub extra_selected: Vec<(crate::core::BimElementKind, usize)>,
    pub hovered: Option<(crate::core::BimElementKind, usize)>,
    pub active_axis: GizmoAxis,
    pub drag_preview_delta_mm: [f64; 3],
    pub show_gizmo: bool,
}

/// GPU input payload for Update v0.9.1.7 (7/10 -> v0.9.2) 3D Selection/Hover Halo & XYZ Gizmo (`material_kind = 37.0`).
pub struct DirectManipGpuInput<'a> {
    pub project: &'a BimProject,
    pub selected: Option<(crate::core::BimElementKind, usize)>,
    pub extra_selected: &'a [(crate::core::BimElementKind, usize)],
    pub hovered: Option<(crate::core::BimElementKind, usize)>,
    pub active_axis: GizmoAxis,
    pub drag_preview_delta_mm: [f64; 3],
    pub heading_deg: f64,
    pub show_gizmo: bool,
}

fn push_box_prism_with_phase(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    fp: &[[f64; 2]; 4],
    z0: f32,
    z1: f32,
    col: [f32; 4],
    meta_kind: f32,
    phase: f32,
) {
    let start = verts.len();
    push_box_prism_enu(verts, idxs, fp, z0, z1, col, meta_kind);
    for v in &mut verts[start..] {
        v.meta[3] = phase;
    }
}

/// Builds 3D Pure WebGPU Selection/Hover Halos and Interactive 3D XYZ Translation Gizmo (`material_kind = 37.0`).
pub fn build_rtc_direct_manip_mesh(input: &DirectManipGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::BimElementKind;

    let proj = input.project;
    if proj.is_empty()
        || (input.selected.is_none()
            && input.extra_selected.is_empty()
            && input.hovered.is_none())
    {
        return GpuMeshPayload::default();
    }

    let mut verts = Vec::with_capacity(512);
    let mut idxs = Vec::with_capacity(1024);

    let level_elev_m = |lvl_id: usize| -> f64 {
        proj.levels
            .iter()
            .find(|l| l.id == lvl_id)
            .map(|l| l.elevation_mm * 0.001)
            .unwrap_or(0.0)
    };
    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x_m: f64, y_m: f64| -> [f64; 2] { [x_m * cr - y_m * sr, x_m * sr + y_m * cr] };

    let mut emit_halo = |kind: BimElementKind,
                         elem_id: usize,
                         pad: f64,
                         delta_m: [f64; 3],
                         col: [f32; 4],
                         phase: f32|
     -> Option<[f64; 3]> {
        let dx_m = delta_m[0];
        let dy_m = delta_m[1];
        let dz_m = delta_m[2] as f32;
        match kind {
            BimElementKind::Column => proj.columns.iter().find(|c| c.id == elem_id).map(|c| {
                let z0 = level_elev_m(c.base_level_id) as f32 + dz_m;
                let z1 = ((level_elev_m(c.top_level_id) as f32).max(z0 + 0.4)) + dz_m;
                let cx = c.pos.0 * 0.001 + dx_m;
                let cy = c.pos.1 * 0.001 + dy_m;
                let hw = (c.width_mm * 0.0005).max(0.08) + pad;
                let hd = (c.depth_mm * 0.0005).max(0.08) + pad;
                let fp = [
                    rot_xy(cx - hw, cy - hd),
                    rot_xy(cx + hw, cy - hd),
                    rot_xy(cx + hw, cy + hd),
                    rot_xy(cx - hw, cy + hd),
                ];
                push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z0, z1, col, 37.0, phase);
                [cx, cy, z1 as f64]
            }),
            BimElementKind::Run => proj.runs.iter().find(|r| r.id == elem_id).map(|r| {
                let z_top = (level_elev_m(r.level_id) + r.start_offset_mm * 0.001) as f32 + dz_m + pad as f32;
                let z_bot = z_top - (r.depth_mm * 0.001).max(0.18) as f32 - (pad as f32 * 2.0);
                let ax = r.start.0 * 0.001 + dx_m;
                let ay = r.start.1 * 0.001 + dy_m;
                let bx = r.end.0 * 0.001 + dx_m;
                let by = r.end.1 * 0.001 + dy_m;
                let dx = bx - ax;
                let dy = by - ay;
                let len = dx.hypot(dy).max(0.05);
                let hw = (r.width_mm * 0.0005).max(0.08) + pad;
                let nx = -dy / len * hw;
                let ny = dx / len * hw;
                let fp = [
                    rot_xy(ax - nx, ay - ny),
                    rot_xy(bx - nx, by - ny),
                    rot_xy(bx + nx, by + ny),
                    rot_xy(ax + nx, ay + ny),
                ];
                push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z_bot, z_top, col, 37.0, phase);
                [0.5 * (ax + bx), 0.5 * (ay + by), z_top as f64]
            }),
            BimElementKind::Wall => proj.walls.iter().find(|w| w.id == elem_id).map(|w| {
                let z0 = level_elev_m(w.base_level_id) as f32 + dz_m;
                let z1 = (w
                    .top_level_id
                    .map(&level_elev_m)
                    .unwrap_or_else(|| level_elev_m(w.base_level_id) + w.unconnected_height_mm * 0.001)
                    as f32)
                    .max(z0 + 0.4)
                    + dz_m;
                let ax = w.start.0 * 0.001 + dx_m;
                let ay = w.start.1 * 0.001 + dy_m;
                let bx = w.end.0 * 0.001 + dx_m;
                let by = w.end.1 * 0.001 + dy_m;
                let dx = bx - ax;
                let dy = by - ay;
                let len = dx.hypot(dy).max(0.05);
                let hw = (w.thickness_mm * 0.0005).max(0.06) + pad;
                let nx = -dy / len * hw;
                let ny = dx / len * hw;
                let fp = [
                    rot_xy(ax - nx, ay - ny),
                    rot_xy(bx - nx, by - ny),
                    rot_xy(bx + nx, by + ny),
                    rot_xy(ax + nx, ay + ny),
                ];
                push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z0, z1, col, 37.0, phase);
                [0.5 * (ax + bx), 0.5 * (ay + by), z1 as f64]
            }),
            BimElementKind::Slab => proj.slabs.iter().find(|s| s.id == elem_id).and_then(|s| {
                if s.boundary.is_empty() {
                    return None;
                }
                let mut min_x = f64::INFINITY;
                let mut max_x = f64::NEG_INFINITY;
                let mut min_y = f64::INFINITY;
                let mut max_y = f64::NEG_INFINITY;
                for p in &s.boundary {
                    min_x = min_x.min(p.0 * 0.001);
                    max_x = max_x.max(p.0 * 0.001);
                    min_y = min_y.min(p.1 * 0.001);
                    max_y = max_y.max(p.1 * 0.001);
                }
                let z_top = level_elev_m(s.level_id) as f32 + dz_m + pad as f32;
                let z_bot = z_top - (s.thickness_mm * 0.001).max(0.10) as f32 - (pad as f32 * 2.0);
                let fp = [
                    rot_xy(min_x - pad + dx_m, min_y - pad + dy_m),
                    rot_xy(max_x + pad + dx_m, min_y - pad + dy_m),
                    rot_xy(max_x + pad + dx_m, max_y + pad + dy_m),
                    rot_xy(min_x - pad + dx_m, max_y + pad + dy_m),
                ];
                push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z_bot, z_top, col, 37.0, phase);
                Some([0.5 * (min_x + max_x) + dx_m, 0.5 * (min_y + max_y) + dy_m, z_top as f64])
            }),
            BimElementKind::Footing => proj.footings.iter().find(|f| f.id == elem_id).map(|f| {
                let z_top = level_elev_m(f.level_id) as f32 + dz_m + pad as f32;
                let z_bot = z_top - (f.thickness_mm * 0.001).max(0.25) as f32 - (pad as f32 * 2.0);
                let cx = f.pos.0 * 0.001 + dx_m;
                let cy = f.pos.1 * 0.001 + dy_m;
                let hw = (f.width_mm * 0.0005).max(0.25) + pad;
                let hl = (f.length_mm * 0.0005).max(0.25) + pad;
                let fp = [
                    rot_xy(cx - hw, cy - hl),
                    rot_xy(cx + hw, cy - hl),
                    rot_xy(cx + hw, cy + hl),
                    rot_xy(cx - hw, cy + hl),
                ];
                push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z_bot, z_top, col, 37.0, phase);
                [cx, cy, z_top as f64]
            }),
        }
    };

    // 1. Hover Halo (Sky Cyan) when hovering an unselected element
    if let Some((hkind, hid)) = input.hovered {
        if input.selected != Some((hkind, hid)) && !input.extra_selected.contains(&(hkind, hid)) {
            let _ = emit_halo(
                hkind,
                hid,
                0.045,
                [0.0, 0.0, 0.0],
                [0.22, 0.74, 0.97, 0.34],
                0.25,
            );
        }
    }

    // 1b. Extra Multi-Selected Halos + Live Drag Ghost Previews (Amber Gold)
    let d_m_preview = [
        input.drag_preview_delta_mm[0] * 0.001,
        input.drag_preview_delta_mm[1] * 0.001,
        input.drag_preview_delta_mm[2] * 0.001,
    ];
    let has_drag_preview = d_m_preview[0].abs() + d_m_preview[1].abs() + d_m_preview[2].abs() > 0.01;
    for &(ekind, eid) in input.extra_selected {
        if input.selected == Some((ekind, eid)) {
            continue;
        }
        let _ = emit_halo(
            ekind,
            eid,
            0.055,
            [0.0, 0.0, 0.0],
            [0.98, 0.62, 0.16, 0.44],
            0.25,
        );
        if has_drag_preview {
            let _ = emit_halo(
                ekind,
                eid,
                0.055,
                d_m_preview,
                [0.98, 0.72, 0.24, 0.34],
                0.60,
            );
        }
    }

    // 2. Selected Halo + Live Drag Ghost Preview (Cloudflare Orange) + 3D XYZ Gizmo
    if let Some((skind, sid)) = input.selected {
        let d_m = [
            input.drag_preview_delta_mm[0] * 0.001,
            input.drag_preview_delta_mm[1] * 0.001,
            input.drag_preview_delta_mm[2] * 0.001,
        ];
        if let Some([ax, ay, az]) = emit_halo(
            skind,
            sid,
            0.065,
            d_m,
            [0.96, 0.51, 0.13, 0.48],
            0.75,
        ) {
            if input.show_gizmo {
                let gold = [1.0_f32, 0.92, 0.38, 1.0];
                let shaft_len = 1.65_f64;
                let head_len = 0.28_f64;

                // Center XY grip cube
                let grip_col = if input.active_axis == GizmoAxis::PlaneXY {
                    gold
                } else {
                    [0.98, 0.68, 0.25, 0.96]
                };
                let gh = if input.active_axis == GizmoAxis::PlaneXY {
                    0.095
                } else {
                    0.075
                };
                let gfp = [
                    rot_xy(ax - gh, ay - gh),
                    rot_xy(ax + gh, ay - gh),
                    rot_xy(ax + gh, ay + gh),
                    rot_xy(ax - gh, ay + gh),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &gfp,
                    (az - gh) as f32,
                    (az + gh) as f32,
                    grip_col,
                    37.0,
                    0.95,
                );

                // +X Axis shaft & arrowhead
                let x_active = input.active_axis == GizmoAxis::AxisX;
                let x_col = if x_active { gold } else { [0.94, 0.27, 0.27, 0.96] };
                let x_ht = if x_active { 0.065 } else { 0.045 };
                let xfp = [
                    rot_xy(ax, ay - x_ht),
                    rot_xy(ax + shaft_len, ay - x_ht),
                    rot_xy(ax + shaft_len, ay + x_ht),
                    rot_xy(ax, ay + x_ht),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &xfp,
                    (az - x_ht) as f32,
                    (az + x_ht) as f32,
                    x_col,
                    37.0,
                    0.95,
                );
                let xh_ht = x_ht * 2.2;
                let xhfp = [
                    rot_xy(ax + shaft_len, ay - xh_ht),
                    rot_xy(ax + shaft_len + head_len, ay - xh_ht * 0.28),
                    rot_xy(ax + shaft_len + head_len, ay + xh_ht * 0.28),
                    rot_xy(ax + shaft_len, ay + xh_ht),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &xhfp,
                    (az - xh_ht) as f32,
                    (az + xh_ht) as f32,
                    x_col,
                    37.0,
                    0.95,
                );

                // +Y Axis shaft & arrowhead
                let y_active = input.active_axis == GizmoAxis::AxisY;
                let y_col = if y_active { gold } else { [0.13, 0.77, 0.37, 0.96] };
                let y_ht = if y_active { 0.065 } else { 0.045 };
                let yfp = [
                    rot_xy(ax - y_ht, ay),
                    rot_xy(ax + y_ht, ay),
                    rot_xy(ax + y_ht, ay + shaft_len),
                    rot_xy(ax - y_ht, ay + shaft_len),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &yfp,
                    (az - y_ht) as f32,
                    (az + y_ht) as f32,
                    y_col,
                    37.0,
                    0.95,
                );
                let yh_ht = y_ht * 2.2;
                let yhfp = [
                    rot_xy(ax - yh_ht, ay + shaft_len),
                    rot_xy(ax + yh_ht, ay + shaft_len),
                    rot_xy(ax + yh_ht * 0.28, ay + shaft_len + head_len),
                    rot_xy(ax - yh_ht * 0.28, ay + shaft_len + head_len),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &yhfp,
                    (az - yh_ht) as f32,
                    (az + yh_ht) as f32,
                    y_col,
                    37.0,
                    0.95,
                );

                // +Z Axis shaft & arrowhead
                let z_active = input.active_axis == GizmoAxis::AxisZ;
                let z_col = if z_active { gold } else { [0.23, 0.51, 0.96, 0.96] };
                let z_ht = if z_active { 0.065 } else { 0.045 };
                let zfp = [
                    rot_xy(ax - z_ht, ay - z_ht),
                    rot_xy(ax + z_ht, ay - z_ht),
                    rot_xy(ax + z_ht, ay + z_ht),
                    rot_xy(ax - z_ht, ay + z_ht),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &zfp,
                    az as f32,
                    (az + shaft_len) as f32,
                    z_col,
                    37.0,
                    0.95,
                );
                let zh_ht = z_ht * 2.2;
                let zhfp = [
                    rot_xy(ax - zh_ht, ay - zh_ht),
                    rot_xy(ax + zh_ht, ay - zh_ht),
                    rot_xy(ax + zh_ht, ay + zh_ht),
                    rot_xy(ax - zh_ht, ay + zh_ht),
                ];
                push_box_prism_with_phase(
                    &mut verts,
                    &mut idxs,
                    &zhfp,
                    (az + shaft_len) as f32,
                    (az + shaft_len + head_len) as f32,
                    z_col,
                    37.0,
                    0.95,
                );

                // Horizontal Z-axis Rotate Ring (24-segment Cloudflare Amber/Orange ring + cardinal ticks)
                let rot_active = input.active_axis == GizmoAxis::RotZ;
                let rot_col = if rot_active {
                    [0.96_f32, 0.51, 0.13, 1.0]
                } else {
                    [0.98_f32, 0.68, 0.25, 0.90]
                };
                let ring_r = 1.25_f64;
                let ring_w = if rot_active { 0.055_f64 } else { 0.036_f64 };
                let segs = 24usize;
                let z_ring_lo = (az - ring_w) as f32;
                let z_ring_hi = (az + ring_w) as f32;
                for i in 0..segs {
                    let a0 = (i as f64) * std::f64::consts::TAU / (segs as f64);
                    let a1 = ((i + 1) as f64) * std::f64::consts::TAU / (segs as f64);
                    let (s0, c0) = a0.sin_cos();
                    let (s1, c1) = a1.sin_cos();
                    let r_in = ring_r - ring_w;
                    let r_out = ring_r + ring_w;
                    let rfp = [
                        rot_xy(ax + r_in * c0, ay + r_in * s0),
                        rot_xy(ax + r_out * c0, ay + r_out * s0),
                        rot_xy(ax + r_out * c1, ay + r_out * s1),
                        rot_xy(ax + r_in * c1, ay + r_in * s1),
                    ];
                    push_box_prism_with_phase(
                        &mut verts,
                        &mut idxs,
                        &rfp,
                        z_ring_lo,
                        z_ring_hi,
                        rot_col,
                        37.0,
                        0.95,
                    );
                }
                for deg in [0.0_f64, 90.0, 180.0, 270.0] {
                    let a = deg.to_radians();
                    let (sa, ca) = a.sin_cos();
                    let (nx, ny) = (-sa * 0.045, ca * 0.045);
                    let p_in = [ax + ring_r * ca, ay + ring_r * sa];
                    let p_out = [ax + (ring_r + 0.16) * ca, ay + (ring_r + 0.16) * sa];
                    let tfp = [
                        rot_xy(p_in[0] - nx, p_in[1] - ny),
                        rot_xy(p_out[0] - nx, p_out[1] - ny),
                        rot_xy(p_out[0] + nx, p_out[1] + ny),
                        rot_xy(p_in[0] + nx, p_in[1] + ny),
                    ];
                    push_box_prism_with_phase(
                        &mut verts,
                        &mut idxs,
                        &tfp,
                        z_ring_lo,
                        z_ring_hi,
                        rot_col,
                        37.0,
                        0.95,
                    );
                }
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update v0.9.1.8 (8/10 -> v0.9.2) 3D SNI 2847 Rebar Cages (`material_kind = 38.0`).
pub struct RebarCageGpuInput<'a> {
    pub project: &'a BimProject,
    pub heading_deg: f64,
    pub highlight_host_id: Option<usize>,
}

fn push_rebar_segment_enu(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    p0_m: [f32; 3],
    p1_m: [f32; 3],
    half_thick_m: f32,
    col: [f32; 4],
    phase: f32,
) {
    let dx = p1_m[0] - p0_m[0];
    let dy = p1_m[1] - p0_m[1];
    let dz = p1_m[2] - p0_m[2];
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if len < 0.005 {
        return;
    }
    let dir = [dx / len, dy / len, dz / len];
    let ref_up = if dir[2].abs() < 0.90 {
        [0.0_f32, 0.0, 1.0]
    } else {
        [1.0_f32, 0.0, 0.0]
    };
    let u_raw = [
        dir[1] * ref_up[2] - dir[2] * ref_up[1],
        dir[2] * ref_up[0] - dir[0] * ref_up[2],
        dir[0] * ref_up[1] - dir[1] * ref_up[0],
    ];
    let u_len = (u_raw[0] * u_raw[0] + u_raw[1] * u_raw[1] + u_raw[2] * u_raw[2])
        .sqrt()
        .max(1e-5);
    let u = [
        u_raw[0] / u_len * half_thick_m,
        u_raw[1] / u_len * half_thick_m,
        u_raw[2] / u_len * half_thick_m,
    ];
    let v_raw = [
        dir[1] * u[2] - dir[2] * u[1],
        dir[2] * u[0] - dir[0] * u[2],
        dir[0] * u[1] - dir[1] * u[0],
    ];
    let v_len = (v_raw[0] * v_raw[0] + v_raw[1] * v_raw[1] + v_raw[2] * v_raw[2])
        .sqrt()
        .max(1e-5);
    let v = [
        v_raw[0] / v_len * half_thick_m,
        v_raw[1] / v_len * half_thick_m,
        v_raw[2] / v_len * half_thick_m,
    ];

    let ring0 = [
        [p0_m[0] - u[0] - v[0], p0_m[1] - u[1] - v[1], p0_m[2] - u[2] - v[2]],
        [p0_m[0] + u[0] - v[0], p0_m[1] + u[1] - v[1], p0_m[2] + u[2] - v[2]],
        [p0_m[0] + u[0] + v[0], p0_m[1] + u[1] + v[1], p0_m[2] + u[2] + v[2]],
        [p0_m[0] - u[0] + v[0], p0_m[1] - u[1] + v[1], p0_m[2] - u[2] + v[2]],
    ];
    let ring1 = [
        [p1_m[0] - u[0] - v[0], p1_m[1] - u[1] - v[1], p1_m[2] - u[2] - v[2]],
        [p1_m[0] + u[0] - v[0], p1_m[1] + u[1] - v[1], p1_m[2] + u[2] - v[2]],
        [p1_m[0] + u[0] + v[0], p1_m[1] + u[1] + v[1], p1_m[2] + u[2] + v[2]],
        [p1_m[0] - u[0] + v[0], p1_m[1] - u[1] + v[1], p1_m[2] - u[2] + v[2]],
    ];
    let norms = [
        [-v_raw[0] / v_len, -v_raw[1] / v_len, -v_raw[2] / v_len],
        [u_raw[0] / u_len, u_raw[1] / u_len, u_raw[2] / u_len],
        [v_raw[0] / v_len, v_raw[1] / v_len, v_raw[2] / v_len],
        [-u_raw[0] / u_len, -u_raw[1] / u_len, -u_raw[2] / u_len],
    ];
    let z_mid = (p0_m[2] + p1_m[2]) * 0.5;
    for side in 0..4 {
        let next = (side + 1) % 4;
        let base = verts.len() as u32;
        let n = norms[side];
        for p in [ring0[side], ring0[next], ring1[next], ring1[side]] {
            verts.push(GpuEarthVertex {
                pos: p,
                normal: n,
                color: col,
                meta: [38.0, z_mid, 1.0, phase],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Builds 3D SNI 2847 longitudinal rebar & closed confinement stirrup cages (`material_kind = 38.0`).
/// Longitudinal reinforcement renders with metallic cool-steel (`phase = 0.2`) and stirrups/ties
/// render in copper-amber (`phase = 0.8`) for immediate Concrete X-Ray readability.
pub fn build_rtc_rebar_cage_mesh(input: &RebarCageGpuInput<'_>) -> GpuMeshPayload {
    let proj = input.project;
    if proj.rebars.is_empty() {
        return GpuMeshPayload::default();
    }
    let seg_est: usize = proj.rebars.iter().map(|b| b.points_3d.len()).sum();
    let mut verts = Vec::with_capacity(seg_est * 16);
    let mut idxs = Vec::with_capacity(seg_est * 24);

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_pt = |p: [f64; 3]| -> [f32; 3] {
        let xm = p[0] * 0.001;
        let ym = p[1] * 0.001;
        let zm = p[2] * 0.001;
        [(xm * cr - ym * sr) as f32, (xm * sr + ym * cr) as f32, zm as f32]
    };

    for bar in &proj.rebars {
        if bar.points_3d.len() < 2 {
            continue;
        }
        let highlighted = input.highlight_host_id == Some(bar.host_id);
        let half_thick_m = ((bar.diameter_mm * 0.00055).clamp(0.012, 0.042)
            * if highlighted { 1.22 } else { 1.0 }) as f32;
        let (col, phase) = if bar.closed_stirrup {
            if highlighted {
                ([1.0, 0.72, 0.24, 1.0], 0.8)
            } else {
                ([0.96, 0.56, 0.16, 1.0], 0.8)
            }
        } else if highlighted {
            ([0.98, 0.88, 0.42, 1.0], 0.2)
        } else {
            ([0.76, 0.82, 0.90, 1.0], 0.2)
        };

        for win in bar.points_3d.windows(2) {
            push_rebar_segment_enu(
                &mut verts,
                &mut idxs,
                rot_pt(win[0]),
                rot_pt(win[1]),
                half_thick_m,
                col,
                phase,
            );
        }
        if bar.closed_stirrup && bar.points_3d.len() >= 3 {
            let last = bar.points_3d[bar.points_3d.len() - 1];
            let first = bar.points_3d[0];
            push_rebar_segment_enu(
                &mut verts,
                &mut idxs,
                rot_pt(last),
                rot_pt(first),
                half_thick_m,
                col,
                phase,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// Builds soft feathered umbra + penumbra sun-projected ground contact shadows (`material_kind = 39.0`)
/// for the active `BimProject` (slabs, walls, and columns) relative to `sun_dir_site` and `ground_z_m`.
pub fn build_rtc_bim_ground_shadows_mesh(
    project: &BimProject,
    heading_deg: f64,
    sun_dir_site: [f32; 3],
    ground_z_m: f32,
) -> GpuMeshPayload {
    let sun_z = sun_dir_site[2];
    if sun_z <= 0.035 || project.is_empty() {
        return GpuMeshPayload::default();
    }
    let rad = heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x: f64, y: f64| -> [f64; 2] { [x * cr - y * sr, x * sr + y * cr] };

    let raw_dx = -sun_dir_site[0] / sun_z;
    let raw_dy = -sun_dir_site[1] / sun_z;
    let raw_len = raw_dx.hypot(raw_dy);
    let clamp_scale = if raw_len > 2.6 { 2.6 / raw_len } else { 1.0 };
    let dir_x = (raw_dx * clamp_scale) as f64;
    let dir_y = (raw_dy * clamp_scale) as f64;

    let z_shadow = ground_z_m + 0.035;
    let umbra_col = [0.04_f32, 0.07, 0.14, 0.36];
    let penumbra_col = [0.04_f32, 0.07, 0.14, 0.28];

    let mut verts = Vec::with_capacity(
        project.slabs.len() * 16 + project.walls.len() * 16 + project.columns.len() * 16,
    );
    let mut idxs = Vec::with_capacity(
        project.slabs.len() * 24 + project.walls.len() * 24 + project.columns.len() * 24,
    );

    let level_elev = |lvl_id: usize| -> f64 {
        project
            .levels
            .iter()
            .find(|l| l.id == lvl_id)
            .map(|l| l.elevation_mm * 0.001)
            .unwrap_or(0.0)
    };

    let mut push_feathered_quad = |corners: [[f64; 2]; 4], feather_m: f64, alpha_scale: f32| {
        let cx = 0.25 * (corners[0][0] + corners[1][0] + corners[2][0] + corners[3][0]);
        let cy = 0.25 * (corners[0][1] + corners[1][1] + corners[2][1] + corners[3][1]);

        let base = verts.len() as u32;
        let u_col = [umbra_col[0], umbra_col[1], umbra_col[2], umbra_col[3] * alpha_scale];
        let p_col = [
            penumbra_col[0],
            penumbra_col[1],
            penumbra_col[2],
            penumbra_col[3] * alpha_scale,
        ];

        for c in corners {
            verts.push(GpuEarthVertex {
                pos: [c[0] as f32, c[1] as f32, z_shadow],
                normal: [0.0, 0.0, 1.0],
                color: u_col,
                meta: [39.0, 0.0, 1.0, 1.0],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);

        for c in corners {
            let vx = c[0] - cx;
            let vy = c[1] - cy;
            let vlen = vx.hypot(vy).max(0.05);
            let ox = c[0] + (vx / vlen) * feather_m;
            let oy = c[1] + (vy / vlen) * feather_m;
            verts.push(GpuEarthVertex {
                pos: [ox as f32, oy as f32, z_shadow - 0.004],
                normal: [0.0, 0.0, 1.0],
                color: p_col,
                meta: [39.0, 0.0, 1.0, 0.0],
            });
        }
        let ob = base + 4;
        for edge in 0..4u32 {
            let next = (edge + 1) % 4;
            idxs.extend_from_slice(&[
                base + edge,
                ob + edge,
                ob + next,
                base + edge,
                ob + next,
                base + next,
            ]);
        }
    };

    for s in &project.slabs {
        let elev_m = level_elev(s.level_id) - ground_z_m as f64;
        let h_proj = elev_m.max(0.15);
        let sx = h_proj * dir_x;
        let sy = h_proj * dir_y;
        let feather = (0.45 + h_proj * 0.04).clamp(0.45, 1.35);

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        if !s.boundary.is_empty() {
            for pt in &s.boundary {
                let wx = pt.0 * 0.001;
                let wy = pt.1 * 0.001;
                min_x = min_x.min(wx);
                max_x = max_x.max(wx);
                min_y = min_y.min(wy);
                max_y = max_y.max(wy);
            }
        }
        if !min_x.is_finite() {
            continue;
        }
        let q = [
            rot_xy(min_x + sx, min_y + sy),
            rot_xy(max_x + sx, min_y + sy),
            rot_xy(max_x + sx, max_y + sy),
            rot_xy(min_x + sx, max_y + sy),
        ];
        push_feathered_quad(q, feather, if s.is_roof { 1.0 } else { 0.80 });
    }

    for w in &project.walls {
        let base_z = level_elev(w.base_level_id);
        let top_z = w
            .top_level_id
            .map(level_elev)
            .unwrap_or(base_z + w.unconnected_height_mm * 0.001);
        let z0 = (base_z - ground_z_m as f64).max(0.0);
        let z1 = (top_z - ground_z_m as f64).max(z0 + 0.5);
        let ax0 = w.start.0 * 0.001 + z0 * dir_x;
        let ay0 = w.start.1 * 0.001 + z0 * dir_y;
        let bx0 = w.end.0 * 0.001 + z0 * dir_x;
        let by0 = w.end.1 * 0.001 + z0 * dir_y;
        let ax1 = w.start.0 * 0.001 + z1 * dir_x;
        let ay1 = w.start.1 * 0.001 + z1 * dir_y;
        let bx1 = w.end.0 * 0.001 + z1 * dir_x;
        let by1 = w.end.1 * 0.001 + z1 * dir_y;
        let q = [
            rot_xy(ax0, ay0),
            rot_xy(bx0, by0),
            rot_xy(bx1, by1),
            rot_xy(ax1, ay1),
        ];
        let feather = (0.35 + z1 * 0.035).clamp(0.35, 1.15);
        push_feathered_quad(q, feather, 0.78);
    }

    for c in &project.columns {
        let z0 = (level_elev(c.base_level_id) - ground_z_m as f64).max(0.0);
        let z1 = (level_elev(c.top_level_id) - ground_z_m as f64).max(z0 + 0.4);
        let cx = c.pos.0 * 0.001;
        let cy = c.pos.1 * 0.001;
        let hw = (c.width_mm * 0.0005).max(0.18);
        let q = [
            rot_xy(cx - hw + z0 * dir_x, cy - hw + z0 * dir_y),
            rot_xy(cx + hw + z0 * dir_x, cy - hw + z0 * dir_y),
            rot_xy(cx + hw + z1 * dir_x, cy + hw + z1 * dir_y),
            rot_xy(cx - hw + z1 * dir_x, cy + hw + z1 * dir_y),
        ];
        push_feathered_quad(q, 0.42, 0.65);
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.3.1` (`1/10 -> v0.9.4`) 3D WebGPU Structural Force Diagrams
/// (`BMD` / `SFD` / `AFD` ribbons and `SupportReactions` 3D vectors, `material_kind = 40.0`).
#[derive(Debug, Clone)]
pub struct ForceDiagramGpuInput<'a> {
    pub snapshot: &'a crate::core::StructuralForceDiagramSnapshot,
    pub mode: crate::core::ForceDiagramKind,
    pub scale: f32,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU structural force diagram ribbons (`BMD`/`SFD`/`AFD`) and 3D support
/// reaction vectors (`material_kind = 40.0`) from `StructuralForceDiagramSnapshot`.
pub fn build_rtc_force_diagram_mesh(input: &ForceDiagramGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::ForceDiagramKind;

    if input.mode == ForceDiagramKind::Off {
        return GpuMeshPayload::default();
    }

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
        let ex = p[0] * cr - p[2] * sr;
        let ey = p[0] * sr + p[2] * cr;
        [ex as f32, ey as f32, p[1] as f32]
    };
    let dir_to_enu = |d: [f64; 3]| -> [f32; 3] {
        let ex = d[0] * cr - d[2] * sr;
        let ey = d[0] * sr + d[2] * cr;
        let dz = d[1];
        let len = (ex * ex + ey * ey + dz * dz).sqrt().max(1e-6);
        [(ex / len) as f32, (ey / len) as f32, (dz / len) as f32]
    };

    let scale = input.scale.clamp(0.25, 3.0);
    let mut verts: Vec<GpuEarthVertex> = Vec::new();
    let mut idxs: Vec<u32> = Vec::new();

    let push_double_sided_quad =
        |verts: &mut Vec<GpuEarthVertex>,
         idxs: &mut Vec<u32>,
         p0: [f32; 3],
         p1: [f32; 3],
         p2: [f32; 3],
         p3: [f32; 3],
         n: [f32; 3],
         col: [f32; 4],
         phase: f32| {
            let base = verts.len() as u32;
            for p in [p0, p1, p2, p3] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n,
                    color: col,
                    meta: [40.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            // Back face with inverted normal so ribbon reads clearly from all 360-degree camera angles.
            let b2 = verts.len() as u32;
            let n_inv = [-n[0], -n[1], -n[2]];
            for p in [p0, p1, p2, p3] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n_inv,
                    color: col,
                    meta: [40.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[b2, b2 + 2, b2 + 1, b2, b2 + 3, b2 + 2]);
        };

    let push_prism_segment = |verts: &mut Vec<GpuEarthVertex>,
                              idxs: &mut Vec<u32>,
                              a: [f32; 3],
                              b: [f32; 3],
                              radius: f32,
                              col: [f32; 4],
                              phase: f32| {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len < 1e-5 {
            return;
        }
        let u = [d[0] / len, d[1] / len, d[2] / len];
        let up_ref = if u[2].abs() < 0.90 {
            [0.0_f32, 0.0, 1.0]
        } else {
            [1.0_f32, 0.0, 0.0]
        };
        let mut s1 = [
            u[1] * up_ref[2] - u[2] * up_ref[1],
            u[2] * up_ref[0] - u[0] * up_ref[2],
            u[0] * up_ref[1] - u[1] * up_ref[0],
        ];
        let s1_len = (s1[0] * s1[0] + s1[1] * s1[1] + s1[2] * s1[2]).sqrt().max(1e-6);
        s1 = [s1[0] / s1_len, s1[1] / s1_len, s1[2] / s1_len];
        let s2 = [
            u[1] * s1[2] - u[2] * s1[1],
            u[2] * s1[0] - u[0] * s1[2],
            u[0] * s1[1] - u[1] * s1[0],
        ];

        let offsets = [
            [s1[0] * radius, s1[1] * radius, s1[2] * radius],
            [s2[0] * radius, s2[1] * radius, s2[2] * radius],
            [-s1[0] * radius, -s1[1] * radius, -s1[2] * radius],
            [-s2[0] * radius, -s2[1] * radius, -s2[2] * radius],
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let o1 = offsets[i];
            let o2 = offsets[j];
            let a1 = [a[0] + o1[0], a[1] + o1[1], a[2] + o1[2]];
            let a2 = [a[0] + o2[0], a[1] + o2[1], a[2] + o2[2]];
            let b2 = [b[0] + o2[0], b[1] + o2[1], b[2] + o2[2]];
            let b1 = [b[0] + o1[0], b[1] + o1[1], b[2] + o1[2]];
            let n = [
                (o1[0] + o2[0]) * 0.5 / radius.max(1e-4),
                (o1[1] + o2[1]) * 0.5 / radius.max(1e-4),
                (o1[2] + o2[2]) * 0.5 / radius.max(1e-4),
            ];
            let base = verts.len() as u32;
            for p in [a1, a2, b2, b1] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n,
                    color: col,
                    meta: [40.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    };

    if input.mode == ForceDiagramKind::SupportReactions {
        let max_res = input
            .snapshot
            .reactions
            .iter()
            .map(|r| r.resultant_n)
            .fold(1.0_f64, f64::max)
            .max(1e-3);
        let max_arrow_m = (2.8 * scale).clamp(0.8, 5.5);

        for r in &input.snapshot.reactions {
            if r.resultant_n < 1e-3 {
                continue;
            }
            let base = model_to_enu(r.pos_m);
            let ry_frac = (r.force_n[1].abs() / max_res).clamp(0.0, 1.0) as f32;
            if ry_frac > 0.02 {
                let len_m = (0.75 + ry_frac * (max_arrow_m - 0.75)).max(0.55);
                let is_up = r.force_n[1] >= 0.0;
                let col = if is_up {
                    [0.14, 0.90, 0.58, 0.90]
                } else {
                    [1.00, 0.30, 0.25, 0.92]
                };
                let tip = if is_up {
                    [base[0], base[1], base[2] + 0.08]
                } else {
                    [base[0], base[1], base[2] + len_m]
                };
                let tail = if is_up {
                    [base[0], base[1], base[2] + len_m]
                } else {
                    [base[0], base[1], base[2] + 0.08]
                };
                let head_base_z = if is_up { tip[2] + 0.36 } else { tip[2] - 0.36 };
                let head_base = [base[0], base[1], head_base_z];
                push_prism_segment(&mut verts, &mut idxs, tail, head_base, 0.07, col, 0.92);

                let hw = 0.20_f32;
                let corners = [
                    [head_base[0] - hw, head_base[1] - hw, head_base_z],
                    [head_base[0] + hw, head_base[1] - hw, head_base_z],
                    [head_base[0] + hw, head_base[1] + hw, head_base_z],
                    [head_base[0] - hw, head_base[1] + hw, head_base_z],
                ];
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    let c0 = corners[i];
                    let c1 = corners[j];
                    let n_face = [0.0, 0.0, if is_up { -1.0 } else { 1.0 }];
                    let vb = verts.len() as u32;
                    for p in [c0, c1, tip] {
                        verts.push(GpuEarthVertex {
                            pos: p,
                            normal: n_face,
                            color: col,
                            meta: [40.0, 0.0, 1.0, 0.98],
                        });
                    }
                    idxs.extend_from_slice(&[vb, vb + 1, vb + 2]);
                    let vb2 = verts.len() as u32;
                    for p in [c0, tip, c1] {
                        verts.push(GpuEarthVertex {
                            pos: p,
                            normal: [0.0, 0.0, -n_face[2]],
                            color: col,
                            meta: [40.0, 0.0, 1.0, 0.98],
                        });
                    }
                    idxs.extend_from_slice(&[vb2, vb2 + 1, vb2 + 2]);
                }
            }

            let shear_n = r.force_n[0].hypot(r.force_n[2]);
            let shear_frac = (shear_n / max_res).clamp(0.0, 1.0) as f32;
            if shear_frac > 0.03 {
                let h_dir = dir_to_enu([r.force_n[0], 0.0, r.force_n[2]]);
                let h_len = (0.65 + shear_frac * (max_arrow_m * 0.85 - 0.65)).max(0.45);
                let tail = [base[0], base[1], base[2] + 0.16];
                let tip = [
                    tail[0] + h_dir[0] * h_len,
                    tail[1] + h_dir[1] * h_len,
                    tail[2],
                ];
                let h_col = [1.00, 0.68, 0.16, 0.92];
                push_prism_segment(&mut verts, &mut idxs, tail, tip, 0.06, h_col, 0.95);
            }

            let ring_col = [0.22, 0.88, 0.72, 0.65];
            let ring_r = 0.42_f32;
            for seg in 0..8 {
                let a0 = (seg as f32 / 8.0) * std::f32::consts::TAU;
                let a1 = ((seg + 1) as f32 / 8.0) * std::f32::consts::TAU;
                let p0 = [
                    base[0] + a0.cos() * ring_r,
                    base[1] + a0.sin() * ring_r,
                    base[2] + 0.06,
                ];
                let p1 = [
                    base[0] + a1.cos() * ring_r,
                    base[1] + a1.sin() * ring_r,
                    base[2] + 0.06,
                ];
                push_prism_segment(&mut verts, &mut idxs, p0, p1, 0.035, ring_col, 0.65);
            }
        }

        return GpuMeshPayload {
            vertices: verts,
            indices: idxs,
        };
    }

    let peak_val = match input.mode {
        ForceDiagramKind::BendingMoment => input
            .snapshot
            .members
            .iter()
            .map(|m| m.max_abs_moment_nm)
            .fold(1.0_f64, f64::max),
        ForceDiagramKind::ShearForce => input
            .snapshot
            .members
            .iter()
            .map(|m| m.max_abs_shear_n)
            .fold(1.0_f64, f64::max),
        ForceDiagramKind::AxialForce => input
            .snapshot
            .members
            .iter()
            .map(|m| m.max_abs_axial_n)
            .fold(1.0_f64, f64::max),
        _ => 1.0,
    }
    .max(1e-3);

    let max_amp_m = (1.65 * scale).clamp(0.4, 3.8);
    let n_segs = 8usize;
    let pos_fill = [0.18_f32, 0.76, 1.00, 0.62];
    let neg_fill = [1.00_f32, 0.34, 0.22, 0.66];
    let pos_edge = [0.48_f32, 0.90, 1.00, 0.96];
    let neg_edge = [1.00_f32, 0.56, 0.32, 0.96];

    for m in &input.snapshot.members {
        let p_a = model_to_enu(m.start_pos_m);
        let p_b = model_to_enu(m.end_pos_m);
        let ax = dir_to_enu(m.diagram_axis_model);
        let memb_dir = [p_b[0] - p_a[0], p_b[1] - p_a[1], p_b[2] - p_a[2]];
        let memb_len = (memb_dir[0] * memb_dir[0]
            + memb_dir[1] * memb_dir[1]
            + memb_dir[2] * memb_dir[2])
            .sqrt()
            .max(1e-4);
        let u_m = [
            memb_dir[0] / memb_len,
            memb_dir[1] / memb_len,
            memb_dir[2] / memb_len,
        ];
        let mut rn = [
            u_m[1] * ax[2] - u_m[2] * ax[1],
            u_m[2] * ax[0] - u_m[0] * ax[2],
            u_m[0] * ax[1] - u_m[1] * ax[0],
        ];
        let rn_len = (rn[0] * rn[0] + rn[1] * rn[1] + rn[2] * rn[2]).sqrt();
        if rn_len > 1e-4 {
            rn = [rn[0] / rn_len, rn[1] / rn_len, rn[2] / rn_len];
        } else {
            rn = [0.0, 0.0, 1.0];
        }

        let eval_val = |t: f64| -> f64 {
            match input.mode {
                ForceDiagramKind::BendingMoment => {
                    let l0 = (1.0 - t) * (1.0 - 2.0 * t);
                    let l1 = 4.0 * t * (1.0 - t);
                    let l2 = t * (2.0 * t - 1.0);
                    m.moment_start_nm * l0 + m.moment_mid_nm * l1 + m.moment_end_nm * l2
                }
                ForceDiagramKind::ShearForce => {
                    m.shear_start_n * (1.0 - t) + m.shear_end_n * t
                }
                ForceDiagramKind::AxialForce => m.axial_n,
                _ => 0.0,
            }
        };

        let mut base_pts = Vec::with_capacity(n_segs + 1);
        let mut top_pts = Vec::with_capacity(n_segs + 1);
        let mut vals = Vec::with_capacity(n_segs + 1);

        for i in 0..=n_segs {
            let t = i as f64 / n_segs as f64;
            let tf = t as f32;
            let v = eval_val(t);
            let amp = ((v / peak_val) as f32).clamp(-1.0, 1.0) * max_amp_m;
            let bp = [
                p_a[0] + (p_b[0] - p_a[0]) * tf,
                p_a[1] + (p_b[1] - p_a[1]) * tf,
                p_a[2] + (p_b[2] - p_a[2]) * tf,
            ];
            let tp = [
                bp[0] + ax[0] * amp,
                bp[1] + ax[1] * amp,
                bp[2] + ax[2] * amp,
            ];
            base_pts.push(bp);
            top_pts.push(tp);
            vals.push(v);
        }

        for i in 0..n_segs {
            let v_mid = 0.5 * (vals[i] + vals[i + 1]);
            if v_mid.abs() / peak_val < 0.005 {
                continue;
            }
            let (fill_col, edge_col) = if v_mid >= 0.0 {
                (pos_fill, pos_edge)
            } else {
                (neg_fill, neg_edge)
            };
            push_double_sided_quad(
                &mut verts,
                &mut idxs,
                base_pts[i],
                base_pts[i + 1],
                top_pts[i + 1],
                top_pts[i],
                rn,
                fill_col,
                0.35,
            );
            push_prism_segment(
                &mut verts,
                &mut idxs,
                top_pts[i],
                top_pts[i + 1],
                0.032,
                edge_col,
                0.96,
            );
        }
        if vals[0].abs() / peak_val >= 0.01 {
            let ec = if vals[0] >= 0.0 { pos_edge } else { neg_edge };
            push_prism_segment(&mut verts, &mut idxs, base_pts[0], top_pts[0], 0.028, ec, 0.94);
        }
        if vals[n_segs].abs() / peak_val >= 0.01 {
            let ec = if vals[n_segs] >= 0.0 { pos_edge } else { neg_edge };
            push_prism_segment(
                &mut verts,
                &mut idxs,
                base_pts[n_segs],
                top_pts[n_segs],
                0.028,
                ec,
                0.94,
            );
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// Pushes a 4-sided oriented 3D prism tube between `a` and `b` in ENU meters for unclipped WebGPU overlays.
fn push_rtc_tube_prism(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    a: [f32; 3],
    b: [f32; 3],
    radius: f32,
    col: [f32; 4],
    material_kind: f32,
    phase: f32,
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-5 {
        return;
    }
    let u = [d[0] / len, d[1] / len, d[2] / len];
    let up_ref = if u[2].abs() < 0.90 {
        [0.0_f32, 0.0, 1.0]
    } else {
        [1.0_f32, 0.0, 0.0]
    };
    let mut s1 = [
        u[1] * up_ref[2] - u[2] * up_ref[1],
        u[2] * up_ref[0] - u[0] * up_ref[2],
        u[0] * up_ref[1] - u[1] * up_ref[0],
    ];
    let s1_len = (s1[0] * s1[0] + s1[1] * s1[1] + s1[2] * s1[2])
        .sqrt()
        .max(1e-6);
    s1 = [s1[0] / s1_len, s1[1] / s1_len, s1[2] / s1_len];
    let s2 = [
        u[1] * s1[2] - u[2] * s1[1],
        u[2] * s1[0] - u[0] * s1[2],
        u[0] * s1[1] - u[1] * s1[0],
    ];
    let offsets = [
        [s1[0] * radius, s1[1] * radius, s1[2] * radius],
        [s2[0] * radius, s2[1] * radius, s2[2] * radius],
        [-s1[0] * radius, -s1[1] * radius, -s1[2] * radius],
        [-s2[0] * radius, -s2[1] * radius, -s2[2] * radius],
    ];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let o1 = offsets[i];
        let o2 = offsets[j];
        let a1 = [a[0] + o1[0], a[1] + o1[1], a[2] + o1[2]];
        let a2 = [a[0] + o2[0], a[1] + o2[1], a[2] + o2[2]];
        let b2 = [b[0] + o2[0], b[1] + o2[1], b[2] + o2[2]];
        let b1 = [b[0] + o1[0], b[1] + o1[1], b[2] + o1[2]];
        let n = [
            (o1[0] + o2[0]) * 0.5 / radius.max(1e-4),
            (o1[1] + o2[1]) * 0.5 / radius.max(1e-4),
            (o1[2] + o2[2]) * 0.5 / radius.max(1e-4),
        ];
        let base = verts.len() as u32;
        for p in [a1, a2, b2, b1] {
            verts.push(GpuEarthVertex {
                pos: p,
                normal: n,
                color: col,
                meta: [material_kind, 0.0, 1.0, phase],
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Pushes an axis-aligned 3D pin cube centered at `center` with half-extent `half_m`.
fn push_rtc_pin_cube(
    verts: &mut Vec<GpuEarthVertex>,
    idxs: &mut Vec<u32>,
    center: [f32; 3],
    half_m: f32,
    col: [f32; 4],
    material_kind: f32,
    phase: f32,
) {
    let h = half_m as f64;
    let fp = [
        [center[0] as f64 - h, center[1] as f64 - h],
        [center[0] as f64 + h, center[1] as f64 - h],
        [center[0] as f64 + h, center[1] as f64 + h],
        [center[0] as f64 - h, center[1] as f64 + h],
    ];
    push_box_prism_with_phase(
        verts,
        idxs,
        &fp,
        center[2] - half_m,
        center[2] + half_m,
        col,
        material_kind,
        phase,
    );
}

/// GPU input payload for Update `v0.9.3.4` (`4/10 -> v0.9.4`) Interactive 3D Section-Box
/// Wireframe Cage & 6 Face Handles (`material_kind = 41.0`).
#[derive(Debug, Clone)]
pub struct SectionBoxGizmoGpuInput<'a> {
    pub section: &'a crate::views::universal_canvas::SectionBoxConfig,
    pub hovered_face: crate::views::universal_canvas::SectionBoxFaceHandle,
    pub active_face: crate::views::universal_canvas::SectionBoxFaceHandle,
}

/// Builds the unclipped 3D Pure WebGPU Section-Box wireframe cage (`12` edges),
/// `6` interactive face-center drag handles (`±X / ±Y / ±Z`), and translucent cutting-plane
/// preview quad for hovered/active faces (`material_kind = 41.0`).
pub fn build_rtc_section_box_gizmo_mesh(input: &SectionBoxGizmoGpuInput<'_>) -> GpuMeshPayload {
    use crate::views::universal_canvas::SectionBoxFaceHandle;

    if !input.section.enabled || !input.section.show_wireframe {
        return GpuMeshPayload::default();
    }

    let (lo, hi) = input.section.normalized_bounds();
    let mut verts: Vec<GpuEarthVertex> = Vec::with_capacity(640);
    let mut idxs: Vec<u32> = Vec::with_capacity(1024);

    let push_prism = |verts: &mut Vec<GpuEarthVertex>,
                      idxs: &mut Vec<u32>,
                      a: [f32; 3],
                      b: [f32; 3],
                      radius: f32,
                      col: [f32; 4],
                      phase: f32| {
        push_rtc_tube_prism(verts, idxs, a, b, radius, col, 41.0, phase);
    };

    // 1. 12 Crisp Wireframe Bounding-Box Edges
    let corners = [
        [lo[0], lo[1], lo[2]],
        [hi[0], lo[1], lo[2]],
        [hi[0], hi[1], lo[2]],
        [lo[0], hi[1], lo[2]],
        [lo[0], lo[1], hi[2]],
        [hi[0], lo[1], hi[2]],
        [hi[0], hi[1], hi[2]],
        [lo[0], hi[1], hi[2]],
    ];
    let edge_pairs = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let edge_col = [0.20_f32, 0.86, 0.98, 0.84];
    for (i0, i1) in edge_pairs {
        push_prism(
            &mut verts,
            &mut idxs,
            corners[i0],
            corners[i1],
            0.045,
            edge_col,
            0.35,
        );
    }

    // 2. 6 Interactive Face-Center Handles (±X, ±Y, ±Z) + Active/Hovered Plane Preview
    for &face in SectionBoxFaceHandle::ALL_FACES {
        let Some(center) = input.section.face_center_enu(face) else {
            continue;
        };
        let n = face.outward_normal();
        let is_active = face == input.active_face;
        let is_hovered = face == input.hovered_face;

        let (col, phase, grip_half) = if is_active {
            ([1.00_f32, 0.88, 0.28, 0.98], 0.98_f32, 0.32_f32)
        } else if is_hovered {
            ([0.98_f32, 0.56, 0.16, 0.95], 0.92_f32, 0.30_f32)
        } else {
            let c = match face.axis_index() {
                Some(0) => [0.94_f32, 0.34, 0.34, 0.88],
                Some(1) => [0.22_f32, 0.86, 0.52, 0.88],
                _ => [0.24_f32, 0.78, 0.98, 0.88],
            };
            (c, 0.85_f32, 0.24_f32)
        };

        // Grip cube centered on the face
        let gx0 = center[0] as f64 - grip_half as f64;
        let gx1 = center[0] as f64 + grip_half as f64;
        let gy0 = center[1] as f64 - grip_half as f64;
        let gy1 = center[1] as f64 + grip_half as f64;
        let gfp = [[gx0, gy0], [gx1, gy0], [gx1, gy1], [gx0, gy1]];
        push_box_prism_with_phase(
            &mut verts,
            &mut idxs,
            &gfp,
            center[2] - grip_half,
            center[2] + grip_half,
            col,
            41.0,
            phase,
        );

        // Outward stem + pyramid arrow tip pointing along face outward normal
        let stem_end = [
            center[0] + n[0] * 0.65,
            center[1] + n[1] * 0.65,
            center[2] + n[2] * 0.65,
        ];
        let tip = [
            center[0] + n[0] * 1.05,
            center[1] + n[1] * 1.05,
            center[2] + n[2] * 1.05,
        ];
        push_prism(&mut verts, &mut idxs, center, stem_end, 0.055, col, phase);

        let up_ref = if n[2].abs() < 0.90 {
            [0.0_f32, 0.0, 1.0]
        } else {
            [1.0_f32, 0.0, 0.0]
        };
        let mut t1 = [
            n[1] * up_ref[2] - n[2] * up_ref[1],
            n[2] * up_ref[0] - n[0] * up_ref[2],
            n[0] * up_ref[1] - n[1] * up_ref[0],
        ];
        let t1_len = (t1[0] * t1[0] + t1[1] * t1[1] + t1[2] * t1[2])
            .sqrt()
            .max(1e-6);
        t1 = [t1[0] / t1_len, t1[1] / t1_len, t1[2] / t1_len];
        let t2 = [
            n[1] * t1[2] - n[2] * t1[1],
            n[2] * t1[0] - n[0] * t1[2],
            n[0] * t1[1] - n[1] * t1[0],
        ];
        let hw = 0.16_f32;
        let base_pts = [
            [
                stem_end[0] + t1[0] * hw,
                stem_end[1] + t1[1] * hw,
                stem_end[2] + t1[2] * hw,
            ],
            [
                stem_end[0] + t2[0] * hw,
                stem_end[1] + t2[1] * hw,
                stem_end[2] + t2[2] * hw,
            ],
            [
                stem_end[0] - t1[0] * hw,
                stem_end[1] - t1[1] * hw,
                stem_end[2] - t1[2] * hw,
            ],
            [
                stem_end[0] - t2[0] * hw,
                stem_end[1] - t2[1] * hw,
                stem_end[2] - t2[2] * hw,
            ],
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            let b0 = verts.len() as u32;
            for p in [base_pts[i], base_pts[j], tip] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n,
                    color: col,
                    meta: [41.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[b0, b0 + 1, b0 + 2]);
            let b1 = verts.len() as u32;
            for p in [base_pts[i], tip, base_pts[j]] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: [-n[0], -n[1], -n[2]],
                    color: col,
                    meta: [41.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[b1, b1 + 1, b1 + 2]);
        }

        // Translucent cutting-plane highlight quad when hovered or actively dragged
        if is_active || is_hovered {
            let plane_quad: [[f32; 3]; 4] = match face {
                SectionBoxFaceHandle::MinX => [corners[0], corners[3], corners[7], corners[4]],
                SectionBoxFaceHandle::MaxX => [corners[1], corners[2], corners[6], corners[5]],
                SectionBoxFaceHandle::MinY => [corners[0], corners[1], corners[5], corners[4]],
                SectionBoxFaceHandle::MaxY => [corners[3], corners[2], corners[6], corners[7]],
                SectionBoxFaceHandle::MinZ => [corners[0], corners[1], corners[2], corners[3]],
                SectionBoxFaceHandle::MaxZ => [corners[4], corners[5], corners[6], corners[7]],
                SectionBoxFaceHandle::None => [corners[0]; 4],
            };
            let pcol = [col[0], col[1], col[2], if is_active { 0.18 } else { 0.12 }];
            let pb = verts.len() as u32;
            for p in plane_quad {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n,
                    color: pcol,
                    meta: [41.0, 0.0, 1.0, 0.12],
                });
            }
            idxs.extend_from_slice(&[pb, pb + 1, pb + 2, pb, pb + 2, pb + 3]);
            let pb2 = verts.len() as u32;
            for p in plane_quad {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: [-n[0], -n[1], -n[2]],
                    color: pcol,
                    meta: [41.0, 0.0, 1.0, 0.12],
                });
            }
            idxs.extend_from_slice(&[pb2, pb2 + 2, pb2 + 1, pb2, pb2 + 3, pb2 + 2]);
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.3.6` (`6/10 -> v0.9.4`) Interactive 3D Measurement &
/// Annotation Overlays (`material_kind = 42.0`).
#[derive(Debug, Clone)]
pub struct Measure3DOverlayGpuInput<'a> {
    pub state: &'a SpatialMeasure3DState,
}

/// Builds the unclipped 3D Pure WebGPU measurement lines, right-triangle `ΔXY / ΔZ` projection guides,
/// vertical clear-height plumb shafts, emerald polygon fills, and live rubber-band previews (`material_kind = 42.0`).
pub fn build_rtc_measure_3d_mesh(input: &Measure3DOverlayGpuInput<'_>) -> GpuMeshPayload {
    let st = input.state;
    if !st.show_annotations && !st.active {
        return GpuMeshPayload::default();
    }

    let mut verts: Vec<GpuEarthVertex> = Vec::with_capacity(512);
    let mut idxs: Vec<u32> = Vec::with_capacity(1024);

    if st.show_annotations {
        for ann in &st.pinned {
            let pts = &ann.points_enu_m;
            if pts.is_empty() {
                continue;
            }
            match ann.mode {
                SpatialMeasureMode::Distance3D => {
                    let col = [0.22_f32, 0.78, 0.98, 0.94];
                    let guide_col = [0.22_f32, 0.78, 0.98, 0.42];
                    for &pt in pts {
                        push_rtc_pin_cube(&mut verts, &mut idxs, pt, 0.11, col, 42.0, 0.92);
                    }
                    for w in pts.windows(2) {
                        let a = w[0];
                        let b = w[1];
                        push_rtc_tube_prism(&mut verts, &mut idxs, a, b, 0.042, col, 42.0, 0.45);
                        let dx = b[0] - a[0];
                        let dy = b[1] - a[1];
                        let dz = (b[2] - a[2]).abs();
                        let dxy = (dx * dx + dy * dy).sqrt();
                        if dz > 0.05 && dxy > 0.05 {
                            let corner = [b[0], b[1], a[2]];
                            push_rtc_tube_prism(
                                &mut verts,
                                &mut idxs,
                                a,
                                corner,
                                0.022,
                                guide_col,
                                42.0,
                                0.25,
                            );
                            push_rtc_tube_prism(
                                &mut verts,
                                &mut idxs,
                                corner,
                                b,
                                0.022,
                                guide_col,
                                42.0,
                                0.25,
                            );
                        }
                    }
                }
                SpatialMeasureMode::ClearHeight => {
                    if pts.len() >= 2 {
                        let a = pts[0];
                        let b = pts[pts.len() - 1];
                        let col = [0.98_f32, 0.68, 0.14, 0.95];
                        let bridge_col = [0.98_f32, 0.68, 0.14, 0.46];
                        let top_plumb = [a[0], a[1], b[2]];
                        push_rtc_tube_prism(
                            &mut verts,
                            &mut idxs,
                            a,
                            top_plumb,
                            0.048,
                            col,
                            42.0,
                            0.55,
                        );
                        for cap_pt in [a, top_plumb] {
                            push_rtc_tube_prism(
                                &mut verts,
                                &mut idxs,
                                [cap_pt[0] - 0.35, cap_pt[1], cap_pt[2]],
                                [cap_pt[0] + 0.35, cap_pt[1], cap_pt[2]],
                                0.032,
                                col,
                                42.0,
                                0.72,
                            );
                            push_rtc_tube_prism(
                                &mut verts,
                                &mut idxs,
                                [cap_pt[0], cap_pt[1] - 0.35, cap_pt[2]],
                                [cap_pt[0], cap_pt[1] + 0.35, cap_pt[2]],
                                0.032,
                                col,
                                42.0,
                                0.72,
                            );
                        }
                        push_rtc_pin_cube(&mut verts, &mut idxs, a, 0.11, col, 42.0, 0.92);
                        push_rtc_pin_cube(&mut verts, &mut idxs, b, 0.11, col, 42.0, 0.92);
                        let horiz_off =
                            ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                        if horiz_off > 0.05 {
                            push_rtc_tube_prism(
                                &mut verts,
                                &mut idxs,
                                top_plumb,
                                b,
                                0.024,
                                bridge_col,
                                42.0,
                                0.25,
                            );
                        }
                    }
                }
                SpatialMeasureMode::PolygonArea => {
                    let edge_col = [0.14_f32, 0.84, 0.56, 0.94];
                    let fill_col = [0.14_f32, 0.84, 0.56, 0.24];
                    for &pt in pts {
                        push_rtc_pin_cube(&mut verts, &mut idxs, pt, 0.10, edge_col, 42.0, 0.92);
                    }
                    let n = pts.len();
                    for i in 0..n {
                        let a = pts[i];
                        let b = pts[(i + 1) % n];
                        push_rtc_tube_prism(
                            &mut verts,
                            &mut idxs,
                            a,
                            b,
                            0.045,
                            edge_col,
                            42.0,
                            0.50,
                        );
                    }
                    if n >= 3 {
                        let centroid = ann.anchor_enu_m();
                        let base = verts.len() as u32;
                        verts.push(GpuEarthVertex {
                            pos: centroid,
                            normal: [0.0, 0.0, 1.0],
                            color: fill_col,
                            meta: [42.0, 0.0, 1.0, 0.18],
                        });
                        for &pt in pts {
                            verts.push(GpuEarthVertex {
                                pos: pt,
                                normal: [0.0, 0.0, 1.0],
                                color: fill_col,
                                meta: [42.0, 0.0, 1.0, 0.18],
                            });
                        }
                        for i in 0..n {
                            let i1 = 1 + i as u32;
                            let i2 = 1 + ((i + 1) % n) as u32;
                            // Double-sided translucent polygon fill
                            idxs.extend_from_slice(&[base, base + i1, base + i2]);
                            idxs.extend_from_slice(&[base, base + i2, base + i1]);
                        }
                    }
                }
            }
        }
    }

    if st.active {
        let preview_col = [1.0_f32, 0.86, 0.28, 0.94];
        for &pt in &st.pending_points_enu_m {
            push_rtc_pin_cube(&mut verts, &mut idxs, pt, 0.12, preview_col, 42.0, 0.95);
        }
        for w in st.pending_points_enu_m.windows(2) {
            push_rtc_tube_prism(
                &mut verts,
                &mut idxs,
                w[0],
                w[1],
                0.040,
                preview_col,
                42.0,
                0.60,
            );
        }
        if let Some(hp) = st.hover_point_enu_m {
            push_rtc_pin_cube(&mut verts, &mut idxs, hp, 0.13, preview_col, 42.0, 0.96);
            if let Some(&last_pt) = st.pending_points_enu_m.last() {
                push_rtc_tube_prism(
                    &mut verts,
                    &mut idxs,
                    last_pt,
                    hp,
                    0.036,
                    preview_col,
                    42.0,
                    0.55,
                );
            }
            if st.mode == SpatialMeasureMode::PolygonArea && st.pending_points_enu_m.len() >= 2 {
                push_rtc_tube_prism(
                    &mut verts,
                    &mut idxs,
                    hp,
                    st.pending_points_enu_m[0],
                    0.026,
                    [1.0_f32, 0.86, 0.28, 0.52],
                    42.0,
                    0.35,
                );
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.5 (1/10)` 3D WebGPU Structural Load Arrows Overlay
/// (`material_kind = 43.0`) visualizing gravity, lateral, and custom point/line/area loads.
#[derive(Debug, Clone)]
pub struct LoadArrowsGpuInput<'a> {
    pub snapshot: Option<&'a crate::core::StructuralForceDiagramSnapshot>,
    pub project: &'a crate::core::BimProject,
    pub scale: f32,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU structural load arrows (`material_kind = 43.0`) for applied
/// gravity/lateral nodal loads and user-authored `BimCustomLoad` overlays in ENU coordinates.
pub fn build_rtc_load_arrows_mesh(input: &LoadArrowsGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::{AppliedLoadKind, BimCustomLoadKind, RunCategory};

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
        let ex = p[0] * cr - p[2] * sr;
        let ey = p[0] * sr + p[2] * cr;
        [ex as f32, ey as f32, p[1] as f32]
    };
    let dir_to_enu = |d: [f64; 3]| -> [f32; 3] {
        let ex = d[0] * cr - d[2] * sr;
        let ey = d[0] * sr + d[2] * cr;
        let dz = d[1];
        let len = (ex * ex + ey * ey + dz * dz).sqrt().max(1e-6);
        [(ex / len) as f32, (ey / len) as f32, (dz / len) as f32]
    };
    let mm_to_enu = |x_mm: f64, y_mm: f64, elev_m: f64| -> [f32; 3] {
        model_to_enu([x_mm * 1e-3, elev_m, y_mm * 1e-3])
    };

    let scale = input.scale.clamp(0.25, 3.0);
    let mut verts: Vec<GpuEarthVertex> = Vec::new();
    let mut idxs: Vec<u32> = Vec::new();

    let push_3d_arrow = |verts: &mut Vec<GpuEarthVertex>,
                         idxs: &mut Vec<u32>,
                         tip_enu: [f32; 3],
                         dir_enu: [f32; 3],
                         len_m: f32,
                         shaft_r: f32,
                         head_len: f32,
                         head_r: f32,
                         col: [f32; 4],
                         phase: f32| {
        let dl = (dir_enu[0] * dir_enu[0] + dir_enu[1] * dir_enu[1] + dir_enu[2] * dir_enu[2])
            .sqrt();
        if dl < 1e-5 || len_m <= 1e-4 {
            return;
        }
        let u = [dir_enu[0] / dl, dir_enu[1] / dl, dir_enu[2] / dl];
        let hl = head_len.min(len_m * 0.45).max(0.12);
        let tail = [
            tip_enu[0] - u[0] * len_m,
            tip_enu[1] - u[1] * len_m,
            tip_enu[2] - u[2] * len_m,
        ];
        let neck = [
            tip_enu[0] - u[0] * hl,
            tip_enu[1] - u[1] * hl,
            tip_enu[2] - u[2] * hl,
        ];
        push_rtc_tube_prism(verts, idxs, tail, neck, shaft_r, col, 43.0, phase * 0.55);

        let up_ref = if u[2].abs() < 0.90 {
            [0.0_f32, 0.0, 1.0]
        } else {
            [1.0_f32, 0.0, 0.0]
        };
        let mut s1 = [
            u[1] * up_ref[2] - u[2] * up_ref[1],
            u[2] * up_ref[0] - u[0] * up_ref[2],
            u[0] * up_ref[1] - u[1] * up_ref[0],
        ];
        let s1_len = (s1[0] * s1[0] + s1[1] * s1[1] + s1[2] * s1[2]).sqrt().max(1e-6);
        s1 = [s1[0] / s1_len, s1[1] / s1_len, s1[2] / s1_len];
        let s2 = [
            u[1] * s1[2] - u[2] * s1[1],
            u[2] * s1[0] - u[0] * s1[2],
            u[0] * s1[1] - u[1] * s1[0],
        ];

        let ring = [
            [neck[0] + s1[0] * head_r, neck[1] + s1[1] * head_r, neck[2] + s1[2] * head_r],
            [neck[0] + s2[0] * head_r, neck[1] + s2[1] * head_r, neck[2] + s2[2] * head_r],
            [neck[0] - s1[0] * head_r, neck[1] - s1[1] * head_r, neck[2] - s1[2] * head_r],
            [neck[0] - s2[0] * head_r, neck[1] - s2[1] * head_r, neck[2] - s2[2] * head_r],
        ];
        for i in 0..4 {
            let p_a = ring[i];
            let p_b = ring[(i + 1) % 4];
            let e1 = [p_b[0] - p_a[0], p_b[1] - p_a[1], p_b[2] - p_a[2]];
            let e2 = [tip_enu[0] - p_a[0], tip_enu[1] - p_a[1], tip_enu[2] - p_a[2]];
            let mut face_n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let face_n_len =
                (face_n[0] * face_n[0] + face_n[1] * face_n[1] + face_n[2] * face_n[2])
                    .sqrt()
                    .max(1e-6);
            face_n = [
                face_n[0] / face_n_len,
                face_n[1] / face_n_len,
                face_n[2] / face_n_len,
            ];
            let tb = verts.len() as u32;
            for p in [p_a, p_b, tip_enu] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: face_n,
                    color: col,
                    meta: [43.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[tb, tb + 1, tb + 2]);
        }
        let cap_b = verts.len() as u32;
        let back_n = [-u[0], -u[1], -u[2]];
        for p in ring {
            verts.push(GpuEarthVertex {
                pos: p,
                normal: back_n,
                color: col,
                meta: [43.0, 0.0, 1.0, phase * 0.65],
            });
        }
        idxs.extend_from_slice(&[cap_b, cap_b + 2, cap_b + 1, cap_b, cap_b + 3, cap_b + 2]);
    };

    // 1. Auto-coupled FEM nodal gravity & lateral arrows from StructuralForceDiagramSnapshot
    if let Some(snap) = input.snapshot {
        let max_mag = snap
            .applied_loads
            .iter()
            .map(|a| a.magnitude_kn)
            .fold(1.0_f64, f64::max);
        for ld in &snap.applied_loads {
            let tip = model_to_enu(ld.pos_model_m);
            let dir = dir_to_enu(ld.force_kn);
            let frac = (ld.magnitude_kn / max_mag).clamp(0.25, 1.0) as f32;
            let len_m = (0.75 + 1.35 * frac) * scale;
            let col = match ld.kind {
                AppliedLoadKind::GravityPoint => [0.98_f32, 0.65, 0.20, 0.92],
                AppliedLoadKind::LateralPoint => [0.18_f32, 0.78, 0.98, 0.92],
                _ => [0.96_f32, 0.36, 0.86, 0.95],
            };
            push_3d_arrow(
                &mut verts,
                &mut idxs,
                tip,
                dir,
                len_m,
                0.042,
                0.32,
                0.125,
                col,
                0.85,
            );
        }
    }

    // 2. User-authored BimCustomLoad overlays (PointNodal, LineDistributed, AreaFloor)
    for cl in &input.project.custom_loads {
        let elev_m = input.project.level_elevation(cl.level_id) * 1e-3;
        let vec_len = (cl.fx_kn * cl.fx_kn + cl.fy_kn * cl.fy_kn + cl.fz_kn * cl.fz_kn).sqrt();
        let force_dir = if vec_len > 1e-4 {
            dir_to_enu([cl.fx_kn, cl.fy_kn, cl.fz_kn])
        } else {
            [0.0, 0.0, -1.0]
        };

        match cl.kind {
            BimCustomLoadKind::PointNodal => {
                let tip = mm_to_enu(cl.pos_mm.0, cl.pos_mm.1, elev_m);
                let len_m = (1.15 + (vec_len / 120.0).clamp(0.0, 1.2) as f32) * scale;
                push_3d_arrow(
                    &mut verts,
                    &mut idxs,
                    tip,
                    force_dir,
                    len_m,
                    0.058,
                    0.38,
                    0.16,
                    [0.96_f32, 0.36, 0.86, 0.96],
                    0.98,
                );
            }
            BimCustomLoadKind::LineDistributed => {
                let col = [0.76_f32, 0.42, 0.99, 0.94];
                let mut target_runs: Vec<&crate::core::BimRun> = if let Some(tid) = cl.target_element_id {
                    input.project.runs.iter().filter(|r| r.id == tid).collect()
                } else {
                    input
                        .project
                        .runs
                        .iter()
                        .filter(|r| {
                            r.level_id == cl.level_id
                                && matches!(
                                    r.category,
                                    RunCategory::StructuralBeam | RunCategory::StructuralBrace
                                )
                        })
                        .collect()
                };
                if target_runs.is_empty() && cl.target_element_id.is_none() {
                    target_runs = input
                        .project
                        .runs
                        .iter()
                        .filter(|r| {
                            matches!(
                                r.category,
                                RunCategory::StructuralBeam | RunCategory::StructuralBrace
                            )
                        })
                        .collect();
                }
                let len_m = (0.95 + (vec_len / 35.0).clamp(0.0, 1.0) as f32) * scale;
                if target_runs.is_empty() {
                    let tip = mm_to_enu(cl.pos_mm.0, cl.pos_mm.1, elev_m);
                    push_3d_arrow(
                        &mut verts,
                        &mut idxs,
                        tip,
                        force_dir,
                        len_m,
                        0.050,
                        0.32,
                        0.135,
                        col,
                        0.95,
                    );
                } else {
                    for r in target_runs {
                        let r_elev_m = input.project.level_elevation(r.level_id) * 1e-3;
                        let p0 = mm_to_enu(r.start.0, r.start.1, r_elev_m + r.start_offset_mm * 1e-3);
                        let p1 = mm_to_enu(r.end.0, r.end.1, r_elev_m + r.end_offset_mm * 1e-3);
                        let mut rail_pts = Vec::with_capacity(5);
                        for k in 0..5 {
                            let t = k as f32 / 4.0;
                            let tip = [
                                p0[0] + (p1[0] - p0[0]) * t,
                                p0[1] + (p1[1] - p0[1]) * t,
                                p0[2] + (p1[2] - p0[2]) * t,
                            ];
                            let tail = [
                                tip[0] - force_dir[0] * len_m,
                                tip[1] - force_dir[1] * len_m,
                                tip[2] - force_dir[2] * len_m,
                            ];
                            rail_pts.push(tail);
                            push_3d_arrow(
                                &mut verts,
                                &mut idxs,
                                tip,
                                force_dir,
                                len_m,
                                0.036,
                                0.28,
                                0.11,
                                col,
                                0.92,
                            );
                        }
                        if let (Some(&ra), Some(&rb)) = (rail_pts.first(), rail_pts.last()) {
                            push_rtc_tube_prism(&mut verts, &mut idxs, ra, rb, 0.038, col, 43.0, 0.85);
                        }
                    }
                }
            }
            BimCustomLoadKind::AreaFloor => {
                let arrow_col = [0.96_f32, 0.72, 0.18, 0.94];
                let pad_col = [0.96_f32, 0.72, 0.18, 0.26];
                let mut min_x = f64::INFINITY;
                let mut max_x = f64::NEG_INFINITY;
                let mut min_y = f64::INFINITY;
                let mut max_y = f64::NEG_INFINITY;
                if let Some(tid) = cl.target_element_id {
                    if let Some(sl) = input.project.slabs.iter().find(|s| s.id == tid) {
                        for p in &sl.boundary {
                            min_x = min_x.min(p.0);
                            max_x = max_x.max(p.0);
                            min_y = min_y.min(p.1);
                            max_y = max_y.max(p.1);
                        }
                    }
                } else {
                    for sl in input.project.slabs.iter().filter(|s| s.level_id == cl.level_id) {
                        for p in &sl.boundary {
                            min_x = min_x.min(p.0);
                            max_x = max_x.max(p.0);
                            min_y = min_y.min(p.1);
                            max_y = max_y.max(p.1);
                        }
                    }
                }
                if !min_x.is_finite() {
                    min_x = cl.pos_mm.0 - 3000.0;
                    max_x = cl.pos_mm.0 + 3000.0;
                    min_y = cl.pos_mm.1 - 3000.0;
                    max_y = cl.pos_mm.1 + 3000.0;
                }
                let pad_z = elev_m + 0.15;
                let c0 = mm_to_enu(min_x, min_y, pad_z);
                let c1 = mm_to_enu(max_x, min_y, pad_z);
                let c2 = mm_to_enu(max_x, max_y, pad_z);
                let c3 = mm_to_enu(min_x, max_y, pad_z);
                let base = verts.len() as u32;
                for p in [c0, c1, c2, c3] {
                    verts.push(GpuEarthVertex {
                        pos: p,
                        normal: [0.0, 0.0, 1.0],
                        color: pad_col,
                        meta: [43.0, 0.0, 1.0, 0.35],
                    });
                }
                idxs.extend_from_slice(&[
                    base, base + 1, base + 2, base, base + 2, base + 3,
                    base, base + 2, base + 1, base, base + 3, base + 2,
                ]);

                let len_m = (0.85 + (vec_len / 12.0).clamp(0.0, 0.9) as f32) * scale;
                for ix in 0..3 {
                    let fx = 0.20 + 0.30 * ix as f64;
                    let x_mm = min_x + (max_x - min_x) * fx;
                    for iy in 0..3 {
                        let fy = 0.20 + 0.30 * iy as f64;
                        let y_mm = min_y + (max_y - min_y) * fy;
                        let tip = mm_to_enu(x_mm, y_mm, pad_z);
                        push_3d_arrow(
                            &mut verts,
                            &mut idxs,
                            tip,
                            force_dir,
                            len_m,
                            0.036,
                            0.26,
                            0.11,
                            arrow_col,
                            0.88,
                        );
                    }
                }
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.5 (2/10)` 3D Story Drift, Torsional Irregularity &
/// Soft-Story Elevation Bands (`material_kind = 44.0`).
#[derive(Debug, Clone)]
pub struct StoryDriftGpuInput<'a> {
    pub report: &'a crate::core::StoryDriftAuditReport,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU story-level compliance perimeter bands, sway direction shafts,
/// and torsional corner beacons (`material_kind = 44.0`) in ENU meters.
pub fn build_rtc_story_drift_mesh(input: &StoryDriftGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::{StoryComplianceStatus, TorsionalIrregularityStatus};

    if input.report.stories.is_empty() {
        return GpuMeshPayload::default();
    }

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let model_to_enu = |p: [f64; 3]| -> [f32; 3] {
        let ex = p[0] * cr - p[2] * sr;
        let ey = p[0] * sr + p[2] * cr;
        [ex as f32, ey as f32, p[1] as f32]
    };

    let mut verts: Vec<GpuEarthVertex> = Vec::with_capacity(input.report.stories.len() * 80);
    let mut idxs: Vec<u32> = Vec::with_capacity(input.report.stories.len() * 140);

    let push_double_sided_quad =
        |verts: &mut Vec<GpuEarthVertex>,
         idxs: &mut Vec<u32>,
         p0: [f32; 3],
         p1: [f32; 3],
         p2: [f32; 3],
         p3: [f32; 3],
         n: [f32; 3],
         col: [f32; 4],
         phase: f32| {
            let base = verts.len() as u32;
            for p in [p0, p1, p2, p3] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n,
                    color: col,
                    meta: [44.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            let b2 = verts.len() as u32;
            let n_inv = [-n[0], -n[1], -n[2]];
            for p in [p0, p1, p2, p3] {
                verts.push(GpuEarthVertex {
                    pos: p,
                    normal: n_inv,
                    color: col,
                    meta: [44.0, 0.0, 1.0, phase],
                });
            }
            idxs.extend_from_slice(&[b2, b2 + 2, b2 + 1, b2, b2 + 3, b2 + 2]);
        };

    for st in &input.report.stories {
        let mut min_x = st.min_xz_m[0];
        let mut max_x = st.max_xz_m[0];
        let mut min_z = st.min_xz_m[1];
        let mut max_z = st.max_xz_m[1];
        if (max_x - min_x).abs() < 0.5 || (max_z - min_z).abs() < 0.5 {
            min_x = -3.0;
            max_x = 3.0;
            min_z = -3.0;
            max_z = 3.0;
        }
        let margin = 0.38;
        min_x -= margin;
        max_x += margin;
        min_z -= margin;
        max_z += margin;

        let z_lo = st.top_elev_m - 0.38;
        let z_hi = st.top_elev_m + 0.08;

        let (fill_col, rim_col) = match st.status {
            StoryComplianceStatus::Pass => (
                [0.16_f32, 0.84, 0.54, 0.36],
                [0.20_f32, 0.96, 0.64, 0.94],
            ),
            StoryComplianceStatus::Warning => (
                [0.98_f32, 0.68, 0.16, 0.46],
                [1.00_f32, 0.80, 0.24, 0.96],
            ),
            StoryComplianceStatus::Fail => (
                [0.96_f32, 0.24, 0.34, 0.54],
                [1.00_f32, 0.34, 0.42, 0.98],
            ),
        };

        let corners_lo = [
            model_to_enu([min_x, z_lo, min_z]),
            model_to_enu([max_x, z_lo, min_z]),
            model_to_enu([max_x, z_lo, max_z]),
            model_to_enu([min_x, z_lo, max_z]),
        ];
        let corners_hi = [
            model_to_enu([min_x, z_hi, min_z]),
            model_to_enu([max_x, z_hi, min_z]),
            model_to_enu([max_x, z_hi, max_z]),
            model_to_enu([min_x, z_hi, max_z]),
        ];

        for i in 0..4 {
            let j = (i + 1) % 4;
            let p0 = corners_lo[i];
            let p1 = corners_lo[j];
            let p2 = corners_hi[j];
            let p3 = corners_hi[i];
            let ex = p1[0] - p0[0];
            let ey = p1[1] - p0[1];
            let len = ex.hypot(ey).max(1e-5);
            let n = [ey / len, -ex / len, 0.0];
            push_double_sided_quad(&mut verts, &mut idxs, p0, p1, p2, p3, n, fill_col, 0.40);
            push_rtc_tube_prism(&mut verts, &mut idxs, p0, p1, 0.028, rim_col, 44.0, 0.92);
            push_rtc_tube_prism(&mut verts, &mut idxs, p3, p2, 0.032, rim_col, 44.0, 0.92);
        }

        // Sway direction shaft projecting outward from front-center of story
        let cx = 0.5 * (min_x + max_x);
        let cz = 0.5 * (min_z + max_z);
        let sway_len = 0.9 + 1.4 * st.drift_utilization.clamp(0.0, 1.5);
        let d_len = st.mean_drift_dir_xz[0].hypot(st.mean_drift_dir_xz[1]).max(1e-6);
        let dx = st.mean_drift_dir_xz[0] / d_len;
        let dz = st.mean_drift_dir_xz[1] / d_len;
        let start_edge = model_to_enu([
            cx + dx * 0.5 * (max_x - min_x),
            st.top_elev_m,
            cz + dz * 0.5 * (max_z - min_z),
        ]);
        let end_tip = model_to_enu([
            cx + dx * (0.5 * (max_x - min_x) + sway_len),
            st.top_elev_m,
            cz + dz * (0.5 * (max_z - min_z) + sway_len),
        ]);
        push_rtc_tube_prism(
            &mut verts,
            &mut idxs,
            start_edge,
            end_tip,
            0.048,
            rim_col,
            44.0,
            0.95,
        );
        push_rtc_pin_cube(&mut verts, &mut idxs, end_tip, 0.14, rim_col, 44.0, 0.96);

        // Torsional irregularity corner beacons
        if st.torsional_status != TorsionalIrregularityStatus::Regular {
            let beacon_col = if st.torsional_status == TorsionalIrregularityStatus::ExtremeTorsional1b {
                [1.0_f32, 0.24, 0.36, 0.98]
            } else {
                [1.0_f32, 0.72, 0.16, 0.96]
            };
            for corner in corners_hi {
                push_rtc_pin_cube(&mut verts, &mut idxs, corner, 0.22, beacon_col, 44.0, 0.98);
            }
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.5 (3/10)` 3D Structural Grid Lines & Level Datum Handles
/// (`material_kind = 45.0`).
#[derive(Debug, Clone)]
pub struct GridDatumGpuInput<'a> {
    pub project: &'a crate::core::BimProject,
    pub active_story_idx: usize,
    pub show_grids: bool,
    pub show_levels: bool,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU structural grid axes (`BimGrid`) and parametric level datum frames
/// (`BimLevel`) with end bubble anchors and elevation tick handles (`material_kind = 45.0`).
pub fn build_rtc_grid_datum_mesh(input: &GridDatumGpuInput<'_>) -> GpuMeshPayload {
    if (!input.show_grids && !input.show_levels)
        || (input.project.grids.is_empty() && input.project.levels.is_empty())
    {
        return GpuMeshPayload::default();
    }

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let mm_to_enu = |x_mm: f64, y_mm: f64, elev_m: f64| -> [f32; 3] {
        let xm = x_mm * 1e-3;
        let zm = y_mm * 1e-3;
        let ex = xm * cr - zm * sr;
        let ey = xm * sr + zm * cr;
        [ex as f32, ey as f32, elev_m as f32]
    };

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for g in &input.project.grids {
        min_x = min_x.min(g.start.0).min(g.end.0);
        max_x = max_x.max(g.start.0).max(g.end.0);
        min_y = min_y.min(g.start.1).min(g.end.1);
        max_y = max_y.max(g.start.1).max(g.end.1);
    }
    for c in &input.project.columns {
        min_x = min_x.min(c.pos.0);
        max_x = max_x.max(c.pos.0);
        min_y = min_y.min(c.pos.1);
        max_y = max_y.max(c.pos.1);
    }
    for r in &input.project.runs {
        min_x = min_x.min(r.start.0).min(r.end.0);
        max_x = max_x.max(r.start.0).max(r.end.0);
        min_y = min_y.min(r.start.1).min(r.end.1);
        max_y = max_y.max(r.start.1).max(r.end.1);
    }
    for w in &input.project.walls {
        min_x = min_x.min(w.start.0).min(w.end.0);
        max_x = max_x.max(w.start.0).max(w.end.0);
        min_y = min_y.min(w.start.1).min(w.end.1);
        max_y = max_y.max(w.start.1).max(w.end.1);
    }
    if !min_x.is_finite() {
        min_x = -3000.0;
        max_x = 9000.0;
        min_y = -3000.0;
        max_y = 9000.0;
    }

    let active_z_m = input
        .project
        .levels
        .get(input.active_story_idx)
        .map(|l| l.elevation_mm * 1e-3)
        .unwrap_or(0.0);

    let mut verts: Vec<GpuEarthVertex> = Vec::with_capacity(512);
    let mut idxs: Vec<u32> = Vec::with_capacity(768);

    if input.show_grids {
        let grid_col = [0.22_f32, 0.82, 0.96, 0.88];
        let pin_col = [0.28_f32, 0.88, 1.00, 0.94];
        let ref_col = [0.22_f32, 0.82, 0.96, 0.44];
        for g in &input.project.grids {
            let p0 = mm_to_enu(g.start.0, g.start.1, 0.05);
            let p1 = mm_to_enu(g.end.0, g.end.1, 0.05);
            push_rtc_tube_prism(&mut verts, &mut idxs, p0, p1, 0.024, grid_col, 45.0, 0.72);
            push_rtc_pin_cube(&mut verts, &mut idxs, p0, 0.11, pin_col, 45.0, 0.95);
            push_rtc_pin_cube(&mut verts, &mut idxs, p1, 0.11, pin_col, 45.0, 0.95);

            if active_z_m > 0.25 {
                let q0 = mm_to_enu(g.start.0, g.start.1, active_z_m + 0.03);
                let q1 = mm_to_enu(g.end.0, g.end.1, active_z_m + 0.03);
                push_rtc_tube_prism(&mut verts, &mut idxs, q0, q1, 0.015, ref_col, 45.0, 0.40);
            }
        }
    }

    if input.show_levels {
        let bx0 = min_x - 1250.0;
        let bx1 = max_x + 1250.0;
        let by0 = min_y - 1250.0;
        let by1 = max_y + 1250.0;
        for (idx, lvl) in input.project.levels.iter().enumerate() {
            let z = lvl.elevation_mm * 1e-3;
            let is_active = idx == input.active_story_idx;
            let col = if is_active {
                [0.98_f32, 0.74, 0.24, 0.92]
            } else {
                [0.55_f32, 0.76, 0.90, 0.48]
            };
            let radius = if is_active { 0.022 } else { 0.014 };
            let c0 = mm_to_enu(bx0, by0, z);
            let c1 = mm_to_enu(bx1, by0, z);
            let c2 = mm_to_enu(bx1, by1, z);
            let c3 = mm_to_enu(bx0, by1, z);
            let phase = if is_active { 0.85 } else { 0.45 };
            push_rtc_tube_prism(&mut verts, &mut idxs, c0, c1, radius, col, 45.0, phase);
            push_rtc_tube_prism(&mut verts, &mut idxs, c1, c2, radius, col, 45.0, phase);
            push_rtc_tube_prism(&mut verts, &mut idxs, c2, c3, radius, col, 45.0, phase);
            push_rtc_tube_prism(&mut verts, &mut idxs, c3, c0, radius, col, 45.0, phase);

            let tick_tip = mm_to_enu(bx1 + 850.0, by1, z);
            push_rtc_tube_prism(&mut verts, &mut idxs, c2, tick_tip, radius * 1.1, col, 45.0, 0.90);
            let pin_half = if is_active { 0.12 } else { 0.08 };
            push_rtc_pin_cube(&mut verts, &mut idxs, tick_tip, pin_half, col, 45.0, 0.96);
        }
    }

    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}

/// GPU input payload for Update `v0.9.5` (5/10) 3D Slab Deflection, Crack-Width
/// and Critical Two-Way Punching-Shear Perimeter (`b0`) Contours (`material_kind = 46.0`).
pub struct SlabAuditGpuInput<'a> {
    pub project: &'a BimProject,
    pub report: &'a crate::core::SlabAuditReport,
    pub heading_deg: f64,
}

/// Builds 3D Pure WebGPU slab surface contours (`material_kind = 46.0`, `phase = 0.30`)
/// and SNI 2847 / ACI 318 two-way punching-shear critical perimeters (`b0` at `d/2`, `phase = 0.92`).
pub fn build_rtc_slab_audit_mesh(input: &SlabAuditGpuInput<'_>) -> GpuMeshPayload {
    use crate::core::SlabComplianceStatus;

    let mut verts = Vec::with_capacity(input.report.cells.len() * 24 + input.report.punching_zones.len() * 96);
    let mut idxs = Vec::with_capacity(input.report.cells.len() * 36 + input.report.punching_zones.len() * 144);
    if input.report.cells.is_empty() && input.report.punching_zones.is_empty() {
        return GpuMeshPayload::default();
    }

    let rad = input.heading_deg.to_radians();
    let (sr, cr) = (rad.sin(), rad.cos());
    let rot_xy = |x_m: f64, y_m: f64| -> [f64; 2] { [x_m * cr - y_m * sr, x_m * sr + y_m * cr] };

    let contour_ramp = |ratio: f64| -> [f32; 4] {
        let t = ratio.clamp(0.0, 1.25);
        if t < 0.45 {
            let k = (t / 0.45) as f32;
            [
                0.16 + (0.18 - 0.16) * k,
                0.68 + (0.80 - 0.68) * k,
                0.92 + (0.48 - 0.92) * k,
                0.68,
            ]
        } else if t < 0.80 {
            let k = ((t - 0.45) / 0.35) as f32;
            [
                0.18 + (0.98 - 0.18) * k,
                0.80 + (0.68 - 0.80) * k,
                0.48 + (0.25 - 0.48) * k,
                0.76,
            ]
        } else if t < 1.00 {
            let k = ((t - 0.80) / 0.20) as f32;
            [
                0.98 + (0.96 - 0.98) * k,
                0.68 + (0.51 - 0.68) * k,
                0.25 + (0.13 - 0.25) * k,
                0.84,
            ]
        } else {
            [0.94, 0.24, 0.28, 0.90]
        }
    };

    for cell in &input.report.cells {
        let ratio = input.report.cell_active_ratio(cell);
        let col = contour_ramp(ratio);
        let hx = (cell.dx_m * 0.485).max(0.08);
        let hy = (cell.dy_m * 0.485).max(0.08);
        let fp = [
            rot_xy(cell.x_m - hx, cell.y_m - hy),
            rot_xy(cell.x_m + hx, cell.y_m - hy),
            rot_xy(cell.x_m + hx, cell.y_m + hy),
            rot_xy(cell.x_m - hx, cell.y_m + hy),
        ];
        push_box_prism_with_phase(
            &mut verts,
            &mut idxs,
            &fp,
            (cell.z_m + 0.030) as f32,
            (cell.z_m + 0.056) as f32,
            col,
            46.0,
            0.30,
        );
    }

    for zone in &input.report.punching_zones {
        let col = match zone.status {
            SlabComplianceStatus::Pass => [0.16_f32, 0.82, 0.48, 0.92],
            SlabComplianceStatus::Warning => [0.98_f32, 0.68, 0.25, 0.95],
            SlabComplianceStatus::Fail => [0.96_f32, 0.22, 0.26, 0.96],
        };
        let hx = ((zone.c1_mm + zone.eff_depth_d_mm) * 0.0005).max(0.18);
        let hy = ((zone.c2_mm + zone.eff_depth_d_mm) * 0.0005).max(0.18);
        let [cx, cy] = zone.center_xy_m;
        let corners = [
            [cx - hx, cy - hy],
            [cx + hx, cy - hy],
            [cx + hx, cy + hy],
            [cx - hx, cy + hy],
        ];
        let z0 = (zone.z_m + 0.055) as f32;
        let z1 = (zone.z_m + 0.19) as f32;
        for edge in 0..4 {
            let a = corners[edge];
            let b = corners[(edge + 1) % 4];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len = dx.hypot(dy).max(0.05);
            let hw = 0.045_f64;
            let nx = -dy / len * hw;
            let ny = dx / len * hw;
            let fp = [
                rot_xy(a[0] - nx, a[1] - ny),
                rot_xy(b[0] - nx, b[1] - ny),
                rot_xy(b[0] + nx, b[1] + ny),
                rot_xy(a[0] + nx, a[1] + ny),
            ];
            push_box_prism_with_phase(&mut verts, &mut idxs, &fp, z0, z1, col, 46.0, 0.92);
        }
        // Corner vertical pin ticks at critical b0 corners
        for c_pt in corners {
            let pw = 0.065_f64;
            let pfp = [
                rot_xy(c_pt[0] - pw, c_pt[1] - pw),
                rot_xy(c_pt[0] + pw, c_pt[1] - pw),
                rot_xy(c_pt[0] + pw, c_pt[1] + pw),
                rot_xy(c_pt[0] - pw, c_pt[1] + pw),
            ];
            push_box_prism_with_phase(&mut verts, &mut idxs, &pfp, z0, z1 + 0.09, col, 46.0, 0.96);
        }
    }

    let _ = input.project;
    GpuMeshPayload {
        vertices: verts,
        indices: idxs,
    }
}



