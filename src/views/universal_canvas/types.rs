//! Domain enums, entity types, archives, and cached render state for Universal Canvas.

use serde::{Deserialize, Serialize};

use crate::core::gis::earth_globe::{EarthBrushAction, MegastructureKind, PlanetaryWorldState};
use crate::core::{BimProject, LifecycleOpsState, Sha256Hasher};
use crate::icons::AppIcon;
use crate::models::{ParametricVariable, StructuralMember};
use crate::theme::ThemeMode;

/// Object Snap geometry mode detected near cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum OsnapKind {
    #[default]
    None,
    Grid,
    Endpoint,
    Midpoint,
    Perpendicular,
    Intersection,
}

impl OsnapKind {
    pub fn short_tag(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Grid => "GRID",
            Self::Endpoint => "END",
            Self::Midpoint => "MID",
            Self::Perpendicular => "PERP",
            Self::Intersection => "INT",
        }
    }
}

/// Revit-style alignment modes for multi-entity drafting layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AlignMode {
    #[default]
    Left,
    Right,
    CenterX,
    Top,
    Bottom,
    CenterY,
}

/// Fill pattern for Revit-style 2D Filled Region / Drafting Hatch entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HatchPattern {
    #[default]
    Diagonal45,
    CrossHatch,
    Horizontal,
    Solid,
}

impl HatchPattern {
    pub fn label(self) -> &'static str {
        match self {
            Self::Diagonal45 => "Diag 45°",
            Self::CrossHatch => "Cross",
            Self::Horizontal => "Horiz",
            Self::Solid => "Solid",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Diagonal45 => Self::CrossHatch,
            Self::CrossHatch => Self::Horizontal,
            Self::Horizontal => Self::Solid,
            Self::Solid => Self::Diagonal45,
        }
    }
}

/// Interactive drafting and markup tools available across every sidebar module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UniversalCanvasTool {
    SelectPan,
    BoxSelect,
    Freehand,
    Line,
    Polyline,
    Rectangle,
    Polygon,
    Circle,
    Ellipse,
    Arc,
    Spline,
    CenterLine,
    BreakLine,
    HatchRegion,
    Dimension,
    AngularDim,
    RadialDim,
    SpotElevation,
    SlopeArrow,
    SectionMark,
    ElevationMark,
    DetailCallout,
    MatchLine,
    NorthArrow,
    RoomTag,
    DoorSwing,
    StairRun,
    InsulationBatt,
    XLine,
    Ray,
    NodePoint,
    Donut,
    Wipeout,
    MText,
    LeaderNote,
    Callout,
    RevisionCloud,
    Eraser,
    // Phase 43: EigenEarth 3D Globe Terraforming & Megaproject Tools
    EarthUplift,
    EarthCarve,
    EarthReclaim,
    EarthForest,
    EarthSolar,
    EarthLake,
    EarthSeawall,
    EarthBridge,
    EarthTower,
    EarthCorridor,
}

impl UniversalCanvasTool {
    pub const ALL: [Self; 38] = [
        Self::SelectPan,
        Self::BoxSelect,
        Self::Freehand,
        Self::Line,
        Self::Polyline,
        Self::Rectangle,
        Self::Polygon,
        Self::Circle,
        Self::Ellipse,
        Self::Arc,
        Self::Spline,
        Self::XLine,
        Self::Ray,
        Self::NodePoint,
        Self::Donut,
        Self::Wipeout,
        Self::CenterLine,
        Self::BreakLine,
        Self::InsulationBatt,
        Self::HatchRegion,
        Self::DoorSwing,
        Self::StairRun,
        Self::Dimension,
        Self::AngularDim,
        Self::RadialDim,
        Self::SpotElevation,
        Self::SlopeArrow,
        Self::SectionMark,
        Self::ElevationMark,
        Self::DetailCallout,
        Self::MatchLine,
        Self::NorthArrow,
        Self::RoomTag,
        Self::LeaderNote,
        Self::MText,
        Self::Callout,
        Self::RevisionCloud,
        Self::Eraser,
    ];

    pub const EARTH_TOOLS: [Self; 10] = [
        Self::EarthUplift,
        Self::EarthCarve,
        Self::EarthReclaim,
        Self::EarthForest,
        Self::EarthSolar,
        Self::EarthLake,
        Self::EarthSeawall,
        Self::EarthBridge,
        Self::EarthTower,
        Self::EarthCorridor,
    ];

    pub fn earth_brush_action(self) -> Option<EarthBrushAction> {
        match self {
            Self::EarthUplift => Some(EarthBrushAction::UpliftMountain),
            Self::EarthCarve => Some(EarthBrushAction::CarveCanal),
            Self::EarthReclaim => Some(EarthBrushAction::ReclaimLand),
            Self::EarthForest => Some(EarthBrushAction::PlantForest),
            Self::EarthSolar => Some(EarthBrushAction::BuildSolarHub),
            Self::EarthLake => Some(EarthBrushAction::CarveLake),
            Self::EarthSeawall => Some(EarthBrushAction::BuildSeawall),
            _ => None,
        }
    }

    pub fn earth_megastructure_kind(self) -> Option<MegastructureKind> {
        match self {
            Self::EarthBridge => Some(MegastructureKind::TransStraitBridge),
            Self::EarthTower => Some(MegastructureKind::ArcologyMegaTower),
            Self::EarthCorridor => Some(MegastructureKind::SolarCleanCorridor),
            _ => None,
        }
    }

    pub fn is_earth_tool(self) -> bool {
        self.earth_brush_action().is_some() || self.earth_megastructure_kind().is_some()
    }

    pub fn app_icon(self) -> AppIcon {
        match self {
            Self::SelectPan => AppIcon::CursorPan,
            Self::BoxSelect => AppIcon::SelectArrow,
            Self::Freehand => AppIcon::Pencil,
            Self::Line => AppIcon::LineSeg,
            Self::Polyline => AppIcon::LinkChain,
            Self::Rectangle => AppIcon::RectShape,
            Self::Polygon => AppIcon::Cube3D,
            Self::Circle => AppIcon::CircleShape,
            Self::Ellipse => AppIcon::Globe,
            Self::Arc => AppIcon::ArcCurve,
            Self::Spline => AppIcon::Waves,
            Self::CenterLine => AppIcon::Target,
            Self::BreakLine => AppIcon::Scissors,
            Self::HatchRegion => AppIcon::Grid,
            Self::Dimension => AppIcon::DimensionRuler,
            Self::AngularDim => AppIcon::Compass,
            Self::RadialDim => AppIcon::CircleShape,
            Self::SpotElevation => AppIcon::MapPin,
            Self::SlopeArrow => AppIcon::ArrowDown,
            Self::SectionMark => AppIcon::SectionCut,
            Self::ElevationMark => AppIcon::Camera,
            Self::DetailCallout => AppIcon::Search,
            Self::MatchLine => AppIcon::Minus,
            Self::NorthArrow => AppIcon::Compass,
            Self::RoomTag => AppIcon::Building,
            Self::DoorSwing => AppIcon::Door,
            Self::StairRun => AppIcon::Stairs,
            Self::InsulationBatt => AppIcon::Waves,
            Self::XLine => AppIcon::LineSeg,
            Self::Ray => AppIcon::ArrowRight,
            Self::NodePoint => AppIcon::Target,
            Self::Donut => AppIcon::CircleShape,
            Self::Wipeout => AppIcon::Slab,
            Self::MText => AppIcon::Document,
            Self::LeaderNote => AppIcon::ArrowRight,
            Self::Callout => AppIcon::CommentNote,
            Self::RevisionCloud => AppIcon::Sparkles,
            Self::Eraser => AppIcon::Eraser,
            Self::EarthUplift => AppIcon::Mountain,
            Self::EarthCarve => AppIcon::Waves,
            Self::EarthReclaim => AppIcon::Slab,
            Self::EarthForest => AppIcon::Trees,
            Self::EarthSolar => AppIcon::Sun,
            Self::EarthLake => AppIcon::Waves,
            Self::EarthSeawall => AppIcon::Shield,
            Self::EarthBridge => AppIcon::BridgeSpan,
            Self::EarthTower => AppIcon::Building,
            Self::EarthCorridor => AppIcon::Bolt,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::SelectPan => "Pan",
            Self::BoxSelect => "BoxSel",
            Self::Freehand => "Draw",
            Self::Line => "Line",
            Self::Polyline => "PLine",
            Self::Rectangle => "Rect",
            Self::Polygon => "Poly",
            Self::Circle => "Circle",
            Self::Ellipse => "Ellipse",
            Self::Arc => "Arc",
            Self::Spline => "Spline",
            Self::CenterLine => "CLine",
            Self::BreakLine => "Break",
            Self::HatchRegion => "Hatch",
            Self::Dimension => "Dim",
            Self::AngularDim => "Angle",
            Self::RadialDim => "Rad Ø",
            Self::SpotElevation => "SpotEL",
            Self::SlopeArrow => "Slope",
            Self::SectionMark => "Section",
            Self::ElevationMark => "Elev",
            Self::DetailCallout => "Callout",
            Self::MatchLine => "MatchLn",
            Self::NorthArrow => "North",
            Self::RoomTag => "Room",
            Self::DoorSwing => "Door2D",
            Self::StairRun => "Stair2D",
            Self::InsulationBatt => "Insul",
            Self::XLine => "XLine",
            Self::Ray => "Ray",
            Self::NodePoint => "Point",
            Self::Donut => "Donut",
            Self::Wipeout => "Wipeout",
            Self::MText => "MText",
            Self::LeaderNote => "Leader",
            Self::Callout => "Note",
            Self::RevisionCloud => "Cloud",
            Self::Eraser => "Erase",
            Self::EarthUplift => "Uplift",
            Self::EarthCarve => "Carve",
            Self::EarthReclaim => "Reclaim",
            Self::EarthForest => "Forest",
            Self::EarthSolar => "Solar",
            Self::EarthLake => "Lake",
            Self::EarthSeawall => "Seawall",
            Self::EarthBridge => "Bridge",
            Self::EarthTower => "Tower",
            Self::EarthCorridor => "CleanGrid",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::SelectPan => "Orbit 3D Earth / Pan 2D canvas with drag (or right-drag in any tool); click to select",
            Self::BoxSelect => "Marquee select: drag Left->Right (Blue Window enclosed) or Right->Left (Green Crossing) [V]",
            Self::Freehand => "Freehand engineering sketch synced across all 15 modules",
            Self::Line => "Draw straight/geodesic line segment (click-drag)",
            Self::Polyline => "Revit Chain Polyline: click vertices (Enter/Right-click to finish, C to close, Esc to cancel)",
            Self::Rectangle => "Draw rectangular zone / bay boundary (click-drag)",
            Self::Polygon => "Draw regular inscribed N-gon polygon (drag center to corner)",
            Self::Circle => "Draw radial envelope / circle (drag center to radius)",
            Self::Ellipse => "Draw axis-aligned ellipse (drag bounding corner)",
            Self::Arc => "Revit 3-Point Arc: click Start -> End -> Bulge Midpoint",
            Self::Spline => "Revit Smooth Spline: click control points (Enter/Right-click to finish, Esc to cancel)",
            Self::CenterLine => "Revit Centerline Axis (CL): draw long-dash-short-dash centerline with C/L symbol",
            Self::BreakLine => "Revit Break Line (BL): draw architectural/structural zig-zag section break symbol",
            Self::HatchRegion => "Revit Filled Region / 2D Hatch: drag area (re-click Hatch to cycle Diag 45° / Cross / Horiz / Solid)",
            Self::Dimension => "Revit Aligned Dimension (DI): measure and pin world distance in millimetres",
            Self::AngularDim => "Revit Angular Dimension: 3-click Vertex -> Arm 1 -> Arm 2 to annotate exact angle in degrees",
            Self::RadialDim => "Revit Radial/Diameter Dimension: drag Center -> Edge to annotate R and Ø",
            Self::SpotElevation => "Revit Spot Elevation (EL): click to place crosshair elevation datum marker",
            Self::SlopeArrow => "Revit Spot Slope Arrow: drag high -> low to annotate ramp/roof slope % and ratio",
            Self::SectionMark => "Revit Section Cut Line (SEC): drag cut line with directional arrow and section bubble",
            Self::ElevationMark => "Revit Elevation Marker: click to place circular interior/exterior elevation pointer",
            Self::DetailCallout => "Revit Detail View Callout: drag region to frame detail with reference bubble (D1/S-204)",
            Self::MatchLine => "Revit Matchline (ML): drag dashed sheet-split matchline across large floor plans",
            Self::NorthArrow => "Architectural North Arrow: click to place true-North compass rose symbol",
            Self::RoomTag => "Revit Room Tag (RM): click to place room name, number & area readout box",
            Self::DoorSwing => "Architectural 2D Door Swing: drag Hinge -> Latch to draw leaf + 90° swing arc (promotes to BimOpening)",
            Self::StairRun => "Architectural 2D Stair Run: drag Bottom -> Top to draw treads & UP direction arrow",
            Self::InsulationBatt => "Revit Batt Insulation (INS): drag strip to draw continuous sine-loop thermal insulation",
            Self::XLine => "AutoCAD Construction Line (XL): infinite reference line through two points",
            Self::Ray => "AutoCAD Ray (RAY): semi-infinite construction ray from start through direction point",
            Self::NodePoint => "AutoCAD Point Node (PO): place surveyor cross/circle node marker with coordinates",
            Self::Donut => "AutoCAD Donut (DO): drag center -> outer rim to draw shaded concentric ring",
            Self::Wipeout => "AutoCAD Wipeout (WI): opaque masking box hiding underlying hatch/grid lines",
            Self::MText => "AutoCAD Multi-line Text (MT): click to place boxed engineering text block",
            Self::LeaderNote => "Revit Leader Text Note (TX): drag Arrow Tip -> Note Tail to place arrow callout",
            Self::Callout => "Click canvas to place text annotation callout",
            Self::RevisionCloud => "Revit Revision Cloud: drag perimeter to mark revised drafting region",
            Self::Eraser => "Click any user-drawn object to remove it",
            Self::EarthUplift => "Terraform Brush: Uplift mountains, plateaus & coastal dikes on 3D Earth",
            Self::EarthCarve => "Terraform Brush: Carve valleys, sea canals & trenches into Earth terrain",
            Self::EarthReclaim => "Terraform Brush: Reclaim shallow ocean seabed into habitable protected land",
            Self::EarthForest => "Biome Brush: Plant continental Mega-Forest belt (-CO2, cools Earth)",
            Self::EarthSolar => "Energy Brush: Build utility Solar Hub array (+GW clean power, -CO2)",
            Self::EarthLake => "Hydro Brush: Excavate inland Freshwater Lake / Pumped-Hydro Reservoir",
            Self::EarthSeawall => "Defense Brush: Fortify coastline with Flood Seawall barrier against rising seas",
            Self::EarthBridge => "Megaproject Span: Drag across straits/oceans to build curved Great-Circle Mega-Bridge",
            Self::EarthTower => "Megaproject Beacon: Click Earth to erect 3D Arcology Mega-Tower along zenith normal",
            Self::EarthCorridor => "Clean Energy Span: Drag across continents to deploy HVDC Solar Clean Corridor",
        }
    }
}

/// Geometry primitive stored in world coordinates (millimetres) and synchronized across all modules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CanvasShapeKind {
    Freehand { points_mm: Vec<[f64; 2]> },
    Line { start_mm: [f64; 2], end_mm: [f64; 2] },
    Polyline { points_mm: Vec<[f64; 2]>, closed: bool },
    Rectangle { min_mm: [f64; 2], max_mm: [f64; 2] },
    Polygon { center_mm: [f64; 2], radius_mm: f64, sides: u8 },
    Circle { center_mm: [f64; 2], radius_mm: f64 },
    Ellipse { center_mm: [f64; 2], rx_mm: f64, ry_mm: f64 },
    Arc { start_mm: [f64; 2], mid_mm: [f64; 2], end_mm: [f64; 2] },
    Spline { control_pts_mm: Vec<[f64; 2]> },
    CenterLine { start_mm: [f64; 2], end_mm: [f64; 2] },
    BreakLine { start_mm: [f64; 2], end_mm: [f64; 2] },
    HatchRegion { min_mm: [f64; 2], max_mm: [f64; 2], pattern: HatchPattern },
    Dimension { start_mm: [f64; 2], end_mm: [f64; 2] },
    AngularDim { vertex_mm: [f64; 2], arm1_mm: [f64; 2], arm2_mm: [f64; 2] },
    RadialDim { center_mm: [f64; 2], edge_mm: [f64; 2] },
    SpotElevation { pos_mm: [f64; 2], elev_m: f64 },
    SlopeArrow { start_mm: [f64; 2], end_mm: [f64; 2], slope_pct: f64 },
    SectionMark { start_mm: [f64; 2], end_mm: [f64; 2], label: String },
    ElevationMark { pos_mm: [f64; 2], label: String, dir_deg: f64 },
    DetailCallout { min_mm: [f64; 2], max_mm: [f64; 2], ref_label: String },
    MatchLine { start_mm: [f64; 2], end_mm: [f64; 2] },
    NorthArrow { pos_mm: [f64; 2], rotation_deg: f64 },
    RoomTag { pos_mm: [f64; 2], name: String, number: String, area_m2: f64 },
    DoorSwing { hinge_mm: [f64; 2], latch_mm: [f64; 2] },
    StairRun { start_mm: [f64; 2], end_mm: [f64; 2] },
    InsulationBatt { start_mm: [f64; 2], end_mm: [f64; 2] },
    XLine { base_mm: [f64; 2], dir_mm: [f64; 2] },
    Ray { start_mm: [f64; 2], through_mm: [f64; 2] },
    NodePoint { pos_mm: [f64; 2] },
    Donut { center_mm: [f64; 2], inner_r_mm: f64, outer_r_mm: f64 },
    Wipeout { min_mm: [f64; 2], max_mm: [f64; 2] },
    MText { pos_mm: [f64; 2], text: String },
    LeaderNote { tip_mm: [f64; 2], tail_mm: [f64; 2], text: String },
    Callout { pos_mm: [f64; 2], text: String },
    RevisionCloud { min_mm: [f64; 2], max_mm: [f64; 2], note: String },
}

/// Synchronized drawing entity tagged with its originating module layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasEntity {
    pub id: usize,
    pub pillar_badge: String,
    pub pillar_name: String,
    pub kind: CanvasShapeKind,
    pub color_rgb: [u8; 3],
    pub stroke_width: f32,
    #[serde(default)]
    pub layer_id: String,
}

/// Revit-style Visibility/Graphics (VG) category visibility & lock controls for the active BIM model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BimCategoryVisibility {
    #[serde(default = "default_globe_true")]
    pub show_columns: bool,
    #[serde(default = "default_globe_true")]
    pub show_beams: bool,
    #[serde(default = "default_globe_true")]
    pub show_walls: bool,
    #[serde(default = "default_globe_true")]
    pub show_slabs: bool,
    #[serde(default = "default_globe_true")]
    pub show_footings: bool,
    #[serde(default = "default_globe_true")]
    pub show_grid_and_axes: bool,
    #[serde(default)]
    pub lock_columns: bool,
    #[serde(default)]
    pub lock_beams: bool,
    #[serde(default)]
    pub lock_walls: bool,
    #[serde(default)]
    pub lock_slabs: bool,
    #[serde(default)]
    pub lock_footings: bool,
}

impl Default for BimCategoryVisibility {
    fn default() -> Self {
        Self {
            show_columns: true,
            show_beams: true,
            show_walls: true,
            show_slabs: true,
            show_footings: true,
            show_grid_and_axes: true,
            lock_columns: false,
            lock_beams: false,
            lock_walls: false,
            lock_slabs: false,
            lock_footings: false,
        }
    }
}

impl BimCategoryVisibility {
    pub fn bitmask(&self) -> u64 {
        u64::from(self.show_columns)
            | (u64::from(self.show_beams) << 1)
            | (u64::from(self.show_walls) << 2)
            | (u64::from(self.show_slabs) << 3)
            | (u64::from(self.show_footings) << 4)
            | (u64::from(self.show_grid_and_axes) << 5)
    }

    pub fn show_all(&mut self) {
        self.show_columns = true;
        self.show_beams = true;
        self.show_walls = true;
        self.show_slabs = true;
        self.show_footings = true;
        self.show_grid_and_axes = true;
    }

    pub fn is_all_visible(&self) -> bool {
        self.show_columns
            && self.show_beams
            && self.show_walls
            && self.show_slabs
            && self.show_footings
            && self.show_grid_and_axes
    }

    pub fn isolate_category(&mut self, category: &str) {
        let key = category.to_ascii_lowercase();
        self.show_columns = key == "columns";
        self.show_beams = key == "beams";
        self.show_walls = key == "walls";
        self.show_slabs = key == "slabs";
        self.show_footings = key == "footings";
        self.show_grid_and_axes = key == "grid";
    }

    /// Returns whether a BIM element category is currently locked against inspector edits or deletion.
    pub fn is_bim_kind_locked(&self, kind: crate::core::BimElementKind) -> bool {
        match kind {
            crate::core::BimElementKind::Column => self.lock_columns,
            crate::core::BimElementKind::Run => self.lock_beams,
            crate::core::BimElementKind::Wall => self.lock_walls,
            crate::core::BimElementKind::Slab => self.lock_slabs,
            crate::core::BimElementKind::Footing => self.lock_footings,
        }
    }

    /// Updates lock status for a BIM element category (e.g. 1-click unlock inside Smart Inspector).
    pub fn set_bim_kind_locked(&mut self, kind: crate::core::BimElementKind, locked: bool) {
        match kind {
            crate::core::BimElementKind::Column => self.lock_columns = locked,
            crate::core::BimElementKind::Run => self.lock_beams = locked,
            crate::core::BimElementKind::Wall => self.lock_walls = locked,
            crate::core::BimElementKind::Slab => self.lock_slabs = locked,
            crate::core::BimElementKind::Footing => self.lock_footings = locked,
        }
    }

    pub fn is_bim_kind_visible(&self, kind: crate::core::BimElementKind) -> bool {
        match kind {
            crate::core::BimElementKind::Column => self.show_columns,
            crate::core::BimElementKind::Run => self.show_beams,
            crate::core::BimElementKind::Wall => self.show_walls,
            crate::core::BimElementKind::Slab => self.show_slabs,
            crate::core::BimElementKind::Footing => self.show_footings,
        }
    }

    pub fn any_locked(&self) -> bool {
        self.lock_columns
            || self.lock_beams
            || self.lock_walls
            || self.lock_slabs
            || self.lock_footings
    }

    pub fn unlock_all(&mut self) {
        self.lock_columns = false;
        self.lock_beams = false;
        self.lock_walls = false;
        self.lock_slabs = false;
        self.lock_footings = false;
    }

    pub fn reset_all(&mut self) {
        self.show_all();
        self.unlock_all();
    }

    pub fn hidden_labels(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.show_columns {
            out.push("Columns");
        }
        if !self.show_beams {
            out.push("Beams");
        }
        if !self.show_walls {
            out.push("Walls");
        }
        if !self.show_slabs {
            out.push("Slabs");
        }
        if !self.show_footings {
            out.push("Footings");
        }
        if !self.show_grid_and_axes {
            out.push("Grid");
        }
        out
    }

    pub fn locked_labels(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.lock_columns {
            out.push("Columns");
        }
        if self.lock_beams {
            out.push("Beams");
        }
        if self.lock_walls {
            out.push("Walls");
        }
        if self.lock_slabs {
            out.push("Slabs");
        }
        if self.lock_footings {
            out.push("Footings");
        }
        out
    }

    /// Returns a filtered `BimProject` clone omitting hidden BIM categories for VG-aware IFCX export.
    pub fn filter_bim_project(&self, project: &BimProject) -> BimProject {
        let mut filtered = project.clone();
        if !self.show_columns {
            filtered.columns.clear();
        }
        if !self.show_beams {
            filtered.runs.clear();
        }
        if !self.show_walls {
            filtered.walls.clear();
        }
        if !self.show_slabs {
            filtered.slabs.clear();
        }
        if !self.show_footings {
            filtered.footings.clear();
        }
        if !self.show_grid_and_axes {
            filtered.grids.clear();
        }
        filtered
    }
}

/// AutoCAD-compatible 2D CAD drafting & annotation layer definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CadDraftingLayer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub color_rgb: [u8; 3],
}

impl CadDraftingLayer {
    pub fn default_layers() -> Vec<Self> {
        vec![
            Self {
                id: "0-Sketch".to_string(),
                name: "0-Sketch".to_string(),
                visible: true,
                locked: false,
                color_rgb: [56, 189, 248],
            },
            Self {
                id: "S-Grid".to_string(),
                name: "S-Grid".to_string(),
                visible: true,
                locked: false,
                color_rgb: [148, 163, 184],
            },
            Self {
                id: "A-Anno".to_string(),
                name: "A-Anno".to_string(),
                visible: true,
                locked: false,
                color_rgb: [250, 204, 21],
            },
            Self {
                id: "C-Survey".to_string(),
                name: "C-Survey".to_string(),
                visible: true,
                locked: false,
                color_rgb: [52, 211, 153],
            },
        ]
    }
}

/// Engineering standard CAD drafting layer bundle presets (AIA CAD Layer Guidelines & ISO 13567).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CadLayerStandardPreset {
    AiaStructural,
    Iso13567,
}

/// Unified Visibility/Graphics (VG) + 2D CAD Drafting Layer manager persisted in `.eigen.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisibilityGraphicsState {
    #[serde(default)]
    pub bim: BimCategoryVisibility,
    #[serde(default = "CadDraftingLayer::default_layers")]
    pub cad_layers: Vec<CadDraftingLayer>,
    #[serde(default = "default_cad_layer_id")]
    pub active_cad_layer_id: String,
    #[serde(default)]
    pub color_by_layer: bool,
}

fn default_cad_layer_id() -> String {
    "0-Sketch".to_string()
}

impl Default for VisibilityGraphicsState {
    fn default() -> Self {
        Self {
            bim: BimCategoryVisibility::default(),
            cad_layers: CadDraftingLayer::default_layers(),
            active_cad_layer_id: default_cad_layer_id(),
            color_by_layer: false,
        }
    }
}

impl VisibilityGraphicsState {
    pub fn add_custom_layer(&mut self, raw_name: &str, color_rgb: [u8; 3]) -> bool {
        let trimmed = raw_name.trim();
        if trimmed.is_empty() {
            return false;
        }
        let id = trimmed.replace(' ', "-");
        if self
            .cad_layers
            .iter()
            .any(|l| l.id.eq_ignore_ascii_case(&id) || l.name.eq_ignore_ascii_case(trimmed))
        {
            return false;
        }
        self.cad_layers.push(CadDraftingLayer {
            id: id.clone(),
            name: trimmed.to_string(),
            visible: true,
            locked: false,
            color_rgb,
        });
        self.active_cad_layer_id = id;
        true
    }

    pub fn is_cad_layer_visible(&self, layer_id: &str) -> bool {
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        self.cad_layers
            .iter()
            .find(|l| l.id == key)
            .map_or(true, |l| l.visible)
    }

    pub fn is_cad_layer_locked(&self, layer_id: &str) -> bool {
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        self.cad_layers
            .iter()
            .find(|l| l.id == key)
            .is_some_and(|l| l.locked)
    }

    pub fn active_cad_layer(&self) -> Option<&CadDraftingLayer> {
        let key = if self.active_cad_layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            self.active_cad_layer_id.trim()
        };
        self.cad_layers
            .iter()
            .find(|l| l.id == key)
            .or_else(|| self.cad_layers.first())
    }

    pub fn active_cad_layer_color_rgb(&self) -> [u8; 3] {
        self.active_cad_layer()
            .map_or([56, 189, 248], |l| l.color_rgb)
    }

    pub fn is_active_cad_layer_locked(&self) -> bool {
        self.is_cad_layer_locked(&self.active_cad_layer_id)
    }

    pub fn set_cad_layer_locked(&mut self, layer_id: &str, locked: bool) {
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        if let Some(layer) = self.cad_layers.iter_mut().find(|l| l.id == key) {
            layer.locked = locked;
        }
    }

    pub fn cycle_active_cad_layer(&mut self) {
        if self.cad_layers.is_empty() {
            return;
        }
        let cur = self
            .cad_layers
            .iter()
            .position(|l| l.id == self.active_cad_layer_id)
            .unwrap_or(0);
        for offset in 1..=self.cad_layers.len() {
            let idx = (cur + offset) % self.cad_layers.len();
            if self.cad_layers[idx].visible {
                self.active_cad_layer_id = self.cad_layers[idx].id.clone();
                return;
            }
        }
        let next = (cur + 1) % self.cad_layers.len();
        self.active_cad_layer_id = self.cad_layers[next].id.clone();
    }

    pub fn layer_color_rgb(&self, layer_id: &str) -> Option<[u8; 3]> {
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        self.cad_layers
            .iter()
            .find(|l| l.id == key)
            .map(|l| l.color_rgb)
    }

    pub fn cycle_layer_color(&mut self, layer_id: &str) -> Option<[u8; 3]> {
        const PALETTE: [[u8; 3]; 8] = [
            [56, 189, 248],
            [148, 163, 184],
            [250, 204, 21],
            [52, 211, 153],
            [168, 85, 247],
            [244, 63, 94],
            [251, 146, 60],
            [248, 250, 252],
        ];
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        let layer = self.cad_layers.iter_mut().find(|l| l.id == key)?;
        let cur_idx = PALETTE.iter().position(|c| *c == layer.color_rgb);
        let next = match cur_idx {
            Some(i) => PALETTE[(i + 1) % PALETTE.len()],
            None => PALETTE[0],
        };
        layer.color_rgb = next;
        Some(next)
    }

    pub fn isolate_cad_layer(&mut self, layer_id: &str) {
        let key = if layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            layer_id.trim()
        };
        if !self.cad_layers.iter().any(|l| l.id == key) {
            return;
        }
        for layer in &mut self.cad_layers {
            layer.visible = layer.id == key;
        }
        self.active_cad_layer_id = key.to_string();
    }

    pub fn show_all_cad_layers(&mut self) {
        for layer in &mut self.cad_layers {
            layer.visible = true;
        }
    }

    pub fn delete_custom_layer(&mut self, layer_id: &str) -> bool {
        let key = layer_id.trim();
        if key.is_empty() || key == "0-Sketch" {
            return false;
        }
        let Some(pos) = self.cad_layers.iter().position(|l| l.id == key) else {
            return false;
        };
        if self.cad_layers[pos].locked {
            return false;
        }
        self.cad_layers.remove(pos);
        if self.active_cad_layer_id == key {
            self.active_cad_layer_id = "0-Sketch".to_string();
        }
        true
    }

    pub fn apply_standard_preset(&mut self, preset: CadLayerStandardPreset) -> usize {
        let specs: &[(&str, [u8; 3])] = match preset {
            CadLayerStandardPreset::AiaStructural => &[
                ("S-COLS", [56, 189, 248]),
                ("S-BEAM", [52, 211, 153]),
                ("S-SLAB", [148, 163, 184]),
                ("S-WALL", [251, 146, 60]),
                ("S-FNDN", [168, 85, 247]),
                ("S-REBR", [244, 63, 94]),
                ("A-DIMS", [250, 204, 21]),
                ("M-HVAC", [34, 211, 238]),
                ("E-POWR", [248, 113, 113]),
            ],
            CadLayerStandardPreset::Iso13567 => &[
                ("S-28-COLS", [56, 189, 248]),
                ("S-28-BEAM", [52, 211, 153]),
                ("S-23-SLAB", [148, 163, 184]),
                ("A-21-WALL", [251, 146, 60]),
                ("S-16-FNDN", [168, 85, 247]),
                ("A-90-ANNO", [250, 204, 21]),
                ("M-57-HVAC", [34, 211, 238]),
                ("E-60-POWR", [248, 113, 113]),
            ],
        };
        let mut added = 0usize;
        for &(name, color_rgb) in specs {
            let exists = self
                .cad_layers
                .iter()
                .any(|l| l.id.eq_ignore_ascii_case(name) || l.name.eq_ignore_ascii_case(name));
            if !exists {
                self.cad_layers.push(CadDraftingLayer {
                    id: name.to_string(),
                    name: name.to_string(),
                    visible: true,
                    locked: false,
                    color_rgb,
                });
                added += 1;
            }
        }
        added
    }

    pub fn content_revision_hash(&self) -> u64 {
        let mut h = self.bim.bitmask()
            ^ (self.cad_layers.len() as u64).wrapping_mul(1_000_003)
            ^ (u64::from(self.color_by_layer) << 63);
        for (idx, l) in self.cad_layers.iter().enumerate() {
            h ^= (u64::from(l.visible) | (u64::from(l.locked) << 1)) << ((idx * 2) % 48);
            let rgb_bits = u64::from(l.color_rgb[0])
                | (u64::from(l.color_rgb[1]) << 8)
                | (u64::from(l.color_rgb[2]) << 16);
            h ^= rgb_bits.rotate_left(((idx * 7) % 40) as u32);
        }
        h
    }
}

/// Workspace and canvas preferences persisted inside the single-file archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceCanvasSettings {
    pub theme_mode: ThemeMode,
    pub canvas_height_ratio: f32,
    pub freeze_by_default: bool,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub grid_spacing_mm: f64,
    pub show_bim_base_layer: bool,
    pub show_domain_overlay: bool,
    pub sync_all_layers: bool,
    pub show_floating_inspector: bool,
    pub show_ai_copilot: bool,
    pub unit_system: String,
    pub design_standard: String,
    pub solver_threads: usize,
    pub enable_svd_guard: bool,
    pub enable_anti_leakage: bool,
}

/// Unified single-file `.eigen.json` workspace archive synchronizing BIM, structural analysis,
/// parametric variables, all 15-module canvas drawings, and workspace settings with SHA-256 verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedWorkspaceArchive {
    pub format_version: String,
    pub engine_version: String,
    pub project_name: String,
    pub bim_project: BimProject,
    pub members: Vec<StructuralMember>,
    pub parametric_variables: Vec<ParametricVariable>,
    pub canvas_entities: Vec<CanvasEntity>,
    pub workspace_settings: WorkspaceCanvasSettings,
    #[serde(default)]
    pub world_origin_lat_lon: Option<(f64, f64)>,
    #[serde(default)]
    pub map_center_lat_lon: Option<(f64, f64)>,
    #[serde(default)]
    pub map_zoom: Option<f32>,
    #[serde(default)]
    pub real_earth_basemap: Option<crate::core::gis::RealEarthBasemapMode>,
    #[serde(default)]
    pub active_site_parcel: Option<crate::core::gis::SiteParcelBoundary>,
    #[serde(default)]
    pub ortho_2d_view: Option<crate::views::universal_canvas::Ortho2DViewState>,
    #[serde(default)]
    pub design_overrides: Option<crate::core::StructuralDesignOverrides>,
    #[serde(default)]
    pub live_dem_contours_enabled: bool,
    #[serde(default)]
    pub live_dem_contour_interval_m: f32,
    #[serde(default)]
    pub live_slope_hazard_enabled: bool,
    #[serde(default = "default_globe_true")]
    pub globe_mode: bool,
    #[serde(default)]
    pub planetary_world: PlanetaryWorldState,
    #[serde(default)]
    pub lifecycle_ops: LifecycleOpsState,
    #[serde(default)]
    pub city_scene: crate::core::gis::IfcxCityScene,
    #[serde(default)]
    pub district_hazard: crate::core::gis::DistrictHazardConfig,
    #[serde(default)]
    pub subsurface_ssi: crate::core::geotech::SubsurfaceSsiConfig,
    #[serde(default)]
    pub portfolio_retrofit: crate::core::portfolio_retrofit::PortfolioRetrofitConfig,
    #[serde(default)]
    pub ground_motion_replay: crate::core::ground_motion_replay::GroundMotionReplayConfig,
    #[serde(default)]
    pub shm_digital_twin: crate::core::shm_twin::ShmDigitalTwinConfig,
    #[serde(default)]
    pub evacuation_routing: crate::core::evacuation_routing::EvacuationRoutingConfig,
    #[serde(default)]
    pub shm_watchdog: crate::core::shm_watchdog::ShmWatchdogConfig,
    #[serde(default)]
    pub monte_carlo_config: crate::core::gpu_fragility_mc::MonteCarloFragilityConfig,
    #[serde(default)]
    pub collab_config: crate::core::ifcx_collab::IfcxCollabConfig,
    #[serde(default)]
    pub trade_study_config: crate::core::trade_study::TradeStudyConfig,
    #[serde(default)]
    pub eigenflow_config: crate::core::eigenflow::EigenFlowConfig,
    #[serde(default)]
    pub extreme_events_config: crate::core::extreme_events::ExtremeEventsConfig,
    #[serde(default)]
    pub isolation_studio_config: crate::core::base_isolation_studio::IsolationStudioConfig,
    #[serde(default)]
    pub wind_studio_config: crate::core::wind_studio::WindStudioConfig,
    #[serde(default)]
    pub shear_wall_studio_config: crate::core::shear_wall_studio::ShearWallStudioConfig,
    #[serde(default)]
    pub connection_studio_config: crate::core::connection_studio::ConnectionStudioConfig,
    #[serde(default)]
    pub prestress_studio_config: crate::core::prestress_studio::PrestressStudioConfig,
    #[serde(default)]
    pub composite_studio_config: crate::core::composite_studio::CompositeStudioConfig,
    #[serde(default)]
    pub reliability_studio_config: crate::core::reliability_studio::ReliabilityStudioConfig,
    #[serde(default)]
    pub foundation_studio_config: crate::core::foundation_studio::FoundationStudioConfig,
    #[serde(default)]
    pub construction_lca_config: crate::core::construction_lca_studio::ConstructionLcaConfig,
    #[serde(default)]
    pub zoning_config: crate::core::zoning_agent::SiteZoningConfig,
    #[serde(default)]
    pub program_config: crate::core::program_agent::SpatialProgramConfig,
    #[serde(default)]
    pub massing_config: crate::core::massing_agent::MassingStudyConfig,
    #[serde(default)]
    pub solar_envelope_config: crate::core::solar_envelope::SolarEnvelopeConfig,
    #[serde(default)]
    pub daylight_config: crate::core::daylight_interior::DaylightInteriorConfig,
    #[serde(default = "default_globe_true")]
    pub realistic_landscape_enabled: bool,
    #[serde(default)]
    pub sea_level_m: f32,
    #[serde(default = "default_globe_true")]
    pub show_water_surface: bool,
    #[serde(default)]
    pub terrain_sculpt: crate::core::gis::TerrainSculptConfig,
    #[serde(default)]
    pub section_box: SectionBoxConfig,
    #[serde(default)]
    pub mep_config: crate::core::mep_engine::MepSystemsConfig,
    #[serde(default)]
    pub clash_config: crate::core::clash_engine::SpatialClashConfig,
    #[serde(default)]
    pub urban_utilities_config: crate::core::gis::UrbanUtilitiesConfig,
    #[serde(default)]
    pub intersection_config: crate::core::gis::CityIntersectionConfig,
    #[serde(default)]
    pub visibility_graphics: VisibilityGraphicsState,
    #[serde(default)]
    pub ifcx_stage_stack: crate::core::ifcx::IfcxStageStack,
    #[serde(default)]
    pub ifcx_variant_set: crate::core::ifcx::IfcxVariantSet,
    pub sha256_seal: String,
}

/// Interactive 3D Section-Box face drag handle identifier (`±X / ±Y / ±Z`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SectionBoxFaceHandle {
    #[default]
    None,
    MinX,
    MaxX,
    MinY,
    MaxY,
    MinZ,
    MaxZ,
}

impl SectionBoxFaceHandle {
    pub const ALL_FACES: &'static [Self] = &[
        Self::MinX,
        Self::MaxX,
        Self::MinY,
        Self::MaxY,
        Self::MinZ,
        Self::MaxZ,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "",
            Self::MinX => "-X",
            Self::MaxX => "+X",
            Self::MinY => "-Y",
            Self::MaxY => "+Y",
            Self::MinZ => "-Z",
            Self::MaxZ => "+Z",
        }
    }

    pub fn axis_index(self) -> Option<usize> {
        match self {
            Self::MinX | Self::MaxX => Some(0),
            Self::MinY | Self::MaxY => Some(1),
            Self::MinZ | Self::MaxZ => Some(2),
            Self::None => None,
        }
    }

    pub fn is_max(self) -> bool {
        matches!(self, Self::MaxX | Self::MaxY | Self::MaxZ)
    }

    pub fn outward_normal(self) -> [f32; 3] {
        match self {
            Self::MinX => [-1.0, 0.0, 0.0],
            Self::MaxX => [1.0, 0.0, 0.0],
            Self::MinY => [0.0, -1.0, 0.0],
            Self::MaxY => [0.0, 1.0, 0.0],
            Self::MinZ => [0.0, 0.0, -1.0],
            Self::MaxZ => [0.0, 0.0, 1.0],
            Self::None => [0.0, 0.0, 0.0],
        }
    }
}

/// Real-time 3D WebGPU Section Box and active-story horizontal cut plane configuration (RTC ENU meters).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SectionBoxConfig {
    pub enabled: bool,
    pub level_cut_mode: bool,
    pub clip_terrain_and_city: bool,
    pub show_wireframe: bool,
    pub min_enu_m: [f32; 3],
    pub max_enu_m: [f32; 3],
    pub cut_plane_offset_m: f32,
}

impl Default for SectionBoxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            level_cut_mode: false,
            clip_terrain_and_city: false,
            show_wireframe: true,
            min_enu_m: [-30.0, -30.0, -10.0],
            max_enu_m: [30.0, 30.0, 24.0],
            cut_plane_offset_m: 1.2,
        }
    }
}

impl SectionBoxConfig {
    /// Returns axis-ordered `(min_enu_m, max_enu_m)` with a guaranteed `>= 0.5 m` span per axis.
    pub fn normalized_bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [0.0_f32; 3];
        let mut hi = [0.0_f32; 3];
        for i in 0..3 {
            let a = self.min_enu_m[i].min(self.max_enu_m[i]);
            let mut b = self.min_enu_m[i].max(self.max_enu_m[i]);
            if b - a < 0.5 {
                b = a + 0.5;
            }
            lo[i] = a;
            hi[i] = b;
        }
        (lo, hi)
    }

    /// Fits the 3D section box around the active `BimProject` extents with `margin_m` padding.
    pub fn fit_to_bim_project(&mut self, project: &BimProject, margin_m: f32) {
        let margin = margin_m.max(1.0);
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        let mut push_xy_mm = |x_mm: f64, y_mm: f64| {
            let xm = (x_mm * 0.001) as f32;
            let ym = (y_mm * 0.001) as f32;
            min_x = min_x.min(xm);
            max_x = max_x.max(xm);
            min_y = min_y.min(ym);
            max_y = max_y.max(ym);
        };

        for c in &project.columns {
            push_xy_mm(c.pos.0, c.pos.1);
        }
        for w in &project.walls {
            push_xy_mm(w.start.0, w.start.1);
            push_xy_mm(w.end.0, w.end.1);
        }
        for r in &project.runs {
            push_xy_mm(r.start.0, r.start.1);
            push_xy_mm(r.end.0, r.end.1);
        }
        for f in &project.footings {
            push_xy_mm(f.pos.0, f.pos.1);
        }
        for s in &project.slabs {
            for p in &s.boundary {
                push_xy_mm(p.0, p.1);
            }
        }

        if !min_x.is_finite() || !min_y.is_finite() {
            self.min_enu_m = [-18.0, -18.0, -4.0];
            self.max_enu_m = [18.0, 18.0, 14.0];
            return;
        }

        let mut min_z = 0.0_f32;
        let mut max_z = 4.0_f32;
        for lvl in &project.levels {
            let zm = (lvl.elevation_mm * 0.001) as f32;
            min_z = min_z.min(zm);
            max_z = max_z.max(zm);
        }

        self.min_enu_m = [min_x - margin, min_y - margin, min_z - 3.0];
        self.max_enu_m = [max_x + margin, max_y + margin, (max_z + 2.0).max(min_z + 3.0)];
    }

    /// Configures a horizontal level cut plane just above the selected story elevation.
    pub fn apply_level_cut(&mut self, project: &BimProject, story_idx: usize) {
        self.fit_to_bim_project(project, 6.0);
        let mut lvls = project.levels.clone();
        lvls.sort_by(|a, b| a.elevation_mm.total_cmp(&b.elevation_mm));
        let elev_m = if lvls.is_empty() {
            0.0_f32
        } else {
            let idx = story_idx.min(lvls.len().saturating_sub(1));
            (lvls[idx].elevation_mm * 0.001) as f32
        };
        let cut_z = elev_m + self.cut_plane_offset_m.clamp(0.2, 4.0);
        self.min_enu_m[2] = self.min_enu_m[2].min(cut_z - 1.5);
        self.max_enu_m[2] = cut_z;
        self.enabled = true;
        self.level_cut_mode = true;
    }

    /// Returns the ENU center point in meters of a section-box face handle.
    pub fn face_center_enu(&self, face: SectionBoxFaceHandle) -> Option<[f32; 3]> {
        let (lo, hi) = self.normalized_bounds();
        let cx = 0.5 * (lo[0] + hi[0]);
        let cy = 0.5 * (lo[1] + hi[1]);
        let cz = 0.5 * (lo[2] + hi[2]);
        match face {
            SectionBoxFaceHandle::None => None,
            SectionBoxFaceHandle::MinX => Some([lo[0], cy, cz]),
            SectionBoxFaceHandle::MaxX => Some([hi[0], cy, cz]),
            SectionBoxFaceHandle::MinY => Some([cx, lo[1], cz]),
            SectionBoxFaceHandle::MaxY => Some([cx, hi[1], cz]),
            SectionBoxFaceHandle::MinZ => Some([cx, cy, lo[2]]),
            SectionBoxFaceHandle::MaxZ => Some([cx, cy, hi[2]]),
        }
    }

    /// Applies a snapped interactive 3D drag delta (along the face outward axis) relative to
    /// `start_min`/`start_max`, enforcing a minimum `>= 0.75 m` span per axis.
    pub fn apply_face_drag(
        &mut self,
        face: SectionBoxFaceHandle,
        start_min: [f32; 3],
        start_max: [f32; 3],
        delta_m: f32,
        snap_step_m: f32,
    ) {
        let Some(ax) = face.axis_index() else {
            return;
        };
        let step = snap_step_m.clamp(0.05, 2.0);
        let snapped_delta = (delta_m / step).round() * step;
        let min_span = 0.75_f32;
        self.min_enu_m = start_min;
        self.max_enu_m = start_max;
        if face.is_max() {
            let next_hi = (start_max[ax] + snapped_delta).max(start_min[ax] + min_span);
            self.max_enu_m[ax] = next_hi;
        } else {
            let next_lo = (start_min[ax] + snapped_delta).min(start_max[ax] - min_span);
            self.min_enu_m[ax] = next_lo;
        }
        if face != SectionBoxFaceHandle::MaxZ {
            self.level_cut_mode = false;
        }
    }

    /// Fits the section box cleanly to `project` and exits `level_cut_mode`.
    pub fn reset_to_default_fit(&mut self, project: &BimProject) {
        self.fit_to_bim_project(project, 2.5);
        self.enabled = true;
        self.level_cut_mode = false;
    }
}

/// Interactive 3D WebGPU measurement and annotation geometry mode (`Distance3D`, `ClearHeight`, `PolygonArea`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SpatialMeasureMode {
    #[default]
    Distance3D,
    ClearHeight,
    PolygonArea,
}

impl SpatialMeasureMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Distance3D => "3D Point-to-Point Distance",
            Self::ClearHeight => "3D Clear-Height & Elevation",
            Self::PolygonArea => "3D Polygon Area & Perimeter",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            Self::Distance3D => "3D Dist",
            Self::ClearHeight => "Clear H",
            Self::PolygonArea => "Area 3D",
        }
    }

    pub fn cycle_next(self) -> Self {
        match self {
            Self::Distance3D => Self::ClearHeight,
            Self::ClearHeight => Self::PolygonArea,
            Self::PolygonArea => Self::Distance3D,
        }
    }

    pub fn parse(arg: &str) -> Option<Self> {
        match arg.trim().to_ascii_lowercase().as_str() {
            "dist" | "distance" | "3d" => Some(Self::Distance3D),
            "height" | "clear-height" | "clearheight" | "elev" | "elevation" | "z" => {
                Some(Self::ClearHeight)
            }
            "area" | "poly" | "polygon" => Some(Self::PolygonArea),
            _ => None,
        }
    }
}

/// Pinned 3D measurement annotation rendered in WebGPU ENU space (`material_kind = 42.0`) and screen-space callouts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialMeasurementAnnotation {
    pub id: u64,
    pub mode: SpatialMeasureMode,
    pub points_enu_m: Vec<[f32; 3]>,
    pub label: String,
    pub note: String,
}

impl SpatialMeasurementAnnotation {
    pub fn distance_3d_m(&self) -> f32 {
        self.points_enu_m
            .windows(2)
            .map(|w| {
                let dx = w[1][0] - w[0][0];
                let dy = w[1][1] - w[0][1];
                let dz = w[1][2] - w[0][2];
                (dx * dx + dy * dy + dz * dz).sqrt()
            })
            .sum()
    }

    pub fn horizontal_distance_m(&self) -> f32 {
        self.points_enu_m
            .windows(2)
            .map(|w| {
                let dx = w[1][0] - w[0][0];
                let dy = w[1][1] - w[0][1];
                (dx * dx + dy * dy).sqrt()
            })
            .sum()
    }

    pub fn delta_z_m(&self) -> f32 {
        if self.points_enu_m.len() >= 2 {
            let a = self.points_enu_m[0];
            let b = self.points_enu_m[self.points_enu_m.len() - 1];
            b[2] - a[2]
        } else if let Some(p) = self.points_enu_m.first() {
            p[2]
        } else {
            0.0
        }
    }

    pub fn slope_deg(&self) -> f32 {
        let dxy = self.horizontal_distance_m();
        let dz = self.delta_z_m().abs();
        if dxy < 1e-5 && dz < 1e-5 {
            0.0
        } else {
            dz.atan2(dxy).to_degrees()
        }
    }

    /// Computes true 3D planar polygon area (`m²`) via Newell normal magnitude across `points_enu_m`.
    pub fn polygon_area_m2(&self) -> f32 {
        let n = self.points_enu_m.len();
        if n < 3 {
            return 0.0;
        }
        let mut nx = 0.0_f64;
        let mut ny = 0.0_f64;
        let mut nz = 0.0_f64;
        for i in 0..n {
            let p0 = self.points_enu_m[i];
            let p1 = self.points_enu_m[(i + 1) % n];
            let (x0, y0, z0) = (p0[0] as f64, p0[1] as f64, p0[2] as f64);
            let (x1, y1, z1) = (p1[0] as f64, p1[1] as f64, p1[2] as f64);
            nx += (y0 - y1) * (z0 + z1);
            ny += (z0 - z1) * (x0 + x1);
            nz += (x0 - x1) * (y0 + y1);
        }
        (0.5 * (nx * nx + ny * ny + nz * nz).sqrt()) as f32
    }

    pub fn polygon_perimeter_m(&self) -> f32 {
        let n = self.points_enu_m.len();
        if n < 3 {
            return self.distance_3d_m();
        }
        let mut sum = self.distance_3d_m();
        let a = self.points_enu_m[n - 1];
        let b = self.points_enu_m[0];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let dz = b[2] - a[2];
        sum += (dx * dx + dy * dy + dz * dz).sqrt();
        sum
    }

    pub fn anchor_enu_m(&self) -> [f32; 3] {
        let n = self.points_enu_m.len();
        if n == 0 {
            return [0.0; 3];
        }
        match self.mode {
            SpatialMeasureMode::PolygonArea => {
                let mut sx = 0.0_f32;
                let mut sy = 0.0_f32;
                let mut sz = 0.0_f32;
                for p in &self.points_enu_m {
                    sx += p[0];
                    sy += p[1];
                    sz += p[2];
                }
                let inv = 1.0 / (n as f32);
                [sx * inv, sy * inv, sz * inv]
            }
            SpatialMeasureMode::ClearHeight => {
                if n >= 2 {
                    let a = self.points_enu_m[0];
                    let b = self.points_enu_m[n - 1];
                    [a[0], a[1], 0.5 * (a[2] + b[2])]
                } else {
                    self.points_enu_m[0]
                }
            }
            SpatialMeasureMode::Distance3D => {
                if n >= 2 {
                    let a = self.points_enu_m[n - 2];
                    let b = self.points_enu_m[n - 1];
                    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])]
                } else {
                    self.points_enu_m[0]
                }
            }
        }
    }

    pub fn format_summary(&self) -> String {
        let body = match self.mode {
            SpatialMeasureMode::Distance3D => {
                let d3 = self.distance_3d_m();
                let dxy = self.horizontal_distance_m();
                let dz = self.delta_z_m();
                let deg = self.slope_deg();
                format!("{d3:.2} m (ΔXY {dxy:.2} • ΔZ {dz:+.2} • {deg:.1}°)")
            }
            SpatialMeasureMode::ClearHeight => {
                let z0 = self.points_enu_m.first().map(|p| p[2]).unwrap_or(0.0);
                let z1 = self.points_enu_m.last().map(|p| p[2]).unwrap_or(0.0);
                let h = (z1 - z0).abs();
                format!("Clear H {h:.2} m (Z {z0:.2} -> {z1:.2} m)")
            }
            SpatialMeasureMode::PolygonArea => {
                let area = self.polygon_area_m2();
                let perim = self.polygon_perimeter_m();
                format!("Area {area:.1} m² • Perim {perim:.1} m")
            }
        };
        if self.note.trim().is_empty() {
            body
        } else {
            format!("{}: {body}", self.note.trim())
        }
    }
}

/// Persistent saved 3D camera viewpoint bookmark synchronized with sun-angle, PBR glazing & section state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedCameraPreset {
    pub id: usize,
    pub name: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub zoom_level: f32,
    pub tilt_deg: f32,
    pub heading_deg: f32,
    pub sun_manual_override: bool,
    pub sun_azimuth_deg: f32,
    pub sun_altitude_deg: f32,
    pub sun_time_of_day: f32,
    pub glazing_reflectivity: f32,
    pub sky_dome_intensity: f32,
    pub section_box_enabled: bool,
}

/// Interactive 3D measurement & annotation state synchronized with WebGPU & BIM vertex snapping.
#[derive(Debug, Clone)]
pub struct SpatialMeasure3DState {
    pub active: bool,
    pub mode: SpatialMeasureMode,
    pub show_annotations: bool,
    pub snap_to_bim_vertices: bool,
    pub pending_points_enu_m: Vec<[f32; 3]>,
    pub hover_point_enu_m: Option<[f32; 3]>,
    pub hover_snap_label: Option<String>,
    pub pinned: Vec<SpatialMeasurementAnnotation>,
    pub next_id: u64,
}

impl Default for SpatialMeasure3DState {
    fn default() -> Self {
        Self {
            active: false,
            mode: SpatialMeasureMode::Distance3D,
            show_annotations: true,
            snap_to_bim_vertices: true,
            pending_points_enu_m: Vec::new(),
            hover_point_enu_m: None,
            hover_snap_label: None,
            pinned: Vec::new(),
            next_id: 1,
        }
    }
}

impl SpatialMeasure3DState {
    pub fn push_point(&mut self, pt_enu_m: [f32; 3]) -> Option<u64> {
        match self.mode {
            SpatialMeasureMode::Distance3D | SpatialMeasureMode::ClearHeight => {
                self.pending_points_enu_m.push(pt_enu_m);
                if self.pending_points_enu_m.len() >= 2 {
                    let pts = std::mem::take(&mut self.pending_points_enu_m);
                    return self.add_pinned_annotation(self.mode, pts, String::new());
                }
                None
            }
            SpatialMeasureMode::PolygonArea => {
                if self.pending_points_enu_m.len() >= 3 {
                    let first = self.pending_points_enu_m[0];
                    let dx = pt_enu_m[0] - first[0];
                    let dy = pt_enu_m[1] - first[1];
                    let dz = pt_enu_m[2] - first[2];
                    if (dx * dx + dy * dy + dz * dz).sqrt() < 0.45 {
                        return self.finish_pending_polygon("");
                    }
                }
                self.pending_points_enu_m.push(pt_enu_m);
                None
            }
        }
    }

    pub fn finish_pending_polygon(&mut self, note: &str) -> Option<u64> {
        let min_pts = match self.mode {
            SpatialMeasureMode::PolygonArea => 3,
            SpatialMeasureMode::Distance3D | SpatialMeasureMode::ClearHeight => 2,
        };
        if self.pending_points_enu_m.len() < min_pts {
            return None;
        }
        let pts = std::mem::take(&mut self.pending_points_enu_m);
        self.add_pinned_annotation(self.mode, pts, note.trim().to_string())
    }

    pub fn add_pinned_annotation(
        &mut self,
        mode: SpatialMeasureMode,
        points: Vec<[f32; 3]>,
        note: String,
    ) -> Option<u64> {
        let min_pts = match mode {
            SpatialMeasureMode::PolygonArea => 3,
            SpatialMeasureMode::Distance3D | SpatialMeasureMode::ClearHeight => 2,
        };
        if points.len() < min_pts {
            return None;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut ann = SpatialMeasurementAnnotation {
            id,
            mode,
            points_enu_m: points,
            label: String::new(),
            note: note.trim().to_string(),
        };
        ann.label = ann.format_summary();
        self.pinned.push(ann);
        self.show_annotations = true;
        Some(id)
    }

    pub fn set_latest_note(&mut self, note: &str) -> bool {
        let Some(last) = self.pinned.last_mut() else {
            return false;
        };
        last.note = note.trim().to_string();
        last.label = last.format_summary();
        true
    }

    pub fn undo_last_point_or_pin(&mut self) -> bool {
        if self.pending_points_enu_m.pop().is_some() {
            return true;
        }
        self.pinned.pop().is_some()
    }

    pub fn clear_pending(&mut self) {
        self.pending_points_enu_m.clear();
        self.hover_point_enu_m = None;
        self.hover_snap_label = None;
    }

    pub fn clear_all(&mut self) {
        self.clear_pending();
        self.pinned.clear();
    }

    pub fn content_hash(&self) -> u64 {
        let mut h: u64 = 0x4242_9E37_79B9_7F4A;
        let mix = |acc: &mut u64, v: u64| {
            *acc = acc.wrapping_mul(131).wrapping_add(v ^ 0x517c_c1b7_2722_0a95);
        };
        let mix_pt = |acc: &mut u64, p: [f32; 3]| {
            for c in p {
                mix(acc, (c * 1000.0).round() as i64 as u64);
            }
        };
        mix(&mut h, u64::from(self.show_annotations));
        mix(&mut h, u64::from(self.active));
        mix(&mut h, self.mode as u64 + 1);
        mix(&mut h, self.pinned.len() as u64);
        if self.show_annotations {
            for ann in &self.pinned {
                mix(&mut h, ann.id);
                mix(&mut h, ann.mode as u64 + 1);
                mix(&mut h, ann.points_enu_m.len() as u64);
                for &pt in &ann.points_enu_m {
                    mix_pt(&mut h, pt);
                }
            }
        }
        if self.active {
            mix(&mut h, self.pending_points_enu_m.len() as u64);
            for &pt in &self.pending_points_enu_m {
                mix_pt(&mut h, pt);
            }
            if let Some(hp) = self.hover_point_enu_m {
                mix(&mut h, 1);
                mix_pt(&mut h, hp);
            }
        }
        h.max(1)
    }
}

fn default_globe_true() -> bool {
    true
}

#[derive(Serialize)]
struct UnifiedArchivePayloadRef<'a> {
    project_name: &'a str,
    bim_project: &'a BimProject,
    members: &'a [StructuralMember],
    parametric_variables: &'a [ParametricVariable],
    canvas_entities: &'a [CanvasEntity],
    workspace_settings: &'a WorkspaceCanvasSettings,
}

impl UnifiedWorkspaceArchive {
    /// Serializes the synchronized workspace into a single SHA-256 sealed JSON document.
    pub fn to_pretty_json(&self) -> Result<String, String> {
        let payload = UnifiedArchivePayloadRef {
            project_name: &self.project_name,
            bim_project: &self.bim_project,
            members: &self.members,
            parametric_variables: &self.parametric_variables,
            canvas_entities: &self.canvas_entities,
            workspace_settings: &self.workspace_settings,
        };
        let canonical = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        let seal = Sha256Hasher::digest_hex(canonical.as_bytes());
        let mut sealed = self.clone();
        sealed.sha256_seal = seal;
        serde_json::to_string_pretty(&sealed).map_err(|e| e.to_string())
    }

    /// Parses and cryptographically verifies a single-file `.eigen.json` workspace archive.
    pub fn from_verified_json(json_str: &str) -> Result<Self, String> {
        let archive: Self = serde_json::from_str(json_str).map_err(|e| e.to_string())?;
        let payload = UnifiedArchivePayloadRef {
            project_name: &archive.project_name,
            bim_project: &archive.bim_project,
            members: &archive.members,
            parametric_variables: &archive.parametric_variables,
            canvas_entities: &archive.canvas_entities,
            workspace_settings: &archive.workspace_settings,
        };
        let canonical = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        let computed = Sha256Hasher::digest_hex(canonical.as_bytes());
        if computed != archive.sha256_seal {
            return Err(
                "SHA-256 integrity seal mismatch: unified workspace file was modified or corrupted."
                    .to_string(),
            );
        }
        Ok(archive)
    }
}

/// Optional split export payload when the user explicitly requests per-module separation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct ModuleLayerSplitExport {
    pub(super) format_version: String,
    pub(super) pillar_badge: String,
    pub(super) pillar_name: String,
    pub(super) entities: Vec<CanvasEntity>,
}

pub(super) const PALETTE_SWATCHES: [(&str, [u8; 3]); 6] = [
    ("Cyan", [56, 189, 248]),
    ("Blue", [59, 130, 246]),
    ("Green", [16, 185, 129]),
    ("Amber", [245, 158, 11]),
    ("Red", [239, 68, 68]),
    ("Slate", [226, 232, 240]),
];

/// Cross-module CAD keyboard shortcut snapshot polled only when no text input has focus.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CadShortcutFeedback {
    pub toggle_freeze: bool,
    pub escape: bool,
    pub delete_selected: bool,
    pub undo: bool,
    pub redo: bool,
    pub toggle_ortho: bool,
    pub toggle_snap: bool,
    pub toggle_osnap: bool,
    pub fit_model: bool,
    pub letter_key: Option<char>,
}

/// Phase 55–56: Direct 3D BIM placement tools inside the unified Earth 3D canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EarthBimTool {
    #[default]
    None,
    Column,
    Beam,
    Wall,
    Footing,
    Slab,
    Door,
    Window,
    Road,
    Bridge,
    Zone,
}

/// Phase 55–74: Structural visualization overlay rendered directly over 3D BIM buildings on Earth 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EarthBimLens {
    #[default]
    Clean,
    DcrHeatmap,
    EigenGateRedundancy,
    MomentStress,
    DeformedShape,
    ModalVibration,
    TimeHistoryReplay,
    ShmDigitalTwin,
    Erection4D,
}

/// Synchronized BIM authoring & visualization parameters for direct Earth 3D modeling.
#[derive(Debug, Clone)]
pub struct EarthBimAuthorConfig {
    pub active_tool: EarthBimTool,
    pub active_lens: EarthBimLens,
    pub base_level_id: usize,
    pub top_level_id: usize,
    pub isolate_active_story: bool,
    pub section_cut_active: bool,
    pub section_cut_elev_m: f64,
    pub col_width_mm: f64,
    pub col_depth_mm: f64,
    pub beam_width_mm: f64,
    pub beam_depth_mm: f64,
    pub wall_thickness_mm: f64,
    pub footing_size_mm: f64,
    pub erection_day_limit: usize,
    pub deform_scale: f64,
    pub active_modal_mode: usize,
    pub modal_anim_playing: bool,
    pub pending_start_mm: Option<[f64; 2]>,
    pub pending_road_control_mm: Option<[f64; 2]>,
    pub road_elevation_offset_m: f64,
    pub hover_snap_mm: Option<[f64; 2]>,
}

impl Default for EarthBimAuthorConfig {
    fn default() -> Self {
        Self {
            active_tool: EarthBimTool::None,
            active_lens: EarthBimLens::Clean,
            base_level_id: 1,
            top_level_id: 2,
            isolate_active_story: false,
            section_cut_active: false,
            section_cut_elev_m: 6.0,
            col_width_mm: 400.0,
            col_depth_mm: 400.0,
            beam_width_mm: 300.0,
            beam_depth_mm: 600.0,
            wall_thickness_mm: 200.0,
            footing_size_mm: 1800.0,
            erection_day_limit: 999,
            deform_scale: 30.0,
            active_modal_mode: 0,
            modal_anim_playing: true,
            pending_start_mm: None,
            pending_road_control_mm: None,
            road_elevation_offset_m: 0.0,
            hover_snap_mm: None,
        }
    }
}

/// Active interactive single-member (`N-1`) disruption simulation overlay state on Earth 3D.
#[derive(Debug, Clone)]
pub struct EarthN1OverlayState {
    pub removed_kind: crate::core::BimElementKind,
    pub removed_bim_id: usize,
    pub removed_fem_id: usize,
    pub removed_name: String,
    pub report: crate::core::eigengate::N1SimulationReport,
}

/// Phase 63: O(1) cached BIM-to-FEM lookup tables, true 6-DOF displacements, dynamic eigenmodes,
/// and interactive `N-1` disruption state keyed by `BimProject::content_revision_hash`.
/// Eliminates per-frame `to_structural_model_with_map()` rebuilds on Earth 3D.
#[derive(Debug, Clone, Default)]
pub struct EarthStructuralRenderCache {
    pub bim_revision_hash: u64,
    pub bim_to_fem: std::collections::HashMap<(crate::core::BimElementKind, usize), usize>,
    pub fem_to_bim: std::collections::HashMap<usize, (crate::core::BimElementKind, usize)>,
    pub fem_to_member_idx: std::collections::HashMap<usize, usize>,
    pub node_coords_m: Vec<[f64; 3]>,
    pub static_nodal_disp_m: Vec<[f64; 3]>,
    pub max_disp_mm: f64,
    pub max_story_drift_ratio: f64,
    pub governing_combo: String,
    pub load_case_label: String,
    pub seismic_base_shear_kn: f64,
    pub wind_base_shear_kn: f64,
    pub total_gravity_kn: f64,
    pub modal_modes: Vec<crate::core::modal::ModeShape>,
    pub cached_fem_model: Option<crate::core::StructuralModel>,
    pub cached_baseline_analysis: Option<crate::core::AnalysisResult>,
    pub n1_simulation: Option<EarthN1OverlayState>,
}

impl EarthStructuralRenderCache {
    pub fn clear(&mut self) {
        self.bim_revision_hash = 0;
        self.bim_to_fem.clear();
        self.fem_to_bim.clear();
        self.fem_to_member_idx.clear();
        self.node_coords_m.clear();
        self.static_nodal_disp_m.clear();
        self.max_disp_mm = 0.0;
        self.max_story_drift_ratio = 0.0;
        self.governing_combo.clear();
        self.load_case_label.clear();
        self.seismic_base_shear_kn = 0.0;
        self.wind_base_shear_kn = 0.0;
        self.total_gravity_kn = 0.0;
        self.modal_modes.clear();
        self.cached_fem_model = None;
        self.cached_baseline_analysis = None;
        self.n1_simulation = None;
    }

    #[inline]
    pub fn fem_id(&self, kind: crate::core::BimElementKind, bim_id: usize) -> Option<usize> {
        self.bim_to_fem.get(&(kind, bim_id)).copied()
    }

    #[inline]
    pub fn bim_ref(&self, fem_id: usize) -> Option<(crate::core::BimElementKind, usize)> {
        self.fem_to_bim.get(&fem_id).copied()
    }

    #[inline]
    pub fn member_for_bim<'a>(
        &self,
        kind: crate::core::BimElementKind,
        bim_id: usize,
        members: &'a [StructuralMember],
    ) -> Option<&'a StructuralMember> {
        let fid = self.fem_id(kind, bim_id)?;
        let idx = *self.fem_to_member_idx.get(&fid)?;
        members.get(idx).filter(|m| m.id == fid)
    }

    /// Returns whether a given physical BIM element is currently virtually removed in an active `N-1` test.
    #[inline]
    pub fn is_n1_removed(&self, kind: crate::core::BimElementKind, bim_id: usize) -> bool {
        self.n1_simulation
            .as_ref()
            .is_some_and(|s| s.removed_kind == kind && s.removed_bim_id == bim_id)
    }

    /// Samples visual 3D displacement `([dx_mm, dy_mm, dz_elev_m], norm_mag_0_1)` at a BIM point
    /// `(x_mm, y_mm, elev_m)` for `DeformedShape`, `ModalVibration`, or active `N-1` disruption.
    #[allow(clippy::too_many_arguments)]
    pub fn sample_displacement_at_mm(
        &self,
        x_mm: f64,
        y_mm: f64,
        elev_m: f64,
        lens: EarthBimLens,
        deform_scale: f64,
        mode_idx: usize,
        anim_time_s: f64,
        anim_playing: bool,
    ) -> ([f64; 3], f64) {
        if self.node_coords_m.is_empty() || elev_m.abs() < 0.06 {
            return ([0.0, 0.0, 0.0], 0.0);
        }
        let n1_active = self.n1_simulation.is_some();
        let use_modal = lens == EarthBimLens::ModalVibration && !self.modal_modes.is_empty();
        let use_deformed = lens == EarthBimLens::DeformedShape || n1_active;
        if !use_modal && !use_deformed {
            return ([0.0, 0.0, 0.0], 0.0);
        }

        // FEM coordinate convention: (x = BIM x_m, y = BIM elev_m, z = BIM y_m)
        let qx = x_mm * 1e-3;
        let qy = elev_m;
        let qz = y_mm * 1e-3;

        // Locate closest FEM node (prefer same story elevation band)
        let mut best_idx = 0usize;
        let mut best_d2 = f64::INFINITY;
        for (idx, nc) in self.node_coords_m.iter().enumerate() {
            let dy_band = (nc[1] - qy).abs();
            let d2 = (nc[0] - qx).powi(2) + (dy_band * 3.0).powi(2) + (nc[2] - qz).powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best_idx = idx;
            }
        }
        // Only apply deformation if node is within reasonable building proximity
        if best_d2 > 225.0 {
            return ([0.0, 0.0, 0.0], 0.0);
        }

        let max_visual_m = 2.4;
        if use_modal {
            let m_slot = mode_idx.min(self.modal_modes.len().saturating_sub(1));
            let mode = &self.modal_modes[m_slot];
            let raw = mode
                .nodal_deformations
                .get(best_idx)
                .copied()
                .unwrap_or([0.0, 0.0, 0.0]);
            // Readable visual oscillation frequency mapped gently from natural frequency
            let vis_hz = (0.55 + (mode.frequency_hz.clamp(0.2, 8.0) / 8.0) * 1.15).clamp(0.55, 1.70);
            let phase = if anim_playing {
                (anim_time_s * 2.0 * std::f64::consts::PI * vis_hz).sin()
            } else {
                1.0
            };
            let amp_m = (0.18 + 0.011 * deform_scale).clamp(0.15, 1.85) * phase;
            let dx_m = (raw[0] * amp_m).clamp(-max_visual_m, max_visual_m);
            let dy_elev_m = (raw[1] * amp_m).clamp(-max_visual_m, max_visual_m);
            let dz_m = (raw[2] * amp_m).clamp(-max_visual_m, max_visual_m);
            let norm_mag = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2])
                .sqrt()
                .clamp(0.0, 1.0);
            return ([dx_m * 1000.0, dz_m * 1000.0, dy_elev_m], norm_mag);
        }

        // Static 6-DOF Deformed Shape (or post-disruption N-1 deflected shape)
        let (disp_slice, peak_mm) = if let Some(ref n1) = self.n1_simulation {
            (&n1.report.post_nodal_displacements, n1.report.post_max_disp_mm.max(1.0))
        } else {
            (&self.static_nodal_disp_m, self.max_disp_mm.max(1.0))
        };
        let raw = disp_slice.get(best_idx).copied().unwrap_or([0.0, 0.0, 0.0]);
        let eff_scale = if lens == EarthBimLens::DeformedShape {
            deform_scale.clamp(1.0, 150.0)
        } else {
            // Subtle readable deflection overlay when N-1 is active on DCR/EigenGate/Clean lenses
            (deform_scale * 0.45).clamp(4.0, 45.0)
        };
        let dx_m = (raw[0] * eff_scale).clamp(-max_visual_m, max_visual_m);
        let dy_elev_m = (raw[1] * eff_scale).clamp(-max_visual_m, max_visual_m);
        let dz_m = (raw[2] * eff_scale).clamp(-max_visual_m, max_visual_m);
        let mag_mm = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt() * 1000.0;
        let norm_mag = (mag_mm / peak_mm).clamp(0.0, 1.0);
        ([dx_m * 1000.0, dz_m * 1000.0, dy_elev_m], norm_mag)
    }
}
