use super::*;
use crate::core::bim::{BimElementKind, BimProject};
use crate::core::gis::city_builder::IfcxZoneKind;
use crate::core::gis::district_hazard::DistrictHazardConfig;
use crate::core::gis::neighborhood_physics::{NeighborhoodAuditReport, PoundingSeverity};
use crate::core::gis::world_index::{GeoPlacementSource, WorldBuildingProxy};
use crate::core::gis::DemTerrainPreset;
use crate::core::ifcx::IfcxDocument;

    #[test]
    fn test_phase65_rtc_mvp_matches_globe_screen_transform_subpixel() {
        let rect = Rect::from_min_size(Pos2::new(0.0, 0.0), egui::Vec2::new(1280.0, 720.0));
        let cam = GlobeCamera {
            tilt_deg: 38.0,
            heading_deg: 27.0,
            ..GlobeCamera::default()
        };

        // 1. Orbital zoom planetary matrix parity
        let xf_orb = GlobeScreenTransform::from_view(rect, -6.2088, 106.8456, 2.4, &cam);
        let u_orb = RtcCameraUniforms::from_globe_xform(
            &xf_orb,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.0,
            false,
        );
        for &(lat, lon) in &[(-6.2088, 106.8456), (-7.7956, 110.3695), (-0.9730, 116.7090)] {
            let (cpu_sp, _, front) = xf_orb.project_lat_lon_elev(lat, lon, 0.0).expect("cpu proj");
            assert!(front);
            let p_w = lat_lon_to_unit_sphere(lat, lon);
            let pt = [p_w[0] as f32, p_w[1] as f32, p_w[2] as f32];
            let gpu_sp = u_orb
                .project_planet_to_screen(pt, rect)
                .expect("gpu planet proj");
            let ndc_z = u_orb
                .project_planet_ndc_z(pt, rect)
                .expect("gpu planet ndc z");
            assert!(
                (0.0..=1.0).contains(&ndc_z),
                "WebGPU Planetary NDC z must stay within [0.0, 1.0], got {ndc_z}"
            );
            let err_px = (cpu_sp - gpu_sp).length();
            assert!(
                err_px < 0.05,
                "Planetary MVP mismatch at ({lat},{lon}): cpu={cpu_sp:?} gpu={gpu_sp:?} err={err_px:.4}px"
            );
        }

        // 2. Street-scale Floating-Origin RTC matrix parity (zoom = 18.5, WebGPU z in [0, 1])
        let site = (-6.2088, 106.8456);
        let xf_site = GlobeScreenTransform::from_view(rect, -6.2085, 106.8459, 18.5, &cam);
        let u_site = RtcCameraUniforms::from_globe_xform(
            &xf_site,
            VectorEarthTheme::CityDaylight,
            &cam,
            site,
            1.5,
            true,
        );
        for &(east_m, north_m, up_m) in &[(0.0_f64, 0.0, 0.0), (24.0, -16.0, 18.0), (-35.0, 42.0, 48.0)] {
            let ll = SlippyMapState::world_mm_to_lat_lon(site, [east_m * 1000.0, north_m * 1000.0]);
            let (cpu_sp, _, front) = xf_site.project_lat_lon_elev(ll.0, ll.1, up_m).expect("cpu site proj");
            assert!(front);
            let pt = [east_m as f32, north_m as f32, up_m as f32];
            let gpu_sp = u_site
                .project_site_to_screen(pt, rect)
                .expect("gpu rtc site proj");
            let ndc_z = u_site
                .project_site_ndc_z(pt, rect)
                .expect("gpu rtc site ndc z");
            assert!(
                (0.0..=1.0).contains(&ndc_z),
                "WebGPU RTC Site NDC z must stay within [0.0, 1.0], got {ndc_z}"
            );
            let err_px = (cpu_sp - gpu_sp).length();
            assert!(
                err_px < 0.25,
                "RTC Site MVP mismatch at ({east_m},{north_m},{up_m}): cpu={cpu_sp:?} gpu={gpu_sp:?} err={err_px:.4}px"
            );
        }
    }

    #[test]
    fn test_phase65_planetary_and_rtc_site_gpu_mesh_generation() {
        for vt in VectorEarthTheme::ALL {
            let globe = build_planetary_vector_globe_mesh(vt);
            assert!(globe.vertices.len() > 2_500, "Expected rich globe vertices for {vt:?}");
            assert!(globe.indices.len() >= 12_000, "Expected 4,000+ triangles for {vt:?}");
            assert_eq!(globe.indices.len() % 3, 0);
            for v in &globe.vertices {
                assert!(v.pos[0].is_finite() && v.pos[1].is_finite() && v.pos[2].is_finite());
                assert!(v.normal[0].is_finite() && v.normal[1].is_finite() && v.normal[2].is_finite());
            }
        }

        let origin = (-6.9175, 107.6191);
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::VolcanicFoothillsRidge,
            300.0,
            300.0,
            16,
            16,
            1.0,
        );
        let mut world_idx = WorldSpatialIndex::default();
        world_idx.upsert_building(
            WorldBuildingProxy {
                id: 1,
                rel_path: "Projects/Bandung/Tower_B.ifcx".to_string(),
                name: "Tower B".to_string(),
                filename: "Tower_B.ifcx".to_string(),
                lat: origin.0,
                lon: origin.1,
                elev_m: 710.0,
                heading_deg: 15.0,
                footprint_local_m: vec![[-12.0, -9.0], [12.0, -9.0], [12.0, 9.0], [-12.0, 9.0]],
                total_height_m: 44.0,
                story_count: 12,
                member_count: 180,
                max_dcr: 0.78,
                min_eigengate: 0.84,
                source: GeoPlacementSource::UserPinnedOnEarth,
                address_hint: "Bandung".to_string(),
            },
            true,
        );
        let urban = UrbanVectorLayerCache::default();
        let site_mesh = build_rtc_site_scene_mesh(
            VectorEarthTheme::CoastalBlueprint,
            origin,
            17.5,
            true,
            Some(&tin),
            &world_idx,
            None,
            &urban,
            None,
        );
        assert!(site_mesh.indices.len() / 3 > 400, "Site TIN + extruded IFC tower mesh should be populated");
        assert!(
            site_mesh.vertices.iter().any(|v| (v.meta[0] - 2.0).abs() < 0.01 && v.meta[1] > 40.0),
            "Extruded IFC building vertices must encode height_m for procedural facade shading"
        );
        assert!(
            site_mesh.vertices.iter().any(|v| (v.meta[0] - 2.0).abs() < 0.01 && v.meta[2] < 0.65),
            "Building ground vertices must encode base Ambient Occlusion"
        );
    }

    #[test]
    fn test_phase67_unified_gpu_city_builder_and_active_bim_modal_n1_mesh() {
        let mut city = IfcxCityScene::default();
        city.add_road([-40.0, 0.0], [40.0, 0.0], crate::core::gis::IfcxRoadKind::Arterial, false);
        city.add_road([0.0, -30.0], [0.0, 30.0], crate::core::gis::IfcxRoadKind::Collector, true);
        city.add_zone([24.0, 20.0], 26.0, 22.0, 0.0, IfcxZoneKind::Commercial);
        city.add_zone([-24.0, 20.0], 24.0, 24.0, 0.0, IfcxZoneKind::Park);

        let urban = UrbanVectorLayerCache::default();
        let world_idx = WorldSpatialIndex::default();
        let site_with_city = build_rtc_site_scene_mesh(
            VectorEarthTheme::CityDaylight,
            (-6.9175, 107.6191),
            17.5,
            false,
            None,
            &world_idx,
            None,
            &urban,
            Some(&city),
        );
        assert!(
            site_with_city.indices.len() / 3 > 500,
            "City-builder roads, bridge piers, context towers, and stylized trees must generate GPU triangles"
        );
        // Bridge deck should sit above 6.0m
        assert!(site_with_city.vertices.iter().any(|v| v.pos[2] >= 6.4));

        // Active 3D BIM + subsurface pile caps + GPU modal vibration + crimson N-1 ghost
        let (proj, _) = IfcxDocument::sample_villa_ifcx()
            .to_bim_project("Villa")
            .expect("villa project");
        let first_col_id = proj.columns[0].id;
        let clean_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 40.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        let modal_n1_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::ModalVibration,
            erection_day_limit: 999,
            deform_scale: 60.0,
            active_modal_mode: 0,
            modal_phase_sin: 1.0,
            n1_removed_bim: Some((BimElementKind::Column, first_col_id)),
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        assert!(clean_mesh.indices.len() / 3 > 400);
        // Subsurface deep pile shafts extend below z = -3.0m
        assert!(clean_mesh.vertices.iter().any(|v| v.pos[2] < -3.0));
        // Modal vibration shifts elevated vertices along X
        let max_x_clean = clean_mesh.vertices.iter().map(|v| v.pos[0]).fold(f32::NEG_INFINITY, f32::max);
        let max_x_modal = modal_n1_mesh.vertices.iter().map(|v| v.pos[0]).fold(f32::NEG_INFINITY, f32::max);
        assert!(max_x_modal > max_x_clean + 0.25);
        // N-1 removed column renders with translucent crimson ghost alpha
        assert!(modal_n1_mesh.vertices.iter().any(|v| v.color[0] > 0.90 && v.color[3] < 0.55));
    }

    #[test]
    fn test_phase68_gpu_district_multi_hazard_mesh_generation() {
        use crate::core::gis::district_hazard::evaluate_district_multi_hazard;
        use crate::core::gis::neighborhood_physics::NeighborPoundingContact;

        let mut cfg = DistrictHazardConfig::default();
        let nb = NeighborhoodAuditReport {
            neighbors_evaluated: 1,
            pounding_risk_count: 1,
            venturi_corridor_count: 1,
            venturi_speedup_factor: 1.08,
            contacts: vec![NeighborPoundingContact {
                neighbor_rel_path: "nb.ifcx".to_string(),
                neighbor_name: "Tower NB".to_string(),
                neighbor_lat: -6.9176,
                neighbor_lon: 107.6193,
                neighbor_height_m: 24.0,
                neighbor_min_eigengate: 0.58,
                clear_gap_m: 0.22,
                required_gap_m: 0.52,
                severity: PoundingSeverity::PoundingRisk,
                closest_active_ll: (-6.9175, 107.6191),
                closest_neighbor_ll: (-6.9176, 107.6193),
                venturi_channel: true,
                inside_collapse_fall_zone: true,
            }],
            ..Default::default()
        };
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::CoastalAlluvialBasin,
            240.0,
            240.0,
            12,
            12,
            1.0,
        );
        let proj = BimProject::sample_bimcraft_building();
        let city = IfcxCityScene::default();
        let rep = evaluate_district_multi_hazard(
            &cfg,
            &nb,
            Some(&tin),
            &WorldSpatialIndex::default(),
            (-6.9175, 107.6191),
            &proj,
            &city,
        );

        let empty_mesh = build_rtc_district_hazard_mesh(&DistrictHazardGpuInput {
            config: &cfg,
            report: &rep,
            neighborhood: &nb,
            origin_lat_lon: (-6.9175, 107.6191),
            active_building_height_m: 12.0,
            active_site_tin: Some(&tin),
        });
        assert!(empty_mesh.vertices.is_empty());

        cfg.seismic_wave_active = true;
        cfg.pounding_overlay_active = true;
        cfg.venturi_wind_active = true;
        cfg.flood_plane_active = true;
        cfg.flood_water_level_m = 4.0;
        cfg.sim_time_sec = 0.75;
        let rep_on = evaluate_district_multi_hazard(
            &cfg,
            &nb,
            Some(&tin),
            &WorldSpatialIndex::default(),
            (-6.9175, 107.6191),
            &proj,
            &city,
        );
        let full_mesh = build_rtc_district_hazard_mesh(&DistrictHazardGpuInput {
            config: &cfg,
            report: &rep_on,
            neighborhood: &nb,
            origin_lat_lon: (-6.9175, 107.6191),
            active_building_height_m: 12.0,
            active_site_tin: Some(&tin),
        });
        assert!(full_mesh.indices.len() / 3 > 250);
        assert!(full_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
    }

    #[test]
    fn test_phase70_gpu_progressive_collapse_cascade_domino_mesh() {
        let proj = BimProject::sample_bimcraft_building();
        let failed = vec![
            (BimElementKind::Column, proj.columns[0].id),
            (BimElementKind::Run, proj.runs[0].id),
        ];
        let mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 35.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &failed,
            cascade_step_progress: 0.8,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        assert!(mesh.indices.len() / 3 > 200);
        assert!(
            mesh.vertices
                .iter()
                .any(|v| v.color[0] > 0.94 && v.color[1] < 0.28 && v.color[3] < 0.42),
            "Cascading domino-failed members must render as translucent crimson-orange ghosts"
        );
    }

    #[test]
    fn test_phase71_gpu_subsurface_stratigraphy_and_dynamic_pile_mesh() {
        use crate::core::geotech::{
            evaluate_coupled_subsurface_ssi_for_bim, BoreholePreset, SubsurfaceSsiConfig,
        };

        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::compute_site_environmental_coupling(
            -6.2088,
            106.8456,
            &crate::core::gis::earth_globe::PlanetaryWorldState::default(),
        );
        let mut cfg = SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            xray_subsurface_visible: false,
            borehole_preset: BoreholePreset::CoastalLiquefiableSand,
            groundwater_depth_m: 1.5,
            liquefaction_trigger_active: true,
            ..Default::default()
        };
        let hidden = build_rtc_subsurface_ssi_mesh(&SubsurfaceSsiGpuInput {
            project: &proj,
            config: &cfg,
            report: None,
            heading_deg: 0.0,
        });
        assert!(hidden.vertices.is_empty());

        cfg.xray_subsurface_visible = true;
        let rep = evaluate_coupled_subsurface_ssi_for_bim(&proj, &site, &cfg)
            .expect("Subsurface SSI evaluation succeeds");
        let ss_mesh = build_rtc_subsurface_ssi_mesh(&SubsurfaceSsiGpuInput {
            project: &proj,
            config: &cfg,
            report: Some(&rep),
            heading_deg: 0.0,
        });
        assert!(ss_mesh.indices.len() / 3 >= 40);
        assert!(ss_mesh.vertices.iter().any(|v| (v.meta[0] - 4.0).abs() < 0.1));
        assert!(ss_mesh.vertices.iter().any(|v| (v.meta[0] - 5.0).abs() < 0.1));
        assert!(ss_mesh
            .vertices
            .iter()
            .any(|v| (v.meta[0] - 4.0).abs() < 0.1 && v.color[0] > 0.90 && v.color[1] < 0.40));

        let deep_piles = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 35.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 22.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        assert!(
            deep_piles.vertices.iter().any(|v| v.pos[2] < -20.0),
            "Dynamic subsurface pile embedment must reach bearing stratum depth"
        );
    }

    #[test]
    fn test_phase72_gpu_ifcx_visual_diff_highlight_and_deleted_ghosts() {
        let proj = BimProject::sample_bimcraft_building();
        let added = vec![(BimElementKind::Column, proj.columns[0].id)];
        let modified = vec![(BimElementKind::Run, proj.runs[0].id)];
        let ghosts = vec![([1.0, 1.0, 0.0], [3.0, 4.0, 3.6], "/deleted/wall_99".to_string())];

        let mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 35.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: true,
            diff_added_bim: &added,
            diff_modified_bim: &modified,
            diff_deleted_ghosts: &ghosts,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });

        assert!(
            mesh.vertices.iter().any(|v| v.color[1] > 0.85 && v.color[0] < 0.25),
            "Added BIM elements must render emerald green during IFCX Visual Diff"
        );
        assert!(
            mesh.vertices.iter().any(|v| v.color[0] > 0.92 && v.color[1] > 0.65 && v.color[2] < 0.25),
            "Modified BIM elements must render amber gold during IFCX Visual Diff"
        );
        assert!(
            mesh.vertices.iter().any(|v| v.color[0] > 0.92 && v.color[3] < 0.40),
            "Deleted IFCX nodes must emit translucent crimson AABB ghost prisms"
        );
    }

    #[test]
    fn test_phase73_gpu_district_portfolio_retrofit_overlay_mesh() {
        use crate::core::portfolio_retrofit::{
            optimize_district_portfolio_retrofit, PortfolioRetrofitConfig,
        };

        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::compute_site_environmental_coupling(
            -6.2088,
            106.8456,
            &crate::core::gis::earth_globe::PlanetaryWorldState::default(),
        );
        let rep = optimize_district_portfolio_retrofit(
            &WorldSpatialIndex::default(),
            &proj,
            None,
            &[],
            (-6.2088, 106.8456),
            &site,
            &PortfolioRetrofitConfig {
                budget_cap_usd: 250_000.0,
                overlay_visible: true,
                ..Default::default()
            },
        );

        let pf_mesh = build_rtc_portfolio_retrofit_mesh(&PortfolioGpuOverlayInput {
            report: &rep,
            origin_lat_lon: (-6.2088, 106.8456),
        });
        assert!(pf_mesh.indices.len() / 3 >= 24);
        assert!(
            pf_mesh.vertices.iter().any(|v| v.color[1] > 0.82 && v.color[3] > 0.45),
            "Retrofitted district buildings must render glowing emerald/cyan/amber parity crowns"
        );
        assert!(pf_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
    }

    #[test]
    fn test_phase74_gpu_time_history_replay_sway_and_plastic_hinge_beacons() {
        use crate::core::ground_motion_replay::{
            run_ground_motion_replay_for_bim, GroundMotionReplayConfig,
        };
        use crate::core::time_history::GroundMotionRecord;

        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::compute_site_environmental_coupling(
            -6.2088,
            106.8456,
            &crate::core::gis::earth_globe::PlanetaryWorldState::default(),
        );
        let rep = run_ground_motion_replay_for_bim(
            &proj,
            &site,
            None,
            &GroundMotionReplayConfig {
                record: GroundMotionRecord::NorthridgeSylmar1994,
                scale_factor: 1.85,
                ..Default::default()
            },
            "GpuUnitTest",
            None,
        )
        .expect("Replay report");

        let frame = rep.sample_interpolated(rep.peak_time_s);
        let disp_triples: Vec<[f64; 3]> = (0..frame.story_elevations_m.len())
            .map(|i| {
                [
                    frame.story_disp_x_m.get(i).copied().unwrap_or(0.0),
                    frame.story_disp_y_m.get(i).copied().unwrap_or(0.0),
                    frame.story_disp_z_m.get(i).copied().unwrap_or(0.0),
                ]
            })
            .collect();
        let hinge_states = rep.worst_hinge_states_at(rep.peak_time_s);

        let base_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 40.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });

        let sway_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::TimeHistoryReplay,
            erection_day_limit: 999,
            deform_scale: 40.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &frame.story_elevations_m,
            replay_story_disp_xyz_m: &disp_triples,
            replay_ground_shake_xyz_m: [
                frame.ground_disp_m,
                frame.ground_disp_y_m,
                frame.ground_disp_z_m,
            ],
            replay_hinge_states: &hinge_states,
            shm_story_retention: &[],
        });

        assert!(sway_mesh.vertices.iter().all(|v| v.pos.iter().all(|f| f.is_finite())));
        let max_dx = base_mesh
            .vertices
            .iter()
            .zip(sway_mesh.vertices.iter())
            .filter(|(a, _)| a.pos[2] > 2.0)
            .map(|(a, b)| (b.pos[0] - a.pos[0]).hypot(b.pos[1] - a.pos[1]))
            .fold(0.0_f32, f32::max);
        assert!(
            max_dx > 0.05,
            "TimeHistoryReplay lens must displace upper-story BIM vertices (got max_dx={max_dx})"
        );

        let hinge_mesh = build_rtc_plastic_hinge_mesh(&PlasticHingeGpuInput {
            project: &proj,
            frame: &frame,
            show_hinges: true,
            deform_scale: 40.0,
            heading_deg: 0.0,
        });
        assert!(hinge_mesh.indices.len() / 3 >= 24);
        assert!(hinge_mesh
            .indices
            .iter()
            .all(|&ix| (ix as usize) < hinge_mesh.vertices.len()));
        assert!(hinge_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.meta[0] >= 5.5));
    }

    #[test]
    fn test_phase75_webgpu_tridirectional_sway_and_fragility_loss_mesh() {
        use crate::core::ground_motion_replay::{
            run_ground_motion_replay_for_bim, GroundMotionReplayConfig, TriDirectionalMode,
        };
        use crate::core::time_history::{parse_custom_accelerogram, sample_peer_at2_text};

        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::compute_site_environmental_coupling(
            -6.2088,
            106.8456,
            &crate::core::gis::earth_globe::PlanetaryWorldState::default(),
        );
        let acc = parse_custom_accelerogram(sample_peer_at2_text(), "sample_peer.at2")
            .expect("Sample PEER .at2 should parse");

        let rep = run_ground_motion_replay_for_bim(
            &proj,
            &site,
            None,
            &GroundMotionReplayConfig {
                tridirectional_mode: TriDirectionalMode::TriDirectionalXYZ,
                custom_accelerogram: Some(acc),
                auto_match_sa_t1: true,
                show_fragility_loss_overlay: true,
                ..Default::default()
            },
            "WebGpuPhase75Test",
            None,
        )
        .expect("Tri-directional PEER replay report");

        let frame = rep.sample_interpolated(rep.peak_time_s);
        let disp_triples: Vec<[f64; 3]> = (0..frame.story_elevations_m.len())
            .map(|i| {
                [
                    frame.story_disp_x_m.get(i).copied().unwrap_or(0.0),
                    frame.story_disp_y_m.get(i).copied().unwrap_or(0.0),
                    frame.story_disp_z_m.get(i).copied().unwrap_or(0.0),
                ]
            })
            .collect();
        let hinge_states = rep.worst_hinge_states_at(rep.peak_time_s);

        let base_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 40.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });

        let tridir_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::TimeHistoryReplay,
            erection_day_limit: 999,
            deform_scale: 40.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &frame.story_elevations_m,
            replay_story_disp_xyz_m: &disp_triples,
            replay_ground_shake_xyz_m: [
                frame.ground_disp_m,
                frame.ground_disp_y_m,
                frame.ground_disp_z_m,
            ],
            replay_hinge_states: &hinge_states,
            shm_story_retention: &[],
        });

        assert!(tridir_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite())));
        let max_dz = base_mesh
            .vertices
            .iter()
            .zip(tridir_mesh.vertices.iter())
            .filter(|(a, _)| a.pos[2] > 2.0)
            .map(|(a, b)| (b.pos[2] - a.pos[2]).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            max_dz > 1e-4,
            "TriAxialXYZ replay must propagate vertical seismic heave to BIM vertices (max_dz={max_dz})"
        );

        let frag_mesh = build_rtc_fragility_loss_mesh(&FragilityLossGpuInput {
            project: &proj,
            synthesis: &rep.fragility_loss,
            visible: true,
            heading_deg: 0.0,
        });
        assert!(frag_mesh.indices.len() / 3 >= 8);
        assert!(frag_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && (v.meta[0] - 7.0).abs() < 0.01));

        let hidden_frag = build_rtc_fragility_loss_mesh(&FragilityLossGpuInput {
            project: &proj,
            synthesis: &rep.fragility_loss,
            visible: false,
            heading_deg: 0.0,
        });
        assert!(hidden_frag.vertices.is_empty() && hidden_frag.indices.is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_phase75_real_wgpu_pipelines_wgsl_and_non_black_render() {
        use std::sync::{Arc, Mutex};

        fn block_on_local<F: std::future::Future>(fut: F) -> F::Output {
            use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
            fn no_op(_: *const ()) {}
            fn clone_w(p: *const ()) -> RawWaker {
                RawWaker::new(p, &VTABLE)
            }
            const VTABLE: RawWakerVTable = RawWakerVTable::new(clone_w, no_op, no_op, no_op);
            let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
            let mut cx = Context::from_waker(&waker);
            let mut fut = std::pin::pin!(fut);
            loop {
                match fut.as_mut().poll(&mut cx) {
                    Poll::Ready(val) => return val,
                    Poll::Pending => std::thread::yield_now(),
                }
            }
        }

        let instance = wgpu::Instance::default();
        let Ok(adapter) = block_on_local(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })) else {
            // Headless CI without a GPU adapter skips cleanly while compile/linking still verifies.
            return;
        };
        let Ok((device, queue)) =
            block_on_local(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        let planet_mesh = build_planetary_vector_globe_mesh(VectorEarthTheme::CoastalBlueprint);
        res.planet.upload(&device, &queue, "test_planet", 1, &planet_mesh);

        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(64.0, 64.0));
        let cam = GlobeCamera::default();
        let xform = GlobeScreenTransform::from_view(rect, -2.0, 112.0, 3.0, &cam);
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xform,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-2.0, 112.0),
            1.25,
            false,
        );
        let pu = uniforms.to_planet_pass_uniforms();
        queue.write_buffer(&res.planet_uniform_buf, 0, struct_as_u8_slice(&pu));
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("test_composite_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, false);
        {
            let target = res.targets.as_ref().expect("Offscreen targets allocated");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("test_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &out_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, 64, 64);
            pass.set_pipeline(&res.composite_pipeline);
            pass.set_bind_group(0, &target.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(64 * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let map_res: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
            Arc::new(Mutex::new(None));
        let map_res_cb = Arc::clone(&map_res);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                *map_res_cb.lock().unwrap() = Some(r);
            });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = block_on_local(val_scope.pop());
        assert!(
            val_err.is_none(),
            "WebGPU pipeline triggered GPU validation error: {val_err:?}"
        );
        assert!(
            matches!(*map_res.lock().unwrap(), Some(Ok(()))),
            "Readback buffer failed to map"
        );

        let bytes = read_buf
            .slice(..)
            .get_mapped_range()
            .expect("Mapped range");
        let non_black_pixels = bytes
            .chunks_exact(4)
            .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
            .count();
        drop(bytes);
        read_buf.unmap();
        assert!(
            non_black_pixels > 500,
            "Expected curved Vector Earth globe to render non-black opaque pixels (got {non_black_pixels}/4096)"
        );
    }

    #[test]
    fn test_phase76_webgpu_shm_sensor_beacons_atc20_placard_and_real_gpu_render() {
        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::SiteEnvironmentalCoupling::default();
        let mut world = WorldSpatialIndex::default();
        world.upsert_building(
            crate::core::gis::WorldBuildingProxy::from_bim_project(
                "adjacent_bldg.ifcx",
                "adjacent_bldg.ifcx",
                -6.2080,
                106.8462,
                15.0,
                &proj,
                &[],
                crate::core::gis::GeoPlacementSource::UserPinnedOnEarth,
                "Jakarta".to_string(),
            ),
            true,
        );
        let cfg = crate::core::shm_twin::ShmDigitalTwinConfig {
            fault_scenario: crate::core::shm_twin::ShmFaultScenario::SoftStoryFirstFloor,
            severity_pct: 85.0,
            target_story: 1,
            ..Default::default()
        };
        let rep = crate::core::shm_twin::evaluate_shm_digital_twin_for_bim(
            &proj,
            &site,
            None,
            None,
            None,
            Some(&world),
            &cfg,
            (-6.2088, 106.8456),
        )
        .expect("SHM report");

        let retention = rep.story_retention_pairs();
        let shm_bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::ShmDigitalTwin,
            erection_day_limit: 999,
            deform_scale: 35.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &retention,
        });
        assert!(shm_bim_mesh.indices.len() / 3 > 100);
        // Soft-story floor degradation must emit crimson/amber stiffness-loss colors
        assert!(shm_bim_mesh
            .vertices
            .iter()
            .any(|v| v.color[0] > 0.90 && v.color[1] < 0.72));

        let shm_triage_mesh = build_rtc_shm_triage_mesh(&ShmTriageGpuInput {
            project: &proj,
            report: &rep,
            visible: true,
            heading_deg: 0.0,
            site_origin: (-6.2088, 106.8456),
        });
        assert!(shm_triage_mesh.indices.len() / 3 > 20);
        assert!(shm_triage_mesh
            .vertices
            .iter()
            .all(|v| (v.meta[0] - 8.0).abs() < 1e-3));

        // Real Headless WebGPU / Metal GPU Pipeline Compilation (Pass 1 + Pass 2 + SHM Triage)
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        let planet_mesh = build_planetary_vector_globe_mesh(VectorEarthTheme::CoastalBlueprint);
        res.planet
            .upload(&device, &queue, "planet_p76", 1, &planet_mesh);
        res.bim.upload(&device, &queue, "bim_p76", 1, &shm_bim_mesh);
        res.shm_triage
            .upload(&device, &queue, "shm_triage_p76", 1, &shm_triage_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        cam.heading_deg = 20.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.25,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p76_composite_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("p76_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        {
            let target = res.targets.as_ref().expect("Targets allocated");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("p76_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &out_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, 64, 64);
            pass.set_pipeline(&res.composite_pipeline);
            pass.set_bind_group(0, &target.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(64 * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let map_res: std::sync::Arc<std::sync::Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let map_res_cb = std::sync::Arc::clone(&map_res);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                *map_res_cb.lock().unwrap() = Some(r);
            });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 76 WGSL SHM pipeline triggered WebGPU validation error: {val_err:?}"
        );
        assert!(matches!(*map_res.lock().unwrap(), Some(Ok(()))));

        let bytes = read_buf
            .slice(..)
            .get_mapped_range()
            .expect("Mapped range");
        let non_black_pixels = bytes
            .chunks_exact(4)
            .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
            .count();
        drop(bytes);
        read_buf.unmap();
        assert!(
            non_black_pixels > 400,
            "Expected Pass 1 + Pass 2 + SHM triage render to produce non-black pixels (got {non_black_pixels}/4096)"
        );
    }

    #[test]
    fn test_phase77_webgpu_evacuation_corridors_debris_cordons_and_real_gpu_render() {
        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::SiteEnvironmentalCoupling::default();
        let mut city = IfcxCityScene::default();
        city.add_road([-40.0, 0.0], [60.0, 0.0], crate::core::IfcxRoadKind::Collector, false);
        city.add_road([-40.0, 0.0], [-40.0, 50.0], crate::core::IfcxRoadKind::Collector, false);
        city.add_road([-40.0, 50.0], [60.0, 50.0], crate::core::IfcxRoadKind::Arterial, false);
        city.add_zone([60.0, 50.0], 24.0, 20.0, 0.0, crate::core::IfcxZoneKind::Park);

        let shm_rep = crate::core::shm_twin::evaluate_shm_digital_twin_for_bim(
            &proj,
            &site,
            None,
            None,
            None,
            None,
            &crate::core::shm_twin::ShmDigitalTwinConfig {
                fault_scenario: crate::core::shm_twin::ShmFaultScenario::SoftStoryFirstFloor,
                severity_pct: 90.0,
                target_story: 1,
                ..Default::default()
            },
            (-6.2088, 106.8456),
        )
        .expect("SHM report");

        let evac_cfg = crate::core::evacuation_routing::EvacuationRoutingConfig {
            overlay_visible: true,
            mode: crate::core::evacuation_routing::EvacuationMode::Both,
            ..Default::default()
        };
        let evac_rep = crate::core::evacuation_routing::evaluate_evacuation_and_lifelines(
            &proj,
            &city,
            Some(&shm_rep),
            None,
            None,
            None,
            None,
            None,
            &evac_cfg,
            (-6.2088, 106.8456),
        )
        .expect("Evacuation report");

        let evac_mesh = build_rtc_evacuation_lifelines_mesh(&EvacuationLifelineGpuInput {
            report: &evac_rep,
            visible: true,
        });
        assert!(evac_mesh.indices.len() / 3 > 40);
        assert!(evac_mesh
            .vertices
            .iter()
            .all(|v| (v.meta[0] - 9.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        let planet_mesh = build_planetary_vector_globe_mesh(VectorEarthTheme::CoastalBlueprint);
        res.planet
            .upload(&device, &queue, "planet_p77", 1, &planet_mesh);
        res.evacuation
            .upload(&device, &queue, "evacuation_p77", 1, &evac_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.0,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p77_composite_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("p77_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        {
            let target = res.targets.as_ref().expect("Targets allocated");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("p77_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &out_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, 64, 64);
            pass.set_pipeline(&res.composite_pipeline);
            pass.set_bind_group(0, &target.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(64 * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let map_res: std::sync::Arc<std::sync::Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let map_res_cb = std::sync::Arc::clone(&map_res);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                *map_res_cb.lock().unwrap() = Some(r);
            });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 77 WGSL evacuation pipeline triggered WebGPU validation error: {val_err:?}"
        );
        assert!(matches!(*map_res.lock().unwrap(), Some(Ok(()))));

        let bytes = read_buf
            .slice(..)
            .get_mapped_range()
            .expect("Mapped range");
        let non_black_pixels = bytes
            .chunks_exact(4)
            .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
            .count();
        drop(bytes);
        read_buf.unmap();
        assert!(
            non_black_pixels > 400,
            "Expected Pass 1 + Pass 2 + Evacuation Lifelines render to produce non-black pixels (got {non_black_pixels}/4096)"
        );
    }

    #[test]
    fn test_phase79_webgpu_compute_pipelines_wgsl_particles_and_mc_gpu() {
        let proj = BimProject::sample_bimcraft_building();
        let mc_cfg = crate::core::gpu_fragility_mc::MonteCarloFragilityConfig {
            sample_count: 1024,
            seed: 79_2026,
            gpu_particles_enabled: true,
            gpu_particle_count: 512,
            ..Default::default()
        };
        let cpu_mc = crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_cpu(
            &proj, None, None, None, &mc_cfg,
        );
        let hc_input = HazardComputeInput {
            enabled: true,
            params: HazardComputeParams {
                time_secs: 1.25,
                pga_g: 0.42,
                wave_speed_ms: 280.0,
                wave_azimuth_rad: 0.5,
                wind_speed_ms: 34.0,
                wind_azimuth_rad: 1.1,
                vs30_ms: 240.0,
                particle_count_f32: 512.0,
                mode_flags_f32: 3.0,
                domain_radius_m: 120.0,
                obstacle_count_f32: 1.0,
                intensity_scale: 1.0,
                active_cx: 0.0,
                active_cy: 0.0,
                active_half_w: 8.0,
                active_half_d: 8.0,
            },
            obstacles: vec![HazardObstacleGpu {
                xy_r_h: [25.0, -15.0, 12.0, 18.0],
            }],
        };
        let cpu_verts = step_hazard_particles_cpu(&hc_input);
        assert_eq!(cpu_verts.len(), 512 * 6);
        assert!(cpu_verts.iter().all(|v| (v.meta[0] - 6.0).abs() < 1e-3 && v.pos[0].is_finite()));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        let planet_mesh = build_planetary_vector_globe_mesh(VectorEarthTheme::CoastalBlueprint);
        res.planet
            .upload(&device, &queue, "planet_p79", 1, &planet_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.0,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.25,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p79_composite_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("p79_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        res.hazard_compute.dispatch(&queue, &mut encoder, &hc_input);
        assert_eq!(res.hazard_compute.active_vertex_count, 512 * 6);
        res.render_offscreen_passes(&mut encoder, true);
        {
            let target = res.targets.as_ref().expect("Targets allocated");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("p79_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &out_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, 64, 64);
            pass.set_pipeline(&res.composite_pipeline);
            pass.set_bind_group(0, &target.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(64 * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let map_res: std::sync::Arc<std::sync::Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let map_res_cb = std::sync::Arc::clone(&map_res);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                *map_res_cb.lock().unwrap() = Some(r);
            });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        assert!(matches!(*map_res.lock().unwrap(), Some(Ok(()))));
        let bytes = read_buf.slice(..).get_mapped_range().expect("Mapped range");
        let non_black_pixels = bytes
            .chunks_exact(4)
            .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
            .count();
        drop(bytes);
        read_buf.unmap();
        assert!(non_black_pixels > 400);

        // Real GPU @compute FEMA P-58 Monte Carlo execution & CPU parity check
        let gpu_mc = crate::core::gpu_fragility_mc::run_fema_p58_monte_carlo_wgpu(
            &device, &queue, &proj, None, None, None, &mc_cfg,
        )
        .expect("GPU Monte Carlo compute execution");
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 79 @compute WGSL triggered WebGPU validation error: {val_err:?}"
        );
        assert_eq!(
            gpu_mc.backend,
            crate::core::gpu_fragility_mc::ComputeBackendKind::WebGpuCompute
        );
        assert_eq!(gpu_mc.sample_count, 1024);
        assert!(gpu_mc.p10_loss_usd <= gpu_mc.p50_loss_usd);
        assert!(gpu_mc.p50_loss_usd <= gpu_mc.p90_loss_usd);
        let rel_mean_diff =
            (gpu_mc.mean_loss_usd - cpu_mc.mean_loss_usd).abs() / cpu_mc.mean_loss_usd.max(1.0);
        let rel_p90_diff =
            (gpu_mc.p90_loss_usd - cpu_mc.p90_loss_usd).abs() / cpu_mc.p90_loss_usd.max(1.0);
        assert!(
            rel_mean_diff < 0.02 && rel_p90_diff < 0.02,
            "GPU MC vs CPU MC parity diverged: gpu=({}, {}) vs cpu=({}, {})",
            gpu_mc.mean_loss_usd,
            gpu_mc.p90_loss_usd,
            cpu_mc.mean_loss_usd,
            cpu_mc.p90_loss_usd
        );
    }

    #[test]
    fn test_phase80_webgpu_district_risk_heatmap_mesh_and_real_gpu_render() {
        use crate::core::ifcx_collab::{
            evaluate_district_risk_field, DistrictRiskMetric, IfcxCollabConfig,
        };

        let proj = BimProject::sample_bimcraft_building();
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::TerracedCutFillPad,
            260.0,
            260.0,
            12,
            12,
            1.0,
        );
        let cfg = IfcxCollabConfig {
            risk_heatmap_visible: true,
            risk_metric: DistrictRiskMetric::CompositeRisk,
            risk_grid_resolution: 16,
            risk_opacity: 0.72,
            ..Default::default()
        };
        let report = evaluate_district_risk_field(
            &cfg,
            (-6.2088, 106.8456),
            &proj,
            &[],
            &WorldSpatialIndex::default(),
            Some(&tin),
            None,
            None,
            None,
            None,
        );
        let mesh = build_rtc_district_risk_heatmap_mesh(&DistrictRiskHeatmapGpuInput {
            report: &report,
            opacity: cfg.risk_opacity,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 10.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.risk_heatmap
            .upload(&device, &queue, "risk_heatmap_p80", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 45.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            16.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p80_composite_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("p80_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        {
            let target = res.targets.as_ref().expect("Targets allocated");
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("p80_composite_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &out_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, 64, 64);
            pass.set_pipeline(&res.composite_pipeline);
            pass.set_bind_group(0, &target.composite_bg, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            out_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(64 * 4),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);

        let map_res: std::sync::Arc<std::sync::Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(None));
        let map_res_cb = std::sync::Arc::clone(&map_res);
        read_buf
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                *map_res_cb.lock().unwrap() = Some(r);
            });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        assert!(matches!(*map_res.lock().unwrap(), Some(Ok(()))));
        let bytes = read_buf.slice(..).get_mapped_range().expect("Mapped range");
        let non_black_pixels = bytes
            .chunks_exact(4)
            .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
            .count();
        drop(bytes);
        read_buf.unmap();
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 80 District Risk Heatmap WGSL triggered WebGPU validation error: {val_err:?}"
        );
        assert!(non_black_pixels > 200);
    }

    #[test]
    fn test_phase82_webgpu_field_qaqc_mesh_and_real_gpu_render() {
        use crate::core::field_fabrication::{evaluate_field_fabrication, FieldFabricationConfig};
        use crate::core::lifecycle_ops::FieldQualityControlLedger;

        let mut proj = BimProject::sample_bimcraft_building();
        proj.reinforce_all_concrete(&crate::core::bim::RebarPreset::default());
        let ledger = FieldQualityControlLedger::default();
        let report = evaluate_field_fabrication(&proj, &ledger, &FieldFabricationConfig::default());

        let mesh = build_rtc_field_qaqc_mesh(&FieldQaqcGpuInput {
            report: &report,
            heading_deg: 15.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 11.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.field_qaqc
            .upload(&device, &queue, "field_qaqc_p82", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 82 Field QA/QC WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase83_webgpu_eigenflow_mesh_and_real_gpu_render() {
        use crate::core::eigenflow::{evaluate_eigenflow_studio, EigenFlowConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_eigenflow_studio(&proj, None, &EigenFlowConfig::default());
        let mesh = build_rtc_eigenflow_mesh(&EigenFlowGpuInput {
            report: &report,
            active_step_idx: 6,
            active_cascade_wave: report.cascade.waves.len().saturating_sub(1),
            heading_deg: 18.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 12.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.eigenflow
            .upload(&device, &queue, "eigenflow_p83", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 83 EigenFlow WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_webgpu_extreme_events_mesh_and_real_gpu_render() {
        use crate::core::extreme_events::{
            evaluate_extreme_events, ExtremeEventMode, ExtremeEventsConfig,
        };

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_extreme_events(
            &proj,
            None,
            &ExtremeEventsConfig {
                mode: ExtremeEventMode::Combined,
                ..ExtremeEventsConfig::default()
            },
        );
        let mesh = build_rtc_extreme_events_mesh(&ExtremeEventsGpuInput {
            report: &report,
            heading_deg: 22.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 13.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.extreme_events
            .upload(&device, &queue, "extreme_events_p84", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84 Extreme Events WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_1_webgpu_isolation_mesh_and_real_gpu_render() {
        use crate::core::base_isolation_studio::{evaluate_isolation_studio, IsolationStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_isolation_studio(&proj, None, &IsolationStudioConfig::default());
        let mesh = build_rtc_isolation_mesh(&IsolationGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 14.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.isolation
            .upload(&device, &queue, "isolation_p84_1", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.1 Isolation WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_2_webgpu_wind_mesh_and_real_gpu_render() {
        use crate::core::wind_studio::{evaluate_wind_studio, WindStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_wind_studio(&proj, None, &WindStudioConfig::default());
        let mesh = build_rtc_wind_mesh(&WindGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 15.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.wind_aero
            .upload(&device, &queue, "wind_aero_p84_2", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.2 Wind WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_3_webgpu_shear_wall_mesh_and_real_gpu_render() {
        use crate::core::shear_wall_studio::{evaluate_shear_wall_studio, ShearWallStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_shear_wall_studio(&proj, None, &ShearWallStudioConfig::default());
        let mesh = build_rtc_shear_wall_mesh(&ShearWallGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 16.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.shear_wall
            .upload(&device, &queue, "shear_wall_p84_3", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.3 Shear Wall WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_4_webgpu_connection_mesh_and_real_gpu_render() {
        use crate::core::connection_studio::{evaluate_connection_studio, ConnectionStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_connection_studio(&proj, None, &ConnectionStudioConfig::default());
        let mesh = build_rtc_connection_mesh(&ConnectionGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 17.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.steel_connection
            .upload(&device, &queue, "steel_conn_p84_4", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.4 Steel Connection WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_5_webgpu_prestress_mesh_and_real_gpu_render() {
        use crate::core::prestress_studio::{evaluate_prestress_studio, PrestressStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_prestress_studio(&proj, None, &PrestressStudioConfig::default());
        let mesh = build_rtc_prestress_mesh(&PrestressGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 18.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.prestress
            .upload(&device, &queue, "prestress_p84_5", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.5 Prestress WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_6_webgpu_composite_mesh_and_real_gpu_render() {
        use crate::core::composite_studio::{evaluate_composite_studio, CompositeStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_composite_studio(&proj, None, &CompositeStudioConfig::default());
        let mesh = build_rtc_composite_mesh(&CompositeGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 19.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.composite_deck
            .upload(&device, &queue, "composite_p84_6", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.6 Composite Deck WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_7_webgpu_reliability_mesh_and_real_gpu_render() {
        use crate::core::reliability_studio::{evaluate_reliability_studio, ReliabilityStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_reliability_studio(&proj, None, &ReliabilityStudioConfig::default());
        let mesh = build_rtc_reliability_mesh(&ReliabilityGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 20.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.reliability_form
            .upload(&device, &queue, "reliability_p84_7", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.7 Reliability FORM/SORM WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_8_webgpu_foundation_mesh_and_real_gpu_render() {
        use crate::core::foundation_studio::{evaluate_foundation_studio, FoundationStudioConfig};

        let proj = BimProject::sample_bimcraft_building();
        let report = evaluate_foundation_studio(&proj, None, &FoundationStudioConfig::default());
        let mesh = build_rtc_foundation_mesh(&FoundationGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 21.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.deep_foundation
            .upload(&device, &queue, "foundation_p84_8", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.8 Deep Foundation WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_phase84_9_webgpu_construction_lca_mesh_and_real_gpu_render() {
        use crate::core::construction_lca_studio::{
            evaluate_construction_lca_studio, ConstructionLcaConfig,
        };

        let proj = BimProject::sample_bimcraft_building();
        let report =
            evaluate_construction_lca_studio(&proj, None, &ConstructionLcaConfig::default());
        let mesh = build_rtc_construction_lca_mesh(&ConstructionLcaGpuInput {
            report: &report,
            heading_deg: 10.0,
            visible: true,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert!(mesh.vertices.iter().all(|v| (v.meta[0] - 22.0).abs() < 1e-3));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(waker);
            let mut pinned = std::pin::pin!(fut);
            loop {
                if let std::task::Poll::Ready(val) = pinned.as_mut().poll(&mut cx) {
                    return val;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.construction_lca
            .upload(&device, &queue, "construction_lca_p84_9", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 44.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Phase 84.9 4D/5D/6D Construction LCA WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0865_realistic_biome_and_coastal_water_gpu_meshes() {
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::ArchipelagoBayAndVolcano,
            680.0,
            680.0,
            46,
            46,
            1.0,
        );
        let site_mesh = build_rtc_site_scene_mesh_with_landscape(
            VectorEarthTheme::CityDaylight,
            (-6.2088, 106.8456),
            17.0,
            true,
            Some(&tin),
            &WorldSpatialIndex::default(),
            None,
            &UrbanVectorLayerCache::default(),
            None,
            true,
            0.0,
        );
        let biome_verts: Vec<&GpuEarthVertex> = site_mesh
            .vertices
            .iter()
            .filter(|v| (v.meta[0] - 28.0).abs() < 0.05)
            .collect();
        assert!(
            biome_verts.len() > 3_000,
            "Realistic biome TIN must emit material_kind=28.0 triangles, got {}",
            biome_verts.len()
        );
        assert!(
            biome_verts.iter().any(|v| v.meta[1] < -2.0),
            "Biome terrain must include submerged seabed bathymetry below sea level"
        );
        assert!(
            biome_verts.iter().any(|v| v.meta[1] > 40.0),
            "Biome terrain must include elevated volcanic peaks"
        );
        for v in biome_verts.iter().take(64) {
            let n_len = (v.normal[0] * v.normal[0]
                + v.normal[1] * v.normal[1]
                + v.normal[2] * v.normal[2])
                .sqrt();
            assert!(
                (n_len - 1.0).abs() < 0.02,
                "Smooth terrain normal must be unit length, got {n_len}"
            );
        }

        let water_mesh = build_rtc_coastal_water_mesh(&CoastalWaterGpuInput {
            tin: &tin,
            sea_level_m: 0.0,
            visible: true,
        });
        assert!(
            water_mesh.indices.len() / 3 > 400,
            "Coastal water mesh must emit ocean surface triangles"
        );
        assert!(
            water_mesh
                .vertices
                .iter()
                .all(|v| (v.meta[0] - 29.0).abs() < 0.05),
            "Coastal water vertices must use material_kind=29.0"
        );
        assert!(
            water_mesh.vertices.iter().any(|v| v.meta[1] > 5.0),
            "Coastal water must encode Beer-Lambert optical depth > 5m in bay waters"
        );

        // Live headless WGPU pipeline & WGSL shader validation when a GPU adapter is present
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.site.upload(&device, &queue, "site_biome_v0865", 1, &site_mesh);
        res.water_surface
            .upload(&device, &queue, "water_surface_v0865", 1, &water_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 48.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            16.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            1.25,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Realistic biome & coastal ocean WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0867_curved_road_and_auto_bridge_webgpu_mesh() {
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::ArchipelagoBayAndVolcano,
            680.0,
            680.0,
            46,
            46,
            1.0,
        );
        let mut city = IfcxCityScene::default();
        city.add_curved_road_with_auto_bridge(
            [-190.0, -190.0],
            Some([10.0, -150.0]),
            [50.0, 40.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            Some(&tin),
            0.0,
        )
        .expect("curved auto-bridge");
        let mesh = build_rtc_site_scene_mesh_with_landscape(
            VectorEarthTheme::CityDaylight,
            (-6.2088, 106.8456),
            17.0,
            true,
            Some(&tin),
            &WorldSpatialIndex::default(),
            None,
            &UrbanVectorLayerCache::default(),
            Some(&city),
            true,
            0.0,
        );
        let road_verts: Vec<&GpuEarthVertex> = mesh
            .vertices
            .iter()
            .filter(|v| (v.meta[0] - 3.0).abs() < 0.05)
            .collect();
        assert!(
            road_verts.len() > 600,
            "Curved coastal auto-bridge must emit extruded deck, piers, pylons, and stay cables, got {} verts",
            road_verts.len()
        );
        assert!(
            road_verts.iter().any(|v| v.pos[2] > 18.0),
            "Coastal cable-stayed bridge pylons must rise above +18m relative elevation"
        );
        assert!(mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
    }

    #[test]
    fn test_v0868_road_snapped_zoning_and_procedural_towers_webgpu_mesh() {
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::CoastalIslandMetropolis,
            680.0,
            680.0,
            46,
            46,
            1.0,
        );
        let mut city = IfcxCityScene::default();
        city.active_zone_density = crate::core::gis::ZoneDensityTier::HighDensity;
        city.active_zone_kind = crate::core::gis::IfcxZoneKind::Commercial;
        city.add_curved_road_with_auto_bridge(
            [-110.0, -40.0],
            Some([0.0, -20.0]),
            [110.0, -40.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            Some(&tin),
            0.0,
        )
        .expect("arterial road");
        let spawned = city.auto_zone_parcels_along_roads(Some(&tin), 0.0, 28.0, 24.0);
        assert!(spawned >= 4, "Should auto-zone multiple lots along arterial");

        let mesh = build_rtc_site_scene_mesh_with_landscape(
            VectorEarthTheme::CityDaylight,
            (-6.2088, 106.8456),
            17.0,
            true,
            Some(&tin),
            &WorldSpatialIndex::default(),
            None,
            &UrbanVectorLayerCache::default(),
            Some(&city),
            true,
            0.0,
        );
        let bldg_verts: Vec<&GpuEarthVertex> = mesh
            .vertices
            .iter()
            .filter(|v| (v.meta[0] - 2.0).abs() < 0.05)
            .collect();
        assert!(
            bldg_verts.len() > 250,
            "Road-snapped HighDensity lots must emit multi-massing podium+tower GPU meshes"
        );
        assert!(
            bldg_verts.iter().any(|v| v.pos[2] > 35.0),
            "HighDensity commercial tower shafts + penthouses must rise above +35m"
        );
        assert!(mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
    }

    #[test]
    fn test_v0869_living_city_ambience_traffic_and_shadows_webgpu_mesh() {
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::ArchipelagoBayAndVolcano,
            680.0,
            680.0,
            46,
            46,
            1.0,
        );
        let mut city = IfcxCityScene::default();
        city.active_zone_density = crate::core::gis::ZoneDensityTier::HighDensity;
        city.add_curved_road_with_auto_bridge(
            [65.0, -5.0],
            Some([20.0, 55.0]),
            [-45.0, 95.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            Some(&tin),
            0.0,
        )
        .expect("arterial road");
        let _ = city.auto_zone_parcels_along_roads(Some(&tin), 0.0, 28.0, 24.0);

        let amb_mesh = build_rtc_city_ambience_mesh(&CityAmbienceGpuInput {
            city: &city,
            tin: Some(&tin),
            sea_level_m: 0.0,
            sun_dir_site: [0.45, 0.35, 0.72],
            time_secs: 2.5,
            visible: true,
        });
        assert!(
            amb_mesh.indices.len() / 3 > 100,
            "City ambience mesh must emit dynamic shadows, vehicles & headlights"
        );
        assert!(
            amb_mesh
                .vertices
                .iter()
                .any(|v| (v.meta[0] - 30.0).abs() < 0.05 && v.meta[1] > 0.5),
            "Traffic vehicles must emit material_kind=30.0 headlights"
        );
        assert!(
            amb_mesh
                .vertices
                .iter()
                .any(|v| (v.meta[0] - 30.0).abs() < 0.05 && v.meta[1] < 0.5),
            "Traffic vehicles must emit material_kind=30.0 taillights"
        );

        // Live headless WGPU pipeline validation when GPU adapter is present
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.city_ambience
            .upload(&device, &queue, "city_ambience_v0869", 1, &amb_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 45.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.0,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::NightTwin,
            &cam,
            (-6.2088, 106.8456),
            2.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Living City ambience WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0873_webgpu_section_box_and_level_cut_gpu_clipping() {
        use crate::views::universal_canvas::SectionBoxConfig;
        use std::sync::{Arc, Mutex};

        let proj = BimProject::sample_bimcraft_building();
        let mut sb = SectionBoxConfig::default();
        sb.fit_to_bim_project(&proj, 2.5);
        let (bmin, bmax) = sb.normalized_bounds();
        assert!(bmin[0] < 0.0 && bmax[0] > 0.0);
        assert!(bmin[1] < 0.0 && bmax[1] > 0.0);
        assert!(bmax[2] > bmin[2] + 3.0);

        sb.apply_level_cut(&proj, 0);
        assert!(sb.enabled && sb.level_cut_mode);
        assert!((sb.max_enu_m[2] - sb.cut_plane_offset_m).abs() < 0.25);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        cam.heading_deg = 22.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let u_base = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.0,
            true,
        );
        let u_clipped = u_base.with_section_box(&sb);
        assert_eq!(u_clipped.to_planet_pass_uniforms().clip_min_and_mode[3], 0.0);
        assert_eq!(u_clipped.to_site_pass_uniforms().clip_min_and_mode[3], 1.0);
        assert_eq!(
            u_clipped.to_site_unclipped_pass_uniforms().clip_min_and_mode[3],
            0.0
        );

        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 999,
            deform_scale: 35.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            heading_deg: 0.0,
            subsurface_pile_depth_m: 4.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0, 0.0, 0.0],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        assert!(bim_mesh.indices.len() / 3 > 100);

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.bim.upload(&device, &queue, "bim_v0873", 1, &bim_mesh);
        res.ensure_targets(&device, 64, 64);

        let out_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("v0873_section_out"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let out_view = out_tex.create_view(&Default::default());
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("v0873_readback"),
            size: (64 * 64 * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let render_and_count = |u_site: &EarthPassUniforms| -> usize {
            queue.write_buffer(
                &res.planet_uniform_buf,
                0,
                struct_as_u8_slice(&u_base.to_planet_pass_uniforms()),
            );
            queue.write_buffer(&res.site_uniform_buf, 0, struct_as_u8_slice(u_site));
            let mut encoder = device.create_command_encoder(&Default::default());
            res.render_offscreen_passes(&mut encoder, true);
            {
                let target = res.targets.as_ref().expect("Targets allocated");
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("v0873_composite_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &out_view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                    multiview_mask: None,
                });
                pass.set_viewport(0.0, 0.0, 64.0, 64.0, 0.0, 1.0);
                pass.set_scissor_rect(0, 0, 64, 64);
                pass.set_pipeline(&res.composite_pipeline);
                pass.set_bind_group(0, &target.composite_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            encoder.copy_texture_to_buffer(
                out_tex.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &read_buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(64 * 4),
                        rows_per_image: None,
                    },
                },
                wgpu::Extent3d {
                    width: 64,
                    height: 64,
                    depth_or_array_layers: 1,
                },
            );
            queue.submit([encoder.finish()]);
            let done: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> =
                Arc::new(Mutex::new(None));
            let done_cb = Arc::clone(&done);
            read_buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                *done_cb.lock().unwrap() = Some(r);
            });
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            assert!(matches!(*done.lock().unwrap(), Some(Ok(()))));
            let bytes = read_buf.slice(..).get_mapped_range().expect("Mapped");
            let count = bytes
                .chunks_exact(4)
                .filter(|px| (px[0] > 0 || px[1] > 0 || px[2] > 0) && px[3] > 0)
                .count();
            drop(bytes);
            read_buf.unmap();
            count
        };

        let full_pixels = render_and_count(&u_base.to_site_pass_uniforms());
        assert!(
            full_pixels > 40,
            "Expected unclipped BIM render to produce visible pixels (got {full_pixels})"
        );

        let mut tight_clip = SectionBoxConfig::default();
        tight_clip.enabled = true;
        tight_clip.min_enu_m = [0.0, 0.0, -1.0];
        tight_clip.max_enu_m = [3.0, 3.0, 1.5];
        let u_tight = u_base.with_section_box(&tight_clip);
        let clipped_pixels = render_and_count(&u_tight.to_site_pass_uniforms());
        assert!(
            clipped_pixels < full_pixels,
            "Expected WGSL 3D Section Box discard to strictly reduce BIM pixels ({clipped_pixels} vs {full_pixels})"
        );

        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Section Box WGSL clipping pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0875_mep_systems_3d_webgpu_mesh_and_section_box_clipping() {
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::mep_engine::{evaluate_mep_systems, MepSystemsConfig};
        use crate::views::universal_canvas::SectionBoxConfig;

        let proj = BimProject::sample_bimcraft_building();
        let site = SiteEnvironmentalCoupling::default();
        let mep_rep = evaluate_mep_systems(&proj, Some(&site), None, &MepSystemsConfig::default());
        let mep_mesh = build_rtc_mep_systems_mesh(&MepSystemsGpuInput {
            report: &mep_rep,
            heading_deg: 0.0,
            visible: true,
        });
        assert!(
            mep_mesh.indices.len() / 3 > 40,
            "Expected 3D MEP conduit & plant triangles"
        );
        assert!(
            mep_mesh.vertices.iter().all(|v| (v.meta[0] - 31.0).abs() < 1e-3),
            "All Building MEP vertices must carry material_kind = 31.0"
        );

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.mep_systems
            .upload(&device, &queue, "mep_v0875", 1, &mep_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let mut sb = SectionBoxConfig::default();
        sb.apply_level_cut(&proj, 0);
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.25,
            true,
        )
        .with_section_box(&sb);
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Building MEP WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0876_clash_guardrail_3d_webgpu_beacons_and_section_box() {
        use crate::core::clash_engine::{evaluate_spatial_clashes, SpatialClashConfig};
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::core::mep_engine::{evaluate_mep_systems, MepSystemsConfig};
        use crate::views::universal_canvas::SectionBoxConfig;

        let proj = BimProject::sample_bimcraft_building();
        let site = SiteEnvironmentalCoupling::default();
        let mut mep_cfg = MepSystemsConfig::default();
        mep_cfg.plenum_drop_below_slab_m = 0.25;
        let mep_rep = evaluate_mep_systems(&proj, Some(&site), None, &mep_cfg);
        let clash_rep = evaluate_spatial_clashes(&proj, &mep_rep, &SpatialClashConfig::default());
        assert!(!clash_rep.clashes.is_empty());

        let clash_mesh = build_rtc_clash_guardrail_mesh(&ClashGuardrailGpuInput {
            report: &clash_rep,
            heading_deg: 0.0,
            visible: true,
        });
        assert!(clash_mesh.indices.len() / 3 > 12);
        assert!(
            clash_mesh.vertices.iter().all(|v| (v.meta[0] - 32.0).abs() < 1e-3),
            "All Clash Guardrail vertices must carry material_kind = 32.0"
        );

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.clash_guardrail
            .upload(&device, &queue, "clash_v0876", 1, &clash_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let mut sb = SectionBoxConfig::default();
        sb.apply_level_cut(&proj, 0);
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.6,
            true,
        )
        .with_section_box(&sb);
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Clash Guardrail WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0877_urban_utilities_3d_webgpu_xray_and_section_box() {
        use crate::core::gis::{
            evaluate_urban_utilities, DemTerrainPreset, IfcxCityScene, IfcxRoadKind,
            TinSurfaceMesh, UrbanUtilitiesConfig,
        };
        use crate::core::lifecycle_ops::SiteEnvironmentalCoupling;
        use crate::views::universal_canvas::SectionBoxConfig;

        let proj = BimProject::sample_bimcraft_building();
        let site = SiteEnvironmentalCoupling::default();
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::TerracedCutFillPad,
            320.0,
            320.0,
            20,
            20,
            1.0,
        );
        let mut city = IfcxCityScene::default();
        let _ = city.add_curved_road_with_auto_bridge(
            [-55.0, -18.0],
            Some([0.0, -4.0]),
            [55.0, 12.0],
            IfcxRoadKind::Collector,
            false,
            0.0,
            Some(&tin),
            0.0,
        );
        let cfg = UrbanUtilitiesConfig::default();
        let rep = evaluate_urban_utilities(&city, &proj, Some(&tin), 0.0, Some(&site), &cfg);

        let util_mesh = build_rtc_urban_utilities_mesh(&UrbanUtilitiesGpuInput {
            report: &rep,
            visible: true,
        });
        assert!(util_mesh.indices.len() / 3 >= 24);
        assert!(
            util_mesh.vertices.iter().all(|v| (v.meta[0] - 33.0).abs() < 1e-3),
            "All Subsurface Urban Utilities vertices must carry material_kind = 33.0"
        );

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.urban_utilities_xray = true;
        res.urban_utilities
            .upload(&device, &queue, "urban_util_v0877", 1, &util_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.0,
            &cam,
        );
        let mut sb = SectionBoxConfig::default();
        sb.fit_to_bim_project(&proj, 35.0);
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.6,
            true,
        )
        .with_section_box(&sb);
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Subsurface Urban Utilities X-Ray WGSL pass triggered WebGPU validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0878_city_intersections_3d_webgpu_roundabout_and_promoted_shell_suppression() {
        use crate::core::gis::{
            IfcxCityScene, IfcxRoadKind, IfcxZoneKind, UrbanVectorLayerCache, WorldSpatialIndex,
        };
        use crate::core::BimProject;
        use crate::views::universal_canvas::{EarthBimLens, SectionBoxConfig};

        let mut city = IfcxCityScene::default();
        city.prefer_roundabouts = true;
        city.add_road([-60.0, 0.0], [60.0, 0.0], IfcxRoadKind::Arterial, false);
        city.add_road([0.0, -55.0], [0.0, 55.0], IfcxRoadKind::Collector, false);
        let z = city
            .add_zone([26.0, 24.0], 26.0, 22.0, 0.0, IfcxZoneKind::Commercial)
            .clone();

        let world_idx = WorldSpatialIndex::default();
        let urban_vecs = UrbanVectorLayerCache::default();

        let before_mesh = build_rtc_site_scene_mesh(
            VectorEarthTheme::CoastalBlueprint,
            (-6.2088, 106.8456),
            17.0,
            false,
            None,
            &world_idx,
            None,
            &urban_vecs,
            Some(&city),
        );
        let sig_before_tris = before_mesh.indices.len() / 3;
        assert!(sig_before_tris > 40);

        // Switching promoted_zone_id suppresses the procedural tower triangles
        city.promoted_zone_id = Some(z.id);
        let after_mesh = build_rtc_site_scene_mesh(
            VectorEarthTheme::CoastalBlueprint,
            (-6.2088, 106.8456),
            17.0,
            false,
            None,
            &world_idx,
            None,
            &urban_vecs,
            Some(&city),
        );
        let after_tris = after_mesh.indices.len() / 3;
        assert!(
            after_tris < sig_before_tris,
            "Promoting zone {} must suppress its procedural tower shell ({after_tris} < {sig_before_tris})",
            z.id
        );

        let (promoted_bim, _) =
            crate::core::gis::promote_city_building_to_bim(&z, (-6.2088, 106.8456))
                .expect("promote zone");
        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &promoted_bim,
            members: &[],
            lens: EarthBimLens::Clean,
            erection_day_limit: 365,
            deform_scale: 12.0,
            active_modal_mode: 0,
            modal_phase_sin: 0.0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 1.0,
            subsurface_pile_depth_m: 12.0,
            heading_deg: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
        });
        assert!(bim_mesh.indices.len() / 3 > 100);

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        res.site.upload(&device, &queue, "site_v0878", 1, &after_mesh);
        res.bim.upload(&device, &queue, "bim_v0878", 1, &bim_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.0,
            &cam,
        );
        let sb = SectionBoxConfig::default();
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            1.6,
            true,
        )
        .with_section_box(&sb);
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "City-to-BIM & Smart Intersections WebGPU pass triggered validation error: {val_err:?}"
        );
        let _ = BimProject::default();
    }

    #[test]
    fn test_v0928_webgpu_pbr_ggx_materials_soft_bim_shadows_and_aerial_perspective() {
        // 1. Verify EARTH_WGSL exposes pure-WGSL GGX PBR, sky IBL, soft shadow & Mie aerial perspective functions
        for token in [
            "fresnel_schlick",
            "distribution_ggx",
            "geometry_smith",
            "eval_sky_ibl",
            "eval_pbr_surface",
            "filmic_aces_soft",
            "kind >= 38.5",
            "kind >= 2.5 && kind < 3.5",
            "aerial_col",
        ] {
            assert!(
                EARTH_WGSL.contains(token),
                "EARTH_WGSL missing Update 8/10 PBR/shadow token '{token}'"
            );
        }

        // 2. Verify soft sun-projected BIM ground shadows emit umbra & penumbra triangles and track sun azimuth
        let proj = BimProject::sample_bimcraft_building();
        let night_empty = build_rtc_bim_ground_shadows_mesh(&proj, 0.0, [0.5, 0.2, 0.01], 0.0);
        assert!(
            night_empty.vertices.is_empty(),
            "Below-horizon sun must not emit cast shadows"
        );

        let east_sun = build_rtc_bim_ground_shadows_mesh(&proj, 0.0, [0.70, 0.25, 0.66], 0.0);
        let west_sun = build_rtc_bim_ground_shadows_mesh(&proj, 0.0, [-0.70, 0.25, 0.66], 0.0);
        assert!(!east_sun.indices.is_empty());
        assert!(
            east_sun
                .vertices
                .iter()
                .all(|v| (v.meta[0] - 39.0).abs() < 0.05),
            "BIM shadows must carry material_kind = 39.0"
        );
        assert!(
            east_sun.vertices.iter().any(|v| v.meta[3] > 0.9),
            "BIM shadows must include inner umbra vertices (phase=1.0)"
        );
        assert!(
            east_sun.vertices.iter().any(|v| v.meta[3] < 0.1),
            "BIM shadows must include outer feathered penumbra vertices (phase=0.0)"
        );
        let mean_x = |m: &GpuMeshPayload| -> f32 {
            m.vertices.iter().map(|v| v.pos[0]).sum::<f32>() / m.vertices.len().max(1) as f32
        };
        assert!(
            mean_x(&east_sun) < mean_x(&west_sun) - 1.0,
            "Shadow centroid must shift West when sun moves East ({:.2} vs {:.2})",
            mean_x(&east_sun),
            mean_x(&west_sun)
        );

        // 3. Verify city tower shadows also route through material_kind = 39.0
        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::ArchipelagoBayAndVolcano,
            680.0,
            680.0,
            46,
            46,
            1.0,
        );
        let mut city = IfcxCityScene::default();
        city.active_zone_density = crate::core::gis::ZoneDensityTier::HighDensity;
        city.add_curved_road_with_auto_bridge(
            [65.0, -5.0],
            Some([20.0, 55.0]),
            [-45.0, 95.0],
            crate::core::gis::IfcxRoadKind::Arterial,
            false,
            0.0,
            Some(&tin),
            0.0,
        )
        .unwrap();
        let _ = city.auto_zone_parcels_along_roads(Some(&tin), 0.0, 28.0, 24.0);
        let amb = build_rtc_city_ambience_mesh(&CityAmbienceGpuInput {
            city: &city,
            tin: Some(&tin),
            sea_level_m: 0.0,
            sun_dir_site: [0.55, 0.35, 0.72],
            time_secs: 1.0,
            visible: true,
        });
        assert!(
            amb.vertices
                .iter()
                .any(|v| (v.meta[0] - 39.0).abs() < 0.05),
            "City ambience shadows must emit material_kind = 39.0"
        );

        // 4. Headless WGPU shader compilation & render validation when GPU adapter exists
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            heading_deg: 0.0,
            deform_scale: 1.0,
            modal_phase_sin: 0.0,
            active_modal_mode: 0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            erection_day_limit: 999,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
            subsurface_pile_depth_m: 8.0,
        });
        res.bim.upload(&device, &queue, "bim_v0928", 1, &bim_mesh);
        res.bim_shadows
            .upload(&device, &queue, "bim_shadows_v0928", 1, &east_sun);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 38.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CoastalBlueprint,
            &cam,
            (-6.2088, 106.8456),
            2.4,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Update 8/10 PBR + BIM Shadow WGSL triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0931_force_diagram_mesh_and_wgsl_validation() {
        use crate::core::{BimProject, FemSolver, ForceDiagramKind, LoadCombinationPreset};

        let proj = BimProject::sample_bimcraft_building();
        let fem = proj.to_structural_model();
        let snap = FemSolver::solve_force_diagrams_for_combination(
            &fem,
            LoadCombinationPreset::Lc4_12D10E10L,
        )
        .expect("Sample BIM frame should solve force diagrams");

        let off_mesh = build_rtc_force_diagram_mesh(&ForceDiagramGpuInput {
            snapshot: &snap,
            mode: ForceDiagramKind::Off,
            scale: 1.0,
            heading_deg: 0.0,
        });
        assert!(off_mesh.vertices.is_empty());

        for mode in [
            ForceDiagramKind::BendingMoment,
            ForceDiagramKind::ShearForce,
            ForceDiagramKind::AxialForce,
            ForceDiagramKind::SupportReactions,
        ] {
            let mesh = build_rtc_force_diagram_mesh(&ForceDiagramGpuInput {
                snapshot: &snap,
                mode,
                scale: 1.25,
                heading_deg: 25.0,
            });
            assert!(
                !mesh.vertices.is_empty() && !mesh.indices.is_empty(),
                "Force diagram mode {:?} should emit 3D GPU mesh",
                mode
            );
            assert!(mesh
                .vertices
                .iter()
                .all(|v| (v.meta[0] - 40.0).abs() < 0.01 && v.pos.iter().all(|c| c.is_finite())));
        }

        // Also validate WGSL shader + force_diagrams GPU slot execution on real wgpu adapter if present
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        let bmd_mesh = build_rtc_force_diagram_mesh(&ForceDiagramGpuInput {
            snapshot: &snap,
            mode: ForceDiagramKind::BendingMoment,
            scale: 1.0,
            heading_deg: 0.0,
        });
        res.force_diagrams
            .upload(&device, &queue, "force_diagrams_v0931", 1, &bmd_mesh);
        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 38.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            2.4,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Update 1/10 Force Diagrams WGSL triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0932_hardware_shadow_map_ortho_matrix_and_pcf_wgsl_validation() {
        use crate::core::bim::BimProject;

        // 1. Verify orthographic shadow matrix projection & depth ordering
        let sun = [0.55_f32, 0.35, 0.75];
        let center = [2.0_f32, -1.5, 8.0];
        let light_vp = build_sun_shadow_ortho_mvp(sun, center, 64.0);
        assert!(light_vp.iter().all(|v| v.is_finite()));

        let proj_light = |p: [f32; 3]| -> [f32; 3] {
            let cx = light_vp[0] * p[0] + light_vp[4] * p[1] + light_vp[8] * p[2] + light_vp[12];
            let cy = light_vp[1] * p[0] + light_vp[5] * p[1] + light_vp[9] * p[2] + light_vp[13];
            let cz = light_vp[2] * p[0] + light_vp[6] * p[1] + light_vp[10] * p[2] + light_vp[14];
            let cw = light_vp[3] * p[0] + light_vp[7] * p[1] + light_vp[11] * p[2] + light_vp[15];
            [cx / cw, cy / cw, cz / cw]
        };

        let c_ndc = proj_light(center);
        assert!(c_ndc[0].abs() < 0.05 && c_ndc[1].abs() < 0.05);
        assert!(
            c_ndc[2] > 0.05 && c_ndc[2] < 0.95,
            "Center depth should lie strictly inside [0, 1], got {}",
            c_ndc[2]
        );

        let closer_to_sun = [center[0] + sun[0] * 12.0, center[1] + sun[1] * 12.0, center[2] + sun[2] * 12.0];
        let behind_occluder = [center[0] - sun[0] * 12.0, center[1] - sun[1] * 12.0, center[2] - sun[2] * 12.0];
        let z_front = proj_light(closer_to_sun)[2];
        let z_back = proj_light(behind_occluder)[2];
        assert!(
            z_front < c_ndc[2] && c_ndc[2] < z_back,
            "Points closer to sun must have smaller WebGPU NDC depth ({z_front} < {} < {z_back})",
            c_ndc[2]
        );

        // 2. Verify WGSL shader contains hardware shadow map + 9-tap PCF declarations
        for req in [
            "shadow_map",
            "shadow_sampler",
            "textureSampleCompare",
            "sample_shadow_pcf",
            "light_vp",
            "shadow_params",
        ] {
            assert!(
                EARTH_WGSL.contains(req),
                "EARTH_WGSL missing hardware shadow symbol '{req}'"
            );
        }
        assert!(SHADOW_DEPTH_WGSL.contains("vs_shadow"));

        // 3. Validate Depth32Float shadow pass + PCF comparison sampling on real wgpu adapter if present
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        let proj = BimProject::sample_bimcraft_building();
        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            heading_deg: 0.0,
            deform_scale: 1.0,
            modal_phase_sin: 0.0,
            active_modal_mode: 0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            erection_day_limit: 999,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
            subsurface_pile_depth_m: 8.0,
        });
        res.bim.upload(&device, &queue, "bim_v0932", 1, &bim_mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 40.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            2.4,
            true,
        )
        .with_hardware_shadows(true, [0.0, 0.0, 6.0], 48.0);

        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        queue.write_buffer(
            &res.shadow_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_shadow_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        for enabled in [true, false] {
            res.hardware_shadows_enabled = enabled;
            let mut encoder = device.create_command_encoder(&Default::default());
            res.render_offscreen_passes(&mut encoder, true);
            queue.submit([encoder.finish()]);
        }
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Update 2/10 Hardware Shadow Mapping WGSL triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0933_multi_selection_direct_manip_halos() {
        use crate::core::{BimElementKind, BimProject};

        let proj = BimProject::sample_bimcraft_building();
        let c0 = proj.columns[0].id;
        let c1 = proj.columns[1].id;
        let r0 = proj.runs[0].id;

        let single = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
            project: &proj,
            selected: Some((BimElementKind::Column, c0)),
            extra_selected: &[],
            hovered: None,
            active_axis: GizmoAxis::None,
            drag_preview_delta_mm: [0.0; 3],
            heading_deg: 0.0,
            show_gizmo: true,
        });
        let multi = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
            project: &proj,
            selected: Some((BimElementKind::Column, c0)),
            extra_selected: &[
                (BimElementKind::Column, c0),
                (BimElementKind::Column, c1),
                (BimElementKind::Run, r0),
            ],
            hovered: None,
            active_axis: GizmoAxis::AxisX,
            drag_preview_delta_mm: [1000.0, 0.0, 0.0],
            heading_deg: 15.0,
            show_gizmo: true,
        });

        assert!(
            multi.vertices.len() > single.vertices.len(),
            "Multi-selection + drag preview must emit extra halo & ghost vertices ({} > {})",
            multi.vertices.len(),
            single.vertices.len()
        );
        assert!(multi.vertices.iter().all(|v| {
            (v.meta[0] - 37.0).abs() < 0.01 && v.pos.iter().all(|c| c.is_finite())
        }));
    }

    #[test]
    fn test_v0934_section_box_gizmo_mesh_and_cut_hatch_wgsl_validation() {
        use crate::core::bim::BimProject;
        use crate::views::universal_canvas::{SectionBoxConfig, SectionBoxFaceHandle};

        let mut sec = SectionBoxConfig::default();
        assert!(!sec.enabled);
        let empty = build_rtc_section_box_gizmo_mesh(&SectionBoxGizmoGpuInput {
            section: &sec,
            hovered_face: SectionBoxFaceHandle::None,
            active_face: SectionBoxFaceHandle::None,
        });
        assert!(empty.vertices.is_empty());

        sec.enabled = true;
        sec.show_wireframe = true;
        let mesh = build_rtc_section_box_gizmo_mesh(&SectionBoxGizmoGpuInput {
            section: &sec,
            hovered_face: SectionBoxFaceHandle::MaxX,
            active_face: SectionBoxFaceHandle::MaxZ,
        });
        assert!(
            !mesh.vertices.is_empty() && !mesh.indices.is_empty(),
            "Active Section-Box cage + 6 face handles should emit 3D mesh"
        );
        assert!(mesh
            .vertices
            .iter()
            .all(|v| (v.meta[0] - 41.0).abs() < 0.01 && v.pos.iter().all(|c| c.is_finite())));
        assert!(
            mesh.vertices.iter().any(|v| v.meta[3] > 0.90),
            "Active/hovered section face handles must emit solid handle phase > 0.90"
        );

        assert!(EARTH_WGSL.contains("@builtin(front_facing) is_front: bool"));
        assert!(EARTH_WGSL.contains("kind >= 40.5"));

        // Validate WGSL + unclipped section_box_gizmo pass on real wgpu adapter if available
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        let proj = BimProject::sample_bimcraft_building();
        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            heading_deg: 0.0,
            deform_scale: 1.0,
            modal_phase_sin: 0.0,
            active_modal_mode: 0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            erection_day_limit: 999,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
            subsurface_pile_depth_m: 8.0,
        });
        res.bim.upload(&device, &queue, "bim_v0934", 1, &bim_mesh);
        res.section_box_gizmo
            .upload(&device, &queue, "sb_gizmo_v0934", 1, &mesh);

        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 42.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            2.4,
            true,
        )
        .with_section_box(&sec);

        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_unclipped_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Update 4/10 Section-Box Gizmo & Cut Hatch WGSL triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0936_measure_3d_webgpu_mesh_and_wgsl_validation() {
        use crate::views::universal_canvas::{
            SectionBoxConfig, SpatialMeasure3DState, SpatialMeasureMode,
        };

        let mut ms = SpatialMeasure3DState::default();
        // Disabled & empty -> empty mesh
        assert!(build_rtc_measure_3d_mesh(&Measure3DOverlayGpuInput { state: &ms })
            .vertices
            .is_empty());

        // Populate pinned Distance3D (3-4-0 + ΔZ=2.5m), ClearHeight, PolygonArea (6x8 = 48m²) + active pending/hover
        ms.add_pinned_annotation(
            SpatialMeasureMode::Distance3D,
            vec![[0.0, 0.0, 0.0], [3.0, 4.0, 2.5]],
            "Diag Span".to_string(),
        );
        ms.add_pinned_annotation(
            SpatialMeasureMode::ClearHeight,
            vec![[2.0, 2.0, 0.0], [2.4, 2.0, 3.5]],
            String::new(),
        );
        ms.add_pinned_annotation(
            SpatialMeasureMode::PolygonArea,
            vec![
                [0.0, 0.0, 3.5],
                [6.0, 0.0, 3.5],
                [6.0, 8.0, 3.5],
                [0.0, 8.0, 3.5],
            ],
            "Slab Zone".to_string(),
        );
        ms.active = true;
        ms.mode = SpatialMeasureMode::PolygonArea;
        ms.pending_points_enu_m = vec![[1.0, 1.0, 0.0], [5.0, 1.0, 0.0]];
        ms.hover_point_enu_m = Some([5.0, 4.0, 0.0]);

        let mesh = build_rtc_measure_3d_mesh(&Measure3DOverlayGpuInput { state: &ms });
        assert!(
            !mesh.vertices.is_empty() && !mesh.indices.is_empty(),
            "3D measurement overlay should emit non-empty triangles"
        );
        assert!(
            mesh.vertices
                .iter()
                .all(|v| (v.meta[0] - 42.0).abs() < 0.01 && v.pos.iter().all(|c| c.is_finite())),
            "All 3D measurement vertices must use material_kind = 42.0 and finite coords"
        );
        assert!(EARTH_WGSL.contains("kind >= 41.5"));

        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };

        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        let proj = BimProject::sample_bimcraft_building();
        let bim_mesh = build_rtc_active_bim_fem_mesh(&ActiveBimGpuInput {
            project: &proj,
            members: &[],
            lens: EarthBimLens::Clean,
            heading_deg: 0.0,
            deform_scale: 1.0,
            modal_phase_sin: 0.0,
            active_modal_mode: 0,
            n1_removed_bim: None,
            cascade_failed_bim: &[],
            cascade_step_progress: 0.0,
            diff_overlay_active: false,
            diff_added_bim: &[],
            diff_modified_bim: &[],
            diff_deleted_ghosts: &[],
            erection_day_limit: 999,
            replay_story_elevs_m: &[],
            replay_story_disp_xyz_m: &[],
            replay_ground_shake_xyz_m: [0.0; 3],
            replay_hinge_states: &[],
            shm_story_retention: &[],
            subsurface_pile_depth_m: 8.0,
        });
        res.bim.upload(&device, &queue, "bim_v0936", 1, &bim_mesh);
        res.measure_3d
            .upload(&device, &queue, "measure_3d_v0936", 1, &mesh);

        let mut sec = SectionBoxConfig::default();
        sec.enabled = true;
        let mut cam = GlobeCamera::default();
        cam.tilt_deg = 40.0;
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            17.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            2.4,
            true,
        )
        .with_section_box(&sec);

        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_unclipped_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Update 6/10 3D Measurement WebGPU & WGSL triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v0939_pbr_glazing_sun_angle_override_and_sky_dome_uniforms() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(1280.0, 720.0));
        let mut cam_east = GlobeCamera::default();
        cam_east.set_sun_angles(90.0, 22.0);
        cam_east.set_glazing_and_sky(1.75, 1.40);
        let enu_east = cam_east.local_sun_dir_enu();
        assert!((enu_east[0] - 22.0_f32.to_radians().cos()).abs() < 1e-4);
        assert!(enu_east[1].abs() < 1e-4);
        assert!((enu_east[2] - 22.0_f32.to_radians().sin()).abs() < 1e-4);

        let mut cam_west = GlobeCamera::default();
        cam_west.set_sun_angles(270.0, 10.0);
        cam_west.set_glazing_and_sky(0.65, 0.85);
        let enu_west = cam_west.local_sun_dir_enu();
        assert!(enu_west[0] < -0.9);
        assert!(enu_west[2] > 0.0);

        let xf_east = GlobeScreenTransform::from_view(rect, -6.2088, 106.8456, 17.5, &cam_east);
        let xf_west = GlobeScreenTransform::from_view(rect, -6.2088, 106.8456, 17.5, &cam_west);
        let u_east = RtcCameraUniforms::from_globe_xform(
            &xf_east,
            VectorEarthTheme::CityDaylight,
            &cam_east,
            (-6.2088, 106.8456),
            1.0,
            true,
        );
        let u_west = RtcCameraUniforms::from_globe_xform(
            &xf_west,
            VectorEarthTheme::CityDaylight,
            &cam_west,
            (-6.2088, 106.8456),
            1.0,
            true,
        );
        assert!(u_east.sun_dir_site[0] > 0.85 && u_west.sun_dir_site[0] < -0.85);
        assert_ne!(u_east.shadow_light_vp, u_west.shadow_light_vp);
        assert!(
            u_west.golden_mix > u_east.golden_mix,
            "10° low sun should boost golden_mix relative to 22°"
        );

        let mut cam_night = GlobeCamera::default();
        cam_night.set_sun_angles(290.0, -5.0);
        let xf_night = GlobeScreenTransform::from_view(rect, -6.2088, 106.8456, 17.5, &cam_night);
        let u_night = RtcCameraUniforms::from_globe_xform(
            &xf_night,
            VectorEarthTheme::CityDaylight,
            &cam_night,
            (-6.2088, 106.8456),
            1.0,
            true,
        );
        assert!(
            u_night.night_mix > 0.4,
            "Below-horizon manual sun altitude (-5°) should raise night_mix: got {}",
            u_night.night_mix
        );

        // Verify uniform buffer packing in golden_pad[1..=2]
        let gpu_u = u_east.to_site_pass_uniforms();
        assert!((gpu_u.golden_pad[1] - 1.75).abs() < 1e-4);
        assert!((gpu_u.golden_pad[2] - 1.40).abs() < 1e-4);

        // Verify sky dome gradient luminance hierarchy (Day > Dusk > Night)
        let (zen_day, hor_day) =
            compute_sky_dome_zenith_horizon_colors(VectorEarthTheme::CityDaylight, 0.0, 0.0, 1.2);
        let (zen_dusk, hor_dusk) =
            compute_sky_dome_zenith_horizon_colors(VectorEarthTheme::CityDaylight, 0.0, 0.9, 1.0);
        let (zen_night, _hor_night) =
            compute_sky_dome_zenith_horizon_colors(VectorEarthTheme::CityDaylight, 0.9, 0.0, 1.0);
        assert!(zen_day.b() > zen_night.b() + 80);
        assert!(hor_dusk.r() >= hor_day.r().saturating_sub(15));
        assert!(zen_dusk.b() > zen_night.b());

        // Verify WGSL exposes PBR glazing & sky dome tokens
        for token in [
            "u_glaze_refl",
            "u_sky_int",
            "eval_sky_ibl",
            "fresnel_schlick",
            "horizon_band",
            "low_e_rim",
        ] {
            assert!(
                EARTH_WGSL.contains(token),
                "EARTH_WGSL missing Update 9/10 PBR glazing/sky token '{token}'"
            );
        }
    }

    #[test]
    fn test_v0941_load_arrows_webgpu_mesh_and_shader() {
        use crate::core::{
            BimCommand, BimCommandBus, BimCustomLoadKind, FemSolver, LoadCombinationPreset, P2,
        };

        let mut bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let top_level_id = bus.project.levels.last().map(|l| l.id).unwrap_or(1);
        let run_id = bus.project.runs[0].id;
        let run_mid = P2(
            (bus.project.runs[0].start.0 + bus.project.runs[0].end.0) * 0.5,
            (bus.project.runs[0].start.1 + bus.project.runs[0].end.1) * 0.5,
        );

        bus.execute(BimCommand::AddCustomLoad {
            name: "Pt C1".to_string(),
            kind: BimCustomLoadKind::PointNodal,
            level_id: top_level_id,
            target_element_id: None,
            pos_mm: P2(0.0, 0.0),
            fx_kn: 0.0,
            fy_kn: -80.0,
            fz_kn: 0.0,
        })
        .unwrap();
        bus.execute(BimCommand::AddCustomLoad {
            name: "UDL B1".to_string(),
            kind: BimCustomLoadKind::LineDistributed,
            level_id: top_level_id,
            target_element_id: Some(run_id),
            pos_mm: run_mid,
            fx_kn: 0.0,
            fy_kn: -15.0,
            fz_kn: 0.0,
        })
        .unwrap();
        bus.execute(BimCommand::AddCustomLoad {
            name: "Slab Live".to_string(),
            kind: BimCustomLoadKind::AreaFloor,
            level_id: top_level_id,
            target_element_id: None,
            pos_mm: P2(3000.0, 2000.0),
            fx_kn: 0.0,
            fy_kn: -4.5,
            fz_kn: 0.0,
        })
        .unwrap();

        let fem = bus.project.to_structural_model();
        let snap = FemSolver::solve_force_diagrams_for_combination(
            &fem,
            LoadCombinationPreset::Lc4_12D10E10L,
        )
        .expect("LC4 snapshot should solve");
        assert!(!snap.applied_loads.is_empty());

        let mesh = build_rtc_load_arrows_mesh(&LoadArrowsGpuInput {
            snapshot: Some(&snap),
            project: &bus.project,
            scale: 1.0,
            heading_deg: 15.0,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.vertices
                .iter()
                .all(|v| (v.meta[0] - 43.0).abs() < 1e-4),
            "All load arrow vertices must carry material_kind = 43.0"
        );

        let idx_42 = EARTH_WGSL
            .find("kind >= 42.5")
            .expect("EARTH_WGSL must handle kind >= 42.5");
        let idx_41 = EARTH_WGSL
            .find("kind >= 41.5")
            .expect("EARTH_WGSL must handle kind >= 41.5");
        assert!(
            idx_42 < idx_41,
            "kind >= 42.5 branch must appear before kind >= 41.5 in EARTH_WGSL::fs_main"
        );
    }

    #[test]
    fn test_v0942_story_drift_webgpu_mesh_and_shader() {
        use crate::core::{
            evaluate_story_drift_and_irregularity, BimCommandBus, StoryDriftConfig,
        };

        let bus = BimCommandBus::from_project(BimProject::sample_bimcraft_building());
        let fem = bus.project.to_structural_model();
        let rep = evaluate_story_drift_and_irregularity(
            &fem,
            Some(&bus.project),
            StoryDriftConfig::default(),
        )
        .expect("Story drift evaluation should succeed on sample building");
        assert!(!rep.stories.is_empty());

        let mesh = build_rtc_story_drift_mesh(&StoryDriftGpuInput {
            report: &rep,
            heading_deg: 20.0,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.vertices
                .iter()
                .all(|v| (v.meta[0] - 44.0).abs() < 1e-4),
            "All story drift vertices must carry material_kind = 44.0"
        );

        let idx_43 = EARTH_WGSL
            .find("kind >= 43.5")
            .expect("EARTH_WGSL must handle kind >= 43.5");
        let idx_42 = EARTH_WGSL
            .find("kind >= 42.5")
            .expect("EARTH_WGSL must handle kind >= 42.5");
        assert!(
            idx_43 < idx_42,
            "kind >= 43.5 branch must appear before kind >= 42.5 in EARTH_WGSL::fs_main"
        );
    }

    #[test]
    fn test_v0943_grid_datum_webgpu_mesh_and_shader() {
        let proj = BimProject::sample_bimcraft_building();
        let mesh = build_rtc_grid_datum_mesh(&GridDatumGpuInput {
            project: &proj,
            active_story_idx: 1,
            show_grids: true,
            show_levels: true,
            heading_deg: 25.0,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.vertices
                .iter()
                .all(|v| (v.meta[0] - 45.0).abs() < 1e-4),
            "All 3D grid & level datum vertices must carry material_kind = 45.0"
        );

        let idx_44 = EARTH_WGSL
            .find("kind >= 44.5")
            .expect("EARTH_WGSL must handle kind >= 44.5");
        let idx_43 = EARTH_WGSL
            .find("kind >= 43.5")
            .expect("EARTH_WGSL must handle kind >= 43.5");
        assert!(
            idx_44 < idx_43,
            "kind >= 44.5 branch must appear before kind >= 43.5 in EARTH_WGSL::fs_main"
        );
    }

    #[test]
    fn test_v0944_direct_manip_rotate_ring_gizmo_mesh() {
        let proj = BimProject::sample_bimcraft_building();
        let first_col_id = proj.columns[0].id;
        let base = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
            project: &proj,
            selected: Some((crate::core::BimElementKind::Column, first_col_id)),
            extra_selected: &[],
            hovered: None,
            active_axis: GizmoAxis::None,
            drag_preview_delta_mm: [0.0; 3],
            heading_deg: 0.0,
            show_gizmo: false,
        });
        let with_gizmo = build_rtc_direct_manip_mesh(&DirectManipGpuInput {
            project: &proj,
            selected: Some((crate::core::BimElementKind::Column, first_col_id)),
            extra_selected: &[],
            hovered: None,
            active_axis: GizmoAxis::RotZ,
            drag_preview_delta_mm: [0.0; 3],
            heading_deg: 0.0,
            show_gizmo: true,
        });
        assert!(
            with_gizmo.vertices.len() > base.vertices.len() + 400,
            "Rotate Ring + XYZ gizmo must emit 24-segment ring geometry"
        );
        assert_eq!(with_gizmo.indices.len() % 3, 0);
        assert!(with_gizmo
            .vertices
            .iter()
            .all(|v| (v.meta[0] - 37.0).abs() < 1e-4));
        assert_eq!(GizmoAxis::RotZ.label(), "Rot Z");
    }

    #[test]
    fn test_v0945_slab_audit_webgpu_mesh_and_shader() {
        let proj = BimProject::sample_bimcraft_building();
        let rep = crate::core::evaluate_slab_audit(&proj, crate::core::SlabAuditConfig::default());
        let mesh = build_rtc_slab_audit_mesh(&SlabAuditGpuInput {
            project: &proj,
            report: &rep,
            heading_deg: 15.0,
        });
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(
            mesh.vertices
                .iter()
                .all(|v| (v.meta[0] - 46.0).abs() < 1e-4),
            "All 3D slab contour & punching perimeter vertices must carry material_kind = 46.0"
        );

        let idx_45 = EARTH_WGSL
            .find("kind >= 45.5")
            .expect("EARTH_WGSL must handle kind >= 45.5");
        let idx_44 = EARTH_WGSL
            .find("kind >= 44.5")
            .expect("EARTH_WGSL must handle kind >= 44.5");
        assert!(
            idx_45 < idx_44,
            "kind >= 45.5 branch must appear before kind >= 44.5 in EARTH_WGSL::fs_main"
        );
    }

    #[test]
    fn test_v0946_architectural_edge_outlines_uniform_and_wgsl_derivatives() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(1280.0, 720.0));
        let mut cam = GlobeCamera::default();
        assert!((cam.edge_outline_strength - 0.42).abs() < 1e-5);
        assert!(!cam.sun_timelapse_playing);
        cam.set_edge_outline_strength(0.75);
        let xf = GlobeScreenTransform::from_view(rect, -6.2088, 106.8456, 17.5, &cam);
        let u = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            1.0,
            true,
        );
        let pass = u.to_site_pass_uniforms();
        assert!((pass.golden_pad[3] - 0.75).abs() < 1e-5);

        let dp_pos = EARTH_WGSL
            .find("dpdx(f_in.normal)")
            .expect("EARTH_WGSL must compute dpdx(f_in.normal) for crease outlines");
        let discard_pos = EARTH_WGSL
            .find("discard;")
            .expect("EARTH_WGSL has section-box discard");
        assert!(
            dp_pos < discard_pos,
            "dpdx/dpdy must execute in uniform control flow BEFORE section-box discard"
        );

        let legacy_json = r#"{
            "tilt_deg": 40.0,
            "heading_deg": 15.0,
            "auto_spin": false,
            "spin_deg_per_sec": 4.5,
            "angular_vel_lat": 0.0,
            "angular_vel_lon": 0.0,
            "day_night_lighting": true,
            "sun_lon_deg": 118.0
        }"#;
        let restored: GlobeCamera = serde_json::from_str(legacy_json).unwrap();
        assert!((restored.edge_outline_strength - 0.42).abs() < 1e-5);
        assert!(!restored.sun_timelapse_playing);
    }

    #[test]
    fn test_v105_update01_earth_tile_quadtree_and_lru_ancestor_fallback() {
        use crate::core::gis::{
            compute_visible_tiles, tile_bounds_lat_lon, EarthTileAtlasCache, EarthTileKey,
            RealEarthBasemapMode, EARTH_TILE_SIZE,
        };
        use crate::core::web_bridge::{
            earth_tile_poll_decoded, push_earth_tile_event_for_test, DecodedEarthTileEvent,
        };

        assert_eq!(RealEarthBasemapMode::default(), RealEarthBasemapMode::Satellite);
        assert!(RealEarthBasemapMode::Satellite.uses_live_tiles());
        assert!(!RealEarthBasemapMode::PureVectorOffline.uses_live_tiles());
        assert_eq!(
            RealEarthBasemapMode::from_token("hybrid"),
            Some(RealEarthBasemapMode::Hybrid)
        );
        assert_eq!(
            RealEarthBasemapMode::from_token("map"),
            Some(RealEarthBasemapMode::StreetMap)
        );
        assert_eq!(
            RealEarthBasemapMode::from_token("topo"),
            Some(RealEarthBasemapMode::Topographic)
        );
        assert_eq!(
            RealEarthBasemapMode::from_token("vector"),
            Some(RealEarthBasemapMode::PureVectorOffline)
        );

        let (south, north, west, east) = tile_bounds_lat_lon(4, 12, 8);
        assert!(north > south);
        assert!(east > west);

        let vis_offline = compute_visible_tiles(
            -6.2088,
            106.8456,
            16.0,
            1280.0,
            800.0,
            30.0,
            RealEarthBasemapMode::PureVectorOffline,
        );
        assert!(vis_offline.is_empty());

        let vis = compute_visible_tiles(
            -6.2088,
            106.8456,
            16.0,
            1280.0,
            800.0,
            25.0,
            RealEarthBasemapMode::Satellite,
        );
        assert!(!vis.is_empty() && vis.len() <= 42);
        assert_eq!(vis[0].z, 16);

        // LRU atlas allocation, ancestor fallback UV sub-rect & eviction protection
        let mut atlas = EarthTileAtlasCache::new(8);
        atlas.begin_frame();
        let parent = EarthTileKey {
            basemap: RealEarthBasemapMode::Satellite,
            z: 14,
            x: vis[0].x >> 2,
            y: vis[0].y >> 2,
        };
        let px = vec![128_u8; (EARTH_TILE_SIZE * EARTH_TILE_SIZE * 4) as usize];
        assert!(atlas.ingest_decoded_tile(parent, EARTH_TILE_SIZE, EARTH_TILE_SIZE, px.clone()));

        let res_fb = atlas
            .resolve_tile_with_ancestor_fallback(vis[0])
            .expect("ancestor fallback must resolve");
        assert!(res_fb.is_fallback);
        assert_eq!(res_fb.atlas_layer, 0);
        assert!((res_fb.uv_rect[2] - 0.25).abs() < 1e-5);
        assert!((res_fb.uv_rect[3] - 0.25).abs() < 1e-5);

        // Advance frame and fill cache past capacity; oldest unused slot gets evicted.
        atlas.begin_frame();
        for i in 1..10_u32 {
            let k = EarthTileKey {
                basemap: RealEarthBasemapMode::Satellite,
                z: 16,
                x: vis[0].x.saturating_add(i),
                y: vis[0].y,
            };
            assert!(atlas.ingest_decoded_tile(k, EARTH_TILE_SIZE, EARTH_TILE_SIZE, px.clone()));
        }
        assert_eq!(atlas.loaded_tile_count(), 8);
        assert!(!atlas.is_cached(&parent));
        assert_eq!(atlas.take_pending_gpu_uploads().len(), 10);

        // Verify cross-platform decoded tile bridge queue polling
        push_earth_tile_event_for_test(DecodedEarthTileEvent {
            basemap: "satellite".to_string(),
            z: 15,
            x: 100,
            y: 200,
            ok: true,
            width: EARTH_TILE_SIZE,
            height: EARTH_TILE_SIZE,
            rgba: px,
        });
        let drained = earth_tile_poll_decoded(4);
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].z, 15);
    }

    #[test]
    fn test_v105_update01_no_fake_apron_and_gpu_tile_pipeline_validation() {
        use crate::core::gis::{
            DemTerrainPreset, EarthTileKey, RealEarthBasemapMode, ResolvedEarthTile,
            TinSurfaceMesh, EARTH_TILE_SIZE,
        };

        // 1. Retiring the fake 9 km flat apron & 6x6 parcel grid yields 0 triangles on empty site
        let empty_site = build_rtc_site_scene_mesh(
            VectorEarthTheme::CityDaylight,
            (-6.2088, 106.8456),
            17.0,
            false,
            None,
            &WorldSpatialIndex::default(),
            None,
            &UrbanVectorLayerCache::default(),
            None,
        );
        assert_eq!(
            empty_site.indices.len(),
            0,
            "Empty Real Earth site must NOT emit fake flat 9km apron or 6x6 parcel pads"
        );

        // 2. Spherical & RTC ENU tile surface meshes must be finite and drape over TIN elevations
        let resolved = vec![ResolvedEarthTile {
            key: EarthTileKey {
                basemap: RealEarthBasemapMode::Satellite,
                z: 15,
                x: 26109,
                y: 16949,
            },
            atlas_layer: 0,
            uv_rect: [0.0, 0.0, 1.0, 1.0],
            is_fallback: false,
        }];
        let sphere_mesh = build_earth_tile_surface_mesh(
            &resolved,
            (-6.2088, 106.8456),
            5.0,
            false,
            None,
        );
        assert!(!sphere_mesh.indices.is_empty());
        assert!(sphere_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));

        let tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::ArchipelagoBayAndVolcano,
            900.0,
            900.0,
            32,
            32,
            1.0,
        );
        let rtc_mesh = build_earth_tile_surface_mesh(
            &resolved,
            (-6.2088, 106.8456),
            15.0,
            true,
            Some(&tin),
        );
        assert!(!rtc_mesh.indices.is_empty());
        assert!(rtc_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
        let z_span = rtc_mesh
            .vertices
            .iter()
            .map(|v| v.pos[2])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), z| (lo.min(z), hi.max(z)));
        assert!(
            (z_span.1 - z_span.0) > 1.0,
            "Site-scale Real Earth tile mesh must drape over 3D TIN terrain relief, got z span {z_span:?}"
        );

        // 3. Headless WebGPU pipeline validation for EARTH_TILE_WGSL when GPU adapter is present
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let fmt = wgpu::TextureFormat::Bgra8Unorm;
        let mut res = WebGpuEarthResources::new(&device, fmt);
        let rgba = vec![180_u8; (EARTH_TILE_SIZE * EARTH_TILE_SIZE * 4) as usize];
        res.upload_tile_layer(
            &queue,
            &crate::core::gis::PendingTileUpload {
                layer: 0,
                width: EARTH_TILE_SIZE,
                height: EARTH_TILE_SIZE,
                rgba,
            },
        );
        res.site_tiles
            .upload(&device, &queue, "test_site_tiles_v105", 1, &rtc_mesh);
        let cam = GlobeCamera::default();
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            -6.2088,
            106.8456,
            15.0,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (-6.2088, 106.8456),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.planet_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_planet_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_unclipped_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);

        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "EARTH_TILE_WGSL WebGPU pass triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v105_update02_terrarium_dem_decoding_bilinear_cache_and_tin_extract() {
        use crate::core::gis::{
            decode_terrarium_rgb, DemTileKey, EarthDemTileCache, EarthTileKey,
            RealEarthBasemapMode, DEM_GRID_RES,
        };
        use crate::core::web_bridge::{
            earth_dem_tile_poll_decoded, push_dem_tile_event_for_test, DecodedDemTileEvent,
        };

        // 1. Exact AWS Terrarium RGB decoding checks
        assert!((decode_terrarium_rgb(128, 0, 0) - 0.0).abs() < 1e-3, "Sea level = (128,0,0)");
        assert!((decode_terrarium_rgb(130, 203, 0) - 715.0).abs() < 1e-3, "Bandung ~715m");
        assert!(decode_terrarium_rgb(162, 144, 0) > 8800.0, "Everest > 8800m");
        assert!(decode_terrarium_rgb(88, 0, 0) < -10000.0, "Mariana Trench < -10000m");

        // 2. Needed tile scheduling synced to visible imagery & zoom gate
        let empty_dem =
            EarthDemTileCache::compute_needed_dem_tiles(-6.9175, 107.6191, 5.0, &[]);
        assert!(empty_dem.is_empty());
        let img_key = EarthTileKey {
            basemap: RealEarthBasemapMode::Satellite,
            z: 15,
            x: 26179,
            y: 17014,
        };
        let needed = EarthDemTileCache::compute_needed_dem_tiles(-6.9175, 107.6191, 15.0, &[img_key]);
        assert_eq!(needed.len(), 1);
        assert_eq!(needed[0].z, 14);
        assert_eq!(needed[0].x, img_key.x >> 1);
        assert_eq!(needed[0].y, img_key.y >> 1);

        // 3. Bilinear sampling, normal/slope calculation, LRU eviction & TIN extraction
        let mut cache = EarthDemTileCache::new(8);
        cache.begin_frame();
        let n = DEM_GRID_RES;
        let mut sloped = Vec::with_capacity(n * n);
        for iy in 0..n {
            for ix in 0..n {
                sloped.push(700.0 + ix as f32 * 10.0 + iy as f32 * 4.0);
            }
        }
        assert!(cache.ingest_dem_tile(needed[0], n, sloped.clone()));
        let (h, norm, slope_deg, src_z) = cache
            .sample_elevation_and_normal_enu(-6.9175, 107.6191, 14, 1.0)
            .expect("DEM sample must resolve");
        assert_eq!(src_z, 14);
        assert!(h > 700.0 && h < 1200.0);
        let n_len = (norm[0] * norm[0] + norm[1] * norm[1] + norm[2] * norm[2]).sqrt();
        assert!((n_len - 1.0).abs() < 0.02);
        assert!(slope_deg > 1.0);

        let tin = cache
            .extract_local_site_tin(-6.9175, 107.6191, 240.0, 9)
            .expect("extract_local_site_tin must succeed with cached DEM");
        assert!(tin.max_elevation > tin.min_elevation);

        // LRU eviction cap check
        cache.begin_frame();
        for i in 1..10_u32 {
            let k = DemTileKey {
                z: 14,
                x: needed[0].x + i,
                y: needed[0].y,
            };
            assert!(cache.ingest_dem_tile(k, n, sloped.clone()));
        }
        assert_eq!(cache.loaded_tile_count(), 8);

        // Web bridge DEM queue polling
        push_dem_tile_event_for_test(DecodedDemTileEvent {
            z: 12,
            x: 6544,
            y: 4253,
            ok: true,
            grid_res: n,
            elevations_m: sloped,
        });
        let drained = earth_dem_tile_poll_decoded(4);
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].z, 12);
    }

    #[test]
    fn test_v105_update02_skirted_3d_dem_tile_mesh_and_wgpu_validation() {
        use crate::core::gis::{
            DemTileKey, EarthDemTileCache, EarthTileKey, RealEarthBasemapMode, ResolvedEarthTile,
            WebMercator, DEM_GRID_RES, EARTH_TILE_SIZE,
        };

        let (lat, lon) = (-6.9175, 107.6191);
        let (tx, ty) = WebMercator::lat_lon_to_tile_coords(lon_to_lat_fix(lat, lon).0, lon, 14.0);
        let img_z15 = EarthTileKey {
            basemap: RealEarthBasemapMode::Satellite,
            z: 15,
            x: (tx.floor() as u32) << 1,
            y: (ty.floor() as u32) << 1,
        };
        let dem_key = DemTileKey {
            z: 14,
            x: tx.floor() as u32,
            y: ty.floor() as u32,
        };
        let n = DEM_GRID_RES;
        let mut elevs = Vec::with_capacity(n * n);
        for iy in 0..n {
            for ix in 0..n {
                // Strong diagonal volcanic flank (~280m relief across tile)
                elevs.push(650.0 + ix as f32 * 5.0 + iy as f32 * 4.0);
            }
        }
        let mut dem_cache = EarthDemTileCache::default();
        assert!(dem_cache.ingest_dem_tile(dem_key, n, elevs));

        let resolved = vec![ResolvedEarthTile {
            key: img_z15,
            atlas_layer: 0,
            uv_rect: [0.0, 0.0, 1.0, 1.0],
            is_fallback: false,
        }];

        // Orbital Pass 1 relief check
        let orbital_mesh = build_earth_tile_surface_mesh_with_dem(
            &resolved,
            (lat, lon),
            9.0,
            false,
            None,
            Some(&dem_cache),
        );
        assert!(!orbital_mesh.indices.is_empty());
        assert!(orbital_mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite())));

        // Site Pass 2 relief + skirt + tilted normal check
        let site_mesh = build_earth_tile_surface_mesh_with_dem(
            &resolved,
            (lat, lon),
            14.5,
            false,
            None,
            Some(&dem_cache),
        );
        let top_verts = 15 * 15; // subdiv = 14
        let skirt_verts = 4 * 15;
        assert_eq!(site_mesh.vertices.len(), top_verts + skirt_verts);
        let z_span = site_mesh.vertices[..top_verts]
            .iter()
            .map(|v| v.pos[2])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), z| (lo.min(z), hi.max(z)));
        assert!(
            (z_span.1 - z_span.0) > 20.0,
            "3D DEM site tile must show >20m relief span, got {z_span:?}"
        );
        assert!(
            site_mesh.vertices[..top_verts].iter().any(|v| v.normal[2] < 0.999),
            "Sloped 3D DEM normals must tilt away from straight-up"
        );
        let min_skirt_z = site_mesh.vertices[top_verts..]
            .iter()
            .map(|v| v.pos[2])
            .fold(f32::INFINITY, f32::min);
        assert!(
            min_skirt_z < z_span.0 - 3.5,
            "Anti-crack perimeter skirt vertices must drop below terrain surface ({min_skirt_z} vs {})",
            z_span.0
        );

        // Live headless WebGPU pipeline validation when GPU adapter exists
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        res.upload_tile_layer(
            &queue,
            &crate::core::gis::PendingTileUpload {
                layer: 0,
                width: EARTH_TILE_SIZE,
                height: EARTH_TILE_SIZE,
                rgba: vec![160_u8; (EARTH_TILE_SIZE * EARTH_TILE_SIZE * 4) as usize],
            },
        );
        res.site_tiles
            .upload(&device, &queue, "test_dem_skirt_v105_u2", 1, &site_mesh);
        let cam = GlobeCamera::default();
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            lat,
            lon,
            14.5,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (lat, lon),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_unclipped_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);
        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Skirted 3D DEM WebGPU pass triggered validation error: {val_err:?}"
        );

        fn lon_to_lat_fix(lat: f64, lon: f64) -> (f64, f64) {
            (lat, lon)
        }
    }

    #[test]
    fn test_v105_update03_osm_tile_parser_dedup_lru_debounce_and_polygon_suppress() {
        use crate::core::gis::{
            parse_overpass_tile_json, EarthOsmContextCache, OsmTileKey, OSM_TILE_ZOOM,
        };
        use crate::core::web_bridge::{
            earth_osm_tile_poll_decoded, push_osm_tile_event_for_test, DecodedOsmTileEvent,
        };

        let sample_json = r#"{
          "elements": [
            {
              "type": "way",
              "id": 1001,
              "tags": { "building": "office", "building:levels": "5", "roof:shape": "flat", "name": "Tower A" },
              "geometry": [
                { "lat": -6.9170, "lon": 107.6190 },
                { "lat": -6.9170, "lon": 107.6194 },
                { "lat": -6.9173, "lon": 107.6194 },
                { "lat": -6.9173, "lon": 107.6190 },
                { "lat": -6.9170, "lon": 107.6190 }
              ]
            },
            {
              "type": "way",
              "id": 1002,
              "tags": { "building": "house", "roof:shape": "gabled" },
              "geometry": [
                { "lat": -6.9180, "lon": 107.6200 },
                { "lat": -6.9180, "lon": 107.6202 },
                { "lat": -6.9182, "lon": 107.6202 },
                { "lat": -6.9182, "lon": 107.6200 }
              ]
            },
            {
              "type": "way",
              "id": 2001,
              "tags": { "highway": "primary", "bridge": "yes", "name": "Jl. Braga" },
              "geometry": [
                { "lat": -6.9175, "lon": 107.6185 },
                { "lat": -6.9175, "lon": 107.6205 }
              ]
            },
            {
              "type": "way",
              "id": 3001,
              "tags": { "waterway": "river", "name": "Cikapundung" },
              "geometry": [
                { "lat": -6.9165, "lon": 107.6192 },
                { "lat": -6.9185, "lon": 107.6192 }
              ]
            }
          ]
        }"#;

        let k1 = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 26179,
            y: 17014,
        };
        let k2 = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 26180,
            y: 17014,
        };
        let p1 = parse_overpass_tile_json(k1, sample_json).expect("parse tile 1");
        let p2 = parse_overpass_tile_json(k2, sample_json).expect("parse tile 2");
        assert_eq!(p1.buildings.len(), 2);
        assert_eq!(p1.roads.len(), 1);
        assert!(p1.roads[0].is_bridge);
        assert_eq!(p1.waterways.len(), 1);

        // Zoom gate + debounce check
        assert!(EarthOsmContextCache::compute_needed_osm_tiles(-6.9175, 107.6191, 13.0).is_empty());
        let needed = EarthOsmContextCache::compute_needed_osm_tiles(-6.9175, 107.6191, 16.0);
        assert!(!needed.is_empty() && needed.len() <= 4);

        let mut cache = EarthOsmContextCache::new(4);
        assert!(cache.request_missing_osm_tiles(&needed, 1.0, true).is_empty());
        assert!(cache.request_missing_osm_tiles(&needed, 1.2, false).is_empty());
        let dispatched = cache.request_missing_osm_tiles(&needed, 1.6, false);
        assert!(!dispatched.is_empty() && dispatched.len() <= 2);

        // Cross-tile deduplication by way_id
        cache.begin_frame();
        cache.ingest_osm_tile(k1, p1);
        cache.ingest_osm_tile(k2, p2);
        let (b, r, w) = cache.collect_visible_features((-6.9175, 107.6191), 1000.0);
        assert_eq!(b.len(), 2, "Duplicate buildings across tiles must dedupe");
        assert_eq!(r.len(), 1);
        assert_eq!(w.len(), 1);

        // Ray-cast building pick + parcel polygon suppression
        let hit = cache
            .pick_building_at_lat_lon(-6.91715, 107.6192)
            .expect("must pick Tower A");
        assert_eq!(hit.way_id, 1001);
        let parcel = vec![
            (-6.9168, 107.6188),
            (-6.9168, 107.6196),
            (-6.9175, 107.6196),
            (-6.9175, 107.6188),
        ];
        assert_eq!(cache.suppress_buildings_inside_polygon(&parcel), 1);
        let (b_after, _, _) = cache.collect_visible_features((-6.9175, 107.6191), 1000.0);
        assert_eq!(b_after.len(), 1);
        assert_eq!(b_after[0].way_id, 1002);

        // Bridge queue polling check
        push_osm_tile_event_for_test(DecodedOsmTileEvent {
            z: OSM_TILE_ZOOM,
            x: 26179,
            y: 17014,
            ok: true,
            json: sample_json.to_string(),
        });
        assert_eq!(earth_osm_tile_poll_decoded(2).len(), 1);
    }

    #[test]
    fn test_v105_update03_live_osm_3d_mesh_dem_seating_and_wgpu_validation() {
        use crate::core::gis::{
            parse_overpass_tile_json, DemTileKey, EarthDemTileCache, EarthOsmContextCache,
            OsmTileKey, WebMercator, DEM_GRID_RES, OSM_TILE_ZOOM,
        };

        let (lat, lon) = (-6.9175, 107.6191);
        let (tx, ty) = WebMercator::lat_lon_to_tile_coords(lat, lon, 14.0);
        let dem_key = DemTileKey {
            z: 14,
            x: tx.floor() as u32,
            y: ty.floor() as u32,
        };
        let n = DEM_GRID_RES;
        let elevs: Vec<f32> = (0..(n * n))
            .map(|i| 700.0 + (i % n) as f32 * 4.0 + (i / n) as f32 * 3.0)
            .collect();
        let mut dem_cache = EarthDemTileCache::default();
        assert!(dem_cache.ingest_dem_tile(dem_key, n, elevs));

        let osm_json = r#"{
          "elements": [
            {
              "type": "way",
              "id": 5001,
              "tags": { "building": "commercial", "height": "22", "roof:shape": "gabled" },
              "geometry": [
                { "lat": -6.9171, "lon": 107.6189 },
                { "lat": -6.9171, "lon": 107.6193 },
                { "lat": -6.9174, "lon": 107.6193 },
                { "lat": -6.9174, "lon": 107.6189 }
              ]
            },
            {
              "type": "way",
              "id": 6001,
              "tags": { "highway": "secondary" },
              "geometry": [
                { "lat": -6.9176, "lon": 107.6185 },
                { "lat": -6.9176, "lon": 107.6198 }
              ]
            },
            {
              "type": "way",
              "id": 7001,
              "tags": { "waterway": "canal" },
              "geometry": [
                { "lat": -6.9168, "lon": 107.6194 },
                { "lat": -6.9182, "lon": 107.6194 }
              ]
            }
          ]
        }"#;
        let mut osm_cache = EarthOsmContextCache::default();
        let ok = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 26179,
            y: 17014,
        };
        let payload = parse_overpass_tile_json(ok, osm_json).expect("parse osm tile");
        osm_cache.ingest_osm_tile(ok, payload);

        let mesh = build_rtc_live_osm_context_mesh(
            &osm_cache,
            (lat, lon),
            16.0,
            false,
            None,
            Some(&dem_cache),
            VectorEarthTheme::CityDaylight,
        );
        assert!(mesh.indices.len() / 3 > 16);
        assert!(mesh
            .vertices
            .iter()
            .all(|v| v.pos.iter().all(|f| f.is_finite()) && v.normal.iter().all(|f| f.is_finite())));
        assert!(
            mesh.vertices.iter().any(|v| (v.meta[0] - 2.0).abs() < 0.05 && v.pos[2] > 18.0),
            "Live OSM building must extrude above 18m"
        );
        assert!(mesh.vertices.iter().any(|v| (v.meta[0] - 3.0).abs() < 0.05), "Roads must emit geometry");
        assert!(mesh.vertices.iter().any(|v| (v.meta[0] - 4.5).abs() < 0.05), "Waterways must emit geometry");

        // Headless WebGPU Pass 1.5 (shadow) + Pass 2 (site) validation
        fn poll_fut<F: std::future::Future>(fut: F) -> F::Output {
            let mut fut = std::pin::pin!(fut);
            let waker = std::task::Waker::noop();
            let mut cx = std::task::Context::from_waker(&waker);
            loop {
                if let std::task::Poll::Ready(out) = fut.as_mut().poll(&mut cx) {
                    return out;
                }
                std::thread::yield_now();
            }
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let Ok(adapter) = poll_fut(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        })) else {
            return;
        };
        let Ok((device, queue)) =
            poll_fut(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let val_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut res = WebGpuEarthResources::new(&device, wgpu::TextureFormat::Bgra8Unorm);
        res.live_osm
            .upload(&device, &queue, "test_live_osm_v105_u3", 1, &mesh);
        let cam = GlobeCamera::default();
        let xf = GlobeScreenTransform::from_view(
            Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(64.0, 64.0)),
            lat,
            lon,
            16.0,
            &cam,
        );
        let uniforms = RtcCameraUniforms::from_globe_xform(
            &xf,
            VectorEarthTheme::CityDaylight,
            &cam,
            (lat, lon),
            0.5,
            true,
        );
        queue.write_buffer(
            &res.site_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_pass_uniforms()),
        );
        queue.write_buffer(
            &res.site_unclipped_uniform_buf,
            0,
            struct_as_u8_slice(&uniforms.to_site_unclipped_pass_uniforms()),
        );
        res.ensure_targets(&device, 64, 64);
        let mut encoder = device.create_command_encoder(&Default::default());
        res.render_offscreen_passes(&mut encoder, true);
        queue.submit([encoder.finish()]);
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let val_err = poll_fut(val_scope.pop());
        assert!(
            val_err.is_none(),
            "Live OSM WebGPU shadow+site pass triggered validation error: {val_err:?}"
        );
    }

    #[test]
    fn test_v105_update04_site_parcel_geometry_setback_grading_and_ifcx() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_parcel_ifcx_node,
            grade_tin_to_site_parcel, DemTerrainPreset, TinSurfaceMesh, NS_EG_SITE_PARCEL,
        };

        let center = (-6.2088, 106.8456);
        let mut parcel =
            build_rectangular_site_parcel("Jakarta Lot A", center, 40.0, 30.0, 15.0, 3.0)
                .expect("rectangular parcel should build");

        assert!((parcel.area_m2 - 1200.0).abs() < 25.0, "area={}", parcel.area_m2);
        assert!(
            (parcel.perimeter_m - 140.0).abs() < 3.0,
            "perim={}",
            parcel.perimeter_m
        );
        assert_eq!(parcel.polygon_lat_lon.len(), 4);
        assert_eq!(parcel.buildable_polygon_lat_lon.len(), 4);

        let buildable_area =
            crate::core::gis::SlippyMapState::geodetic_polygon_area_m2(&parcel.buildable_polygon_lat_lon);
        assert!(
            buildable_area > 600.0 && buildable_area < parcel.area_m2,
            "buildable setback area {buildable_area} should shrink inside {}",
            parcel.area_m2
        );

        let mut tin = TinSurfaceMesh::generate_from_dem_preset(
            DemTerrainPreset::VolcanicFoothillsRidge,
            160.0,
            160.0,
            25,
            25,
            1.0,
        );
        let rev_before = tin.revision;
        let report = grade_tin_to_site_parcel(&mut tin, &parcel, None, 12.0)
            .expect("grading report should be produced");
        assert!(report.graded_vertex_count > 0);
        assert!(tin.revision > rev_before);
        assert!(
            report.cut_volume_m3 > 0.0 || report.fill_volume_m3 > 0.0,
            "sloped terrain should produce cut/fill volume"
        );
        let (center_z, center_slope) = tin.sample_elevation_and_slope(0.0, 0.0);
        assert!(
            (center_z - report.pad_elevation_m).abs() < 0.75,
            "pad center z {center_z} should match target {}",
            report.pad_elevation_m
        );
        assert!(center_slope < 6.0, "graded pad should be flat, got {center_slope}°");

        parcel.grading_report = Some(report);
        let ifcx_node = build_site_parcel_ifcx_node(&parcel);
        let attrs = &ifcx_node["attributes"][NS_EG_SITE_PARCEL];
        assert_eq!(attrs["name"].as_str(), Some("Jakarta Lot A"));
        assert_eq!(attrs["boundaryLatLon"].as_array().unwrap().len(), 4);
        assert_eq!(attrs["buildableLatLon"].as_array().unwrap().len(), 4);
        assert!(attrs["grading"]["pad_elevation_m"].is_number());
    }

    #[test]
    fn test_v105_update04_parcel_clears_only_overlapping_osm_and_preserves_neighbors() {
        use crate::core::gis::{
            build_rectangular_site_parcel, parse_overpass_tile_json, EarthOsmContextCache,
            OsmTileKey, OSM_TILE_ZOOM,
        };

        let center = (-6.2088, 106.8456);
        let mut cache = EarthOsmContextCache::default();
        let key = OsmTileKey {
            z: OSM_TILE_ZOOM,
            x: 26109,
            y: 16955,
        };
        let json = r#"{
            "elements": [
                {
                    "type": "way", "id": 1001,
                    "tags": {"building": "yes", "name": "Existing Inside"},
                    "geometry": [
                        {"lat": -6.20885, "lon": 106.84555},
                        {"lat": -6.20885, "lon": 106.84565},
                        {"lat": -6.20875, "lon": 106.84565},
                        {"lat": -6.20875, "lon": 106.84555},
                        {"lat": -6.20885, "lon": 106.84555}
                    ]
                },
                {
                    "type": "way", "id": 1002,
                    "tags": {"building": "office", "name": "Neighbor Tower"},
                    "geometry": [
                        {"lat": -6.20885, "lon": 106.84620},
                        {"lat": -6.20885, "lon": 106.84640},
                        {"lat": -6.20865, "lon": 106.84640},
                        {"lat": -6.20865, "lon": 106.84620},
                        {"lat": -6.20885, "lon": 106.84620}
                    ]
                }
            ]
        }"#;
        let payload = parse_overpass_tile_json(key, json).expect("valid overpass fixture");
        cache.ingest_osm_tile(key, payload);
        assert_eq!(cache.total_buildings_cached(), 2);

        let parcel = build_rectangular_site_parcel("Lot", center, 40.0, 40.0, 0.0, 2.0)
            .expect("parcel built");
        let rev0 = cache.revision();
        let cleared = cache.suppress_buildings_inside_polygon_returning_ids(&parcel.polygon_lat_lon);
        assert_eq!(cleared, vec![1001]);
        assert!(cache.suppressed_way_ids.contains(&1001));
        assert!(!cache.suppressed_way_ids.contains(&1002));
        assert!(cache.revision() > rev0);

        let (visible, _, _) = cache.collect_visible_features(center, 500.0);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].way_id, 1002);

        let rev1 = cache.revision();
        let restored = cache.restore_suppressed_way_ids(&cleared);
        assert_eq!(restored, 1);
        assert!(cache.revision() > rev1);
        let (visible_after, _, _) = cache.collect_visible_features(center, 500.0);
        assert_eq!(visible_after.len(), 2);
    }

    #[test]
    fn test_v105_update05_smooth_camera_north_tilt_and_nice_scale_bar() {
        use crate::core::gis::{nice_metric_scale_bar, PlanetaryWorldState, SlippyMapState};

        let mut world = PlanetaryWorldState::default();
        let mut map = SlippyMapState::default();
        map.zoom_level = 16.0;

        // Shortest-arc North reset from 350° should rotate forward through 0° (not backward across 180°)
        world.camera.heading_deg = 350.0;
        world.camera.reset_north_smooth();
        assert_eq!(world.camera.target_heading_deg, Some(0.0));
        let mut moved = false;
        for _ in 0..80 {
            let needs = world.step_camera_transitions(0.016, &mut map);
            if needs {
                moved = true;
            }
            if world.camera.heading_deg != 350.0 {
                assert!(
                    world.camera.heading_deg >= 350.0 || world.camera.heading_deg <= 0.2,
                    "expected shortest arc near 350..360/0, got {}",
                    world.camera.heading_deg
                );
            }
        }
        assert!(moved);
        assert!(world.camera.heading_deg.abs() < 0.2);
        assert_eq!(world.camera.target_heading_deg, None);

        // Smooth nadir toggle: 38° -> 0°, then 0° -> 38°
        world.camera.tilt_deg = 38.0;
        world.camera.toggle_nadir_tilt_smooth();
        assert_eq!(world.camera.target_tilt_deg, Some(0.0));
        for _ in 0..80 {
            let _ = world.step_camera_transitions(0.016, &mut map);
        }
        assert!(world.camera.tilt_deg < 0.2);

        world.camera.toggle_nadir_tilt_smooth();
        assert_eq!(world.camera.target_tilt_deg, Some(38.0));
        for _ in 0..80 {
            let _ = world.step_camera_transitions(0.016, &mut map);
        }
        assert!((world.camera.tilt_deg - 38.0).abs() < 0.2);

        // Nice metric scale bar values (1 / 2 / 5 * 10^n)
        let (m1, px1, lbl1) = nice_metric_scale_bar(0.5, 110.0);
        assert_eq!(m1, 50.0);
        assert!((px1 - 100.0).abs() < 1e-3);
        assert_eq!(lbl1, "50 m");

        let (m2, px2, lbl2) = nice_metric_scale_bar(25.0, 100.0);
        assert_eq!(m2, 2000.0);
        assert!((px2 - 80.0).abs() < 1e-3);
        assert_eq!(lbl2, "2 km");

        let (m3, px3, lbl3) = nice_metric_scale_bar(1200.0, 120.0);
        assert_eq!(m3, 100_000.0);
        assert!(px3 <= 120.0 && px3 >= 40.0);
        assert_eq!(lbl3, "100 km");
    }

    #[test]
    fn test_v105_update07_sni1726_auto_coupling_and_real_dem_elevation() {
        use crate::core::{
            compute_site_environmental_coupling_with_elevation, evaluate_sni1726_site_spectrum,
            gis::PlanetaryWorldState,
        };

        let world = PlanetaryWorldState::default();
        // Jakarta (Indonesian subduction arc -> high Ss, low elevation -> SE / SD)
        let jkt = compute_site_environmental_coupling_with_elevation(
            -6.2088,
            106.8456,
            Some(8.0),
            Some("Jakarta Lot"),
            &world,
        );
        assert!((jkt.elevation_m - 8.0).abs() < 1e-3);
        assert!(jkt.site_label.contains("Jakarta Lot"));
        let jkt_spec = evaluate_sni1726_site_spectrum(&jkt);
        assert!(jkt_spec.sds_g >= 0.50, "Jakarta Sds expected high, got {}", jkt_spec.sds_g);
        assert_eq!(jkt_spec.sdc, "D");
        assert!(jkt_spec.fa >= 0.8 && jkt_spec.fv >= 1.4);

        // Bandung highland override (elev 780 m -> SC)
        let bdg = compute_site_environmental_coupling_with_elevation(
            -6.9175,
            107.6191,
            Some(780.0),
            Some("Bandung Ridge"),
            &world,
        );
        let bdg_spec = evaluate_sni1726_site_spectrum(&bdg);
        assert_eq!(bdg_spec.site_class_code, "SC");
        assert!((bdg.elevation_m - 780.0).abs() < 1e-3);
    }

    #[test]
    fn test_v105_update07_parcel_setback_snap_guardrail_and_site_fitted_bim_frame() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project,
            check_point_against_parcel_enu, snap_enu_to_parcel_buildable,
        };

        let parcel =
            build_rectangular_site_parcel("Lot B", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel built");

        // Center is inside both parcel and GSB buildable envelope
        let c_chk = check_point_against_parcel_enu([0.0, 0.0], &parcel);
        assert!(c_chk.inside_parcel);
        assert!(c_chk.inside_buildable);
        assert!(c_chk.clearance_to_boundary_m > 8.0);

        // Point 1.0 m from lot edge (inside parcel, violates 3.0 m GSB setback)
        let edge_chk = check_point_against_parcel_enu([11.0, 0.0], &parcel);
        assert!(edge_chk.inside_parcel);
        assert!(!edge_chk.inside_buildable);
        assert!(edge_chk.clearance_to_boundary_m < 1.5);

        // Snap near buildable corner (9.0, 6.0)
        let snapped = snap_enu_to_parcel_buildable([9.4, 6.3], &parcel, 1.2)
            .expect("should snap to buildable corner");
        assert!((snapped[0] - 9.0).abs() < 0.35 && (snapped[1] - 6.0).abs() < 0.35);

        // Site-fitted 3-story RC frame places EVERY column strictly inside buildable GSB
        let bim = build_site_fitted_bim_project(&parcel, 3, 6.0, 3.6);
        assert_eq!(bim.levels.len(), 4);
        assert!(!bim.columns.is_empty());
        assert!(!bim.runs.is_empty());
        assert_eq!(bim.slabs.len(), 3);
        for col in &bim.columns {
            let chk = check_point_against_parcel_enu([col.pos.0 * 0.001, col.pos.1 * 0.001], &parcel);
            assert!(
                chk.inside_buildable,
                "Column {} at ({:.2}m, {:.2}m) escaped parcel GSB",
                col.name,
                col.pos.0 * 0.001,
                col.pos.1 * 0.001
            );
        }
        // Verify frame compiles cleanly into a valid FEM StructuralModel
        let world = crate::core::gis::PlanetaryWorldState::default();
        let coupling = crate::core::compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(10.0),
            Some(&parcel.name),
            &world,
        );
        let (fem, _, load_sum) = bim.to_structural_model_with_site_loads_and_ssi(&coupling, None);
        assert!(!fem.elements.is_empty());
        assert!(load_sum.total_gravity_kn > 0.0);
    }

    #[test]
    fn test_v105_update08_prerequisites_and_end_to_end_structural_audit_trace() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project, PlanetaryWorldState,
        };
        use crate::core::{
            check_analysis_prerequisites, compute_site_environmental_coupling_with_elevation,
            run_end_to_end_structural_audit, BimProject, StructuralDesignOverrides,
        };

        // 1. Blank project reports incomplete prerequisites cleanly
        let empty = BimProject::empty();
        let empty_pre = check_analysis_prerequisites(&empty, false);
        assert_eq!(empty_pre.len(), 5);
        assert!(empty_pre.iter().any(|p| !p.ready));

        // 2. Site-fitted 3-story RC frame runs full end-to-end audit + trace
        let parcel =
            build_rectangular_site_parcel("Lot Audit", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let bim = build_site_fitted_bim_project(&parcel, 3, 6.0, 3.6);
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );
        let rep = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides::default(),
        );
        assert!(rep.all_prerequisites_met);
        assert!(rep.solver_converged, "solver error: {:?}", rep.solver_error);
        assert!(rep.calc_trace.len() >= 6);
        assert!(!rep.top_critical_members.is_empty());
        assert!(rep.max_displacement_mm.is_finite() && rep.max_displacement_mm >= 0.0);
        assert!(rep.max_dcr.is_finite() && rep.max_dcr > 0.0);
    }

    #[test]
    fn test_v105_update08_editable_loads_r_factor_and_cracked_modifiers_sensitivity() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project, PlanetaryWorldState,
        };
        use crate::core::{
            compute_site_environmental_coupling_with_elevation, run_end_to_end_structural_audit,
            StructuralDesignOverrides,
        };

        let parcel =
            build_rectangular_site_parcel("Lot Sens", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let bim = build_site_fitted_bim_project(&parcel, 3, 6.0, 3.6);
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            parcel.anchor_lat_lon.0,
            parcel.anchor_lat_lon.1,
            Some(12.0),
            Some(&parcel.name),
            &world,
        );

        let base_rep = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides::default(),
        );
        assert!(base_rep.solver_converged);

        // Higher live load increases gravity weight W
        let hi_ll = StructuralDesignOverrides {
            floor_ll_kpa: 6.0,
            ..Default::default()
        };
        let ll_rep = run_end_to_end_structural_audit(&bim, &site, true, None, &hi_ll);
        assert!(ll_rep.total_gravity_kn > base_rep.total_gravity_kn * 1.25);

        // Lower R factor (8.0 -> 3.0) increases seismic base shear V
        let low_r = StructuralDesignOverrides {
            seismic_r_factor: 3.0,
            ..Default::default()
        };
        let r_rep = run_end_to_end_structural_audit(&bim, &site, true, None, &low_r);
        assert!(r_rep.seismic_base_shear_kn > base_rep.seismic_base_shear_kn * 2.0);

        // Beam end-pin release softens lateral stiffness -> larger displacement
        let pinned = StructuralDesignOverrides {
            beam_end_pin_release: true,
            ..Default::default()
        };
        let pin_rep = run_end_to_end_structural_audit(&bim, &site, true, None, &pinned);
        assert!(pin_rep.solver_converged);
        assert!(
            pin_rep.max_displacement_mm > base_rep.max_displacement_mm,
            "expected pinned beams to increase displacement: base={}, pin={}",
            base_rep.max_displacement_mm,
            pin_rep.max_displacement_mm
        );
    }

    #[test]
    fn test_v105_update09_ded_s200_to_s205_site_context_north_arrow_neighbors_zero_raster() {
        use crate::core::gis::{build_rectangular_site_parcel, build_site_fitted_bim_project};
        use crate::core::{build_all_ded_sheets, DedNeighborFootprint, DedPlanConfig, DedSiteContext};

        let parcel =
            build_rectangular_site_parcel("Lot S200", (-6.2088, 106.8456), 24.0, 18.0, 0.0, 3.0)
                .expect("parcel");
        let bim = build_site_fitted_bim_project(&parcel, 3, 6.0, 3.6);
        let site_ctx = DedSiteContext {
            site_label: "Lot S200".to_string(),
            origin_lat_lon: (-6.2088, 106.8456),
            pad_elevation_m: 14.5,
            true_north_deg: 0.0,
            parcel_enu_m: parcel.local_enu_m.clone(),
            buildable_enu_m: vec![[-9.0, -6.0], [9.0, -6.0], [9.0, 6.0], [-9.0, 6.0]],
            parcel_area_m2: parcel.area_m2,
            neighbor_footprints: vec![
                DedNeighborFootprint {
                    name: "Neighbor East".to_string(),
                    polygon_enu_m: vec![[15.0, -6.0], [23.0, -6.0], [23.0, 6.0], [15.0, 6.0]],
                    height_m: 18.0,
                },
                DedNeighborFootprint {
                    name: "Neighbor North".to_string(),
                    polygon_enu_m: vec![[-6.0, 12.0], [6.0, 12.0], [6.0, 20.0], [-6.0, 20.0]],
                    height_m: 12.0,
                },
            ],
            sds_g: 0.85,
            sd1_g: 0.42,
            sdc: "D".to_string(),
            site_class: "SD".to_string(),
            audit_verdict: Some("PASS • Max DCR 64.2%".to_string()),
        };

        let mut cfg = DedPlanConfig::default();
        cfg.site_context = Some(site_ctx.clone());
        let (sheets, _) = build_all_ded_sheets(&bim, &cfg, None);
        assert_eq!(sheets.len(), 6);

        for sh in &sheets {
            assert!(
                !sh.svg_content.contains("<image") && !sh.svg_content.contains("data:image/"),
                "Sheet {} must stay 0% pure-vector raster-free",
                sh.sheet_code
            );
            assert!(
                sh.svg_content.contains("-6.20880") && sh.svg_content.contains("106.84560"),
                "Sheet {} missing stamped WGS84 site coordinates",
                sh.sheet_code
            );
            assert!(sh.svg_content.contains("SDC D"));
        }

        let s200 = &sheets[0];
        assert!(s200.svg_content.contains("Neighbor East"));
        assert!(s200.svg_content.contains("2 OSM NEIGHBORS"));
        assert!(s200.svg_content.contains("#047857")); // ISO 128 property boundary
        assert!(s200.svg_content.contains("#d97706")); // GSB setback ring
        assert!(s200.svg_content.contains(">N</text>")); // True North arrow

        // Changing coordinates changes SHA-256 provenance seal deterministically
        let mut cfg2 = cfg.clone();
        cfg2.site_context.as_mut().unwrap().origin_lat_lon = (-7.2575, 112.7521);
        let (sheets2, _) = build_all_ded_sheets(&bim, &cfg2, None);
        assert_ne!(sheets[0].sha256_seal, sheets2[0].sha256_seal);
    }

    #[test]
    fn test_v106_update02_earth_tile_cache_bridge_and_clear() {
        use crate::core::gis::{DemTileKey, EarthTileKey, OsmTileKey, RealEarthBasemapMode, parse_overpass_tile_json};
        use crate::core::web_bridge::{
            earth_tile_cache_stats, set_earth_tile_cache_stats_for_test, EarthTileCacheStats,
        };
        use crate::views::universal_canvas::UniversalCanvasState;

        set_earth_tile_cache_stats_for_test(EarthTileCacheStats {
            supported: true,
            imagery_tiles: 12,
            dem_tiles: 4,
            osm_tiles: 3,
            total_bytes: 2 * 1024 * 1024,
            cache_hits: 9,
            network_fetches: 10,
        });
        let st = earth_tile_cache_stats();
        assert_eq!(st.total_tiles(), 19);
        assert!((st.formatted_size_mb() - 2.0).abs() < 1e-6);

        let mut canvas = UniversalCanvasState::default();
        let img_key = EarthTileKey {
            basemap: RealEarthBasemapMode::Satellite,
            z: 15,
            x: 1,
            y: 1,
        };
        let rgba = vec![128_u8; 256 * 256 * 4];
        assert!(canvas.earth_tile_atlas.ingest_decoded_tile(img_key, 256, 256, rgba));
        canvas
            .earth_dem_cache
            .ingest_dem_tile(DemTileKey { z: 14, x: 1, y: 1 }, 33, vec![12.0; 33 * 33]);
        let osm_key = OsmTileKey { z: 15, x: 1, y: 1 };
        let payload = parse_overpass_tile_json(
            osm_key,
            r#"{"elements":[{"type":"way","id":77,"tags":{"building":"yes","name":"CacheTest"},"geometry":[{"lat":-6.2089,"lon":106.8455},{"lat":-6.2089,"lon":106.8457},{"lat":-6.2087,"lon":106.8457},{"lat":-6.2087,"lon":106.8455},{"lat":-6.2089,"lon":106.8455}]}]}"#,
        )
        .expect("osm payload");
        canvas.earth_osm_cache.ingest_osm_tile(osm_key, payload);

        let (img_c, dem_c, osm_c) = canvas.clear_all_earth_tile_caches();
        assert_eq!((img_c, dem_c, osm_c), (1, 1, 1));
        assert_eq!(canvas.earth_tile_atlas.loaded_tile_count(), 0);
        assert_eq!(canvas.earth_dem_cache.loaded_tile_count(), 0);
        assert_eq!(canvas.earth_osm_cache.loaded_tile_count(), 0);
        assert_eq!(earth_tile_cache_stats().total_tiles(), 0);

        let earth_js = include_str!("../../../js/earth_tiles_bridge.js");
        assert!(earth_js.contains("eigengraph-earth-cache-v1"));
        assert!(earth_js.contains("getCacheStatsJson"));
        assert!(earth_js.contains("clearPersistentCache"));
    }

    #[test]
    fn test_v106_update02_direct_osm_building_pick_and_redevelop() {
        use crate::core::gis::{parse_overpass_tile_json, OsmTileKey};
        use crate::core::gis::map_widget::VectorEarthTheme;
        use crate::views::universal_canvas::UniversalCanvasState;
        use crate::views::webgpu_earth::osm_mesh::build_rtc_live_osm_context_mesh;

        let mut canvas = UniversalCanvasState::default();
        canvas.world_map.zoom_level = 17.5;
        let osm_key = OsmTileKey { z: 15, x: 26109, y: 16948 };
        let sample = r#"{
            "elements": [
                {
                    "type": "way",
                    "id": 9001,
                    "tags": {"building": "commercial", "name": "Menara Test", "building:levels": "6"},
                    "geometry": [
                        {"lat": -6.20895, "lon": 106.84545},
                        {"lat": -6.20895, "lon": 106.84575},
                        {"lat": -6.20865, "lon": 106.84575},
                        {"lat": -6.20865, "lon": 106.84545},
                        {"lat": -6.20895, "lon": 106.84545}
                    ]
                }
            ]
        }"#;
        let payload = parse_overpass_tile_json(osm_key, sample).expect("parse overpass");
        canvas.earth_osm_cache.ingest_osm_tile(osm_key, payload);
        let rev_before = canvas.earth_osm_cache.revision();

        let hit = canvas
            .earth_osm_cache
            .select_building_at_lat_lon(-6.20880, 106.84560)
            .expect("should pick OSM building");
        assert_eq!(hit.way_id, 9001);
        assert_eq!(canvas.earth_osm_cache.selected_way_id, Some(9001));
        assert!(canvas.earth_osm_cache.revision() > rev_before);

        // Selected building must highlight in electric cyan in WebGPU mesh
        let mesh = build_rtc_live_osm_context_mesh(
            &canvas.earth_osm_cache,
            (-6.20880, 106.84560),
            17.5,
            false,
            None,
            None,
            VectorEarthTheme::CityDaylight,
        );
        assert!(mesh
            .vertices
            .iter()
            .any(|v| (v.color[0] - 0.18).abs() < 1e-3 && (v.color[1] - 0.72).abs() < 1e-3));

        // 1-click redevelop suppresses only that building & clears selection
        let msg = canvas
            .redevelop_selected_osm_building(3.0)
            .expect("redevelop parcel");
        assert!(msg.contains("Menara Test") || canvas.active_site_parcel.is_some());
        assert!(canvas.active_site_parcel.is_some());
        assert_eq!(canvas.earth_osm_cache.selected_way_id, None);
        assert!(canvas.earth_osm_cache.suppressed_way_ids.contains(&9001));
        assert!(canvas.earth_osm_cache.building_by_way_id(9001).is_none());

        // Restore brings it back cleanly
        let restored = canvas.earth_osm_cache.restore_all_suppressed();
        assert_eq!(restored, 1);
        assert!(canvas.earth_osm_cache.building_by_way_id(9001).is_some());
    }

    #[test]
    fn test_v106_update03_live_dem_contours_slope_hazard_and_cut_fill_profile() {
        use crate::core::gis::{
            build_rectangular_site_parcel, compute_parcel_profile_transect,
            evaluate_live_slope_hazard_grid, extract_live_dem_contours, grade_tin_to_site_parcel,
            sample_terrain_elevation_profile, DemTileKey, EarthDemTileCache, TinPoint,
            TinSurfaceMesh,
        };
        use crate::core::gis::map_widget::WebMercator;

        let origin = (-6.9175, 107.6191);
        let (tx, ty) = WebMercator::lat_lon_to_tile_coords(origin.0, origin.1, 14.0);
        let mut dem = EarthDemTileCache::default();
        let grid_res = 33usize;
        let mut elevs = Vec::with_capacity(grid_res * grid_res);
        for _iy in 0..grid_res {
            for ix in 0..grid_res {
                // Smooth linear hill rising 0 -> 60 m across the tile
                let z = (ix as f32 / (grid_res - 1) as f32) * 60.0;
                elevs.push(z);
            }
        }
        dem.ingest_dem_tile(
            DemTileKey {
                z: 14,
                x: tx.floor() as u32,
                y: ty.floor() as u32,
            },
            grid_res,
            elevs,
        );

        let cset = extract_live_dem_contours(origin, 260.0, 21, 2.0, Some(&dem), None);
        assert!(!cset.segments.is_empty(), "expected contour segments on sloped DEM");
        assert!(cset.segments.iter().any(|s| s.is_major));
        for s in &cset.segments {
            assert!(s.elev_m >= cset.min_elev_m - 1e-3 && s.elev_m <= cset.max_elev_m + 1e-3);
        }

        let slope_rep = evaluate_live_slope_hazard_grid(origin, 260.0, 14, Some(&dem), None);
        assert_eq!(slope_rep.cells.len(), 14 * 14);
        let pct_sum = slope_rep.pct_flat + slope_rep.pct_moderate + slope_rep.pct_steep;
        assert!((pct_sum - 100.0).abs() < 0.5, "pct_sum={pct_sum}");
        assert!(slope_rep.max_slope_deg > 0.1);

        // Create a sloped local TIN and grade a flat parcel pad for cut/fill profile integration
        let parcel =
            build_rectangular_site_parcel("Hill Lot", origin, 40.0, 30.0, 0.0, 3.0).expect("parcel");
        let mut tin = TinSurfaceMesh::generate_from_dem_preset(
            crate::core::gis::DemTerrainPreset::CoastalAlluvialBasin,
            240.0,
            240.0,
            13,
            13,
            1.0,
        );
        for p in &mut tin.points {
            p.z = 20.0 + p.x * 0.15;
        }
        tin.min_elevation = 2.0;
        tin.max_elevation = 38.0;
        let _ = grade_tin_to_site_parcel(&mut tin, &parcel, Some(20.0), 8.0).expect("grade");

        let (lbl, s_ll, e_ll) = compute_parcel_profile_transect(origin, Some(&parcel), 160.0);
        let prof = sample_terrain_elevation_profile(
            &lbl,
            s_ll,
            e_ll,
            49,
            Some(&dem),
            Some(&tin),
            Some(&parcel),
        );
        assert_eq!(prof.samples.len(), 49);
        assert!(prof.samples.iter().any(|s| s.inside_parcel));
        assert!(prof.cut_area_m2 + prof.fill_area_m2 > 0.0);
        let _ = TinPoint {
            id: 1,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    }

    #[test]
    fn test_v106_update04_rotated_irregular_parcel_framing_rc_dual_steel_and_basement() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project_with_config,
            build_site_parcel_from_lat_lon, check_point_against_parcel_enu, SlippyMapState,
            SiteFrameConfig, SiteFrameSystem,
        };

        let origin = (-6.2088, 106.8456);

        // 1. Rotated 30° lot: frame rotates to match OBB and every column stays inside GSB
        let rot_parcel =
            build_rectangular_site_parcel("Skewed Lot", origin, 28.0, 20.0, 30.0, 3.0)
                .expect("rotated parcel");
        let cfg_rot = SiteFrameConfig {
            stories: 4,
            basement_levels: 0,
            bay_span_m: 6.0,
            story_height_m: 3.6,
            system: SiteFrameSystem::RcMomentFrame,
            align_to_parcel_edge: true,
            auto_size_sections: true,
        };
        let (rot_bim, rot_rep) = build_site_fitted_bim_project_with_config(&rot_parcel, &cfg_rot);
        assert!(
            (rot_rep.orientation_deg - 30.0).abs() < 2.0,
            "expected ~30 deg rotation, got {}",
            rot_rep.orientation_deg
        );
        assert!(!rot_bim.columns.is_empty());
        for col in &rot_bim.columns {
            let chk = check_point_against_parcel_enu(
                [col.pos.0 * 0.001, col.pos.1 * 0.001],
                &rot_parcel,
            );
            assert!(chk.inside_buildable, "column {:?} fell outside GSB", col.pos);
            assert!((col.rotation_deg - rot_rep.orientation_deg).abs() < 1e-3);
        }

        // 2. Concave L-shaped lot: cutout quadrant excluded from framing
        let l_enu = [
            [-16.0, -16.0],
            [16.0, -16.0],
            [16.0, 0.0],
            [0.0, 0.0],
            [0.0, 16.0],
            [-16.0, 16.0],
        ];
        let l_ll: Vec<(f64, f64)> = l_enu
            .iter()
            .map(|&[e, n]| SlippyMapState::world_mm_to_lat_lon(origin, [e * 1000.0, n * 1000.0]))
            .collect();
        let l_parcel = build_site_parcel_from_lat_lon("L-Lot", &l_ll, 2.0, None).expect("L parcel");
        let cfg_dual = SiteFrameConfig {
            stories: 5,
            basement_levels: 0,
            bay_span_m: 6.0,
            story_height_m: 3.6,
            system: SiteFrameSystem::DualShearWallCore,
            align_to_parcel_edge: false,
            auto_size_sections: true,
        };
        let (l_bim, l_rep) = build_site_fitted_bim_project_with_config(&l_parcel, &cfg_dual);
        assert!(l_rep.is_irregular_footprint);
        assert!(l_rep.shear_wall_count > 0);
        assert!(l_bim
            .walls
            .iter()
            .all(|w| w.is_structural && w.top_level_id.is_some()));
        for col in &l_bim.columns {
            let chk = check_point_against_parcel_enu(
                [col.pos.0 * 0.001, col.pos.1 * 0.001],
                &l_parcel,
            );
            assert!(chk.inside_buildable, "L-lot column {:?} outside GSB", col.pos);
        }

        // 3. Steel WF + Basement 1B retaining walls
        let cfg_steel = SiteFrameConfig {
            stories: 4,
            basement_levels: 1,
            bay_span_m: 7.0,
            story_height_m: 3.8,
            system: SiteFrameSystem::SteelWfFrame,
            align_to_parcel_edge: true,
            auto_size_sections: true,
        };
        let (st_bim, st_rep) = build_site_fitted_bim_project_with_config(&rot_parcel, &cfg_steel);
        assert_eq!(st_rep.basement_levels, 1);
        assert!(st_bim.columns.iter().all(|c| c.is_wf_profile));
        assert!(st_bim.runs.iter().all(|r| r.is_wf_profile));
        assert!(st_bim.levels.iter().any(|l| l.elevation_mm < 0.0));
        assert!(!st_bim.walls.is_empty()); // perimeter basement retaining walls
    }

    #[test]
    fn test_v106_update05_9step_audit_override_forwarding_and_auto_size_to_pass() {
        use crate::core::gis::{
            build_rectangular_site_parcel, build_site_fitted_bim_project, PlanetaryWorldState,
        };
        use crate::core::{
            auto_size_bim_to_pass, compute_site_environmental_coupling_with_elevation,
            run_end_to_end_structural_audit, StructuralDesignOverrides,
        };

        let origin = (-6.2088, 106.8456);
        let parcel = build_rectangular_site_parcel("Audit Lot", origin, 24.0, 18.0, 0.0, 3.0)
            .expect("parcel");
        let mut bim = build_site_fitted_bim_project(&parcel, 4, 6.0, 3.6);
        let world = PlanetaryWorldState::default();
        let site = compute_site_environmental_coupling_with_elevation(
            origin.0, origin.1, Some(15.0), None, &world,
        );

        let ov_cat2 = StructuralDesignOverrides {
            fc_mpa: 35.0,
            seismic_ie_factor: 1.0,
            floor_ll_kpa: 3.5,
            ..Default::default()
        };
        let ov_cat4 = StructuralDesignOverrides {
            seismic_ie_factor: 1.5,
            ..ov_cat2.clone()
        };
        let rep2 = run_end_to_end_structural_audit(&bim, &site, true, None, &ov_cat2);
        let rep4 = run_end_to_end_structural_audit(&bim, &site, true, None, &ov_cat4);
        assert_eq!(rep2.calc_trace.len(), 11);
        assert_eq!(rep4.calc_trace.len(), 11);
        assert!(rep2.fundamental_period_t1_s > 0.0);
        assert!(rep2.total_cost_idr > 0.0);
        assert!(rep2.total_carbon_kgco2e > 0.0);
        // Forwarding Ie=1.5 -> Risk Cat IV tightens allowable drift limit from 0.020 to 0.010
        assert!(rep4.calc_trace[4].limit_value.contains("0.0100"));
        assert!(rep2.calc_trace[4].limit_value.contains("0.0200"));

        // Intentionally undersize columns & footings to force Auto-Size to PASS loop
        for c in &mut bim.columns {
            c.width_mm = 200.0;
            c.depth_mm = 200.0;
        }
        for f in &mut bim.footings {
            f.width_mm = 700.0;
            f.length_mm = 700.0;
            f.thickness_mm = 280.0;
        }
        let heavy_ov = StructuralDesignOverrides {
            floor_ll_kpa: 6.0,
            seismic_r_factor: 3.0,
            ..Default::default()
        };
        let as_rep = auto_size_bim_to_pass(&mut bim, &site, true, None, &heavy_ov, 4);
        assert!(as_rep.iterations >= 1);
        assert!(as_rep.after_max_dcr <= as_rep.before_max_dcr);
        assert!(as_rep.columns_upsized > 0 || as_rep.footings_upsized > 0);
    }

    #[test]
    fn test_v106_update06_ortho_2d_bim_picking_dcr_dims_and_pure_vector_svg() {
        use crate::views::universal_canvas::{
            pick_bim_element_in_ortho_2d, render_ortho_2d_sheet_svg, CanvasEntity, CanvasShapeKind,
            Ortho2DViewMode, UniversalCanvasState,
        };

        let bim = BimProject::sample_bimcraft_building();
        let mut uc = UniversalCanvasState::default();
        uc.set_ortho_2d_view(Ortho2DViewMode::FloorPlan, &bim);
        assert!(uc.ortho_2d.show_member_tags);
        assert!(uc.ortho_2d.show_auto_dimensions);

        // 1. Direct BIM picking on Floor Plan (first column)
        let col = &bim.columns[0];
        let hit_plan = pick_bim_element_in_ortho_2d(&bim, &uc.ortho_2d, [col.pos.0, col.pos.1], 200.0, None);
        assert_eq!(hit_plan, Some((BimElementKind::Column, col.id)));

        // 2. SectionMark cut sync
        uc.entities.push(CanvasEntity {
            id: 901,
            pillar_badge: "DED".to_string(),
            pillar_name: "Drafting".to_string(),
            kind: CanvasShapeKind::SectionMark {
                start_mm: [0.0, 4200.0],
                end_mm: [12000.0, 4200.0],
                label: "A-A".to_string(),
            },
            color_rgb: [37, 99, 235],
            stroke_width: 2.0,
            layer_id: String::new(),
        });
        let off = uc.sync_section_cut_from_last_section_mark();
        assert_eq!(uc.ortho_2d.mode, Ortho2DViewMode::SectionX);
        assert!((off.unwrap_or(0.0) - 4200.0).abs() < 1e-6);

        // 3. Pure-vector A3 SVG export (Floor Plan + Section X, zero raster `<image>`)
        uc.ortho_2d.show_dcr_colors = true;
        uc.set_ortho_2d_view(Ortho2DViewMode::FloorPlan, &bim);
        let svg_plan = render_ortho_2d_sheet_svg(&bim, &uc.ortho_2d, &[], None, &uc.entities);
        assert!(svg_plan.contains("viewBox=\"0 0 1600 1131\""));
        assert!(!svg_plan.contains("<image"));
        assert!(svg_plan.contains("0% RASTER ARCHIVAL SHEET"));
        assert!(svg_plan.contains("TOTAL "));

        uc.set_ortho_2d_view(Ortho2DViewMode::SectionX, &bim);
        let svg_sec = render_ortho_2d_sheet_svg(&bim, &uc.ortho_2d, &[], None, &uc.entities);
        assert!(svg_sec.contains("SECTION X-X"));
        assert!(!svg_sec.contains("<image"));
    }

    #[test]
    fn test_v106_update07_audit_and_earthwork_csv_json_exports() {
        use crate::core::gis::build_rectangular_site_parcel;
        use crate::core::site_analysis_flow::{
            export_audit_report_csv, export_audit_report_json, export_parcel_earthwork_csv,
            export_parcel_earthwork_json, run_end_to_end_structural_audit,
            StructuralDesignOverrides,
        };

        let bim = BimProject::sample_bimcraft_building();
        let site = crate::core::SiteEnvironmentalCoupling::default();
        let rep = run_end_to_end_structural_audit(
            &bim,
            &site,
            true,
            None,
            &StructuralDesignOverrides::default(),
        );
        let parcel = build_rectangular_site_parcel(
            "Test, \"Lot\"",
            (-6.2088, 106.8456),
            20.0,
            15.0,
            0.0,
            2.5,
        )
        .expect("valid parcel");

        let audit_csv = export_audit_report_csv(&rep);
        assert!(audit_csv.starts_with("RecordType,IndexOrId,TitleOrName"));
        assert!(audit_csv.contains("TRACE,1,"));
        assert!(audit_csv.contains("TRACE,11,"));

        let audit_json = export_audit_report_json(&rep, Some(&parcel));
        let parsed_a: serde_json::Value =
            serde_json::from_str(&audit_json).expect("audit json must parse");
        assert_eq!(parsed_a["schema"], "eigengraph.site_audit.v1");
        assert_eq!(parsed_a["report"]["calc_trace"].as_array().unwrap().len(), 11);

        let ew_csv = export_parcel_earthwork_csv(&parcel);
        assert!(ew_csv.starts_with("RecordType,NameOrIndex,LatDeg,LonDeg"));
        assert!(ew_csv.contains("\"Test, \"\"Lot\"\"\""));
        assert!(ew_csv.contains("VERTEX,0,"));

        let ew_json = export_parcel_earthwork_json(&parcel);
        let parsed_e: serde_json::Value =
            serde_json::from_str(&ew_json).expect("earthwork json must parse");
        assert_eq!(parsed_e["schema"], "eigengraph.earthwork.v1");
    }
