#!/usr/bin/env python3
"""Generate bilingual (English + Indonesian) SFT datasets for EigenThink (Qwen 3.5 4B).

Covers all 46 registered deterministic GeoBIM / IFCX / FEM / EigenGate / EigenFlow / Eigen-Fusion tools
matching `src/core/agent_tools.rs` and `parse_webllm_geobim_tool_calls()` in `src/core/web_bridge.rs`.
"""

from __future__ import annotations

import argparse
import json
import os
import random
from pathlib import Path
from typing import Any

REGISTERED_TOOLS: tuple[str, ...] = (
    "inspect_model",
    "run_structural_audit",
    "run_solar_ottv",
    "run_daylight_analysis",
    "run_mep_systems",
    "run_clash_detection",
    "run_urban_utilities",
    "evaluate_road_intersections",
    "promote_city_building_to_bim",
    "create_building",
    "design_detailed_building",
    "run_autonomous_engineering_pipeline",
    "draw_bim_element",
    "modify_bim_element",
    "transform_building",
    "batch_bim_commands",
    "run_what_if_branch",
    "resize_column",
    "resize_beam",
    "add_story",
    "auto_repair_model",
    "set_section_box",
    "fly_to_location",
    "set_visibility_graphics",
    "manage_cad_layers",
    "run_eigengate_n2_sensitivity",
    "run_eigenflow_cascade",
    "run_eigen_fusion_loop",
    "query_ifcx_graph",
    "manage_ifcx_stack",
    "manage_ifcx_variants",
    "run_parametric_sweep",
    "query_force_diagrams",
    "manage_3d_measurements",
    "query_story_drift_irregularity",
    "manage_loads_and_grids",
    "control_camera_and_sun",
    "control_real_earth",
    "manage_site_parcel_and_frame",
    "control_ortho_2d_view",
    "run_site_code_audit",
    "export_site_deliverables",
    "run_pareto_value_engineering",
    "manage_ifcx_collab_and_bcf",
    "run_site_drainage_analysis",
    "manage_site_boreholes_and_viewcube",
)

SYSTEM_PROMPT = (
    "You are EigenThink (Qwen 3.5 4B), EigenGraph's on-device WebGPU civil & structural "
    "engineering AI (100% IFCX-first OpenBIM + 6-DOF FEM + EigenGate/EigenFlow + Planetary Earth). "
    "Reply clearly in the user's language (English or Indonesian). "
    "Never guess structural forces, DCR/ARI numbers, or coordinates. To invoke deterministic "
    "Rust GeoBIM/IFCX solvers, emit:\n"
    '<tool_call>{"name":"TOOL_NAME","arguments":{}}</tool_call>\n'
    "Keep tool names & JSON arguments strictly in English schema. Registered tools: "
    + ", ".join(REGISTERED_TOOLS)
    + "."
)


def make_tool_call_text(name: str, arguments: dict[str, Any]) -> str:
    payload = json.dumps({"name": name, "arguments": arguments}, separators=(",", ":"))
    return f"<tool_call>{payload}</tool_call>"


def tool_scenario_templates(rng: random.Random) -> list[dict[str, Any]]:
    """Returns canonical bilingual scenarios across all 46 tools plus no-tool Q&A."""
    col_id = rng.choice([1, 2, 3, 4])
    col_dim = rng.choice([450, 500, 550, 600])
    beam_id = rng.choice([1, 2, 5, 8])
    beam_w = rng.choice([250, 300, 350])
    beam_d = rng.choice([500, 600, 700])
    story_h = rng.choice([3200, 3500, 3800, 4000])
    city_lat, city_lon, city_name = rng.choice(
        [
            (-6.2088, 106.8456, "Jakarta"),
            (-6.9175, 107.6191, "Bandung"),
            (-7.2575, 112.7521, "Surabaya"),
            (35.6762, 139.6503, "Tokyo"),
            (37.7749, -122.4194, "San Francisco"),
        ]
    )
    sweep_param = rng.choice(
        ["column_scale", "beam_scale", "damage_lambda", "slab_thickness"]
    )
    ifcx_expr = rng.choice(
        ["class:IfcColumn", "storey:L1 class:IfcBeam", "has:eigengraph"]
    )

    scenarios: list[dict[str, Any]] = [
        {
            "user": "Inspect the active BIM model and list column/beam geometry.",
            "tool": "inspect_model",
            "args": {"include_elements": True},
            "obs": {"ok": True, "summary": "8 columns, 12 beams, 2 levels, Seismic Ss=0.85g"},
            "final": "The active BIM model has 8 columns and 12 beams across 2 levels under seismic Ss=0.85g.",
        },
        {
            "user": "Cek kondisi model gedung sekarang, ada berapa kolom dan balok?",
            "tool": "inspect_model",
            "args": {"include_elements": True},
            "obs": {"ok": True, "summary": "8 columns, 12 beams, 2 levels"},
            "final": "Model BIM aktif memiliki 8 kolom dan 12 balok pada 2 lantai.",
        },
        {
            "user": "Run a full structural audit (FEM + EigenGate redundancy).",
            "tool": "run_structural_audit",
            "args": {},
            "obs": {"ok": True, "max_dcr": 0.78, "min_eigengate_ari": 0.64, "critical_members": 0},
            "final": "Structural audit complete: max DCR = 0.78, minimum EigenGate ARI = 0.64, 0 critical members.",
        },
        {
            "user": "Tolong audit kekuatan struktur dan cek rasio DCR serta EigenGate.",
            "tool": "run_structural_audit",
            "args": {},
            "obs": {"ok": True, "max_dcr": 0.94, "min_eigengate_ari": 0.41, "critical_members": 1},
            "final": "Hasil audit struktur: DCR maksimum 0.94, EigenGate minimum 0.41, terdapat 1 elemen kritis.",
        },
        {
            "user": "Check solar OTTV facade heat gain with low-E glazing and louver shading at 40% WWR.",
            "tool": "run_solar_ottv",
            "args": {"glazing": "low_e", "shading": "louvers", "wwr_pct": 40, "hour_local": 14},
            "obs": {"ok": True, "ottv_w_m2": 31.4, "compliant_sni_6389": True},
            "final": "Solar OTTV is 31.4 W/m^2 with low-E glazing and louvers at 40% WWR (passes SNI 6389 <= 35 W/m^2).",
        },
        {
            "user": "Run indoor daylight autonomy analysis for an office floor with VLT 0.65.",
            "tool": "run_daylight_analysis",
            "args": {"palette": "minimalist", "typology": "office", "vlt": 0.65},
            "obs": {"ok": True, "sda_pct": 68.2, "ase_pct": 6.4, "leed_credits": 2},
            "final": "Daylight analysis yields sDA = 68.2%, ASE = 6.4%, earning 2 LEED v4.1 EQ credits.",
        },
        {
            "user": "Hitung kebutuhan sistem MEP gedung untuk kantor VRF dan proteksi kebakaran light hazard.",
            "tool": "run_mep_systems",
            "args": {"hvac_preset": "vrf", "fire_hazard": "light", "occupant_density_m2": 10},
            "obs": {"ok": True, "cooling_tr": 42.5, "feeder_a": 250, "sprinkler_lpm": 480},
            "final": "Evaluasi MEP selesai: beban pendinginan VRF 42.5 TR, feeder utama 250 A, debit sprinkler 480 L/menit.",
        },
        {
            "user": "Run 3D clash detection between structure and MEP with 50mm tolerance and auto-resolve plenum.",
            "tool": "run_clash_detection",
            "args": {"clearance_mm": 50, "auto_resolve": True},
            "obs": {"ok": True, "hard_clashes": 0, "resolved_drops": 3},
            "final": "Clash detection resolved 3 plenum interferences automatically; 0 hard clashes remain.",
        },
        {
            "user": "Analyze subsurface urban utilities for 120 mm/hr storm rainfall.",
            "tool": "run_urban_utilities",
            "args": {"rainfall_mm_hr": 120, "water_capacity_lps": 250, "sewer_capacity_lps": 800, "substation_mva": 25},
            "obs": {"ok": True, "water_ok": True, "sewer_utilization_pct": 74.0},
            "final": "Urban utilities simulation complete at 120 mm/hr rainfall: water supply adequate, trunk sewer utilization 74.0%.",
        },
        {
            "user": "Evaluate road intersections and convert eligible 3+ leg junctions to roundabouts.",
            "tool": "evaluate_road_intersections",
            "args": {"prefer_roundabouts": True, "snap_radius_m": 8.5},
            "obs": {"ok": True, "intersections": 4, "avg_los": "B"},
            "final": "Evaluated 4 intersections with roundabout upgrades enabled; average HCM Level of Service is B.",
        },
        {
            "user": "Promote the main city parcel building into an editable 3D BIM model.",
            "tool": "promote_city_building_to_bim",
            "args": {},
            "obs": {"ok": True, "promoted_elements": 64},
            "final": "Promoted the target city parcel into an editable 6-DOF BIM project with 64 elements.",
        },
        {
            "user": f"Resize column #{col_id} to {col_dim}x{col_dim} mm.",
            "tool": "resize_column",
            "args": {"column_id": col_id, "width_mm": col_dim, "depth_mm": col_dim},
            "obs": {"ok": True, "column_id": col_id, "width_mm": col_dim, "depth_mm": col_dim},
            "final": f"Column #{col_id} resized to {col_dim} x {col_dim} mm.",
        },
        {
            "user": f"Ubah dimensi balok ID {beam_id} menjadi {beam_w}x{beam_d} mm.",
            "tool": "resize_beam",
            "args": {"run_id": beam_id, "width_mm": beam_w, "depth_mm": beam_d},
            "obs": {"ok": True, "run_id": beam_id, "width_mm": beam_w, "depth_mm": beam_d},
            "final": f"Balok #{beam_id} berhasil diubah menjadi {beam_w} x {beam_d} mm.",
        },
        {
            "user": f"Tambahkan 1 lantai baru dengan tinggi {story_h} mm.",
            "tool": "add_story",
            "args": {"height_mm": story_h},
            "obs": {"ok": True, "new_story_height_mm": story_h},
            "final": f"Berhasil menambahkan 1 lantai baru dengan tinggi {story_h} mm.",
        },
        {
            "user": "Auto-repair weak structural members using EigenGate closed-loop hardening.",
            "tool": "auto_repair_model",
            "args": {},
            "obs": {"ok": True, "upgraded_members": 2, "new_min_ari": 0.72},
            "final": "EigenGate auto-repair upgraded 2 weak members; minimum ARI improved to 0.72.",
        },
        {
            "user": "Fit the 3D section box tightly around the building.",
            "tool": "set_section_box",
            "args": {"mode": "fit"},
            "obs": {"ok": True, "section_box_mode": "fit"},
            "final": "3D Section Box fitted tightly to the active building bounds.",
        },
        {
            "user": f"Fly the 3D Earth globe camera to {city_name}.",
            "tool": "fly_to_location",
            "args": {"lat": city_lat, "lon": city_lon, "zoom": 15.5},
            "obs": {"ok": True, "lat": city_lat, "lon": city_lon, "zoom": 15.5},
            "final": f"Flew the 3D Earth viewport to {city_name} ({city_lat:.4f}, {city_lon:.4f}).",
        },
        {
            "user": "Isolate structural columns in Visibility/Graphics.",
            "tool": "set_visibility_graphics",
            "args": {"mode": "isolate", "category": "columns"},
            "obs": {"ok": True, "isolated": "columns"},
            "final": "Isolated structural columns in Visibility/Graphics.",
        },
        {
            "user": "Apply the ISO 13567 CAD layer preset and enable ByLayer colors.",
            "tool": "manage_cad_layers",
            "args": {"mode": "apply_preset", "preset": "iso13567"},
            "obs": {"ok": True, "preset": "iso13567", "layers_added": 4},
            "final": "Applied the ISO 13567 drafting layer preset.",
        },
        {
            "user": "Jalankan analisis sensitivitas EigenGate N-2 dan cari rekomendasi perkuatan terbaik.",
            "tool": "run_eigengate_n2_sensitivity",
            "args": {"open_studio": True},
            "obs": {"ok": True, "top_retrofit": "SectionUpgrade25Pct", "delta_ari_per_ton": 0.145},
            "final": "Analisis EigenGate N-2 selesai. Rekomendasi terbaik: perkuatan penampang +25% (0.145 delta-ARI/ton).",
        },
        {
            "user": "Simulate progressive collapse cascade with EigenFlow and visualize waves in 3D.",
            "tool": "run_eigenflow_cascade",
            "args": {"lambda": 0.0, "show_3d": True},
            "obs": {"ok": True, "waves": 2, "verdict": "Arrested", "ufc_dif": 1.48},
            "final": "EigenFlow progressive collapse simulation finished: 2 redistribution waves, UFC DIF = 1.48, verdict = Arrested.",
        },
        {
            "user": f"Run an IFCXQL query for `{ifcx_expr}`.",
            "tool": "query_ifcx_graph",
            "args": {"expression": ifcx_expr, "limit": 50},
            "obs": {"ok": True, "hits": 8, "provenance_sha256_prefix": "a4c91f02e81b73d0"},
            "final": f"IFCXQL `{ifcx_expr}` returned 8 matched nodes (provenance `a4c91f02e81b73d0`).",
        },
        {
            "user": "Inspect the current IFCX multi-layer stage stack.",
            "tool": "manage_ifcx_stack",
            "args": {"action": "inspect"},
            "obs": {"ok": True, "layers": 3, "active_layers": 3},
            "final": "The IFCX stage stack currently holds 3 active non-destructive layers.",
        },
        {
            "user": "Generate a controlled 5-option IFCX design variant suite for comparison.",
            "tool": "manage_ifcx_variants",
            "args": {"action": "generate_suite"},
            "obs": {"ok": True, "variants_count": 5},
            "final": "Generated a 5-option IFCX Variant Set with EigenGate, Cascade, cost, and carbon metrics.",
        },
        {
            "user": f"Run a 5-step parametric experiment sweep on `{sweep_param}`.",
            "tool": "run_parametric_sweep",
            "args": {
                "parameter": sweep_param,
                "start_value": 0.8 if "scale" in sweep_param else 0.0,
                "end_value": 1.4 if "scale" in sweep_param else 0.8,
                "steps": 5,
                "apply_top_retrofit": False,
            },
            "obs": {"ok": True, "parameter": sweep_param, "steps": 5},
            "final": f"Completed 5-step parametric sweep across `{sweep_param}`.",
        },
        {
            "user": "Buatkan gedung kantor beton 3 lantai ukuran 3x2 bentang 6 meter lengkap dengan dinding dan atap.",
            "tool": "create_building",
            "args": {
                "typology": "office",
                "bays_x": 3,
                "bays_y": 2,
                "span_x_m": 6.0,
                "span_y_m": 6.0,
                "stories": 3,
                "include_walls": True,
                "include_openings": True,
            },
            "obs": {"ok": True, "stories": 3, "gfa_m2": 648.0, "columns": 36, "walls": 12},
            "final": "Gedung kantor beton 3 lantai (3x2 bentang @ 6 m, GFA 648 m^2, 36 kolom, 12 dinding, serta pintu & jendela) berhasil dibuat.",
        },
        {
            "user": "Draw a structural wall from (0, 0) to (6, 0) meters at 200mm thickness.",
            "tool": "draw_bim_element",
            "args": {
                "kind": "wall",
                "start_m": [0.0, 0.0],
                "end_m": [6.0, 0.0],
                "thickness_mm": 200,
                "is_structural": True,
            },
            "obs": {"ok": True, "element_id": 42, "kind": "wall"},
            "final": "Drew structural wall #42 from (0, 0) to (6, 0) m with 200 mm compound wall thickness.",
        },
        {
            "user": "Geser elemen dinding nomor 42 sejauh 2 meter ke arah timur (+X).",
            "tool": "modify_bim_element",
            "args": {"action": "move", "element_id": 42, "dx_m": 2.0, "dy_m": 0.0},
            "obs": {"ok": True, "action": "move", "message": "Moved Wall #42 by (2000, 0) mm"},
            "final": "Dinding #42 berhasil digeser +2.0 m sepanjang sumbu timur (+X) dan topologi ruangan diperbarui.",
        },
        {
            "user": "Tambahkan 2 lantai baru di atas gedung ini dan simpan sebagai delta renovasi IFCX.",
            "tool": "transform_building",
            "args": {
                "operation": "add_stories",
                "count": 2,
                "story_height_mm": 3500,
                "capture_renovation_delta": True,
            },
            "obs": {"ok": True, "operation": "add_stories", "levels": 6},
            "final": "Dua lantai baru (tinggi 3.5 m/lantai) telah ditambahkan dengan kolom, balok, pelat, dan dinding keliling beserta layer delta IFCX.",
        },
        {
            "user": "Jalankan alur fusion lengkap EigenGraph, EigenGate, EigenFlow dengan auto-retrofit sampai aman lalu simpan delta IFCX.",
            "tool": "run_eigen_fusion_loop",
            "args": {"auto_retrofit": True, "max_iterations": 2, "capture_ifcx_delta": True},
            "obs": {
                "ok": True,
                "initial_gate_decision": "ESCALATE",
                "final_gate_decision": "PASS",
                "converged": True,
                "compute_savings_pct": 88.2,
                "total_retrofit_steps": 1,
            },
            "final": "Eigen-Fusion konvergen (ESCALATE -> PASS): 1 langkah auto-retrofit diterapkan, penghematan komputasi EigenGate 88.2%, dan layer UserDelta .ifcx tersimpan.",
        },
        {
            "user": "Desainkan rumah 2 lantai bentuk L lengkap dengan pembagian kamar, pintu dalam, jendela, balkon, kanopi teras, dan tulangan 3D.",
            "tool": "design_detailed_building",
            "args": {
                "typology": "residential",
                "plan_shape": "l_shape",
                "stories": 2,
                "roof_slope_deg": 14,
                "windows_per_bay": 2,
                "include_interior_rooms": True,
                "include_balcony_canopy": True,
                "include_rebar_3d": True,
            },
            "obs": {"ok": True, "plan_shape": "l_shape", "rooms": 6, "rebar_weight_kg": 4120.5},
            "final": "Rumah 2 lantai bentuk L (6 ruangan berlabel, partisi & pintu interior, kanopi carport + balkon atas, serta tulangan 3D SNI 2847 4.12 ton) selesai dibuat.",
        },
        {
            "user": "Desain ruko 4 lantai tahan gempa di Surabaya lengkap dengan verifikasi Eigen-Fusion dan dossier S-119.",
            "tool": "run_autonomous_engineering_pipeline",
            "args": {
                "prompt": "Desain ruko 4 lantai tahan gempa di Surabaya",
                "location_query": "Surabaya",
                "typology": "commercial",
                "stories": 4,
                "auto_converge_fusion": True,
                "generate_dossier": True,
            },
            "obs": {
                "ok": True,
                "resolved_site": "Surabaya, Indonesia",
                "fusion_converged": True,
                "compute_savings_pct": 85.0,
            },
            "final": "Pipeline otonom 4 tahap selesai untuk ruko 4 lantai LOD 400 di Surabaya: koordinat & bahaya seismik terpasang, struktur terverifikasi Eigen-Fusion (penghematan 85%), dan Sheet S-119 bersegel SHA-256 siap diekspor.",
        },
        {
            "user": "Build a custom structural wall and audit the updated model in one atomic batch.",
            "tool": "batch_bim_commands",
            "args": {
                "label": "Custom shear bay + audit",
                "atomic": True,
                "operations": [
                    {
                        "tool": "draw_bim_element",
                        "arguments": {"kind": "wall", "start_m": [0, 0], "end_m": [6, 0], "thickness_mm": 200, "is_structural": True},
                    },
                    {"tool": "run_structural_audit", "arguments": {}},
                ],
            },
            "obs": {"ok": True, "operations_executed": 2, "atomic": True},
            "final": "Atomic BIM batch completed cleanly in one undoable transaction: added the 6m structural wall and verified 6-DOF FEM + EigenGate stability.",
        },
        {
            "user": "Uji coba perbesar kolom #1 jadi 550x550mm di branch sementara dulu, commit jika DCR & EigenGate aman.",
            "tool": "run_what_if_branch",
            "args": {
                "label": "Test Column #1 550x550mm",
                "commit_if_improved": True,
                "operations": [
                    {"tool": "resize_column", "arguments": {"column_id": 1, "width_mm": 550, "depth_mm": 550}}
                ],
            },
            "obs": {"ok": True, "committed": True, "improved_or_safe": True, "delta_max_dcr": -0.06},
            "final": "Simulasi branch sandbox lulus guard kinematik dengan penurunan DCR sebesar 6%, sehingga perubahan kolom #1 ke 550x550 mm otomatis di-commit ke model utama.",
        },
        {
            "user": "Show 3D BMD diagrams for load combo 1.2D+1.6L and export Sheet S-121.",
            "tool": "query_force_diagrams",
            "args": {
                "combination": "1.2d+1.6l",
                "diagram_kind": "bmd",
                "export_sheet_s121": True,
            },
            "obs": {
                "ok": True,
                "combination": "LC2: 1.2D+1.6L",
                "peak_moment_knm": 142.8,
                "peak_shear_kn": 86.4,
                "total_vertical_reaction_kn": 940.0,
            },
            "final": "3D BMD overlay enabled for 1.2D+1.6L (peak |M|=142.8 kNm, |V|=86.4 kN, ΣRy=940 kN) and Archival Sheet S-121 SVG export queued.",
        },
        {
            "user": "Tampilkan diagram SFD kombinasi gempa 1.2D+1.0E+1.0L di 3D dan cek gaya geser puncaknya.",
            "tool": "query_force_diagrams",
            "args": {
                "combination": "1.2d+1.0e+1.0l",
                "diagram_kind": "sfd",
                "export_sheet_s121": False,
            },
            "obs": {
                "ok": True,
                "combination": "LC4: 1.2D+1.0E+1.0L",
                "peak_moment_knm": 188.4,
                "peak_shear_kn": 124.5,
                "total_base_shear_kn": 212.0,
            },
            "final": "Diagram SFD 3D aktif untuk kombinasi 1.2D+1.0E+1.0L dengan gaya geser maksimum 124.5 kN dan base shear total 212.0 kN.",
        },
        {
            "user": "Pin a 3D polygon area measurement across [0,0,3.5], [6,0,3.5], [6,8,3.5], [0,8,3.5] and export to IFCX.",
            "tool": "manage_3d_measurements",
            "args": {
                "action": "pin_polygon_area",
                "points_enu_m": [[0, 0, 3.5], [6, 0, 3.5], [6, 8, 3.5], [0, 8, 3.5]],
                "note": "Slab Bay A1-B2",
            },
            "obs": {"ok": True, "area_m2": 48.0, "perimeter_m": 28.0},
            "final": "Pinned 3D polygon area 'Slab Bay A1-B2' measuring 48.0 m² (perimeter 28.0 m) in WebGPU 3D space.",
        },
        {
            "user": "Ukur tinggi bersih vertikal kolom lantai dasar dari elevasi 0m ke 3.5m lalu ekspor pin pengukuran ke IFCX.",
            "tool": "manage_3d_measurements",
            "args": {
                "action": "pin_clear_height",
                "points_enu_m": [[1.0, 1.0, 0.0], [1.0, 1.0, 3.5]],
                "note": "Clear Height L1",
            },
            "obs": {"ok": True, "clear_height_m": 3.5},
            "final": "Pin pengukuran tinggi bersih 'Clear Height L1' sebesar 3.50 m telah ditambahkan ke kanvas 3D.",
        },
        {
            "user": "Audit SNI 1726 story drift, torsional irregularity, P-Delta, and SNI 2847 slab punching shear for Risk Category III, and export Sheet S-122.",
            "tool": "query_story_drift_irregularity",
            "args": {
                "risk_category": "cat3",
                "cd_factor": 5.5,
                "include_slab_audit": True,
                "slab_metric": "punching",
                "export_sheet_s122": True,
            },
            "obs": {
                "ok": True,
                "max_drift_ratio_pct": 0.84,
                "allowable_drift_ratio_pct": 1.50,
                "max_torsional_ratio": 1.14,
                "max_pdelta_theta": 0.032,
                "overall_pass": True,
                "slab_audit": {
                    "max_deflection_mm": 7.8,
                    "max_crack_width_mm": 0.14,
                    "max_punching_dcr": 0.68,
                    "governing_status": "PASS",
                },
            },
            "final": "Risk Cat III story drift passes at 0.84% (limit 1.50%, torsion ratio 1.14, P-Delta θ=0.032) and slab punching shear passes at b0 DCR=0.68; Sheet S-122 SVG export queued.",
        },
        {
            "user": "Cek simpangan antar tingkat SNI 1726, ketidakberaturan torsi, lendutan pelat, dan tinjau retak lentur pelat di 3D.",
            "tool": "query_story_drift_irregularity",
            "args": {
                "risk_category": "cat2",
                "include_slab_audit": True,
                "slab_metric": "crack",
                "deflection_limit": 360,
            },
            "obs": {
                "ok": True,
                "max_drift_ratio_pct": 0.72,
                "allowable_drift_ratio_pct": 2.00,
                "overall_pass": True,
                "slab_audit": {
                    "max_deflection_mm": 6.2,
                    "max_crack_width_mm": 0.16,
                    "governing_status": "PASS",
                },
            },
            "final": "Simpangan antar tingkat memenuhi batas SNI 1726 (0.72% < 2.00%) dengan kontur lebar retak pelat 3D maksimum 0.16 mm (PASS).",
        },
        {
            "user": "Add structural grid axis 4 at X=12m and turn on the 3D datum overlay.",
            "tool": "manage_loads_and_grids",
            "args": {
                "action": "add_grid_x",
                "coord_m": 12.0,
                "grid_label": "4",
            },
            "obs": {"ok": True, "grid_count": 7},
            "final": "Added parametric structural Grid '4' along X = 12.0 m and enabled the 3D datum grid/level overlay.",
        },
        {
            "user": "Tambahkan bresing diagonal X di bay dasar dan buat pin tinjauan BCF kritis untuk sambungan balok-kolom.",
            "tool": "manage_loads_and_grids",
            "args": {
                "action": "add_review_pin",
                "title": "Beam-Column Joint Check",
                "severity": "critical",
                "pos_m": [6.0, 0.0, 3.5],
                "note": "Verify joint shear stirrups per SNI 2847",
            },
            "obs": {"ok": True, "severity": "critical", "pos_enu_m": [6.0, 0.0, 3.5]},
            "final": "Pin koordinasi 3D BCF kritis 'Beam-Column Joint Check' telah ditempatkan pada koordinat (6.0, 0.0, 3.5) m.",
        },
        {
            "user": "Switch WebGPU lighting to golden dusk, set architectural edge outlines to 60%, and start a 06:00-18:30 sun timelapse.",
            "tool": "control_camera_and_sun",
            "args": {
                "sun_preset": "dusk",
                "edge_outline_strength": 0.6,
                "glazing_reflectivity": 1.35,
                "timelapse": True,
                "timelapse_speed": 1.5,
            },
            "obs": {"ok": True, "edge_outline_strength": 0.6, "timelapse_playing": True},
            "final": "Switched lighting to golden dusk with 60% WGSL architectural edge outlines, 1.35x PBR glazing reflectivity, and started the 06:00-18:30 sun timelapse.",
        },
        {
            "user": "Simpan sudut kamera 3D saat ini dengan nama 'Tampak Fasad' dan jalankan tur flythrough kamera.",
            "tool": "control_camera_and_sun",
            "args": {
                "camera_action": "save",
                "preset_name": "Tampak Fasad",
            },
            "obs": {"ok": True, "camera_action": "save", "preset_name": "Tampak Fasad"},
            "final": "Preset kamera 3D 'Tampak Fasad' berhasil disimpan untuk tur flythrough arsitektural.",
        },
        # Direct conceptual Q&A (no tool invocation)
        {
            "user": "Apa perbedaan EigenGate dan EigenFlow di EigenGraph?",
            "tool": None,
            "args": None,
            "obs": None,
            "final": (
                "EigenGate adalah gatekeeper redundansi linear berbasis leverage kekakuan (N-1 dan Woodbury N-2) "
                "dengan guard SVD untuk mendeteksi mekanisme instabilitas sebelum analisis non-linear. "
                "EigenFlow melanjutkan ke tahap non-linear dengan simulasi kaskade redistribusi beban bertahap "
                "(N-1 -> N-k) dan Dynamic Increase Factor (UFC 4-023-03)."
            ),
        },
        {
            "user": "Why does EigenGraph use IFCX instead of legacy STEP IFC2x3?",
            "tool": None,
            "args": None,
            "obs": None,
            "final": (
                "IFCX (buildingSMART IFC 5 JSON ECS) natively supports non-destructive USD-style multi-layer "
                "composition, sparse deltas, variant sets, and deterministic graph queries (IFCXQL) directly "
                "inside WebAssembly without heavy STEP parsing overhead."
            ),
        },
        {
            "tool": "control_real_earth",
            "user": "Switch Real Earth to hybrid basemap with live DEM contours and slope hazard overlay.",
            "args": {"basemap": "hybrid", "contours_enabled": True, "contour_interval_m": 2.0, "slope_hazard_enabled": True},
            "obs": {"ok": True, "basemap": "hybrid", "contours_enabled": True, "slope_hazard_enabled": True},
            "final": "Updated Real Earth to hybrid basemap with 2.0 m DEM contours and SNI 8460 slope hazard overlay.",
        },
        {
            "tool": "manage_site_parcel_and_frame",
            "user": "Buat parsel 24x18m dan rancang struktur dual core 5 lantai dengan 1 basement.",
            "args": {"name": "Main Lot", "width_m": 24.0, "depth_m": 18.0, "setback_m": 3.0, "stories": 5, "basement_levels": 1, "system": "dual"},
            "obs": {"ok": True, "area_m2": 432.0, "frame": {"system": "Dual Core", "column_count": 20}},
            "final": "Parsel 24x18 m (432 m²) dibuat dan rangka Dual Core 5 lantai + 1 basement telah disintesis.",
        },
        {
            "tool": "control_ortho_2d_view",
            "user": "Open 2D Floor Plan with DCR coloring, automatic dimensions, and export A3 SVG.",
            "args": {"mode": "plan", "level_idx": 0, "show_dcr_colors": True, "show_auto_dimensions": True, "export_svg": True},
            "obs": {"ok": True, "mode": "plan", "show_dcr_colors": True, "export_svg": True},
            "final": "Opened 2D Floor Plan with live DCR coloring, exterior dimensions, and exported pure-vector A3 SVG.",
        },
        {
            "tool": "run_site_code_audit",
            "user": "Jalankan audit 9 langkah SNI, auto-size sampai PASS, dan ekspor Sheet S-123.",
            "args": {"auto_size_to_pass": True, "open_calc_trace": True, "export_sheet_s123": True},
            "obs": {"ok": True, "overall_passed": True, "max_dcr": 0.78, "calc_trace_count": 9},
            "final": "Audit 9 langkah selesai PASS (Max DCR 78%) dan Sheet S-123 A3 SVG telah diantrekan.",
        },
        {
            "tool": "export_site_deliverables",
            "user": "Export the site-to-code audit report as RFC-4180 CSV.",
            "args": {"kind": "audit_csv"},
            "obs": {"ok": True, "kind": "audit_csv"},
            "final": "Queued site-to-code audit trace CSV export.",
        },
        {
            "user": "Run Pareto value engineering under Eurocode 2023 and apply the recommended option.",
            "tool": "run_pareto_value_engineering",
            "args": {"design_code": "eurocode", "apply_variant": "recommended", "open_calc_trace": True},
            "obs": {"ok": True, "design_code": "EC 2023", "recommended_objective": "Min Cost"},
            "final": "Evaluated 3 Pareto variants under Eurocode 2023 and applied the recommended Min Cost candidate.",
        },
        {
            "user": "Jalankan optimasi Pareto untuk biaya dan karbon minimum dengan kode ASCE/ACI.",
            "tool": "run_pareto_value_engineering",
            "args": {"design_code": "asce", "apply_variant": "min_carbon", "open_calc_trace": True},
            "obs": {"ok": True, "design_code": "ASCE 22", "applied_variant": "Min Carbon"},
            "final": "Evaluasi Pareto selesai dan kandidat Min Carbon diterapkan di bawah ASCE/ACI 2022.",
        },
        {
            "user": "Create a BCF 2.1 review pin bound to IFCX UUID for the beam splice check.",
            "tool": "manage_ifcx_collab_and_bcf",
            "args": {
                "action": "create_pin",
                "title": "Beam splice check",
                "discipline": "STRUCT",
                "severity": "warning",
                "pos_enu_m": [4.0, 2.0, 3.5],
            },
            "obs": {"ok": True, "action": "create_pin", "discipline": "STRUCT"},
            "final": "Created a UUID-bound BCF 2.1 structural review pin at (4.0, 2.0, 3.5) m.",
        },
        {
            "user": "Simpan commit checkpoint dari hasil 3-way merge IFCX saat ini.",
            "tool": "manage_ifcx_collab_and_bcf",
            "args": {"action": "commit_merge_checkpoint", "label": "Structural R2 Merge"},
            "obs": {"ok": True, "action": "commit_merge_checkpoint"},
            "final": "Checkpoint chain diperbarui dengan hasil 3-way merge 'Structural R2 Merge'.",
        },
        {
            "user": "Run D8 surface drainage analysis for 150 mm/hr rainfall and show the overlay.",
            "tool": "run_site_drainage_analysis",
            "args": {"rainfall_mm_hr": 150.0, "runoff_coeff_c": 0.65, "show_overlay": True},
            "obs": {"ok": True, "rainfall_mm_hr": 150.0, "peak_discharge_l_s": 82.5},
            "final": "D8 drainage analysis completed at 150 mm/hr with estimated peak runoff 82.5 L/s.",
        },
        {
            "user": "Analisis aliran drainase permukaan D8 dan titik genangan di tapak.",
            "tool": "run_site_drainage_analysis",
            "args": {"rainfall_mm_hr": 120.0, "runoff_coeff_c": 0.70, "show_overlay": True},
            "obs": {"ok": True, "rainfall_mm_hr": 120.0, "ponding_sink_count": 1},
            "final": "Aliran D8 dan deteksi titik genangan ditampilkan pada kanvas tapak.",
        },
        {
            "user": "Seed corner site boreholes (BH-1..BH-4) and snap the 3D ViewCube to northeast isometric.",
            "tool": "manage_site_boreholes_and_viewcube",
            "args": {"borehole_action": "grid", "preset": "stiff_alluvium", "viewcube_preset": "iso_ne"},
            "obs": {"ok": True, "borehole_action": "grid", "preview_borehole_count": 4},
            "final": "Seeded 4 corner site boreholes (BH-1..BH-4) and aligned the 3D ViewCube to NE isometric.",
        },
        {
            "user": "Tambahkan titik bor BH-1 di (5, 5) dengan daya dukung 140 kPa dan arahkan ViewCube ke tampak atas.",
            "tool": "manage_site_boreholes_and_viewcube",
            "args": {"borehole_action": "add", "east_m": 5.0, "north_m": 5.0, "allowable_bearing_kpa": 140.0, "viewcube_preset": "top"},
            "obs": {"ok": True, "borehole_action": "add", "interpolated_qa_kpa_origin": 140.0},
            "final": "Titik bor ditambahkan pada (5, 5) m (q_a = 140 kPa) dan ViewCube diarahkan ke tampak atas (TOP).",
        },
    ]
    return scenarios


def build_example(scenario: dict[str, Any]) -> dict[str, Any]:
    messages: list[dict[str, str]] = [
        {"role": "system", "content": SYSTEM_PROMPT},
        {"role": "user", "content": scenario["user"]},
    ]
    if scenario["tool"] is None:
        messages.append({"role": "assistant", "content": scenario["final"]})
    else:
        messages.append(
            {
                "role": "assistant",
                "content": make_tool_call_text(scenario["tool"], scenario["args"]),
            }
        )
        obs_payload = json.dumps(
            {
                "deterministic_tool_results": [
                    {
                        "name": scenario["tool"],
                        "ok": True,
                        "summary": scenario["final"],
                        "result": scenario["obs"],
                    }
                ],
                "instruction": "Synthesize a concise engineering answer strictly from these verified Rust solver results.",
            },
            separators=(",", ":"),
        )
        messages.append({"role": "user", "content": obs_payload})
        messages.append({"role": "assistant", "content": scenario["final"]})

    return {
        "messages": messages,
        "tool_name": scenario["tool"],
    }


def main() -> None:
    default_out = Path(
        os.environ.get("EIGENGRAPH_ML_HOME", "/tmp/eigenthink_ml")
    ) / "datasets"
    parser = argparse.ArgumentParser(description="Generate EigenThink Qwen 3.5 4B GeoBIM dataset.")
    parser.add_argument("--output-dir", type=Path, default=default_out)
    parser.add_argument("--count", type=int, default=900, help="Total training+eval examples.")
    parser.add_argument("--eval-ratio", type=float, default=0.15)
    parser.add_argument("--seed", type=int, default=42)
    args = parser.parse_args()

    rng = random.Random(args.seed)
    args.output_dir.mkdir(parents=True, exist_ok=True)

    # Guarantee coverage of every single registered tool before randomized sampling
    records: list[dict[str, Any]] = []
    seen_tools: set[str] = set()
    base_batch = tool_scenario_templates(rng)
    for sc in base_batch:
        records.append(build_example(sc))
        if sc["tool"]:
            seen_tools.add(sc["tool"])

    missing = set(REGISTERED_TOOLS) - seen_tools
    if missing:
        raise RuntimeError(f"Dataset template missing registered tools: {sorted(missing)}")

    while len(records) < args.count:
        batch = tool_scenario_templates(rng)
        rng.shuffle(batch)
        for sc in batch:
            if len(records) >= args.count:
                break
            records.append(build_example(sc))

    rng.shuffle(records)
    eval_n = max(len(REGISTERED_TOOLS), int(round(len(records) * args.eval_ratio)))
    eval_n = min(eval_n, max(1, len(records) // 2))
    eval_records = records[:eval_n]
    train_records = records[eval_n:]

    train_path = args.output_dir / "train.jsonl"
    eval_path = args.output_dir / "eval.jsonl"
    with train_path.open("w", encoding="utf-8") as f:
        for row in train_records:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    with eval_path.open("w", encoding="utf-8") as f:
        for row in eval_records:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")

    print(
        f"Generated EigenThink dataset: {len(train_records)} train, {len(eval_records)} eval "
        f"covering all {len(REGISTERED_TOOLS)} tools -> {args.output_dir}"
    )


if __name__ == "__main__":
    main()
