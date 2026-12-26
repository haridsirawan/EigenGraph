//! JSON `functionDeclarations` schema registry for all 46 deterministic engineering tools.

use super::*;

/// Returns the Gemini REST `tools` array containing `functionDeclarations` for all engineering tools.
pub fn gemini_function_declarations() -> Value {
    let mut decls = match json!([
                {
                    "name": "inspect_model",
                    "description": "Inspect the active OpenBIM project geometry, levels, columns, beams, walls, footings, slabs, site seismic/wind parameters, and section box status.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "include_elements": {
                                "type": "BOOLEAN",
                                "description": "Include per-column and per-beam IDs and dimensions (default true)."
                            }
                        }
                    }
                },
                {
                    "name": "run_structural_audit",
                    "description": "Run deterministic 6-DOF FEM solver and EigenGate redundancy evaluation on the active BIM project, returning max DCR, min ARI redundancy, and critical member count.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {}
                    }
                },
                {
                    "name": "run_solar_ottv",
                    "description": "Evaluate SNI 6389 / ASHRAE 90.1 3D solar irradiation, OTTV/RTTV facade thermal load, and cooling energy intensity.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "glazing": {
                                "type": "STRING",
                                "description": "Glazing preset: clear, tinted, low_e, or triple."
                            },
                            "shading": {
                                "type": "STRING",
                                "description": "Shading strategy: none, overhang, fins, or louvers."
                            },
                            "wwr_pct": {
                                "type": "NUMBER",
                                "description": "Window-to-wall ratio percentage (10..85)."
                            },
                            "hour_local": {
                                "type": "NUMBER",
                                "description": "Local solar inspection hour (6..18)."
                            }
                        }
                    }
                },
                {
                    "name": "run_daylight_analysis",
                    "description": "Evaluate BRE Split-Flux Daylight Autonomy (sDA 300/50%, ASE, UDI, DGP glare) and LEED v4.1 EQ credits.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "palette": {
                                "type": "STRING",
                                "description": "Interior finish palette: minimalist, timber, concrete, or cleanroom."
                            },
                            "typology": {
                                "type": "STRING",
                                "description": "Space typology: office, classroom, healthcare, retail, or residential."
                            },
                            "vlt": {
                                "type": "NUMBER",
                                "description": "Glazing visible light transmittance (0.20..0.88)."
                            }
                        }
                    }
                },
                {
                    "name": "run_mep_systems",
                    "description": "Evaluate Building MEP Systems (ASHRAE HVAC ducts/cooling TR, IPC plumbing DN pipe, 3-phase electrical feeder/breaker, and NFPA 13 fire sprinkler hydraulics).",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "hvac_preset": {
                                "type": "STRING",
                                "description": "HVAC system archetype: vrf, chilled_ahu, or packaged_dx."
                            },
                            "fire_hazard": {
                                "type": "STRING",
                                "description": "NFPA 13 occupancy hazard class: light, ord_1, or ord_2."
                            },
                            "occupant_density_m2": {
                                "type": "NUMBER",
                                "description": "Floor area per person in m^2/person (4..35)."
                            }
                        }
                    }
                },
                {
                    "name": "run_clash_detection",
                    "description": "Run unified 3D clash detection (Structure beams/columns/walls x MEP ducts/pipes/trays/fire x openings), returning hard clashes, clearance warnings, BCF summary, and optionally auto-resolving ceiling plenum drop.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "clearance_mm": {
                                "type": "NUMBER",
                                "description": "Required clearance tolerance in mm (10..250, default 50)."
                            },
                            "auto_resolve": {
                                "type": "BOOLEAN",
                                "description": "Automatically apply recommended plenum drop below beam soffits and re-verify."
                            }
                        }
                    }
                },
                {
                    "name": "run_urban_utilities",
                    "description": "Route subsurface potable water mains, sanitary/stormwater trunk sewers, and 20kV underground power feeders along authored IfcRoad corridors and evaluate city Demand vs. Supply balance.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "rainfall_mm_hr": {
                                "type": "NUMBER",
                                "description": "Design storm rainfall intensity in mm/hr (20..240, default 95)."
                            },
                            "water_capacity_lps": {
                                "type": "NUMBER",
                                "description": "Municipal water supply booster capacity in L/s (10..1500)."
                            },
                            "sewer_capacity_lps": {
                                "type": "NUMBER",
                                "description": "Drainage / wastewater plant capacity in L/s (20..4000)."
                            },
                            "substation_mva": {
                                "type": "NUMBER",
                                "description": "20kV district substation transformer rating in MVA (1..250)."
                            }
                        }
                    }
                },
                {
                    "name": "evaluate_road_intersections",
                    "description": "Detect road intersections (4-Way Cross, T-Junction, Roundabout) along authored IfcRoad corridors and evaluate HCM Level of Service delay.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "prefer_roundabouts": {
                                "type": "BOOLEAN",
                                "description": "Upgrade eligible >=3-branch junctions to Modern Roundabouts (default false)."
                            },
                            "snap_radius_m": {
                                "type": "NUMBER",
                                "description": "Cluster snap tolerance in meters (4..24, default 8.5)."
                            }
                        }
                    }
                },
                {
                    "name": "promote_city_building_to_bim",
                    "description": "Convert a procedural city parcel building (or largest zoned tower) into a full editable 6-DOF FEM-ready OpenBIM project.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "zone_id": {
                                "type": "INTEGER",
                                "description": "Optional target IfcxSpatialZone ID to promote."
                            }
                        }
                    }
                },
                {
                    "name": "resize_column",
                    "description": "Resize a structural column in the active BIM project by column ID in millimetres.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "column_id": { "type": "INTEGER", "description": "Target BimColumn ID." },
                            "width_mm": { "type": "NUMBER", "description": "Column width in mm (150..2500)." },
                            "depth_mm": { "type": "NUMBER", "description": "Column depth in mm (150..2500)." }
                        },
                        "required": ["column_id", "width_mm", "depth_mm"]
                    }
                },
                {
                    "name": "resize_beam",
                    "description": "Resize a structural beam or run in the active BIM project by run ID in millimetres.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "run_id": { "type": "INTEGER", "description": "Target BimRun ID." },
                            "width_mm": { "type": "NUMBER", "description": "Beam width in mm (120..2000)." },
                            "depth_mm": { "type": "NUMBER", "description": "Beam depth in mm (150..2500)." }
                        },
                        "required": ["run_id", "width_mm", "depth_mm"]
                    }
                },
                {
                    "name": "add_story",
                    "description": "Add a new upper story level to the active BIM project.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "height_mm": {
                                "type": "NUMBER",
                                "description": "Story-to-story height in mm (default 3500)."
                            }
                        }
                    }
                },
                {
                    "name": "auto_repair_model",
                    "description": "Run EigenGate closed-loop structural hardening to upsize weak columns/beams and improve redundancy/DCR.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {}
                    }
                },
                {
                    "name": "set_section_box",
                    "description": "Control the real-time WebGPU 3D Section Box or horizontal Active Level Cut Plane.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "mode": {
                                "type": "STRING",
                                "description": "One of: fit, off, level_cut, bounds."
                            },
                            "z_cut_m": {
                                "type": "NUMBER",
                                "description": "Horizontal cut elevation in meters for level_cut mode."
                            },
                            "story_idx": {
                                "type": "INTEGER",
                                "description": "Zero-based story index for level_cut mode."
                            },
                            "clip_terrain": {
                                "type": "BOOLEAN",
                                "description": "Clip site terrain and city buildings in bounds mode."
                            },
                            "min_xyz": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "Minimum ENU bounds [x, y, z] in meters for bounds mode."
                            },
                            "max_xyz": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "Maximum ENU bounds [x, y, z] in meters for bounds mode."
                            }
                        },
                        "required": ["mode"]
                    }
                },
                {
                    "name": "fly_to_location",
                    "description": "Fly the 3D Vector Earth viewport camera to geographic latitude/longitude coordinates.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "lat": { "type": "NUMBER", "description": "Latitude in decimal degrees (-85..85)." },
                            "lon": { "type": "NUMBER", "description": "Longitude in decimal degrees (-180..180)." },
                            "zoom": { "type": "NUMBER", "description": "Map zoom level (2..19)." }
                        },
                        "required": ["lat", "lon"]
                    }
                },
                {
                    "name": "set_visibility_graphics",
                    "description": "Control BIM category visibility/locks (Columns, Beams, Walls, Slabs, Footings, Grid), isolate categories, clear overlays, or export VG-filtered IFCX.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "mode": {
                                "type": "STRING",
                                "description": "Action: 'set_category', 'isolate', 'show_all', 'reset_all', 'clear_overlays', or 'export_vg_ifcx'."
                            },
                            "category": {
                                "type": "STRING",
                                "description": "BIM category for 'set_category' or 'isolate': 'columns', 'beams', 'walls', 'slabs', 'footings', or 'grid'."
                            },
                            "visible": { "type": "BOOLEAN", "description": "Show or hide the target category in 'set_category' mode." },
                            "locked": { "type": "BOOLEAN", "description": "Lock or unlock the target category against accidental edits in 'set_category' mode (grid cannot be locked)." }
                        },
                        "required": ["mode"]
                    }
                },
                {
                    "name": "manage_cad_layers",
                    "description": "Manage IFCX-native 2D drafting layers (create, activate, configure visibility/lock, isolate, delete with migration, toggle ByLayer colors, apply AIA/ISO 13567 presets, or export IFCX 2D drafting layers).",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "mode": {
                                "type": "STRING",
                                "description": "Action: 'add', 'set_active', 'configure', 'isolate', 'show_all', 'delete', 'set_by_layer', 'apply_preset', or 'export_drafting_ifcx'."
                            },
                            "layer_name": {
                                "type": "STRING",
                                "description": "Layer name or ID (e.g. '0-Sketch', 'S-Grid', 'A-Anno', 'C-Survey', or custom name)."
                            },
                            "visible": { "type": "BOOLEAN", "description": "Toggle layer visibility in 'configure' mode." },
                            "locked": { "type": "BOOLEAN", "description": "Lock or unlock layer entities against edits/deletion in 'configure' mode." },
                            "by_layer": { "type": "BOOLEAN", "description": "Enable or disable AutoCAD ByLayer color mode in 'set_by_layer' mode." },
                            "preset": { "type": "STRING", "description": "Layer standard bundle for 'apply_preset' mode: 'aia' or 'iso13567'." },
                            "color_hex": { "type": "STRING", "description": "Optional '#RRGGBB' stroke accent color when adding a custom layer." }
                        },
                        "required": ["mode"]
                    }
                },
                {
                    "name": "run_eigengate_n2_sensitivity",
                    "description": "Evaluate simultaneous N-2 Woodbury failure pairs and rank optimal section upgrades & parallel brace retrofits by delta-ARI per ton.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "open_studio": {
                                "type": "BOOLEAN",
                                "description": "Whether to open the Cascade & Retrofit Studio drawer in Dynamic Island (default true)."
                            }
                        }
                    }
                },
                {
                    "name": "run_eigenflow_cascade",
                    "description": "Simulate sequential N-1 -> N-2 -> ... -> N-k progressive collapse propagation with UFC 4-023-03 Dynamic Increase Factor (DIF) and optionally toggle 3D wave visualization.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "disrupted_element_id": {
                                "type": "INTEGER",
                                "description": "Optional FEM element ID to initiate P1 failure (auto-picks lowest EigenGate bottleneck if omitted)."
                            },
                            "lambda": {
                                "type": "NUMBER",
                                "description": "Post-yield stiffness retention factor in [0.0, 0.90] (default 0.0 = full removal)."
                            },
                            "show_3d": {
                                "type": "BOOLEAN",
                                "description": "Whether to enable 3D WebGPU multi-wave collapse conduit visualization (default true)."
                            }
                        }
                    }
                },
                {
                    "name": "query_ifcx_graph",
                    "description": "Execute deterministic IFCXQL graph query across the active IFC 5 (IFCX) document with SHA-256 provenance digest.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "expression": {
                                "type": "STRING",
                                "description": "IFCXQL query string (e.g. 'class:IfcColumn', 'storey:L1 class:IfcBeam', 'has:eigengraph')."
                            },
                            "limit": {
                                "type": "INTEGER",
                                "description": "Maximum matched nodes to return (1..200, default 50)."
                            }
                        },
                        "required": ["expression"]
                    }
                },
                {
                    "name": "manage_ifcx_stack",
                    "description": "Inspect or manipulate the non-destructive USD-style IFCX multi-layer stage stack (add delta, mute, solo, flatten, export delta).",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Action: 'inspect', 'add_delta', 'mute', 'solo', 'flatten', or 'export_delta'."
                            },
                            "layer_name": {
                                "type": "STRING",
                                "description": "Optional layer name when adding, muting, or soloing an overlay layer."
                            }
                        },
                        "required": ["action"]
                    }
                },
                {
                    "name": "manage_ifcx_variants",
                    "description": "Generate, capture, switch, or export non-destructive IFCX design Variant Sets (.ifcx, .csv, .tex) with live EigenGate/Cascade metrics.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Action: 'inspect', 'generate_suite', 'capture', 'switch', 'export_ifcx', 'export_csv', or 'export_latex'."
                            },
                            "variant_name": {
                                "type": "STRING",
                                "description": "Variant name or ID when capturing or switching variants."
                            }
                        },
                        "required": ["action"]
                    }
                },
                {
                    "name": "run_parametric_sweep",
                    "description": "Execute a deterministic multi-step Parametric Experiment Sweep across ColumnSizeScale, BeamDepthScale, DamageRetentionLambda, or SlabThicknessMm and optionally apply the top EigenGate retrofit delta.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "parameter": {
                                "type": "STRING",
                                "description": "Sweep axis: 'column_scale', 'beam_scale', 'damage_lambda', or 'slab_thickness'."
                            },
                            "start_value": { "type": "NUMBER", "description": "Sweep start value." },
                            "end_value": { "type": "NUMBER", "description": "Sweep end value." },
                            "steps": { "type": "INTEGER", "description": "Number of deterministic sweep points (2..12, default 5)." },
                            "apply_top_retrofit": { "type": "BOOLEAN", "description": "If true, stack top EigenGate sensitivity retrofit as a non-destructive Delta .ifcx." }
                        }
                    }
                }
    ]) {
        Value::Array(items) => items,
        _ => Vec::new(),
    };
    decls.extend(vec![
        json!({
                    "name": "create_building",
                    "description": "Create a complete multi-story structural and architectural OpenBIM building from scratch (levels, grids, footings, columns, beams, floor/roof slabs, perimeter walls, and doors/windows) in one undoable transaction.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "project_name": { "type": "STRING", "description": "Optional building or project title." },
                            "typology": { "type": "STRING", "description": "Archetype preset: 'residential', 'villa', 'office', 'commercial', 'warehouse', or 'tower'." },
                            "bays_x": { "type": "INTEGER", "description": "Number of structural bays along X (1..8)." },
                            "bays_y": { "type": "INTEGER", "description": "Number of structural bays along Y (1..8)." },
                            "span_x_m": { "type": "NUMBER", "description": "Bay span along X in meters (2.5..18.0)." },
                            "span_y_m": { "type": "NUMBER", "description": "Bay span along Y in meters (2.5..18.0)." },
                            "stories": { "type": "INTEGER", "description": "Number of stories above ground (1..12)." },
                            "story_height_mm": { "type": "NUMBER", "description": "Floor-to-floor story height in mm (2600..6500)." },
                            "column_mm": { "type": "NUMBER", "description": "Square column dimension in mm (200..1400)." },
                            "beam_width_mm": { "type": "NUMBER", "description": "Primary beam width in mm (150..800)." },
                            "beam_depth_mm": { "type": "NUMBER", "description": "Primary beam depth in mm (250..1400)." },
                            "slab_thickness_mm": { "type": "NUMBER", "description": "Slab thickness in mm (100..400)." },
                            "wall_thickness_mm": { "type": "NUMBER", "description": "Perimeter wall thickness in mm (100..600)." },
                            "include_walls": { "type": "BOOLEAN", "description": "Generate exterior perimeter walls (default true)." },
                            "include_openings": { "type": "BOOLEAN", "description": "Generate ground entry doors and perimeter windows (default true)." },
                            "include_footings": { "type": "BOOLEAN", "description": "Generate isolated pad footings at all grid intersections (default true)." },
                            "include_roof": { "type": "BOOLEAN", "description": "Mark top slab as roof (default true)." },
                            "roof_slope_deg": { "type": "NUMBER", "description": "Optional hipped roof slope in degrees (0..35)." },
                            "structural_system": { "type": "STRING", "description": "Material system: 'rc' (reinforced concrete) or 'steel' (wide flange)." },
                            "clear_existing": { "type": "BOOLEAN", "description": "Replace existing workspace geometry cleanly (default true)." },
                            "target_lat": { "type": "NUMBER", "description": "Optional latitude (-85..85) to anchor the created building onto the pointed Earth coordinate." },
                            "target_lon": { "type": "NUMBER", "description": "Optional longitude (-180..180) to anchor the created building onto the pointed Earth coordinate." }
                        }
                    }
                }),
                json!({
                    "name": "draw_bim_element",
                    "description": "Draw an individual parametric BIM element (wall, column, beam, brace, footing, slab, roof, door, window, or opening) using meter coordinates [x, y].",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "kind": {
                                "type": "STRING",
                                "description": "Element kind: 'wall', 'column', 'beam', 'brace', 'slab', 'roof', 'footing', 'door', 'window', or 'opening'."
                            },
                            "start_m": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "Start [x, y] plan coordinates in meters for wall, beam, or brace."
                            },
                            "end_m": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "End [x, y] plan coordinates in meters for wall, beam, or brace."
                            },
                            "pos_m": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "Point [x, y] coordinates in meters for column or footing."
                            },
                            "boundary_m": {
                                "type": "ARRAY",
                                "items": { "type": "ARRAY", "items": { "type": "NUMBER" } },
                                "description": "Polygon vertices [[x, y], ...] in meters for slab or roof."
                            },
                            "story_idx": { "type": "INTEGER", "description": "Zero-based story index (0 = ground level, 1 = first upper level)." },
                            "level_id": { "type": "INTEGER", "description": "Explicit host level ID (overrides story_idx if provided)." },
                            "width_mm": { "type": "NUMBER", "description": "Element width in mm (column, beam, footing, or opening)." },
                            "depth_mm": { "type": "NUMBER", "description": "Section depth in mm (column or beam)." },
                            "length_mm": { "type": "NUMBER", "description": "Footing length in mm." },
                            "height_mm": { "type": "NUMBER", "description": "Opening height in mm (doors/windows)." },
                            "thickness_mm": { "type": "NUMBER", "description": "Wall, slab, roof, or footing thickness in mm." },
                            "sill_height_mm": { "type": "NUMBER", "description": "Window sill height in mm (0 for doors)." },
                            "offset_along_mm": { "type": "NUMBER", "description": "Offset along host wall in mm (auto-centered if omitted)." },
                            "wall_id": { "type": "INTEGER", "description": "Host wall ID when drawing a door, window, or opening." },
                            "opening_kind": { "type": "STRING", "description": "'single_door', 'double_door', 'sliding_door', 'fixed_window', 'casement_window', or 'sliding_window'." },
                            "is_structural": { "type": "BOOLEAN", "description": "Structural flag for walls (default true)." },
                            "is_round": { "type": "BOOLEAN", "description": "Circular section flag for columns." },
                            "roof_slope_deg": { "type": "NUMBER", "description": "Slope angle in degrees (0..35) when kind is 'roof'." },
                            "profile_name": { "type": "STRING", "description": "Optional structural section designation string." }
                        },
                        "required": ["kind"]
                    }
                }),
                json!({
                    "name": "modify_bim_element",
                    "description": "Modify existing BIM elements transactionally: move, rotate, delete, resize_wall, resize_footing, resize_column, resize_beam, offset_wall, split_wall, trim_extend_walls, mirror, set_level_elevation, reinforce_host, reinforce_all, auto_detect_rooms, undo, redo, or clear.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Modification operation name."
                            },
                            "element_id": { "type": "INTEGER", "description": "Target BIM element ID (wall, column, beam/run, footing, slab, or host)." },
                            "wall_id": { "type": "INTEGER", "description": "Target wall ID for wall actions (or second wall_b_id when trimming)." },
                            "wall_b_id": { "type": "INTEGER", "description": "Second wall ID for 'trim_extend_walls'." },
                            "level_id": { "type": "INTEGER", "description": "Target level ID for 'set_level_elevation' or 'auto_detect_rooms'." },
                            "dx_m": { "type": "NUMBER", "description": "X translation in meters for 'move'." },
                            "dy_m": { "type": "NUMBER", "description": "Y translation in meters for 'move'." },
                            "angle_deg": { "type": "NUMBER", "description": "Rotation angle in degrees for 'rotate'." },
                            "width_mm": { "type": "NUMBER", "description": "New width in mm." },
                            "depth_mm": { "type": "NUMBER", "description": "New depth in mm." },
                            "length_mm": { "type": "NUMBER", "description": "New footing length in mm." },
                            "thickness_mm": { "type": "NUMBER", "description": "New thickness in mm." },
                            "offset_mm": { "type": "NUMBER", "description": "Parallel offset distance in mm for 'offset_wall'." },
                            "elevation_mm": { "type": "NUMBER", "description": "New elevation in mm for 'set_level_elevation'." },
                            "split_pt_m": {
                                "type": "ARRAY",
                                "items": { "type": "NUMBER" },
                                "description": "Split point [x, y] in meters for 'split_wall'."
                            },
                            "is_structural": { "type": "BOOLEAN", "description": "Structural flag for 'resize_wall'." }
                        },
                        "required": ["action"]
                    }
                }),
                json!({
                    "name": "transform_building",
                    "description": "Perform whole-building architectural/structural modifications and renovations: add_stories, remove_top_story, scale_all_columns, scale_all_beams, set_uniform_story_height, add_perimeter_walls, or add_sloped_roof, optionally recording a non-destructive IFCX Delta layer.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "operation": {
                                "type": "STRING",
                                "description": "'add_stories', 'remove_top_story', 'scale_all_columns', 'scale_all_beams', 'set_uniform_story_height', 'add_perimeter_walls', or 'add_sloped_roof'."
                            },
                            "count": { "type": "INTEGER", "description": "Stories to add in 'add_stories' mode (1..6, default 1)." },
                            "story_height_mm": { "type": "NUMBER", "description": "Story height in mm (2600..6500)." },
                            "width_mm": { "type": "NUMBER", "description": "Target width in mm for batch column/beam scaling." },
                            "depth_mm": { "type": "NUMBER", "description": "Target depth in mm for batch column/beam scaling." },
                            "scale_factor": { "type": "NUMBER", "description": "Uniform multiplier (0.4..3.0) when scaling all columns or beams." },
                            "thickness_mm": { "type": "NUMBER", "description": "Wall or roof slab thickness in mm." },
                            "roof_slope_deg": { "type": "NUMBER", "description": "Hipped roof slope in degrees (0..35) for 'add_sloped_roof'." },
                            "include_openings": { "type": "BOOLEAN", "description": "Add doors and windows with 'add_perimeter_walls' (default true)." },
                            "capture_renovation_delta": { "type": "BOOLEAN", "description": "Snapshot the resulting building change onto the IFCX Stage Stack as a UserDelta layer." },
                            "delta_layer_name": { "type": "STRING", "description": "Optional name for the captured IFCX renovation delta layer." }
                        },
                        "required": ["operation"]
                    }
                }),
                json!({
                    "name": "run_eigen_fusion_loop",
                    "description": "Execute the unified 4-pillar closed-loop dissertation pipeline: EigenGraph (IFCX + Earth) -> EigenGate (SVD Kinematic Guard + N-1/N-2 pre-analysis gatekeeper) -> selective EigenFlow (P1->P2 cascade + ADRS pushover) -> optional automated retrofit & IFCX Delta capture.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "ari_threshold_tau": { "type": "NUMBER", "description": "Minimum Edge-Disjoint ARI threshold tau before escalating to EigenFlow (0.10..0.95, default 0.60)." },
                            "dcr_threshold": { "type": "NUMBER", "description": "Maximum linear DCR threshold before escalating (0.30..1.50, default 0.85)." },
                            "top_k_escalations": { "type": "INTEGER", "description": "Maximum critical bottleneck members to escalate into EigenFlow (1..5, default 2)." },
                            "lambda": { "type": "NUMBER", "description": "Post-yield stiffness retention factor [0.0..0.90] (default 0.0)." },
                            "auto_retrofit": { "type": "BOOLEAN", "description": "If true, automatically apply highest-efficiency delta-ARI/ton retrofit steps & re-verify until convergence." },
                            "max_iterations": { "type": "INTEGER", "description": "Maximum closed-loop retrofit iterations (1..4, default 2)." },
                            "force_nonlinear": { "type": "BOOLEAN", "description": "Force Stage 3 EigenFlow evaluation even if EigenGate passes linearly (default false)." },
                            "capture_ifcx_delta": { "type": "BOOLEAN", "description": "Record retrofitted BIM changes onto the non-destructive IFCX Stage Stack (default true)." },
                            "delta_layer_name": { "type": "STRING", "description": "Optional name for the captured IFCX fusion delta layer." }
                        }
                    }
                }),
                json!({
                    "name": "design_detailed_building",
                    "description": "Design an LOD 350+ detailed multi-story architectural & structural building in one transaction: supports rectangular, L-shape, U-shape, or podium_setback morphology with interior partitions, interior doors, named rooms, multi-bay facade windows, cantilevered porch/carport canopy & upper balconies, stairwell/core shaft, plan dimensions, and SNI 2847 3D concrete rebar.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "project_name": { "type": "STRING", "description": "Optional building or project title." },
                            "typology": { "type": "STRING", "description": "Archetype: 'residential', 'villa', 'office', 'commercial', 'warehouse', or 'tower'." },
                            "plan_shape": { "type": "STRING", "description": "Footprint morphology: 'rectangular', 'l_shape', 'u_shape', or 'podium_setback'." },
                            "bays_x": { "type": "INTEGER", "description": "Number of bays along X (1..8)." },
                            "bays_y": { "type": "INTEGER", "description": "Number of bays along Y (1..8)." },
                            "span_x_m": { "type": "NUMBER", "description": "Bay span along X in meters (2.5..18.0)." },
                            "span_y_m": { "type": "NUMBER", "description": "Bay span along Y in meters (2.5..18.0)." },
                            "stories": { "type": "INTEGER", "description": "Number of stories above ground (1..12)." },
                            "story_height_mm": { "type": "NUMBER", "description": "Floor-to-floor height in mm (2600..6500)." },
                            "roof_slope_deg": { "type": "NUMBER", "description": "Roof slope in degrees (0..35)." },
                            "structural_system": { "type": "STRING", "description": "'rc' (reinforced concrete) or 'steel' (wide flange)." },
                            "include_interior_rooms": { "type": "BOOLEAN", "description": "Create interior partitions, interior doors & named rooms (default true)." },
                            "include_balcony_canopy": { "type": "BOOLEAN", "description": "Add front entrance/carport canopy and upper balcony decks with parapets (default true)." },
                            "include_core_stairwell": { "type": "BOOLEAN", "description": "Carve stairwell core slab openings and core shear walls on multi-story buildings (default true)." },
                            "windows_per_bay": { "type": "INTEGER", "description": "Rhythmic facade windows per exterior bay (1..3)." },
                            "include_rebar_3d": { "type": "BOOLEAN", "description": "Populate SNI 2847 3D longitudinal & seismic stirrup rebars on RC members (default true)." },
                            "include_dimensions": { "type": "BOOLEAN", "description": "Add associative exterior plan dimensions (default true)." },
                            "target_lat": { "type": "NUMBER", "description": "Optional Earth latitude (-85..85) to anchor the designed building." },
                            "target_lon": { "type": "NUMBER", "description": "Optional Earth longitude (-180..180) to anchor the designed building." }
                        }
                    }
                }),
                json!({
                    "name": "run_autonomous_engineering_pipeline",
                    "description": "Execute EigenThink's 4-stage autonomous end-to-end engineering pipeline from one brief: (1) Real-World Earth site & hazard profile -> (2) LOD 400 detailed BIM building synthesis -> (3) Eigen-Fusion closed-loop EigenGate + EigenFlow audit & auto-retrofit -> (4) Pure-vector archival Sheet S-119 (and optional Master Index S-000).",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "prompt": { "type": "STRING", "description": "Engineering brief (English or Indonesian), e.g., city, building typology, stories, seismic goals." },
                            "location_query": { "type": "STRING", "description": "Optional city or place name (e.g., 'Surabaya', 'Bandung', 'Tokyo')." },
                            "target_lat": { "type": "NUMBER", "description": "Optional Earth latitude (-85..85)." },
                            "target_lon": { "type": "NUMBER", "description": "Optional Earth longitude (-180..180)." },
                            "project_name": { "type": "STRING", "description": "Optional project title." },
                            "typology": { "type": "STRING", "description": "Archetype: 'residential', 'villa', 'office', 'commercial', 'warehouse', or 'tower'." },
                            "plan_shape": { "type": "STRING", "description": "Footprint morphology: 'rectangular', 'l_shape', 'u_shape', or 'podium_setback'." },
                            "stories": { "type": "INTEGER", "description": "Number of stories (1..12)." },
                            "bays_x": { "type": "INTEGER", "description": "Bays along X (1..8)." },
                            "bays_y": { "type": "INTEGER", "description": "Bays along Y (1..8)." },
                            "roof_slope_deg": { "type": "NUMBER", "description": "Roof slope in degrees (0..35)." },
                            "structural_system": { "type": "STRING", "description": "'rc' or 'steel'." },
                            "auto_converge_fusion": { "type": "BOOLEAN", "description": "Automatically apply delta-ARI/ton retrofit steps until convergence (default true)." },
                            "generate_dossier": { "type": "BOOLEAN", "description": "Generate pure-vector archival Sheet S-119 with SHA-256 seal (default true)." },
                            "include_master_index": { "type": "BOOLEAN", "description": "Also compile 20-sheet Master Dossier Index S-000 (default false in tool calls for low latency)." }
                        }
                    }
                }),
                json!({
                    "name": "batch_bim_commands",
                    "description": "Compositional primitive: execute an ordered sequence of BIM/IFCX tool calls atomically inside one undoable transaction (supports up to 32 steps). Ideal when constructing custom geometries or applying coordinated multi-member edits.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "label": { "type": "STRING", "description": "Optional label for this atomic batch transaction." },
                            "atomic": { "type": "BOOLEAN", "description": "Roll back the entire batch if any step fails (default true)." },
                            "operations": {
                                "type": "ARRAY",
                                "description": "Ordered array of { tool, arguments } operations to execute sequentially.",
                                "items": {
                                    "type": "OBJECT",
                                    "properties": {
                                        "tool": { "type": "STRING", "description": "Registered tool name (e.g., draw_bim_element, modify_bim_element, resize_column)." },
                                        "arguments": { "type": "OBJECT", "description": "JSON arguments object for that tool." }
                                    },
                                    "required": ["tool"]
                                }
                            }
                        },
                        "required": ["operations"]
                    }
                }),
                json!({
                    "name": "run_what_if_branch",
                    "description": "Compositional sandbox: clone the active BIM into a temporary what-if branch, execute candidate operations, compare FEM Max DCR, Min EigenGate ARI, Steel mass & Concrete volume against baseline, and optionally commit only if safe/improved.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "label": { "type": "STRING", "description": "Name of the what-if engineering scenario." },
                            "commit_if_improved": { "type": "BOOLEAN", "description": "Auto-commit branch into the live model only if FEM safety & EigenGate stay healthy or improve (default false)." },
                            "operations": {
                                "type": "ARRAY",
                                "description": "Ordered array of { tool, arguments } candidate changes to test in isolation.",
                                "items": {
                                    "type": "OBJECT",
                                    "properties": {
                                        "tool": { "type": "STRING" },
                                        "arguments": { "type": "OBJECT" }
                                    },
                                    "required": ["tool"]
                                }
                            }
                        },
                        "required": ["operations"]
                    }
                }),
                json!({
                    "name": "query_force_diagrams",
                    "description": "Solve and inspect deterministic 3D structural internal force diagrams (BMD, SFD, AFD) and nodal support reactions for an SNI 1727 / ASCE 7 load combination, optionally activating the 3D WebGPU overlay or exporting Archival Sheet S-121.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "combination": {
                                "type": "STRING",
                                "description": "Load combination: 'envelope' (default), '1.4d', '1.2d+1.6l', '1.2d+1.0w+1.0l', '1.2d+1.0e+1.0l', '0.9d+1.0w', or '0.9d+1.0e'."
                            },
                            "diagram_kind": {
                                "type": "STRING",
                                "description": "Optional 3D WebGPU overlay toggle: 'bmd', 'sfd', 'afd', 'reactions', or 'off'."
                            },
                            "export_sheet_s121": {
                                "type": "BOOLEAN",
                                "description": "If true, export Pure-Vector Archival Sheet S-121 Force Diagrams & Support Reactions (.svg)."
                            }
                        }
                    }
                }),
                json!({
                    "name": "manage_3d_measurements",
                    "description": "Manage interactive 3D ENU spatial measurements & IFCX annotations: pin point-to-point distance, vertical clear-height, or 3D polygon area, toggle 3D measure mode/visibility, clear pins, or export native IFCX eigengraph::annotation::measurements_3d.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Action: 'pin_distance', 'pin_clear_height', 'pin_polygon_area', 'activate', 'deactivate', 'show', 'hide', 'clear', or 'export_ifcx'."
                            },
                            "points_enu_m": {
                                "type": "ARRAY",
                                "description": "3D [x, y, z] ENU meter vertices (>=2 for distance/clear_height, >=3 for polygon_area).",
                                "items": {
                                    "type": "ARRAY",
                                    "items": { "type": "NUMBER" }
                                }
                            },
                            "note": {
                                "type": "STRING",
                                "description": "Optional annotation label for pinned measurements."
                            },
                            "mode": {
                                "type": "STRING",
                                "description": "Measure mode when action is 'activate': 'dist', 'height', or 'area'."
                            }
                        },
                        "required": ["action"]
                    }
                }),
                json!({
                    "name": "query_story_drift_irregularity",
                    "description": "Audit SNI 1726 / ASCE 7 3D story drift, torsional irregularity (1a/1b & Ax), soft-story stiffness, P-Delta (theta), and optionally SNI 2847 / ACI 318 slab deflection, crack width, and two-way punching shear (b0), with optional 3D WebGPU overlay toggles and Sheet S-122 export.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "risk_category": {
                                "type": "STRING",
                                "description": "Seismic risk category: 'cat2' (default, 2.0%), 'cat3' (1.5%), or 'cat4' (1.0%)."
                            },
                            "cd_factor": {
                                "type": "NUMBER",
                                "description": "Deflection amplification factor Cd (default 5.5)."
                            },
                            "combination": {
                                "type": "STRING",
                                "description": "Load combination preset: '1.2d+1.0e+1.0l' (default), 'envelope', or '1.2d+1.0w+1.0l'."
                            },
                            "include_slab_audit": {
                                "type": "BOOLEAN",
                                "description": "If true (default), also run SNI 2847 / ACI 318 slab deflection, crack width & punching b0 audit."
                            },
                            "slab_metric": {
                                "type": "STRING",
                                "description": "3D slab contour metric: 'deflection' (default), 'crack', or 'punching'."
                            },
                            "deflection_limit": {
                                "type": "NUMBER",
                                "description": "Slab deflection span limit divisor L/ratio: 240 (default) or 360."
                            },
                            "fc_mpa": {
                                "type": "NUMBER",
                                "description": "Concrete compressive strength f'c in MPa for slab audit (default 30.0)."
                            },
                            "show_drift_overlay": {
                                "type": "BOOLEAN",
                                "description": "Toggle 3D WebGPU story drift band overlay (default true)."
                            },
                            "show_slab_overlay": {
                                "type": "BOOLEAN",
                                "description": "Toggle 3D WebGPU slab contour & punching b0 overlay (default matches include_slab_audit)."
                            },
                            "export_sheet_s122": {
                                "type": "BOOLEAN",
                                "description": "If true, export Pure-Vector Archival Sheet S-122 Story Drift & Slab Punching Audit (.svg)."
                            }
                        }
                    }
                }),
                json!({
                    "name": "manage_loads_and_grids",
                    "description": "Add or clear custom structural point/line/area loads, create/move/delete parametric structural grids, shift level elevations, rotate/mirror/split/join/brace structural members, or manage 3D BCF review pins and native IFCX pin overlays.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Action: 'add_point_load', 'add_line_load', 'add_area_load', 'clear_loads', 'show_loads', 'hide_loads', 'add_grid_x', 'add_grid_y', 'move_grid', 'delete_grid', 'shift_level', 'show_datum', 'hide_datum', 'rotate_elements', 'mirror_elements', 'split_beam', 'join_beams', 'add_brace', 'add_review_pin', 'resolve_review_pin', 'show_review_pins', 'hide_review_pins', 'clear_review_pins', or 'export_review_pins_ifcx'."
                            },
                            "level_id": {
                                "type": "INTEGER",
                                "description": "Target story level ID (defaults to top story for loads, level 2 for shift_level, level 1 for bracing)."
                            },
                            "element_id": {
                                "type": "INTEGER",
                                "description": "Optional target element/grid ID (beam ID for split_beam/join_beams, column/beam ID for loads, grid ID)."
                            },
                            "second_element_id": {
                                "type": "INTEGER",
                                "description": "Second beam run ID for 'join_beams'."
                            },
                            "pos_m": {
                                "type": "ARRAY",
                                "description": "Optional [x, y] or [x, y, z] position in meters for loads or 3D BCF review pins.",
                                "items": { "type": "NUMBER" }
                            },
                            "fx_kn": {
                                "type": "NUMBER",
                                "description": "X-direction force in kN (for point load)."
                            },
                            "fy_kn": {
                                "type": "NUMBER",
                                "description": "Vertical gravity/intensity load in kN (point), kN/m (line), or kN/m2 (area)."
                            },
                            "fz_kn": {
                                "type": "NUMBER",
                                "description": "Z-direction lateral force in kN (for point load)."
                            },
                            "value_kn": {
                                "type": "NUMBER",
                                "description": "Alias for vertical load magnitude when fy_kn is omitted."
                            },
                            "grid_label": {
                                "type": "STRING",
                                "description": "Grid line label (e.g. '4' or 'D') for add/move/delete/mirror."
                            },
                            "coord_m": {
                                "type": "NUMBER",
                                "description": "Grid axis coordinate in meters for 'add_grid_x' or 'add_grid_y'."
                            },
                            "delta_m": {
                                "type": "NUMBER",
                                "description": "Offset in meters for 'move_grid' or 'shift_level'."
                            },
                            "new_elevation_m": {
                                "type": "NUMBER",
                                "description": "Target absolute elevation in meters for 'shift_level'."
                            },
                            "cascade_upper": {
                                "type": "BOOLEAN",
                                "description": "Cascade elevation shift to upper stories for 'shift_level' (default true)."
                            },
                            "angle_deg": {
                                "type": "NUMBER",
                                "description": "Rotation angle in degrees for 'rotate_elements' (default 90)."
                            },
                            "mirror_axis": {
                                "type": "STRING",
                                "description": "Mirror axis for 'mirror_elements': 'x', 'y', or a grid label."
                            },
                            "copy": {
                                "type": "BOOLEAN",
                                "description": "If true on 'mirror_elements', duplicate mirrored elements instead of moving."
                            },
                            "split_ratio": {
                                "type": "NUMBER",
                                "description": "Normalized split location along beam span in (0.1..0.9) for 'split_beam' (default 0.5)."
                            },
                            "x_brace": {
                                "type": "BOOLEAN",
                                "description": "Use double X-bracing (true, default) vs single diagonal brace (false)."
                            },
                            "bay_index": {
                                "type": "INTEGER",
                                "description": "Zero-based structural bay index for 'add_brace' (default 0)."
                            },
                            "title": {
                                "type": "STRING",
                                "description": "Title for 'add_review_pin'."
                            },
                            "note": {
                                "type": "STRING",
                                "description": "Note or load description for review pins or custom loads."
                            },
                            "severity": {
                                "type": "STRING",
                                "description": "BCF pin severity: 'info', 'warning' (default), or 'critical'."
                            },
                            "pin_id": {
                                "type": "INTEGER",
                                "description": "BCF review pin ID for 'resolve_review_pin'."
                            }
                        },
                        "required": ["action"]
                    }
                }),
                json!({
                    "name": "control_camera_and_sun",
                    "description": "Control WebGPU 3D sun azimuth/altitude or solar hour, 06:00-18:30 sun-path timelapse, PBR glazing reflectivity, sky dome intensity, WGSL architectural edge/crease outlines, saved camera presets, and camera flythrough tours.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "sun_preset": {
                                "type": "STRING",
                                "description": "Solar lighting preset: 'auto', 'morning', 'noon', 'dusk', or 'night'."
                            },
                            "sun_hour": {
                                "type": "NUMBER",
                                "description": "Local solar hour (0.0..24.0)."
                            },
                            "sun_azimuth_deg": {
                                "type": "NUMBER",
                                "description": "Manual sun azimuth in degrees CW from North (0..360)."
                            },
                            "sun_altitude_deg": {
                                "type": "NUMBER",
                                "description": "Manual sun altitude angle in degrees (-10..89)."
                            },
                            "timelapse": {
                                "type": "BOOLEAN",
                                "description": "Play (true) or pause (false) 06:00-18:30 sun-path timelapse."
                            },
                            "timelapse_speed": {
                                "type": "NUMBER",
                                "description": "Sun timelapse speed in solar hours/sec (0.2..6.0)."
                            },
                            "glazing_reflectivity": {
                                "type": "NUMBER",
                                "description": "PBR architectural glazing Fresnel reflectivity multiplier (0.2..2.0)."
                            },
                            "sky_dome_intensity": {
                                "type": "NUMBER",
                                "description": "Atmospheric sky dome HDR intensity multiplier (0.35..1.8)."
                            },
                            "edge_outline_strength": {
                                "type": "NUMBER",
                                "description": "WGSL architectural edge & normal crease outline strength (0.0..1.0)."
                            },
                            "camera_action": {
                                "type": "STRING",
                                "description": "Camera preset/tour action: 'save', 'load', 'list', 'delete', 'tour_start', or 'tour_stop'."
                            },
                            "preset_name": {
                                "type": "STRING",
                                "description": "Camera preset name or numeric ID for save/load/delete."
                            },
                            "tour_leg_secs": {
                                "type": "NUMBER",
                                "description": "Flythrough tour duration per camera leg in seconds (1.0..15.0)."
                            }
                        }
                    }
                }),
                json!({
                    "name": "control_real_earth",
                    "description": "Configure Real Earth basemap layer, 3D Terrarium DEM terrain, 3D OSM buildings, live DEM contour lines, slope hazard overlay, and IndexedDB tile cache.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "basemap": { "type": "STRING", "description": "Basemap mode: 'satellite', 'hybrid', 'osm', 'topo', or 'vector'." },
                            "dem_enabled": { "type": "BOOLEAN", "description": "Enable/disable 3D Terrarium DEM terrain mesh." },
                            "osm_enabled": { "type": "BOOLEAN", "description": "Enable/disable live 3D OpenStreetMap building tiles." },
                            "contours_enabled": { "type": "BOOLEAN", "description": "Toggle live Marching-Squares DEM elevation contours." },
                            "contour_interval_m": { "type": "NUMBER", "description": "DEM contour spacing interval in meters (0.5..25.0)." },
                            "slope_hazard_enabled": { "type": "BOOLEAN", "description": "Toggle SNI 8460 slope hazard heatmap overlay." },
                            "cache_action": { "type": "STRING", "description": "Optional cache control: 'status' or 'clear'." }
                        }
                    }
                }),
                json!({
                    "name": "manage_site_parcel_and_frame",
                    "description": "Create and anchor a rectangular geodetic site parcel, optionally grade the local pad, and synthesize a parcel-aligned structural BIM frame (RC SRPMK, Dual Shear-Wall Core, or Steel WF, with 0-2 basement levels).",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "name": { "type": "STRING", "description": "Parcel name." },
                            "lat": { "type": "NUMBER", "description": "Anchor latitude in degrees." },
                            "lon": { "type": "NUMBER", "description": "Anchor longitude in degrees." },
                            "width_m": { "type": "NUMBER", "description": "Parcel width in meters (8..200)." },
                            "depth_m": { "type": "NUMBER", "description": "Parcel depth in meters (8..200)." },
                            "setback_m": { "type": "NUMBER", "description": "GSB buildable setback in meters (0..20)." },
                            "grade_pad": { "type": "BOOLEAN", "description": "Grade local terrain pad." },
                            "generate_frame": { "type": "BOOLEAN", "description": "Generate parcel-aligned BIM structural frame." },
                            "stories": { "type": "INTEGER", "description": "Superstructure story count (1..40)." },
                            "basement_levels": { "type": "INTEGER", "description": "Basement levels with retaining walls (0..2)." },
                            "bay_span_m": { "type": "NUMBER", "description": "Target bay span in meters (3.5..12.0)." },
                            "story_height_m": { "type": "NUMBER", "description": "Floor-to-floor height in meters (2.8..6.0)." },
                            "system": { "type": "STRING", "description": "Structural system: 'rc', 'dual', or 'steel'." }
                        },
                        "required": ["width_m", "depth_m"]
                    }
                }),
                json!({
                    "name": "control_ortho_2d_view",
                    "description": "Switch to and configure dedicated pure-vector 2D orthographic Plan, Elevation, or Section sheets including DCR coloring, member tags, automatic exterior dimensions, SectionMark sync, and A3 SVG export.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "mode": { "type": "STRING", "description": "View mode: 'earth', 'plan', 'elev_s', 'elev_n', 'elev_e', 'elev_w', 'sec_x', or 'sec_y'." },
                            "level_idx": { "type": "INTEGER", "description": "Floor plan level index (0-based)." },
                            "cut_offset_m": { "type": "NUMBER", "description": "Section plane offset in meters." },
                            "show_dcr_colors": { "type": "BOOLEAN", "description": "Color members by LRFD DCR utilization." },
                            "show_member_tags": { "type": "BOOLEAN", "description": "Display member profile tags." },
                            "show_auto_dimensions": { "type": "BOOLEAN", "description": "Display automatic bay and overall dimensions." },
                            "parcel_aligned": { "type": "BOOLEAN", "description": "Align 2D U-V view axes to the site parcel principal OBB edge." },
                            "fit_view": { "type": "BOOLEAN", "description": "Fit 2D camera to BIM extents." },
                            "sync_section_mark": { "type": "BOOLEAN", "description": "Sync section cut offset to last SectionMark line." },
                            "export_svg": { "type": "BOOLEAN", "description": "Export pure-vector A3 landscape SVG sheet." },
                            "export_sheet_pack": { "type": "BOOLEAN", "description": "Export 7-sheet pure-vector A3 HTML5/SVG orthographic print pack." }
                        }
                    }
                }),
                json!({
                    "name": "run_site_code_audit",
                    "description": "Execute the 11-step site-to-code structural audit (SNI 1726/1727/2847/8460, ASCE/ACI, Eurocode 2/8, AISC 360 & EN 15978) with optional design code switcher, load/material overrides, 1-click Auto-Size to PASS optimization, Calc Trace drawer open, and Archival Sheet S-123 export.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "design_code": { "type": "STRING", "description": "Design code standard: 'sni', 'asce', or 'eurocode'." },
                            "floor_sdl_kpa": { "type": "NUMBER", "description": "Superimposed dead load (kPa)." },
                            "floor_ll_kpa": { "type": "NUMBER", "description": "Floor live load (kPa)." },
                            "roof_ll_kpa": { "type": "NUMBER", "description": "Roof live load (kPa)." },
                            "seismic_r_factor": { "type": "NUMBER", "description": "Seismic response modification R factor." },
                            "seismic_ie_factor": { "type": "NUMBER", "description": "Seismic importance factor Ie (1.0..1.5)." },
                            "fc_mpa": { "type": "NUMBER", "description": "Concrete compressive strength f'c (MPa)." },
                            "fy_mpa": { "type": "NUMBER", "description": "Reinforcement yield strength fy (MPa)." },
                            "auto_size_to_pass": { "type": "BOOLEAN", "description": "Iteratively upsize failing elements to PASS." },
                            "open_calc_trace": { "type": "BOOLEAN", "description": "Open Calc Trace equation drawer." },
                            "export_sheet_s123": { "type": "BOOLEAN", "description": "Queue pure-vector A3 Sheet S-123 SVG export." }
                        }
                    }
                }),
                json!({
                    "name": "export_site_deliverables",
                    "description": "Export SHA-256 sealed pure-vector sheets, 7-sheet HTML5/SVG pack, BCF 2.1 XML, or RFC-4180 CSV/JSON site-to-code audit and earthwork deliverables.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "kind": {
                                "type": "STRING",
                                "description": "Deliverable kind: 's123', 'binder', 'audit_csv', 'audit_json', 'earthwork_csv', 'earthwork_json', 'ortho_svg', 'ortho_pack_html', or 'bcf_xml'."
                            }
                        },
                        "required": ["kind"]
                    }
                }),
                json!({
                    "name": "run_pareto_value_engineering",
                    "description": "Run a 3-variant Pareto value-engineering optimization (Min Cost, Min Carbon, Max Safety Margin) under SNI 2019, ASCE/ACI 2022, or Eurocode 2023 and optionally apply a selected variant to the active BIM model.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "design_code": { "type": "STRING", "description": "Design code standard: 'sni', 'asce', or 'eurocode'." },
                            "apply_variant": { "type": "STRING", "description": "Optional variant to apply: 'none', 'recommended', 'min_cost', 'min_carbon', or 'max_margin'." },
                            "open_calc_trace": { "type": "BOOLEAN", "description": "Open Calc Trace drawer after evaluating Pareto candidates." }
                        }
                    }
                }),
                json!({
                    "name": "manage_ifcx_collab_and_bcf",
                    "description": "Manage collaborative IFCX review pins bound to canonical IFCX UUIDs, pure-Rust BCF 2.1 XML export, signed .ifcx-bundle.json handover sealing, checkpoint chain verification, batch 3-way merge conflict resolution, and merge commits.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "action": {
                                "type": "STRING",
                                "description": "Action: 'create_pin', 'resolve_pin', 'reopen_pin', 'export_bcf_xml', 'export_signed_bundle', 'verify_chain', 'resolve_merge_conflicts', or 'commit_merge_checkpoint'."
                            },
                            "title": { "type": "STRING", "description": "Issue title for 'create_pin'." },
                            "note": { "type": "STRING", "description": "Engineering review note for 'create_pin'." },
                            "discipline": { "type": "STRING", "description": "Discipline tag (e.g. 'STRUCT', 'ARCH', 'MEP', 'GEO')." },
                            "severity": { "type": "STRING", "description": "Pin severity: 'info', 'warning', or 'critical'." },
                            "pos_enu_m": { "type": "ARRAY", "items": { "type": "NUMBER" }, "description": "3D ENU coordinates [e, n, u] in meters." },
                            "pin_id": { "type": "INTEGER", "description": "BCF review pin ID for 'resolve_pin' or 'reopen_pin'." },
                            "resolution": { "type": "STRING", "description": "Batch merge conflict resolution: 'local', 'incoming', or 'layered'." },
                            "label": { "type": "STRING", "description": "Optional checkpoint label for 'commit_merge_checkpoint'." },
                            "handover_note": { "type": "STRING", "description": "Optional handover note sealed in .ifcx-bundle.json." }
                        },
                        "required": ["action"]
                    }
                }),
                json!({
                    "name": "run_site_drainage_analysis",
                    "description": "Compute steepest-descent D8 surface drainage flow paths, topological accumulation, ponding sinks, parcel ponding risk, and Rational Method peak runoff (Q = C*i*A/3600 in L/s) on the active Real Earth DEM/TIN surface.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "rainfall_mm_hr": { "type": "NUMBER", "description": "Design rainfall intensity in mm/hr (10..400, default 120)." },
                            "runoff_coeff_c": { "type": "NUMBER", "description": "Rational Method runoff coefficient C (0.10..0.98, default 0.65)." },
                            "show_overlay": { "type": "BOOLEAN", "description": "Display drainage streamlines and ponding rings on the canvas." },
                            "clear": { "type": "BOOLEAN", "description": "Hide and clear cached drainage overlay." }
                        }
                    }
                }),
                json!({
                    "name": "manage_site_boreholes_and_viewcube",
                    "description": "Place geotechnical site boreholes (BH-1..BH-n) feeding Step 7 spatial IDW allowable bearing q_a, or orient the 3D Engineering ViewCube to canonical faces and isometric corners.",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "borehole_action": { "type": "STRING", "description": "Borehole operation: 'add', 'grid', 'list', or 'clear'." },
                            "east_m": { "type": "NUMBER", "description": "Local East coordinate in meters for 'add'." },
                            "north_m": { "type": "NUMBER", "description": "Local North coordinate in meters for 'add'." },
                            "allowable_bearing_kpa": { "type": "NUMBER", "description": "Override allowable bearing capacity q_a in kPa (40..1200)." },
                            "groundwater_depth_m": { "type": "NUMBER", "description": "Groundwater table depth in meters (0..40)." },
                            "preset": { "type": "STRING", "description": "Soil stratigraphy preset: 'soft_clay', 'stiff_alluvium', 'liquefiable_sand', or 'dense_bedrock'." },
                            "viewcube_preset": { "type": "STRING", "description": "3D ViewCube orientation: 'top', 'front', 'back', 'left', 'right', 'iso', 'home', 'iso_ne', 'iso_nw', 'iso_se', or 'iso_sw'." }
                        }
                    }
                })
    ]);
    json!([{ "functionDeclarations": decls }])
}
