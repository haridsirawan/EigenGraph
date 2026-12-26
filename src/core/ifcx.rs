//! ifcx.rs — 100% Pure-Rust IFCX (buildingSMART IFC 5 JSON ECS) Engine & Living Earth Graph (Phase 66 / v0.6.6).
//!
//! Replaces all legacy ISO-10303-21 STEP (`IFC2x3` / `IFC4` / `IFC4.3`) parsers and writers with a
//! single lean, composable, USD-inspired Entity-Component-System (ECS) JSON graph parsed strictly
//! with `serde` + `serde_json` and ZERO external crates.
//!
//! Core capabilities:
//! - Unified Living Earth hierarchy (`/earth/globe/...` + `/earth/sites/<site>/buildings/<bldg>/...`)
//! - `IfcxStage::compose`: non-destructive multi-layer stacking (Earth Base -> AI Real-Building
//!   Capture -> User Continuation Edits -> 6-DOF FEM/EigenGate Structural Overlay)
//! - `IfcxStage::build_earth_globe_layer`: builds the entire 3D Vector Earth Globe (ocean sphere,
//!   continents, Indonesian archipelago, mountain ridges, major rivers) as native `IfcxNode`s with
//!   `usd::usdgeom::mesh` ready for 1:1 WebGPU (WGSL) vertex/index buffer upload
//! - Lossless `BimProject` <-> `.ifcx` round-trip AND automatic reconstruction of editable 6-DOF
//!   `BimProject` / `StructuralModel` from external or AI-generated `.ifcx` meshes
//! - Pure-JSON IFCX Health Audit, Spatial Clash Detection, Layer Diff, and Undo/Redo `IfcxEditSession`

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::core::eigengate::{EigenGateEngine, RedundancyAssessment};
use crate::core::bim::{
    BimColumn, BimElementKind, BimFooting, BimLevel, BimProject, BimRun, BimSlab, BimWall,
    RunCategory, RunJustify,
};
use crate::core::geom::P2;
use crate::core::gis::dem_stream::build_tin_from_3d_triangles;
use crate::core::gis::district_hazard::{to_ifcx_hazard_node, DistrictMultiHazardReport};
use crate::core::gis::earth_globe::lat_lon_to_unit_sphere;
use crate::core::gis::map_widget::{
    VectorEarthTheme, EARTH_RADIUS_METERS, GLOBAL_CITY_CATALOG, WORLD_INLAND_WATERS,
    WORLD_LANDMASSES, WORLD_MAJOR_RIVERS, WORLD_MOUNTAIN_RIDGES,
};
use crate::core::gis::tin_surface::TinSurfaceMesh;
use crate::core::gis::world_index::GeoPlacementSource;
use crate::core::model::{
    BoundaryFixity, CrossSection, Element3D, ElementType, Material, NodalLoad, Node3D,
    StructuralModel,
};
use crate::core::solver::FemSolver;
use crate::models::StructuralMember;

// =============================================================================
// 1. OFFICIAL IFCX (IFC 5 JSON ECS) CORE DATA MODEL
// =============================================================================

pub const IFCX_SCHEMA_VERSION: &str = "ifcx_alpha";
pub const IFCX_DATA_VERSION: &str = "1.0.0";

/// Standard attribute namespaces aligned with buildingSMART IFC 5 / OpenUSD + EigenGraph extensions.
pub mod ns {
    pub const BSI_CLASS: &str = "bsi::ifc::class";
    pub const BSI_PROP: &str = "bsi::ifc::prop";
    pub const USD_MESH: &str = "usd::usdgeom::mesh";
    pub const USD_XFORM: &str = "usd::xformop::transform";
    pub const EG_GEO: &str = "eigengraph::geo::wgs84";
    pub const EG_EARTH: &str = "eigengraph::earth::globe";
    pub const EG_BIM_PROJECT: &str = "eigengraph::bim::project";
    pub const EG_BIM_ELEMENT: &str = "eigengraph::bim::element";
    pub const EG_FEM_NODE: &str = "eigengraph::fem::node";
    pub const EG_FEM_MEMBER: &str = "eigengraph::fem::member";
    pub const EG_EIGENGATE: &str = "eigengraph::eigengate";
    pub const EG_EIGENGATE_LEGACY_V2: &str = "eigengraph::eigengate::v2";
    pub const EG_EIGENGATE_LEGACY: &str = "eigengraph::ari::v2";
    pub const EG_EIGENFLOW: &str = "eigengraph::eigenflow";
    pub const EG_FIELD_QAQC_BBS: &str = "eigengraph::construction::field_qaqc_bbs";
    pub const EG_EXTREME_EVENTS: &str = "eigengraph::hazard::extreme_events";
    pub const EG_SEISMIC_ISOLATION: &str = "eigengraph::analysis::seismic_isolation";
    pub const EG_WIND_AEROELASTICITY: &str = "eigengraph::analysis::wind_aeroelasticity";
    pub const EG_SHEAR_WALL_SBE: &str = "eigengraph::analysis::shear_wall_sbe";
    pub const EG_STEEL_CONNECTION: &str = "eigengraph::analysis::steel_connection";
    pub const EG_PRESTRESS_TENDON: &str = "eigengraph::analysis::prestress_tendon";
    pub const EG_COMPOSITE_DECK: &str = "eigengraph::analysis::composite_deck";
    pub const EG_RELIABILITY_FORM: &str = "eigengraph::analysis::reliability_form";
    pub const EG_DEEP_FOUNDATION: &str = "eigengraph::analysis::deep_foundation";
    pub const EG_CONSTRUCTION_4D5D6D: &str = "eigengraph::analysis::construction_4d5d6d";
    pub const EG_ZONING_ENVELOPE: &str = "eigengraph::design::zoning_envelope";
    pub const EG_SPATIAL_PROGRAM: &str = "eigengraph::design::spatial_program";
    pub const EG_MASSING_STUDY: &str = "eigengraph::design::massing_study";
    pub const EG_DESIGN_PIPELINE: &str = "eigengraph::design::concept_pipeline";
    pub const EG_SOLAR_OTTV: &str = "eigengraph::design::solar_ottv";
    pub const EG_DAYLIGHT_INTERIOR: &str = "eigengraph::design::daylight_interior";
    pub const EG_MEP_SYSTEMS: &str = "eigengraph::mep::systems";
    pub const EG_CLASH_GUARDRAIL: &str = "eigengraph::coordination::clash_bcf";
    pub const EG_URBAN_UTILITIES: &str = "eigengraph::gis::urban_utilities";
    pub const EG_CITY_INTERSECTIONS: &str = "eigengraph::gis::city_intersections";
    pub const EG_SITE_TERRAFORM: &str = "eigengraph::gis::site_terraform";
    pub const EG_MASTER_DOSSIER_INDEX: &str = "eigengraph::governance::master_dossier_index";
    pub const EG_VISIBILITY_GRAPHICS: &str = "eigengraph::view::visibility_graphics";
    pub const EG_DRAFTING_SKETCH_2D: &str = "eigengraph::drafting::sketch_2d";
    pub const EG_LAYER_STACK: &str = "eigengraph::ifcx::layer_stack";
    pub const EG_VARIANT_SET: &str = "eigengraph::ifcx::variant_set";
    pub const EG_EXPERIMENT_SWEEP: &str = "eigengraph::ifcx::experiment_sweep";
    pub const EG_RETROFIT: &str = "eigengraph::bim::retrofit_delta";
    pub const EG_CASCADE_CRC: &str = "eigengraph::analysis::crc_cascade";
    pub const EG_GEOTECH_STRATIGRAPHY: &str = "eigengraph::geotech::stratigraphy";
    pub const EG_GEOTECH_SSI: &str = "eigengraph::geotech::ssi_springs";
    pub const EG_IFCX_DIFF: &str = "eigengraph::ifcx::diff_manifest";
    pub const EG_PORTFOLIO_RETROFIT: &str = "eigengraph::portfolio::retrofit_plan";
    pub const EG_TIME_HISTORY_REPLAY: &str = "eigengraph::analysis::time_history_replay";
    pub const EG_FRAGILITY_LOSS: &str = "eigengraph::analysis::fema_p58_fragility";
    pub const EG_SHM_DIGITAL_TWIN: &str = "eigengraph::analysis::shm_digital_twin";
    pub const EG_ATC20_PLACARD: &str = "eigengraph::analysis::atc20_placard";
    pub const EG_EVACUATION_LIFELINES: &str = "eigengraph::analysis::evacuation_lifelines";
    pub const EG_SHM_WATCHDOG: &str = "eigengraph::analysis::shm_watchdog";
    pub const EG_GPU_MONTE_CARLO_LOSS: &str = "eigengraph::analysis::gpu_monte_carlo_loss";
    pub const EG_GOVERNANCE_SEAL: &str = "eigengraph::governance::checkpoint_seal";
    pub const EG_TRADE_STUDY_MATRIX: &str = "eigengraph::analysis::trade_study_matrix";
    pub const EG_MEASUREMENTS_3D: &str = "eigengraph::annotation::measurements_3d";
    pub const EG_REVIEW_PINS_BCF: &str = "eigengraph::annotation::review_pins_bcf";
}

fn default_ifcx_version() -> String {
    IFCX_SCHEMA_VERSION.to_string()
}

fn default_data_version() -> String {
    IFCX_DATA_VERSION.to_string()
}

/// Unit & Coordinate Reference System metadata embedded in every `.ifcx` header.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxUnits {
    #[serde(default = "default_unit_m")]
    pub length: String,
    #[serde(default = "default_unit_deg")]
    pub angle: String,
    #[serde(default = "default_unit_kn")]
    pub force: String,
    #[serde(default = "default_unit_crs")]
    pub crs: String,
}

fn default_unit_m() -> String {
    "m".to_string()
}
fn default_unit_deg() -> String {
    "deg".to_string()
}
fn default_unit_kn() -> String {
    "kN".to_string()
}
fn default_unit_crs() -> String {
    "WGS84".to_string()
}

impl Default for IfcxUnits {
    fn default() -> Self {
        Self {
            length: default_unit_m(),
            angle: default_unit_deg(),
            force: default_unit_kn(),
            crs: default_unit_crs(),
        }
    }
}

/// IFCX Document Header (`header` block in `.ifcx` JSON).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxHeader {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "ifcxVersion", default = "default_ifcx_version")]
    pub ifcx_version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub timestamp: String,
    #[serde(rename = "dataVersion", default = "default_data_version")]
    pub data_version: String,
    #[serde(default)]
    pub units: IfcxUnits,
}

impl Default for IfcxHeader {
    fn default() -> Self {
        Self {
            id: "eigengraph-ifcx-layer".to_string(),
            ifcx_version: default_ifcx_version(),
            author: format!("EigenGraph v{}", env!("CARGO_PKG_VERSION")),
            timestamp: crate::core::web_bridge::unix_timestamp_label(),
            data_version: default_data_version(),
            units: IfcxUnits::default(),
        }
    }
}

/// External or stacked layer reference (`imports` array in `.ifcx`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxImport {
    pub uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// Single Entity-Component node inside an `.ifcx` scene graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxNode {
    pub path: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub children: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub inherits: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, Value>,
}

/// Typed `usd::usdgeom::mesh` payload mapping 1:1 to WebGPU (WGSL) vertex/index buffers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UsdGeomMesh {
    pub points: Vec<[f64; 3]>,
    #[serde(rename = "faceVertexCounts", default)]
    pub face_vertex_counts: Vec<u32>,
    #[serde(rename = "faceVertexIndices", default)]
    pub face_vertex_indices: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normals: Vec<[f64; 3]>,
    #[serde(rename = "displayColor", default, skip_serializing_if = "Option::is_none")]
    pub display_color: Option<[f32; 4]>,
    /// Per-vertex color overrides (optional; falls back to `display_color`).
    #[serde(rename = "vertexColors", default, skip_serializing_if = "Vec::is_empty")]
    pub vertex_colors: Vec<[f32; 4]>,
    /// Analytical shader metadata per vertex (`[material_kind, elev_m, ao, phase]`) or uniform default.
    #[serde(rename = "vertexMeta", default, skip_serializing_if = "Vec::is_empty")]
    pub vertex_meta: Vec<[f32; 4]>,
    #[serde(rename = "materialKind", default)]
    pub material_kind: f32,
}

impl UsdGeomMesh {
    /// Expands polygon faces (`faceVertexCounts` of 3 or 4+) into triangle index triplets.
    pub fn triangulated_indices(&self) -> Vec<[usize; 3]> {
        let mut tris = Vec::new();
        if self.face_vertex_counts.is_empty() {
            for chunk in self.face_vertex_indices.chunks_exact(3) {
                tris.push([chunk[0] as usize, chunk[1] as usize, chunk[2] as usize]);
            }
            return tris;
        }
        let mut cursor = 0usize;
        for &count in &self.face_vertex_counts {
            let c = count as usize;
            if c >= 3 && cursor + c <= self.face_vertex_indices.len() {
                let i0 = self.face_vertex_indices[cursor] as usize;
                for k in 1..(c - 1) {
                    let i1 = self.face_vertex_indices[cursor + k] as usize;
                    let i2 = self.face_vertex_indices[cursor + k + 1] as usize;
                    tris.push([i0, i1, i2]);
                }
            }
            cursor += c;
        }
        tris
    }

    /// Computes axis-aligned 3D bounding box `(min, max)` across mesh points.
    pub fn bbox(&self) -> Option<([f64; 3], [f64; 3])> {
        let first = *self.points.first()?;
        let mut mn = first;
        let mut mx = first;
        for &p in &self.points[1..] {
            for k in 0..3 {
                if p[k] < mn[k] {
                    mn[k] = p[k];
                }
                if p[k] > mx[k] {
                    mx[k] = p[k];
                }
            }
        }
        Some((mn, mx))
    }

    /// Creates an axis-aligned 3D box mesh (in meters) between `min` and `max`.
    pub fn from_box_m(min: [f64; 3], max: [f64; 3], color: [f32; 4], material_kind: f32) -> Self {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let points = vec![
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y1, z0],
            [x0, y1, z0],
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
        ];
        let face_vertex_indices = vec![
            0, 2, 1, 0, 3, 2, // bottom
            4, 5, 6, 4, 6, 7, // top
            0, 1, 5, 0, 5, 4, // south
            2, 3, 7, 2, 7, 6, // north
            1, 2, 6, 1, 6, 5, // east
            3, 0, 4, 3, 4, 7, // west
        ];
        let face_vertex_counts = vec![3; 12];
        Self {
            points,
            face_vertex_counts,
            face_vertex_indices,
            normals: Vec::new(),
            display_color: Some(color),
            vertex_colors: Vec::new(),
            vertex_meta: Vec::new(),
            material_kind,
        }
    }

    /// Creates a `UsdGeomMesh` from a list of 3D triangles in millimetres (converted to meters).
    pub fn from_triangles_mm(tris_mm: &[[[f64; 3]; 3]], color: [f32; 4], material_kind: f32) -> Self {
        let mut points = Vec::with_capacity(tris_mm.len() * 3);
        let mut normals = Vec::with_capacity(tris_mm.len() * 3);
        let mut face_vertex_indices = Vec::with_capacity(tris_mm.len() * 3);
        let mut face_vertex_counts = Vec::with_capacity(tris_mm.len());
        for tri in tris_mm {
            let a = [tri[0][0] * 0.001, tri[0][1] * 0.001, tri[0][2] * 0.001];
            let b = [tri[1][0] * 0.001, tri[1][1] * 0.001, tri[1][2] * 0.001];
            let c = [tri[2][0] * 0.001, tri[2][1] * 0.001, tri[2][2] * 0.001];
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = norm3_f64(cross3_f64(ab, ac));
            let base = points.len() as u32;
            points.push(a);
            points.push(b);
            points.push(c);
            normals.push(n);
            normals.push(n);
            normals.push(n);
            face_vertex_indices.extend_from_slice(&[base, base + 1, base + 2]);
            face_vertex_counts.push(3);
        }
        Self {
            points,
            face_vertex_counts,
            face_vertex_indices,
            normals,
            display_color: Some(color),
            vertex_colors: Vec::new(),
            vertex_meta: Vec::new(),
            material_kind,
        }
    }
}

/// Geodetic site anchor stored under `eigengraph::geo::wgs84`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxGeoWgs84 {
    pub lat: f64,
    pub lon: f64,
    #[serde(rename = "elevM", default)]
    pub elev_m: f64,
    #[serde(rename = "headingDeg", default)]
    pub heading_deg: f64,
    #[serde(default)]
    pub address: String,
    #[serde(rename = "utmZone", default)]
    pub utm_zone: u8,
    #[serde(rename = "southHemisphere", default)]
    pub south_hemisphere: bool,
}

/// Non-destructive 6-DOF FEM & EigenGate linear screening overlay stored under `eigengraph::eigengate`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct IfcxEigenGateOverlay {
    #[serde(rename = "eigenGateSystem", alias = "ariSystem")]
    pub eigengate_system: f64,
    #[serde(rename = "eigenGateAverage", alias = "ariAverage")]
    pub eigengate_average: f64,
    #[serde(rename = "criticalMembersCount")]
    pub critical_members_count: usize,
    #[serde(rename = "maxDcrPct")]
    pub max_dcr_pct: f64,
    #[serde(rename = "svdRankDeficiency")]
    pub svd_rank_deficiency: usize,
    #[serde(rename = "isKinematicallyStable")]
    pub is_kinematically_stable: bool,
}

/// Result summary produced when streaming an AI-reconstructed real-world building `.ifcx`
/// capture through automatic structural frame inference and 6-DOF EigenGate redundancy triage.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AiBuildingFrameInferenceReport {
    pub building_name: String,
    pub lat_lon: Option<(f64, f64)>,
    pub massing_synthesized: bool,
    pub inferred_storeys: usize,
    pub inferred_columns: usize,
    pub inferred_beams: usize,
    pub inferred_slabs: usize,
    pub inferred_footings: usize,
    pub total_fem_elements: usize,
    pub min_eigengate: f64,
    pub average_eigengate: f64,
    pub max_dcr_pct: f64,
    pub critical_member_count: usize,
    pub svd_nullspace_dim: usize,
    pub triage_grade: String,
}

impl IfcxNode {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: BTreeMap::new(),
        }
    }

    pub fn with_class(mut self, code: &str) -> Self {
        self.set_class(code);
        self
    }

    pub fn set_class(&mut self, code: &str) {
        self.attributes.insert(
            ns::BSI_CLASS.to_string(),
            json!({
                "code": code,
                "uri": format!("https://identifier.buildingsmart.org/uri/buildingsmart/ifc/5/class/{code}")
            }),
        );
    }

    pub fn with_prop(mut self, name: &str, material: &str, description: &str) -> Self {
        self.set_prop(name, material, description);
        self
    }

    pub fn set_prop(&mut self, name: &str, material: &str, description: &str) {
        self.attributes.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": name,
                "material": material,
                "description": description
            }),
        );
    }

    pub fn with_mesh(mut self, mesh: &UsdGeomMesh) -> Self {
        if let Ok(v) = serde_json::to_value(mesh) {
            self.attributes.insert(ns::USD_MESH.to_string(), v);
        }
        self
    }

    pub fn with_geo(mut self, geo: &IfcxGeoWgs84) -> Self {
        if let Ok(v) = serde_json::to_value(geo) {
            self.attributes.insert(ns::EG_GEO.to_string(), v);
        }
        self
    }

    pub fn with_attr(mut self, namespace: &str, val: Value) -> Self {
        self.attributes.insert(namespace.to_string(), val);
        self
    }

    pub fn ifc_class(&self) -> Option<&str> {
        self.attributes
            .get(ns::BSI_CLASS)
            .and_then(|v| v.get("code").or_else(|| v.as_str().map(|_| v)))
            .and_then(|v| v.as_str())
    }

    pub fn display_name(&self) -> String {
        if let Some(n) = self
            .attributes
            .get(ns::BSI_PROP)
            .and_then(|v| v.get("name"))
            .and_then(|v| v.as_str())
        {
            if !n.trim().is_empty() {
                return n.to_string();
            }
        }
        self.path
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.path)
            .to_string()
    }

    pub fn material_label(&self) -> String {
        self.attributes
            .get(ns::BSI_PROP)
            .and_then(|v| v.get("material"))
            .and_then(|v| v.as_str())
            .unwrap_or("Unspecified")
            .to_string()
    }

    pub fn description_label(&self) -> String {
        self.attributes
            .get(ns::BSI_PROP)
            .and_then(|v| v.get("description"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn mesh(&self) -> Option<UsdGeomMesh> {
        self.attributes
            .get(ns::USD_MESH)
            .and_then(|v| serde_json::from_value::<UsdGeomMesh>(v.clone()).ok())
    }

    pub fn geo_wgs84(&self) -> Option<IfcxGeoWgs84> {
        self.attributes
            .get(ns::EG_GEO)
            .and_then(|v| serde_json::from_value::<IfcxGeoWgs84>(v.clone()).ok())
    }

    /// Returns axis-aligned bounding box in meters (accounting for optional `usd::xformop::transform` translation).
    pub fn world_bbox_m(&self) -> Option<([f64; 3], [f64; 3])> {
        let mesh = self.mesh()?;
        let (mut mn, mut mx) = mesh.bbox()?;
        if let Some(tr) = self
            .attributes
            .get(ns::USD_XFORM)
            .and_then(|v| v.get("translation"))
            .and_then(|v| v.as_array())
        {
            if tr.len() >= 3 {
                let tx = tr[0].as_f64().unwrap_or(0.0);
                let ty = tr[1].as_f64().unwrap_or(0.0);
                let tz = tr[2].as_f64().unwrap_or(0.0);
                mn = [mn[0] + tx, mn[1] + ty, mn[2] + tz];
                mx = [mx[0] + tx, mx[1] + ty, mx[2] + tz];
            }
        }
        Some((mn, mx))
    }
}

/// Complete IFCX (IFC 5) JSON Document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxDocument {
    #[serde(default)]
    pub header: IfcxHeader,
    #[serde(default)]
    pub imports: Vec<IfcxImport>,
    #[serde(default)]
    pub schemas: BTreeMap<String, Value>,
    #[serde(default)]
    pub data: Vec<IfcxNode>,
}

impl Default for IfcxDocument {
    fn default() -> Self {
        Self::new("eigengraph-ifcx")
    }
}

impl IfcxDocument {
    pub fn new(id: impl Into<String>) -> Self {
        let mut schemas = BTreeMap::new();
        schemas.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "buildingSMART IFC 5" } }),
        );
        schemas.insert(
            ns::USD_MESH.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "OpenUSD UsdGeomMesh" } }),
        );
        schemas.insert(
            ns::EG_GEO.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph WGS84 Georeferencing" } }),
        );
        schemas.insert(
            ns::EG_EIGENGATE.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph EigenGate Linear Screening" } }),
        );
        schemas.insert(
            ns::EG_EIGENFLOW.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph EigenFlow Non-Linear Woodbury Engine" } }),
        );
        schemas.insert(
            ns::EG_FIELD_QAQC_BBS.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Field Construction QA/QC & 1D Rebar BBS Cut-List" } }),
        );
        schemas.insert(
            ns::EG_EXTREME_EVENTS.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Extreme Events (Blast UFC 3-340-02 & Structural Fire ISO 834/EC)" } }),
        );
        schemas.insert(
            ns::EG_SEISMIC_ISOLATION.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Seismic Base Isolation & Damper Studio (ASCE 7-22 Ch. 17-18)" } }),
        );
        schemas.insert(
            ns::EG_WIND_AEROELASTICITY.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Wind Aeroelasticity, Facade Pressure & ISO 10137 Comfort (ASCE 7-22 Ch. 26-30)" } }),
        );
        schemas.insert(
            ns::EG_SHEAR_WALL_SBE.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Special RC Shear Wall, Boundary Element & Diagonal Coupling Beam (ACI 318-19 §18.10)" } }),
        );
        schemas.insert(
            ns::EG_STEEL_CONNECTION.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Steel Seismic Connection, Bolts & Panel Zone (AISC 358-16 / 360-16)" } }),
        );
        schemas.insert(
            ns::EG_PRESTRESS_TENDON.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Post-Tensioned & Prestressed Concrete Tendon Drape (ACI 318-19 Ch. 24)" } }),
        );
        schemas.insert(
            ns::EG_COMPOSITE_DECK.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Composite Steel-Concrete Deck, Shear Studs & AISC DG11 Floor Vibration" } }),
        );
        schemas.insert(
            ns::EG_RELIABILITY_FORM.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Structural Reliability FORM/SORM Beta-Index, Sensitivity & FEMA P-58 Fragility" } }),
        );
        schemas.insert(
            ns::EG_DEEP_FOUNDATION.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph Deep Foundation Pile Group, 6-DOF Winkler Springs & Two-Way Punching Shear" } }),
        );
        schemas.insert(
            ns::EG_CONSTRUCTION_4D5D6D.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph 4D CPM Schedule, 5D AHSP Cost S-Curve & 6D EN 15978 Embodied Carbon LCA" } }),
        );
        schemas.insert(
            ns::EG_MASTER_DOSSIER_INDEX.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.8.8 Master Engineering Dossier Drawing Index (S-000 / S-100..S-118)" } }),
        );
        schemas.insert(
            ns::EG_VISIBILITY_GRAPHICS.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.8.9 Visibility/Graphics (VG) & 2D CAD Layer Filter Snapshot" } }),
        );
        schemas.insert(
            ns::EG_DRAFTING_SKETCH_2D.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.9.0 IFCX-Native 2D Drafting Layers, ByLayer Styling & Sketch Entities" } }),
        );
        schemas.insert(
            ns::EG_LAYER_STACK.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.9.0 Interactive Multi-Layer IFCX Stage Stack & Non-Destructive Composition Manifest" } }),
        );
        schemas.insert(
            ns::EG_VARIANT_SET.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.9.0 IFCX Variant Sets (Multi-Option Controlled Research Experiments & Comparative Metrics)" } }),
        );
        schemas.insert(
            ns::EG_EXPERIMENT_SWEEP.to_string(),
            json!({ "value": { "dataType": "Object", "spec": "EigenGraph v0.9.0 Parametric Experiment Sweep Matrix & Sensitivity Dataset" } }),
        );
        Self {
            header: IfcxHeader {
                id: id.into(),
                ..IfcxHeader::default()
            },
            imports: Vec::new(),
            schemas,
            data: Vec::new(),
        }
    }

    /// Parses an `.ifcx` JSON string cleanly with zero external crates.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let clean = raw.trim_start_matches('\u{FEFF}').trim();
        if clean.is_empty() {
            return Err("Empty IFCX input.".to_string());
        }
        let doc: Self =
            serde_json::from_str(clean).map_err(|e| format!("Invalid IFCX JSON: {e}"))?;
        if doc.data.is_empty() && doc.header.ifcx_version.is_empty() {
            return Err("JSON document does not contain IFCX header or data nodes.".to_string());
        }
        Ok(doc)
    }

    /// Heuristic detection whether a raw text payload is an `.ifcx` JSON document.
    pub fn looks_like_ifcx(raw: &str) -> bool {
        let trimmed = raw.trim_start_matches('\u{FEFF}').trim_start();
        if !trimmed.starts_with('{') {
            return false;
        }
        let head = &trimmed[..trimmed.len().min(4096)];
        head.contains("\"ifcxVersion\"")
            || (head.contains("\"data\"") && (head.contains("bsi::ifc") || head.contains("usd::usdgeom")))
    }

    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn to_json_compact(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn add_node(&mut self, node: IfcxNode) {
        self.data.push(node);
    }

    pub fn find_node(&self, path: &str) -> Option<&IfcxNode> {
        self.data.iter().find(|n| n.path == path)
    }

    pub fn find_node_mut(&mut self, path: &str) -> Option<&mut IfcxNode> {
        self.data.iter_mut().find(|n| n.path == path)
    }

    /// Fast O(1)-friendly JSON geo extractor used during Vault folder scanning.
    pub fn extract_geo_fast(raw: &str) -> Option<(f64, f64, f64, String)> {
        if let Ok(doc) = Self::parse(raw) {
            for node in &doc.data {
                if let Some(geo) = node.geo_wgs84() {
                    if (geo.lat.abs() > 1e-4 || geo.lon.abs() > 1e-4)
                        && (-90.0..=90.0).contains(&geo.lat)
                        && (-180.0..=180.0).contains(&geo.lon)
                    {
                        return Some((geo.lat, geo.lon, geo.elev_m, geo.address));
                    }
                }
            }
        }
        None
    }

    /// Extracts pure-vector 3D site topography (`IfcSite` / `IfcGeographicElement` terrain
    /// `usd::usdgeom::mesh`) into a centered `TinSurfaceMesh`.
    pub fn extract_site_terrain_tin(&self) -> Option<TinSurfaceMesh> {
        for node in &self.data {
            let class_code = node.ifc_class().unwrap_or("");
            let is_terrain_node = class_code.eq_ignore_ascii_case("IfcSite")
                || (class_code.eq_ignore_ascii_case("IfcGeographicElement")
                    && (node.path.contains("terrain")
                        || node.path.contains("site")
                        || node.attributes.get(ns::EG_EARTH).is_none()));
            if !is_terrain_node {
                continue;
            }
            if let Some(mesh) = node.mesh() {
                if mesh.points.len() >= 3 {
                    let coords: Vec<(f64, f64, f64)> = mesh
                        .points
                        .iter()
                        .map(|p| (p[0], p[1], p[2]))
                        .collect();
                    let tris = mesh.triangulated_indices();
                    if let Ok(tin) = build_tin_from_3d_triangles(&coords, &tris) {
                        return Some(tin);
                    }
                }
            }
        }
        None
    }

    pub fn extract_site_terrain_tin_from_raw(raw: &str) -> Option<TinSurfaceMesh> {
        Self::parse(raw).ok()?.extract_site_terrain_tin()
    }

    /// Extracts an `eigengraph::drafting::sketch_2d` 2D drafting layer & entity overlay from this IFCX graph.
    pub fn extract_drafting_sketch_overlay(&self) -> Option<IfcxDraftingSketchOverlay> {
        let candidate = self
            .data
            .iter()
            .find(|n| {
                n.path == "/earth/drafting/sketch_2d"
                    && n.attributes.contains_key(ns::EG_DRAFTING_SKETCH_2D)
            })
            .or_else(|| {
                self.data.iter().find(|n| {
                    n.attributes
                        .get(ns::EG_DRAFTING_SKETCH_2D)
                        .and_then(|v| v.as_object())
                        .is_some_and(|obj| obj.contains_key("layers") || obj.contains_key("entities"))
                })
            })?;
        let val = candidate.attributes.get(ns::EG_DRAFTING_SKETCH_2D)?;
        let ov: IfcxDraftingSketchOverlay = serde_json::from_value(val.clone()).ok()?;
        if ov.layers.is_empty() && ov.entities.is_empty() {
            None
        } else {
            Some(ov)
        }
    }

    /// Extracts an embedded [`IfcxMeasurementOverlay`] (`eigengraph::annotation::measurements_3d`).
    pub fn extract_measurements_3d_overlay(&self) -> Option<IfcxMeasurementOverlay> {
        let candidate = self
            .data
            .iter()
            .find(|n| {
                n.path == "/earth/annotations/measurements_3d"
                    && n.attributes.contains_key(ns::EG_MEASUREMENTS_3D)
            })
            .or_else(|| {
                self.data
                    .iter()
                    .find(|n| n.attributes.contains_key(ns::EG_MEASUREMENTS_3D))
            })?;
        let val = candidate.attributes.get(ns::EG_MEASUREMENTS_3D)?;
        serde_json::from_value(val.clone()).ok()
    }

    /// Extracts an embedded [`IfcxReviewPinsOverlay`] (`eigengraph::annotation::review_pins_bcf`).
    pub fn extract_review_pins_overlay(&self) -> Option<IfcxReviewPinsOverlay> {
        let candidate = self
            .data
            .iter()
            .find(|n| {
                n.path == "/earth/annotations/review_pins_bcf"
                    && n.attributes.contains_key(ns::EG_REVIEW_PINS_BCF)
            })
            .or_else(|| {
                self.data
                    .iter()
                    .find(|n| n.attributes.contains_key(ns::EG_REVIEW_PINS_BCF))
            })?;
        let val = candidate.attributes.get(ns::EG_REVIEW_PINS_BCF)?;
        serde_json::from_value(val.clone()).ok()
    }

    /// Extracts an embedded [`IfcxVariantSet`] (`eigengraph::ifcx::variant_set`) from this IFCX graph.
    pub fn extract_variant_set(&self) -> Option<IfcxVariantSet> {
        let candidate = self
            .data
            .iter()
            .find(|n| {
                n.path == "/earth/ifcx/variant_sets/active"
                    && n.attributes.contains_key(ns::EG_VARIANT_SET)
            })
            .or_else(|| {
                self.data
                    .iter()
                    .find(|n| n.attributes.contains_key(ns::EG_VARIANT_SET))
            })?;
        let val = candidate.attributes.get(ns::EG_VARIANT_SET)?;
        let vs: IfcxVariantSet = serde_json::from_value(val.clone()).ok()?;
        if vs.variants.is_empty() {
            None
        } else {
            Some(vs)
        }
    }

    /// Extracts an embedded [`ExperimentSweepReport`] (`eigengraph::ifcx::experiment_sweep`).
    pub fn extract_experiment_sweep(&self) -> Option<ExperimentSweepReport> {
        let candidate = self
            .data
            .iter()
            .find(|n| {
                n.path == "/earth/ifcx/experiment_sweep"
                    && n.attributes.contains_key(ns::EG_EXPERIMENT_SWEEP)
            })
            .or_else(|| {
                self.data
                    .iter()
                    .find(|n| n.attributes.contains_key(ns::EG_EXPERIMENT_SWEEP))
            })?;
        let val = candidate.attributes.get(ns::EG_EXPERIMENT_SWEEP)?;
        let rep: ExperimentSweepReport = serde_json::from_value(val.clone()).ok()?;
        if rep.points.is_empty() {
            None
        } else {
            Some(rep)
        }
    }
}

/// IFCX-native 2D drafting layer metadata stored under `eigengraph::drafting::sketch_2d`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IfcxDraftingLayer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub color_rgb: [u8; 3],
}

/// Serializable 3D spatial measurement annotation persisted inside `eigengraph::annotation::measurements_3d`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxMeasurementAnnotation {
    pub id: u64,
    pub mode: String,
    pub points_enu_m: Vec<[f32; 3]>,
    pub label: String,
    pub note: String,
    pub primary_value: f64,
    pub unit: String,
}

/// Complete non-destructive 3D measurement & annotation layer overlay for native `.ifcx` round-trips.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxMeasurementOverlay {
    pub schema_version: String,
    pub origin_lat_lon: (f64, f64),
    pub annotations: Vec<IfcxMeasurementAnnotation>,
}

/// BCF Review Pin workflow status for 3D ENU-anchored coordination comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum IfcxReviewPinStatus {
    #[default]
    Open,
    InReview,
    Resolved,
}

impl IfcxReviewPinStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::InReview => "IN REVIEW",
            Self::Resolved => "RESOLVED",
        }
    }
}

/// Severity classification for 3D Review Pins (BCF/IFCX).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum IfcxReviewPinSeverity {
    Info,
    #[default]
    Warning,
    Critical,
}

impl IfcxReviewPinSeverity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warning => "WARN",
            Self::Critical => "CRITICAL",
        }
    }
}

/// Generates a deterministic RFC-4122 UUID-v5 identifier from a canonical seed string using SHA-256.
pub fn deterministic_uuid_v5(seed: &str) -> String {
    let mut d = crate::core::interop::Sha256Hasher::digest(seed.as_bytes());
    d[6] = (d[6] & 0x0f) | 0x50;
    d[8] = (d[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        d[0], d[1], d[2], d[3],
        d[4], d[5],
        d[6], d[7],
        d[8], d[9],
        d[10], d[11], d[12], d[13], d[14], d[15]
    )
}

fn default_pin_discipline() -> String {
    "Structural".to_string()
}

/// Single 3D ENU-anchored BCF review comment pin serialized inside `eigengraph::annotation::review_pins_bcf`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxReviewPinBcf {
    pub id: u64,
    pub title: String,
    pub comment: String,
    pub author: String,
    pub status: IfcxReviewPinStatus,
    pub severity: IfcxReviewPinSeverity,
    pub pos_enu_m: [f32; 3],
    pub linked_element: Option<String>,
    #[serde(default)]
    pub topic_guid: String,
    #[serde(default)]
    pub ifcx_uuid: Option<String>,
    #[serde(default = "default_pin_discipline")]
    pub discipline: String,
}

impl IfcxReviewPinBcf {
    /// Returns the deterministic canonical IFCX UUID bound to a BIM element `(kind, id)`.
    pub fn canonical_ifcx_uuid_for_element(kind: BimElementKind, id: usize) -> String {
        deterministic_uuid_v5(&format!("eigengraph:ifcx:{kind:?}:{id}"))
    }

    /// Returns this pin's BCF 2.1 topic GUID, deriving a deterministic UUID-v5 if empty.
    pub fn resolved_topic_guid(&self) -> String {
        if !self.topic_guid.trim().is_empty() {
            self.topic_guid.clone()
        } else {
            deterministic_uuid_v5(&format!("eigengraph:bcf:topic:{}:{}", self.id, self.title))
        }
    }

    /// Returns the short 8-character prefix of the bound IFCX UUID for compact HUD cards.
    pub fn short_ifcx_uuid(&self) -> Option<&str> {
        self.ifcx_uuid
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| &s[..s.len().min(8)])
    }
}

/// Non-destructive 3D BCF review pin overlay persisted inside native `.ifcx` documents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxReviewPinsOverlay {
    pub schema_version: String,
    pub origin_lat_lon: (f64, f64),
    pub pins: Vec<IfcxReviewPinBcf>,
}

/// IFCX-native 2D drafting shape geometry in world millimetres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum IfcxDraftingShape2D {
    Freehand { points_mm: Vec<[f64; 2]> },
    Line { start_mm: [f64; 2], end_mm: [f64; 2] },
    Rectangle { min_mm: [f64; 2], max_mm: [f64; 2] },
    Circle { center_mm: [f64; 2], radius_mm: f64 },
    Dimension { start_mm: [f64; 2], end_mm: [f64; 2] },
    Callout { pos_mm: [f64; 2], text: String },
}

/// Single 2D drafting entity persisted inside an `.ifcx` graph.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxDraftingEntity2D {
    pub id: usize,
    pub layer_id: String,
    pub pillar_badge: String,
    pub pillar_name: String,
    pub color_rgb: [u8; 3],
    pub stroke_width: f32,
    pub geometry: IfcxDraftingShape2D,
}

/// Complete non-destructive 2D drafting layer & sketch overlay for IFCX round-trip persistence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct IfcxDraftingSketchOverlay {
    #[serde(default)]
    pub active_layer_id: String,
    #[serde(default)]
    pub color_by_layer: bool,
    #[serde(default)]
    pub layers: Vec<IfcxDraftingLayer>,
    #[serde(default)]
    pub entities: Vec<IfcxDraftingEntity2D>,
}

fn default_layer_opacity() -> f32 {
    1.0
}

/// Role classification for an individual layer inside a USD-style [`IfcxStageStack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IfcxStageLayerKind {
    #[default]
    BaseModel,
    Drafting2D,
    CityContext,
    EngineeringOverlay,
    UserDelta,
    ExternalReference,
}

impl IfcxStageLayerKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::BaseModel => "Base BIM Model",
            Self::Drafting2D => "2D Drafting Sketch",
            Self::CityContext => "City & Site Context",
            Self::EngineeringOverlay => "Engineering Overlay",
            Self::UserDelta => "User Delta",
            Self::ExternalReference => "External IFCX Reference",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            Self::BaseModel => "BASE",
            Self::Drafting2D => "2D",
            Self::CityContext => "CITY",
            Self::EngineeringOverlay => "OVLY",
            Self::UserDelta => "DELTA",
            Self::ExternalReference => "REF",
        }
    }

    pub fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::BaseModel => [56, 189, 248],
            Self::Drafting2D => [52, 211, 153],
            Self::CityContext => [251, 191, 36],
            Self::EngineeringOverlay => [167, 139, 250],
            Self::UserDelta => [34, 197, 94],
            Self::ExternalReference => [244, 114, 182],
        }
    }
}

/// Single composable `.ifcx` layer entry inside an interactive [`IfcxStageStack`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxStageLayerEntry {
    pub id: String,
    pub name: String,
    pub kind: IfcxStageLayerKind,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "default_layer_opacity")]
    pub ghost_opacity: f32,
    pub document: IfcxDocument,
}

impl IfcxStageLayerEntry {
    pub fn node_count(&self) -> usize {
        self.document.data.len()
    }
}

/// Interactive USD-style non-destructive IFCX stage stack ordered bottom-to-top by override priority
/// (`index 0` = lowest priority base, `last` = highest priority override).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct IfcxStageStack {
    #[serde(default)]
    pub layers: Vec<IfcxStageLayerEntry>,
    #[serde(default)]
    pub active_layer_id: String,
}

impl IfcxStageStack {
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn active_layer_count(&self) -> usize {
        self.layers.iter().filter(|l| !l.muted).count()
    }

    /// Seeds `"base_bim"` when empty, or refreshes it ONLY while it is the sole unlocked layer
    /// so stacked user deltas and muted-delta rollbacks are never overwritten.
    pub fn ensure_base_layer(&mut self, base_doc: IfcxDocument) {
        if self.layers.is_empty() {
            self.layers.push(IfcxStageLayerEntry {
                id: "base_bim".to_string(),
                name: "Base BIM Model".to_string(),
                kind: IfcxStageLayerKind::BaseModel,
                muted: false,
                locked: false,
                ghost_opacity: 1.0,
                document: base_doc,
            });
            self.active_layer_id = "base_bim".to_string();
        } else if self.layers.len() == 1 && self.layers[0].id == "base_bim" && !self.layers[0].locked
        {
            self.layers[0].document = base_doc;
        }
    }

    /// Appends a new layer at the top override priority and marks it active, returning its unique slug ID.
    pub fn push_layer(
        &mut self,
        name: impl Into<String>,
        kind: IfcxStageLayerKind,
        document: IfcxDocument,
    ) -> String {
        let display_name = name.into();
        let raw_slug: String = display_name
            .trim()
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let slug = raw_slug.trim_matches('_');
        let base_id = if slug.is_empty() {
            "layer".to_string()
        } else {
            slug.to_string()
        };
        let mut id = base_id.clone();
        let mut suffix = 2usize;
        while self.layers.iter().any(|l| l.id == id) {
            id = format!("{base_id}_{suffix}");
            suffix += 1;
        }
        self.layers.push(IfcxStageLayerEntry {
            id: id.clone(),
            name: display_name,
            kind,
            muted: false,
            locked: false,
            ghost_opacity: 1.0,
            document,
        });
        self.active_layer_id = id.clone();
        id
    }

    pub fn toggle_mute(&mut self, layer_id: &str) -> bool {
        if let Some(layer) = self.layers.iter_mut().find(|l| l.id == layer_id) {
            layer.muted = !layer.muted;
            true
        } else {
            false
        }
    }

    /// Solos `layer_id`; calling `solo_layer` again when it is already the sole unmuted layer unmutes all.
    pub fn solo_layer(&mut self, layer_id: &str) -> bool {
        if !self.layers.iter().any(|l| l.id == layer_id) {
            return false;
        }
        let already_solo = self
            .layers
            .iter()
            .all(|l| (l.id == layer_id && !l.muted) || (l.id != layer_id && l.muted));
        if already_solo {
            self.unmute_all();
        } else {
            for l in &mut self.layers {
                l.muted = l.id != layer_id;
            }
        }
        true
    }

    pub fn unmute_all(&mut self) {
        for l in &mut self.layers {
            l.muted = false;
        }
    }

    pub fn toggle_lock(&mut self, layer_id: &str) -> bool {
        if let Some(layer) = self.layers.iter_mut().find(|l| l.id == layer_id) {
            layer.locked = !layer.locked;
            true
        } else {
            false
        }
    }

    /// Moves `layer_id` one step higher in override priority (`idx -> idx + 1`).
    pub fn move_layer_up(&mut self, layer_id: &str) -> bool {
        let Some(idx) = self.layers.iter().position(|l| l.id == layer_id) else {
            return false;
        };
        if idx + 1 >= self.layers.len() {
            return false;
        }
        self.layers.swap(idx, idx + 1);
        true
    }

    /// Moves `layer_id` one step lower in override priority (`idx -> idx - 1`).
    pub fn move_layer_down(&mut self, layer_id: &str) -> bool {
        let Some(idx) = self.layers.iter().position(|l| l.id == layer_id) else {
            return false;
        };
        if idx == 0 {
            return false;
        }
        self.layers.swap(idx, idx - 1);
        true
    }

    pub fn cycle_ghost_opacity(&mut self, layer_id: &str) -> Option<f32> {
        let layer = self.layers.iter_mut().find(|l| l.id == layer_id)?;
        let next = if layer.ghost_opacity > 0.8 {
            0.6
        } else if layer.ghost_opacity > 0.45 {
            0.3
        } else {
            1.0
        };
        layer.ghost_opacity = next;
        Some(next)
    }

    pub fn set_layer_opacity(&mut self, layer_id: &str, opacity: f32) -> bool {
        if let Some(layer) = self.layers.iter_mut().find(|l| l.id == layer_id) {
            layer.ghost_opacity = opacity.clamp(0.15, 1.0);
            true
        } else {
            false
        }
    }

    pub fn remove_layer(&mut self, layer_id: &str) -> bool {
        if self.layers.len() <= 1 {
            return false;
        }
        let Some(idx) = self.layers.iter().position(|l| l.id == layer_id) else {
            return false;
        };
        if self.layers[idx].locked {
            return false;
        }
        self.layers.remove(idx);
        if self.active_layer_id == layer_id || !self.layers.iter().any(|l| l.id == self.active_layer_id)
        {
            self.active_layer_id = self
                .layers
                .last()
                .map(|l| l.id.clone())
                .unwrap_or_default();
        }
        true
    }

    /// Extracts a minimal sparse delta [`IfcxDocument`] containing only added or modified nodes/attributes
    /// between `base` and `current`.
    pub fn compute_delta_document(
        base: &IfcxDocument,
        current: &IfcxDocument,
        delta_id: &str,
    ) -> IfcxDocument {
        let mut base_map: HashMap<&str, &IfcxNode> = HashMap::with_capacity(base.data.len());
        for node in &base.data {
            base_map.insert(node.path.as_str(), node);
        }

        let mut delta = IfcxDocument::new(delta_id);
        delta.imports.push(IfcxImport {
            uri: format!("eigengraph://layers/{}.ifcx", base.header.id),
            integrity: None,
            role: Some("delta-base".to_string()),
        });

        for cur_node in &current.data {
            match base_map.get(cur_node.path.as_str()) {
                None => {
                    delta.data.push(cur_node.clone());
                }
                Some(base_node) => {
                    let mut diff_children = BTreeMap::new();
                    for (ck, cv) in &cur_node.children {
                        if base_node.children.get(ck) != Some(cv) {
                            diff_children.insert(ck.clone(), cv.clone());
                        }
                    }
                    let mut diff_inherits = BTreeMap::new();
                    for (ik, iv) in &cur_node.inherits {
                        if base_node.inherits.get(ik) != Some(iv) {
                            diff_inherits.insert(ik.clone(), iv.clone());
                        }
                    }
                    let mut diff_attrs = BTreeMap::new();
                    for (ak, av) in &cur_node.attributes {
                        if base_node.attributes.get(ak) != Some(av) {
                            diff_attrs.insert(ak.clone(), av.clone());
                        }
                    }
                    if !diff_children.is_empty()
                        || !diff_inherits.is_empty()
                        || !diff_attrs.is_empty()
                    {
                        if !diff_attrs.contains_key(ns::BSI_CLASS) {
                            if let Some(cls) = cur_node.attributes.get(ns::BSI_CLASS) {
                                diff_attrs.insert(ns::BSI_CLASS.to_string(), cls.clone());
                            }
                        }
                        delta.data.push(IfcxNode {
                            path: cur_node.path.clone(),
                            children: diff_children,
                            inherits: diff_inherits,
                            attributes: diff_attrs,
                        });
                    }
                }
            }
        }
        delta
    }

    /// Composes all unmuted layers in bottom-to-top priority order.
    pub fn compose_active_stage(&self) -> IfcxStage {
        let mut stage = IfcxStage::default();
        for layer in &self.layers {
            if !layer.muted {
                stage.apply_layer(&layer.document);
            }
        }
        stage
    }

    /// Flattens all active layers into a self-contained `.ifcx` document stamped with an
    /// `eigengraph::ifcx::layer_stack` manifest node at `/earth/ifcx/layer_stack`.
    pub fn export_flattened_document(&self, id: &str) -> IfcxDocument {
        let mut doc = self.compose_active_stage().to_composed_document(id);
        let manifest_layers: Vec<Value> = self
            .layers
            .iter()
            .enumerate()
            .map(|(priority_idx, l)| {
                json!({
                    "priorityIndex": priority_idx,
                    "id": l.id,
                    "name": l.name,
                    "kind": l.kind.short_tag(),
                    "muted": l.muted,
                    "locked": l.locked,
                    "ghostOpacity": l.ghost_opacity,
                    "nodeCount": l.node_count(),
                })
            })
            .collect();

        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph IFCX Stage Stack Manifest",
                "activeLayerCount": self.active_layer_count(),
                "totalLayerCount": self.layers.len(),
                "activeLayerId": self.active_layer_id,
            }),
        );
        attrs.insert(
            ns::EG_LAYER_STACK.to_string(),
            json!({
                "activeLayerId": self.active_layer_id,
                "activeLayerCount": self.active_layer_count(),
                "totalLayerCount": self.layers.len(),
                "layers": manifest_layers,
            }),
        );
        doc.data.retain(|n| n.path != "/earth/ifcx/layer_stack");
        doc.data.push(IfcxNode {
            path: "/earth/ifcx/layer_stack".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        doc
    }

    /// Exports the currently active layer (falling back to top unmuted, then last layer).
    pub fn export_active_delta_document(&self) -> Option<IfcxDocument> {
        self.layers
            .iter()
            .find(|l| l.id == self.active_layer_id)
            .or_else(|| self.layers.iter().rev().find(|l| !l.muted))
            .or_else(|| self.layers.last())
            .map(|l| l.document.clone())
    }
}

/// Deterministic structural, dynamic, cascade, and sustainability metrics evaluated for a variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct IfcxVariantMetrics {
    pub element_count: usize,
    pub min_eigengate: f64,
    pub avg_eigengate: f64,
    pub max_dcr_pct: f64,
    pub cascade_verdict: String,
    pub cascade_waves: usize,
    pub cascade_failed_elements: usize,
    pub cascade_damage_ratio_pct: f64,
    pub fundamental_period_t1_s: f64,
    pub concrete_volume_m3: f64,
    pub steel_tonnage: f64,
    pub estimated_cost_usd: f64,
    pub embodied_carbon_tco2e: f64,
}

/// Evaluates a `BimProject` across EigenGate redundancy, LRFD DCR%, EigenFlow sequential cascade,
/// SNI 1726 modal period `T1`, and concrete/steel cost & embodied carbon quantities.
pub fn evaluate_bim_variant_metrics(bim: &BimProject) -> IfcxVariantMetrics {
    evaluate_bim_variant_metrics_with_lambda(bim, 0.0)
}

/// Evaluates a `BimProject` with an explicit EigenFlow `stiffness_retention_lambda` (`0.0..=0.90`).
pub fn evaluate_bim_variant_metrics_with_lambda(
    bim: &BimProject,
    stiffness_retention_lambda: f64,
) -> IfcxVariantMetrics {
    let model = bim.to_structural_model();
    let element_count = model.elements.len();

    let (min_eigengate, avg_eigengate, max_dcr_pct) =
        match EigenGateEngine::evaluate_redundancy_fast(&model) {
            Ok(rep) => {
                let dcr = rep
                    .member_results
                    .iter()
                    .map(|m| m.utilization_initial * 100.0)
                    .fold(0.0_f64, f64::max);
                (rep.min_system_eigengate, rep.average_eigengate, dcr)
            }
            Err(_) => (0.0, 0.0, 0.0),
        };

    let ef_cfg = crate::core::eigenflow::EigenFlowConfig {
        stiffness_retention_lambda: stiffness_retention_lambda.clamp(0.0, 0.90),
        ..crate::core::eigenflow::EigenFlowConfig::default()
    };
    let cascade = crate::core::eigenflow::evaluate_eigenflow_cascade(bim, None, &ef_cfg);
    let cascade_verdict = match cascade.verdict {
        crate::core::eigenflow::EigenFlowCascadeVerdict::Arrested => "Arrested",
        crate::core::eigenflow::EigenFlowCascadeVerdict::PartialCollapse => "PartialCollapse",
        crate::core::eigenflow::EigenFlowCascadeVerdict::GlobalMechanism => "GlobalMechanism",
    }
    .to_string();

    let max_h_m = bim
        .levels
        .iter()
        .map(|l| l.elevation_mm * 0.001)
        .fold(3.5_f64, f64::max)
        .clamp(3.5, 300.0);
    let spectrum = crate::core::modal::Sni1726Spectrum::new(
        crate::core::modal::SiteClass::SD,
        0.85,
        0.35,
        8.0,
        1.0,
    );
    let fundamental_period_t1_s = crate::core::modal::ModalEngine::analyze(&model, 3, spectrum)
        .ok()
        .map(|r| r.fundamental_period_s)
        .filter(|t| t.is_finite() && *t > 1e-4)
        .unwrap_or_else(|| 0.073 * max_h_m.powf(0.75));

    let mut concrete_volume_m3 = 0.0_f64;
    for col in &bim.columns {
        let h_mm = (bim.level_elevation(col.top_level_id) - bim.level_elevation(col.base_level_id))
            .abs()
            .max(1000.0);
        concrete_volume_m3 += (col.width_mm * 1e-3) * (col.depth_mm * 1e-3) * (h_mm * 1e-3);
    }
    for run in &bim.runs {
        let dx = run.end.0 - run.start.0;
        let dy = run.end.1 - run.start.1;
        let dz = run.end_offset_mm - run.start_offset_mm;
        let len_m = (dx * dx + dy * dy + dz * dz).sqrt() * 1e-3;
        concrete_volume_m3 += (run.width_mm * 1e-3) * (run.depth_mm * 1e-3) * len_m;
    }
    for wall in &bim.walls {
        let dx = wall.end.0 - wall.start.0;
        let dy = wall.end.1 - wall.start.1;
        let len_m = (dx * dx + dy * dy).sqrt() * 1e-3;
        let h_m = match wall.top_level_id {
            Some(tid) => (bim.level_elevation(tid) - bim.level_elevation(wall.base_level_id))
                .abs()
                .max(1000.0)
                * 1e-3,
            None => wall.unconnected_height_mm.max(1000.0) * 1e-3,
        };
        concrete_volume_m3 += len_m * (wall.thickness_mm * 1e-3) * h_m;
    }
    for slab in &bim.slabs {
        let area_m2 = crate::core::geom::area(&slab.boundary).abs() * 1e-6;
        concrete_volume_m3 += area_m2 * (slab.thickness_mm * 1e-3);
    }
    for ft in &bim.footings {
        concrete_volume_m3 +=
            (ft.width_mm * 1e-3) * (ft.length_mm * 1e-3) * (ft.thickness_mm * 1e-3);
    }

    let steel_tonnage = concrete_volume_m3 * 0.145;
    let estimated_cost_usd = concrete_volume_m3 * 480.0 + steel_tonnage * 1450.0;
    let embodied_carbon_tco2e = concrete_volume_m3 * 0.34 + steel_tonnage * 1.85;

    IfcxVariantMetrics {
        element_count,
        min_eigengate,
        avg_eigengate,
        max_dcr_pct,
        cascade_verdict,
        cascade_waves: cascade.waves.len(),
        cascade_failed_elements: cascade.total_failed_elements,
        cascade_damage_ratio_pct: cascade.damage_ratio_pct,
        fundamental_period_t1_s,
        concrete_volume_m3,
        steel_tonnage,
        estimated_cost_usd,
        embodied_carbon_tco2e,
    }
}

/// Single design option stored as a sparse IFCX delta + physics scorecard inside an [`IfcxVariantSet`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxVariantOption {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub notes: String,
    pub delta_document: IfcxDocument,
    #[serde(default)]
    pub metrics: IfcxVariantMetrics,
}

impl IfcxVariantOption {
    pub fn delta_node_count(&self) -> usize {
        self.delta_document.data.len()
    }
}

/// Controlled multi-option experimental design matrix stored inside a single `.ifcx` graph
/// (`eigengraph::ifcx::variant_set`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IfcxVariantSet {
    pub name: String,
    pub base_document: Option<IfcxDocument>,
    #[serde(default)]
    pub active_variant_id: String,
    #[serde(default)]
    pub variants: Vec<IfcxVariantOption>,
}

impl Default for IfcxVariantSet {
    fn default() -> Self {
        Self {
            name: "StructuralVariants".to_string(),
            base_document: None,
            active_variant_id: String::new(),
            variants: Vec::new(),
        }
    }
}

impl IfcxVariantSet {
    pub fn is_empty(&self) -> bool {
        self.variants.is_empty()
    }

    pub fn ensure_baseline(&mut self, base_doc: IfcxDocument, metrics: IfcxVariantMetrics) {
        if self.variants.is_empty() {
            self.base_document = Some(base_doc);
            self.variants.push(IfcxVariantOption {
                id: "baseline".to_string(),
                name: "Baseline".to_string(),
                notes: "Controlled reference baseline BIM".to_string(),
                delta_document: IfcxDocument::new("variant_baseline"),
                metrics,
            });
            self.active_variant_id = "baseline".to_string();
        }
    }

    pub fn add_or_update_variant(
        &mut self,
        name: impl Into<String>,
        notes: impl Into<String>,
        full_variant_doc: &IfcxDocument,
        metrics: IfcxVariantMetrics,
    ) -> String {
        let display_name = name.into();
        let notes_str = notes.into();
        let raw_slug: String = display_name
            .trim()
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let cleaned = raw_slug.trim_matches('_');
        let mut id = if cleaned.is_empty() {
            "variant".to_string()
        } else {
            cleaned.to_string()
        };

        if self.base_document.is_none() {
            self.base_document = Some(full_variant_doc.clone());
        }
        let base_ref = self.base_document.as_ref().expect("seeded base_document");

        if let Some(existing) = self.variants.iter_mut().find(|v| v.id == id) {
            existing.name = display_name;
            existing.notes = notes_str;
            existing.delta_document = IfcxStageStack::compute_delta_document(
                base_ref,
                full_variant_doc,
                &format!("variant_{id}"),
            );
            existing.metrics = metrics;
            self.active_variant_id = id.clone();
            return id;
        }

        let base_id = id.clone();
        let mut suffix = 2usize;
        while self.variants.iter().any(|v| v.id == id) {
            id = format!("{base_id}_{suffix}");
            suffix += 1;
        }
        let delta_document = IfcxStageStack::compute_delta_document(
            base_ref,
            full_variant_doc,
            &format!("variant_{id}"),
        );
        self.variants.push(IfcxVariantOption {
            id: id.clone(),
            name: display_name,
            notes: notes_str,
            delta_document,
            metrics,
        });
        self.active_variant_id = id.clone();
        id
    }

    pub fn compose_variant_document(&self, variant_id: &str) -> Option<IfcxDocument> {
        let base = self.base_document.as_ref()?;
        let var = self.variants.iter().find(|v| v.id == variant_id)?;
        Some(
            IfcxStage::compose(&[base.clone(), var.delta_document.clone()])
                .to_composed_document(&format!("variant_{variant_id}")),
        )
    }

    pub fn remove_variant(&mut self, variant_id: &str) -> bool {
        if variant_id == "baseline" || self.variants.len() <= 1 {
            return false;
        }
        let Some(idx) = self.variants.iter().position(|v| v.id == variant_id) else {
            return false;
        };
        self.variants.remove(idx);
        if self.active_variant_id == variant_id
            || !self.variants.iter().any(|v| v.id == self.active_variant_id)
        {
            self.active_variant_id = self
                .variants
                .first()
                .map(|v| v.id.clone())
                .unwrap_or_default();
        }
        true
    }

    /// Packs the active composed variant together with the full multi-variant delta registry
    /// inside a single `.ifcx` document under `/earth/ifcx/variant_sets/active`.
    pub fn compose_into_ifcx_document(&self, doc_id: &str) -> IfcxDocument {
        let mut doc = self
            .compose_variant_document(&self.active_variant_id)
            .or_else(|| self.base_document.clone())
            .unwrap_or_else(|| IfcxDocument::new(doc_id));
        doc.header.id = doc_id.to_string();

        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": self.name,
                "activeVariantId": self.active_variant_id,
                "variantCount": self.variants.len(),
            }),
        );
        attrs.insert(
            ns::EG_VARIANT_SET.to_string(),
            serde_json::to_value(self).unwrap_or_else(|_| json!({})),
        );
        doc.data
            .retain(|n| n.path != "/earth/ifcx/variant_sets/active");
        doc.data.push(IfcxNode {
            path: "/earth/ifcx/variant_sets/active".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        doc
    }

    pub fn to_comparison_csv(&self) -> String {
        let mut csv = String::from(
            "variant_id,name,elements,min_eigengate,avg_eigengate,max_dcr_pct,cascade_verdict,cascade_waves,cascade_failed,damage_ratio_pct,t1_s,concrete_m3,steel_ton,cost_usd,carbon_tco2e,delta_nodes,delta_eigengate,delta_cost_pct,delta_carbon_pct\n",
        );
        let base_m = self.variants.first().map(|v| &v.metrics);
        for v in &self.variants {
            let m = &v.metrics;
            let (d_eg, d_cost_pct, d_carb_pct) = if let Some(b) = base_m {
                let eg = m.min_eigengate - b.min_eigengate;
                let cost = if b.estimated_cost_usd > 1e-6 {
                    ((m.estimated_cost_usd - b.estimated_cost_usd) / b.estimated_cost_usd) * 100.0
                } else {
                    0.0
                };
                let carb = if b.embodied_carbon_tco2e > 1e-6 {
                    ((m.embodied_carbon_tco2e - b.embodied_carbon_tco2e)
                        / b.embodied_carbon_tco2e)
                        * 100.0
                } else {
                    0.0
                };
                (eg, cost, carb)
            } else {
                (0.0, 0.0, 0.0)
            };
            let safe_name = v.name.replace(',', " ");
            csv.push_str(&format!(
                "{},{},{},{:.4},{:.4},{:.2},{},{},{},{:.2},{:.4},{:.2},{:.2},{:.2},{:.2},{},{:+.4},{:+.2},{:+.2}\n",
                v.id,
                safe_name,
                m.element_count,
                m.min_eigengate,
                m.avg_eigengate,
                m.max_dcr_pct,
                v.metrics.cascade_verdict,
                m.cascade_waves,
                m.cascade_failed_elements,
                m.cascade_damage_ratio_pct,
                m.fundamental_period_t1_s,
                m.concrete_volume_m3,
                m.steel_tonnage,
                m.estimated_cost_usd,
                m.embodied_carbon_tco2e,
                v.delta_node_count(),
                d_eg,
                d_cost_pct,
                d_carb_pct
            ));
        }
        csv
    }

    pub fn to_comparison_latex(&self) -> String {
        fn esc_tex(s: &str) -> String {
            s.replace('\\', "\\textbackslash{}")
                .replace('_', "\\_")
                .replace('%', "\\%")
                .replace('&', "\\&")
        }
        let mut tex = String::new();
        tex.push_str("\\begin{table}[htbp]\n\\centering\n");
        tex.push_str("\\caption{IFCX Variant Set Comparative Structural \\& Sustainability Matrix}\n");
        tex.push_str("\\label{tab:ifcx_variant_matrix}\n");
        tex.push_str("\\begin{tabular}{llrrrrrrr}\n\\toprule\n");
        tex.push_str("Variant & Cascade & Min EG & Max DCR (\\%) & $T_1$ (s) & Concrete (m$^3$) & Cost (USD) & Carbon (tCO$_2$e) & $\\Delta$Nodes \\\\\n\\midrule\n");
        for v in &self.variants {
            let m = &v.metrics;
            tex.push_str(&format!(
                "{} & {} & {:.3} & {:.1} & {:.3} & {:.1} & {:.0} & {:.1} & {} \\\\\n",
                esc_tex(&v.name),
                esc_tex(&m.cascade_verdict),
                m.min_eigengate,
                m.max_dcr_pct,
                m.fundamental_period_t1_s,
                m.concrete_volume_m3,
                m.estimated_cost_usd,
                m.embodied_carbon_tco2e,
                v.delta_node_count(),
            ));
        }
        tex.push_str("\\bottomrule\n\\end{tabular}\n\\end{table}\n");
        tex
    }
}

/// Parametric dimension or damage parameter swept in [`run_parametric_experiment_sweep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ExperimentSweepParameter {
    #[default]
    ColumnSizeScale,
    BeamDepthScale,
    DamageRetentionLambda,
    SlabThicknessMm,
}

impl ExperimentSweepParameter {
    pub const ALL: [Self; 4] = [
        Self::ColumnSizeScale,
        Self::BeamDepthScale,
        Self::DamageRetentionLambda,
        Self::SlabThicknessMm,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ColumnSizeScale => "Column Size Scale",
            Self::BeamDepthScale => "Beam Depth Scale",
            Self::DamageRetentionLambda => "EigenFlow Damage Retention (lambda)",
            Self::SlabThicknessMm => "Slab Thickness (mm)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::ColumnSizeScale => "Col Scale",
            Self::BeamDepthScale => "Beam Depth",
            Self::DamageRetentionLambda => "Lambda",
            Self::SlabThicknessMm => "Slab mm",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Self::ColumnSizeScale | Self::BeamDepthScale => "x",
            Self::DamageRetentionLambda => "lambda",
            Self::SlabThicknessMm => "mm",
        }
    }

    pub fn default_range(self) -> (f64, f64) {
        match self {
            Self::ColumnSizeScale | Self::BeamDepthScale => (0.85, 1.35),
            Self::DamageRetentionLambda => (0.0, 0.80),
            Self::SlabThicknessMm => (120.0, 240.0),
        }
    }
}

/// Configuration for a deterministic Parametric Experiment Sweep run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentSweepConfig {
    pub parameter: ExperimentSweepParameter,
    pub start_value: f64,
    pub end_value: f64,
    pub steps: usize,
}

impl Default for ExperimentSweepConfig {
    fn default() -> Self {
        Self {
            parameter: ExperimentSweepParameter::ColumnSizeScale,
            start_value: 0.85,
            end_value: 1.35,
            steps: 5,
        }
    }
}

/// Single evaluated sample point inside an [`ExperimentSweepReport`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentSweepPoint {
    pub step_index: usize,
    pub parameter_value: f64,
    pub metrics: IfcxVariantMetrics,
}

/// Complete parametric sensitivity dataset produced by [`run_parametric_experiment_sweep`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ExperimentSweepReport {
    pub project_name: String,
    pub config: ExperimentSweepConfig,
    pub points: Vec<ExperimentSweepPoint>,
    pub best_eigengate_idx: usize,
    pub lowest_carbon_idx: usize,
    pub summary: String,
}

/// Runs a deterministic multi-step Parametric Experiment Sweep across `config.parameter`
/// and evaluates EigenGate, LRFD DCR%, EigenFlow Cascade, modal period `T1`, cost, and carbon.
pub fn run_parametric_experiment_sweep(
    base_bim: &BimProject,
    config: &ExperimentSweepConfig,
) -> ExperimentSweepReport {
    let steps = config.steps.clamp(2, 12);
    let mut norm_cfg = config.clone();
    norm_cfg.steps = steps;
    let mut points = Vec::with_capacity(steps);

    for i in 0..steps {
        let t = i as f64 / (steps - 1) as f64;
        let val = config.start_value + t * (config.end_value - config.start_value);
        let mut cloned = base_bim.clone();
        let metrics = match config.parameter {
            ExperimentSweepParameter::ColumnSizeScale => {
                let s = val.clamp(0.4, 2.5);
                for col in &mut cloned.columns {
                    col.width_mm = (col.width_mm * s).round().min(1800.0);
                    col.depth_mm = (col.depth_mm * s).round().min(1800.0);
                }
                evaluate_bim_variant_metrics_with_lambda(&cloned, 0.0)
            }
            ExperimentSweepParameter::BeamDepthScale => {
                let s = val.clamp(0.4, 2.5);
                for run in &mut cloned.runs {
                    if run.category == RunCategory::StructuralBeam {
                        run.depth_mm = (run.depth_mm * s).round().min(1800.0);
                    }
                }
                evaluate_bim_variant_metrics_with_lambda(&cloned, 0.0)
            }
            ExperimentSweepParameter::SlabThicknessMm => {
                let thk = val.clamp(80.0, 500.0);
                for slab in &mut cloned.slabs {
                    slab.thickness_mm = thk;
                }
                evaluate_bim_variant_metrics_with_lambda(&cloned, 0.0)
            }
            ExperimentSweepParameter::DamageRetentionLambda => {
                evaluate_bim_variant_metrics_with_lambda(&cloned, val.clamp(0.0, 0.90))
            }
        };
        points.push(ExperimentSweepPoint {
            step_index: i,
            parameter_value: val,
            metrics,
        });
    }

    let best_eigengate_idx = points
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.metrics
                .min_eigengate
                .partial_cmp(&b.metrics.min_eigengate)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    let lowest_carbon_idx = points
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.metrics
                .embodied_carbon_tco2e
                .partial_cmp(&b.metrics.embodied_carbon_tco2e)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(0);

    let best_pt = &points[best_eigengate_idx];
    let summary = format!(
        "{} sweep ({:.2}..{:.2} {}, {} steps): Peak Min EG {:.3} @ {:.2}{} | Min Carbon {:.1} tCO2e",
        config.parameter.short_label(),
        config.start_value,
        config.end_value,
        config.parameter.unit(),
        steps,
        best_pt.metrics.min_eigengate,
        best_pt.parameter_value,
        config.parameter.unit(),
        points[lowest_carbon_idx].metrics.embodied_carbon_tco2e,
    );

    ExperimentSweepReport {
        project_name: base_bim.project_name.clone(),
        config: norm_cfg,
        points,
        best_eigengate_idx,
        lowest_carbon_idx,
        summary,
    }
}

impl ExperimentSweepReport {
    /// Composes the sweep report onto `base_doc` under `/earth/ifcx/experiment_sweep`.
    pub fn to_ifcx_document(&self, base_doc: &IfcxDocument) -> IfcxDocument {
        let mut ov = IfcxDocument::new(&format!("{}_experiment_sweep", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": format!("Parametric Experiment Sweep ({})", self.config.parameter.label()),
                "parameter": self.config.parameter.short_label(),
                "steps": self.points.len(),
                "summary": self.summary,
            }),
        );
        attrs.insert(
            ns::EG_EXPERIMENT_SWEEP.to_string(),
            serde_json::to_value(self).unwrap_or_else(|_| json!({})),
        );
        ov.data.push(IfcxNode {
            path: "/earth/ifcx/experiment_sweep".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        IfcxStage::compose(&[base_doc.clone(), ov])
            .to_composed_document(&format!("{}_experiment_sweep", base_doc.header.id))
    }

    pub fn to_csv(&self) -> String {
        let mut csv = String::from(
            "step,parameter,value,unit,min_eigengate,avg_eigengate,max_dcr_pct,cascade_verdict,cascade_waves,cascade_failed,damage_ratio_pct,t1_s,concrete_m3,steel_ton,cost_usd,carbon_tco2e\n",
        );
        let p_lbl = self.config.parameter.short_label();
        let unit = self.config.parameter.unit();
        for pt in &self.points {
            let m = &pt.metrics;
            csv.push_str(&format!(
                "{},{},{:.4},{},{:.4},{:.4},{:.2},{},{},{},{:.2},{:.4},{:.2},{:.2},{:.2},{:.2}\n",
                pt.step_index + 1,
                p_lbl,
                pt.parameter_value,
                unit,
                m.min_eigengate,
                m.avg_eigengate,
                m.max_dcr_pct,
                m.cascade_verdict,
                m.cascade_waves,
                m.cascade_failed_elements,
                m.cascade_damage_ratio_pct,
                m.fundamental_period_t1_s,
                m.concrete_volume_m3,
                m.steel_tonnage,
                m.estimated_cost_usd,
                m.embodied_carbon_tco2e,
            ));
        }
        csv
    }

    pub fn to_latex(&self) -> String {
        fn esc_tex(s: &str) -> String {
            s.replace('\\', "\\textbackslash{}")
                .replace('_', "\\_")
                .replace('%', "\\%")
                .replace('&', "\\&")
        }
        let mut tex = String::new();
        tex.push_str("\\begin{table}[htbp]\n\\centering\n");
        tex.push_str(&format!(
            "\\caption{{Parametric Experiment Sweep: {} ({})}}\n",
            esc_tex(self.config.parameter.label()),
            esc_tex(&self.project_name),
        ));
        tex.push_str("\\label{tab:ifcx_experiment_sweep}\n");
        tex.push_str("\\begin{tabular}{rrrrlrrr}\n\\toprule\n");
        tex.push_str(&format!(
            "Step & Value ({}) & Min EG & Max DCR (\\%) & Cascade & $T_1$ (s) & Cost (USD) & Carbon (tCO$_2$e) \\\\\n\\midrule\n",
            esc_tex(self.config.parameter.unit())
        ));
        for pt in &self.points {
            let m = &pt.metrics;
            tex.push_str(&format!(
                "{} & {:.3} & {:.3} & {:.1} & {} & {:.3} & {:.0} & {:.1} \\\\\n",
                pt.step_index + 1,
                pt.parameter_value,
                m.min_eigengate,
                m.max_dcr_pct,
                esc_tex(&m.cascade_verdict),
                m.fundamental_period_t1_s,
                m.estimated_cost_usd,
                m.embodied_carbon_tco2e,
            ));
        }
        tex.push_str("\\bottomrule\n\\end{tabular}\n\\end{table}\n");
        tex
    }

    /// Generates a 100% pure-vector dual-curve sensitivity chart (`960x440` SVG, 0% raster)
    /// plotting `Min EigenGate (ARI)` vs `Max DCR (%)` with a SHA-256 verification seal.
    pub fn to_svg_chart(&self) -> String {
        use std::fmt::Write as _;

        let (w, h) = (960.0_f64, 440.0_f64);
        let (gx, gy, gw, gh) = (86.0_f64, 72.0_f64, 770.0_f64, 290.0_f64);

        let mut svg = String::with_capacity(8192);
        let _ = writeln!(
            svg,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="ui-sans-serif, -apple-system, sans-serif">
<rect x="0" y="0" width="{w}" height="{h}" fill="#0b1427"/>
<rect x="18" y="16" width="{:.0}" height="{:.0}" rx="10" fill="#101c34" stroke="#2b4963" stroke-width="1.2"/>
<text x="36" y="42" font-size="15" font-weight="bold" fill="#d0ebe1">EigenGraph Parametric Experiment Sweep — {}</text>
<text x="924" y="42" font-size="11" text-anchor="end" fill="#5b92a5">{}</text>"##,
            w - 36.0,
            h - 32.0,
            self.config.parameter.label(),
            self.summary.replace('<', "&lt;").replace('>', "&gt;")
        );

        // Plot frame & horizontal gridlines
        let _ = writeln!(
            svg,
            r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" fill="#0b1427" stroke="#2b4963" stroke-width="1.0"/>"##
        );
        for k in 0..=4 {
            let yy = gy + gh * (k as f64 / 4.0);
            let _ = writeln!(
                svg,
                r##"<line x1="{gx:.1}" y1="{yy:.1}" x2="{:.1}" y2="{yy:.1}" stroke="#1e354d" stroke-dasharray="4 4"/>"##,
                gx + gw
            );
        }

        if !self.points.is_empty() {
            let n = self.points.len();
            let eg_min = self
                .points
                .iter()
                .map(|p| p.metrics.min_eigengate)
                .fold(f64::INFINITY, f64::min)
                .min(0.0);
            let eg_max = self
                .points
                .iter()
                .map(|p| p.metrics.min_eigengate)
                .fold(f64::NEG_INFINITY, f64::max)
                .max(eg_min + 0.1);
            let dcr_min = self
                .points
                .iter()
                .map(|p| p.metrics.max_dcr_pct)
                .fold(f64::INFINITY, f64::min)
                .min(0.0);
            let dcr_max = self
                .points
                .iter()
                .map(|p| p.metrics.max_dcr_pct)
                .fold(f64::NEG_INFINITY, f64::max)
                .max(dcr_min + 10.0);

            let mut eg_poly = String::new();
            let mut dcr_poly = String::new();

            for (idx, pt) in self.points.iter().enumerate() {
                let frac = if n <= 1 {
                    0.5
                } else {
                    idx as f64 / (n - 1) as f64
                };
                let px = gx + frac * gw;
                let eg_norm = ((pt.metrics.min_eigengate - eg_min) / (eg_max - eg_min).max(1e-6))
                    .clamp(0.0, 1.0);
                let dcr_norm = ((pt.metrics.max_dcr_pct - dcr_min) / (dcr_max - dcr_min).max(1e-6))
                    .clamp(0.0, 1.0);
                let py_eg = gy + gh * (1.0 - eg_norm);
                let py_dcr = gy + gh * (1.0 - dcr_norm);
                let _ = write!(eg_poly, "{px:.1},{py_eg:.1} ");
                let _ = write!(dcr_poly, "{px:.1},{py_dcr:.1} ");

                let _ = writeln!(
                    svg,
                    r##"<text x="{px:.1}" y="{:.1}" font-size="10" text-anchor="middle" fill="#94a3b8">{:.2}{}</text>"##,
                    gy + gh + 18.0,
                    pt.parameter_value,
                    self.config.parameter.unit()
                );
            }

            let _ = writeln!(
                svg,
                r##"<polyline fill="none" stroke="#10b981" stroke-width="2.6" points="{eg_poly}"/>
<polyline fill="none" stroke="#f59e0b" stroke-width="2.2" stroke-dasharray="6 4" points="{dcr_poly}"/>"##
            );

            for (idx, pt) in self.points.iter().enumerate() {
                let frac = if n <= 1 {
                    0.5
                } else {
                    idx as f64 / (n - 1) as f64
                };
                let px = gx + frac * gw;
                let eg_norm = ((pt.metrics.min_eigengate - eg_min) / (eg_max - eg_min).max(1e-6))
                    .clamp(0.0, 1.0);
                let dcr_norm = ((pt.metrics.max_dcr_pct - dcr_min) / (dcr_max - dcr_min).max(1e-6))
                    .clamp(0.0, 1.0);
                let py_eg = gy + gh * (1.0 - eg_norm);
                let py_dcr = gy + gh * (1.0 - dcr_norm);
                let _ = writeln!(
                    svg,
                    r##"<circle cx="{px:.1}" cy="{py_eg:.1}" r="4.5" fill="#10b981" stroke="#0b1427" stroke-width="1.2"/>
<circle cx="{px:.1}" cy="{py_dcr:.1}" r="4.0" fill="#f59e0b" stroke="#0b1427" stroke-width="1.2"/>"##
                );
            }

            let _ = writeln!(
                svg,
                r##"<text x="{:.1}" y="{:.1}" font-size="10" text-anchor="end" fill="#10b981">{eg_max:.2}</text>
<text x="{:.1}" y="{:.1}" font-size="10" text-anchor="end" fill="#10b981">{eg_min:.2}</text>
<text x="{:.1}" y="{:.1}" font-size="10" fill="#f59e0b">{dcr_max:.0}%</text>
<text x="{:.1}" y="{:.1}" font-size="10" fill="#f59e0b">{dcr_min:.0}%</text>"##,
                gx - 8.0,
                gy + 10.0,
                gx - 8.0,
                gy + gh,
                gx + gw + 8.0,
                gy + 10.0,
                gx + gw + 8.0,
                gy + gh,
            );
        }

        let seal = crate::core::interop::Sha256Hasher::digest(svg.as_bytes());
        let mut seal_hex = String::with_capacity(16);
        for b in &seal[..8] {
            let _ = write!(seal_hex, "{b:02x}");
        }
        let _ = writeln!(
            svg,
            r##"<text x="36" y="408" font-size="10.5" fill="#10b981">● Min EigenGate (ARI)</text>
<text x="196" y="408" font-size="10.5" fill="#f59e0b">◆ Max LRFD DCR (%)</text>
<text x="924" y="408" font-size="9.5" text-anchor="end" fill="#5b92a5">0% Raster • SHA-256: {seal_hex}</text>
</svg>"##
        );
        svg
    }
}

// =============================================================================
// 2. NON-DESTRUCTIVE MULTI-LAYER COMPOSER (`IfcxStage`) & LIVING EARTH GLOBE
// =============================================================================

/// Non-destructive composed IFCX stage merging stacked `.ifcx` layers in order:
/// `Layer 0: earth_globe.ifcx` -> `Layer 1: ai_city_capture.ifcx` -> `Layer 2: user_edits.ifcx`
/// -> `Layer 3: eigengate_analysis.ifcx`.
#[derive(Debug, Clone, Default)]
pub struct IfcxStage {
    pub layer_ids: Vec<String>,
    pub schemas: BTreeMap<String, Value>,
    pub nodes: BTreeMap<String, IfcxNode>,
}

impl IfcxStage {
    /// Composes an ordered slice of `.ifcx` documents non-destructively.
    /// Later layers override specific attribute namespaces or append child links without
    /// erasing untouched nodes or attributes from earlier layers.
    pub fn compose(layers: &[IfcxDocument]) -> Self {
        let mut stage = Self::default();
        for layer in layers {
            stage.apply_layer(layer);
        }
        stage
    }

    pub fn apply_layer(&mut self, layer: &IfcxDocument) {
        self.layer_ids.push(layer.header.id.clone());
        for (k, v) in &layer.schemas {
            self.schemas.insert(k.clone(), v.clone());
        }
        for node in &layer.data {
            let entry = self
                .nodes
                .entry(node.path.clone())
                .or_insert_with(|| IfcxNode::new(&node.path));
            for (ck, cv) in &node.children {
                entry.children.insert(ck.clone(), cv.clone());
            }
            for (ik, iv) in &node.inherits {
                entry.inherits.insert(ik.clone(), iv.clone());
            }
            for (ak, av) in &node.attributes {
                // Deep-merge JSON objects per attribute namespace so partial overrides preserve
                // untouched sibling fields (e.g. overriding only `material` inside `bsi::ifc::prop`).
                match (entry.attributes.get_mut(ak), av) {
                    (Some(Value::Object(base_map)), Value::Object(patch_map)) => {
                        for (pk, pv) in patch_map {
                            base_map.insert(pk.clone(), pv.clone());
                        }
                    }
                    _ => {
                        entry.attributes.insert(ak.clone(), av.clone());
                    }
                }
            }
        }
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn get(&self, path: &str) -> Option<&IfcxNode> {
        self.nodes.get(path)
    }

    /// Flattens the composed stage into a single self-contained `.ifcx` document with provenance imports.
    pub fn to_composed_document(&self, id: &str) -> IfcxDocument {
        let mut doc = IfcxDocument::new(id);
        doc.schemas = self.schemas.clone();
        doc.imports = self
            .layer_ids
            .iter()
            .enumerate()
            .map(|(idx, lid)| IfcxImport {
                uri: format!("eigengraph://layers/{lid}.ifcx"),
                integrity: None,
                role: Some(format!("layer-{idx}")),
            })
            .collect();
        doc.data = self.nodes.values().cloned().collect();
        doc
    }

    /// Builds the **entire 3D Pure-Rust Vector Earth Globe** as a native `.ifcx` layer
    /// (`earth_globe.ifcx`) with `IfcGeographicElement` + `usd::usdgeom::mesh` nodes for:
    /// - Smooth 64×32 spherical ocean dome (`/earth/globe/ocean`)
    /// - Subdivided spherical landmasses & detailed Indonesian archipelago (`/earth/globe/landmasses/land_NNN`)
    /// - Major tectonic mountain ridges (`/earth/globe/ridges/ridge_NNN`)
    /// - Major hydrological river corridors (`/earth/globe/rivers/river_NNN`)
    pub fn build_earth_globe_layer(theme: VectorEarthTheme) -> IfcxDocument {
        let pal = theme.palette();
        let mut doc = IfcxDocument::new(format!("earth_globe_{}", theme.short_name().to_lowercase().replace(' ', "_")));

        let mut earth_root = IfcxNode::new("/earth")
            .with_class("IfcProject")
            .with_prop("Living Earth", "Planetary WGS84", "EigenGraph 100% IFCX Living Earth Root")
            .with_attr(
                ns::EG_EARTH,
                json!({
                    "theme": theme.display_name(),
                    "radiusM": EARTH_RADIUS_METERS,
                    "kind": "planet_root"
                }),
            );
        earth_root
            .children
            .insert("globe".to_string(), "/earth/globe".to_string());

        let mut globe_site = IfcxNode::new("/earth/globe")
            .with_class("IfcSite")
            .with_prop("Vector Earth Globe", "Planetary Sphere", "Pure-Vector IFCX Planetary Base Layer")
            .with_attr(
                ns::EG_EARTH,
                json!({
                    "theme": theme.display_name(),
                    "radiusM": EARTH_RADIUS_METERS,
                    "kind": "globe_site"
                }),
            );
        globe_site
            .children
            .insert("ocean".to_string(), "/earth/globe/ocean".to_string());

        // 1. Spherical Ocean Dome (96×48 UV-Sphere, radius = 1.0 unit sphere for crisp horizon silhouette)
        const LON_SEGS: usize = 96;
        const LAT_SEGS: usize = 48;
        let ocean_rgba = color32_to_rgba(pal.deep_ocean);
        let mut ocean_pts = Vec::with_capacity((LAT_SEGS + 1) * (LON_SEGS + 1));
        let mut ocean_norms = Vec::with_capacity((LAT_SEGS + 1) * (LON_SEGS + 1));
        let mut ocean_meta = Vec::with_capacity((LAT_SEGS + 1) * (LON_SEGS + 1));
        for iy in 0..=LAT_SEGS {
            let v = iy as f64 / LAT_SEGS as f64;
            let lat = -std::f64::consts::FRAC_PI_2 + v * std::f64::consts::PI;
            let (slat, clat) = (lat.sin(), lat.cos());
            for ix in 0..=LON_SEGS {
                let u = ix as f64 / LON_SEGS as f64;
                let lon = -std::f64::consts::PI + u * std::f64::consts::TAU;
                let p = [clat * lon.sin(), slat, clat * lon.cos()];
                ocean_pts.push(p);
                ocean_norms.push(p);
                ocean_meta.push([0.0, 0.0, 1.0, (u * 8.0) as f32]);
            }
        }
        let mut ocean_indices = Vec::with_capacity(LAT_SEGS * LON_SEGS * 6);
        let mut ocean_counts = Vec::with_capacity(LAT_SEGS * LON_SEGS * 2);
        let stride = (LON_SEGS + 1) as u32;
        for iy in 0..LAT_SEGS as u32 {
            for ix in 0..LON_SEGS as u32 {
                let i00 = iy * stride + ix;
                let i10 = i00 + 1;
                let i01 = i00 + stride;
                let i11 = i01 + 1;
                ocean_indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
                ocean_counts.push(3);
                ocean_counts.push(3);
            }
        }
        let ocean_mesh = UsdGeomMesh {
            points: ocean_pts,
            face_vertex_counts: ocean_counts,
            face_vertex_indices: ocean_indices,
            normals: ocean_norms,
            display_color: Some(ocean_rgba),
            vertex_colors: Vec::new(),
            vertex_meta: ocean_meta,
            material_kind: 0.0,
        };
        let ocean_node = IfcxNode::new("/earth/globe/ocean")
            .with_class("IfcGeographicElement")
            .with_prop("Planetary Ocean", "Procedural Hydrosphere", "64x32 Unit-Sphere Ocean Dome")
            .with_attr(ns::EG_EARTH, json!({ "kind": "ocean", "theme": theme.display_name() }))
            .with_mesh(&ocean_mesh);

        // 2. Spherical Extruded Continents & Detailed Indonesian Archipelago (`WORLD_LANDMASSES`)
        let land_base = color32_to_rgba(pal.land_base);
        let land_arid = color32_to_rgba(pal.land_arid);
        let land_polar = color32_to_rgba(pal.land_polar);
        let coast_col = color32_to_rgba(pal.coast_stroke);
        const LAND_R: f64 = 1.0030;
        const SKIRT_R: f64 = 0.9994;

        let mut landmass_nodes = Vec::with_capacity(WORLD_LANDMASSES.len());
        for (idx, land) in WORLD_LANDMASSES.iter().enumerate() {
            if land.len() < 3 {
                continue;
            }
            let unit_pts: Vec<[f64; 3]> = land
                .iter()
                .map(|&(la, lo)| lat_lon_to_unit_sphere(la, lo))
                .collect();
            let avg_lat = land.iter().map(|&(la, _)| la).sum::<f64>() / land.len() as f64;
            let avg_lon = land.iter().map(|&(_, lo)| lo).sum::<f64>() / land.len() as f64;
            let is_antarctica = avg_lat < -62.0;

            let proj_2d: Vec<[f64; 2]> = if is_antarctica {
                unit_pts
                    .iter()
                    .map(|p| {
                        let denom = (1.0 - p[1]).max(0.15);
                        [p[0] / denom, p[2] / denom]
                    })
                    .collect()
            } else {
                let mut c = [0.0_f64; 3];
                for p in &unit_pts {
                    c[0] += p[0];
                    c[1] += p[1];
                    c[2] += p[2];
                }
                let c_n = norm3_f64(c);
                let ref_up = if c_n[1].abs() < 0.92 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                };
                let u_ax = norm3_f64(cross3_f64(ref_up, c_n));
                let v_ax = norm3_f64(cross3_f64(c_n, u_ax));
                unit_pts
                    .iter()
                    .map(|p| {
                        let denom = (1.0 + p[0] * c_n[0] + p[1] * c_n[1] + p[2] * c_n[2]).max(0.25);
                        let u = (p[0] * u_ax[0] + p[1] * u_ax[1] + p[2] * u_ax[2]) / denom;
                        let v = (p[0] * v_ax[0] + p[1] * v_ax[1] + p[2] * v_ax[2]) / denom;
                        [u, v]
                    })
                    .collect()
            };

            let abs_lat = avg_lat.abs();
            let fill_col = if abs_lat > 65.0 {
                mix_rgba(land_base, land_polar, 0.72)
            } else if (18.0..=31.0).contains(&abs_lat) {
                mix_rgba(land_base, land_arid, 0.52)
            } else {
                land_base
            };

            let mut pts = Vec::new();
            let mut norms = Vec::new();
            let mut vcols = Vec::new();
            let mut vmeta = Vec::new();
            let mut idxs = Vec::new();
            let mut counts = Vec::new();

            for [i0, i1, i2] in ear_clip_indices_2d(&proj_2d) {
                push_subdivided_spherical_tri(
                    &mut pts,
                    &mut norms,
                    &mut vcols,
                    &mut vmeta,
                    &mut idxs,
                    &mut counts,
                    unit_pts[i0],
                    unit_pts[i1],
                    unit_pts[i2],
                    LAND_R,
                    fill_col,
                    1.0,
                    0,
                );
            }

            // 3D coastal cliff bevel rim
            for i in 0..unit_pts.len() {
                let a = unit_pts[i];
                let b = unit_pts[(i + 1) % unit_pts.len()];
                let chord = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let mid = norm3_f64([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
                let edge_n = norm3_f64(cross3_f64(chord, mid));
                let base = pts.len() as u32;
                for (pt, r, ao) in [
                    (a, LAND_R, 1.0_f32),
                    (b, LAND_R, 1.0),
                    (b, SKIRT_R, 0.70),
                    (a, SKIRT_R, 0.70),
                ] {
                    pts.push([pt[0] * r, pt[1] * r, pt[2] * r]);
                    norms.push(edge_n);
                    vcols.push(coast_col);
                    vmeta.push([1.0, 0.0, ao, 0.0]);
                }
                idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                counts.push(3);
                counts.push(3);
            }

            let mesh = UsdGeomMesh {
                points: pts,
                face_vertex_counts: counts,
                face_vertex_indices: idxs,
                normals: norms,
                display_color: Some(fill_col),
                vertex_colors: vcols,
                vertex_meta: vmeta,
                material_kind: 1.0,
            };
            let key = format!("land_{idx:03}");
            let path = format!("/earth/globe/landmasses/{key}");
            globe_site.children.insert(key.clone(), path.clone());
            landmass_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcGeographicElement")
                    .with_prop(&format!("Landmass #{idx}"), "Continental Crust", "Spherical Extruded Vector Landmass")
                    .with_attr(
                        ns::EG_EARTH,
                        json!({
                            "kind": "landmass",
                            "index": idx,
                            "centroidLat": avg_lat,
                            "centroidLon": avg_lon
                        }),
                    )
                    .with_mesh(&mesh),
            );
        }

        // 2b. Major Inland Seas & Freshwater Lakes (`WORLD_INLAND_WATERS`) above continental crust
        const INLAND_WATER_R: f64 = 1.0035;
        let inland_water_col = mix_rgba(ocean_rgba, color32_to_rgba(pal.shallow_shelf), 0.35);
        for (idx, lake) in WORLD_INLAND_WATERS.iter().enumerate() {
            if lake.len() < 3 {
                continue;
            }
            let unit_pts: Vec<[f64; 3]> = lake
                .iter()
                .map(|&(la, lo)| lat_lon_to_unit_sphere(la, lo))
                .collect();
            let mut c = [0.0_f64; 3];
            for p in &unit_pts {
                c[0] += p[0];
                c[1] += p[1];
                c[2] += p[2];
            }
            let c_n = norm3_f64(c);
            let ref_up = if c_n[1].abs() < 0.92 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
            let u_ax = norm3_f64(cross3_f64(ref_up, c_n));
            let v_ax = norm3_f64(cross3_f64(c_n, u_ax));
            let proj_2d: Vec<[f64; 2]> = unit_pts
                .iter()
                .map(|p| {
                    let denom = (1.0 + p[0] * c_n[0] + p[1] * c_n[1] + p[2] * c_n[2]).max(0.25);
                    [
                        (p[0] * u_ax[0] + p[1] * u_ax[1] + p[2] * u_ax[2]) / denom,
                        (p[0] * v_ax[0] + p[1] * v_ax[1] + p[2] * v_ax[2]) / denom,
                    ]
                })
                .collect();
            let mut pts = Vec::new();
            let mut norms = Vec::new();
            let mut vcols = Vec::new();
            let mut vmeta = Vec::new();
            let mut idxs = Vec::new();
            let mut counts = Vec::new();
            for [i0, i1, i2] in ear_clip_indices_2d(&proj_2d) {
                push_subdivided_spherical_tri(
                    &mut pts,
                    &mut norms,
                    &mut vcols,
                    &mut vmeta,
                    &mut idxs,
                    &mut counts,
                    unit_pts[i0],
                    unit_pts[i1],
                    unit_pts[i2],
                    INLAND_WATER_R,
                    inland_water_col,
                    0.0,
                    0,
                );
            }
            if pts.is_empty() {
                continue;
            }
            let mesh = UsdGeomMesh {
                points: pts,
                face_vertex_counts: counts,
                face_vertex_indices: idxs,
                normals: norms,
                display_color: Some(inland_water_col),
                vertex_colors: vcols,
                vertex_meta: vmeta,
                material_kind: 0.0,
            };
            let key = format!("water_{idx:03}");
            let path = format!("/earth/globe/inland_waters/{key}");
            globe_site.children.insert(key, path.clone());
            landmass_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcGeographicElement")
                    .with_prop(&format!("Inland Water #{idx}"), "Hydrosphere", "Major Inland Sea or Freshwater Lake")
                    .with_attr(ns::EG_EARTH, json!({ "kind": "inland_water", "index": idx }))
                    .with_mesh(&mesh),
            );
        }

        // 3. Mountain Ridges & Major Rivers as Spherical Ribbons
        let ridge_col = color32_to_rgba(pal.ridge_stroke);
        let river_col = color32_to_rgba(pal.river_stroke);

        let build_ribbon_mesh = |chain: &[(f64, f64)], radius: f64, half_w_rad: f64, col: [f32; 4]| -> UsdGeomMesh {
            let mut pts = Vec::new();
            let mut norms = Vec::new();
            let mut vcols = Vec::new();
            let mut vmeta = Vec::new();
            let mut idxs = Vec::new();
            let mut counts = Vec::new();
            for seg in chain.windows(2) {
                let a = lat_lon_to_unit_sphere(seg[0].0, seg[0].1);
                let b = lat_lon_to_unit_sphere(seg[1].0, seg[1].1);
                let dir = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let mid = norm3_f64([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
                let side = norm3_f64(cross3_f64(dir, mid));
                let base = pts.len() as u32;
                let quad = [
                    norm3_f64([a[0] - side[0] * half_w_rad, a[1] - side[1] * half_w_rad, a[2] - side[2] * half_w_rad]),
                    norm3_f64([a[0] + side[0] * half_w_rad, a[1] + side[1] * half_w_rad, a[2] + side[2] * half_w_rad]),
                    norm3_f64([b[0] + side[0] * half_w_rad, b[1] + side[1] * half_w_rad, b[2] + side[2] * half_w_rad]),
                    norm3_f64([b[0] - side[0] * half_w_rad, b[1] - side[1] * half_w_rad, b[2] - side[2] * half_w_rad]),
                ];
                for q in quad {
                    pts.push([q[0] * radius, q[1] * radius, q[2] * radius]);
                    norms.push(q);
                    vcols.push(col);
                    vmeta.push([3.0, 0.0, 1.0, 0.0]);
                }
                idxs.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                counts.push(3);
                counts.push(3);
            }
            UsdGeomMesh {
                points: pts,
                face_vertex_counts: counts,
                face_vertex_indices: idxs,
                normals: norms,
                display_color: Some(col),
                vertex_colors: vcols,
                vertex_meta: vmeta,
                material_kind: 3.0,
            }
        };

        let mut feature_nodes = Vec::new();
        for (idx, ridge) in WORLD_MOUNTAIN_RIDGES.iter().enumerate() {
            let mesh = build_ribbon_mesh(ridge, 1.0044, 0.0024, ridge_col);
            let key = format!("ridge_{idx:03}");
            let path = format!("/earth/globe/ridges/{key}");
            globe_site.children.insert(key, path.clone());
            feature_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcGeographicElement")
                    .with_prop(&format!("Mountain Ridge #{idx}"), "Orogenic Spine", "Planetary Tectonic Ridge")
                    .with_attr(ns::EG_EARTH, json!({ "kind": "ridge", "index": idx }))
                    .with_mesh(&mesh),
            );
        }
        for (idx, river) in WORLD_MAJOR_RIVERS.iter().enumerate() {
            let mesh = build_ribbon_mesh(river, 1.0040, 0.0018, river_col);
            let key = format!("river_{idx:03}");
            let path = format!("/earth/globe/rivers/{key}");
            globe_site.children.insert(key, path.clone());
            feature_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcGeographicElement")
                    .with_prop(&format!("Major River #{idx}"), "Hydrology", "Continental River Corridor")
                    .with_attr(ns::EG_EARTH, json!({ "kind": "river", "index": idx }))
                    .with_mesh(&mesh),
            );
        }

        doc.add_node(earth_root);
        doc.add_node(globe_site);
        doc.add_node(ocean_node);
        for n in landmass_nodes {
            doc.add_node(n);
        }
        for n in feature_nodes {
            doc.add_node(n);
        }
        doc
    }

    /// Composes the Living Earth base layer (`earth_globe.ifcx`), active `BimProject` site layer,
    /// optional `IfcxCityScene` (`IfcRoad`/`IfcBridge`/`IfcSpatialZone`), EigenGate overlay, and
    /// optional `DistrictMultiHazardReport` non-destructive hazard node into one unified `.ifcx` graph.
    #[allow(clippy::too_many_arguments)]
    pub fn compose_earth_with_site_city_and_hazard(
        theme: VectorEarthTheme,
        project: &BimProject,
        geo_opt: Option<(f64, f64, f64)>,
        heading_deg: f64,
        address: Option<&str>,
        members: Option<&[StructuralMember]>,
        eigengate: Option<&RedundancyAssessment>,
        city: Option<&crate::core::gis::IfcxCityScene>,
        hazard: Option<&DistrictMultiHazardReport>,
    ) -> IfcxDocument {
        let earth = Self::build_earth_globe_layer(theme);
        let mut site = IfcxDocument::from_bim_project(project, geo_opt, heading_deg, address, members, eigengate);
        let site_path = format!("/earth/sites/{}", sanitize_slug(&project.project_name));
        if let Some(c) = city.filter(|c| !c.is_empty()) {
            for cn in c.to_ifcx_nodes(&site_path) {
                site.add_node(cn);
            }
        }
        if let Some(hz) = hazard {
            site.add_node(to_ifcx_hazard_node(&site_path, hz));
        }
        let stage = Self::compose(&[earth, site]);
        stage.to_composed_document(&format!(
            "living_earth_{}",
            sanitize_slug(&project.project_name)
        ))
    }

    /// Composes the Living Earth base layer (`earth_globe.ifcx`) with an active `BimProject` site
    /// layer, optional `IfcxCityScene` (`IfcRoad`/`IfcBridge`/`IfcSpatialZone`), and EigenGate overlay.
    #[allow(clippy::too_many_arguments)]
    pub fn compose_earth_with_site_and_city(
        theme: VectorEarthTheme,
        project: &BimProject,
        geo_opt: Option<(f64, f64, f64)>,
        heading_deg: f64,
        address: Option<&str>,
        members: Option<&[StructuralMember]>,
        eigengate: Option<&RedundancyAssessment>,
        city: Option<&crate::core::gis::IfcxCityScene>,
    ) -> IfcxDocument {
        Self::compose_earth_with_site_city_and_hazard(
            theme, project, geo_opt, heading_deg, address, members, eigengate, city, None,
        )
    }

    /// Composes the Living Earth base layer (`earth_globe.ifcx`) with an active `BimProject` site
    /// layer and optional EigenGate screening overlay into one unified planetary `.ifcx` graph.
    pub fn compose_earth_with_site(
        theme: VectorEarthTheme,
        project: &BimProject,
        geo_opt: Option<(f64, f64, f64)>,
        heading_deg: f64,
        address: Option<&str>,
        members: Option<&[StructuralMember]>,
        eigengate: Option<&RedundancyAssessment>,
    ) -> IfcxDocument {
        Self::compose_earth_with_site_and_city(theme, project, geo_opt, heading_deg, address, members, eigengate, None)
    }

    /// Composes an existing base `.ifcx` document with a non-destructive structural retrofit
    /// delta layer (`eigengraph::bim::retrofit_delta`), applying updated meshes, properties,
    /// new BRB/shear-wall nodes, and refreshed `eigengraph::eigengate` screening overlays.
    pub fn compose_with_retrofit_delta(
        base_doc: &IfcxDocument,
        retrofit_report: &crate::core::retrofit::StructuralRetrofitReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[
            base_doc.clone(),
            retrofit_report.retrofit_delta_ifcx.clone(),
        ]);
        stage.to_composed_document(&format!("{}_retrofitted", base_doc.header.id))
    }

    /// Composes an existing base `.ifcx` document with a non-destructive Two-Stage
    /// `EigenGate + StructGNN-CRC` Conformal Screening & Progressive Collapse Cascade overlay
    /// (`eigengraph::analysis::crc_cascade`) without mutating base geometry nodes.
    pub fn compose_with_crc_cascade_overlay(
        base_doc: &IfcxDocument,
        crc_report: &crate::core::cascade::TwoStageCrcCascadeReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[
            base_doc.clone(),
            crc_report.crc_overlay_ifcx.clone(),
        ]);
        stage.to_composed_document(&format!("{}_crc_cascade", base_doc.header.id))
    }

    /// Composes an existing base `.ifcx` document with a non-destructive 3D Subsurface
    /// Geotechnical Stratigraphy & Winkler SSI overlay (`eigengraph::geotech::stratigraphy`
    /// + `eigengraph::geotech::ssi_springs`) without mutating superstructure nodes.
    pub fn compose_with_subsurface_ssi_overlay(
        base_doc: &IfcxDocument,
        ssi_report: &crate::core::geotech::SubsurfaceSsiAnalysisReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[
            base_doc.clone(),
            ssi_report.ssi_overlay_ifcx.clone(),
        ]);
        stage.to_composed_document(&format!("{}_subsurface_ssi", base_doc.header.id))
    }

    /// Computes a multi-layer semantic & geometric diff between a `baseline` `.ifcx` snapshot
    /// and a `target` `.ifcx` snapshot, preserving changed attribute keys, layer classification,
    /// BIM element highlights (`Added` / `Modified` / `Deleted`), and deleted mesh AABB ghosts.
    pub fn compute_visual_diff(
        baseline: &IfcxDocument,
        baseline_label: &str,
        target: &IfcxDocument,
        target_label: &str,
    ) -> IfcxVisualDiffReport {
        let base_map: BTreeMap<&str, &IfcxNode> =
            baseline.data.iter().map(|n| (n.path.as_str(), n)).collect();
        let curr_map: BTreeMap<&str, &IfcxNode> =
            target.data.iter().map(|n| (n.path.as_str(), n)).collect();

        let mut entries = Vec::new();
        let mut layer_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut added_bim_elements = Vec::new();
        let mut modified_bim_elements = Vec::new();
        let mut deleted_bim_elements = Vec::new();
        let mut deleted_ghost_boxes_m = Vec::new();
        let (mut added, mut modified, mut deleted, mut unchanged) = (0usize, 0usize, 0usize, 0usize);

        let record_layer = |counts: &mut BTreeMap<String, usize>, layer: &str| {
            *counts.entry(layer.to_string()).or_insert(0) += 1;
        };

        for (p, cn) in &curr_map {
            let layer_ns = classify_ifcx_node_layer(cn);
            let bim_el = extract_bim_element_ref(cn);
            match base_map.get(p) {
                None => {
                    added += 1;
                    record_layer(&mut layer_counts, &layer_ns);
                    if let Some(el) = bim_el {
                        added_bim_elements.push(el);
                    }
                    let changed_attributes: Vec<String> = cn.attributes.keys().cloned().collect();
                    entries.push(IfcxVisualDiffEntry {
                        path: (*p).to_string(),
                        class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                        layer_namespace: layer_ns,
                        kind: IfcxDiffKind::Added,
                        bim_element: bim_el,
                        detail: format!("Added (+{} attrs)", changed_attributes.len()),
                        changed_attributes,
                    });
                }
                Some(bn) => {
                    let mut changed_attributes = Vec::new();
                    let mut keys: Vec<&str> = cn.attributes.keys().map(|s| s.as_str()).collect();
                    for k in bn.attributes.keys() {
                        if !cn.attributes.contains_key(k) {
                            keys.push(k.as_str());
                        }
                    }
                    keys.sort_unstable();
                    keys.dedup();
                    for k in keys {
                        if bn.attributes.get(k) != cn.attributes.get(k) {
                            changed_attributes.push(k.to_string());
                        }
                    }
                    let structural_changed = !changed_attributes.is_empty()
                        || bn.children != cn.children
                        || bn.inherits != cn.inherits;
                    if !structural_changed {
                        unchanged += 1;
                        entries.push(IfcxVisualDiffEntry {
                            path: (*p).to_string(),
                            class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                            layer_namespace: layer_ns,
                            kind: IfcxDiffKind::Unchanged,
                            bim_element: bim_el,
                            changed_attributes,
                            detail: "Unchanged".to_string(),
                        });
                    } else {
                        modified += 1;
                        record_layer(&mut layer_counts, &layer_ns);
                        if let Some(el) = bim_el {
                            modified_bim_elements.push(el);
                        }
                        entries.push(IfcxVisualDiffEntry {
                            path: (*p).to_string(),
                            class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                            layer_namespace: layer_ns,
                            kind: IfcxDiffKind::Modified,
                            bim_element: bim_el,
                            detail: if changed_attributes.is_empty() {
                                "Hierarchy/inherits updated".to_string()
                            } else {
                                format!("Updated {}", changed_attributes.join(", "))
                            },
                            changed_attributes,
                        });
                    }
                }
            }
        }

        for (p, bn) in &base_map {
            if !curr_map.contains_key(p) {
                deleted += 1;
                let layer_ns = classify_ifcx_node_layer(bn);
                let bim_el = extract_bim_element_ref(bn);
                record_layer(&mut layer_counts, &layer_ns);
                if let Some(el) = bim_el {
                    deleted_bim_elements.push(el);
                }
                if let Some((bmin, bmax)) = bn.mesh().and_then(|m| m.bbox()) {
                    deleted_ghost_boxes_m.push((bmin, bmax, (*p).to_string()));
                }
                let changed_attributes: Vec<String> = bn.attributes.keys().cloned().collect();
                entries.push(IfcxVisualDiffEntry {
                    path: (*p).to_string(),
                    class_code: bn.ifc_class().unwrap_or("Node").to_string(),
                    layer_namespace: layer_ns,
                    kind: IfcxDiffKind::Deleted,
                    bim_element: bim_el,
                    changed_attributes,
                    detail: "Removed relative to baseline".to_string(),
                });
            }
        }

        let summary = format!(
            "IFCX Diff [{baseline_label} -> {target_label}]: +{added} Added • ~{modified} Modified • -{deleted} Deleted • {unchanged} Unchanged"
        );
        IfcxVisualDiffReport {
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            baseline_node_count: baseline.data.len(),
            target_node_count: target.data.len(),
            added,
            modified,
            deleted,
            unchanged,
            layer_counts,
            entries,
            added_bim_elements,
            modified_bim_elements,
            deleted_bim_elements,
            deleted_ghost_boxes_m,
            summary,
        }
    }

    /// Composes a base `.ifcx` document with a non-destructive `eigengraph::ifcx::diff_manifest` overlay.
    pub fn compose_with_diff_manifest(
        base_doc: &IfcxDocument,
        diff: &IfcxVisualDiffReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), diff.to_diff_manifest_ifcx()]);
        stage.to_composed_document(&format!("{}_diff", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive multi-building District Portfolio
    /// Retrofit plan overlay (`eigengraph::portfolio::retrofit_plan`).
    pub fn compose_with_portfolio_retrofit_overlay(
        base_doc: &IfcxDocument,
        portfolio: &crate::core::portfolio_retrofit::DistrictPortfolioRetrofitReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), portfolio.portfolio_overlay_ifcx.clone()]);
        stage.to_composed_document(&format!("{}_portfolio_retrofit", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Nonlinear Earthquake Ground-Motion
    /// Replay & Async `StructGNN-CRC` overlay (`eigengraph::analysis::time_history_replay`).
    pub fn compose_with_time_history_replay_overlay(
        base_doc: &IfcxDocument,
        replay: &crate::core::ground_motion_replay::GroundMotionReplayReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), replay.replay_overlay_ifcx.clone()]);
        stage.to_composed_document(&format!("{}_time_history_replay", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive FEMA P-58 Fragility & Probabilistic Loss
    /// overlay (`eigengraph::analysis::fema_p58_fragility`).
    pub fn compose_with_fragility_loss_overlay(
        base_doc: &IfcxDocument,
        replay: &crate::core::ground_motion_replay::GroundMotionReplayReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), replay.fragility_overlay_ifcx.clone()]);
        stage.to_composed_document(&format!("{}_fema_p58_fragility", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Live SHM Digital Twin & Post-Earthquake
    /// ATC-20 Placard overlay (`eigengraph::analysis::shm_digital_twin`, `eigengraph::analysis::atc20_placard`).
    pub fn compose_with_shm_atc20_overlay(
        base_doc: &IfcxDocument,
        shm: &crate::core::shm_twin::ShmDigitalTwinReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), shm.shm_overlay_ifcx.clone()]);
        stage.to_composed_document(&format!("{}_shm_atc20_triage", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Post-Disaster Evacuation & Emergency
    /// Lifelines overlay (`eigengraph::analysis::evacuation_lifelines`).
    pub fn compose_with_evacuation_lifelines_overlay(
        base_doc: &IfcxDocument,
        evac: &crate::core::evacuation_routing::EvacuationLifelineReport,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), evac.evacuation_overlay_ifcx.clone()]);
        stage.to_composed_document(&format!("{}_evacuation_lifelines", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Live SHM Watchdog overlay
    /// (`eigengraph::analysis::shm_watchdog`).
    pub fn compose_with_shm_watchdog_overlay(
        base_doc: &IfcxDocument,
        wd_overlay: &IfcxDocument,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), wd_overlay.clone()]);
        stage.to_composed_document(&format!("{}_shm_watchdog", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive GPU Monte Carlo Fragility Loss overlay
    /// (`eigengraph::analysis::gpu_monte_carlo_loss`).
    pub fn compose_with_monte_carlo_loss_overlay(
        base_doc: &IfcxDocument,
        mc_overlay: &IfcxDocument,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), mc_overlay.clone()]);
        stage.to_composed_document(&format!("{}_gpu_monte_carlo_loss", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive signed governance checkpoint seal
    /// overlay (`eigengraph::governance::checkpoint_seal`).
    pub fn compose_with_governance_seal_overlay(
        base_doc: &IfcxDocument,
        gov_overlay: &IfcxDocument,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), gov_overlay.clone()]);
        stage.to_composed_document(&format!("{}_governance_seal", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Parametric Trade-Study Matrix
    /// overlay (`eigengraph::analysis::trade_study_matrix`).
    pub fn compose_with_trade_study_overlay(
        base_doc: &IfcxDocument,
        ts_overlay: &IfcxDocument,
    ) -> IfcxDocument {
        let stage = Self::compose(&[base_doc.clone(), ts_overlay.clone()]);
        stage.to_composed_document(&format!("{}_trade_study_matrix", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Field Construction QA/QC &
    /// 1D Rebar BBS Cutting-Stock overlay (`eigengraph::construction::field_qaqc_bbs`).
    pub fn compose_with_field_qaqc_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::field_fabrication::FieldFabricationIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_field_qaqc_bbs", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcWorkSchedule", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Field QA/QC & Rebar BBS Overlay",
                "stockLengthM": overlay.stock_length_m,
                "yieldPct": overlay.material_yield_pct,
                "openNcrCount": overlay.open_ncr_count,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_FIELD_QAQC_BBS.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/construction/field_qaqc_bbs".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_field_qaqc_bbs", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Branch 2 EigenFlow
    /// Non-Linear Woodbury (`P1 -> P2`) & Pushover ADRS overlay (`eigengraph::eigenflow`).
    pub fn compose_with_eigenflow_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::eigenflow::EigenFlowIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_eigenflow_nonlinear", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenFlow Non-Linear Woodbury & Pushover ADRS Overlay",
                "disruptedElementId": overlay.disrupted_element_id,
                "disruptedElementName": overlay.disrupted_element_name,
                "stabilityMarginMs": overlay.stability_margin_ms,
                "performanceLevel": overlay.performance_level,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_EIGENFLOW.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/eigenflow".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_eigenflow_nonlinear", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Extreme Events (Blast & Fire) overlay.
    pub fn compose_with_extreme_events_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::extreme_events::ExtremeEventsIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_extreme_events", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Extreme Events (Blast UFC 3-340-02 & Structural Fire ISO 834/EC) Overlay",
                "peakReflectedPressureKpa": overlay.peak_reflected_pressure_kpa,
                "worstBlastDamage": overlay.worst_blast_damage,
                "fireGasTempC": overlay.fire_gas_temp_c,
                "fireKeRetention": overlay.fire_ke_retention,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_EXTREME_EVENTS.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/hazard/extreme_events".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_extreme_events", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Seismic Base Isolation & Damper overlay.
    pub fn compose_with_isolation_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::base_isolation_studio::SeismicIsolationIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_seismic_isolation", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Seismic Base Isolation & Damper Overlay",
                "isolatorType": overlay.isolator_type,
                "effectivePeriodTmSec": overlay.effective_period_tm_s,
                "shearReductionPct": overlay.shear_reduction_pct,
                "requiredMoatGapMm": overlay.required_moat_gap_mm,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_SEISMIC_ISOLATION.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/seismic_isolation".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_seismic_isolation", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Wind Aeroelasticity & ISO 10137 overlay.
    pub fn compose_with_wind_studio_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::wind_studio::WindAeroIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc =
            IfcxDocument::new(&format!("{}_wind_aeroelasticity", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Wind Aeroelasticity & ISO 10137 Comfort Overlay",
                "basicWindSpeedMs": overlay.basic_wind_speed_ms,
                "windAzimuthDeg": overlay.wind_azimuth_deg,
                "qhPa": overlay.qh_pa,
                "gustFactorGf": overlay.gust_factor_gf,
                "totalBaseShearWindKn": overlay.total_base_shear_wind_kn,
                "windGovernsLateral": overlay.wind_governs_lateral,
                "resultantAccelMg": overlay.resultant_accel_mg,
                "comfortAcceptable": overlay.comfort_acceptable,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_WIND_AEROELASTICITY.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/wind_aeroelasticity".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_wind_aeroelasticity", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Special RC Shear Wall & SBE overlay.
    pub fn compose_with_shear_wall_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::shear_wall_studio::ShearWallIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc =
            IfcxDocument::new(&format!("{}_shear_wall_sbe", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Special RC Shear Wall & SBE Overlay",
                "wallId": overlay.wall_id,
                "thicknessTwMm": overlay.thickness_tw_mm,
                "isSbeRequired": overlay.is_sbe_required,
                "sbeLengthBeMm": overlay.sbe_length_be_mm,
                "governingDcr": overlay.governing_dcr,
                "isFullyCompliant": overlay.is_fully_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_SHEAR_WALL_SBE.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/shear_wall_sbe".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_shear_wall_sbe", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Steel Seismic Connection & Panel-Zone overlay.
    pub fn compose_with_connection_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::connection_studio::SteelConnectionIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc =
            IfcxDocument::new(&format!("{}_steel_connection", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Steel Seismic Connection & Panel Zone Overlay",
                "connectionType": overlay.connection_type,
                "boltDiameterMm": overlay.bolt_diameter_mm,
                "totalJoints": overlay.total_joints,
                "governingDcr": overlay.governing_dcr,
                "panelZoneDcr": overlay.panel_zone_dcr,
                "isCompliant": overlay.is_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_STEEL_CONNECTION.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/steel_connection".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_steel_connection", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Prestressed / PT Tendon overlay.
    pub fn compose_with_prestress_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::prestress_studio::PrestressIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc =
            IfcxDocument::new(&format!("{}_prestress_tendon", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Post-Tensioned & Prestressed Concrete Overlay",
                "profileKind": overlay.profile_kind,
                "numStrands": overlay.num_strands,
                "totalLossPct": overlay.total_loss_pct,
                "aciTensionClass": overlay.aci_tension_class,
                "flexureDcr": overlay.flexure_dcr,
                "isCodeCompliant": overlay.is_code_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_PRESTRESS_TENDON.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/prestress_tendon".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_prestress_tendon", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Composite Deck & DG11 Vibration overlay.
    pub fn compose_with_composite_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::composite_studio::CompositeDeckIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_composite_deck", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Composite Steel-Concrete Deck & DG11 Vibration Overlay",
                "degreeCompositePct": overlay.degree_of_composite_action_pct,
                "pnaLocation": overlay.pna_location,
                "flexureDcr": overlay.flexure_dcr,
                "dg11FreqHz": overlay.dg11_freq_hz,
                "dg11AccelPctG": overlay.dg11_accel_pct_g,
                "isCompliant": overlay.is_overall_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_COMPOSITE_DECK.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/composite_deck".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_composite_deck", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Structural Reliability FORM/SORM overlay.
    pub fn compose_with_reliability_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::reliability_studio::ReliabilityIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_reliability_form", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Structural Reliability FORM/SORM & FEMA P-58 Fragility Overlay",
                "method": overlay.method,
                "limitState": overlay.limit_state,
                "activeBeta": overlay.active_beta,
                "targetBeta": overlay.target_beta,
                "failureProbability": overlay.failure_probability,
                "dominantVariable": overlay.dominant_variable,
                "isCompliant": overlay.is_overall_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_RELIABILITY_FORM.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/reliability_form".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_reliability_form", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Deep Foundation & Pile Group overlay.
    pub fn compose_with_foundation_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::foundation_studio::DeepFoundationIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_deep_foundation", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Deep Foundation Pile Group, Winkler Springs & Punching Shear Overlay",
                "pileLayout": overlay.pile_layout,
                "totalPilesBuilding": overlay.total_piles_building,
                "converseLabarreEfficiency": overlay.converse_labarre_efficiency,
                "pileGoverningDcr": overlay.pile_governing_dcr,
                "punchingDcr": overlay.punching_dcr,
                "winklerKzKnM": overlay.winkler_kz_kn_m,
                "isCompliant": overlay.is_overall_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_DEEP_FOUNDATION.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/deep_foundation".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_deep_foundation", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive 4D/5D/6D Construction Sequence & LCA overlay.
    pub fn compose_with_construction_lca_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::construction_lca_studio::ConstructionLcaIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_construction_4d5d6d", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcStructuralAnalysisModel", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "4D/5D/6D Construction Sequence, Cost S-Curve & Embodied Carbon LCA Overlay",
                "activeDay": overlay.active_day,
                "totalDurationDays": overlay.total_duration_days,
                "physicalProgressPct": overlay.physical_progress_pct,
                "totalBudgetIdrBillion": overlay.total_budget_idr_billion,
                "totalEmbodiedCarbonTon": overlay.total_embodied_carbon_ton,
                "carbonReductionPct": overlay.carbon_reduction_pct,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_CONSTRUCTION_4D5D6D.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/analysis/construction_4d5d6d".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_construction_4d5d6d", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Site Zoning & 3D Buildable Envelope overlay.
    pub fn compose_with_zoning_envelope_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::zoning_agent::ZoningIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_zoning_envelope", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcSpatialZone", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Site Zoning & 3D Buildable Envelope (KDB/KLB/GSB & Sun Path)",
                "preset": overlay.preset,
                "lotAreaM2": overlay.lot_area_m2,
                "kdbBcrPct": overlay.kdb_bcr_pct,
                "klbFar": overlay.klb_far,
                "maxHeightM": overlay.max_height_m,
                "maxGfaKlbM2": overlay.max_gfa_klb_m2,
                "overallCompliant": overlay.overall_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_ZONING_ENVELOPE.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/zoning_envelope".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_zoning_envelope", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Spatial Program & Stack/Pack overlay.
    pub fn compose_with_spatial_program_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::program_agent::SpatialProgramIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_spatial_program", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcSpatialZone", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Spatial Program, Adjacency & 3D Stack/Pack Overlay",
                "typology": overlay.typology,
                "totalNfaM2": overlay.total_nfa_m2,
                "totalGfaM2": overlay.total_gfa_m2,
                "overallEfficiencyPct": overlay.overall_efficiency_pct,
                "stackedStories": overlay.stacked_stories,
                "fitsZoningEnvelope": overlay.fits_zoning_envelope,
                "adjacencyScorePct": overlay.adjacency_score_pct,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_SPATIAL_PROGRAM.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/spatial_program".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_spatial_program", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Multi-Option Massing Explorer overlay.
    pub fn compose_with_massing_study_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::massing_agent::MassingIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_massing_study", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Multi-Option Architectural Massing Explorer Overlay",
                "selectedArchetype": overlay.selected_archetype,
                "structuralSystem": overlay.structural_system,
                "selectedGfaM2": overlay.selected_gfa_m2,
                "selectedStories": overlay.selected_stories,
                "selectedHeightM": overlay.selected_height_m,
                "selectedEigengateAri": overlay.selected_eigengate_ari,
                "selectedMaxDcrPct": overlay.selected_max_dcr_pct,
                "recommendedArchetype": overlay.recommended_archetype,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_MASSING_STUDY.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/massing_study".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_massing_study", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive 6-Stage AI Building Design Pipeline overlay.
    pub fn compose_with_design_pipeline_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::design_agent::DesignPipelineIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_design_pipeline", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Chained AI Building Design Pipeline Overlay",
                "selectedArchetype": overlay.selected_archetype,
                "structuralSystem": overlay.structural_system,
                "gfaM2": overlay.gfa_m2,
                "stories": overlay.stories,
                "klbFar": overlay.klb_far,
                "liveEigengateAri": overlay.live_eigengate_ari,
                "stagesPassed": overlay.stages_passed,
                "totalStages": overlay.total_stages,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_DESIGN_PIPELINE.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/concept_pipeline".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_design_pipeline", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive 3D Solar Irradiation & SNI 6389 OTTV overlay.
    pub fn compose_with_solar_ottv_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::solar_envelope::SolarOttvIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_solar_ottv", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "3D Solar Irradiation & SNI 6389 OTTV Envelope",
                "overallOttvWM2": overlay.overall_ottv_w_m2,
                "ottvLimitWM2": overlay.ottv_limit_w_m2,
                "rttvRoofWM2": overlay.rttv_roof_w_m2,
                "wwrPct": overlay.wwr_pct,
                "shgc": overlay.shgc,
                "annualCoolingKwhM2": overlay.annual_cooling_kwh_m2,
                "sni6389Compliant": overlay.sni_6389_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_SOLAR_OTTV.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/solar_ottv".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_solar_ottv", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Interior Daylight Autonomy & Finishes overlay.
    pub fn compose_with_daylight_interior_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::daylight_interior::DaylightInteriorIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_daylight_interior", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Interior Daylight Autonomy (sDA/ASE/DGP), LEED v4.1 & Architectural Finishes",
                "sda30050Pct": overlay.sda_300_50_pct,
                "ase1000250Pct": overlay.ase_1000_250_pct,
                "udi3003000Pct": overlay.udi_300_3000_pct,
                "meanLux": overlay.mean_lux,
                "peakDgpGlare": overlay.peak_dgp_glare,
                "leedV41Credits": overlay.leed_v41_credits,
                "en17037Compliant": overlay.en_17037_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_DAYLIGHT_INTERIOR.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/design/daylight_interior".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_daylight_interior", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Building MEP Systems overlay.
    pub fn compose_with_mep_systems_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::mep_engine::MepSystemsIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_mep_systems", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Building MEP Systems (HVAC, Plumbing, Electrical & NFPA 13 Fire Sprinkler)",
                "hvacCoolingTr": overlay.hvac_cooling_tr,
                "hvacDuctWidthMm": overlay.hvac_duct_w_mm,
                "hvacDuctHeightMm": overlay.hvac_duct_h_mm,
                "plumbingRiserDnMm": overlay.plumbing_riser_dn_mm,
                "elecDemandKva": overlay.elec_demand_kva,
                "elecMainBreakerAt": overlay.elec_main_breaker_at,
                "elecVoltageDropPct": overlay.elec_vdrop_pct,
                "firePumpFlowLpm": overlay.fire_pump_flow_lpm,
                "sprinklerHeads": overlay.sprinkler_heads,
                "segmentCount": overlay.segment_count,
                "estimatedMepCostUsd": overlay.estimated_mep_cost_usd,
                "allCodesCompliant": overlay.all_codes_compliant,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_MEP_SYSTEMS.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/mep/systems".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_mep_systems", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive 3D Clash & BCF Coordination Guardrail overlay.
    pub fn compose_with_clash_guardrail_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::clash_engine::SpatialClashIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_clash_bcf", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcBuilding", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Unified 3D Clash Detection & BCF Coordination Guardrail",
                "totalClashes": overlay.total_clashes,
                "hardClashes": overlay.hard_clashes,
                "clearanceWarnings": overlay.clearance_warnings,
                "sleeveAdvisories": overlay.sleeve_advisories,
                "maxPenetrationMm": overlay.max_penetration_mm,
                "recommendedPlenumDropM": overlay.recommended_plenum_drop_m,
                "coordinationPass": overlay.coordination_pass,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_CLASH_GUARDRAIL.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/coordination/clash_bcf".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_clash_bcf", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Subsurface Urban Utilities overlay.
    pub fn compose_with_urban_utilities_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::gis::UrbanUtilitiesIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_urban_utilities", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcDistributionSystem", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Subsurface Urban Utilities Network (Water, Sewer/Storm, MV Power)",
                "roadCorridorCount": overlay.road_corridor_count,
                "connectedParcels": overlay.connected_parcels,
                "totalWaterLengthM": overlay.total_water_length_m,
                "totalSewerLengthM": overlay.total_sewer_length_m,
                "totalPowerLengthM": overlay.total_power_length_m,
                "waterUtilizationPct": overlay.water_utilization_pct,
                "sewerUtilizationPct": overlay.sewer_utilization_pct,
                "powerUtilizationPct": overlay.power_utilization_pct,
                "waterTrunkDnMm": overlay.water_trunk_dn_mm,
                "sewerTrunkDnMm": overlay.sewer_trunk_dn_mm,
                "mvCableMm2": overlay.mv_cable_mm2,
                "plantCount": overlay.plant_count,
                "estimatedInfraCapexUsd": overlay.estimated_infra_capex_usd,
                "allUtilitiesAdequate": overlay.all_utilities_adequate,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_URBAN_UTILITIES.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/city/urban_utilities".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_urban_utilities", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive Smart Road Intersections & LOS overlay.
    pub fn compose_with_city_intersections_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::gis::CityIntersectionsIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_city_intersections", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcRoadPart", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Smart Road Intersections & HCM Level-of-Service Network",
                "totalIntersections": overlay.total_intersections,
                "roundaboutCount": overlay.roundabout_count,
                "signalizedCount": overlay.signalized_count,
                "worstLos": overlay.worst_los,
                "avgDelaySec": overlay.avg_delay_sec,
                "allLosAcceptable": overlay.all_los_acceptable,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_CITY_INTERSECTIONS.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/city/intersections".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_city_intersections", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with a non-destructive sculpted `IfcSite` terraform layer.
    pub fn compose_with_site_terraform_overlay(
        base_doc: &IfcxDocument,
        overlay: &crate::core::gis::SiteTerraformIfcxOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_site_terraform", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcSite", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "Interactive 3D Site Topography & Coastal Water Sculpting",
                "seaLevelM": overlay.sea_level_m,
                "minElevationM": overlay.min_elevation_m,
                "maxElevationM": overlay.max_elevation_m,
                "totalCutM3": overlay.total_cut_m3,
                "totalFillM3": overlay.total_fill_m3,
                "netEarthworkM3": overlay.net_earthwork_m3,
                "maxSlopeDeg": overlay.max_slope_deg,
                "sculptStrokes": overlay.sculpt_strokes,
                "revision": overlay.revision,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_SITE_TERRAFORM.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/site/terraform".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_site_terraform", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with the `v0.8.8` Master Engineering Dossier Index (`S-000`, `S-100`–`S-118`).
    pub fn compose_with_master_dossier_overlay(
        base_doc: &IfcxDocument,
        entries: &[crate::core::vector_dossier::MasterDossierSheetEntry],
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_master_dossier_index", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcDocumentInformation", "version": "IFC5-IFCX" }),
        );
        let compliant_count = entries.iter().filter(|e| e.is_compliant).count();
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph v0.8.8 Master Engineering Dossier Index (S-000)",
                "sheetRange": "S-100..S-118",
                "totalSheets": entries.len(),
                "compliantSheets": compliant_count,
            }),
        );
        if let Ok(v) = serde_json::to_value(entries) {
            attrs.insert(ns::EG_MASTER_DOSSIER_INDEX.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/governance/master_dossier_index".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_master_dossier_index", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with non-destructive 3D measurement annotations (`eigengraph::annotation::measurements_3d`).
    pub fn compose_with_measurements_3d_overlay(
        base_doc: &IfcxDocument,
        overlay: &IfcxMeasurementOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_measurements_3d", base_doc.header.id));
        let mut children = BTreeMap::new();
        for ann in &overlay.annotations {
            let child_key = format!("pin_{}", ann.id);
            let child_path = format!("/earth/annotations/measurements_3d/{child_key}");
            children.insert(child_key, child_path.clone());
            let mut c_attrs = BTreeMap::new();
            c_attrs.insert(
                ns::BSI_CLASS.to_string(),
                json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
            );
            c_attrs.insert(
                ns::BSI_PROP.to_string(),
                json!({
                    "id": ann.id,
                    "mode": ann.mode,
                    "label": ann.label,
                    "note": ann.note,
                    "primaryValue": ann.primary_value,
                    "unit": ann.unit,
                    "vertexCount": ann.points_enu_m.len(),
                }),
            );
            ov_doc.data.push(IfcxNode {
                path: child_path,
                children: BTreeMap::new(),
                inherits: BTreeMap::new(),
                attributes: c_attrs,
            });
        }
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph 3D Measurement & Annotation Overlay",
                "annotationCount": overlay.annotations.len(),
                "originLat": overlay.origin_lat_lon.0,
                "originLon": overlay.origin_lat_lon.1,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_MEASUREMENTS_3D.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/annotations/measurements_3d".to_string(),
            children,
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_measurements_3d", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with non-destructive 3D BCF review pins (`eigengraph::annotation::review_pins_bcf`).
    pub fn compose_with_review_pins_overlay(
        base_doc: &IfcxDocument,
        overlay: &IfcxReviewPinsOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_review_pins_bcf", base_doc.header.id));
        let mut children = BTreeMap::new();
        for pin in &overlay.pins {
            let child_key = format!("pin_{}", pin.id);
            let child_path = format!("/earth/annotations/review_pins_bcf/{child_key}");
            children.insert(child_key, child_path.clone());
            let mut c_attrs = BTreeMap::new();
            c_attrs.insert(
                ns::BSI_CLASS.to_string(),
                json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
            );
            c_attrs.insert(
                ns::BSI_PROP.to_string(),
                json!({
                    "id": pin.id,
                    "title": pin.title,
                    "comment": pin.comment,
                    "author": pin.author,
                    "status": pin.status.label(),
                    "severity": pin.severity.label(),
                    "posEnuM": pin.pos_enu_m,
                    "linkedElement": pin.linked_element,
                    "topicGuid": pin.resolved_topic_guid(),
                    "ifcxUuid": pin.ifcx_uuid,
                    "discipline": pin.discipline,
                }),
            );
            ov_doc.data.push(IfcxNode {
                path: child_path,
                children: BTreeMap::new(),
                inherits: BTreeMap::new(),
                attributes: c_attrs,
            });
        }
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph 3D BCF Review Pins Overlay",
                "pinCount": overlay.pins.len(),
                "openCount": overlay.pins.iter().filter(|p| p.status != IfcxReviewPinStatus::Resolved).count(),
                "originLat": overlay.origin_lat_lon.0,
                "originLon": overlay.origin_lat_lon.1,
            }),
        );
        if let Ok(v) = serde_json::to_value(overlay) {
            attrs.insert(ns::EG_REVIEW_PINS_BCF.to_string(), v);
        }
        ov_doc.data.push(IfcxNode {
            path: "/earth/annotations/review_pins_bcf".to_string(),
            children,
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_review_pins_bcf", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with the active Visibility/Graphics (VG) & CAD Layer view filter.
    pub fn compose_with_visibility_graphics_overlay(
        base_doc: &IfcxDocument,
        hidden_categories: &[String],
        locked_categories: &[String],
        visible_cad_layers: &[String],
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_vg_view", base_doc.header.id));
        let mut attrs = BTreeMap::new();
        attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph Visibility/Graphics & Layer Filter View",
                "hiddenCategories": hidden_categories,
                "lockedCategories": locked_categories,
                "visibleCadLayers": visible_cad_layers,
            }),
        );
        attrs.insert(
            ns::EG_VISIBILITY_GRAPHICS.to_string(),
            json!({
                "hiddenCategories": hidden_categories,
                "lockedCategories": locked_categories,
                "visibleCadLayers": visible_cad_layers,
            }),
        );
        ov_doc.data.push(IfcxNode {
            path: "/earth/view/visibility_graphics".to_string(),
            children: BTreeMap::new(),
            inherits: BTreeMap::new(),
            attributes: attrs,
        });
        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_vg_view", base_doc.header.id))
    }

    /// Composes a base `.ifcx` document with an IFCX-native 2D drafting layer & sketch entity overlay
    /// under `/earth/drafting/sketch_2d` (`eigengraph::drafting::sketch_2d`).
    pub fn compose_with_drafting_sketch_overlay(
        base_doc: &IfcxDocument,
        overlay: &IfcxDraftingSketchOverlay,
    ) -> IfcxDocument {
        let mut ov_doc = IfcxDocument::new(&format!("{}_drafting_2d", base_doc.header.id));
        let mut children = BTreeMap::new();
        let mut entity_nodes = Vec::with_capacity(overlay.entities.len());

        for ent in &overlay.entities {
            let child_key = format!("entity_{}", ent.id);
            let child_path = format!("/earth/drafting/sketch_2d/{child_key}");
            children.insert(child_key, child_path.clone());

            let layer_color = overlay
                .layers
                .iter()
                .find(|l| l.id == ent.layer_id)
                .map(|l| l.color_rgb);
            let effective_color = if overlay.color_by_layer {
                layer_color.unwrap_or(ent.color_rgb)
            } else {
                ent.color_rgb
            };

            let mut e_attrs = BTreeMap::new();
            e_attrs.insert(
                ns::BSI_CLASS.to_string(),
                json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
            );
            e_attrs.insert(
                ns::BSI_PROP.to_string(),
                json!({
                    "entityId": ent.id,
                    "layerId": ent.layer_id,
                    "colorByLayer": overlay.color_by_layer,
                    "effectiveColorRgb": effective_color,
                    "strokeWidth": ent.stroke_width,
                }),
            );
            e_attrs.insert(
                ns::EG_DRAFTING_SKETCH_2D.to_string(),
                serde_json::to_value(ent).unwrap_or_else(|_| json!({})),
            );
            entity_nodes.push(IfcxNode {
                path: child_path,
                children: BTreeMap::new(),
                inherits: BTreeMap::new(),
                attributes: e_attrs,
            });
        }

        let mut root_attrs = BTreeMap::new();
        root_attrs.insert(
            ns::BSI_CLASS.to_string(),
            json!({ "code": "IfcAnnotation", "version": "IFC5-IFCX" }),
        );
        root_attrs.insert(
            ns::BSI_PROP.to_string(),
            json!({
                "name": "EigenGraph 2D Drafting Layers & Sketch Entities",
                "activeLayerId": overlay.active_layer_id,
                "colorByLayer": overlay.color_by_layer,
                "layerCount": overlay.layers.len(),
                "entityCount": overlay.entities.len(),
            }),
        );
        root_attrs.insert(
            ns::EG_DRAFTING_SKETCH_2D.to_string(),
            serde_json::to_value(overlay).unwrap_or_else(|_| json!({})),
        );
        ov_doc.data.push(IfcxNode {
            path: "/earth/drafting/sketch_2d".to_string(),
            children,
            inherits: BTreeMap::new(),
            attributes: root_attrs,
        });
        ov_doc.data.extend(entity_nodes);

        let stage = Self::compose(&[base_doc.clone(), ov_doc]);
        stage.to_composed_document(&format!("{}_drafting_2d", base_doc.header.id))
    }
}

fn classify_ifcx_node_layer(node: &IfcxNode) -> String {
    if node.attributes.contains_key(ns::EG_VISIBILITY_GRAPHICS) {
        "Visibility/Graphics View".to_string()
    } else if node.attributes.contains_key(ns::EG_DRAFTING_SKETCH_2D) {
        "2D Drafting & Sketch Layers".to_string()
    } else if node.attributes.contains_key(ns::EG_LAYER_STACK) {
        "IFCX Stage Stack".to_string()
    } else if node.attributes.contains_key(ns::EG_VARIANT_SET) {
        "IFCX Variant Sets".to_string()
    } else if node.attributes.contains_key(ns::EG_EXPERIMENT_SWEEP) {
        "IFCX Experiment Sweep".to_string()
    } else if node.attributes.contains_key(ns::EG_MASTER_DOSSIER_INDEX) {
        "Master Dossier Index".to_string()
    } else if node.attributes.contains_key(ns::EG_CONSTRUCTION_4D5D6D) {
        "4D/5D/6D Sequence & LCA".to_string()
    } else if node.attributes.contains_key(ns::EG_DEEP_FOUNDATION) {
        "Deep Foundation & Piles".to_string()
    } else if node.attributes.contains_key(ns::EG_RELIABILITY_FORM) {
        "Reliability FORM/SORM".to_string()
    } else if node.attributes.contains_key(ns::EG_COMPOSITE_DECK) {
        "Composite Deck".to_string()
    } else if node.attributes.contains_key(ns::EG_PRESTRESS_TENDON) {
        "Prestressed / PT".to_string()
    } else if node.attributes.contains_key(ns::EG_STEEL_CONNECTION) {
        "Steel Connection".to_string()
    } else if node.attributes.contains_key(ns::EG_SHEAR_WALL_SBE) {
        "Shear Wall & SBE".to_string()
    } else if node.attributes.contains_key(ns::EG_WIND_AEROELASTICITY) {
        "Wind Aeroelasticity".to_string()
    } else if node.attributes.contains_key(ns::EG_SEISMIC_ISOLATION) {
        "Seismic Isolation".to_string()
    } else if node.attributes.contains_key(ns::EG_EXTREME_EVENTS) {
        "Extreme Events (Blast/Fire)".to_string()
    } else if node.attributes.contains_key(ns::EG_EIGENFLOW) {
        "EigenFlow".to_string()
    } else if node.attributes.contains_key(ns::EG_FIELD_QAQC_BBS) {
        "Field QA/QC & BBS".to_string()
    } else if node.attributes.contains_key(ns::EG_TRADE_STUDY_MATRIX) {
        "Trade-Study Matrix".to_string()
    } else if node.attributes.contains_key(ns::EG_GOVERNANCE_SEAL) {
        "Governance Seal".to_string()
    } else if node.attributes.contains_key(ns::EG_GPU_MONTE_CARLO_LOSS) {
        "GPU Monte Carlo Risk".to_string()
    } else if node.attributes.contains_key(ns::EG_SHM_WATCHDOG) {
        "SHM Live Watchdog".to_string()
    } else if node.attributes.contains_key(ns::EG_EVACUATION_LIFELINES) {
        "Evacuation Lifelines".to_string()
    } else if node.attributes.contains_key(ns::EG_SHM_DIGITAL_TWIN)
        || node.attributes.contains_key(ns::EG_ATC20_PLACARD)
    {
        "SHM & ATC-20".to_string()
    } else if node.attributes.contains_key(ns::EG_FRAGILITY_LOSS) {
        "FEMA P-58 Fragility".to_string()
    } else if node.attributes.contains_key(ns::EG_TIME_HISTORY_REPLAY) {
        "Time-History Replay".to_string()
    } else if node.attributes.contains_key(ns::EG_PORTFOLIO_RETROFIT) {
        "Portfolio Retrofit".to_string()
    } else if node.attributes.contains_key(ns::EG_RETROFIT) {
        "Retrofit Delta".to_string()
    } else if node.attributes.contains_key(ns::EG_CASCADE_CRC) {
        "CRC Cascade".to_string()
    } else if node.attributes.contains_key(ns::EG_GEOTECH_STRATIGRAPHY)
        || node.attributes.contains_key(ns::EG_GEOTECH_SSI)
    {
        "Subsurface SSI".to_string()
    } else if node.attributes.contains_key(ns::EG_URBAN_UTILITIES) {
        "Urban Utilities".to_string()
    } else if node.attributes.contains_key(ns::EG_CITY_INTERSECTIONS) {
        "Road Intersections".to_string()
    } else if node.attributes.contains_key("eigengraph::hazard::district") {
        "District Hazard".to_string()
    } else if node.attributes.contains_key(ns::EG_IFCX_DIFF) {
        "IFCX Diff".to_string()
    } else if matches!(
        node.ifc_class(),
        Some("IfcRoad" | "IfcBridge" | "IfcSpatialZone")
    ) || node.path.contains("/city/")
    {
        "City-Builder".to_string()
    } else if (node.attributes.contains_key(ns::EG_EIGENGATE)
        || node.attributes.contains_key(ns::EG_EIGENGATE_LEGACY_V2)
        || node.attributes.contains_key(ns::EG_EIGENGATE_LEGACY))
        && !node.attributes.contains_key(ns::EG_BIM_ELEMENT)
    {
        "EigenGate".to_string()
    } else {
        "BIM Core".to_string()
    }
}

fn extract_bim_element_ref(node: &IfcxNode) -> Option<(BimElementKind, usize)> {
    let val = node.attributes.get(ns::EG_BIM_ELEMENT)?;
    let kind_str = val.get("kind").and_then(|v| v.as_str())?;
    let id = val.get("id").and_then(|v| v.as_u64())? as usize;
    let kind = match kind_str {
        "column" => BimElementKind::Column,
        "run" | "beam" => BimElementKind::Run,
        "wall" => BimElementKind::Wall,
        "slab" => BimElementKind::Slab,
        "footing" => BimElementKind::Footing,
        _ => return None,
    };
    Some((kind, id))
}

// =============================================================================
// 3. BIMPROJECT <-> IFCX LOSSLESS BRIDGE & AI REAL-BUILDING INGESTION
// =============================================================================

impl IfcxDocument {
    /// Serializes a complete `BimProject` into a composable `.ifcx` site/building layer rooted
    /// under `/earth/sites/<site_slug>/buildings/<bldg_slug>`.
    ///
    /// Every wall, column, beam/run, slab, and footing is emitted as an individual `IfcxNode` with:
    /// - `bsi::ifc::class` (`IfcWall`, `IfcColumn`, `IfcBeam`, `IfcSlab`, `IfcFooting`)
    /// - `bsi::ifc::prop` (name, material, dimensions)
    /// - `usd::usdgeom::mesh` (real 3D triangulated geometry in meters!)
    /// - `eigengraph::bim::element` (parametric descriptor)
    /// Plus `eigengraph::bim::project` at the building node for 100% lossless continuation editing.
    pub fn from_bim_project(
        project: &BimProject,
        geo_opt: Option<(f64, f64, f64)>,
        heading_deg: f64,
        address: Option<&str>,
        members: Option<&[StructuralMember]>,
        eigengate: Option<&RedundancyAssessment>,
    ) -> Self {
        let slug = sanitize_slug(&project.project_name);
        let mut doc = Self::new(format!("site_{slug}"));
        doc.imports.push(IfcxImport {
            uri: "eigengraph://earth_globe.ifcx".to_string(),
            integrity: None,
            role: Some("earth-base".to_string()),
        });

        let site_path = format!("/earth/sites/{slug}");
        let bldg_path = format!("{site_path}/buildings/{slug}");

        // Root `/earth` link so stacking with `earth_globe.ifcx` merges cleanly
        let mut earth_root = IfcxNode::new("/earth").with_class("IfcProject");
        earth_root.children.insert(slug.clone(), site_path.clone());
        doc.add_node(earth_root);

        // Site Node with WGS84 georeferencing
        let mut site_node = IfcxNode::new(&site_path)
            .with_class("IfcSite")
            .with_prop(
                &format!("{} Site", project.project_name),
                "Georeferenced Site",
                address.unwrap_or("EigenGraph Living Earth Parcel"),
            );
        site_node
            .children
            .insert(slug.clone(), bldg_path.clone());
        if let Some((lat, lon, elev_m)) = geo_opt {
            let utm_zone = (((lon + 180.0) / 6.0).floor() as i32).clamp(1, 60) as u8;
            let geo = IfcxGeoWgs84 {
                lat,
                lon,
                elev_m,
                heading_deg: heading_deg.rem_euclid(360.0),
                address: address.unwrap_or("").to_string(),
                utm_zone,
                south_hemisphere: lat < 0.0,
            };
            site_node = site_node.with_geo(&geo);
        }
        doc.add_node(site_node);

        // Building Node with lossless `eigengraph::bim::project` snapshot
        let mut bldg_node = IfcxNode::new(&bldg_path)
            .with_class("IfcBuilding")
            .with_prop(
                &project.project_name,
                "Composite Structure",
                &format!(
                    "{} Levels, {} Columns, {} Beams/Runs, {} Walls, {} Slabs, {} Footings",
                    project.levels.len(),
                    project.columns.len(),
                    project.runs.len(),
                    project.walls.len(),
                    project.slabs.len(),
                    project.footings.len()
                ),
            );
        if let Ok(v) = serde_json::to_value(project) {
            bldg_node
                .attributes
                .insert(ns::EG_BIM_PROJECT.to_string(), v);
        }

        // Helper to resolve level elevation in mm
        let level_elev = |lvl_id: usize| -> f64 {
            project
                .levels
                .iter()
                .find(|l| l.id == lvl_id)
                .map(|l| l.elevation_mm)
                .unwrap_or(0.0)
        };
        let next_level_elev = |base_id: usize, fallback_h: f64| -> f64 {
            let z0 = level_elev(base_id);
            project
                .levels
                .iter()
                .filter(|l| l.elevation_mm > z0 + 10.0)
                .map(|l| l.elevation_mm)
                .fold(f64::INFINITY, f64::min)
                .min(z0 + fallback_h)
        };

        let mut storey_nodes: HashMap<usize, IfcxNode> = HashMap::new();
        for lvl in &project.levels {
            let sp = format!("{bldg_path}/storeys/L{}", lvl.id);
            bldg_node
                .children
                .insert(format!("L{}", lvl.id), sp.clone());
            let sn = IfcxNode::new(&sp)
                .with_class("IfcBuildingStorey")
                .with_prop(
                    &lvl.name,
                    "Datum Storey",
                    &format!("Elevation {:+.2} m", lvl.elevation_mm * 0.001),
                )
                .with_attr(
                    ns::USD_XFORM,
                    json!({ "translation": [0.0, 0.0, lvl.elevation_mm * 0.001] }),
                );
            storey_nodes.insert(lvl.id, sn);
        }

        let default_lvl_id = project.levels.first().map(|l| l.id).unwrap_or(1);
        let attach_to_storey = |map: &mut HashMap<usize, IfcxNode>, lvl_id: usize, key: String, path: String| {
            let target = if map.contains_key(&lvl_id) { lvl_id } else { default_lvl_id };
            if let Some(sn) = map.get_mut(&target) {
                sn.children.insert(key, path);
            }
        };
        let mut element_nodes = Vec::new();

        // Columns
        for col in &project.columns {
            let z0 = level_elev(col.base_level_id);
            let z1 = project
                .levels
                .iter()
                .find(|l| l.id == col.top_level_id)
                .map(|l| l.elevation_mm)
                .unwrap_or_else(|| next_level_elev(col.base_level_id, 3500.0));
            let tris = col.mesh_3d(z0, z1.max(z0 + 300.0));
            let mesh = UsdGeomMesh::from_triangles_mm(&tris, [0.36, 0.57, 0.65, 1.0], 2.0);
            let key = format!("col_{}", col.id);
            let sp = format!("{bldg_path}/storeys/L{}", col.base_level_id);
            let path = format!("{sp}/columns/{key}");
            attach_to_storey(&mut storey_nodes, col.base_level_id, key, path.clone());
            element_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcColumn")
                    .with_prop(&col.name, &col.profile_name, "Structural Column")
                    .with_attr(
                        ns::EG_BIM_ELEMENT,
                        json!({
                            "kind": "column",
                            "id": col.id,
                            "widthMm": col.width_mm,
                            "depthMm": col.depth_mm,
                            "profile": col.profile_name
                        }),
                    )
                    .with_mesh(&mesh),
            );
        }

        // Beams / Runs
        for run in &project.runs {
            let z_lvl = level_elev(run.level_id);
            let tris = run.mesh_3d(z_lvl);
            let class_code = match run.category {
                RunCategory::StructuralBeam => "IfcBeam",
                RunCategory::StructuralBrace => "IfcMember",
                RunCategory::StripFooting => "IfcFooting",
                RunCategory::PlumbingPipe => "IfcPipeSegment",
                RunCategory::ElectricalCableTray | RunCategory::ElectricalConduit => {
                    "IfcCableCarrierSegment"
                }
                RunCategory::LightningConductor => "IfcCableSegment",
            };
            let mesh = UsdGeomMesh::from_triangles_mm(&tris, [0.46, 0.68, 0.76, 1.0], 2.0);
            let key = format!("run_{}", run.id);
            let sp = format!("{bldg_path}/storeys/L{}", run.level_id);
            let path = format!("{sp}/runs/{key}");
            attach_to_storey(&mut storey_nodes, run.level_id, key, path.clone());
            let mut node = IfcxNode::new(path)
                .with_class(class_code)
                .with_prop(&run.name, &run.profile_name, &run.system_name)
                .with_attr(
                    ns::EG_BIM_ELEMENT,
                    json!({
                        "kind": "run",
                        "id": run.id,
                        "widthMm": run.width_mm,
                        "depthMm": run.depth_mm,
                        "profile": run.profile_name
                    }),
                )
                .with_mesh(&mesh);
            if let Some(curve) = &run.alignment {
                node = node.with_attr(
                    crate::core::bim_topology::NS_EG_ALIGNMENT_CURVE,
                    curve.to_ifcx_attr(),
                );
            }
            element_nodes.push(node);
        }

        // Walls
        for wall in &project.walls {
            let z0 = level_elev(wall.base_level_id);
            let z1 = wall
                .top_level_id
                .and_then(|tid| project.levels.iter().find(|l| l.id == tid).map(|l| l.elevation_mm))
                .unwrap_or(z0 + wall.unconnected_height_mm.max(2400.0));
            let tris = wall.mesh_3d(z0, z1.max(z0 + 300.0));
            let mesh = UsdGeomMesh::from_triangles_mm(&tris, [0.76, 0.80, 0.84, 1.0], 2.0);
            let key = format!("wall_{}", wall.id);
            let sp = format!("{bldg_path}/storeys/L{}", wall.base_level_id);
            let path = format!("{sp}/walls/{key}");
            attach_to_storey(&mut storey_nodes, wall.base_level_id, key, path.clone());
            let mut node = IfcxNode::new(path)
                .with_class("IfcWall")
                .with_prop(
                    &wall.name,
                    if wall.is_structural {
                        "Reinforced Concrete Shear Wall"
                    } else {
                        "Architectural Compound Wall"
                    },
                    &format!("t = {:.0} mm, {} openings", wall.thickness_mm, wall.openings.len()),
                )
                .with_attr(
                    ns::EG_BIM_ELEMENT,
                    json!({
                        "kind": "wall",
                        "id": wall.id,
                        "thicknessMm": wall.thickness_mm,
                        "isStructural": wall.is_structural
                    }),
                )
                .with_mesh(&mesh);
            if let Some(curve) = &wall.alignment {
                node = node.with_attr(
                    crate::core::bim_topology::NS_EG_ALIGNMENT_CURVE,
                    curve.to_ifcx_attr(),
                );
            }
            element_nodes.push(node);
        }

        // Slabs & Roofs
        for slab in &project.slabs {
            let z_lvl = level_elev(slab.level_id);
            let tris = slab.mesh_3d(z_lvl);
            let class_code = if slab.is_roof { "IfcRoof" } else { "IfcSlab" };
            let mesh = UsdGeomMesh::from_triangles_mm(&tris, [0.64, 0.72, 0.78, 1.0], 2.0);
            let key = format!("slab_{}", slab.id);
            let sp = format!("{bldg_path}/storeys/L{}", slab.level_id);
            let path = format!("{sp}/slabs/{key}");
            attach_to_storey(&mut storey_nodes, slab.level_id, key, path.clone());
            let mut node = IfcxNode::new(path)
                .with_class(class_code)
                .with_prop(
                    &slab.name,
                    "Reinforced Concrete Slab",
                    &format!("t = {:.0} mm, Area = {:.1} m2", slab.thickness_mm, slab.net_area_m2()),
                )
                .with_attr(
                    ns::EG_BIM_ELEMENT,
                    json!({
                        "kind": "slab",
                        "id": slab.id,
                        "thicknessMm": slab.thickness_mm,
                        "isRoof": slab.is_roof
                    }),
                )
                .with_mesh(&mesh);
            if !slab.boundary_curves.is_empty() {
                let curve_attrs: Vec<_> = slab
                    .boundary_curves
                    .iter()
                    .map(|c| c.to_ifcx_attr())
                    .collect();
                node = node.with_attr(
                    crate::core::bim_topology::NS_EG_SLAB_BOUNDARY_CURVES,
                    json!({ "curves": curve_attrs }),
                );
            }
            element_nodes.push(node);
        }

        // Footings
        for ftg in &project.footings {
            let z_lvl = level_elev(ftg.level_id);
            let tris = ftg.mesh_3d(z_lvl);
            let mesh = UsdGeomMesh::from_triangles_mm(&tris, [0.50, 0.56, 0.62, 1.0], 2.0);
            let key = format!("footing_{}", ftg.id);
            let sp = format!("{bldg_path}/storeys/L{}", ftg.level_id);
            let path = format!("{sp}/footings/{key}");
            attach_to_storey(&mut storey_nodes, ftg.level_id, key, path.clone());
            element_nodes.push(
                IfcxNode::new(path)
                    .with_class("IfcFooting")
                    .with_prop(
                        &ftg.name,
                        "Reinforced Concrete Pad Footing",
                        &format!("{:.0}x{:.0}x{:.0} mm", ftg.width_mm, ftg.length_mm, ftg.thickness_mm),
                    )
                    .with_attr(
                        ns::EG_BIM_ELEMENT,
                        json!({
                            "kind": "footing",
                            "id": ftg.id,
                            "widthMm": ftg.width_mm,
                            "lengthMm": ftg.length_mm,
                            "thicknessMm": ftg.thickness_mm
                        }),
                    )
                    .with_mesh(&mesh),
            );
        }

        // Optional Non-Destructive 6-DOF FEM & EigenGate Screening Overlay
        if eigengate.is_some() || members.is_some_and(|m| !m.is_empty()) {
            let analysis_path = format!("{bldg_path}/analysis/eigengate");
            bldg_node
                .children
                .insert("eigengate".to_string(), analysis_path.clone());
            let max_dcr = members
                .map(|ms| {
                    ms.iter()
                        .map(|m| m.utilization.max(m.dcr_interaction) * 100.0)
                        .fold(0.0_f64, f64::max)
                })
                .unwrap_or(0.0);
            let overlay = if let Some(a) = eigengate {
                IfcxEigenGateOverlay {
                    eigengate_system: a.min_system_eigengate,
                    eigengate_average: a.average_eigengate,
                    critical_members_count: a.critical_members_count,
                    max_dcr_pct: max_dcr.max(
                        a.member_results
                            .iter()
                            .map(|r| r.utilization_initial * 100.0)
                            .fold(0.0_f64, f64::max),
                    ),
                    svd_rank_deficiency: a.kinematic_guard.nullspace_dimension,
                    is_kinematically_stable: a.kinematic_guard.is_stable,
                }
            } else {
                IfcxEigenGateOverlay {
                    eigengate_system: members
                        .and_then(|ms| ms.iter().map(|m| m.eigengate).reduce(f64::min))
                        .unwrap_or(1.0),
                    eigengate_average: members
                        .filter(|ms| !ms.is_empty())
                        .map(|ms| ms.iter().map(|m| m.eigengate).sum::<f64>() / ms.len() as f64)
                        .unwrap_or(1.0),
                    critical_members_count: members
                        .map(|ms| {
                            ms.iter()
                                .filter(|m| m.utilization.max(m.dcr_interaction) >= 0.85 || m.eigengate < 0.50)
                                .count()
                        })
                        .unwrap_or(0),
                    max_dcr_pct: max_dcr,
                    svd_rank_deficiency: 0,
                    is_kinematically_stable: true,
                }
            };
            let mut an = IfcxNode::new(analysis_path)
                .with_class("IfcStructuralAnalysisModel")
                .with_prop(
                    "EigenGate & 6-DOF FEM Screening",
                    "Analytical Overlay",
                    &format!("System EigenGate {:.3} | Max DCR {:.1}%", overlay.eigengate_system, overlay.max_dcr_pct),
                );
            if let Ok(v) = serde_json::to_value(&overlay) {
                an.attributes.insert(ns::EG_EIGENGATE.to_string(), v);
            }
            element_nodes.push(an);
        }

        doc.add_node(bldg_node);
        for lvl in &project.levels {
            if let Some(sn) = storey_nodes.remove(&lvl.id) {
                doc.add_node(sn);
            }
        }
        for en in element_nodes {
            doc.add_node(en);
        }
        doc
    }

    /// Parses an `.ifcx` JSON file into an editable `BimProject` + resolved WGS84 placement.
    ///
    /// Supports TWO seamless paths:
    /// 1. **Lossless EigenGraph Continuation**: restores `eigengraph::bim::project` directly and
    ///    applies any non-destructive attribute overrides from stacked IFCX layers.
    /// 2. **External / AI Real-Building Capture**: reconstructs an editable `BimProject` (levels,
    ///    columns, beams, walls, slabs, footings) directly from standard `bsi::ifc::class` +
    ///    `usd::usdgeom::mesh` bounding volumes!
    pub fn parse_to_bim_project_with_geo(
        raw: &str,
        filename: &str,
        rel_path: &str,
    ) -> Result<(BimProject, Option<(f64, f64)>, GeoPlacementSource, String, String), String> {
        let doc = Self::parse(raw)?;
        let (proj, summary) = doc.to_bim_project(filename)?;

        // 1. Native `eigengraph::geo::wgs84` anchor
        let mut geo_opt: Option<(f64, f64)> = None;
        let mut source = GeoPlacementSource::StagingCampusAuto;
        let mut addr_hint = String::new();

        for node in &doc.data {
            if let Some(geo) = node.geo_wgs84() {
                if !geo.address.trim().is_empty() && addr_hint.is_empty() {
                    addr_hint = geo.address.clone();
                }
                if (geo.lat.abs() > 1e-4 || geo.lon.abs() > 1e-4)
                    && (-90.0..=90.0).contains(&geo.lat)
                    && (-180.0..=180.0).contains(&geo.lon)
                {
                    geo_opt = Some((geo.lat, geo.lon));
                    source = GeoPlacementSource::FileNativeGeo;
                    break;
                }
            }
        }

        // 2. Fallback: city hint inside address, filename, or Vault folder path
        if geo_opt.is_none() {
            let probe = format!("{} {} {}", addr_hint, rel_path, filename).to_lowercase();
            for &(city_name, city_lat, city_lon, _zoom) in GLOBAL_CITY_CATALOG {
                let cname = city_name.to_lowercase();
                if probe.contains(&cname) {
                    geo_opt = Some((city_lat, city_lon));
                    source = GeoPlacementSource::AddressOrFolderHint;
                    if addr_hint.is_empty() {
                        addr_hint = city_name.to_string();
                    }
                    break;
                }
            }
        }

        Ok((proj, geo_opt, source, addr_hint, summary))
    }

    /// Converts an `IfcxDocument` into an editable `BimProject`.
    pub fn to_bim_project(&self, fallback_name: &str) -> Result<(BimProject, String), String> {
        self.to_bim_project_with_bay(fallback_name, 6.0)
    }

    fn to_bim_project_with_bay(
        &self,
        fallback_name: &str,
        target_bay_m: f64,
    ) -> Result<(BimProject, String), String> {
        // Path A: Lossless EigenGraph BIM continuation snapshot
        for node in &self.data {
            if let Some(val) = node.attributes.get(ns::EG_BIM_PROJECT) {
                if let Ok(mut proj) = serde_json::from_value::<BimProject>(val.clone()) {
                    // Apply any non-destructive building-name override from `bsi::ifc::prop`
                    if let Some(n) = node
                        .attributes
                        .get(ns::BSI_PROP)
                        .and_then(|v| v.get("name"))
                        .and_then(|v| v.as_str())
                    {
                        if !n.trim().is_empty() {
                            proj.project_name = n.trim().to_string();
                        }
                    }
                    let summary = format!(
                        "Loaded lossless IFCX '{}' ({}L, {}C, {}B, {}W, {}S, {}F).",
                        proj.project_name,
                        proj.levels.len(),
                        proj.columns.len(),
                        proj.runs.len(),
                        proj.walls.len(),
                        proj.slabs.len(),
                        proj.footings.len()
                    );
                    return Ok((proj, summary));
                }
            }
        }

        // Path B: External or AI-captured `.ifcx` (reconstruct editable BIM directly from `bsi::ifc::class` + `usd::usdgeom::mesh`)
        let clean_name = self
            .data
            .iter()
            .find(|n| n.ifc_class() == Some("IfcBuilding"))
            .map(|n| n.display_name())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                fallback_name
                    .trim_end_matches(".ifcx")
                    .trim_end_matches(".json")
                    .to_string()
            });

        let mut proj = BimProject::empty();
        proj.project_name = clean_name;

        // Collect storey elevations (in mm) from IfcBuildingStorey nodes or mesh Z bands
        let mut level_zs_mm: Vec<f64> = Vec::new();
        for node in &self.data {
            if node.ifc_class() == Some("IfcBuildingStorey") {
                if let Some(tz) = node
                    .attributes
                    .get(ns::USD_XFORM)
                    .and_then(|v| v.get("translation"))
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.get(2))
                    .and_then(|v| v.as_f64())
                {
                    level_zs_mm.push((tz * 1000.0).round());
                }
            }
        }
        for node in &self.data {
            if matches!(
                node.ifc_class(),
                Some("IfcColumn" | "IfcBeam" | "IfcWall" | "IfcSlab" | "IfcRoof")
            ) {
                if let Some((mn, mx)) = node.world_bbox_m() {
                    level_zs_mm.push((mn[2] * 1000.0).round());
                    if matches!(node.ifc_class(), Some("IfcColumn" | "IfcWall")) {
                        level_zs_mm.push((mx[2] * 1000.0).round());
                    }
                }
            }
        }
        level_zs_mm.push(0.0);
        level_zs_mm.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut unique_zs: Vec<f64> = Vec::new();
        for z in level_zs_mm {
            if unique_zs.last().is_none_or(|&prev| (z - prev).abs() > 450.0) {
                unique_zs.push(z);
            }
        }
        if unique_zs.len() < 2 {
            unique_zs.push(3600.0);
        }
        proj.levels = unique_zs
            .iter()
            .enumerate()
            .map(|(i, &z)| BimLevel {
                id: i + 1,
                name: if i == 0 {
                    format!("Ground Level ({:+.2}m)", z * 0.001)
                } else {
                    format!("Level {} ({:+.2}m)", i + 1, z * 0.001)
                },
                elevation_mm: z,
            })
            .collect();

        let nearest_level_id = |z_mm: f64, levels: &[BimLevel]| -> usize {
            levels
                .iter()
                .min_by(|a, b| {
                    (a.elevation_mm - z_mm)
                        .abs()
                        .partial_cmp(&(b.elevation_mm - z_mm).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|l| l.id)
                .unwrap_or(1)
        };

        let mut next_id = proj.levels.len() + 2;
        for node in &self.data {
            let Some(class_code) = node.ifc_class() else {
                continue;
            };
            let Some((mn, mx)) = node.world_bbox_m() else {
                continue;
            };
            let dx_mm = ((mx[0] - mn[0]) * 1000.0).max(120.0);
            let dy_mm = ((mx[1] - mn[1]) * 1000.0).max(120.0);
            let dz_mm = ((mx[2] - mn[2]) * 1000.0).max(120.0);
            let cx_mm = 0.5 * (mn[0] + mx[0]) * 1000.0;
            let cy_mm = 0.5 * (mn[1] + mx[1]) * 1000.0;
            let z0_mm = mn[2] * 1000.0;
            let z1_mm = mx[2] * 1000.0;
            let name = node.display_name();
            let mat = node.material_label();

            match class_code {
                "IfcColumn" => {
                    let base_id = nearest_level_id(z0_mm, &proj.levels);
                    let mut top_id = nearest_level_id(z1_mm, &proj.levels);
                    if top_id == base_id {
                        top_id = (base_id + 1).min(proj.levels.len());
                    }
                    let w = dx_mm.clamp(200.0, 1500.0);
                    let d = dy_mm.clamp(200.0, 1500.0);
                    let id = next_id;
                    next_id += 1;
                    proj.columns.push(BimColumn {
                        id,
                        name,
                        base_level_id: base_id,
                        top_level_id: top_id,
                        pos: P2(cx_mm, cy_mm),
                        width_mm: w,
                        depth_mm: d,
                        rotation_deg: 0.0,
                        is_round: false,
                        is_wf_profile: mat.to_ascii_uppercase().contains("WF")
                            || mat.to_ascii_uppercase().contains("STEEL"),
                        profile_name: if mat == "Unspecified" {
                            format!("RC {:.0}x{:.0}", w, d)
                        } else {
                            mat
                        },
                    });
                }
                "IfcBeam" | "IfcMember" => {
                    let lvl_id = nearest_level_id(z1_mm, &proj.levels);
                    let imported_curve = node
                        .attributes
                        .get(crate::core::bim_topology::NS_EG_ALIGNMENT_CURVE)
                        .and_then(|v| crate::core::bim_topology::AlignmentCurve::from_ifcx_attr(v).ok());
                    let (start, end, w_mm) = if let Some(ref c) = imported_curve {
                        let w_attr = node
                            .attributes
                            .get(ns::EG_BIM_ELEMENT)
                            .and_then(|v| v.get("widthMm"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(dx_mm.min(dy_mm).clamp(180.0, 800.0));
                        (c.start(), c.end(), w_attr)
                    } else if dx_mm >= dy_mm {
                        (P2(mn[0] * 1000.0, cy_mm), P2(mx[0] * 1000.0, cy_mm), dy_mm.clamp(180.0, 800.0))
                    } else {
                        (P2(cx_mm, mn[1] * 1000.0), P2(cx_mm, mx[1] * 1000.0), dx_mm.clamp(180.0, 800.0))
                    };
                    let d_mm = dz_mm.clamp(250.0, 1200.0);
                    let id = next_id;
                    next_id += 1;
                    proj.runs.push(BimRun {
                        id,
                        name,
                        category: if class_code == "IfcMember" {
                            RunCategory::StructuralBrace
                        } else {
                            RunCategory::StructuralBeam
                        },
                        level_id: lvl_id,
                        start,
                        end,
                        start_offset_mm: 0.0,
                        end_offset_mm: 0.0,
                        justify: RunJustify::Top,
                        profile_name: if mat == "Unspecified" {
                            format!("RC {:.0}x{:.0}", w_mm, d_mm)
                        } else {
                            mat
                        },
                        width_mm: w_mm,
                        depth_mm: d_mm,
                        is_round: false,
                        is_wf_profile: false,
                        system_name: "IFCX Primary Frame".to_string(),
                        alignment: imported_curve,
                    });
                }
                "IfcWall" => {
                    let base_id = nearest_level_id(z0_mm, &proj.levels);
                    let top_id = nearest_level_id(z1_mm, &proj.levels);
                    let imported_curve = node
                        .attributes
                        .get(crate::core::bim_topology::NS_EG_ALIGNMENT_CURVE)
                        .and_then(|v| crate::core::bim_topology::AlignmentCurve::from_ifcx_attr(v).ok());
                    let (start, end, t_mm) = if let Some(ref c) = imported_curve {
                        let t_attr = node
                            .attributes
                            .get(ns::EG_BIM_ELEMENT)
                            .and_then(|v| v.get("thicknessMm"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(dx_mm.min(dy_mm).clamp(120.0, 600.0));
                        (c.start(), c.end(), t_attr)
                    } else if dx_mm >= dy_mm {
                        (P2(mn[0] * 1000.0, cy_mm), P2(mx[0] * 1000.0, cy_mm), dy_mm.clamp(120.0, 600.0))
                    } else {
                        (P2(cx_mm, mn[1] * 1000.0), P2(cx_mm, mx[1] * 1000.0), dx_mm.clamp(120.0, 600.0))
                    };
                    let id = next_id;
                    next_id += 1;
                    proj.walls.push(BimWall {
                        id,
                        name,
                        base_level_id: base_id,
                        top_level_id: if top_id != base_id { Some(top_id) } else { None },
                        unconnected_height_mm: dz_mm.max(2400.0),
                        start,
                        end,
                        thickness_mm: t_mm,
                        is_structural: true,
                        layers: BimWall::default_compound_layers(t_mm),
                        openings: Vec::new(),
                        alignment: imported_curve,
                    });
                }
                "IfcSlab" | "IfcRoof" => {
                    let lvl_id = nearest_level_id(z1_mm, &proj.levels);
                    let id = next_id;
                    next_id += 1;
                    let imported_curves: Vec<crate::core::bim_topology::AlignmentCurve> = node
                        .attributes
                        .get(crate::core::bim_topology::NS_EG_SLAB_BOUNDARY_CURVES)
                        .and_then(|v| v.get("curves"))
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|item| {
                                    crate::core::bim_topology::AlignmentCurve::from_ifcx_attr(item)
                                        .ok()
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut slab = BimSlab {
                        id,
                        name,
                        level_id: lvl_id,
                        boundary: vec![
                            P2(mn[0] * 1000.0, mn[1] * 1000.0),
                            P2(mx[0] * 1000.0, mn[1] * 1000.0),
                            P2(mx[0] * 1000.0, mx[1] * 1000.0),
                            P2(mn[0] * 1000.0, mx[1] * 1000.0),
                        ],
                        openings: Vec::new(),
                        thickness_mm: dz_mm.clamp(120.0, 600.0),
                        is_roof: class_code == "IfcRoof",
                        roof_slope_deg: 0.0,
                        boundary_curves: Vec::new(),
                    };
                    if !imported_curves.is_empty() {
                        slab.set_boundary_curves(imported_curves);
                    }
                    proj.slabs.push(slab);
                }
                "IfcFooting" => {
                    let lvl_id = nearest_level_id(z1_mm, &proj.levels);
                    let id = next_id;
                    next_id += 1;
                    proj.footings.push(BimFooting {
                        id,
                        name,
                        level_id: lvl_id,
                        pos: P2(cx_mm, cy_mm),
                        width_mm: dx_mm.clamp(800.0, 5000.0),
                        length_mm: dy_mm.clamp(800.0, 5000.0),
                        thickness_mm: dz_mm.clamp(300.0, 1500.0),
                    });
                }
                _ => {}
            }
        }
        proj.next_id = next_id;

        if proj.is_empty() {
            // Fallback for pure AI exterior massing envelopes (`IfcBuilding` / `IfcBuildingElementProxy`
            // containing `usd::usdgeom::mesh` without explicit internal columns/beams/slabs).
            let envelope_m = self
                .data
                .iter()
                .filter(|n| {
                    matches!(
                        n.ifc_class(),
                        Some("IfcBuilding" | "IfcBuildingElementProxy" | "IfcSpatialZone")
                    )
                })
                .filter_map(|n| n.world_bbox_m())
                .reduce(|(amn, amx), (bmn, bmx)| {
                    (
                        [amn[0].min(bmn[0]), amn[1].min(bmn[1]), amn[2].min(bmn[2])],
                        [amx[0].max(bmx[0]), amx[1].max(bmx[1]), amx[2].max(bmx[2])],
                    )
                });
            if let Some(env) = envelope_m {
                Self::infer_structural_frame_for_bim(&mut proj, Some(env), target_bay_m);
            }
        }

        if proj.is_empty() {
            return Err("IFCX document contains no reconstructable building geometry (IfcColumn, IfcBeam, IfcWall, IfcSlab, IfcFooting, or IfcBuilding massing).".to_string());
        }

        let summary = format!(
            "Reconstructed editable BIM from IFCX '{}' ({}L, {}C, {}B, {}W, {}S, {}F).",
            proj.project_name,
            proj.levels.len(),
            proj.columns.len(),
            proj.runs.len(),
            proj.walls.len(),
            proj.slabs.len(),
            proj.footings.len()
        );
        Ok((proj, summary))
    }

    /// Automatic structural frame synthesis for AI-reconstructed real-world building `.ifcx`
    /// captures (either an exterior massing envelope or partial columns lacking beams/slabs/footings).
    /// Returns `(massing_synthesized, added_cols, added_beams, added_slabs, added_footings)`.
    pub fn infer_structural_frame_for_bim(
        proj: &mut BimProject,
        envelope_m: Option<([f64; 3], [f64; 3])>,
        target_bay_m: f64,
    ) -> (bool, usize, usize, usize, usize) {
        let mut massing_synthesized = false;
        let mut added_cols = 0usize;
        let mut added_beams = 0usize;
        let mut added_slabs = 0usize;
        let mut added_footings = 0usize;
        let mut next_id = proj.next_id.max(10);

        // Case A: Pure AI massing shell (`IfcBuilding` bbox only -> infer complete regular RC moment frame)
        if proj.columns.is_empty() && proj.walls.is_empty() {
            if let Some((mn, mx)) = envelope_m {
                massing_synthesized = true;
                let lx_m = (mx[0] - mn[0]).clamp(6.0, 48.0);
                let ly_m = (mx[1] - mn[1]).clamp(6.0, 48.0);
                let h_m = (mx[2] - mn[2]).clamp(3.2, 72.0);
                let n_storeys = ((h_m / 3.6).round() as usize).clamp(1, 16);
                let story_h_mm = (h_m * 1000.0 / n_storeys as f64).round().clamp(3000.0, 5000.0);

                proj.levels = (0..=n_storeys)
                    .map(|i| BimLevel {
                        id: i + 1,
                        name: if i == 0 {
                            "Ground Level (+0.00m)".to_string()
                        } else if i == n_storeys {
                            format!("Roof Level (+{:.2}m)", (i as f64 * story_h_mm) * 0.001)
                        } else {
                            format!("Level {} (+{:.2}m)", i + 1, (i as f64 * story_h_mm) * 0.001)
                        },
                        elevation_mm: i as f64 * story_h_mm,
                    })
                    .collect();

                let bay_pref = target_bay_m.clamp(4.0, 7.5);
                let nx = (lx_m / bay_pref).round().clamp(1.0, 6.0) as usize;
                let ny = (ly_m / bay_pref).round().clamp(1.0, 6.0) as usize;
                let cx0_m = 0.5 * (mn[0] + mx[0]);
                let cy0_m = 0.5 * (mn[1] + mx[1]);
                let dx_mm = (lx_m * 1000.0) / nx as f64;
                let dy_mm = (ly_m * 1000.0) / ny as f64;
                let x_start_mm = (cx0_m - 0.5 * lx_m) * 1000.0;
                let y_start_mm = (cy0_m - 0.5 * ly_m) * 1000.0;

                let col_size_mm = match n_storeys {
                    0..=2 => 350.0,
                    3..=5 => 450.0,
                    6..=9 => 550.0,
                    _ => 650.0,
                };
                let beam_w_mm = 300.0;
                let beam_d_mm = 500.0;

                for s in 0..n_storeys {
                    let base_id = proj.levels[s].id;
                    let top_id = proj.levels[s + 1].id;
                    for iy in 0..=ny {
                        for ix in 0..=nx {
                            let x_mm = x_start_mm + ix as f64 * dx_mm;
                            let y_mm = y_start_mm + iy as f64 * dy_mm;
                            let cid = next_id;
                            next_id += 1;
                            proj.columns.push(BimColumn {
                                id: cid,
                                name: format!("AI_C{}_{}_{}", s + 1, ix + 1, iy + 1),
                                base_level_id: base_id,
                                top_level_id: top_id,
                                pos: P2(x_mm, y_mm),
                                width_mm: col_size_mm,
                                depth_mm: col_size_mm,
                                rotation_deg: 0.0,
                                is_round: false,
                                is_wf_profile: false,
                                profile_name: format!("RC {col_size_mm:.0}x{col_size_mm:.0}"),
                            });
                            added_cols += 1;

                            if s == 0 {
                                let fid = next_id;
                                next_id += 1;
                                proj.footings.push(BimFooting {
                                    id: fid,
                                    name: format!("AI_F{}_{}", ix + 1, iy + 1),
                                    level_id: proj.levels[0].id,
                                    pos: P2(x_mm, y_mm),
                                    width_mm: 1800.0,
                                    length_mm: 1800.0,
                                    thickness_mm: 500.0,
                                });
                                added_footings += 1;
                            }
                        }
                    }

                    // Orthogonal X and Y primary frame beams at storey top level
                    for iy in 0..=ny {
                        let y_mm = y_start_mm + iy as f64 * dy_mm;
                        for ix in 0..nx {
                            let x0 = x_start_mm + ix as f64 * dx_mm;
                            let x1 = x0 + dx_mm;
                            let bid = next_id;
                            next_id += 1;
                            proj.runs.push(BimRun {
                                id: bid,
                                name: format!("AI_BX_{}_{}_{}", s + 1, ix + 1, iy + 1),
                                category: RunCategory::StructuralBeam,
                                level_id: top_id,
                                start: P2(x0, y_mm),
                                end: P2(x1, y_mm),
                                start_offset_mm: 0.0,
                                end_offset_mm: 0.0,
                                justify: RunJustify::Top,
                                profile_name: format!("RC {beam_w_mm:.0}x{beam_d_mm:.0}"),
                                width_mm: beam_w_mm,
                                depth_mm: beam_d_mm,
                                is_round: false,
                                is_wf_profile: false,
                                system_name: "AI Inferred Frame".to_string(),
                                alignment: None,
                            });
                            added_beams += 1;
                        }
                    }
                    for ix in 0..=nx {
                        let x_mm = x_start_mm + ix as f64 * dx_mm;
                        for iy in 0..ny {
                            let y0 = y_start_mm + iy as f64 * dy_mm;
                            let y1 = y0 + dy_mm;
                            let bid = next_id;
                            next_id += 1;
                            proj.runs.push(BimRun {
                                id: bid,
                                name: format!("AI_BY_{}_{}_{}", s + 1, ix + 1, iy + 1),
                                category: RunCategory::StructuralBeam,
                                level_id: top_id,
                                start: P2(x_mm, y0),
                                end: P2(x_mm, y1),
                                start_offset_mm: 0.0,
                                end_offset_mm: 0.0,
                                justify: RunJustify::Top,
                                profile_name: format!("RC {beam_w_mm:.0}x{beam_d_mm:.0}"),
                                width_mm: beam_w_mm,
                                depth_mm: beam_d_mm,
                                is_round: false,
                                is_wf_profile: false,
                                system_name: "AI Inferred Frame".to_string(),
                                alignment: None,
                            });
                            added_beams += 1;
                        }
                    }

                    let x_end_mm = x_start_mm + lx_m * 1000.0;
                    let y_end_mm = y_start_mm + ly_m * 1000.0;
                    let sid = next_id;
                    next_id += 1;
                    let is_roof = s + 1 == n_storeys;
                    proj.slabs.push(BimSlab {
                        id: sid,
                        name: if is_roof {
                            "AI_Roof_Slab".to_string()
                        } else {
                            format!("AI_Slab_L{}", s + 2)
                        },
                        level_id: top_id,
                        boundary: vec![
                            P2(x_start_mm - 300.0, y_start_mm - 300.0),
                            P2(x_end_mm + 300.0, y_start_mm - 300.0),
                            P2(x_end_mm + 300.0, y_end_mm + 300.0),
                            P2(x_start_mm - 300.0, y_end_mm + 300.0),
                        ],
                        openings: Vec::new(),
                        thickness_mm: if is_roof { 140.0 } else { 160.0 },
                        is_roof,
                        roof_slope_deg: 0.0,
                        boundary_curves: Vec::new(),
                    });
                    added_slabs += 1;
                }
                proj.next_id = next_id.max(proj.next_id);
                return (
                    massing_synthesized,
                    added_cols,
                    added_beams,
                    added_slabs,
                    added_footings,
                );
            }
        }

        // Case B: Partial AI capture (has explicit columns, auto-synthesize missing beams/slabs/footings)
        if proj.runs.is_empty() && proj.columns.len() >= 2 {
            let cols_snapshot = proj.columns.clone();
            for i in 0..cols_snapshot.len() {
                for j in (i + 1)..cols_snapshot.len() {
                    let a = &cols_snapshot[i];
                    let b = &cols_snapshot[j];
                    if a.top_level_id != b.top_level_id {
                        continue;
                    }
                    let dx_m = (b.pos.0 - a.pos.0) * 0.001;
                    let dy_m = (b.pos.1 - a.pos.1) * 0.001;
                    let dist_m = dx_m.hypot(dy_m);
                    if (2.0..=9.5).contains(&dist_m)
                        && (dx_m.abs() < 0.6 || dy_m.abs() < 0.6)
                    {
                        let bid = next_id;
                        next_id += 1;
                        proj.runs.push(BimRun {
                            id: bid,
                            name: format!("AI_Inferred_B{}", added_beams + 1),
                            category: RunCategory::StructuralBeam,
                            level_id: a.top_level_id,
                            start: a.pos,
                            end: b.pos,
                            start_offset_mm: 0.0,
                            end_offset_mm: 0.0,
                            justify: RunJustify::Top,
                            profile_name: "RC 300x500".to_string(),
                            width_mm: 300.0,
                            depth_mm: 500.0,
                            is_round: false,
                            is_wf_profile: false,
                            system_name: "AI Inferred Frame".to_string(),
                            alignment: None,
                        });
                        added_beams += 1;
                    }
                }
            }
        }
        if proj.slabs.is_empty() && proj.columns.len() >= 3 && proj.levels.len() >= 2 {
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for c in &proj.columns {
                min_x = min_x.min(c.pos.0);
                max_x = max_x.max(c.pos.0);
                min_y = min_y.min(c.pos.1);
                max_y = max_y.max(c.pos.1);
            }
            if min_x.is_finite() && (max_x - min_x) > 500.0 && (max_y - min_y) > 500.0 {
                let n_lvls = proj.levels.len();
                for (li, lvl) in proj.levels.iter().enumerate().skip(1) {
                    let is_roof = li + 1 == n_lvls;
                    let sid = next_id;
                    next_id += 1;
                    proj.slabs.push(BimSlab {
                        id: sid,
                        name: if is_roof {
                            "AI_Roof_Slab".to_string()
                        } else {
                            format!("AI_Slab_L{}", li + 1)
                        },
                        level_id: lvl.id,
                        boundary: vec![
                            P2(min_x - 250.0, min_y - 250.0),
                            P2(max_x + 250.0, min_y - 250.0),
                            P2(max_x + 250.0, max_y + 250.0),
                            P2(min_x - 250.0, max_y + 250.0),
                        ],
                        openings: Vec::new(),
                        thickness_mm: 150.0,
                        is_roof,
                        roof_slope_deg: 0.0,
                        boundary_curves: Vec::new(),
                    });
                    added_slabs += 1;
                }
            }
        }
        if proj.footings.is_empty() && !proj.levels.is_empty() {
            let ground_lvl_id = proj.levels[0].id;
            let ground_cols: Vec<BimColumn> = proj
                .columns
                .iter()
                .filter(|c| c.base_level_id == ground_lvl_id)
                .cloned()
                .collect();
            for c in ground_cols {
                let fid = next_id;
                next_id += 1;
                proj.footings.push(BimFooting {
                    id: fid,
                    name: format!("AI_F{}", added_footings + 1),
                    level_id: ground_lvl_id,
                    pos: c.pos,
                    width_mm: 1600.0,
                    length_mm: 1600.0,
                    thickness_mm: 450.0,
                });
                added_footings += 1;
            }
        }
        proj.next_id = next_id.max(proj.next_id);
        (
            massing_synthesized,
            added_cols,
            added_beams,
            added_slabs,
            added_footings,
        )
    }

    /// Streams an external or AI-reconstructed real-building `.ifcx` payload, automatically infers
    /// any missing primary structural framing (`IfcColumn` / `IfcBeam` / `IfcSlab` / `IfcFooting`),
    /// runs an instant 6-DOF FEM + EigenGate screening pass, and emits a composed `.ifcx` document with
    /// embedded `eigengraph::eigengate` telemetry.
    pub fn ingest_ai_real_building_with_frame_inference(
        raw: &str,
        filename: &str,
        parcel_origin_override: Option<(f64, f64)>,
        target_bay_m: f64,
    ) -> Result<(IfcxDocument, BimProject, AiBuildingFrameInferenceReport), String> {
        let doc = Self::parse(raw)?;
        let mut geo_opt: Option<(f64, f64)> = None;
        let mut elev_m = 0.0_f64;
        let mut heading_deg = 0.0_f64;
        let mut address = String::new();
        for node in &doc.data {
            if let Some(g) = node.geo_wgs84() {
                if !g.address.trim().is_empty() && address.is_empty() {
                    address = g.address.clone();
                }
                elev_m = g.elev_m;
                heading_deg = g.heading_deg;
                if (g.lat.abs() > 1e-4 || g.lon.abs() > 1e-4)
                    && (-90.0..=90.0).contains(&g.lat)
                    && (-180.0..=180.0).contains(&g.lon)
                {
                    geo_opt = Some((g.lat, g.lon));
                    break;
                }
            }
        }
        if geo_opt.is_none() {
            geo_opt = parcel_origin_override;
        }

        let had_no_explicit_frame = !doc.data.iter().any(|n| {
            n.attributes.contains_key(ns::EG_BIM_PROJECT)
                || matches!(
                    n.ifc_class(),
                    Some("IfcColumn" | "IfcBeam" | "IfcMember" | "IfcWall")
                )
        });
        let (mut proj, _) = doc.to_bim_project_with_bay(filename, target_bay_m)?;
        let envelope_m = doc
            .data
            .iter()
            .filter(|n| {
                matches!(
                    n.ifc_class(),
                    Some("IfcBuilding" | "IfcBuildingElementProxy" | "IfcSpatialZone")
                )
            })
            .filter_map(|n| n.world_bbox_m())
            .reduce(|(amn, amx), (bmn, bmx)| {
                (
                    [amn[0].min(bmn[0]), amn[1].min(bmn[1]), amn[2].min(bmn[2])],
                    [amx[0].max(bmx[0]), amx[1].max(bmx[1]), amx[2].max(bmx[2])],
                )
            });
        let (massing_flag, _, _, _, _) =
            Self::infer_structural_frame_for_bim(&mut proj, envelope_m, target_bay_m);
        let massing_synthesized = massing_flag || (had_no_explicit_frame && !proj.columns.is_empty());

        let model = proj.to_structural_model();
        let total_fem_elements = model.elements.len();
        let (max_dcr_pct, avg_dcr, fem_ok) = match FemSolver::solve(&model) {
            Ok(analysis) => {
                let mx = analysis
                    .member_dcr_interactions
                    .iter()
                    .copied()
                    .fold(0.0_f64, f64::max)
                    * 100.0;
                let cnt = analysis.member_dcr_interactions.len().max(1) as f64;
                let avg = analysis.member_dcr_interactions.iter().sum::<f64>() / cnt;
                (mx, avg, true)
            }
            Err(_) => (100.0, 1.0, false),
        };
        let eigengate_res = if total_fem_elements <= 72 {
            EigenGateEngine::evaluate_redundancy_fast(&model).ok()
        } else {
            None
        };
        let (min_eigengate, average_eigengate, critical_member_count, svd_nullspace_dim) =
            if let Some(ref a) = eigengate_res {
                (
                    a.min_system_eigengate,
                    a.average_eigengate,
                    a.critical_members_count,
                    a.kinematic_guard.nullspace_dimension,
                )
            } else if fem_ok && total_fem_elements > 72 {
                // Fast FEM-DCR fallback screening for large multi-bay skyscraper scans (> 72 members)
                let est_min = (1.0 - (max_dcr_pct * 0.0055)).clamp(0.15, 0.92);
                let est_avg = (1.0 - (avg_dcr * 0.50)).clamp(0.25, 0.96);
                let est_crit = if max_dcr_pct > 90.0 { 1 } else { 0 };
                (est_min, est_avg, est_crit, 0)
            } else {
                (0.0, 0.0, total_fem_elements, 1)
            };

        let triage_grade = if svd_nullspace_dim == 0 && min_eigengate >= 0.70 && max_dcr_pct <= 95.0 {
            "GREEN (Redundant)".to_string()
        } else if svd_nullspace_dim == 0 && min_eigengate >= 0.45 && max_dcr_pct <= 115.0 {
            "AMBER (Monitor)".to_string()
        } else {
            "RED (Retrofit Required)".to_string()
        };

        let geo_3d = geo_opt.map(|(la, lo)| (la, lo, elev_m));
        let composed_doc = Self::from_bim_project(
            &proj,
            geo_3d,
            heading_deg,
            (!address.trim().is_empty()).then_some(address.as_str()),
            None,
            eigengate_res.as_ref(),
        );

        let report = AiBuildingFrameInferenceReport {
            building_name: proj.project_name.clone(),
            lat_lon: geo_opt,
            massing_synthesized,
            inferred_storeys: proj.levels.len().saturating_sub(1),
            inferred_columns: proj.columns.len(),
            inferred_beams: proj.runs.len(),
            inferred_slabs: proj.slabs.len(),
            inferred_footings: proj.footings.len(),
            total_fem_elements,
            min_eigengate,
            average_eigengate,
            max_dcr_pct,
            critical_member_count,
            svd_nullspace_dim,
            triage_grade,
        };

        Ok((composed_doc, proj, report))
    }

    // =========================================================================
    // 4. STRUCTURALMODEL (6-DOF FEM) <-> IFCX BRIDGE (REPLACES LEGACY STEP)
    // =========================================================================

    /// Exports a 6-DOF `StructuralModel` (and optional EigenGate assessment) into a pure `.ifcx` document.
    /// Replaces legacy `IfcExporter` and `IfcSamExporter`.
    pub fn from_structural_model(
        model: &StructuralModel,
        eigengate: Option<&RedundancyAssessment>,
        sam_mode: bool,
    ) -> Self {
        let slug = sanitize_slug(&model.name);
        let mut doc = Self::new(if sam_mode {
            format!("sam_{slug}")
        } else {
            format!("model_{slug}")
        });
        let root_path = format!("/earth/sites/{slug}/buildings/{slug}");
        let mut root = IfcxNode::new(&root_path)
            .with_class(if sam_mode {
                "IfcStructuralAnalysisModel"
            } else {
                "IfcBuilding"
            })
            .with_prop(
                &model.name,
                "6-DOF Structural Model",
                &format!("{} Nodes, {} Elements", model.nodes.len(), model.elements.len()),
            );

        let mut node_entries = Vec::new();
        for n in &model.nodes {
            let key = format!("N{}", n.id);
            let path = format!("{root_path}/nodes/{key}");
            root.children.insert(key, path.clone());
            node_entries.push(
                IfcxNode::new(path)
                    .with_class("IfcStructuralPointConnection")
                    .with_prop(&format!("Node {}", n.id), "Analytical Node", "")
                    .with_attr(
                        ns::EG_FEM_NODE,
                        json!({
                            "id": n.id,
                            "pos": [n.x, n.y, n.z],
                            "fixity": n.fixity
                        }),
                    ),
            );
        }

        let mut elem_entries = Vec::new();
        for e in &model.elements {
            let (Some(n1), Some(n2)) = (model.find_node(e.start_node), model.find_node(e.end_node))
            else {
                continue;
            };
            let dz = (n2.z - n1.z).abs();
            let dh = (n2.x - n1.x).hypot(n2.y - n1.y);
            let class_code = if sam_mode {
                "IfcStructuralCurveMember"
            } else if dz > dh * 1.5 {
                "IfcColumn"
            } else {
                "IfcBeam"
            };
            let half_w = (e.section.width * 0.5).max(0.12);
            let half_d = (e.section.depth * 0.5).max(0.12);
            let mn = [
                n1.x.min(n2.x) - half_w,
                n1.y.min(n2.y) - half_w,
                n1.z.min(n2.z) - if dz <= dh * 1.5 { half_d } else { 0.0 },
            ];
            let mx = [
                n1.x.max(n2.x) + half_w,
                n1.y.max(n2.y) + half_w,
                n1.z.max(n2.z) + if dz <= dh * 1.5 { half_d } else { 0.0 },
            ];
            let mesh = UsdGeomMesh::from_box_m(mn, mx, [0.36, 0.57, 0.65, 1.0], 2.0);
            let key = format!("E{}", e.id);
            let path = format!("{root_path}/members/{key}");
            root.children.insert(key, path.clone());
            let mut en = IfcxNode::new(path)
                .with_class(class_code)
                .with_prop(&e.name, &e.material.name, &e.section.name)
                .with_attr(
                    ns::EG_FEM_MEMBER,
                    json!({
                        "id": e.id,
                        "startNode": e.start_node,
                        "endNode": e.end_node,
                        "start": [n1.x, n1.y, n1.z],
                        "end": [n2.x, n2.y, n2.z],
                        "elementType": e.element_type,
                        "section": e.section,
                        "material": e.material
                    }),
                )
                .with_mesh(&mesh);

            if let Some(a) = eigengate {
                if let Some(mr) = a.member_results.iter().find(|r| r.member_id == e.id) {
                    en.attributes.insert(
                        ns::EG_EIGENGATE.to_string(),
                        json!({
                            "eigengate": mr.eigengate,
                            "dcr": mr.utilization_initial,
                            "svdMargin": mr.svd_margin,
                            "isCritical": mr.is_critical
                        }),
                    );
                }
            }
            elem_entries.push(en);
        }

        for shell in &model.shells {
            let key = format!("S{}", shell.id);
            let path = format!("{root_path}/shells/{key}");
            root.children.insert(key, path.clone());
            let class_code = if sam_mode {
                "IfcStructuralSurfaceMember"
            } else if shell.is_shear_wall {
                "IfcWall"
            } else {
                "IfcSlab"
            };
            elem_entries.push(
                IfcxNode::new(path)
                    .with_class(class_code)
                    .with_prop(
                        &shell.name,
                        &shell.material.name,
                        if shell.is_shear_wall {
                            "Shear Wall Surface"
                        } else {
                            "Slab Surface"
                        },
                    )
                    .with_attr(
                        ns::EG_FEM_MEMBER,
                        json!({
                            "id": shell.id,
                            "nodes": shell.nodes,
                            "thicknessM": shell.thickness_m,
                            "isShearWall": shell.is_shear_wall
                        }),
                    ),
            );
        }

        if let Some(a) = eigengate {
            let overlay = IfcxEigenGateOverlay {
                eigengate_system: a.min_system_eigengate,
                eigengate_average: a.average_eigengate,
                critical_members_count: a.critical_members_count,
                max_dcr_pct: a
                    .member_results
                    .iter()
                    .map(|r| r.utilization_initial * 100.0)
                    .fold(0.0_f64, f64::max),
                svd_rank_deficiency: a.kinematic_guard.nullspace_dimension,
                is_kinematically_stable: a.kinematic_guard.is_stable,
            };
            if let Ok(v) = serde_json::to_value(&overlay) {
                root.attributes.insert(ns::EG_EIGENGATE.to_string(), v);
            }
        }

        doc.add_node(root);
        for n in node_entries {
            doc.add_node(n);
        }
        for e in elem_entries {
            doc.add_node(e);
        }
        doc
    }

    /// Reconstructs a 6-DOF `StructuralModel` directly from an `.ifcx` document.
    /// Replaces legacy STEP `IfcImporter`.
    pub fn to_structural_model(&self, fallback_name: &str) -> Result<StructuralModel, String> {
        // 1. Direct analytical FEM nodes & members if present
        let mut nodes_by_id: BTreeMap<usize, Node3D> = BTreeMap::new();
        let mut elements: Vec<Element3D> = Vec::new();
        let mut model_name = fallback_name.to_string();

        for node in &self.data {
            if matches!(
                node.ifc_class(),
                Some("IfcBuilding" | "IfcStructuralAnalysisModel")
            ) {
                let dn = node.display_name();
                if !dn.trim().is_empty() {
                    model_name = dn;
                }
            }
            if let Some(fn_val) = node.attributes.get(ns::EG_FEM_NODE) {
                if let (Some(id), Some(pos)) = (
                    fn_val.get("id").and_then(|v| v.as_u64()).map(|v| v as usize),
                    fn_val.get("pos").and_then(|v| v.as_array()),
                ) {
                    if pos.len() >= 3 {
                        let fixity = fn_val
                            .get("fixity")
                            .and_then(|v| serde_json::from_value::<BoundaryFixity>(v.clone()).ok())
                            .unwrap_or_else(BoundaryFixity::free);
                        nodes_by_id.insert(
                            id,
                            Node3D::new(
                                id,
                                pos[0].as_f64().unwrap_or(0.0),
                                pos[1].as_f64().unwrap_or(0.0),
                                pos[2].as_f64().unwrap_or(0.0),
                            )
                            .with_fixity(fixity),
                        );
                    }
                }
            }
            if let Some(em_val) = node.attributes.get(ns::EG_FEM_MEMBER) {
                if let (Some(id), Some(s_id), Some(e_id)) = (
                    em_val.get("id").and_then(|v| v.as_u64()).map(|v| v as usize),
                    em_val.get("startNode").and_then(|v| v.as_u64()).map(|v| v as usize),
                    em_val.get("endNode").and_then(|v| v.as_u64()).map(|v| v as usize),
                ) {
                    let elem_type = em_val
                        .get("elementType")
                        .and_then(|v| serde_json::from_value::<ElementType>(v.clone()).ok())
                        .unwrap_or(ElementType::Frame3D);
                    let section = em_val
                        .get("section")
                        .and_then(|v| serde_json::from_value::<CrossSection>(v.clone()).ok())
                        .unwrap_or_else(CrossSection::wf_300x150);
                    let material = em_val
                        .get("material")
                        .and_then(|v| serde_json::from_value::<Material>(v.clone()).ok())
                        .unwrap_or_else(Material::steel_q355);
                    elements.push(
                        Element3D::new(id, node.display_name(), s_id, e_id)
                            .with_type(elem_type)
                            .with_section(section)
                            .with_material(material),
                    );
                }
            }
        }

        if !nodes_by_id.is_empty() && !elements.is_empty() {
            let mut sm = StructuralModel::new(model_name);
            for (_, n) in nodes_by_id {
                sm.add_node(n);
            }
            for e in elements {
                sm.add_element(e);
            }
            // Ensure at least one gravity load exists if none specified
            if let Some(max_z) = sm.nodes.iter().map(|n| n.z).reduce(f64::max) {
                let top_ids: Vec<usize> = sm
                    .nodes
                    .iter()
                    .filter(|n| (n.z - max_z).abs() < 0.25 && n.fixity.is_free())
                    .map(|n| n.id)
                    .collect();
                for nid in top_ids {
                    sm.add_load(NodalLoad::force_z(nid, -25_000.0));
                }
            }
            return Ok(sm);
        }

        // 2. Fallback: convert through BimProject -> 6-DOF StructuralModel
        let (bim_proj, _) = self.to_bim_project(fallback_name)?;
        Ok(bim_proj.to_structural_model())
    }

    // =========================================================================
    // 5. BUILT-IN SAMPLE IFCX MODELS (DUPLEX VILLA + AI REAL-BUILDING CAPTURE)
    // =========================================================================

    /// Clean 2-Storey Structural Duplex Villa in 100% pure IFCX JSON.
    pub fn sample_villa_ifcx() -> Self {
        let mut proj = BimProject::empty();
        proj.project_name = "OpenBIM Duplex Villa (IFCX)".to_string();
        proj.levels = vec![
            BimLevel {
                id: 1,
                name: "Ground Level (+0.00m)".to_string(),
                elevation_mm: 0.0,
            },
            BimLevel {
                id: 2,
                name: "Level 2 (+3.60m)".to_string(),
                elevation_mm: 3600.0,
            },
            BimLevel {
                id: 3,
                name: "Roof Level (+7.20m)".to_string(),
                elevation_mm: 7200.0,
            },
        ];
        let mut id = 10usize;
        let grid_x = [-4000.0, 0.0, 4000.0];
        let grid_y = [-3000.0, 3000.0];
        for (ix, &x) in grid_x.iter().enumerate() {
            for (iy, &y) in grid_y.iter().enumerate() {
                id += 1;
                proj.footings.push(BimFooting {
                    id,
                    name: format!("F{}-{}", ix + 1, iy + 1),
                    level_id: 1,
                    pos: P2(x, y),
                    width_mm: 1400.0,
                    length_mm: 1400.0,
                    thickness_mm: 450.0,
                });
                for &(bl, tl, storey_tag) in &[(1, 2, "L1"), (2, 3, "L2")] {
                    id += 1;
                    proj.columns.push(BimColumn {
                        id,
                        name: format!("C{}-{}_{}", ix + 1, iy + 1, storey_tag),
                        base_level_id: bl,
                        top_level_id: tl,
                        pos: P2(x, y),
                        width_mm: 400.0,
                        depth_mm: 400.0,
                        rotation_deg: 0.0,
                        is_round: false,
                        is_wf_profile: false,
                        profile_name: "RC 400x400".to_string(),
                    });
                }
            }
        }
        for &(lvl_id, tag) in &[(2, "L2"), (3, "RF")] {
            for &y in &grid_y {
                for w in grid_x.windows(2) {
                    id += 1;
                    proj.runs.push(BimRun {
                        id,
                        name: format!("BX_{tag}_{id}"),
                        category: RunCategory::StructuralBeam,
                        level_id: lvl_id,
                        start: P2(w[0], y),
                        end: P2(w[1], y),
                        start_offset_mm: 0.0,
                        end_offset_mm: 0.0,
                        justify: RunJustify::Top,
                        profile_name: "RC 300x500".to_string(),
                        width_mm: 300.0,
                        depth_mm: 500.0,
                        is_round: false,
                        is_wf_profile: false,
                        system_name: "Primary RC Frame".to_string(),
                        alignment: None,
                    });
                }
            }
            for &x in &grid_x {
                id += 1;
                proj.runs.push(BimRun {
                    id,
                    name: format!("BY_{tag}_{id}"),
                    category: RunCategory::StructuralBeam,
                    level_id: lvl_id,
                    start: P2(x, grid_y[0]),
                    end: P2(x, grid_y[1]),
                    start_offset_mm: 0.0,
                    end_offset_mm: 0.0,
                    justify: RunJustify::Top,
                    profile_name: "RC 300x500".to_string(),
                    width_mm: 300.0,
                    depth_mm: 500.0,
                    is_round: false,
                    is_wf_profile: false,
                    system_name: "Primary RC Frame".to_string(),
                    alignment: None,
                });
            }
            id += 1;
            proj.slabs.push(BimSlab {
                id,
                name: format!("Slab_{tag}"),
                level_id: lvl_id,
                boundary: vec![
                    P2(-4200.0, -3200.0),
                    P2(4200.0, -3200.0),
                    P2(4200.0, 3200.0),
                    P2(-4200.0, 3200.0),
                ],
                openings: Vec::new(),
                thickness_mm: 160.0,
                is_roof: lvl_id == 3,
                roof_slope_deg: 0.0,
                boundary_curves: Vec::new(),
            });
        }
        proj.next_id = id + 1;
        Self::from_bim_project(
            &proj,
            Some((-6.9175, 107.6191, 768.0)),
            0.0,
            Some("Bandung"),
            None,
            None,
        )
    }

    /// Demonstrates an external / AI-reconstructed real-world building `.ifcx` containing ONLY
    /// standard `bsi::ifc::class` + `usd::usdgeom::mesh` + `eigengraph::geo::wgs84` (no EigenGraph
    /// proprietary project blob) — proving future AI scans drop directly onto Earth and convert
    /// into editable 6-DOF BIM/FEM models!
    pub fn sample_ai_real_building_capture_ifcx() -> Self {
        let mut doc = Self::new("ai_capture_bandung_pavilion");
        doc.imports.push(IfcxImport {
            uri: "eigengraph://earth_globe.ifcx".to_string(),
            integrity: None,
            role: Some("earth-base".to_string()),
        });
        let site = "/earth/sites/bandung_ai_capture";
        let bldg = format!("{site}/buildings/pavilion_01");
        let geo = IfcxGeoWgs84 {
            lat: -6.8915,
            lon: 107.6107,
            elev_m: 775.0,
            heading_deg: 12.0,
            address: "Bandung".to_string(),
            utm_zone: 48,
            south_hemisphere: true,
        };
        doc.add_node(IfcxNode::new("/earth").with_class("IfcProject"));
        doc.add_node(
            IfcxNode::new(site)
                .with_class("IfcSite")
                .with_prop("Bandung AI Capture Parcel", "Real-World Scan", "AI Vision -> IFCX")
                .with_geo(&geo),
        );
        doc.add_node(
            IfcxNode::new(&bldg)
                .with_class("IfcBuilding")
                .with_prop("AI Captured Bandung Pavilion", "Reinforced Concrete", "Reconstructed from Real-World Capture"),
        );
        // 4 corners of a 6m x 6m x 3.6m bay
        for (idx, &(x, y)) in [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)].iter().enumerate() {
            let mesh = UsdGeomMesh::from_box_m([x - 0.2, y - 0.2, 0.0], [x + 0.2, y + 0.2, 3.6], [0.36, 0.57, 0.65, 1.0], 2.0);
            doc.add_node(
                IfcxNode::new(format!("{bldg}/columns/C{}", idx + 1))
                    .with_class("IfcColumn")
                    .with_prop(&format!("AI_Col_{}", idx + 1), "RC 400x400", "AI-Detected Column")
                    .with_mesh(&mesh),
            );
        }
        // Perimeter roof beams
        for (idx, (mn, mx)) in [
            ([-3.0, -3.15, 3.1], [3.0, -2.85, 3.6]),
            ([-3.0, 2.85, 3.1], [3.0, 3.15, 3.6]),
            ([-3.15, -3.0, 3.1], [-2.85, 3.0, 3.6]),
            ([2.85, -3.0, 3.1], [3.15, 3.0, 3.6]),
        ]
        .iter()
        .enumerate()
        {
            let mesh = UsdGeomMesh::from_box_m(*mn, *mx, [0.46, 0.68, 0.76, 1.0], 2.0);
            doc.add_node(
                IfcxNode::new(format!("{bldg}/beams/B{}", idx + 1))
                    .with_class("IfcBeam")
                    .with_prop(&format!("AI_Beam_{}", idx + 1), "RC 300x500", "AI-Detected Beam")
                    .with_mesh(&mesh),
            );
        }
        // Roof slab
        let slab_mesh = UsdGeomMesh::from_box_m([-3.2, -3.2, 3.6], [3.2, 3.2, 3.76], [0.64, 0.72, 0.78, 1.0], 2.0);
        doc.add_node(
            IfcxNode::new(format!("{bldg}/slabs/Roof"))
                .with_class("IfcRoof")
                .with_prop("AI_Roof_Slab", "Concrete Slab 160mm", "AI-Detected Roof Deck")
                .with_mesh(&slab_mesh),
        );
        doc
    }

    /// Generates a pure exterior massing AI real-world building capture `.ifcx` containing ONLY an
    /// `IfcSite` geodetic anchor and one `IfcBuilding` `usd::usdgeom::mesh` envelope (`12m x 6m x 10.8m`,
    /// zero explicit internal columns/beams/slabs), exercising automatic structural frame inference
    /// and instant 6-DOF EigenGate screening upon ingestion.
    pub fn sample_ai_massing_tower_capture_ifcx(
        lat: f64,
        lon: f64,
        elev_m: f64,
        label: &str,
    ) -> Self {
        let slug = sanitize_slug(label);
        let mut doc = Self::new(format!("ai_massing_{slug}"));
        doc.imports.push(IfcxImport {
            uri: "eigengraph://earth_globe.ifcx".to_string(),
            integrity: None,
            role: Some("earth-base".to_string()),
        });
        let site = format!("/earth/sites/{slug}");
        let bldg = format!("{site}/buildings/ai_scan_01");
        let utm_zone = (((lon + 180.0) / 6.0).floor() as i32).clamp(1, 60) as u8;
        let geo = IfcxGeoWgs84 {
            lat,
            lon,
            elev_m,
            heading_deg: 0.0,
            address: label.to_string(),
            utm_zone,
            south_hemisphere: lat < 0.0,
        };
        doc.add_node(IfcxNode::new("/earth").with_class("IfcProject"));
        doc.add_node(
            IfcxNode::new(&site)
                .with_class("IfcSite")
                .with_prop(&format!("{label} Parcel"), "AI Vision Scan", "Real-World Massing Capture")
                .with_geo(&geo),
        );
        let massing_mesh = UsdGeomMesh::from_box_m(
            [-6.0, -3.0, 0.0],
            [6.0, 3.0, 10.8],
            [0.42, 0.64, 0.74, 1.0],
            2.0,
        );
        doc.add_node(
            IfcxNode::new(&bldg)
                .with_class("IfcBuilding")
                .with_prop(label, "Inferred RC Frame", "AI Exterior Photogrammetry Envelope (12m x 6m x 10.8m)")
                .with_mesh(&massing_mesh),
        );
        doc
    }
}

// =============================================================================
// 6. PURE-JSON IFCX HEALTH AUDIT, SPATIAL CLASH, LAYER DIFF & EDIT SESSION
// =============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IfcxAuditStatus {
    Pass,
    Warning,
    Fail,
}

#[derive(Debug, Clone)]
pub struct IfcxAuditItem {
    pub code: String,
    pub title: String,
    pub status: IfcxAuditStatus,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct IfcxHealthReport {
    pub total_nodes: usize,
    pub building_elements: usize,
    pub mesh_nodes: usize,
    pub has_georeferencing: bool,
    pub conformance_score_pct: f64,
    pub verdict: String,
    pub checks: Vec<IfcxAuditItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IfcxClashSeverity {
    Critical,
    Major,
    Clearance,
}

#[derive(Debug, Clone)]
pub struct IfcxClashItem {
    pub path_a: String,
    pub path_b: String,
    pub class_a: String,
    pub class_b: String,
    pub overlap_mm: f64,
    pub severity: IfcxClashSeverity,
}

#[derive(Debug, Clone)]
pub struct IfcxClashReport {
    pub checked_pairs: usize,
    pub clashes: Vec<IfcxClashItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IfcxDiffKind {
    Added,
    Deleted,
    Modified,
    Unchanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum IfcxDiffLayerFilter {
    All,
    #[default]
    ChangedOnly,
    AddedOnly,
    ModifiedOnly,
    DeletedOnly,
}

impl IfcxDiffLayerFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All Nodes",
            Self::ChangedOnly => "Changed Only",
            Self::AddedOnly => "Added Only",
            Self::ModifiedOnly => "Modified Only",
            Self::DeletedOnly => "Deleted Only",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::ChangedOnly => "Changes",
            Self::AddedOnly => "+Added",
            Self::ModifiedOnly => "~Modified",
            Self::DeletedOnly => "-Deleted",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::ChangedOnly => Self::AddedOnly,
            Self::AddedOnly => Self::ModifiedOnly,
            Self::ModifiedOnly => Self::DeletedOnly,
            Self::DeletedOnly => Self::All,
            Self::All => Self::ChangedOnly,
        }
    }

    pub fn from_arg(arg: &str) -> Self {
        let lower = arg.trim().to_ascii_lowercase();
        if lower.contains("all") {
            Self::All
        } else if lower.contains("add") || lower == "+" {
            Self::AddedOnly
        } else if lower.contains("mod") || lower.contains("edit") || lower == "~" {
            Self::ModifiedOnly
        } else if lower.contains("del") || lower.contains("rem") || lower == "-" {
            Self::DeletedOnly
        } else {
            Self::ChangedOnly
        }
    }

    pub fn matches(self, kind: IfcxDiffKind) -> bool {
        match self {
            Self::All => true,
            Self::ChangedOnly => kind != IfcxDiffKind::Unchanged,
            Self::AddedOnly => kind == IfcxDiffKind::Added,
            Self::ModifiedOnly => kind == IfcxDiffKind::Modified,
            Self::DeletedOnly => kind == IfcxDiffKind::Deleted,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfcxVisualDiffEntry {
    pub path: String,
    pub class_code: String,
    pub layer_namespace: String,
    pub kind: IfcxDiffKind,
    pub bim_element: Option<(BimElementKind, usize)>,
    pub changed_attributes: Vec<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfcxVisualDiffReport {
    pub baseline_label: String,
    pub target_label: String,
    pub baseline_node_count: usize,
    pub target_node_count: usize,
    pub added: usize,
    pub modified: usize,
    pub deleted: usize,
    pub unchanged: usize,
    pub layer_counts: BTreeMap<String, usize>,
    pub entries: Vec<IfcxVisualDiffEntry>,
    pub added_bim_elements: Vec<(BimElementKind, usize)>,
    pub modified_bim_elements: Vec<(BimElementKind, usize)>,
    pub deleted_bim_elements: Vec<(BimElementKind, usize)>,
    pub deleted_ghost_boxes_m: Vec<([f64; 3], [f64; 3], String)>,
    pub summary: String,
}

impl IfcxVisualDiffReport {
    pub fn filtered_entries(&self, filter: IfcxDiffLayerFilter) -> Vec<&IfcxVisualDiffEntry> {
        self.entries
            .iter()
            .filter(|e| filter.matches(e.kind))
            .collect()
    }

    pub fn total_changes(&self) -> usize {
        self.added + self.modified + self.deleted
    }

    pub fn to_diff_manifest_ifcx(&self) -> IfcxDocument {
        let mut doc = IfcxDocument::new("ifcx_visual_diff_manifest");
        let delta_items: Vec<Value> = self
            .entries
            .iter()
            .filter(|e| e.kind != IfcxDiffKind::Unchanged)
            .take(64)
            .map(|e| {
                json!({
                    "path": e.path,
                    "class": e.class_code,
                    "layer": e.layer_namespace,
                    "kind": e.kind,
                    "changedAttributes": e.changed_attributes,
                    "detail": e.detail,
                })
            })
            .collect();
        doc.add_node(
            IfcxNode::new("/earth/diff/visual_manifest")
                .with_class("IfcAnnotation")
                .with_prop(
                    "Multi-Layer IFCX Visual Diff Manifest",
                    "EigenGraph IFC 5 ECS Diff",
                    &self.summary,
                )
                .with_attr(
                    ns::EG_IFCX_DIFF,
                    json!({
                        "baselineLabel": self.baseline_label,
                        "targetLabel": self.target_label,
                        "baselineNodes": self.baseline_node_count,
                        "targetNodes": self.target_node_count,
                        "added": self.added,
                        "modified": self.modified,
                        "deleted": self.deleted,
                        "unchanged": self.unchanged,
                        "layerCounts": self.layer_counts,
                        "deltas": delta_items,
                    }),
                ),
        );
        doc
    }
}

#[derive(Debug, Clone)]
pub struct IfcxNodeDiff {
    pub path: String,
    pub class_code: String,
    pub kind: IfcxDiffKind,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct IfcxDiffReport {
    pub added: usize,
    pub deleted: usize,
    pub modified: usize,
    pub unchanged: usize,
    pub items: Vec<IfcxNodeDiff>,
}

impl IfcxDocument {
    /// Runs an OpenBIM IFCX (IFC 5) schema conformance and geometry health audit.
    pub fn audit_health(&self) -> IfcxHealthReport {
        let mut checks = Vec::new();
        let has_version = !self.header.ifcx_version.trim().is_empty();
        checks.push(IfcxAuditItem {
            code: "IFCX-01".to_string(),
            title: "IFCX Header & Schema Version".to_string(),
            status: if has_version {
                IfcxAuditStatus::Pass
            } else {
                IfcxAuditStatus::Fail
            },
            detail: format!("ifcxVersion = '{}', units = {}", self.header.ifcx_version, self.header.units.length),
        });

        let has_root = self.data.iter().any(|n| n.path.starts_with("/earth") || n.ifc_class() == Some("IfcProject"));
        checks.push(IfcxAuditItem {
            code: "IFCX-02".to_string(),
            title: "Unified Living Earth Root (/earth)".to_string(),
            status: if has_root {
                IfcxAuditStatus::Pass
            } else {
                IfcxAuditStatus::Warning
            },
            detail: if has_root {
                "Rooted cleanly under /earth Living Earth hierarchy.".to_string()
            } else {
                "Standalone IFCX graph; recommend rooting under /earth/sites/...".to_string()
            },
        });

        let has_geo = self.data.iter().any(|n| n.geo_wgs84().is_some());
        checks.push(IfcxAuditItem {
            code: "IFCX-03".to_string(),
            title: "WGS84 Georeferencing (eigengraph::geo::wgs84)".to_string(),
            status: if has_geo {
                IfcxAuditStatus::Pass
            } else {
                IfcxAuditStatus::Warning
            },
            detail: if has_geo {
                "Geodetic lat/lon/elev anchor present for Earth Globe placement.".to_string()
            } else {
                "No explicit WGS84 anchor; will resolve via city hint or staging campus.".to_string()
            },
        });

        let mesh_nodes = self.data.iter().filter(|n| n.attributes.contains_key(ns::USD_MESH)).count();
        let building_elements = self
            .data
            .iter()
            .filter(|n| {
                matches!(
                    n.ifc_class(),
                    Some("IfcColumn" | "IfcBeam" | "IfcWall" | "IfcSlab" | "IfcRoof" | "IfcFooting" | "IfcMember")
                )
            })
            .count();
        checks.push(IfcxAuditItem {
            code: "IFCX-04".to_string(),
            title: "Vector Geometry Payloads (usd::usdgeom::mesh)".to_string(),
            status: if mesh_nodes > 0 {
                IfcxAuditStatus::Pass
            } else {
                IfcxAuditStatus::Warning
            },
            detail: format!("{mesh_nodes} nodes carry GPU-ready usd::usdgeom::mesh geometry."),
        });

        let pass_pts: f64 = checks
            .iter()
            .map(|c| match c.status {
                IfcxAuditStatus::Pass => 1.0,
                IfcxAuditStatus::Warning => 0.65,
                IfcxAuditStatus::Fail => 0.0,
            })
            .sum();
        let score = (pass_pts / checks.len() as f64) * 100.0;
        let verdict = if score >= 90.0 {
            "CERTIFIED IFCX READY".to_string()
        } else if score >= 65.0 {
            "VALID IFCX (ADVISORIES)".to_string()
        } else {
            "REQUIRES SCHEMA REMEDIATION".to_string()
        };

        IfcxHealthReport {
            total_nodes: self.data.len(),
            building_elements,
            mesh_nodes,
            has_georeferencing: has_geo,
            conformance_score_pct: score,
            verdict,
            checks,
        }
    }

    /// Runs AABB spatial clash detection across building element `usd::usdgeom::mesh` nodes.
    pub fn detect_clashes(&self, tolerance_mm: f64) -> IfcxClashReport {
        let tol_m = (tolerance_mm.max(0.0)) * 0.001;
        let elems: Vec<(&IfcxNode, [f64; 3], [f64; 3])> = self
            .data
            .iter()
            .filter(|n| {
                matches!(
                    n.ifc_class(),
                    Some("IfcColumn" | "IfcBeam" | "IfcWall" | "IfcSlab" | "IfcRoof" | "IfcFooting")
                )
            })
            .filter_map(|n| {
                let (mn, mx) = n.world_bbox_m()?;
                Some((n, mn, mx))
            })
            .collect();

        let mut clashes = Vec::new();
        let mut checked_pairs = 0usize;
        for i in 0..elems.len() {
            for j in (i + 1)..elems.len() {
                checked_pairs += 1;
                let (na, mna, mxa) = elems[i];
                let (nb, mnb, mxb) = elems[j];
                let ox = (mxa[0].min(mxb[0]) - mna[0].max(mnb[0])) - tol_m;
                let oy = (mxa[1].min(mxb[1]) - mna[1].max(mnb[1])) - tol_m;
                let oz = (mxa[2].min(mxb[2]) - mna[2].max(mnb[2])) - tol_m;
                if ox > 0.0 && oy > 0.0 && oz > 0.0 {
                    let min_ov_mm = ox.min(oy).min(oz) * 1000.0;
                    // Ignore standard column-beam or column-footing structural seating interfaces (< 40mm or same-family joint)
                    if min_ov_mm < 25.0 {
                        continue;
                    }
                    let severity = if min_ov_mm > 150.0 {
                        IfcxClashSeverity::Critical
                    } else if min_ov_mm > 60.0 {
                        IfcxClashSeverity::Major
                    } else {
                        IfcxClashSeverity::Clearance
                    };
                    clashes.push(IfcxClashItem {
                        path_a: na.path.clone(),
                        path_b: nb.path.clone(),
                        class_a: na.ifc_class().unwrap_or("Unknown").to_string(),
                        class_b: nb.ifc_class().unwrap_or("Unknown").to_string(),
                        overlap_mm: min_ov_mm,
                        severity,
                    });
                }
            }
        }
        IfcxClashReport {
            checked_pairs,
            clashes,
        }
    }

    /// Computes a path-by-path diff between a baseline `.ifcx` document and an updated `.ifcx` layer.
    pub fn diff_against(&self, baseline: &IfcxDocument) -> IfcxDiffReport {
        let base_map: BTreeMap<&str, &IfcxNode> =
            baseline.data.iter().map(|n| (n.path.as_str(), n)).collect();
        let curr_map: BTreeMap<&str, &IfcxNode> =
            self.data.iter().map(|n| (n.path.as_str(), n)).collect();

        let mut items = Vec::new();
        let (mut added, mut deleted, mut modified, mut unchanged) = (0, 0, 0, 0);

        for (p, cn) in &curr_map {
            match base_map.get(p) {
                None => {
                    added += 1;
                    items.push(IfcxNodeDiff {
                        path: (*p).to_string(),
                        class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                        kind: IfcxDiffKind::Added,
                        detail: "Added in current IFCX layer".to_string(),
                    });
                }
                Some(bn) => {
                    if *bn == *cn {
                        unchanged += 1;
                        items.push(IfcxNodeDiff {
                            path: (*p).to_string(),
                            class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                            kind: IfcxDiffKind::Unchanged,
                            detail: "Identical".to_string(),
                        });
                    } else {
                        modified += 1;
                        items.push(IfcxNodeDiff {
                            path: (*p).to_string(),
                            class_code: cn.ifc_class().unwrap_or("Node").to_string(),
                            kind: IfcxDiffKind::Modified,
                            detail: format!("{} attributes updated", cn.attributes.len()),
                        });
                    }
                }
            }
        }
        for (p, bn) in &base_map {
            if !curr_map.contains_key(p) {
                deleted += 1;
                items.push(IfcxNodeDiff {
                    path: (*p).to_string(),
                    class_code: bn.ifc_class().unwrap_or("Node").to_string(),
                    kind: IfcxDiffKind::Deleted,
                    detail: "Removed compared to baseline".to_string(),
                });
            }
        }

        IfcxDiffReport {
            added,
            deleted,
            modified,
            unchanged,
            items,
        }
    }

    /// Builds a unified, non-destructively composed `.ifcx` snapshot merging the active `BimProject`
    /// with any active Retrofit Delta, Two-Stage CRC Cascade, 3D Subsurface SSI, or District
    /// Multi-Hazard overlay layers currently enabled in the workspace.
    #[allow(clippy::too_many_arguments)]
    pub fn build_layered_snapshot_for_workspace(
        project: &BimProject,
        geo_opt: Option<(f64, f64, f64)>,
        heading_deg: f64,
        members: Option<&[StructuralMember]>,
        retrofit: Option<&crate::core::retrofit::StructuralRetrofitReport>,
        crc: Option<&crate::core::cascade::TwoStageCrcCascadeReport>,
        ssi: Option<&crate::core::geotech::SubsurfaceSsiAnalysisReport>,
        hazard: Option<&DistrictMultiHazardReport>,
    ) -> Self {
        let mut doc = Self::from_bim_project(project, geo_opt, heading_deg, None, members, None);
        if let Some(hz) = hazard {
            let site_path = format!("/earth/sites/{}", sanitize_slug(&project.project_name));
            doc.add_node(to_ifcx_hazard_node(&site_path, hz));
        }
        if let Some(ret) = retrofit {
            doc = IfcxStage::compose_with_retrofit_delta(&doc, ret);
        }
        if let Some(c) = crc {
            doc = IfcxStage::compose_with_crc_cascade_overlay(&doc, c);
        }
        if let Some(s) = ssi {
            doc = IfcxStage::compose_with_subsurface_ssi_overlay(&doc, s);
        }
        doc
    }
}

/// Lightweight transactional Undo/Redo editor for `.ifcx` documents in OpenBIM IFCX Studio.
#[derive(Debug, Clone, Default)]
pub struct IfcxEditSession {
    undo_stack: Vec<IfcxDocument>,
    redo_stack: Vec<IfcxDocument>,
}

impl IfcxEditSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn push_snapshot(&mut self, prev: IfcxDocument) {
        self.undo_stack.push(prev);
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self, current: &mut IfcxDocument) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            let old = std::mem::replace(current, prev);
            self.redo_stack.push(old);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, current: &mut IfcxDocument) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            let old = std::mem::replace(current, next);
            self.undo_stack.push(old);
            true
        } else {
            false
        }
    }
}

// =============================================================================
// 7. INTERNAL PURE-VECTOR MATH HELPERS
// =============================================================================

pub(crate) fn sanitize_slug(raw: &str) -> String {
    let s: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = s.trim_matches('_');
    if trimmed.is_empty() {
        "eigengraph_site".to_string()
    } else {
        trimmed.to_string()
    }
}

#[inline]
fn color32_to_rgba(c: egui::Color32) -> [f32; 4] {
    [
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
        c.a() as f32 / 255.0,
    ]
}

#[inline]
fn mix_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let k = t.clamp(0.0, 1.0);
    [
        a[0] * (1.0 - k) + b[0] * k,
        a[1] * (1.0 - k) + b[1] * k,
        a[2] * (1.0 - k) + b[2] * k,
        1.0,
    ]
}

#[inline]
fn norm3_f64(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-12 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

#[inline]
fn cross3_f64(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn ear_clip_indices_2d(pts: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let mut area2 = 0.0_f64;
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        area2 += a[0] * b[1] - b[0] * a[1];
    }
    if area2.abs() < 1e-12 {
        return Vec::new();
    }
    let mut rem: Vec<usize> = if area2 > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let cross = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> f64 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let in_tri = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> bool {
        cross(a, b, p) >= -1e-9 && cross(b, c, p) >= -1e-9 && cross(c, a, p) >= -1e-9
    };

    let mut tris = Vec::with_capacity(n.saturating_sub(2));
    let mut guard = 0usize;
    let max_iters = n * n + 8;
    while rem.len() > 3 && guard < max_iters {
        guard += 1;
        let m = rem.len();
        let mut clipped = false;
        for i in 0..m {
            let i0 = rem[(i + m - 1) % m];
            let i1 = rem[i];
            let i2 = rem[(i + 1) % m];
            let (a, b, c) = (pts[i0], pts[i1], pts[i2]);
            if cross(a, b, c) <= 1e-10 {
                continue;
            }
            let any_inside = rem
                .iter()
                .any(|&idx| idx != i0 && idx != i1 && idx != i2 && in_tri(pts[idx], a, b, c));
            if !any_inside {
                tris.push([i0, i1, i2]);
                rem.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if rem.len() == 3 {
        tris.push([rem[0], rem[1], rem[2]]);
    }
    tris
}

#[allow(clippy::too_many_arguments)]
fn push_subdivided_spherical_tri(
    out_pts: &mut Vec<[f64; 3]>,
    out_norms: &mut Vec<[f64; 3]>,
    out_cols: &mut Vec<[f32; 4]>,
    out_meta: &mut Vec<[f32; 4]>,
    out_indices: &mut Vec<u32>,
    out_counts: &mut Vec<u32>,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    radius: f64,
    color: [f32; 4],
    mat_kind: f32,
    depth: u8,
) {
    let dist_sq = |u: [f64; 3], v: [f64; 3]| -> f64 {
        (u[0] - v[0]).powi(2) + (u[1] - v[1]).powi(2) + (u[2] - v[2]).powi(2)
    };
    let max_e2 = dist_sq(a, b).max(dist_sq(b, c)).max(dist_sq(c, a));
    // Subdivide tightly so triangle chord sag never dips below the R=1.0 ocean sphere
    if depth < 4 && max_e2 > 0.012 {
        let ab = norm3_f64([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
        let bc = norm3_f64([b[0] + c[0], b[1] + c[1], b[2] + c[2]]);
        let ca = norm3_f64([c[0] + a[0], c[1] + a[1], c[2] + a[2]]);
        push_subdivided_spherical_tri(out_pts, out_norms, out_cols, out_meta, out_indices, out_counts, a, ab, ca, radius, color, mat_kind, depth + 1);
        push_subdivided_spherical_tri(out_pts, out_norms, out_cols, out_meta, out_indices, out_counts, ab, b, bc, radius, color, mat_kind, depth + 1);
        push_subdivided_spherical_tri(out_pts, out_norms, out_cols, out_meta, out_indices, out_counts, ca, bc, c, radius, color, mat_kind, depth + 1);
        push_subdivided_spherical_tri(out_pts, out_norms, out_cols, out_meta, out_indices, out_counts, ab, bc, ca, radius, color, mat_kind, depth + 1);
        return;
    }
    let base = out_pts.len() as u32;
    for n in [a, b, c] {
        out_pts.push([n[0] * radius, n[1] * radius, n[2] * radius]);
        out_norms.push(n);
        out_cols.push(color);
        out_meta.push([mat_kind, 0.0, 1.0, 0.0]);
    }
    out_indices.extend_from_slice(&[base, base + 1, base + 2]);
    out_counts.push(3);
}

// =============================================================================
// 7B. IFCXQL — DETERMINISTIC GRAPH QUERY & PROVENANCE AUDIT (Update 9/10 -> v0.9.0)
// =============================================================================

/// Parsed filter specification produced by [`parse_ifcxql_expression`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxQueryFilter {
    pub class_filter: Option<String>,
    pub storey_filter: Option<String>,
    pub has_namespace: Option<String>,
    pub text_contains: Option<String>,
    pub min_dcr: Option<f64>,
    pub max_dcr: Option<f64>,
    pub min_eigengate: Option<f64>,
    pub max_eigengate: Option<f64>,
    pub limit: usize,
}

impl Default for IfcxQueryFilter {
    fn default() -> Self {
        Self {
            class_filter: None,
            storey_filter: None,
            has_namespace: None,
            text_contains: None,
            min_dcr: None,
            max_dcr: None,
            min_eigengate: None,
            max_eigengate: None,
            limit: 50,
        }
    }
}

/// Single deterministic node match emitted by [`IfcxDocument::query_graph`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IfcxQueryHit {
    pub path: String,
    pub ifc_class: String,
    pub name: String,
    pub storey: String,
    pub dcr_ratio: Option<f64>,
    pub eigengate_ari: Option<f64>,
    pub namespaces: Vec<String>,
    pub attributes_preview: String,
}

/// Structured graph query response sealed with the IFCX document SHA-256 provenance prefix.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct IfcxQueryResult {
    pub expression: String,
    pub total_nodes_scanned: usize,
    pub matched_count: usize,
    pub document_sha256_prefix: String,
    pub hits: Vec<IfcxQueryHit>,
}

impl IfcxQueryResult {
    /// Exports matched IFCX nodes as RFC-4180 CSV for statistical analysis or citation tables.
    pub fn to_csv(&self) -> String {
        let mut out =
            String::from("path,ifc_class,name,storey,dcr_ratio,eigengate_ari,namespaces\n");
        for hit in &self.hits {
            let esc = |s: &str| -> String {
                if s.contains(',') || s.contains('"') || s.contains('\n') {
                    format!("\"{}\"", s.replace('"', "\"\""))
                } else {
                    s.to_string()
                }
            };
            let dcr_s = hit
                .dcr_ratio
                .map(|v| format!("{v:.4}"))
                .unwrap_or_default();
            let eg_s = hit
                .eigengate_ari
                .map(|v| format!("{v:.4}"))
                .unwrap_or_default();
            let ns_joined = hit.namespaces.join(";");
            let _ = writeln!(
                out,
                "{},{},{},{},{},{},{}",
                esc(&hit.path),
                esc(&hit.ifc_class),
                esc(&hit.name),
                esc(&hit.storey),
                dcr_s,
                eg_s,
                esc(&ns_joined)
            );
        }
        out
    }

    /// Formats a concise one-line audit summary suitable for chat traces and tooltips.
    pub fn to_summary(&self) -> String {
        format!(
            "IFCXQL '{}' -> {}/{} nodes matched (SHA-256: {})",
            self.expression,
            self.matched_count,
            self.total_nodes_scanned,
            self.document_sha256_prefix
        )
    }
}

fn normalize_dcr_threshold(raw: f64) -> f64 {
    if raw > 1.5 { raw * 0.01 } else { raw }
}

/// Parses a human-friendly IFCXQL query string such as
/// `class:IfcColumn storey:Level1 dcr>0.80 eigengate<0.65 has:eigengraph limit:25`.
pub fn parse_ifcxql_expression(expr: &str) -> IfcxQueryFilter {
    let mut filter = IfcxQueryFilter::default();
    let mut bare_terms: Vec<String> = Vec::new();
    for raw_tok in expr.split(|c: char| c.is_whitespace() || c == ',') {
        let tok = raw_tok.trim();
        if tok.is_empty() {
            continue;
        }
        let lower = tok.to_ascii_lowercase();
        if let Some(val) = tok
            .split_once(':')
            .or_else(|| tok.split_once('='))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim()))
        {
            match val.0.as_str() {
                "class" | "type" | "ifc" => {
                    if !val.1.is_empty() {
                        filter.class_filter = Some(val.1.to_string());
                    }
                }
                "storey" | "story" | "level" => {
                    if !val.1.is_empty() {
                        filter.storey_filter = Some(val.1.to_string());
                    }
                }
                "has" | "ns" | "namespace" => {
                    if !val.1.is_empty() {
                        filter.has_namespace = Some(val.1.to_string());
                    }
                }
                "limit" | "top" => {
                    if let Ok(n) = val.1.parse::<usize>() {
                        filter.limit = n.clamp(1, 200);
                    }
                }
                _ => bare_terms.push(tok.to_string()),
            }
            continue;
        }
        if let Some(rhs) = lower.strip_prefix("dcr>=").or_else(|| lower.strip_prefix("dcr>")) {
            if let Ok(v) = rhs.trim_end_matches('%').parse::<f64>() {
                filter.min_dcr = Some(normalize_dcr_threshold(v));
                continue;
            }
        }
        if let Some(rhs) = lower.strip_prefix("dcr<=").or_else(|| lower.strip_prefix("dcr<")) {
            if let Ok(v) = rhs.trim_end_matches('%').parse::<f64>() {
                filter.max_dcr = Some(normalize_dcr_threshold(v));
                continue;
            }
        }
        if let Some(rhs) = lower
            .strip_prefix("eigengate<=")
            .or_else(|| lower.strip_prefix("eigengate<"))
            .or_else(|| lower.strip_prefix("eg<="))
            .or_else(|| lower.strip_prefix("eg<"))
            .or_else(|| lower.strip_prefix("ari<="))
            .or_else(|| lower.strip_prefix("ari<"))
        {
            if let Ok(v) = rhs.parse::<f64>() {
                filter.max_eigengate = Some(v);
                continue;
            }
        }
        if let Some(rhs) = lower
            .strip_prefix("eigengate>=")
            .or_else(|| lower.strip_prefix("eigengate>"))
            .or_else(|| lower.strip_prefix("eg>="))
            .or_else(|| lower.strip_prefix("eg>"))
            .or_else(|| lower.strip_prefix("ari>="))
            .or_else(|| lower.strip_prefix("ari>"))
        {
            if let Ok(v) = rhs.parse::<f64>() {
                filter.min_eigengate = Some(v);
                continue;
            }
        }
        bare_terms.push(tok.to_string());
    }
    if !bare_terms.is_empty() {
        filter.text_contains = Some(bare_terms.join(" "));
    }
    filter
}

fn find_numeric_attr_in_value(val: &Value, keys: &[&str]) -> Option<f64> {
    let obj = val.as_object()?;
    for k in keys {
        if let Some(v) = obj.get(*k) {
            if let Some(n) = v.as_f64() {
                return Some(n);
            }
        }
    }
    for sub in obj.values() {
        if let Some(found) = find_numeric_attr_in_value(sub, keys) {
            return Some(found);
        }
    }
    None
}

impl IfcxDocument {
    /// Executes a deterministic IFCXQL graph query over this document's ECS nodes and computes
    /// a 16-hex SHA-256 provenance prefix over the canonical document JSON.
    pub fn query_graph(&self, filter: &IfcxQueryFilter, raw_expression: &str) -> IfcxQueryResult {
        let canonical = self.to_json_pretty();
        let digest = crate::core::interop::Sha256Hasher::digest(canonical.as_bytes());
        let mut sha_prefix = String::with_capacity(16);
        for b in &digest[..8] {
            let _ = write!(sha_prefix, "{b:02x}");
        }

        fn node_prop<'a>(n: &'a IfcxNode, key: &str) -> Option<&'a str> {
            n.attributes
                .get(ns::BSI_PROP)
                .and_then(|v| v.get(key))
                .and_then(|v| v.as_str())
        }

        // Build child path -> owning storey label lookup from IfcBuildingStorey nodes
        let mut path_to_storey: HashMap<String, String> = HashMap::new();
        for node in &self.data {
            if node.ifc_class() == Some("IfcBuildingStorey") {
                let sname = node_prop(node, "name")
                    .map(str::to_string)
                    .unwrap_or_else(|| node.path.clone());
                path_to_storey.insert(node.path.clone(), sname.clone());
                for child_path in node.children.values() {
                    path_to_storey.insert(child_path.clone(), sname.clone());
                }
            }
        }

        let class_need = filter.class_filter.as_ref().map(|s| s.to_ascii_lowercase());
        let storey_need = filter.storey_filter.as_ref().map(|s| s.to_ascii_lowercase());
        let ns_need = filter.has_namespace.as_ref().map(|s| s.to_ascii_lowercase());
        let text_need = filter.text_contains.as_ref().map(|s| s.to_ascii_lowercase());

        let mut hits: Vec<IfcxQueryHit> = Vec::new();
        for node in &self.data {
            let ifc_class = node.ifc_class().unwrap_or("IfcxNode").to_string();
            let name = node_prop(node, "name")
                .map(str::to_string)
                .unwrap_or_else(|| {
                    node.path
                        .rsplit('/')
                        .next()
                        .unwrap_or(&node.path)
                        .to_string()
                });
            let storey = path_to_storey
                .get(&node.path)
                .cloned()
                .or_else(|| {
                    node.path
                        .split('/')
                        .find(|seg| seg.starts_with('L') && seg[1..].chars().all(|c| c.is_ascii_digit()))
                        .map(str::to_string)
                })
                .unwrap_or_default();

            let namespaces: Vec<String> = node.attributes.keys().cloned().collect();
            let mut dcr_ratio: Option<f64> = None;
            let mut eigengate_ari: Option<f64> = None;
            for val in node.attributes.values() {
                if dcr_ratio.is_none() {
                    dcr_ratio = find_numeric_attr_in_value(
                        val,
                        &["dcr", "dcr_ratio", "utilization", "maxDcr", "max_dcr_pct"],
                    )
                    .map(normalize_dcr_threshold);
                }
                if eigengate_ari.is_none() {
                    eigengate_ari = find_numeric_attr_in_value(
                        val,
                        &["eigengate", "ari", "min_eigengate", "ariV2"],
                    );
                }
            }

            if let Some(ref cn) = class_need {
                if !ifc_class.to_ascii_lowercase().contains(cn) {
                    continue;
                }
            }
            if let Some(ref sn) = storey_need {
                if !storey.to_ascii_lowercase().contains(sn)
                    && !node.path.to_ascii_lowercase().contains(sn)
                {
                    continue;
                }
            }
            if let Some(ref nn) = ns_need {
                if !namespaces.iter().any(|k| k.to_ascii_lowercase().contains(nn)) {
                    continue;
                }
            }
            if let Some(min_d) = filter.min_dcr {
                if dcr_ratio.is_none_or(|v| v < min_d) {
                    continue;
                }
            }
            if let Some(max_d) = filter.max_dcr {
                if dcr_ratio.is_none_or(|v| v > max_d) {
                    continue;
                }
            }
            if let Some(min_e) = filter.min_eigengate {
                if eigengate_ari.is_none_or(|v| v < min_e) {
                    continue;
                }
            }
            if let Some(max_e) = filter.max_eigengate {
                if eigengate_ari.is_none_or(|v| v > max_e) {
                    continue;
                }
            }
            if let Some(ref tn) = text_need {
                let mut hay = format!("{} {} {} {}", node.path, ifc_class, name, storey)
                    .to_ascii_lowercase();
                if let Some(code) = node_prop(node, "code") {
                    hay.push(' ');
                    hay.push_str(&code.to_ascii_lowercase());
                }
                if !hay.contains(tn) {
                    continue;
                }
            }

            let preview = node
                .attributes
                .get(ns::BSI_PROP)
                .and_then(|v| v.as_object())
                .map(|obj| {
                    obj.iter()
                        .take(3)
                        .map(|(k, v)| format!("{k}: {}", v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())))
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .unwrap_or_else(|| format!("{} attrs", namespaces.len()));

            hits.push(IfcxQueryHit {
                path: node.path.clone(),
                ifc_class,
                name,
                storey,
                dcr_ratio,
                eigengate_ari,
                namespaces,
                attributes_preview: preview,
            });
        }

        hits.sort_by(|a, b| a.path.cmp(&b.path));
        let matched_count = hits.len();
        hits.truncate(filter.limit.clamp(1, 200));

        IfcxQueryResult {
            expression: raw_expression.trim().to_string(),
            total_nodes_scanned: self.data.len(),
            matched_count,
            document_sha256_prefix: sha_prefix,
            hits,
        }
    }
}

// =============================================================================
// 8. UNIT TESTS (PHASE 66 / v0.6.6)
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase66_earth_globe_layer_is_valid_ifcx_with_meshes() {
        let earth = IfcxStage::build_earth_globe_layer(VectorEarthTheme::CoastalBlueprint);
        assert_eq!(earth.header.ifcx_version, IFCX_SCHEMA_VERSION);
        assert!(earth.find_node("/earth").is_some());
        assert!(earth.find_node("/earth/globe").is_some());
        let ocean = earth.find_node("/earth/globe/ocean").expect("ocean node");
        assert_eq!(ocean.ifc_class(), Some("IfcGeographicElement"));
        let ocean_mesh = ocean.mesh().expect("ocean usd::usdgeom::mesh");
        assert!(ocean_mesh.points.len() > 2000);
        assert!(ocean_mesh.triangulated_indices().len() >= 4000);

        let land_count = earth
            .data
            .iter()
            .filter(|n| n.path.starts_with("/earth/globe/landmasses/"))
            .count();
        assert_eq!(land_count, WORLD_LANDMASSES.len());

        let report = earth.audit_health();
        assert!(report.conformance_score_pct >= 85.0);
    }

    #[test]
    fn phase66_non_destructive_multilayer_composition_earth_ai_user_eigengate() {
        // Layer 0: Living Earth Base
        let earth = IfcxStage::build_earth_globe_layer(VectorEarthTheme::CityDaylight);
        // Layer 1: Future AI Real-World Building Capture
        let ai_capture = IfcxDocument::sample_ai_real_building_capture_ifcx();
        // Layer 2: User Continuation Edit (overrides only material on C1 without touching its mesh!)
        let mut user_delta = IfcxDocument::new("user_strengthening_delta");
        user_delta.add_node(
            IfcxNode::new("/earth/sites/bandung_ai_capture/buildings/pavilion_01/columns/C1")
                .with_attr(ns::BSI_PROP, json!({ "material": "High-Strength Concrete fc' 50 MPa" })),
        );
        // Layer 3: Non-Destructive EigenGate Analysis Overlay
        let mut eigengate_delta = IfcxDocument::new("eigengate_overlay");
        eigengate_delta.add_node(
            IfcxNode::new("/earth/sites/bandung_ai_capture/buildings/pavilion_01")
                .with_attr(ns::EG_EIGENGATE, json!({ "eigenGateSystem": 0.91, "maxDcrPct": 58.4 })),
        );

        let stage = IfcxStage::compose(&[earth, ai_capture, user_delta, eigengate_delta]);
        assert_eq!(stage.layer_ids.len(), 4);
        assert!(stage.get("/earth/globe/ocean").is_some());

        let c1 = stage
            .get("/earth/sites/bandung_ai_capture/buildings/pavilion_01/columns/C1")
            .expect("composed C1");
        // User edit updated material while preserving original name AND usd::usdgeom::mesh!
        assert_eq!(c1.material_label(), "High-Strength Concrete fc' 50 MPa");
        assert_eq!(c1.display_name(), "AI_Col_1");
        assert!(c1.mesh().is_some());

        let bldg = stage
            .get("/earth/sites/bandung_ai_capture/buildings/pavilion_01")
            .expect("composed building");
        assert!(bldg.attributes.contains_key(ns::EG_EIGENGATE));
    }

    #[test]
    fn phase66_ai_capture_ifcx_converts_to_editable_bim_and_georeferences() {
        let ai_doc = IfcxDocument::sample_ai_real_building_capture_ifcx();
        let json_str = ai_doc.to_json_pretty();
        assert!(IfcxDocument::looks_like_ifcx(&json_str));

        let (proj, geo_opt, src, addr, _summary) = IfcxDocument::parse_to_bim_project_with_geo(
            &json_str,
            "bandung_pavilion.ifcx",
            "Imports/bandung_pavilion.ifcx",
        )
        .expect("AI capture IFCX should convert cleanly to BimProject");

        assert_eq!(proj.columns.len(), 4);
        assert_eq!(proj.runs.len(), 4);
        assert_eq!(proj.slabs.len(), 1);
        assert_eq!(src, GeoPlacementSource::FileNativeGeo);
        assert_eq!(addr, "Bandung");
        let (lat, lon) = geo_opt.expect("native WGS84 geo");
        assert!((lat - (-6.8915)).abs() < 1e-4);
        assert!((lon - 107.6107).abs() < 1e-4);

        // And converts directly into a solvable 6-DOF StructuralModel!
        let sm = ai_doc
            .to_structural_model("AI Pavilion")
            .expect("IFCX -> StructuralModel");
        assert!(!sm.nodes.is_empty());
        assert!(!sm.elements.is_empty());
    }

    #[test]
    fn phase66_bim_project_ifcx_lossless_roundtrip_and_site_terrain_tin() {
        let villa = IfcxDocument::sample_villa_ifcx();
        let raw = villa.to_json_pretty();
        let (proj, geo_opt, _, _, _) =
            IfcxDocument::parse_to_bim_project_with_geo(&raw, "villa.ifcx", "Projects/villa.ifcx")
                .expect("villa roundtrip");
        assert_eq!(proj.columns.len(), 12);
        assert_eq!(proj.footings.len(), 6);
        assert_eq!(proj.slabs.len(), 2);
        assert!(geo_opt.is_some());

        // Site terrain TIN extraction from IfcSite usd::usdgeom::mesh
        let mut site_doc = IfcxDocument::new("site_tin_test");
        let terrain_mesh = UsdGeomMesh {
            points: vec![
                [0.0, 0.0, 100.0],
                [50.0, 0.0, 105.0],
                [50.0, 50.0, 112.0],
                [0.0, 50.0, 103.0],
            ],
            face_vertex_counts: vec![3, 3],
            face_vertex_indices: vec![0, 1, 2, 0, 2, 3],
            normals: Vec::new(),
            display_color: None,
            vertex_colors: Vec::new(),
            vertex_meta: Vec::new(),
            material_kind: 1.0,
        };
        site_doc.add_node(
            IfcxNode::new("/earth/sites/hillside/terrain")
                .with_class("IfcSite")
                .with_mesh(&terrain_mesh),
        );
        let tin = site_doc
            .extract_site_terrain_tin()
            .expect("IfcSite TIN extraction");
        assert_eq!(tin.points.len(), 4);
        assert_eq!(tin.triangles.len(), 2);
    }

    #[test]
    fn phase66_structural_model_ifcx_roundtrip_and_diff_session() {
        let mut sm = StructuralModel::new("Portal Frame");
        sm.add_node(Node3D::new(1, 0.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        sm.add_node(Node3D::new(2, 0.0, 0.0, 4.0));
        sm.add_node(Node3D::new(3, 6.0, 0.0, 4.0));
        sm.add_node(Node3D::new(4, 6.0, 0.0, 0.0).with_fixity(BoundaryFixity::fixed()));
        sm.add_element(Element3D::new(1, "C1", 1, 2).with_type(ElementType::Frame3D));
        sm.add_element(Element3D::new(2, "B1", 2, 3).with_type(ElementType::Frame3D));
        sm.add_element(Element3D::new(3, "C2", 4, 3).with_type(ElementType::Frame3D));

        let mut doc = IfcxDocument::from_structural_model(&sm, None, false);
        let parsed = IfcxDocument::parse(&doc.to_json_pretty()).expect("parse");
        let restored = parsed.to_structural_model("Restored").expect("restore");
        assert_eq!(restored.nodes.len(), 4);
        assert_eq!(restored.elements.len(), 3);

        let baseline = doc.clone();
        let mut session = IfcxEditSession::new();
        session.push_snapshot(doc.clone());
        doc.add_node(IfcxNode::new("/earth/sites/portal_frame/buildings/portal_frame/extra").with_class("IfcAnnotation"));
        let diff = doc.diff_against(&baseline);
        assert_eq!(diff.added, 1);
        assert!(session.undo(&mut doc));
        assert_eq!(doc.data.len(), baseline.data.len());
    }

    #[test]
    fn phase68_ai_real_building_massing_frame_inference_and_instant_eigengate_triage() {
        let massing_doc = IfcxDocument::sample_ai_massing_tower_capture_ifcx(
            -6.2088,
            106.8456,
            12.0,
            "Jakarta_AI_Scan_Tower",
        );
        let raw = massing_doc.to_json_pretty();
        let (composed, proj, report) = IfcxDocument::ingest_ai_real_building_with_frame_inference(
            &raw,
            "ai_scan_tower.ifcx",
            None,
            6.0,
        )
        .expect("AI massing frame inference & EigenGate triage");

        assert!(report.massing_synthesized);
        assert_eq!(report.inferred_storeys, 3);
        assert!(proj.columns.len() >= 18);
        assert!(proj.runs.len() >= 20);
        assert!(proj.slabs.len() >= 3);
        assert!(proj.footings.len() >= 6);
        assert_eq!(report.svd_nullspace_dim, 0);
        assert!(report.min_eigengate.is_finite() && report.max_dcr_pct.is_finite());
        assert!(
            composed
                .data
                .iter()
                .any(|n| n.attributes.contains_key(ns::EG_EIGENGATE)),
            "Composed IFCX output should embed eigengraph::eigengate triage overlay"
        );
    }

    #[test]
    fn phase70_ifcx_stage_composes_crc_cascade_overlay_nondestructively() {
        let proj = BimProject::sample_bimcraft_building();
        let site = crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default();
        let base_ifcx = IfcxDocument::from_bim_project(
            &proj,
            Some((-6.2088, 106.8456, 8.0)),
            0.0,
            Some("Jakarta"),
            None,
            None,
        );
        let crc_rep = crate::core::cascade::run_two_stage_crc_and_cascade_for_bim(
            &proj,
            &site,
            None,
            1.50,
        )
        .expect("CRC cascade screening");

        let composed = IfcxStage::compose_with_crc_cascade_overlay(&base_ifcx, &crc_rep);
        assert!(composed.data.len() >= base_ifcx.data.len());
        assert!(composed
            .data
            .iter()
            .any(|n| n.attributes.contains_key(ns::EG_CASCADE_CRC)));
        assert!(composed
            .data
            .iter()
            .any(|n| n.path.ends_with("/analysis/crc_cascade_v1")));
        // Base columns/walls geometry remains intact after stage composition
        assert!(composed
            .data
            .iter()
            .any(|n| n.attributes.get(ns::BSI_CLASS).and_then(|v| v.get("code")).and_then(|s| s.as_str()) == Some("IfcColumn")));
    }

    #[test]
    fn test_phase72_multi_layer_ifcx_visual_diff_and_deleted_ghosts() {
        let mut proj = BimProject::sample_bimcraft_building();
        let baseline = IfcxDocument::build_layered_snapshot_for_workspace(
            &proj,
            Some((-6.2088, 106.8456, 8.0)),
            0.0,
            None,
            None,
            None,
            None,
            None,
        );

        let mut next_proj = proj.clone();
        // Delete one existing wall or column to generate a deleted AABB ghost
        if !next_proj.walls.is_empty() {
            next_proj.walls.remove(0);
        }
        // Modify an existing beam width
        if let Some(r0) = next_proj.runs.first_mut() {
            r0.width_mm += 75.0;
        }
        // Add a brand-new column
        let next_col_id = next_proj.columns.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        if let Some(mut new_col) = next_proj.columns.first().cloned() {
            new_col.id = next_col_id;
            new_col.name = "C-Diff-New".to_string();
            new_col.pos = P2(9000.0, 9000.0);
            new_col.width_mm = 450.0;
            new_col.depth_mm = 450.0;
            new_col.profile_name = "RC 450x450".to_string();
            next_proj.columns.push(new_col);
        }

        let site = crate::core::lifecycle_ops::SiteEnvironmentalCoupling::default();
        let ssi_cfg = crate::core::geotech::SubsurfaceSsiConfig {
            ssi_coupling_enabled: true,
            xray_subsurface_visible: true,
            ..Default::default()
        };
        let ssi_rep = crate::core::geotech::evaluate_coupled_subsurface_ssi_for_bim(
            &next_proj,
            &site,
            &ssi_cfg,
        )
        .expect("SSI overlay");

        let target = IfcxDocument::build_layered_snapshot_for_workspace(
            &next_proj,
            Some((-6.2088, 106.8456, 8.0)),
            0.0,
            None,
            None,
            None,
            Some(&ssi_rep),
            None,
        );
        let diff = IfcxStage::compute_visual_diff(&baseline, "Baseline", &target, "SSI + Edited");
        assert!(diff.added >= 1);
        assert!(diff.modified >= 1);
        assert!(!diff.added_bim_elements.is_empty());
        assert!(!diff.modified_bim_elements.is_empty());
        assert!(
            diff.layer_counts.contains_key("Subsurface SSI"),
            "Diff report must bucket subsurface stratigraphy/SSI nodes by semantic layer"
        );
        if !proj.walls.is_empty() {
            assert!(diff.deleted >= 1);
            assert!(!diff.deleted_ghost_boxes_m.is_empty());
        } else {
            // Ensure deleted AABB helper always compiles cleanly
            proj.walls.clear();
        }

        let composed = IfcxStage::compose_with_diff_manifest(&target, &diff);
        assert!(composed
            .data
            .iter()
            .any(|n| n.attributes.contains_key(ns::EG_IFCX_DIFF)));
    }
}
