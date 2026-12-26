//! Types, slash command catalog, Gemini directive parser, and action flags for Spatial Workspace.

use super::SpatialWorkspaceState;
use crate::core::BimProject;
use crate::icons::AppIcon;
use crate::models::NavigationPillar;
use crate::views::build::Ground3DAuthorTool;
use crate::views::universal_canvas::UniversalCanvasTool;
use crate::views::{BuildView, UniversalCanvasState};

/// Active spatial viewport projection rendered across the full screen (100% Unified Earth 3D Canvas).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpatialCanvasMode {
    #[default]
    EarthGlobe,
}

impl SpatialCanvasMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::EarthGlobe => "Earth 3D",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::EarthGlobe => AppIcon::Globe,
        }
    }
}

/// Interactive camera & inspection viewport view modes exposed in the View Modes switcher beside Redo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewportViewMode {
    #[default]
    Isometric3D,
    TopPlan,
    FrontElevation,
    RightElevation,
    BackElevation,
    LeftElevation,
    PerspectiveOrbit,
    EarthGlobe,
    ConcreteXRay,
    SectionCutView,
}

impl ViewportViewMode {
    pub const CAMERA_PRESETS: &'static [Self] = &[
        Self::Isometric3D,
        Self::TopPlan,
        Self::FrontElevation,
        Self::RightElevation,
        Self::BackElevation,
        Self::LeftElevation,
        Self::PerspectiveOrbit,
        Self::EarthGlobe,
    ];

    pub const INSPECTION_MODES: &'static [Self] = &[
        Self::ConcreteXRay,
        Self::SectionCutView,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Isometric3D => "3D Isometric",
            Self::TopPlan => "Top Plan",
            Self::FrontElevation => "Front (S)",
            Self::RightElevation => "Right (E)",
            Self::BackElevation => "Rear (N)",
            Self::LeftElevation => "Left (W)",
            Self::PerspectiveOrbit => "Street Orbit",
            Self::EarthGlobe => "Earth Globe",
            Self::ConcreteXRay => "Concrete X-Ray",
            Self::SectionCutView => "Section Box",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::Isometric3D => AppIcon::Cube3D,
            Self::TopPlan => AppIcon::MapPin,
            Self::FrontElevation
            | Self::RightElevation
            | Self::BackElevation
            | Self::LeftElevation => AppIcon::Building,
            Self::PerspectiveOrbit => AppIcon::Compass,
            Self::EarthGlobe => AppIcon::Globe,
            Self::ConcreteXRay => AppIcon::Layers,
            Self::SectionCutView => AppIcon::SlidersPanel,
        }
    }

    pub fn preset_key(self) -> &'static str {
        match self {
            Self::Isometric3D | Self::ConcreteXRay | Self::SectionCutView => "iso",
            Self::TopPlan => "top",
            Self::FrontElevation => "front",
            Self::RightElevation => "right",
            Self::BackElevation => "back",
            Self::LeftElevation => "left",
            Self::PerspectiveOrbit => "street",
            Self::EarthGlobe => "globe",
        }
    }
}

/// On-canvas structural & lifecycle visualization lens invoked via `/lens ...`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpatialLens {
    #[default]
    Clean,
    DcrHeatmap,
    EigenGateRedundancy,
    AxialForce,
    ShearForce,
    BendingMoment,
    DeformedShape,
    ModalVibration,
    TimeHistoryReplay,
    ShmDigitalTwin,
    Erection4D,
}

impl SpatialLens {
    pub fn label(self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::DcrHeatmap => "DCR Utilization",
            Self::EigenGateRedundancy => "EigenGate Redundancy",
            Self::AxialForce => "Axial NFD",
            Self::ShearForce => "Shear SFD",
            Self::BendingMoment => "Moment BMD",
            Self::DeformedShape => "Deformed 6-DOF",
            Self::ModalVibration => "Modal Eigenmode",
            Self::TimeHistoryReplay => "EQ Time-History",
            Self::ShmDigitalTwin => "SHM Digital Twin",
            Self::Erection4D => "4D Erection",
        }
    }
}

/// Tabs inside the context-sensitive Smart Element Pop-Up Inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmartPopupTab {
    #[default]
    Properties,
    Calculations,
    Lifecycle5D6D,
    AskAi,
}

impl SmartPopupTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Properties => "Props",
            Self::Calculations => "Calc",
            Self::Lifecycle5D6D => "5D/6D",
            Self::AskAi => "Ask AI",
        }
    }
}

/// Outcome returned by the shared Layer 2..5 Ribbon Deck Row A header (`[< Back] | Icon Title ... [× Done] [⚙] [↓]`).
#[derive(Debug, Clone, Copy, Default)]
pub struct RibbonHeaderOutcome {
    pub back_clicked: bool,
    pub done_clicked: bool,
    pub settings_clicked: bool,
    pub minimize_clicked: bool,
}

/// BIM & CAD element category inside the multi-layer Project Browser Ribbon Deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BimBrowserCategory {
    Columns,
    Beams,
    Walls,
    Slabs,
    Footings,
    CadShapes,
}

impl BimBrowserCategory {
    pub const ALL: [Self; 6] = [
        Self::Columns,
        Self::Beams,
        Self::Walls,
        Self::Slabs,
        Self::Footings,
        Self::CadShapes,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Columns => "Columns",
            Self::Beams => "Beams",
            Self::Walls => "Walls",
            Self::Slabs => "Slabs",
            Self::Footings => "Footings",
            Self::CadShapes => "2D CAD",
        }
    }

    pub fn icon(&self) -> AppIcon {
        match self {
            Self::Columns => AppIcon::Column,
            Self::Beams => AppIcon::Beam,
            Self::Walls => AppIcon::Wall,
            Self::Slabs => AppIcon::Slab,
            Self::Footings => AppIcon::Target,
            Self::CadShapes => AppIcon::Pencil,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for the Unified Project Browser (`Layer 2 -> Layer 5`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ProjectBrowserRibbonLayer {
    #[default]
    Root,
    LevelsAndViews,
    BimElementsRoot,
    BimCategory(BimBrowserCategory),
    CityAndCad,
    DossierSheets,
    VisibilityGraphicsRoot,
    VgBim,
    VgOverlays,
    VgCadLayers,
    VgCadLayerDetail(String),
    IfcxStackRoot,
    IfcxLayerStack,
    IfcxLayerDetail(String),
    IfcxVariants,
    IfcxSweep,
    IfcxQuery,
    Vault,
}

impl ProjectBrowserRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::LevelsAndViews
            | Self::BimElementsRoot
            | Self::CityAndCad
            | Self::DossierSheets
            | Self::VisibilityGraphicsRoot
            | Self::IfcxStackRoot
            | Self::Vault => Some(Self::Root),
            Self::BimCategory(_) => Some(Self::BimElementsRoot),
            Self::VgBim | Self::VgOverlays | Self::VgCadLayers => Some(Self::VisibilityGraphicsRoot),
            Self::VgCadLayerDetail(_) => Some(Self::VgCadLayers),
            Self::IfcxLayerStack
            | Self::IfcxVariants
            | Self::IfcxSweep
            | Self::IfcxQuery => Some(Self::IfcxStackRoot),
            Self::IfcxLayerDetail(_) => Some(Self::IfcxLayerStack),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Project Browser".to_string(),
            Self::LevelsAndViews => "Project Browser · Levels & Views".to_string(),
            Self::BimElementsRoot => "Project Browser · BIM Elements".to_string(),
            Self::BimCategory(cat) => format!("Project Browser · BIM Elements · {}", cat.label()),
            Self::CityAndCad => "Project Browser · City & CAD".to_string(),
            Self::DossierSheets => "Project Browser · Dossier Sheets".to_string(),
            Self::VisibilityGraphicsRoot => "Project Browser · Layers / VG".to_string(),
            Self::VgBim => "Project Browser · Layers / VG · BIM Categories".to_string(),
            Self::VgOverlays => "Project Browser · Layers / VG · 3D Overlays".to_string(),
            Self::VgCadLayers => "Project Browser · Layers / VG · 2D CAD Layers".to_string(),
            Self::VgCadLayerDetail(name) => format!("Project Browser · Layers / VG · CAD · {name}"),
            Self::IfcxStackRoot => "Project Browser · IFCX Stack".to_string(),
            Self::IfcxLayerStack => "Project Browser · IFCX Stack · Layer Stack".to_string(),
            Self::IfcxLayerDetail(id) => format!("Project Browser · IFCX Stack · Layer · {id}"),
            Self::IfcxVariants => "Project Browser · IFCX Stack · Variant Sets".to_string(),
            Self::IfcxSweep => "Project Browser · IFCX Stack · Sweep".to_string(),
            Self::IfcxQuery => "Project Browser · IFCX Stack · IFCXQL".to_string(),
            Self::Vault => "Project Browser · Vault".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root | Self::VisibilityGraphicsRoot | Self::IfcxStackRoot => AppIcon::Layers,
            Self::LevelsAndViews => AppIcon::Cube3D,
            Self::BimElementsRoot => AppIcon::Building,
            Self::BimCategory(cat) => cat.icon(),
            Self::CityAndCad => AppIcon::Compass,
            Self::DossierSheets => AppIcon::Printer,
            Self::VgBim => AppIcon::Column,
            Self::VgOverlays => AppIcon::Sun,
            Self::VgCadLayers | Self::VgCadLayerDetail(_) => AppIcon::Pencil,
            Self::IfcxLayerStack | Self::IfcxLayerDetail(_) => AppIcon::Layers,
            Self::IfcxVariants => AppIcon::Bolt,
            Self::IfcxSweep => AppIcon::SlidersPanel,
            Self::IfcxQuery => AppIcon::Search,
            Self::Vault => AppIcon::Folder,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Live Properties & Smart Element Inspector (`Layer 2 -> Layer 4`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum PropertiesRibbonLayer {
    #[default]
    Root,
    VisualLens,
    SectionAndView,
    ActiveStory,
    SiteOrigin,
    ElementGeometry,
    ElementCalculations,
    ElementLifecycle,
    ElementAskAi,
}

impl PropertiesRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::VisualLens
            | Self::SectionAndView
            | Self::ActiveStory
            | Self::SiteOrigin
            | Self::ElementGeometry
            | Self::ElementCalculations
            | Self::ElementLifecycle
            | Self::ElementAskAi => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self, target_title: Option<&str>) -> String {
        let base = match target_title {
            Some(t) if !t.trim().is_empty() => format!("Properties · {t}"),
            _ => "Properties · Project".to_string(),
        };
        match self {
            Self::Root => base,
            Self::VisualLens => format!("{base} · Visual Lens"),
            Self::SectionAndView => format!("{base} · Section & View"),
            Self::ActiveStory => format!("{base} · Active Story"),
            Self::SiteOrigin => format!("{base} · Site WGS-84"),
            Self::ElementGeometry => format!("{base} · Geometry"),
            Self::ElementCalculations => format!("{base} · Calculations"),
            Self::ElementLifecycle => format!("{base} · 5D Cost & 6D LCA"),
            Self::ElementAskAi => format!("{base} · Ask AI"),
        }
    }

    pub fn header_icon(&self, target_icon: Option<AppIcon>) -> AppIcon {
        match self {
            Self::Root => target_icon.unwrap_or(AppIcon::SlidersPanel),
            Self::VisualLens => AppIcon::Cube3D,
            Self::SectionAndView => AppIcon::SectionCut,
            Self::ActiveStory => AppIcon::Building,
            Self::SiteOrigin => AppIcon::Globe,
            Self::ElementGeometry => target_icon.unwrap_or(AppIcon::RulerSquare),
            Self::ElementCalculations => AppIcon::ChartLine,
            Self::ElementLifecycle => AppIcon::Coins,
            Self::ElementAskAi => AppIcon::Sparkles,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for the Engineering Vault Deck (`Layer 2 -> Layer 4`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum VaultRibbonLayer {
    #[default]
    Root,
    Files,
    PathConfig,
    CreateNew,
}

impl VaultRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::Files | Self::PathConfig => Some(Self::Root),
            Self::CreateNew => Some(Self::PathConfig),
        }
    }

    pub fn breadcrumb_title(&self, vault_name: &str) -> String {
        let root = if vault_name.trim().is_empty() {
            "Engineering Vault".to_string()
        } else {
            format!("Vault · {}", vault_name.trim())
        };
        match self {
            Self::Root => root,
            Self::Files => format!("{root} · Vault Files"),
            Self::PathConfig => format!("{root} · Mount Path"),
            Self::CreateNew => format!("{root} · Mount Path · Create New"),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Folder,
            Self::Files => AppIcon::Document,
            Self::PathConfig => AppIcon::SlidersPanel,
            Self::CreateNew => AppIcon::Database,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Gemini API Key Setup (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ApiKeyRibbonLayer {
    #[default]
    Root,
    CustomModel,
}

impl ApiKeyRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::CustomModel => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Gemini API Key".to_string(),
            Self::CustomModel => "Gemini API Key · Custom Model ID".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Lock,
            Self::CustomModel => AppIcon::Sparkles,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for CAD Shortcuts & Quick-Jump (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ShortcutsRibbonLayer {
    #[default]
    Root,
    QuickJump,
    KeyboardKeys,
    CliSyntax,
}

impl ShortcutsRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::QuickJump | Self::KeyboardKeys | Self::CliSyntax => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Shortcuts & Quick-Jump".to_string(),
            Self::QuickJump => "Shortcuts · 15-Module Quick-Jump".to_string(),
            Self::KeyboardKeys => "Shortcuts · Keyboard & CAD Hotkeys".to_string(),
            Self::CliSyntax => "Shortcuts · Precision CLI Syntax".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::SlidersPanel,
            Self::QuickJump => AppIcon::Compass,
            Self::KeyboardKeys => AppIcon::Bolt,
            Self::CliSyntax => AppIcon::Cpu,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Story Drift & Irregularity Audit (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum StoryDriftRibbonLayer {
    #[default]
    Root,
    DriftProfile,
    StoryTable,
}

impl StoryDriftRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::DriftProfile | Self::StoryTable => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Story Drift & Irregularity Audit".to_string(),
            Self::DriftProfile => "Story Drift · Drift Profile Chart".to_string(),
            Self::StoryTable => "Story Drift · Per-Story Breakdown".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Pulse,
            Self::DriftProfile => AppIcon::ChartLine,
            Self::StoryTable => AppIcon::Clipboard,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Slab Deflection & Punching Audit (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum SlabAuditRibbonLayer {
    #[default]
    Root,
    Panels,
    PunchingZones,
}

impl SlabAuditRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::Panels | Self::PunchingZones => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Slab Deflection & Punching Audit".to_string(),
            Self::Panels => "Slab Audit · Slab Panels".to_string(),
            Self::PunchingZones => "Slab Audit · Critical b0 Perimeters".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Slab,
            Self::Panels => AppIcon::Grid,
            Self::PunchingZones => AppIcon::Target,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for 3D Grids & Level Elevations (`Layer 2 -> Layer 4`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum DatumRibbonLayer {
    #[default]
    Root,
    Grids,
    GridDetail(usize),
    Levels,
    LevelDetail(usize),
}

impl DatumRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::Grids | Self::Levels => Some(Self::Root),
            Self::GridDetail(_) => Some(Self::Grids),
            Self::LevelDetail(_) => Some(Self::Levels),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "3D Grids & Level Elevations".to_string(),
            Self::Grids => "3D Grids & Levels · Grid Axes".to_string(),
            Self::GridDetail(_) => "3D Grids · Grid Axis Handle".to_string(),
            Self::Levels => "3D Grids & Levels · Level Handles".to_string(),
            Self::LevelDetail(_) => "3D Levels · Elevation Handle".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root | Self::Grids => AppIcon::Grid,
            Self::Levels => AppIcon::Layers,
            Self::GridDetail(_) | Self::LevelDetail(_) => AppIcon::SlidersPanel,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for RC Shear Wall & SBE Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ShearWallRibbonLayer {
    #[default]
    Root,
    GeometrySliders,
    PierAndSbe,
    CouplingAndAudit,
}

impl ShearWallRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::GeometrySliders | Self::PierAndSbe | Self::CouplingAndAudit => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "RC Shear Wall & SBE Studio".to_string(),
            Self::GeometrySliders => "Shear Wall · Web, Drift & CB Span".to_string(),
            Self::PierAndSbe => "Shear Wall · Pier & SBE Confinement".to_string(),
            Self::CouplingAndAudit => "Shear Wall · Coupling Beam & ACI/SNI Audit".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Wall,
            Self::GeometrySliders => AppIcon::SlidersPanel,
            Self::PierAndSbe => AppIcon::Layers,
            Self::CouplingAndAudit => AppIcon::Shield,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Deep Foundation & Winkler Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum FoundationRibbonLayer {
    #[default]
    Root,
    SizingAndLoads,
    PileGroup,
    WinklerAndPunching,
}

impl FoundationRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SizingAndLoads | Self::PileGroup | Self::WinklerAndPunching => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Deep Foundation & Winkler Studio".to_string(),
            Self::SizingAndLoads => "Deep Foundation · Geometry & Column Loads".to_string(),
            Self::PileGroup => "Deep Foundation · Pile Group & Take-Off".to_string(),
            Self::WinklerAndPunching => "Deep Foundation · Winkler SSI & Punching".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Hammer,
            Self::SizingAndLoads => AppIcon::SlidersPanel,
            Self::PileGroup => AppIcon::Layers,
            Self::WinklerAndPunching => AppIcon::Pulse,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Steel Connection & Panel-Zone Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ConnectionRibbonLayer {
    #[default]
    Root,
    SizingParams,
    BoltPattern,
    LimitStatesAndPanelZone,
}

impl ConnectionRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SizingParams | Self::BoltPattern | Self::LimitStatesAndPanelZone => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Steel Connection & Panel-Zone".to_string(),
            Self::SizingParams => "Steel Connection · Bolt, Plate & Beam Sizing".to_string(),
            Self::BoltPattern => "Steel Connection · Bolt Pattern & Joints".to_string(),
            Self::LimitStatesAndPanelZone => {
                "Steel Connection · Limit States & Panel Zone".to_string()
            }
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Wrench,
            Self::SizingParams => AppIcon::SlidersPanel,
            Self::BoltPattern => AppIcon::Layers,
            Self::LimitStatesAndPanelZone => AppIcon::Shield,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for PT & Prestressed Tendon Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum PrestressRibbonLayer {
    #[default]
    Root,
    TendonParams,
    ProfileAndLosses,
    StressAndCamber,
}

impl PrestressRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::TendonParams | Self::ProfileAndLosses | Self::StressAndCamber => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "PT & Prestressed Tendon Studio".to_string(),
            Self::TendonParams => "PT Tendon · Strands, Drape & Concrete".to_string(),
            Self::ProfileAndLosses => "PT Tendon · Draped Profile & Losses".to_string(),
            Self::StressAndCamber => "PT Tendon · Fiber Stress, Strength & Camber".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::ArcCurve,
            Self::TendonParams => AppIcon::SlidersPanel,
            Self::ProfileAndLosses => AppIcon::ChartLine,
            Self::StressAndCamber => AppIcon::Pulse,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Composite Deck & AISC DG11 Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum CompositeRibbonLayer {
    #[default]
    Root,
    DeckParams,
    SectionAndStuds,
    VibrationAndDeflection,
}

impl CompositeRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::DeckParams | Self::SectionAndStuds | Self::VibrationAndDeflection => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Composite Deck & DG11 Studio".to_string(),
            Self::DeckParams => "Composite Deck · Studs, Slab & Damping".to_string(),
            Self::SectionAndStuds => "Composite Deck · Cross-Section & Studs".to_string(),
            Self::VibrationAndDeflection => {
                "Composite Deck · DG11 Vibration & Deflection".to_string()
            }
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Grid,
            Self::DeckParams => AppIcon::SlidersPanel,
            Self::SectionAndStuds => AppIcon::Layers,
            Self::VibrationAndDeflection => AppIcon::Pulse,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Structural Reliability FORM/SORM Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ReliabilityRibbonLayer {
    #[default]
    Root,
    RandomVariables,
    SensitivityAudit,
    FragilityAndHotspots,
}

impl ReliabilityRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::RandomVariables | Self::SensitivityAudit | Self::FragilityAndHotspots => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Reliability FORM/SORM Studio".to_string(),
            Self::RandomVariables => "Reliability · Random Variables & Target Beta".to_string(),
            Self::SensitivityAudit => "Reliability · FORM/SORM & Sensitivity".to_string(),
            Self::FragilityAndHotspots => {
                "Reliability · FEMA P-58 Fragility & 3D Risk".to_string()
            }
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Target,
            Self::RandomVariables => AppIcon::SlidersPanel,
            Self::SensitivityAudit => AppIcon::ChartBar,
            Self::FragilityAndHotspots => AppIcon::AlertTriangle,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Seismic Base Isolation & Damper Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum IsolationRibbonLayer {
    #[default]
    Root,
    SizingAndMoat,
    HysteresisAndAudit,
}

impl IsolationRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SizingAndMoat | Self::HysteresisAndAudit => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Seismic Base Isolation & Damper Studio".to_string(),
            Self::SizingAndMoat => "Base Isolation · Performance & Bearing Schedule".to_string(),
            Self::HysteresisAndAudit => "Base Isolation · Hysteresis & ASCE/SNI Audit".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Shield,
            Self::SizingAndMoat => AppIcon::Layers,
            Self::HysteresisAndAudit => AppIcon::ChartLine,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Wind Aeroelasticity & Comfort Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum WindRibbonLayer {
    #[default]
    Root,
    WindParams,
    ProfileAndCladding,
    ComfortAndEnvelope,
}

impl WindRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::WindParams | Self::ProfileAndCladding | Self::ComfortAndEnvelope => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Wind Aeroelasticity & Comfort".to_string(),
            Self::WindParams => "Wind · Speed & Azimuth Parameters".to_string(),
            Self::ProfileAndCladding => "Wind · MWFRS Profile & Cladding".to_string(),
            Self::ComfortAndEnvelope => {
                "Wind · ISO 10137 Comfort & Lateral Envelope".to_string()
            }
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Wind,
            Self::WindParams => AppIcon::SlidersPanel,
            Self::ProfileAndCladding => AppIcon::ChartBar,
            Self::ComfortAndEnvelope => AppIcon::Pulse,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Multi-Layer IFCX Visual Diff (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum IfcxDiffRibbonLayer {
    #[default]
    Root,
    Entries,
}

impl IfcxDiffRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::Entries => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Multi-Layer IFCX Visual Diff".to_string(),
            Self::Entries => "IFCX Visual Diff · Delta Entries".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Layers,
            Self::Entries => AppIcon::Document,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for District Portfolio Pareto Optimizer (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum PortfolioRibbonLayer {
    #[default]
    Root,
    ParetoFrontier,
    BuildingDecisions,
}

impl PortfolioRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::ParetoFrontier | Self::BuildingDecisions => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "District Portfolio Pareto Optimizer".to_string(),
            Self::ParetoFrontier => "Portfolio · Pareto Frontier".to_string(),
            Self::BuildingDecisions => "Portfolio · Parcel Retrofit Plan".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::ChartLine,
            Self::ParetoFrontier => AppIcon::ChartBar,
            Self::BuildingDecisions => AppIcon::Building,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Live Earthquake Replay & FEMA P-58 (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GroundMotionRibbonLayer {
    #[default]
    Root,
    TimeHistory,
    SpectrumAndFragility,
    GpuMonteCarlo,
}

impl GroundMotionRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::TimeHistory | Self::SpectrumAndFragility | Self::GpuMonteCarlo => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Earthquake Replay & FEMA P-58".to_string(),
            Self::TimeHistory => "Earthquake Replay · Waveforms & Scrubber".to_string(),
            Self::SpectrumAndFragility => "Earthquake Replay · Spectrum & FEMA P-58".to_string(),
            Self::GpuMonteCarlo => "Earthquake Replay · WebGPU @compute & MC".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Pulse,
            Self::TimeHistory => AppIcon::ChartLine,
            Self::SpectrumAndFragility => AppIcon::Shield,
            Self::GpuMonteCarlo => AppIcon::Waves,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for SHM Digital Twin & ATC-20 (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ShmRibbonLayer {
    #[default]
    Root,
    SensorsAndPsd,
    Atc20Triage,
    WatchdogStream,
}

impl ShmRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SensorsAndPsd | Self::Atc20Triage | Self::WatchdogStream => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "SHM Digital Twin & ATC-20".to_string(),
            Self::SensorsAndPsd => "SHM Digital Twin · Welch PSD & Story Stiffness".to_string(),
            Self::Atc20Triage => "SHM Digital Twin · ATC-20 Placard Triage".to_string(),
            Self::WatchdogStream => "SHM Digital Twin · Live Stream & Watchdog".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Pulse,
            Self::SensorsAndPsd => AppIcon::ChartLine,
            Self::Atc20Triage => AppIcon::Shield,
            Self::WatchdogStream => AppIcon::Waves,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Evacuation & Emergency Lifelines (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum EvacuationRibbonLayer {
    #[default]
    Root,
    NetworkMap,
    RoutesList,
}

impl EvacuationRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::NetworkMap | Self::RoutesList => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Evacuation & Emergency Lifelines".to_string(),
            Self::NetworkMap => "Evacuation · Lifeline Network Minimap".to_string(),
            Self::RoutesList => "Evacuation · Egress & Responder Routes".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Shield,
            Self::NetworkMap => AppIcon::Globe,
            Self::RoutesList => AppIcon::Target,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for EigenFlow Non-Linear Studio (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum EigenFlowRibbonLayer {
    #[default]
    Root,
    WoodburyP1P2,
    PushoverAdrs,
    CascadeRetrofit,
    EigenFusion,
}

impl EigenFlowRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::WoodburyP1P2 | Self::PushoverAdrs | Self::CascadeRetrofit | Self::EigenFusion => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "EigenFlow Non-Linear Studio".to_string(),
            Self::WoodburyP1P2 => "EigenFlow · Woodbury P1->P2 Redistribution".to_string(),
            Self::PushoverAdrs => "EigenFlow · Pushover & ADRS Capacity".to_string(),
            Self::CascadeRetrofit => "EigenFlow · Collapse Cascade & Retrofit".to_string(),
            Self::EigenFusion => "EigenFlow · 4-Pillar Eigen-Fusion".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Waves,
            Self::WoodburyP1P2 => AppIcon::Bolt,
            Self::PushoverAdrs => AppIcon::ChartLine,
            Self::CascadeRetrofit => AppIcon::AlertTriangle,
            Self::EigenFusion => AppIcon::Sparkles,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Extreme Events (Blast & Fire) (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ExtremeEventsRibbonLayer {
    #[default]
    Root,
    BlastWave,
    StructuralFire,
}

impl ExtremeEventsRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::BlastWave | Self::StructuralFire => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Extreme Events (Blast & Fire)".to_string(),
            Self::BlastWave => "Extreme Events · Blast UFC 3-340-02".to_string(),
            Self::StructuralFire => "Extreme Events · Structural Fire ISO 834".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root | Self::StructuralFire => AppIcon::Flame,
            Self::BlastWave => AppIcon::AlertTriangle,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Site Zoning & 3D Envelope (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ZoningRibbonLayer {
    #[default]
    Root,
    LotAndSetbacks,
    SolarPathAndAudit,
}

impl ZoningRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::LotAndSetbacks | Self::SolarPathAndAudit => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Site Zoning & 3D Envelope".to_string(),
            Self::LotAndSetbacks => "Zoning · Lot, KDB/KLB & Setbacks".to_string(),
            Self::SolarPathAndAudit => "Zoning · Solar Path & Compliance".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Compass,
            Self::LotAndSetbacks => AppIcon::SlidersPanel,
            Self::SolarPathAndAudit => AppIcon::Sun,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Spatial Program & 3D Stack/Pack (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ProgramRibbonLayer {
    #[default]
    Root,
    SpaceSchedule,
    StackingAndFilter,
    FloorPlateAndAdjacency,
}

impl ProgramRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SpaceSchedule | Self::StackingAndFilter | Self::FloorPlateAndAdjacency => {
                Some(Self::Root)
            }
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Spatial Program & 3D Stack/Pack".to_string(),
            Self::SpaceSchedule => "Program · Space Schedule & Units".to_string(),
            Self::StackingAndFilter => "Program · Ratios & Story Stack".to_string(),
            Self::FloorPlateAndAdjacency => "Program · Floor-Plate & Adjacency".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::BoxPackage,
            Self::SpaceSchedule => AppIcon::Layers,
            Self::StackingAndFilter => AppIcon::SlidersPanel,
            Self::FloorPlateAndAdjacency => AppIcon::Grid,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Massing Explorer & Mass-to-BIM (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum MassingRibbonLayer {
    #[default]
    Root,
    OptionsMatrix,
    FramingGrid,
    TradeOffChart,
}

impl MassingRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::OptionsMatrix | Self::FramingGrid | Self::TradeOffChart => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Massing Explorer & Mass-to-BIM".to_string(),
            Self::OptionsMatrix => "Massing · Options Comparison".to_string(),
            Self::FramingGrid => "Massing · Structural Framing & Grid".to_string(),
            Self::TradeOffChart => "Massing · GFA vs Carbon & Cost".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Building,
            Self::OptionsMatrix => AppIcon::Layers,
            Self::FramingGrid => AppIcon::Grid,
            Self::TradeOffChart => AppIcon::ChartLine,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for AI Building Design Agent (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum DesignAgentRibbonLayer {
    #[default]
    Root,
    BriefEditor,
    PipelineTrace,
}

impl DesignAgentRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::BriefEditor | Self::PipelineTrace => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "AI Building Design Agent (6-Stage)".to_string(),
            Self::BriefEditor => "AI Design Agent · Brief / RFP".to_string(),
            Self::PipelineTrace => "AI Design Agent · 6-Stage Trace".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Sparkles,
            Self::BriefEditor => AppIcon::Document,
            Self::PipelineTrace => AppIcon::CheckCircle,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Solar Irradiation & SNI 6389 OTTV (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum SolarRibbonLayer {
    #[default]
    Root,
    ShadingAndTuners,
    OrientationChart,
}

impl SolarRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::ShadingAndTuners | Self::OrientationChart => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Solar Irradiation & SNI 6389 OTTV".to_string(),
            Self::ShadingAndTuners => "Solar · Shading, WWR & Sun Time".to_string(),
            Self::OrientationChart => "Solar · N/E/S/W/Roof OTTV Chart".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Sun,
            Self::ShadingAndTuners => AppIcon::SlidersPanel,
            Self::OrientationChart => AppIcon::ChartBar,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Interior Daylight, Glare & Finishes (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum DaylightRibbonLayer {
    #[default]
    Root,
    OpticalAndPlane,
    LuxGridAndRooms,
}

impl DaylightRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::OpticalAndPlane | Self::LuxGridAndRooms => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Interior Daylight, Glare & Finishes".to_string(),
            Self::OpticalAndPlane => "Daylight · Optics, WWR & Work-Plane".to_string(),
            Self::LuxGridAndRooms => "Daylight · Lux Grid & Room Finish BOQ".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Sun,
            Self::OpticalAndPlane => AppIcon::SlidersPanel,
            Self::LuxGridAndRooms => AppIcon::Grid,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Building MEP Systems (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum MepRibbonLayer {
    #[default]
    Root,
    DesignParams,
    FireAndRisers,
}

impl MepRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::DesignParams | Self::FireAndRisers => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Building MEP Systems Studio".to_string(),
            Self::DesignParams => "MEP · Design Params & Filters".to_string(),
            Self::FireAndRisers => "MEP · Fire Sprinkler & 3D Risers".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Wrench,
            Self::DesignParams => AppIcon::SlidersPanel,
            Self::FireAndRisers => AppIcon::Flame,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for 3D Clash & BCF 2.1 Guardrail (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ClashRibbonLayer {
    #[default]
    Root,
    RulesAndTolerance,
    BcfIssueLedger,
}

impl ClashRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::RulesAndTolerance | Self::BcfIssueLedger => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "3D Clash & BCF 2.1 Guardrail".to_string(),
            Self::RulesAndTolerance => "Clash · Rules & Clearance".to_string(),
            Self::BcfIssueLedger => "Clash · BCF 2.1 Issue Ledger".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::AlertTriangle,
            Self::RulesAndTolerance => AppIcon::SlidersPanel,
            Self::BcfIssueLedger => AppIcon::Clipboard,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Subsurface Urban Utilities & X-Ray (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum UtilitiesRibbonLayer {
    #[default]
    Root,
    CapacitiesAndLayers,
    PipesAndPlants,
}

impl UtilitiesRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::CapacitiesAndLayers | Self::PipesAndPlants => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Subsurface Urban Utilities & X-Ray".to_string(),
            Self::CapacitiesAndLayers => "Utilities · Corridors & Capacities".to_string(),
            Self::PipesAndPlants => "Utilities · Trunks & Plant Nodes".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Layers,
            Self::CapacitiesAndLayers => AppIcon::SlidersPanel,
            Self::PipesAndPlants => AppIcon::Building,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for City-to-BIM & Road Intersections (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum CityHubRibbonLayer {
    #[default]
    Root,
    PromoteParcels,
    Intersections,
    RealWorldEarth,
}

impl CityHubRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::PromoteParcels | Self::Intersections | Self::RealWorldEarth => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "City-to-BIM & Road Intersections".to_string(),
            Self::PromoteParcels => "City Hub · Promotable Parcels".to_string(),
            Self::Intersections => "City Hub · Smart Intersections".to_string(),
            Self::RealWorldEarth => "City Hub · Real-World Earth (DEM+OSM)".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Building,
            Self::PromoteParcels => AppIcon::Sparkles,
            Self::Intersections => AppIcon::NodesGraph,
            Self::RealWorldEarth => AppIcon::Globe,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for 4D/5D/6D Construction & Carbon LCA (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ConstructionLcaRibbonLayer {
    #[default]
    Root,
    SequenceAndCrews,
    CarbonLcaAndQto,
}

impl ConstructionLcaRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::SequenceAndCrews | Self::CarbonLcaAndQto => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "4D/5D/6D Construction & Carbon LCA".to_string(),
            Self::SequenceAndCrews => "4D/5D · Timeline, Crews & Cashflow".to_string(),
            Self::CarbonLcaAndQto => "6D · EN 15978 Carbon LCA & QTO".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Clock,
            Self::SequenceAndCrews => AppIcon::SlidersPanel,
            Self::CarbonLcaAndQto => AppIcon::ChartBar,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for Field QA/QC & Rebar BBS (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum FieldQaqcRibbonLayer {
    #[default]
    Root,
    CutPatternsAndBbs,
    WaypointsAndItp,
}

impl FieldQaqcRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::CutPatternsAndBbs | Self::WaypointsAndItp => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "Field QA/QC & Rebar BBS".to_string(),
            Self::CutPatternsAndBbs => "Rebar BBS · 1D Cutting-Stock Bars".to_string(),
            Self::WaypointsAndItp => "Field QA/QC · ENU Waypoints & ITP".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Clipboard,
            Self::CutPatternsAndBbs => AppIcon::ChartBar,
            Self::WaypointsAndItp => AppIcon::Target,
        }
    }
}

/// Multi-layer horizontal-slide Ribbon navigation state for IFCX Governance, Risk & Permit (`Layer 2 -> Layer 3`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum CollabRibbonLayer {
    #[default]
    Root,
    PeerRelayAndMerge,
    DistrictRiskField,
    TradeStudyAndPermit,
    ReviewPinsBcf,
}

impl CollabRibbonLayer {
    pub fn parent(&self) -> Option<Self> {
        match self {
            Self::Root => None,
            Self::PeerRelayAndMerge
            | Self::DistrictRiskField
            | Self::TradeStudyAndPermit
            | Self::ReviewPinsBcf => Some(Self::Root),
        }
    }

    pub fn breadcrumb_title(&self) -> String {
        match self {
            Self::Root => "IFCX Governance, Risk & Permit".to_string(),
            Self::PeerRelayAndMerge => "IFCX Collab · Peer 3-Way & Relay".to_string(),
            Self::DistrictRiskField => "District Risk Field Heatmap".to_string(),
            Self::TradeStudyAndPermit => "Trade-Study & Permit Compliance".to_string(),
            Self::ReviewPinsBcf => "BCF 2.1 Review Pins & IFCX UUIDs".to_string(),
        }
    }

    pub fn header_icon(&self) -> AppIcon {
        match self {
            Self::Root => AppIcon::Shield,
            Self::PeerRelayAndMerge => AppIcon::Layers,
            Self::DistrictRiskField => AppIcon::Flame,
            Self::TradeStudyAndPermit => AppIcon::CheckCircle,
            Self::ReviewPinsBcf => AppIcon::Target,
        }
    }
}

/// Active category tab inside the Dynamic Island Hover Studio Deck (Phase 61).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DynamicIslandStudioTab {
    #[default]
    ViewAndLens,
    BimAndStory,
    GisAndSite,
    CadAndExport,
}

impl DynamicIslandStudioTab {
    pub const ALL: [Self; 4] = [
        Self::ViewAndLens,
        Self::BimAndStory,
        Self::GisAndSite,
        Self::CadAndExport,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ViewAndLens => "View & Lens",
            Self::BimAndStory => "BIM & Story",
            Self::GisAndSite => "GIS & Site",
            Self::CadAndExport => "CAD & Export",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::ViewAndLens => "View",
            Self::BimAndStory => "BIM",
            Self::GisAndSite => "GIS",
            Self::CadAndExport => "CAD",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::ViewAndLens => AppIcon::Cube3D,
            Self::BimAndStory => AppIcon::Layers,
            Self::GisAndSite => AppIcon::Globe,
            Self::CadAndExport => AppIcon::RulerSquare,
        }
    }
}

/// 10-Category AEC Engineering Lifecycle Ribbon tabs inside the Smart Layered Dynamic Island (Update v0.8.6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RibbonCategoryTab {
    Planning,
    Drafting,
    #[default]
    Modeling,
    Scheduling,
    Budgeting,
    Sustainability,
    Facility,
    Safety,
    Construction,
    Industrialization,
    Export,
}

impl RibbonCategoryTab {
    pub const ALL: [Self; 11] = [
        Self::Planning,
        Self::Drafting,
        Self::Modeling,
        Self::Scheduling,
        Self::Budgeting,
        Self::Sustainability,
        Self::Facility,
        Self::Safety,
        Self::Construction,
        Self::Industrialization,
        Self::Export,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Planning => "Planning",
            Self::Drafting => "Drafting",
            Self::Modeling => "Modeling",
            Self::Scheduling => "Scheduling",
            Self::Budgeting => "Budgeting",
            Self::Sustainability => "Sustainability",
            Self::Facility => "Facility",
            Self::Safety => "Safety",
            Self::Construction => "Construction",
            Self::Industrialization => "Industrialization",
            Self::Export => "Export",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::Planning => AppIcon::Compass,
            Self::Drafting => AppIcon::RulerSquare,
            Self::Modeling => AppIcon::Cube3D,
            Self::Scheduling => AppIcon::Clock,
            Self::Budgeting => AppIcon::Coins,
            Self::Sustainability => AppIcon::Leaf,
            Self::Facility => AppIcon::Building,
            Self::Safety => AppIcon::Shield,
            Self::Construction => AppIcon::Recycle,
            Self::Industrialization => AppIcon::Cpu,
            Self::Export => AppIcon::UploadImport,
        }
    }

    pub fn pillar(self) -> NavigationPillar {
        match self {
            Self::Planning => NavigationPillar::ResearchConcept,
            Self::Drafting => NavigationPillar::ParametricDED,
            Self::Modeling => NavigationPillar::GeometryAssembly,
            Self::Scheduling => NavigationPillar::TimeScheduling,
            Self::Budgeting => NavigationPillar::CostBudgeting,
            Self::Sustainability => NavigationPillar::SustainabilityEnergy,
            Self::Facility => NavigationPillar::FacilityManagement,
            Self::Safety => NavigationPillar::SafetyHealth,
            Self::Construction => NavigationPillar::LeanConstruction,
            Self::Industrialization => NavigationPillar::IndustrializedAutomation,
            Self::Export => NavigationPillar::ReportPublishing,
        }
    }
}

/// Top-level 4-Domain Navigation Layer reducing Dynamic Island front-screen clutter
/// (`Hub` -> `Site & Earth` / `Design & 2D` / `Analyze` / `Deliver & Ops`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkspaceDomainLayer {
    #[default]
    Hub,
    SiteAndEarth,
    DesignAnd2D,
    Analyze,
    DeliverAndOps,
}

impl WorkspaceDomainLayer {
    pub const DOMAINS: [Self; 4] = [
        Self::SiteAndEarth,
        Self::DesignAnd2D,
        Self::Analyze,
        Self::DeliverAndOps,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hub => "Workspace",
            Self::SiteAndEarth => "Site & Earth",
            Self::DesignAnd2D => "Design & 2D",
            Self::Analyze => "Analyze",
            Self::DeliverAndOps => "Deliver & Ops",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Hub => "Hub",
            Self::SiteAndEarth => "Site",
            Self::DesignAnd2D => "Design",
            Self::Analyze => "Analyze",
            Self::DeliverAndOps => "Deliver",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::Hub => AppIcon::Layers,
            Self::SiteAndEarth => AppIcon::Globe,
            Self::DesignAnd2D => AppIcon::RulerSquare,
            Self::Analyze => AppIcon::Shield,
            Self::DeliverAndOps => AppIcon::Building,
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Hub => "Workspace domain hub",
            Self::SiteAndEarth => "Real Earth, GIS parcel, terrain, roads, zoning, solar & carbon",
            Self::DesignAnd2D => "2D drafting sheets, BIM modeling, MEP & structural datums",
            Self::Analyze => "Life safety, seismic resilience, digital twin & predictions",
            Self::DeliverAndOps => "4D phasing, 5D costing, field ops, automation & SVG/IFCX export",
        }
    }

    pub fn tabs(self) -> &'static [RibbonCategoryTab] {
        match self {
            Self::Hub => &[],
            Self::SiteAndEarth => &[RibbonCategoryTab::Planning, RibbonCategoryTab::Sustainability],
            Self::DesignAnd2D => &[RibbonCategoryTab::Drafting, RibbonCategoryTab::Modeling],
            Self::Analyze => &[RibbonCategoryTab::Safety, RibbonCategoryTab::Facility],
            Self::DeliverAndOps => &[
                RibbonCategoryTab::Scheduling,
                RibbonCategoryTab::Budgeting,
                RibbonCategoryTab::Construction,
                RibbonCategoryTab::Industrialization,
                RibbonCategoryTab::Export,
            ],
        }
    }

    pub fn for_tab(tab: RibbonCategoryTab) -> Self {
        match tab {
            RibbonCategoryTab::Planning | RibbonCategoryTab::Sustainability => Self::SiteAndEarth,
            RibbonCategoryTab::Drafting | RibbonCategoryTab::Modeling => Self::DesignAnd2D,
            RibbonCategoryTab::Safety | RibbonCategoryTab::Facility => Self::Analyze,
            RibbonCategoryTab::Scheduling
            | RibbonCategoryTab::Budgeting
            | RibbonCategoryTab::Construction
            | RibbonCategoryTab::Industrialization
            | RibbonCategoryTab::Export => Self::DeliverAndOps,
        }
    }
}

/// Workspace experience profile controlling which lifecycle ribbon category tabs appear by default
/// inside the Dynamic Island Row A.
///
/// Slash commands (`/`) and direct `active_ribbon_tab` routing remain universally accessible across
/// all profiles so no engineering capability is ever locked out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum WorkspaceProfile {
    /// Focused daily structural engineering workflow (`Drafting`, `Modeling`, `Safety`, `Export`).
    #[default]
    CoreStructural,
    /// Concept design, urban zoning, daylighting, and BIM authoring workflow.
    ArchitectAndUrban,
    /// EigenGate/EigenFlow resilience, sustainability, facility twin, and verification workflow.
    ResilienceAndResearch,
    /// Full 11-category / 31-studio AEC engineering lifecycle ribbon.
    FullAecSuite,
}

impl WorkspaceProfile {
    pub const ALL: [Self; 4] = [
        Self::CoreStructural,
        Self::ArchitectAndUrban,
        Self::ResilienceAndResearch,
        Self::FullAecSuite,
    ];

    pub const CORE_TABS: [RibbonCategoryTab; 4] = [
        RibbonCategoryTab::Drafting,
        RibbonCategoryTab::Modeling,
        RibbonCategoryTab::Safety,
        RibbonCategoryTab::Export,
    ];

    pub const ARCH_TABS: [RibbonCategoryTab; 5] = [
        RibbonCategoryTab::Planning,
        RibbonCategoryTab::Drafting,
        RibbonCategoryTab::Modeling,
        RibbonCategoryTab::Sustainability,
        RibbonCategoryTab::Export,
    ];

    pub const RESILIENCE_TABS: [RibbonCategoryTab; 5] = [
        RibbonCategoryTab::Modeling,
        RibbonCategoryTab::Safety,
        RibbonCategoryTab::Sustainability,
        RibbonCategoryTab::Facility,
        RibbonCategoryTab::Export,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::CoreStructural => "Core Structural",
            Self::ArchitectAndUrban => "Architect & Urban",
            Self::ResilienceAndResearch => "Resilience & Research",
            Self::FullAecSuite => "Full AEC Suite",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Self::CoreStructural => "CORE",
            Self::ArchitectAndUrban => "ARCH",
            Self::ResilienceAndResearch => "RES",
            Self::FullAecSuite => "FULL",
        }
    }

    pub fn icon(self) -> crate::icons::AppIcon {
        match self {
            Self::CoreStructural => crate::icons::AppIcon::Cube3D,
            Self::ArchitectAndUrban => crate::icons::AppIcon::Compass,
            Self::ResilienceAndResearch => crate::icons::AppIcon::Shield,
            Self::FullAecSuite => crate::icons::AppIcon::Grid,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::CoreStructural => "4 tabs · Drafting, Modeling, Safety, Export",
            Self::ArchitectAndUrban => "5 tabs · Planning, Drafting, Modeling, Sustain., Export",
            Self::ResilienceAndResearch => "5 tabs · Modeling, Safety, Sustain., Facility, Export",
            Self::FullAecSuite => "11 tabs · Full 31-studio suite",
        }
    }

    pub fn as_key(self) -> &'static str {
        match self {
            Self::CoreStructural => "core",
            Self::ArchitectAndUrban => "arch",
            Self::ResilienceAndResearch => "resilience",
            Self::FullAecSuite => "full",
        }
    }

    pub fn from_key(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "core" | "structural" | "struct" | "default" => Some(Self::CoreStructural),
            "arch" | "architect" | "urban" | "design" => Some(Self::ArchitectAndUrban),
            "res" | "resilience" | "research" | "seismic" => Some(Self::ResilienceAndResearch),
            "full" | "all" | "aec" | "suite" => Some(Self::FullAecSuite),
            _ => None,
        }
    }

    pub fn visible_tabs(self) -> &'static [RibbonCategoryTab] {
        match self {
            Self::CoreStructural => &Self::CORE_TABS,
            Self::ArchitectAndUrban => &Self::ARCH_TABS,
            Self::ResilienceAndResearch => &Self::RESILIENCE_TABS,
            Self::FullAecSuite => &RibbonCategoryTab::ALL,
        }
    }

    pub fn includes_tab(self, tab: RibbonCategoryTab) -> bool {
        self.visible_tabs().contains(&tab)
    }

    pub fn default_tab(self) -> RibbonCategoryTab {
        match self {
            Self::CoreStructural => RibbonCategoryTab::Modeling,
            Self::ArchitectAndUrban => RibbonCategoryTab::Planning,
            Self::ResilienceAndResearch => RibbonCategoryTab::Safety,
            Self::FullAecSuite => RibbonCategoryTab::Modeling,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::CoreStructural => Self::ArchitectAndUrban,
            Self::ArchitectAndUrban => Self::ResilienceAndResearch,
            Self::ResilienceAndResearch => Self::FullAecSuite,
            Self::FullAecSuite => Self::CoreStructural,
        }
    }

    /// Whether Row B `Modeling` exposes `Force Diagrams` (BMD/SFD/AFD/Deflection/Shear).
    pub fn show_force_diagrams(self) -> bool {
        matches!(self, Self::CoreStructural | Self::ResilienceAndResearch | Self::FullAecSuite)
    }

    /// Whether Row B `Modeling` exposes specialist `Section Box` & `MEP Systems` groups.
    pub fn show_modeling_specialists(self) -> bool {
        matches!(self, Self::FullAecSuite)
    }

    /// Whether Row B `Safety` exposes `Life Safety` (Evacuation, Extreme Events, Risk Field).
    pub fn show_life_safety(self) -> bool {
        matches!(self, Self::ResilienceAndResearch | Self::FullAecSuite)
    }

    /// Number of Row B studio groups hidden inside the given category tab for this profile.
    pub fn hidden_row_b_groups(self, tab: RibbonCategoryTab) -> usize {
        match tab {
            RibbonCategoryTab::Modeling => {
                usize::from(!self.show_force_diagrams())
                    + usize::from(!self.show_modeling_specialists()) * 2
            }
            RibbonCategoryTab::Safety => usize::from(!self.show_life_safety()),
            _ => 0,
        }
    }
}

/// Domain provenance used to maintain chronological LIFO Undo/Redo across 3D BIM & 2D Canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialUndoDomain {
    Bim3D,
    Canvas2D,
}

/// Element or Earth location targeted by a spatial click on the full canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SmartSelectionTarget {
    Column(usize),
    Beam(usize),
    Wall(usize),
    Footing(usize),
    Slab(usize),
    SketchEntity(usize),
    EarthSite { lat: f64, lon: f64 },
}

/// Execution planning policy selectable inside the Antigravity AI composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentExecutionMode {
    #[default]
    Planning,
    Fast,
}

impl AgentExecutionMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Planning => "Planning",
            Self::Fast => "Fast",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Planning => "Agent plans multi-step checks & summarizes engineering verification before responding",
            Self::Fast => "Direct single-pass command execution & immediate lookup",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Planning => Self::Fast,
            Self::Fast => Self::Planning,
        }
    }
}

/// Active reasoning engine selectable inside the Antigravity composer footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentModelChoice {
    #[default]
    EigenAiProFem,
    Gemini25Flash,
    Gemini25Pro,
    WebLlmLocal,
}

impl AgentModelChoice {
    pub fn label(self) -> &'static str {
        match self {
            Self::EigenAiProFem => "EigenAI Pro (FEM+EigenGate)",
            Self::Gemini25Flash => "Gemini 2.5 Flash",
            Self::Gemini25Pro => "Gemini 2.5 Pro",
            Self::WebLlmLocal => "EigenThink (Qwen 3.5 4B • Local WebGPU)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::EigenAiProFem => "EigenAI Pro",
            Self::Gemini25Flash => "Gemini 2.5 Flash",
            Self::Gemini25Pro => "Gemini 2.5 Pro",
            Self::WebLlmLocal => "EigenThink 4B",
        }
    }

    pub fn gemini_model_id(self) -> &'static str {
        match self {
            Self::Gemini25Flash => "gemini-2.5-flash",
            Self::Gemini25Pro => "gemini-2.5-pro",
            Self::EigenAiProFem | Self::WebLlmLocal => "",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::EigenAiProFem => Self::Gemini25Flash,
            Self::Gemini25Flash => Self::Gemini25Pro,
            Self::Gemini25Pro => Self::WebLlmLocal,
            Self::WebLlmLocal => Self::EigenAiProFem,
        }
    }
}

/// Structured context pill attachable via `+ Add Context` (`@`) inside the Antigravity panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiContextAttachment {
    SelectedElement,
    EarthSite,
    WorldPortfolio,
    BimGeometry,
    FemRedundancy,
    ScheduleAndCost,
    VaultWorkspace,
    VaultFile {
        name: String,
        category: String,
        rel_path: String,
        size_bytes: usize,
    },
    LocalFile {
        filename: String,
        size_bytes: usize,
        snippet: String,
    },
    ReferenceImage {
        filename: String,
        mime_type: String,
        size_bytes: usize,
        width_px: u32,
        height_px: u32,
        data_url: String,
        visual_brief: String,
    },
}

impl AiContextAttachment {
    pub fn dedup_key(&self) -> String {
        match self {
            Self::SelectedElement => "domain:selected".to_string(),
            Self::EarthSite => "domain:earth".to_string(),
            Self::WorldPortfolio => "domain:world_portfolio".to_string(),
            Self::BimGeometry => "domain:bim".to_string(),
            Self::FemRedundancy => "domain:fem".to_string(),
            Self::ScheduleAndCost => "domain:schedule_cost".to_string(),
            Self::VaultWorkspace => "vault:workspace".to_string(),
            Self::VaultFile { rel_path, .. } => format!("vault_file:{rel_path}"),
            Self::LocalFile { filename, .. } => format!("local_file:{filename}"),
            Self::ReferenceImage { filename, .. } => format!("ref_image:{filename}"),
        }
    }

    pub fn icon(&self) -> AppIcon {
        match self {
            Self::SelectedElement => AppIcon::Target,
            Self::EarthSite => AppIcon::Globe,
            Self::WorldPortfolio => AppIcon::Layers,
            Self::BimGeometry => AppIcon::Cube3D,
            Self::FemRedundancy => AppIcon::Bolt,
            Self::ScheduleAndCost => AppIcon::Coins,
            Self::VaultWorkspace => AppIcon::Folder,
            Self::VaultFile { .. } | Self::LocalFile { .. } => AppIcon::Document,
            Self::ReferenceImage { .. } => AppIcon::UploadImport,
        }
    }

    pub fn chip_label(
        &self,
        project: &BimProject,
        selected: Option<SmartSelectionTarget>,
    ) -> String {
        match self {
            Self::SelectedElement => match selected {
                Some(SmartSelectionTarget::Column(id)) => project
                    .columns
                    .iter()
                    .find(|c| c.id == id)
                    .map(|c| format!("@{}", c.name))
                    .unwrap_or_else(|| format!("@Column#{id}")),
                Some(SmartSelectionTarget::Beam(id)) => project
                    .runs
                    .iter()
                    .find(|r| r.id == id)
                    .map(|r| format!("@{}", r.name))
                    .unwrap_or_else(|| format!("@Beam#{id}")),
                Some(SmartSelectionTarget::Wall(id)) => project
                    .walls
                    .iter()
                    .find(|w| w.id == id)
                    .map(|w| format!("@{}", w.name))
                    .unwrap_or_else(|| format!("@Wall#{id}")),
                Some(SmartSelectionTarget::Footing(id)) => project
                    .footings
                    .iter()
                    .find(|f| f.id == id)
                    .map(|f| format!("@{}", f.name))
                    .unwrap_or_else(|| format!("@Footing#{id}")),
                Some(SmartSelectionTarget::Slab(id)) => project
                    .slabs
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| format!("@{}", s.name))
                    .unwrap_or_else(|| format!("@Slab#{id}")),
                Some(SmartSelectionTarget::EarthSite { lat, lon }) => {
                    format!("@Earth({lat:.2},{lon:.2})")
                }
                Some(SmartSelectionTarget::SketchEntity(id)) => format!("@Sketch#{id}"),
                None => "@Selection".to_string(),
            },
            Self::EarthSite => "@Earth Site".to_string(),
            Self::WorldPortfolio => "@World Portfolio".to_string(),
            Self::BimGeometry => "@BIM Model".to_string(),
            Self::FemRedundancy => "@FEM & EigenGate".to_string(),
            Self::ScheduleAndCost => "@4D/5D Cost".to_string(),
            Self::VaultWorkspace => "@Vault Folder".to_string(),
            Self::VaultFile { name, .. } => format!("@{name}"),
            Self::LocalFile { filename, .. } => format!("@{filename}"),
            Self::ReferenceImage {
                filename,
                width_px,
                height_px,
                ..
            } => {
                let short: String = if filename.chars().count() > 16 {
                    format!("{}...", filename.chars().take(13).collect::<String>())
                } else {
                    filename.clone()
                };
                format!("IMG:{short} ({width_px}x{height_px})")
            }
        }
    }
}

/// Visual Antigravity execution metadata paired to an individual chat message index.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AntigravityTurnMeta {
    pub msg_index: usize,
    pub mode_label: String,
    pub model_label: String,
    pub context_chips: Vec<String>,
    pub trace_steps: Vec<String>,
}

/// Execution status of a single tool invocation inside a live `EigenThink` run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EigenThinkToolStepStatus {
    Running,
    Succeeded,
    Failed,
    SelfRepaired,
}

/// Single step recorded in the live `EigenThink` tool-call timeline.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EigenThinkToolStep {
    pub depth: u8,
    pub tool_name: String,
    pub args_preview: String,
    pub summary: String,
    pub status: EigenThinkToolStepStatus,
    pub mutated_bim: bool,
    pub timestamp: String,
}

/// Overall execution lifecycle state of the live `EigenThink` tool timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EigenThinkTimelineRunStatus {
    Queued,
    Thinking,
    Completed,
    Cancelled,
    Error,
}

/// Live structured execution timeline rendered inside Dynamic Island for `EigenThink` runs.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EigenThinkToolTimeline {
    pub prompt_excerpt: String,
    pub model_label: String,
    pub status: EigenThinkTimelineRunStatus,
    pub loop_depth: u8,
    pub max_loop_depth: u8,
    pub self_repair_count: u8,
    pub any_bim_mutated: bool,
    pub last_model_elements: Option<usize>,
    pub last_rebar_kg: Option<String>,
    pub steps: Vec<EigenThinkToolStep>,
    pub error_detail: Option<String>,
}

impl EigenThinkToolTimeline {
    fn truncate_chars(input: &str, max_chars: usize, suffix: &str) -> String {
        let trimmed = input.trim();
        if trimmed.chars().count() <= max_chars {
            trimmed.to_string()
        } else {
            let take_n = max_chars.saturating_sub(suffix.chars().count());
            let prefix: String = trimmed.chars().take(take_n).collect();
            format!("{prefix}{suffix}")
        }
    }

    pub fn begin(prompt: &str, model_label: &str, queued: bool, max_depth: u8) -> Self {
        Self {
            prompt_excerpt: Self::truncate_chars(prompt, 96, "..."),
            model_label: model_label.to_string(),
            status: if queued {
                EigenThinkTimelineRunStatus::Queued
            } else {
                EigenThinkTimelineRunStatus::Thinking
            },
            loop_depth: 0,
            max_loop_depth: max_depth.max(1),
            self_repair_count: 0,
            any_bim_mutated: false,
            last_model_elements: None,
            last_rebar_kg: None,
            steps: Vec::new(),
            error_detail: None,
        }
    }

    pub fn format_args_preview(args: &serde_json::Value) -> String {
        match args {
            serde_json::Value::Null => String::new(),
            serde_json::Value::Object(map) => {
                if map.is_empty() {
                    return String::new();
                }
                let mut parts = Vec::new();
                for (k, v) in map {
                    let val_str = match v {
                        serde_json::Value::Null => continue,
                        serde_json::Value::String(s) => {
                            let ts = s.trim();
                            if ts.starts_with("data:") || ts.len() > 180 {
                                continue;
                            }
                            Self::truncate_chars(ts, 28, "…")
                        }
                        serde_json::Value::Bool(b) => b.to_string(),
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Array(arr) => format!("[{}]", arr.len()),
                        serde_json::Value::Object(obj) => format!("{{{}}}", obj.len()),
                    };
                    parts.push(format!("{k}={val_str}"));
                }
                if parts.is_empty() {
                    String::new()
                } else {
                    Self::truncate_chars(&parts.join(", "), 72, "…")
                }
            }
            other => Self::truncate_chars(&other.to_string(), 72, "…"),
        }
    }

    pub fn record_tool_step(
        &mut self,
        depth: u8,
        tool_name: &str,
        args: &serde_json::Value,
        ok: bool,
        summary: &str,
        mutated_bim: bool,
    ) {
        self.loop_depth = self.loop_depth.max(depth);
        self.any_bim_mutated |= mutated_bim;
        self.steps.push(EigenThinkToolStep {
            depth,
            tool_name: tool_name.to_string(),
            args_preview: Self::format_args_preview(args),
            summary: summary.trim().to_string(),
            status: if ok {
                EigenThinkToolStepStatus::Succeeded
            } else {
                EigenThinkToolStepStatus::Failed
            },
            mutated_bim,
            timestamp: crate::core::web_bridge::unix_timestamp_label(),
        });
    }

    pub fn record_self_repair(&mut self, depth: u8, error_count: usize) {
        self.self_repair_count = self.self_repair_count.saturating_add(1);
        self.loop_depth = self.loop_depth.max(depth);
        let issue_lbl = if error_count == 1 { "issue" } else { "issues" };
        self.steps.push(EigenThinkToolStep {
            depth,
            tool_name: "self_repair_json".to_string(),
            args_preview: format!("errors={error_count}"),
            summary: format!(
                "Detected {error_count} malformed <tool_call> {issue_lbl}; requesting JSON self-repair."
            ),
            status: EigenThinkToolStepStatus::SelfRepaired,
            mutated_bim: false,
            timestamp: crate::core::web_bridge::unix_timestamp_label(),
        });
    }

    pub fn succeeded_count(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.status == EigenThinkToolStepStatus::Succeeded)
            .count()
    }

    pub fn failed_count(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.status == EigenThinkToolStepStatus::Failed)
            .count()
    }
}

/// Archived Antigravity chat thread allowing `+ New Chat` and History switching.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AgentThreadArchive {
    pub title: String,
    pub messages: Vec<crate::models::ChatMessage>,
    pub turn_meta: Vec<AntigravityTurnMeta>,
}

/// Persisted Dynamic Island session bundle stored in `Vault/AI_Context/dynamic_island_sessions.json`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DynamicIslandPersistedState {
    pub conversation_title: String,
    pub conversation_archives: Vec<AgentThreadArchive>,
    pub active_messages: Vec<crate::models::ChatMessage>,
    pub turn_metadata: Vec<AntigravityTurnMeta>,
}

/// Action proposed by `Planning` agent mode requiring explicit user confirmation before mutating BIM/Earth.
#[derive(Debug, Clone, PartialEq)]
pub enum PlannedProposalAction {
    ExecuteBimNl(String),
    AutoRepair,
    FlyEarth {
        lat: f64,
        lon: f64,
        zoom: f64,
        label: String,
    },
    AnchorSite {
        lat: f64,
        lon: f64,
    },
    ApplyEigenGateLens,
    ResizeColumn {
        column_id: usize,
        width_mm: f64,
        depth_mm: f64,
    },
    ResizeBeam {
        run_id: usize,
        width_mm: f64,
        depth_mm: f64,
    },
    AddColumnAt {
        x_mm: f64,
        y_mm: f64,
        width_mm: f64,
        depth_mm: f64,
    },
    ApplySiteSeismic,
    OpenSheet(NavigationPillar),
    AddStory,
    AddSlab,
    // Phase 59: Live AI Multi-Action Tool-Calling for World Portfolio, Vector Earth, DEM & Neighborhood Coupling
    BatchPinCity {
        query: String,
        city_name: String,
    },
    PinActiveBuilding {
        lat: f64,
        lon: f64,
        heading_deg: f64,
    },
    AuditNeighborhood,
    EnableTerrainContours,
    SwitchPureVector,
    // Phase 63: True 6-DOF Deformed Shape, Modal Eigenmodes & Interactive N-1 Disruption
    ApplyDeformedLens,
    ApplyModalLens(usize),
    SimulateN1(usize),
    RestoreN1,
    // Phase 74 & 75: Async Multi-Thread / WebWorker StructGNN-CRC, PEER .at2/.csv, Tri-Dir & FEMA P-58
    RunEqReplay(Option<crate::core::time_history::GroundMotionRecord>),
    TogglePlasticHinges,
    ToggleTriDirectional(Option<crate::core::ground_motion_replay::TriDirectionalMode>),
    ToggleAutoMatchSa,
    OpenFragilityTab,
    // Phase 76: Live SHM Digital Twin & Automated Post-Earthquake ATC-20 Placard Triage
    OpenShmDigitalTwin,
    InjectShmFault {
        scenario: String,
        severity_pct: f64,
        story: usize,
    },
    RunAtc20Triage,
    // Phase 77: Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines
    RunEvacuationRouting,
    OpenEvacuationDrawer,
    // Phase 78: Live WebSocket SHM Telemetry Streaming & Rolling Watchdog
    StartShmWatchdog,
    ConnectShmWs(String),
    TriggerWatchdogSim(String),
    // Phase 79: WebGPU Compute Shaders (`@compute` WGSL) & FEMA P-58 Monte Carlo
    RunGpuMonteCarlo(u32),
    ToggleGpuParticles,
    ExportMcIfcx,
    // Phase 80: Collaborative Multi-Layer IFCX Governance & 3D Risk Field Heatmap
    CreateCheckpoint(String),
    ApproveCheckpoint,
    RunIfcxMerge,
    ToggleRiskHeatmap(Option<crate::core::ifcx_collab::DistrictRiskMetric>),
    // Phase 81: Parametric Trade-Study Matrix, Permit Annex & Peer Sync Relay
    RunTradeStudy(Option<crate::core::trade_study::TradeStudyObjective>),
    ExportPermitAnnex,
    SyncPeerRelay(Option<String>),
    // Phase 82: Field Construction QA/QC, 1D Rebar BBS Cut-List, Sheet S-103 & EigenFlow
    RunBbsOptimize(f64),
    ToggleQaqc3d,
    ExportShopSvg,
    RunEigenFlow,
    // Phase 83: EigenFlow Non-Linear Studio, 3D Woodbury P1->P2, Pushover ADRS & Sheet S-104
    OpenEigenFlowStudio,
    RunPushover(crate::core::pushover::LateralLoadPattern),
    ToggleEigenFlow3d,
    ExportEigenFlowAnnex,
    // Phase 84: Extreme Events Studio (Blast UFC 3-340-02 & Fire ISO 834/EC) & Sheet S-105
    RunBlast { mass_kg: f64, standoff_m: f64 },
    RunFire { minutes: f64, story: Option<usize> },
    ToggleExtreme3d,
    ExportExtremeAnnex,
    // Update v0.8.4.1 (1/10 -> v0.8.5): Seismic Base Isolation & Damper Studio + Sheet S-106
    RunIsolation(crate::core::isolation::IsolatorType),
    ToggleIsolation3d,
    ExportIsolationAnnex,
    // Update v0.8.4.2 (2/10 -> v0.8.5): Wind Aeroelasticity & ISO 10137 Comfort Studio + Sheet S-107
    RunWind {
        speed_ms: Option<f64>,
        exposure: Option<crate::core::wind::ExposureCategory>,
        azimuth_deg: Option<f64>,
    },
    ToggleWind3d,
    ExportWindAnnex,
    // Update v0.8.4.3 (3/10 -> v0.8.5): Special RC Shear Wall, SBE & Diagonal Coupling Beam + Sheet S-108
    RunShearWall {
        tw_mm: Option<f64>,
        fc_mpa: Option<f64>,
        drift_ratio: Option<f64>,
    },
    ToggleShearWall3d,
    ExportShearWallAnnex,
    // Update v0.8.4.4 (4/10 -> v0.8.5): Steel Seismic Connection & Panel-Zone Studio + Sheet S-109
    RunConnection {
        conn_type: Option<crate::core::connection::ConnectionType>,
        bolt_dia_mm: Option<f64>,
        plate_thick_mm: Option<f64>,
    },
    ToggleConnection3d,
    ExportConnectionAnnex,
    // Update v0.8.4.5 (5/10 -> v0.8.5): Post-Tensioned & Prestressed Concrete Studio + Sheet S-110
    RunPrestress {
        profile: Option<crate::core::prestressed_concrete::TendonProfileKind>,
        num_strands: Option<usize>,
        fc_mpa: Option<f64>,
    },
    TogglePrestress3d,
    ExportPrestressAnnex,
    // Update v0.8.4.6 (6/10 -> v0.8.5): Composite Deck, Shear Studs & AISC DG11 Studio + Sheet S-111
    RunComposite {
        studs: Option<usize>,
        orientation: Option<crate::core::composite::DeckOrientation>,
        unshored: Option<bool>,
    },
    ToggleComposite3d,
    ExportCompositeAnnex,
    // Update v0.8.4.7 (7/10 -> v0.8.5): Structural Reliability FORM/SORM & Sensitivity Studio + Sheet S-112
    RunReliability {
        method: Option<crate::core::reliability_studio::ReliabilityMethod>,
        target_beta: Option<f64>,
        limit_state: Option<crate::core::reliability_studio::LimitStateKind>,
    },
    ToggleReliability3d,
    ExportReliabilityAnnex,
    // Update v0.8.4.8 (8/10 -> v0.8.5): Deep Foundation Pile Group, Winkler Springs & Punching Shear + Sheet S-113
    RunFoundation {
        soil_type: Option<crate::core::geotech::SoilType>,
        piles_x: Option<usize>,
        piles_y: Option<usize>,
        pile_length_m: Option<f64>,
    },
    ToggleFoundation3d,
    ExportFoundationAnnex,
    // Update v0.8.4.9 (9/10 -> v0.8.5): 4D/5D/6D Construction Sequence, Cost S-Curve & LCA + Sheet S-114
    RunConstructionLca {
        active_day: Option<usize>,
        steel_route: Option<crate::core::construction_lca_studio::SteelSmeltingRoute>,
        concrete_mix: Option<crate::core::construction_lca_studio::ConcreteMixGrade>,
    },
    ToggleConstruction3d,
    ExportConstructionAnnex,
    // Update 10/10 (v0.8.5): Master Engineering Dossier Index (S-000 / S-100..S-114)
    ExportMasterDossierIndex,
    // Update v0.8.5.6 (6/10 -> v0.8.6): Site Zoning & 3D Buildable Envelope + Sun Path
    RunSiteZoning {
        preset: Option<crate::core::zoning_agent::ZoningDistrictPreset>,
        kdb_pct: Option<f64>,
        klb_far: Option<f64>,
        max_height_m: Option<f64>,
    },
    ToggleZoning3d,
    ExportZoningIfcx,
    // Update v0.8.5.7 (7/10 -> v0.8.6): Spatial Programming, Adjacency & 3D Stack/Pack
    RunSpatialProgram {
        typology: Option<crate::core::program_agent::BuildingTypologyPreset>,
        circulation_pct: Option<f64>,
        core_pct: Option<f64>,
    },
    ToggleProgram3d,
    ExportProgramIfcx,
    // Update v0.8.5.8 (8/10 -> v0.8.6): Multi-Option Massing Explorer & 1-Click Mass-to-BIM
    RunMassingStudy {
        archetype: Option<crate::core::massing_agent::MassingArchetype>,
        bay_m: Option<f64>,
    },
    AdoptMassingToBim {
        archetype: Option<crate::core::massing_agent::MassingArchetype>,
    },
    ToggleMassing3d,
    ExportMassingIfcx,
    // Update v0.8.5.9 (9/10 -> v0.8.6): Chained 6-Stage AI Building Design Agent + Sheet S-115
    RunDesignPipeline {
        prompt: String,
    },
    ExportFeasibilityS115,
    ExportDesignIfcx,
    // Update v0.8.6.1 (1/10 -> v0.8.7): 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV
    RunSolarEnvelope {
        glazing: Option<crate::core::solar_envelope::GlazingPerformancePreset>,
        shading: Option<crate::core::solar_envelope::SolarShadingStrategy>,
        wwr_pct: Option<f64>,
        hour_local: Option<f64>,
    },
    ToggleSolar3d,
    ExportSolarIfcx,
    // Update v0.8.6.4 (4/10 -> v0.8.7): Interior Daylight Autonomy (sDA/ASE/DGP) & Finishes
    RunDaylightInterior {
        palette: Option<crate::core::daylight_interior::InteriorFinishPalette>,
        typology: Option<crate::core::daylight_interior::InteriorSpaceTypology>,
        vlt: Option<f64>,
    },
    ToggleDaylight3d,
    ExportDaylightIfcx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalStatus {
    Pending,
    Applied,
    Rejected,
}

/// Interactive review card rendered inside Dynamic Island when `AgentExecutionMode::Planning` proposes edits.
#[derive(Debug, Clone)]
pub struct PlannedAgentProposal {
    pub id: u64,
    pub title: String,
    pub rationale: String,
    pub action_preview: String,
    pub actions: Vec<PlannedProposalAction>,
    pub status: ProposalStatus,
}

/// Structured bracket directive optionally emitted by Gemini API responses
/// (`[[FLY:...]]`, `[[BIM:...]]`, `[[REPAIR]]`, `[[EIGENGATE_AUDIT]]`, `[[RESIZE_COL:...]]`, `[[RESIZE_BEAM:...]]`, `[[ADD_COL:...]]`, `[[APPLY_SITE_SEISMIC]]`, `[[OPEN_SHEET:...]]`, `[[ADD_STORY]]`, `[[ADD_SLAB]]`).
#[derive(Debug, Clone, PartialEq)]
pub enum GeminiDirective {
    Fly { lat: f64, lon: f64, zoom: f64 },
    Bim(String),
    Repair,
    EigenGateAudit,
    ResizeColumn { id: usize, w_mm: f64, d_mm: f64 },
    ResizeBeam { id: usize, b_mm: f64, h_mm: f64 },
    AddColumn { x_mm: f64, y_mm: f64, w_mm: f64, d_mm: f64 },
    ApplySiteSeismic,
    OpenSheet(NavigationPillar),
    AddStory,
    AddSlab,
    // Phase 59: Live AI Multi-Action Tool-Calling for World Portfolio, Vector Earth, DEM & Neighborhood Coupling
    BatchPinCity {
        query: String,
        city_name: String,
    },
    PinActiveBuilding {
        lat: f64,
        lon: f64,
        heading_deg: f64,
    },
    AuditNeighborhood,
    EnableTerrainContours,
    SwitchPureVector,
    // Phase 63: True 6-DOF Deformed Shape, Modal Eigenmodes & Interactive N-1 Disruption
    ApplyDeformedLens,
    ApplyModalLens(usize),
    SimulateN1(usize),
    RestoreN1,
    // Phase 74 & 75: Async Multi-Thread / WebWorker StructGNN-CRC, PEER .at2/.csv, Tri-Dir & FEMA P-58
    RunEqReplay(Option<crate::core::time_history::GroundMotionRecord>),
    TogglePlasticHinges,
    ToggleTriDirectional(Option<crate::core::ground_motion_replay::TriDirectionalMode>),
    ToggleAutoMatchSa,
    OpenFragilityTab,
    // Phase 76: Live SHM Digital Twin & Automated Post-Earthquake ATC-20 Placard Triage
    OpenShmDigitalTwin,
    InjectShmFault {
        scenario: String,
        severity_pct: f64,
        story: usize,
    },
    RunAtc20Triage,
    // Phase 77: Autonomous Multi-Hazard Evacuation Routing & Emergency Lifelines
    RunEvacuationRouting,
    OpenEvacuationDrawer,
    // Phase 78: Live WebSocket SHM Telemetry Streaming & Rolling Watchdog
    StartShmWatchdog,
    ConnectShmWs(String),
    TriggerWatchdogSim(String),
    // Phase 79: WebGPU Compute Shaders (`@compute` WGSL) & FEMA P-58 Monte Carlo
    RunGpuMonteCarlo(u32),
    ToggleGpuParticles,
    ExportMcIfcx,
    // Phase 80: Collaborative Multi-Layer IFCX Governance & 3D Risk Field Heatmap
    CreateCheckpoint(String),
    ApproveCheckpoint,
    RunIfcxMerge,
    ToggleRiskHeatmap(Option<crate::core::ifcx_collab::DistrictRiskMetric>),
    // Phase 81: Parametric Trade-Study Matrix, Permit Annex & Peer Sync Relay
    RunTradeStudy(Option<crate::core::trade_study::TradeStudyObjective>),
    ExportPermitAnnex,
    SyncPeerRelay(Option<String>),
    // Phase 82: Field Construction QA/QC, 1D Rebar BBS Cut-List, Sheet S-103 & EigenFlow
    RunBbsOptimize(f64),
    ToggleQaqc3d,
    ExportShopSvg,
    RunEigenFlow,
    // Phase 83: EigenFlow Non-Linear Studio, 3D Woodbury P1->P2, Pushover ADRS & Sheet S-104
    OpenEigenFlowStudio,
    RunPushover(crate::core::pushover::LateralLoadPattern),
    ToggleEigenFlow3d,
    ExportEigenFlowAnnex,
    // Phase 84: Extreme Events Studio (Blast UFC 3-340-02 & Fire ISO 834/EC) & Sheet S-105
    RunBlast { mass_kg: f64, standoff_m: f64 },
    RunFire { minutes: f64, story: Option<usize> },
    ToggleExtreme3d,
    ExportExtremeAnnex,
    // Update v0.8.4.1 (1/10 -> v0.8.5): Seismic Base Isolation & Damper Studio + Sheet S-106
    RunIsolation(crate::core::isolation::IsolatorType),
    ToggleIsolation3d,
    ExportIsolationAnnex,
    // Update v0.8.4.2 (2/10 -> v0.8.5): Wind Aeroelasticity & ISO 10137 Comfort Studio + Sheet S-107
    RunWind {
        speed_ms: Option<f64>,
        exposure: Option<crate::core::wind::ExposureCategory>,
        azimuth_deg: Option<f64>,
    },
    ToggleWind3d,
    ExportWindAnnex,
    // Update v0.8.4.3 (3/10 -> v0.8.5): Special RC Shear Wall, SBE & Diagonal Coupling Beam + Sheet S-108
    RunShearWall {
        tw_mm: Option<f64>,
        fc_mpa: Option<f64>,
        drift_ratio: Option<f64>,
    },
    ToggleShearWall3d,
    ExportShearWallAnnex,
    // Update v0.8.4.4 (4/10 -> v0.8.5): Steel Seismic Connection & Panel-Zone Studio + Sheet S-109
    RunConnection {
        conn_type: Option<crate::core::connection::ConnectionType>,
        bolt_dia_mm: Option<f64>,
        plate_thick_mm: Option<f64>,
    },
    ToggleConnection3d,
    ExportConnectionAnnex,
    // Update v0.8.4.5 (5/10 -> v0.8.5): Post-Tensioned & Prestressed Concrete Studio + Sheet S-110
    RunPrestress {
        profile: Option<crate::core::prestressed_concrete::TendonProfileKind>,
        num_strands: Option<usize>,
        fc_mpa: Option<f64>,
    },
    TogglePrestress3d,
    ExportPrestressAnnex,
    // Update v0.8.4.6 (6/10 -> v0.8.5): Composite Deck, Shear Studs & AISC DG11 Studio + Sheet S-111
    RunComposite {
        studs: Option<usize>,
        orientation: Option<crate::core::composite::DeckOrientation>,
        unshored: Option<bool>,
    },
    ToggleComposite3d,
    ExportCompositeAnnex,
    // Update v0.8.4.7 (7/10 -> v0.8.5): Structural Reliability FORM/SORM & Sensitivity Studio + Sheet S-112
    RunReliability {
        method: Option<crate::core::reliability_studio::ReliabilityMethod>,
        target_beta: Option<f64>,
        limit_state: Option<crate::core::reliability_studio::LimitStateKind>,
    },
    ToggleReliability3d,
    ExportReliabilityAnnex,
    // Update v0.8.4.8 (8/10 -> v0.8.5): Deep Foundation Pile Group, Winkler Springs & Punching Shear + Sheet S-113
    RunFoundation {
        soil_type: Option<crate::core::geotech::SoilType>,
        piles_x: Option<usize>,
        piles_y: Option<usize>,
        pile_length_m: Option<f64>,
    },
    ToggleFoundation3d,
    ExportFoundationAnnex,
    // Update v0.8.4.9 (9/10 -> v0.8.5): 4D/5D/6D Construction Sequence, Cost S-Curve & LCA + Sheet S-114
    RunConstructionLca {
        active_day: Option<usize>,
        steel_route: Option<crate::core::construction_lca_studio::SteelSmeltingRoute>,
        concrete_mix: Option<crate::core::construction_lca_studio::ConcreteMixGrade>,
    },
    ToggleConstruction3d,
    ExportConstructionAnnex,
    // Update 10/10 (v0.8.5): Master Engineering Dossier Index (S-000 / S-100..S-114)
    ExportMasterDossierIndex,
    // Update v0.8.5.6 (6/10 -> v0.8.6): Site Zoning & 3D Buildable Envelope + Sun Path
    RunSiteZoning {
        preset: Option<crate::core::zoning_agent::ZoningDistrictPreset>,
        kdb_pct: Option<f64>,
        klb_far: Option<f64>,
        max_height_m: Option<f64>,
    },
    ToggleZoning3d,
    ExportZoningIfcx,
    // Update v0.8.5.7 (7/10 -> v0.8.6): Spatial Programming, Adjacency & 3D Stack/Pack
    RunSpatialProgram {
        typology: Option<crate::core::program_agent::BuildingTypologyPreset>,
        circulation_pct: Option<f64>,
        core_pct: Option<f64>,
    },
    ToggleProgram3d,
    ExportProgramIfcx,
    // Update v0.8.5.8 (8/10 -> v0.8.6): Multi-Option Massing Explorer & 1-Click Mass-to-BIM
    RunMassingStudy {
        archetype: Option<crate::core::massing_agent::MassingArchetype>,
        bay_m: Option<f64>,
    },
    AdoptMassingToBim {
        archetype: Option<crate::core::massing_agent::MassingArchetype>,
    },
    ToggleMassing3d,
    ExportMassingIfcx,
    // Update v0.8.5.9 (9/10 -> v0.8.6): Chained 6-Stage AI Building Design Agent + Sheet S-115
    RunDesignPipeline {
        prompt: String,
    },
    ExportFeasibilityS115,
    ExportDesignIfcx,
    // Update v0.8.6.1 (1/10 -> v0.8.7): 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV
    RunSolarEnvelope {
        glazing: Option<crate::core::solar_envelope::GlazingPerformancePreset>,
        shading: Option<crate::core::solar_envelope::SolarShadingStrategy>,
        wwr_pct: Option<f64>,
        hour_local: Option<f64>,
    },
    ToggleSolar3d,
    ExportSolarIfcx,
    // Update v0.8.6.4 (4/10 -> v0.8.7): Interior Daylight Autonomy (sDA/ASE/DGP) & Finishes
    RunDaylightInterior {
        palette: Option<crate::core::daylight_interior::InteriorFinishPalette>,
        typology: Option<crate::core::daylight_interior::InteriorSpaceTypology>,
        vlt: Option<f64>,
    },
    ToggleDaylight3d,
    ExportDaylightIfcx,
}

/// Strips structured `[[...]]` action tags from a Gemini response and returns parsed directives.
pub fn parse_gemini_action_directives(raw: &str) -> (String, Vec<GeminiDirective>) {
    let mut directives = Vec::new();
    let mut clean = String::with_capacity(raw.len());
    let mut cursor = raw;

    while let Some(start) = cursor.find("[[") {
        clean.push_str(&cursor[..start]);
        let after_start = &cursor[start + 2..];
        if let Some(end) = after_start.find("]]") {
            let tag = after_start[..end].trim();
            let upper = tag.to_ascii_uppercase();
            if upper.starts_with("FLY:") {
                let coords_part = tag[4..].trim();
                let nums: Vec<f64> = coords_part
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f64>().ok())
                    .collect();
                if nums.len() >= 2 {
                    let zoom = nums.get(2).copied().unwrap_or(14.5).clamp(1.0, 19.0);
                    directives.push(GeminiDirective::Fly {
                        lat: nums[0].clamp(-85.0, 85.0),
                        lon: nums[1].clamp(-180.0, 180.0),
                        zoom,
                    });
                }
            } else if upper.starts_with("BIM:") {
                let nl = tag[4..].trim();
                if !nl.is_empty() {
                    directives.push(GeminiDirective::Bim(nl.to_string()));
                }
            } else if upper.starts_with("RESIZE_COL:") {
                let nums: Vec<f64> = tag[11..]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f64>().ok())
                    .collect();
                if nums.len() >= 3 {
                    directives.push(GeminiDirective::ResizeColumn {
                        id: nums[0].max(1.0) as usize,
                        w_mm: nums[1].clamp(150.0, 2500.0),
                        d_mm: nums[2].clamp(150.0, 2500.0),
                    });
                }
            } else if upper.starts_with("RESIZE_BEAM:") {
                let nums: Vec<f64> = tag[12..]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f64>().ok())
                    .collect();
                if nums.len() >= 3 {
                    directives.push(GeminiDirective::ResizeBeam {
                        id: nums[0].max(1.0) as usize,
                        b_mm: nums[1].clamp(120.0, 1800.0),
                        h_mm: nums[2].clamp(150.0, 3000.0),
                    });
                }
            } else if upper.starts_with("ADD_COL:") {
                let nums: Vec<f64> = tag[8..]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f64>().ok())
                    .collect();
                if nums.len() >= 2 {
                    let w_mm = nums.get(2).copied().unwrap_or(400.0).clamp(150.0, 2000.0);
                    let d_mm = nums.get(3).copied().unwrap_or(w_mm).clamp(150.0, 2000.0);
                    directives.push(GeminiDirective::AddColumn {
                        x_mm: nums[0],
                        y_mm: nums[1],
                        w_mm,
                        d_mm,
                    });
                }
            } else if upper == "APPLY_SITE_SEISMIC" || upper == "SEISMIC_SYNC" {
                directives.push(GeminiDirective::ApplySiteSeismic);
            } else if upper == "REPAIR" {
                directives.push(GeminiDirective::Repair);
            } else if upper == "EIGENGATE_AUDIT" || upper == "EIGENGATE" || upper == "ARI_AUDIT" || upper == "ARI" {
                directives.push(GeminiDirective::EigenGateAudit);
            } else if upper.starts_with("OPEN_SHEET:") {
                let sheet_key = upper[11..].trim();
                let pillar = if sheet_key.contains("VAULT") || sheet_key.contains("LIBRARY") {
                    Some(NavigationPillar::MyLibrary)
                } else if sheet_key.contains("AGENT") || sheet_key.contains("FIRM") {
                    Some(NavigationPillar::AiAgent)
                } else if sheet_key.contains("PLAN") || sheet_key.contains("1D") || sheet_key.contains("GIS") {
                    Some(NavigationPillar::ResearchConcept)
                } else if sheet_key.contains("DRAFT") || sheet_key.contains("2D") || sheet_key.contains("DED") {
                    Some(NavigationPillar::ParametricDED)
                } else if sheet_key.contains("GEOM") || sheet_key.contains("BIM") || sheet_key.contains("3D") {
                    Some(NavigationPillar::GeometryAssembly)
                } else if sheet_key.contains("ANALY") || sheet_key.contains("FEM") || sheet_key.contains("SIM") {
                    Some(NavigationPillar::AnalysisSimulation)
                } else if sheet_key.contains("SCHED") || sheet_key.contains("4D") {
                    Some(NavigationPillar::TimeScheduling)
                } else if sheet_key.contains("BUDGET") || sheet_key.contains("COST") || sheet_key.contains("5D") {
                    Some(NavigationPillar::CostBudgeting)
                } else if sheet_key.contains("SUST") || sheet_key.contains("CARBON") || sheet_key.contains("6D") {
                    Some(NavigationPillar::SustainabilityEnergy)
                } else if sheet_key.contains("FACIL") || sheet_key.contains("TWIN") || sheet_key.contains("7D") {
                    Some(NavigationPillar::FacilityManagement)
                } else if sheet_key.contains("SAFE") || sheet_key.contains("RISK") || sheet_key.contains("8D") {
                    Some(NavigationPillar::SafetyHealth)
                } else if sheet_key.contains("CONST") || sheet_key.contains("LEAN") || sheet_key.contains("9D") {
                    Some(NavigationPillar::LeanConstruction)
                } else if sheet_key.contains("AUTO") || sheet_key.contains("DFMA") || sheet_key.contains("10D") {
                    Some(NavigationPillar::IndustrializedAutomation)
                } else if sheet_key.contains("PRED") || sheet_key.contains("AGING") {
                    Some(NavigationPillar::Prediction)
                } else if sheet_key.contains("REP") || sheet_key.contains("PUB") {
                    Some(NavigationPillar::ReportPublishing)
                } else {
                    None
                };
                if let Some(p) = pillar {
                    directives.push(GeminiDirective::OpenSheet(p));
                }
            } else if upper == "ADD_STORY" || upper == "ADD_LEVEL" {
                directives.push(GeminiDirective::AddStory);
            } else if upper == "ADD_SLAB" || upper == "ADD_FLOOR_SLAB" {
                directives.push(GeminiDirective::AddSlab);
            } else if upper.starts_with("BATCH_PIN_CITY:") {
                let args: Vec<&str> = tag[15..].split(',').map(|s| s.trim()).collect();
                if args.len() >= 2 && !args[0].is_empty() && !args[1].is_empty() {
                    directives.push(GeminiDirective::BatchPinCity {
                        query: args[0].to_string(),
                        city_name: args[1].to_string(),
                    });
                }
            } else if upper.starts_with("PIN_ACTIVE:") {
                let nums: Vec<f64> = tag[11..]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f64>().ok())
                    .collect();
                if nums.len() >= 2 {
                    directives.push(GeminiDirective::PinActiveBuilding {
                        lat: nums[0].clamp(-85.0, 85.0),
                        lon: nums[1].clamp(-180.0, 180.0),
                        heading_deg: nums.get(2).copied().unwrap_or(0.0).rem_euclid(360.0),
                    });
                }
            } else if upper == "AUDIT_NEIGHBORHOOD" || upper == "AUDIT_POUNDING" {
                directives.push(GeminiDirective::AuditNeighborhood);
            } else if upper == "TOGGLE_TOPO" || upper == "ENABLE_TOPO" {
                directives.push(GeminiDirective::EnableTerrainContours);
            } else if upper == "TOGGLE_VECTOR" || upper == "PURE_VECTOR" {
                directives.push(GeminiDirective::SwitchPureVector);
            } else if upper == "LENS_DEFORM" || upper == "DEFORMED" {
                directives.push(GeminiDirective::ApplyDeformedLens);
            } else if upper == "LENS_MODAL" || upper.starts_with("LENS_MODAL:") {
                let m = upper
                    .strip_prefix("LENS_MODAL:")
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .unwrap_or(1)
                    .saturating_sub(1)
                    .min(2);
                directives.push(GeminiDirective::ApplyModalLens(m));
            } else if upper.starts_with("SIMULATE_N1:") {
                if let Ok(fid) = tag[12..].trim().parse::<usize>() {
                    directives.push(GeminiDirective::SimulateN1(fid));
                }
            } else if upper == "RESTORE_N1" {
                directives.push(GeminiDirective::RestoreN1);
            } else if upper == "RUN_EQ_REPLAY" || upper.starts_with("RUN_EQ_REPLAY:") {
                let rec = upper
                    .strip_prefix("RUN_EQ_REPLAY:")
                    .and_then(crate::core::ground_motion_replay::GroundMotionReplayConfig::record_from_arg);
                directives.push(GeminiDirective::RunEqReplay(rec));
            } else if upper == "TOGGLE_HINGES" {
                directives.push(GeminiDirective::TogglePlasticHinges);
            } else if upper == "TOGGLE_TRIDIR" || upper.starts_with("TOGGLE_TRIDIR:") {
                use crate::core::ground_motion_replay::TriDirectionalMode;
                let mode = upper.strip_prefix("TOGGLE_TRIDIR:").and_then(|s| match s.trim() {
                    "X" | "1D" => Some(TriDirectionalMode::UniaxialX),
                    "XY" | "2D" => Some(TriDirectionalMode::BiaxialXY),
                    "XYZ" | "3D" => Some(TriDirectionalMode::TriDirectionalXYZ),
                    _ => None,
                });
                directives.push(GeminiDirective::ToggleTriDirectional(mode));
            } else if upper == "MATCH_SA_SPECTRUM" {
                directives.push(GeminiDirective::ToggleAutoMatchSa);
            } else if upper == "OPEN_FRAGILITY" {
                directives.push(GeminiDirective::OpenFragilityTab);
            } else if upper == "OPEN_SHM_TWIN" {
                directives.push(GeminiDirective::OpenShmDigitalTwin);
            } else if upper == "RUN_ATC20_TRIAGE" {
                directives.push(GeminiDirective::RunAtc20Triage);
            } else if upper == "RUN_EVACUATION_ROUTING" {
                directives.push(GeminiDirective::RunEvacuationRouting);
            } else if upper == "OPEN_EVAC_DRAWER" {
                directives.push(GeminiDirective::OpenEvacuationDrawer);
            } else if upper == "START_SHM_WATCHDOG" {
                directives.push(GeminiDirective::StartShmWatchdog);
            } else if let Some(rest) = tag.strip_prefix("CONNECT_SHM_WS:")
                .or_else(|| tag.strip_prefix("connect_shm_ws:"))
            {
                let url = rest.trim();
                if !url.is_empty() {
                    directives.push(GeminiDirective::ConnectShmWs(url.to_string()));
                }
            } else if let Some(rest) = upper.strip_prefix("TRIGGER_WATCHDOG_SIM:") {
                directives.push(GeminiDirective::TriggerWatchdogSim(
                    rest.trim().to_ascii_lowercase(),
                ));
            } else if upper == "RUN_GPU_MONTE_CARLO" || upper.starts_with("RUN_GPU_MONTE_CARLO:") {
                let n = upper
                    .strip_prefix("RUN_GPU_MONTE_CARLO:")
                    .and_then(|s| s.trim().parse::<u32>().ok())
                    .unwrap_or(4096)
                    .clamp(256, 16_384);
                directives.push(GeminiDirective::RunGpuMonteCarlo(n));
            } else if upper == "TOGGLE_GPU_PARTICLES" {
                directives.push(GeminiDirective::ToggleGpuParticles);
            } else if upper == "EXPORT_MC_IFCX" {
                directives.push(GeminiDirective::ExportMcIfcx);
            } else if upper == "CREATE_CHECKPOINT" || upper.starts_with("CREATE_CHECKPOINT:") {
                let lbl = tag
                    .split_once(':')
                    .map(|(_, r)| r.trim().to_string())
                    .unwrap_or_default();
                directives.push(GeminiDirective::CreateCheckpoint(lbl));
            } else if upper == "APPROVE_CHECKPOINT" {
                directives.push(GeminiDirective::ApproveCheckpoint);
            } else if upper == "TOGGLE_RISK_HEATMAP" || upper.starts_with("TOGGLE_RISK_HEATMAP:") {
                let metric = upper.split_once(':').and_then(|(_, r)| {
                    let k = r.trim();
                    if k.contains("PML") || k.contains("MC") || k.contains("LOSS") {
                        Some(crate::core::ifcx_collab::DistrictRiskMetric::McPml90Loss)
                    } else if k.contains("EIGENGATE") || k.contains("ARI") || k.contains("DCR") {
                        Some(crate::core::ifcx_collab::DistrictRiskMetric::StructuralEigenGate)
                    } else if k.contains("ISO") || k.contains("EVAC") {
                        Some(crate::core::ifcx_collab::DistrictRiskMetric::EvacuationIsolation)
                    } else if k.contains("COMP") {
                        Some(crate::core::ifcx_collab::DistrictRiskMetric::CompositeRisk)
                    } else {
                        None
                    }
                });
                directives.push(GeminiDirective::ToggleRiskHeatmap(metric));
            } else if upper == "RUN_TRADE_STUDY" || upper.starts_with("RUN_TRADE_STUDY:") {
                let obj = upper.split_once(':').and_then(|(_, r)| {
                    let k = r.trim();
                    if k.contains("SAFETY") || k.contains("EIGENGATE") || k.contains("ARI") {
                        Some(crate::core::trade_study::TradeStudyObjective::MaxSafetyEigenGate)
                    } else if k.contains("COST") {
                        Some(crate::core::trade_study::TradeStudyObjective::MinCost)
                    } else if k.contains("CARBON") || k.contains("CO2") {
                        Some(crate::core::trade_study::TradeStudyObjective::MinCarbon)
                    } else if k.contains("BAL") {
                        Some(crate::core::trade_study::TradeStudyObjective::Balanced)
                    } else {
                        None
                    }
                });
                directives.push(GeminiDirective::RunTradeStudy(obj));
            } else if upper == "EXPORT_PERMIT_ANNEX" {
                directives.push(GeminiDirective::ExportPermitAnnex);
            } else if upper == "SYNC_PEER_RELAY" || upper.starts_with("SYNC_PEER_RELAY:") {
                let url = tag
                    .split_once(':')
                    .map(|(_, r)| r.trim().to_string())
                    .filter(|s| !s.is_empty());
                directives.push(GeminiDirective::SyncPeerRelay(url));
            } else if upper == "RUN_BBS_OPTIMIZE" || upper.starts_with("RUN_BBS_OPTIMIZE:") {
                let len_m = upper
                    .split_once(':')
                    .and_then(|(_, r)| r.trim().trim_end_matches('M').parse::<f64>().ok())
                    .map(|v| if (v - 6.0).abs() < 1.5 { 6.0 } else { 12.0 })
                    .unwrap_or(12.0);
                directives.push(GeminiDirective::RunBbsOptimize(len_m));
            } else if upper == "TOGGLE_QAQC_3D" {
                directives.push(GeminiDirective::ToggleQaqc3d);
            } else if upper == "EXPORT_SHOP_SVG" {
                directives.push(GeminiDirective::ExportShopSvg);
            } else if upper == "RUN_EIGENFLOW" || upper == "EIGENFLOW" {
                directives.push(GeminiDirective::RunEigenFlow);
            } else if upper == "OPEN_EIGENFLOW_STUDIO" {
                directives.push(GeminiDirective::OpenEigenFlowStudio);
            } else if upper == "TOGGLE_EIGENFLOW_3D" {
                directives.push(GeminiDirective::ToggleEigenFlow3d);
            } else if upper == "EXPORT_EIGENFLOW_ANNEX" {
                directives.push(GeminiDirective::ExportEigenFlowAnnex);
            } else if upper == "RUN_PUSHOVER" || upper.starts_with("RUN_PUSHOVER:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let pat = if arg.contains("UNI") {
                    crate::core::pushover::LateralLoadPattern::UniformMass
                } else if arg.contains("TRI") {
                    crate::core::pushover::LateralLoadPattern::InvertedTriangular
                } else {
                    crate::core::pushover::LateralLoadPattern::FirstModeModal
                };
                directives.push(GeminiDirective::RunPushover(pat));
            } else if upper == "RUN_BLAST" || upper.starts_with("RUN_BLAST:") {
                let mut sp = upper
                    .split_once(':')
                    .map(|(_, r)| r)
                    .unwrap_or("")
                    .split([',', ':'])
                    .map(|s| s.trim());
                let mass_kg = sp
                    .next()
                    .and_then(|s| s.trim_end_matches("KG").parse::<f64>().ok())
                    .unwrap_or(250.0)
                    .clamp(10.0, 5_000.0);
                let standoff_m = sp
                    .next()
                    .and_then(|s| s.trim_end_matches('M').parse::<f64>().ok())
                    .unwrap_or(12.0)
                    .clamp(3.0, 120.0);
                directives.push(GeminiDirective::RunBlast { mass_kg, standoff_m });
            } else if upper == "RUN_FIRE" || upper.starts_with("RUN_FIRE:") {
                let mut sp = upper
                    .split_once(':')
                    .map(|(_, r)| r)
                    .unwrap_or("")
                    .split([',', ':'])
                    .map(|s| s.trim());
                let minutes = sp
                    .next()
                    .and_then(|s| s.trim_end_matches("MIN").parse::<f64>().ok())
                    .unwrap_or(90.0)
                    .clamp(0.0, 180.0);
                let story = sp
                    .next()
                    .and_then(|s| s.trim_start_matches('L').parse::<usize>().ok())
                    .map(|n| n.saturating_sub(1));
                directives.push(GeminiDirective::RunFire { minutes, story });
            } else if upper == "TOGGLE_EXTREME_3D" {
                directives.push(GeminiDirective::ToggleExtreme3d);
            } else if upper == "EXPORT_EXTREME_ANNEX" {
                directives.push(GeminiDirective::ExportExtremeAnnex);
            } else if upper == "RUN_ISOLATION" || upper.starts_with("RUN_ISOLATION:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let iso = if arg.contains("FPS") {
                    crate::core::isolation::IsolatorType::FrictionPendulum
                } else if arg.contains("FVD") {
                    crate::core::isolation::IsolatorType::FluidViscousDamper
                } else if arg.contains("HDRB") {
                    crate::core::isolation::IsolatorType::HighDampingRubberBearing
                } else {
                    crate::core::isolation::IsolatorType::LeadRubberBearing
                };
                directives.push(GeminiDirective::RunIsolation(iso));
            } else if upper == "TOGGLE_ISOLATION_3D" {
                directives.push(GeminiDirective::ToggleIsolation3d);
            } else if upper == "EXPORT_ISOLATION_ANNEX" {
                directives.push(GeminiDirective::ExportIsolationAnnex);
            } else if upper == "RUN_WIND" || upper.starts_with("RUN_WIND:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut speed_ms = None;
                let mut exposure = None;
                let mut azimuth_deg = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok == "B" || tok == "EXPOSUREB" || tok == "EXPOSURE_B" {
                        exposure = Some(crate::core::wind::ExposureCategory::ExposureB);
                    } else if tok == "C" || tok == "EXPOSUREC" || tok == "EXPOSURE_C" {
                        exposure = Some(crate::core::wind::ExposureCategory::ExposureC);
                    } else if tok == "D" || tok == "EXPOSURED" || tok == "EXPOSURE_D" {
                        exposure = Some(crate::core::wind::ExposureCategory::ExposureD);
                    } else if let Ok(v) = tok.parse::<f64>() {
                        if speed_ms.is_none() {
                            speed_ms = Some(v.clamp(20.0, 90.0));
                        } else if azimuth_deg.is_none() {
                            azimuth_deg = Some(v.rem_euclid(360.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunWind {
                    speed_ms,
                    exposure,
                    azimuth_deg,
                });
            } else if upper == "TOGGLE_WIND_3D" {
                directives.push(GeminiDirective::ToggleWind3d);
            } else if upper == "EXPORT_WIND_ANNEX" {
                directives.push(GeminiDirective::ExportWindAnnex);
            } else if upper == "RUN_SHEAR_WALL" || upper.starts_with("RUN_SHEAR_WALL:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut sp = arg.split(':').filter(|s| !s.is_empty());
                let tw_mm = sp.next().and_then(|s| s.parse::<f64>().ok()).map(|v| v.clamp(200.0, 800.0));
                let fc_mpa = sp.next().and_then(|s| s.parse::<f64>().ok()).map(|v| v.clamp(25.0, 70.0));
                let drift_ratio = sp.next().and_then(|s| s.parse::<f64>().ok()).map(|v| v.clamp(0.005, 0.030));
                directives.push(GeminiDirective::RunShearWall {
                    tw_mm,
                    fc_mpa,
                    drift_ratio,
                });
            } else if upper == "TOGGLE_SHEAR_WALL_3D" {
                directives.push(GeminiDirective::ToggleShearWall3d);
            } else if upper == "EXPORT_SHEAR_WALL_ANNEX" {
                directives.push(GeminiDirective::ExportShearWallAnnex);
            } else if upper == "RUN_CONNECTION" || upper.starts_with("RUN_CONNECTION:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut conn_type = None;
                let mut bolt_dia_mm = None;
                let mut plate_thick_mm = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("SHEAR") || tok == "TAB" {
                        conn_type = Some(crate::core::connection::ConnectionType::ShearTabSinglePlate);
                    } else if tok.contains("ENDPLATE") || tok == "4E" || tok == "8ES" {
                        conn_type = Some(crate::core::connection::ConnectionType::ExtendedEndPlate4E);
                    } else if let Ok(v) = tok.parse::<f64>() {
                        if bolt_dia_mm.is_none() {
                            bolt_dia_mm = Some(v.clamp(16.0, 36.0));
                        } else if plate_thick_mm.is_none() {
                            plate_thick_mm = Some(v.clamp(10.0, 50.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunConnection {
                    conn_type,
                    bolt_dia_mm,
                    plate_thick_mm,
                });
            } else if upper == "TOGGLE_CONNECTION_3D" {
                directives.push(GeminiDirective::ToggleConnection3d);
            } else if upper == "EXPORT_CONNECTION_ANNEX" {
                directives.push(GeminiDirective::ExportConnectionAnnex);
            } else if upper == "RUN_PRESTRESS" || upper.starts_with("RUN_PRESTRESS:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut profile = None;
                let mut num_strands = None;
                let mut fc_mpa = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("HARP") {
                        profile = Some(crate::core::prestressed_concrete::TendonProfileKind::HarpedTwoPoint);
                    } else if tok.contains("STRAIGHT") {
                        profile = Some(crate::core::prestressed_concrete::TendonProfileKind::StraightEccentric);
                    } else if tok.contains("PARA") {
                        profile = Some(crate::core::prestressed_concrete::TendonProfileKind::Parabolic);
                    } else if let Ok(v) = tok.parse::<f64>() {
                        if num_strands.is_none() && v <= 64.0 && v >= 4.0 && (v.fract() == 0.0) && v <= 30.0 {
                            num_strands = Some(v.round() as usize);
                        } else if num_strands.is_none() {
                            num_strands = Some((v.round() as usize).clamp(4, 64));
                        } else if fc_mpa.is_none() {
                            fc_mpa = Some(v.clamp(30.0, 80.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunPrestress {
                    profile,
                    num_strands,
                    fc_mpa,
                });
            } else if upper == "TOGGLE_PRESTRESS_3D" {
                directives.push(GeminiDirective::TogglePrestress3d);
            } else if upper == "EXPORT_PRESTRESS_ANNEX" {
                directives.push(GeminiDirective::ExportPrestressAnnex);
            } else if upper == "RUN_COMPOSITE" || upper.starts_with("RUN_COMPOSITE:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut studs = None;
                let mut orientation = None;
                let mut unshored = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("PARA") {
                        orientation = Some(crate::core::composite::DeckOrientation::Parallel);
                    } else if tok.contains("PERP") {
                        orientation = Some(crate::core::composite::DeckOrientation::Perpendicular);
                    } else if tok == "SHORED" {
                        unshored = Some(false);
                    } else if tok == "UNSHORED" {
                        unshored = Some(true);
                    } else if let Ok(v) = tok.parse::<usize>() {
                        studs = Some(v.clamp(12, 160));
                    }
                }
                directives.push(GeminiDirective::RunComposite {
                    studs,
                    orientation,
                    unshored,
                });
            } else if upper == "TOGGLE_COMPOSITE_3D" {
                directives.push(GeminiDirective::ToggleComposite3d);
            } else if upper == "EXPORT_COMPOSITE_ANNEX" {
                directives.push(GeminiDirective::ExportCompositeAnnex);
            } else if upper == "RUN_RELIABILITY" || upper.starts_with("RUN_RELIABILITY:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut method = None;
                let mut target_beta = None;
                let mut limit_state = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("FORM") {
                        method = Some(crate::core::reliability_studio::ReliabilityMethod::FormHasoferLind);
                    } else if tok.contains("SORM") {
                        method = Some(crate::core::reliability_studio::ReliabilityMethod::SormBreitung);
                    } else if tok.contains("FOSM") {
                        method = Some(crate::core::reliability_studio::ReliabilityMethod::FosmLogNormal);
                    } else if tok.contains("FLEX") {
                        limit_state = Some(crate::core::reliability_studio::LimitStateKind::FlexurePlastic);
                    } else if tok.contains("COL") || tok.contains("AXIAL") {
                        limit_state = Some(crate::core::reliability_studio::LimitStateKind::AxialColumn);
                    } else if tok.contains("DRIFT") {
                        limit_state = Some(crate::core::reliability_studio::LimitStateKind::InterstoryDrift);
                    } else if tok.contains("SHEAR") {
                        limit_state = Some(crate::core::reliability_studio::LimitStateKind::ShearBrittle);
                    } else if let Ok(b) = tok.parse::<f64>() {
                        target_beta = Some(b.clamp(2.0, 5.5));
                    }
                }
                directives.push(GeminiDirective::RunReliability {
                    method,
                    target_beta,
                    limit_state,
                });
            } else if upper == "TOGGLE_RELIABILITY_3D" {
                directives.push(GeminiDirective::ToggleReliability3d);
            } else if upper == "EXPORT_RELIABILITY_ANNEX" {
                directives.push(GeminiDirective::ExportReliabilityAnnex);
            } else if upper == "RUN_FOUNDATION" || upper.starts_with("RUN_FOUNDATION:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut soil_type = None;
                let mut piles_x = None;
                let mut piles_y = None;
                let mut pile_length_m = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("SOFT") {
                        soil_type = Some(crate::core::geotech::SoilType::SoftClay);
                    } else if tok.contains("STIFF") {
                        soil_type = Some(crate::core::geotech::SoilType::StiffClay);
                    } else if tok.contains("LOOSE") {
                        soil_type = Some(crate::core::geotech::SoilType::LooseSand);
                    } else if tok.contains("DENSE") {
                        soil_type = Some(crate::core::geotech::SoilType::DenseSand);
                    } else if tok.contains("ROCK") || tok.contains("BED") {
                        soil_type = Some(crate::core::geotech::SoilType::Bedrock);
                    } else if let Some((lx, ly)) = tok.split_once('X') {
                        if let (Ok(nx), Ok(ny)) = (lx.parse::<usize>(), ly.parse::<usize>()) {
                            piles_x = Some(nx.clamp(1, 5));
                            piles_y = Some(ny.clamp(1, 5));
                        }
                    } else if let Ok(len_m) = tok.trim_end_matches('M').parse::<f64>() {
                        pile_length_m = Some(len_m.clamp(6.0, 48.0));
                    }
                }
                directives.push(GeminiDirective::RunFoundation {
                    soil_type,
                    piles_x,
                    piles_y,
                    pile_length_m,
                });
            } else if upper == "TOGGLE_FOUNDATION_3D" {
                directives.push(GeminiDirective::ToggleFoundation3d);
            } else if upper == "EXPORT_FOUNDATION_ANNEX" {
                directives.push(GeminiDirective::ExportFoundationAnnex);
            } else if upper == "RUN_CONSTRUCTION_LCA" || upper.starts_with("RUN_CONSTRUCTION_LCA:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut active_day = None;
                let mut steel_route = None;
                let mut concrete_mix = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("DRI") || tok.contains("H2") {
                        steel_route = Some(
                            crate::core::construction_lca_studio::SteelSmeltingRoute::GreenHydrogenDri,
                        );
                    } else if tok.contains("EAF") {
                        steel_route =
                            Some(crate::core::construction_lca_studio::SteelSmeltingRoute::EafRecycled);
                    } else if tok.contains("BOF") {
                        steel_route = Some(
                            crate::core::construction_lca_studio::SteelSmeltingRoute::BfBofStandard,
                        );
                    } else if tok.contains("GEO") {
                        concrete_mix = Some(
                            crate::core::construction_lca_studio::ConcreteMixGrade::GeopolymerGreen,
                        );
                    } else if tok.contains("GGBS") {
                        concrete_mix = Some(
                            crate::core::construction_lca_studio::ConcreteMixGrade::Ggbs30LowCarbon,
                        );
                    } else if tok.contains("OPC") {
                        concrete_mix = Some(
                            crate::core::construction_lca_studio::ConcreteMixGrade::OpcStandard,
                        );
                    } else if let Ok(day) = tok.trim_start_matches("DAY").parse::<usize>() {
                        active_day = Some(day.min(540));
                    }
                }
                directives.push(GeminiDirective::RunConstructionLca {
                    active_day,
                    steel_route,
                    concrete_mix,
                });
            } else if upper == "TOGGLE_CONSTRUCTION_3D" {
                directives.push(GeminiDirective::ToggleConstruction3d);
            } else if upper == "EXPORT_CONSTRUCTION_ANNEX" {
                directives.push(GeminiDirective::ExportConstructionAnnex);
            } else if upper == "EXPORT_MASTER_DOSSIER_INDEX" {
                directives.push(GeminiDirective::ExportMasterDossierIndex);
            } else if upper == "RUN_SITE_ZONING" || upper.starts_with("RUN_SITE_ZONING:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut preset = None;
                let mut kdb_pct = None;
                let mut klb_far = None;
                let mut max_height_m = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("CBD") || tok.contains("COMM") {
                        preset = Some(crate::core::zoning_agent::ZoningDistrictPreset::CommercialCbd);
                    } else if tok.contains("MIX") {
                        preset = Some(crate::core::zoning_agent::ZoningDistrictPreset::MixedUseUrban);
                    } else if tok.contains("RES") {
                        preset = Some(
                            crate::core::zoning_agent::ZoningDistrictPreset::ResidentialHighDensity,
                        );
                    } else if tok.contains("INST") {
                        preset = Some(
                            crate::core::zoning_agent::ZoningDistrictPreset::MidRiseInstitutional,
                        );
                    } else if tok.contains("SUB") || tok.contains("LOW") {
                        preset =
                            Some(crate::core::zoning_agent::ZoningDistrictPreset::LowRiseSuburban);
                    } else if let Some(val) = tok.strip_prefix("KDB").or_else(|| tok.strip_prefix("BCR")) {
                        if let Ok(v) = val.parse::<f64>() {
                            kdb_pct = Some(v.clamp(10.0, 90.0));
                        }
                    } else if let Some(val) = tok.strip_prefix("KLB").or_else(|| tok.strip_prefix("FAR")) {
                        if let Ok(v) = val.parse::<f64>() {
                            klb_far = Some(v.clamp(0.4, 24.0));
                        }
                    } else if let Some(val) = tok.strip_prefix("H").or_else(|| tok.strip_prefix("MAXH")) {
                        if let Ok(v) = val.trim_end_matches('M').parse::<f64>() {
                            max_height_m = Some(v.clamp(4.0, 350.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunSiteZoning {
                    preset,
                    kdb_pct,
                    klb_far,
                    max_height_m,
                });
            } else if upper == "TOGGLE_ZONING_3D" {
                directives.push(GeminiDirective::ToggleZoning3d);
            } else if upper == "EXPORT_ZONING_IFCX" {
                directives.push(GeminiDirective::ExportZoningIfcx);
            } else if upper == "RUN_SPATIAL_PROGRAM" || upper.starts_with("RUN_SPATIAL_PROGRAM:") {
                let arg = upper.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
                let mut typology = None;
                let mut circulation_pct = None;
                let mut core_pct = None;
                for tok in arg.split(':').map(str::trim).filter(|s| !s.is_empty()) {
                    if tok.contains("MIX") {
                        typology = Some(crate::core::program_agent::BuildingTypologyPreset::MixedUseTower);
                    } else if tok.contains("OFF") {
                        typology = Some(crate::core::program_agent::BuildingTypologyPreset::OfficeHeadquarters);
                    } else if tok.contains("RES") || tok.contains("APT") {
                        typology = Some(crate::core::program_agent::BuildingTypologyPreset::ResidentialApartment);
                    } else if tok.contains("HOSP") || tok.contains("CLIN") {
                        typology = Some(crate::core::program_agent::BuildingTypologyPreset::HealthcareHospital);
                    } else if tok.contains("CAMP") || tok.contains("UNIV") {
                        typology = Some(crate::core::program_agent::BuildingTypologyPreset::UniversityCampus);
                    } else if let Some(val) = tok.strip_prefix("CIRC") {
                        if let Ok(v) = val.parse::<f64>() {
                            circulation_pct = Some(v.clamp(5.0, 40.0));
                        }
                    } else if let Some(val) = tok.strip_prefix("CORE") {
                        if let Ok(v) = val.parse::<f64>() {
                            core_pct = Some(v.clamp(6.0, 30.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunSpatialProgram {
                    typology,
                    circulation_pct,
                    core_pct,
                });
            } else if upper == "TOGGLE_PROGRAM_3D" {
                directives.push(GeminiDirective::ToggleProgram3d);
            } else if upper == "EXPORT_PROGRAM_IFCX" {
                directives.push(GeminiDirective::ExportProgramIfcx);
            } else if let Some(rest) = upper.strip_prefix("RUN_MASSING_STUDY") {
                let tok = rest.trim_start_matches(':').trim();
                let archetype = if tok.contains("COURT") {
                    Some(crate::core::massing_agent::MassingArchetype::CourtyardBlock)
                } else if tok.contains("BAR") || tok.contains("SLAB") {
                    Some(crate::core::massing_agent::MassingArchetype::LinearSlabBar)
                } else if tok.contains("STEP") || tok.contains("TERR") {
                    Some(crate::core::massing_agent::MassingArchetype::SteppedTerrace)
                } else if tok.contains("POD") || tok.contains("TOW") {
                    Some(crate::core::massing_agent::MassingArchetype::PodiumTower)
                } else {
                    None
                };
                directives.push(GeminiDirective::RunMassingStudy {
                    archetype,
                    bay_m: None,
                });
            } else if upper == "ADOPT_MASSING_TO_BIM" {
                directives.push(GeminiDirective::AdoptMassingToBim { archetype: None });
            } else if upper == "TOGGLE_MASSING_3D" {
                directives.push(GeminiDirective::ToggleMassing3d);
            } else if upper == "EXPORT_MASSING_IFCX" {
                directives.push(GeminiDirective::ExportMassingIfcx);
            } else if let Some(rest) = upper.strip_prefix("RUN_DESIGN_PIPELINE:") {
                let raw_tail = tag[20..].trim();
                let brief = if raw_tail.is_empty() {
                    rest.trim().to_string()
                } else {
                    raw_tail.to_string()
                };
                directives.push(GeminiDirective::RunDesignPipeline { prompt: brief });
            } else if upper == "EXPORT_FEASIBILITY_S115" {
                directives.push(GeminiDirective::ExportFeasibilityS115);
            } else if upper == "EXPORT_DESIGN_IFCX" {
                directives.push(GeminiDirective::ExportDesignIfcx);
            } else if let Some(rest) = upper.strip_prefix("RUN_SOLAR_OTTV") {
                let tail = rest.trim_start_matches(':').trim();
                let mut glazing = None;
                let mut shading = None;
                let mut wwr_pct = None;
                let mut hour_local = None;
                for tok in tail.split(|c| c == ',' || c == ';').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                    if tok.contains("CLEAR") {
                        glazing = Some(crate::core::solar_envelope::GlazingPerformancePreset::ClearSingle);
                    } else if tok.contains("TINT") {
                        glazing = Some(crate::core::solar_envelope::GlazingPerformancePreset::TintedDouble);
                    } else if tok.contains("LOWE") || tok.contains("LOW-E") || tok.contains("LOW_E") {
                        glazing = Some(crate::core::solar_envelope::GlazingPerformancePreset::LowESpectrallySelective);
                    } else if tok.contains("TRIPLE") {
                        glazing = Some(crate::core::solar_envelope::GlazingPerformancePreset::TripleHighPerf);
                    } else if tok.contains("OVERHANG") {
                        shading = Some(crate::core::solar_envelope::SolarShadingStrategy::HorizontalOverhang);
                    } else if tok.contains("FIN") {
                        shading = Some(crate::core::solar_envelope::SolarShadingStrategy::VerticalFins);
                    } else if tok.contains("LOUV") || tok.contains("EGG") {
                        shading = Some(crate::core::solar_envelope::SolarShadingStrategy::EggCrateLouvers);
                    } else if tok.contains("UNSHADED") || tok == "NONE" {
                        shading = Some(crate::core::solar_envelope::SolarShadingStrategy::None);
                    } else if let Some(val) = tok.strip_prefix("WWR") {
                        if let Ok(v) = val.parse::<f64>() {
                            wwr_pct = Some(v.clamp(10.0, 90.0));
                        }
                    } else if let Some(val) = tok.strip_prefix("HR").or_else(|| tok.strip_prefix("H")) {
                        if let Ok(v) = val.parse::<f64>() {
                            hour_local = Some(v.clamp(6.0, 18.0));
                        }
                    }
                }
                directives.push(GeminiDirective::RunSolarEnvelope {
                    glazing,
                    shading,
                    wwr_pct,
                    hour_local,
                });
            } else if upper == "TOGGLE_SOLAR_3D" {
                directives.push(GeminiDirective::ToggleSolar3d);
            } else if upper == "EXPORT_SOLAR_IFCX" {
                directives.push(GeminiDirective::ExportSolarIfcx);
            } else if let Some(rest) = upper.strip_prefix("RUN_DAYLIGHT") {
                let tail = rest.trim_start_matches(':').trim();
                let mut palette = None;
                let mut typology = None;
                let mut vlt = None;
                for tok in tail.split(|c| c == ',' || c == ';').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                    if tok.contains("MINIMAL") {
                        palette = Some(crate::core::daylight_interior::InteriorFinishPalette::MinimalistDaylight);
                    } else if tok.contains("TIMB") || tok.contains("EXEC") {
                        palette = Some(crate::core::daylight_interior::InteriorFinishPalette::ExecutiveWarmTimber);
                    } else if tok.contains("CONC") || tok.contains("LOFT") {
                        palette = Some(crate::core::daylight_interior::InteriorFinishPalette::IndustrialExposedConcrete);
                    } else if tok.contains("CLEAN") || tok.contains("HEALTH") {
                        palette = Some(crate::core::daylight_interior::InteriorFinishPalette::HealthcareCleanroom);
                    } else if tok.contains("OFF") {
                        typology = Some(crate::core::daylight_interior::InteriorSpaceTypology::OpenOffice);
                    } else if tok.contains("CLASS") {
                        typology = Some(crate::core::daylight_interior::InteriorSpaceTypology::Classroom);
                    } else if tok.contains("WARD") || tok.contains("HOSP") {
                        typology = Some(crate::core::daylight_interior::InteriorSpaceTypology::HealthcareWard);
                    } else if tok.contains("RETAIL") || tok.contains("SHOW") {
                        typology = Some(crate::core::daylight_interior::InteriorSpaceTypology::RetailShowroom);
                    } else if tok.contains("RES") || tok.contains("SUITE") {
                        typology = Some(crate::core::daylight_interior::InteriorSpaceTypology::ResidentialSuite);
                    } else if let Some(val) = tok.strip_prefix("VLT") {
                        if let Ok(v) = val.parse::<f64>() {
                            let scaled = if v > 1.0 { v / 100.0 } else { v };
                            vlt = Some(scaled.clamp(0.20, 0.88));
                        }
                    }
                }
                directives.push(GeminiDirective::RunDaylightInterior { palette, typology, vlt });
            } else if upper == "TOGGLE_DAYLIGHT_3D" {
                directives.push(GeminiDirective::ToggleDaylight3d);
            } else if upper == "EXPORT_DAYLIGHT_IFCX" {
                directives.push(GeminiDirective::ExportDaylightIfcx);
            } else if let Some(rest) = upper.strip_prefix("INJECT_SHM_FAULT:") {
                let mut sp = rest.split(':').map(|s| s.trim());
                let scenario = sp.next().unwrap_or("soft_story").to_ascii_lowercase();
                let severity_pct = sp
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(75.0)
                    .clamp(0.0, 100.0);
                let story = sp
                    .next()
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1)
                    .max(1);
                directives.push(GeminiDirective::InjectShmFault {
                    scenario,
                    severity_pct,
                    story,
                });
            }
            cursor = &after_start[end + 2..];
        } else {
            clean.push_str("[[");
            cursor = after_start;
        }
    }
    clean.push_str(cursor);
    (clean.trim().to_string(), directives)
}

/// Compact Antigravity-style execution trace chip displayed above the AI Command Bar.
#[derive(Debug, Clone)]
pub struct AgentTraceChip {
    pub label: String,
    pub ok: bool,
}

/// Declarative specification for a `/` command in the unified Command Palette.
#[derive(Debug, Clone, Copy)]
pub struct SlashCommandSpec {
    pub cmd: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub icon: AppIcon,
}

/// Full `/` slash command catalog keeping every EigenGraph capability reachable without chrome.
pub const SLASH_COMMANDS: &[SlashCommandSpec] = &[
    SlashCommandSpec {
        cmd: "/earth",
        category: "Canvas",
        description: "Focus 3D Earth Globe (`/earth full` for complete planet overview)",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/basemap",
        category: "Canvas",
        description: "Switch Real Earth basemap (satellite | hybrid | map | topo | vector)",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/dem-3d",
        category: "Canvas",
        description: "Toggle live 3D DEM terrain, set relief scale (`/dem-3d 1.5`), or extract site TIN (`/dem-3d tin`)",
        icon: AppIcon::Mountain,
    },
    SlashCommandSpec {
        cmd: "/osm-3d",
        category: "Canvas",
        description: "Toggle live 3D OSM buildings/roads/waterways (`/osm-3d on|off|buildings|roads|water|clear`)",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/earth-cache",
        category: "Canvas",
        description: "Inspect or clear persistent Real Earth tile cache (`/earth-cache [status|clear]`)",
        icon: AppIcon::Database,
    },
    SlashCommandSpec {
        cmd: "/contours",
        category: "Canvas",
        description: "Toggle live DEM topographic contours or set interval (`/contours [on|off|1|2|5|10]`)",
        icon: AppIcon::Mountain,
    },
    SlashCommandSpec {
        cmd: "/slope-map",
        category: "Canvas",
        description: "Toggle SNI 8460 DEM slope-steepness hazard lens (`/slope-map [on|off]`)",
        icon: AppIcon::AlertTriangle,
    },
    SlashCommandSpec {
        cmd: "/terrain-profile",
        category: "Canvas",
        description: "Show cut/fill terrain elevation section profile (`/terrain-profile [on|off|parcel|<m>|clear]`)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/site-parcel",
        category: "Canvas",
        description: "Pick/set project lot on Real Earth (`/site-parcel [pick|30x25@15|osm|grade [elev]|setback <m>|clear]`)",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/compass",
        category: "Canvas",
        description: "Control 3D ViewCube / camera orientation (`/viewcube [north|top|2d|3d|front|back|left|right|iso|home|tilt <deg>|heading <deg>]`)",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/drainage",
        category: "Site",
        description: "Compute D8 DEM surface drainage flow paths, ponding sinks & peak runoff (`/drainage [on|off|rain <mm/h>|clear]`)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/view2d",
        category: "Canvas",
        description: "Switch to dedicated pure-vector 2D Plan/Elevation/Section sheet (`/view2d [earth|plan [lvl]|elev s|n|e|w|sec x|y [m]|align [on|off]|edit <w> [d]|svg|pack|fit]`)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/site-frame",
        category: "Modeling",
        description: "Generate parcel-aligned site frame (`/site-frame [stories] [bay_m] [rc|dual|steel] [b1|b2] [axis]`)",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/site-shadow",
        category: "Canvas",
        description: "Drive live surrounding OSM shadow study (`/site-shadow [08|12|16|play|stop|on|off]`)",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/solve-audit",
        category: "Analysis",
        description: "1-click Site->Frame->Solve->Code Audit, Multi-Code Switcher & Pareto 3x (`/solve-audit [run|trace|fix|code <sni|asce|ec>|pareto [cost|carbon|margin]|ll <kPa>|sdl <kPa>|r <val>|ie <val>|fc <MPa>|ig-col <k>|ig-beam <k>|pin on|off]`)",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/site-sheets",
        category: "Export",
        description: "Preview or export pure-vector A3 S-200..S-205 sheets stamped with real site parcel, North arrow & OSM neighbors (`/site-sheets [preview|export]`)",
        icon: AppIcon::Clipboard,
    },
    SlashCommandSpec {
        cmd: "/landscape",
        category: "Canvas",
        description: "Load realistic tropical Bay, Beach & Volcano coastal landscape",
        icon: AppIcon::Mountain,
    },
    SlashCommandSpec {
        cmd: "/bay",
        category: "Canvas",
        description: "Switch terrain to Archipelago Bay & Volcanic Peak with ocean waves",
        icon: AppIcon::Mountain,
    },
    SlashCommandSpec {
        cmd: "/fjord",
        category: "Canvas",
        description: "Switch terrain to Alpine Fjord River Valley & Cliffs",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/island",
        category: "Canvas",
        description: "Switch terrain to Coastal Island Harbor Metropolis",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/raise",
        category: "Terraform",
        description: "Activate 3D Terrain Raise sculpting brush (/sculpt)",
        icon: AppIcon::Mountain,
    },
    SlashCommandSpec {
        cmd: "/lower",
        category: "Terraform",
        description: "Activate 3D Terrain Excavate Lower sculpting brush",
        icon: AppIcon::ArrowDown,
    },
    SlashCommandSpec {
        cmd: "/flatten",
        category: "Terraform",
        description: "Activate 3D Pad Flatten brush (optional target elevation in m)",
        icon: AppIcon::Slab,
    },
    SlashCommandSpec {
        cmd: "/smooth",
        category: "Terraform",
        description: "Activate 3D Slope Smooth sculpting brush",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/carve",
        category: "Terraform",
        description: "Activate Carve Sea / River Channel brush below water datum",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/sealevel",
        category: "Terraform",
        description: "Adjust coastal sea level elevation datum (e.g. /sealevel 1.5)",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/sculpt-ifcx",
        category: "Terraform",
        description: "Export sculpted IfcSite topography & cut/fill balance to .ifcx",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/road-curve",
        category: "Roads",
        description: "Activate 3-click Cities: Skylines II curved Bézier road tool",
        icon: AppIcon::ArcCurve,
    },
    SlashCommandSpec {
        cmd: "/road-straight",
        category: "Roads",
        description: "Activate 2-click straight terrain-following road tool",
        icon: AppIcon::LineSeg,
    },
    SlashCommandSpec {
        cmd: "/bridge-curve",
        category: "Roads",
        description: "Activate elevated curved IfcBridge & cable-stayed span tool",
        icon: AppIcon::BridgeSpan,
    },
    SlashCommandSpec {
        cmd: "/road-demo",
        category: "Roads",
        description: "Synthesize curved coastal highway + cable-stayed bay auto-bridge demo",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/zone-res",
        category: "Zoning",
        description: "Equip Road-Snapped Residential Parcel Zoning Brush",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/zone-com",
        category: "Zoning",
        description: "Equip Road-Snapped Commercial Tower Zoning Brush",
        icon: AppIcon::BoxPackage,
    },
    SlashCommandSpec {
        cmd: "/zone-ind",
        category: "Zoning",
        description: "Equip Road-Snapped Industrial Facility Zoning Brush",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/zone-park",
        category: "Zoning",
        description: "Equip Urban Park & Pocket Greenery Zoning Brush",
        icon: AppIcon::Trees,
    },
    SlashCommandSpec {
        cmd: "/auto-zone",
        category: "Zoning",
        description: "Auto-populate road-snapped parcels & procedural IfcBuildings along streets",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/density",
        category: "Zoning",
        description: "Cycle or set zone density (low, med, high)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/living-city",
        category: "Ambience",
        description: "Synthesize full living coastal bay city + cable-stayed bridge + traffic + forests",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/forests",
        category: "Ambience",
        description: "Toggle procedural biome hillside forests",
        icon: AppIcon::Trees,
    },
    SlashCommandSpec {
        cmd: "/traffic",
        category: "Ambience",
        description: "Toggle animated bidirectional 3D vehicle traffic & headlights",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/shadows",
        category: "Ambience",
        description: "Toggle dynamic astronomical sun-azimuth cast shadows",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/time",
        category: "Ambience",
        description: "Cycle solar time of day (Morning -> Noon -> Golden Dusk -> Night Twin)",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/sun",
        category: "Ambience",
        description: "Set real-time sun azimuth & altitude (`/sun <az> [alt]` | `morning|noon|dusk|night|auto`)",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/glaze",
        category: "Ambience",
        description: "Tune WebGPU PBR glazing reflectivity & sky dome IBL (`/glaze <refl> [sky]` | `reset`)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/cam",
        category: "Ambience",
        description: "Save, list, load, or delete 3D camera viewpoint presets (`/cam save|load|list|delete`)",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/outlines",
        category: "View",
        description: "Toggle or set WebGPU architectural edge/crease outlines [on|off|0.0..1.0]",
        icon: AppIcon::Wireframe,
    },
    SlashCommandSpec {
        cmd: "/timelapse",
        category: "View",
        description: "Animate real-time 06:00-18:00 sun-path timelapse with PCF shadows [on|off|speed <hrs/s>]",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/tour",
        category: "View",
        description: "Start or stop smooth camera flythrough tour across saved views [start|stop|speed <sec>]",
        icon: AppIcon::Play,
    },
    SlashCommandSpec {
        cmd: "/export-city",
        category: "Ambience",
        description: "Export unified Living City IFCX bundle (roads, bridges, zones, buildings & terrain)",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/section",
        category: "Modeling",
        description: "Control WebGPU 3D Section Box & Face Handles (`on|off|fit|cage|reset|site|z <m>`)",
        icon: AppIcon::SectionCut,
    },
    SlashCommandSpec {
        cmd: "/level-cut",
        category: "Modeling",
        description: "Toggle Active Level Cut Plane (optional elevation in meters, e.g. `/level-cut 4.5`)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/section-reset",
        category: "Modeling",
        description: "Reset and disable 3D Section Box and Level Cut Plane",
        icon: AppIcon::ZoomFit,
    },
    SlashCommandSpec {
        cmd: "/model",
        category: "AI",
        description: "Show or switch active AI model (`eigenthink`, `eigenai`, or `reset`)",
        icon: AppIcon::Bot,
    },
    SlashCommandSpec {
        cmd: "/eigenthink",
        category: "AI",
        description: "Inspect EigenThink 4B status or switch weights (`/eigenthink weights r2|finetuned|reset|<url>`)",
        icon: AppIcon::Bot,
    },
    SlashCommandSpec {
        cmd: "/webllm",
        category: "AI",
        description: "Open Settings EigenThink panel & inspect local WebGPU Qwen 3.5 4B status",
        icon: AppIcon::Bot,
    },
    SlashCommandSpec {
        cmd: "/webllm-load",
        category: "AI",
        description: "Load built-in EigenThink (Qwen 3.5 4B) into browser WebGPU VRAM",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/webllm-unload",
        category: "AI",
        description: "Unload EigenThink worker to free browser WebGPU VRAM",
        icon: AppIcon::Close,
    },
    SlashCommandSpec {
        cmd: "/ifcxql",
        category: "IFCX",
        description: "Execute deterministic IFCXQL graph query (e.g. `/ifcxql class:IfcColumn`)",
        icon: AppIcon::Search,
    },
    SlashCommandSpec {
        cmd: "/island-height",
        category: "Workspace",
        description: "Toggle Dynamic Island between Low-Profile Horizontal Slide & Tall height",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/real-earth",
        category: "GIS",
        description: "Search real-world address or lat,lon and stream DEM contours + OSM buildings/roads",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/load-site",
        category: "GIS",
        description: "Stream real-world DEM elevation contours & OSM buildings/roads at current Earth center",
        icon: AppIcon::MapPin,
    },
    SlashCommandSpec {
        cmd: "/replace-osm",
        category: "Earth",
        description: "Replace largest OSM building footprint with Architectural LOD 400 BIM + Auto-Grade Cut/Fill pad",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/fusion-3d",
        category: "Analysis",
        description: "Toggle 3D WebGPU Eigen-Fusion 4-pillar gatekeeper/bottleneck/convergence overlay",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/fusion-svg",
        category: "Export",
        description: "Export Archival A3 Sheet S-119 Pure-Vector Eigen-Fusion Verification Proof (.svg)",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/autopilot",
        category: "Agent",
        description: "Run 4-stage EigenThink autonomous pipeline (Earth -> LOD 400 -> Eigen-Fusion -> Dossier S-119/S-000)",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/gizmo",
        category: "Modeling",
        description: "Toggle 3D WebGPU Direct Manipulation Gizmo or set snap step (e.g. /gizmo 250)",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/rebar-3d",
        category: "Modeling",
        description: "Toggle 3D WebGPU SNI 2847 rebar & confinement stirrup cages inside concrete members",
        icon: AppIcon::Column,
    },
    SlashCommandSpec {
        cmd: "/xray-concrete",
        category: "Modeling",
        description: "Toggle Concrete X-Ray Mode (translucent concrete shell over 3D steel rebar cages)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/rebar-bbs",
        category: "Export",
        description: "Audit SNI 2847 rebar ratios & export Archival A3 Sheet S-120 Bar Bending Schedule (.svg)",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/forces-s121",
        category: "Export",
        description: "Export Archival A3 Sheet S-121 Structural Force Diagrams & Support Reactions (.svg)",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/measure-ifcx",
        category: "Export",
        description: "Export pinned 3D measurement annotations as native IFCX overlay (.ifcx)",
        icon: AppIcon::MapPin,
    },
    SlashCommandSpec {
        cmd: "/bmd",
        category: "Analysis",
        description: "Toggle 3D WebGPU Bending Moment Diagram (BMD) ribbons [on|off|scale]",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/sfd",
        category: "Analysis",
        description: "Toggle 3D WebGPU Shear Force Diagram (SFD) ribbons [on|off|scale]",
        icon: AppIcon::ChartBar,
    },
    SlashCommandSpec {
        cmd: "/afd",
        category: "Analysis",
        description: "Toggle 3D WebGPU Axial Force Diagram (AFD) ribbons [on|off|scale]",
        icon: AppIcon::Column,
    },
    SlashCommandSpec {
        cmd: "/reactions",
        category: "Analysis",
        description: "Toggle 3D WebGPU Support Reaction Force Vectors [on|off|scale]",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/combo",
        category: "Analysis",
        description: "Switch SNI 1727 / ASCE 7 LRFD load combination [env|lc1|lc2|lc3|lc4|lc5|lc6]",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/loads",
        category: "Analysis",
        description: "Toggle 3D load arrows or add/clear custom loads [on|off|add point|add line|add area|clear|list]",
        icon: AppIcon::ArrowDown,
    },
    SlashCommandSpec {
        cmd: "/station",
        category: "Analysis",
        description: "Evaluate member internal force station [0..100|start|mid|end|peak]",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/datum",
        category: "Modeling",
        description: "3D Structural Grid Bubbles & Level Datum Overlay [on|off|add-x <m>|add-y <m>|move <lbl> <dm>]",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/level",
        category: "Modeling",
        description: "Manage parametric story levels & elevations [add [h_m]|set <idx> <elev_m>|shift <idx> <dm>]",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/drift",
        category: "Analysis",
        description: "SNI 1726 / ASCE 7 Story Drift, Torsion & Soft-Story Audit [on|off|overlay|cat2|cat3|cat4|cd <val>]",
        icon: AppIcon::Pulse,
    },
    SlashCommandSpec {
        cmd: "/slab-audit",
        category: "Analysis",
        description: "SNI 2847 / ACI 318 3D Slab Deflection, Crack-Width & Punching b0 Contours [on|off|deflection|crack|punching|l240|l360|fc <mpa>]",
        icon: AppIcon::Slab,
    },
    SlashCommandSpec {
        cmd: "/select",
        category: "Modeling",
        description: "Select multiple 3D BIM elements [all|columns|beams|walls|footings|slabs|clear]",
        icon: AppIcon::SelectArrow,
    },
    SlashCommandSpec {
        cmd: "/rotate",
        category: "Modeling",
        description: "Rotate selected BIM elements by degrees (e.g. /rotate 45)",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/mirror",
        category: "Modeling",
        description: "Mirror selected BIM elements across X, Y, or Grid (e.g. /mirror x copy)",
        icon: AppIcon::LinkChain,
    },
    SlashCommandSpec {
        cmd: "/split",
        category: "Modeling",
        description: "Split selected beam/run at ratio 0.1-0.9 (e.g. /split 0.5)",
        icon: AppIcon::Scissors,
    },
    SlashCommandSpec {
        cmd: "/brace",
        category: "Modeling",
        description: "Add structural diagonal X-brace or single brace (e.g. /brace x 0)",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/copy",
        category: "Modeling",
        description: "Copy selected BIM elements by XY offset in mm (/copy <dx_mm> [dy_mm])",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/move",
        category: "Modeling",
        description: "Move selected BIM elements by XY offset in mm (/move <dx_mm> [dy_mm])",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/array",
        category: "Modeling",
        description: "Parametric grid/story array (/array <nx> <dx_mm> [ny] [dy_mm] [stories])",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/delete-selected",
        category: "Modeling",
        description: "Delete all currently selected 3D BIM elements (1-turn atomic Undo)",
        icon: AppIcon::Trash,
    },
    SlashCommandSpec {
        cmd: "/tools",
        category: "AI",
        description: "List registered headless tools or toggle native Gemini function calling (`on`/`off`)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/mep",
        category: "MEP",
        description: "Open Building MEP Systems Studio & evaluate HVAC, Plumbing, Electrical & Fire",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/hvac",
        category: "MEP",
        description: "Evaluate ASHRAE HVAC cooling load & 3D supply duct trunks",
        icon: AppIcon::Wind,
    },
    SlashCommandSpec {
        cmd: "/plumbing",
        category: "MEP",
        description: "Evaluate IPC/Hunter domestic water & sanitary pipe sizing",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/sprinkler",
        category: "MEP",
        description: "Evaluate NFPA 13 fire sprinkler heads, pump & reserve tank",
        icon: AppIcon::Flame,
    },
    SlashCommandSpec {
        cmd: "/mep-3d",
        category: "MEP",
        description: "Toggle 3D Pure WebGPU Building MEP ducts, pipes, cable trays & risers",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/mep-ifcx",
        category: "MEP",
        description: "Export non-destructive eigengraph::mep::systems IFCX overlay",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/clash",
        category: "MEP",
        description: "Run unified 3D Structure x MEP x Openings clash detection & open BCF Guardrail",
        icon: AppIcon::AlertTriangle,
    },
    SlashCommandSpec {
        cmd: "/clash-3d",
        category: "MEP",
        description: "Toggle 3D Pure WebGPU Clash Beacons & overlap highlight prisms",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/clash-fix",
        category: "MEP",
        description: "Auto-resolve ceiling plenum drop to clear structural beam soffits",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/clash-ifcx",
        category: "MEP",
        description: "Export non-destructive eigengraph::coordination::clash_bcf IFCX overlay",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/bcf",
        category: "MEP",
        description: "Open BCF 2.1 Clash Issue Ledger inside Dynamic Island",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/s122",
        category: "Report",
        description: "Export Archival A3 Sheet S-122 Story Drift & Slab Punching Audit (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/s123",
        category: "Report",
        description: "Export Archival A3 Sheet S-123 Site-to-Code 11-Step Audit Trace (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/export-audit",
        category: "Report",
        description: "Export Site-to-Code 11-step structural audit trace [csv|json]",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/export-earthwork",
        category: "Report",
        description: "Export active site parcel & cut/fill earthwork balance [csv|json]",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/pin",
        category: "Collaborate",
        description: "Add, list, resolve, reopen, or export UUID-bound 3D BCF 2.1 Review Pins [add <title>|critical <title>|list|resolve <id>|reopen <id>|panel|bcf|xml|clear|ifcx]",
        icon: AppIcon::MapPin,
    },
    SlashCommandSpec {
        cmd: "/utilities",
        category: "GIS",
        description: "Evaluate Subsurface Urban Utilities (Water, Sewer/Storm, MV Power) & open drawer",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/water-net",
        category: "GIS",
        description: "Show & evaluate road-following potable water distribution mains",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/sewer-net",
        category: "GIS",
        description: "Show & evaluate gravity sanitary/stormwater drainage trunk sewers",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/power-grid",
        category: "GIS",
        description: "Show & evaluate 20kV underground medium-voltage power feeders",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/xray-util",
        category: "GIS",
        description: "Toggle WebGPU Underground X-Ray mode for buried urban utilities",
        icon: AppIcon::SectionCut,
    },
    SlashCommandSpec {
        cmd: "/utilities-ifcx",
        category: "GIS",
        description: "Export non-destructive eigengraph::gis::urban_utilities IFCX overlay",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/promote-bim",
        category: "GIS",
        description: "Promote procedural city parcel building into editable 6-DOF OpenBIM project",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/intersections",
        category: "GIS",
        description: "Detect Smart Road Intersections (4-Way, T-Junc, Roundabout) & HCM LOS",
        icon: AppIcon::NodesGraph,
    },
    SlashCommandSpec {
        cmd: "/roundabout",
        category: "GIS",
        description: "Toggle landscaped Modern Roundabouts at eligible city road intersections",
        icon: AppIcon::CircleShape,
    },
    SlashCommandSpec {
        cmd: "/intersections-ifcx",
        category: "GIS",
        description: "Export non-destructive eigengraph::gis::city_intersections IFCX overlay",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/iso",
        category: "Canvas",
        description: "Set Earth 3D camera to Isometric site tilt (42°)",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/top",
        category: "Canvas",
        description: "Set Earth 3D camera to Nadir top-down plan view (0°)",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/fit",
        category: "Canvas",
        description: "Fit Earth 3D camera to active BIM building or site",
        icon: AppIcon::ZoomFit,
    },
    SlashCommandSpec {
        cmd: "/portal 3x2 @6m 2floors",
        category: "Model",
        description: "Synthesize parametric multi-storey structural portal on Earth 3D",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/box 8x6",
        category: "Model",
        description: "Synthesize structural box enclosure with roof slab",
        icon: AppIcon::RectShape,
    },
    SlashCommandSpec {
        cmd: "/column",
        category: "Draft",
        description: "Activate 3D Column placement tool (shortcut C)",
        icon: AppIcon::Column,
    },
    SlashCommandSpec {
        cmd: "/beam",
        category: "Draft",
        description: "Activate 3D Beam placement tool (shortcut B)",
        icon: AppIcon::Beam,
    },
    SlashCommandSpec {
        cmd: "/wall",
        category: "Draft",
        description: "Activate 3D Wall placement tool (shortcut W)",
        icon: AppIcon::Wall,
    },
    SlashCommandSpec {
        cmd: "/footing",
        category: "Draft",
        description: "Activate 3D Isolated Footing placement tool (shortcut F)",
        icon: AppIcon::Slab,
    },
    SlashCommandSpec {
        cmd: "/line",
        category: "Draft",
        description: "Activate 2D CAD vector line drafting tool (shortcut L)",
        icon: AppIcon::LineSeg,
    },
    SlashCommandSpec {
        cmd: "/measure",
        category: "Draft",
        description: "3D point-to-point distance, clear-height, polygon area & geodesic measure",
        icon: AppIcon::DimensionRuler,
    },
    SlashCommandSpec {
        cmd: "/lens dcr",
        category: "Lens",
        description: "Colorize structural elements by LRFD utilization DCR%",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/lens eigengate",
        category: "Lens",
        description: "Colorize structural elements by Redundancy Index (EigenGate)",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/lens moment",
        category: "Lens",
        description: "Display 3D Bending Moment Diagrams (BMD) on frame",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/lens axial",
        category: "Lens",
        description: "Display 3D Axial Force Diagrams (NFD) on frame",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/lens 4d",
        category: "Lens",
        description: "Activate 4D staged construction erection day slider",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/lens clean",
        category: "Lens",
        description: "Restore clean architectural & Earth rendering",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/clonestory",
        category: "Model",
        description: "Clone active floor columns, beams, walls & slabs one story upward (+3.5m)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/footings",
        category: "Model",
        description: "Auto-generate foundation footings / pile caps beneath ground columns",
        icon: AppIcon::MapPin,
    },
    SlashCommandSpec {
        cmd: "/repair",
        category: "AI",
        description: "Run closed-loop AI auto-repair for critical EigenGate/DCR members",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/svd",
        category: "AI",
        description: "Run SVD kinematic guard & full redundancy screening",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/rebar",
        category: "Model",
        description: "Auto-reinforce all structural concrete elements",
        icon: AppIcon::Rebar,
    },
    SlashCommandSpec {
        cmd: "/clear",
        category: "Model",
        description: "Clear active BIM elements to blank ground plane",
        icon: AppIcon::Eraser,
    },
    SlashCommandSpec {
        cmd: "/undo",
        category: "Edit",
        description: "Undo last BIM, CAD, or Earth modification (Ctrl/Cmd+Z)",
        icon: AppIcon::Undo,
    },
    SlashCommandSpec {
        cmd: "/redo",
        category: "Edit",
        description: "Redo last undone modification (Ctrl/Cmd+Y)",
        icon: AppIcon::Redo,
    },
    SlashCommandSpec {
        cmd: "/save",
        category: "File",
        description: "Export unified single-file .eigen.json workspace archive",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/theme",
        category: "View",
        description: "Toggle Cloudflare Dark / Engineering Daylight theme",
        icon: AppIcon::Moon,
    },
    SlashCommandSpec {
        cmd: "/vault",
        category: "Module",
        description: "Open Vault & Project Records overlay sheet",
        icon: AppIcon::Folder,
    },
    SlashCommandSpec {
        cmd: "/agent",
        category: "Module",
        description: "Open Autonomous Virtual Engineering Firm sheet",
        icon: AppIcon::Bot,
    },
    SlashCommandSpec {
        cmd: "/planning",
        category: "Module",
        description: "Open Planning, GIS, CRS & Seismic Hazard sheet",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/drafting",
        category: "Module",
        description: "Open 2D Drafting, Rebar BBS & Dynamo Studio sheet",
        icon: AppIcon::RulerSquare,
    },
    SlashCommandSpec {
        cmd: "/geometry",
        category: "Module",
        description: "Open 3D Geometry, Clash Matrix & Point Cloud sheet",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/analysis",
        category: "Module",
        description: "Open Geo-Structural FEA, Pushover & Multi-Hazard sheet",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/schedule",
        category: "Module",
        description: "Open 4D Erection Schedule, CPM & Site Diary sheet",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/cost",
        category: "Module",
        description: "Open 5D BoQ, QTO & Procurement Costing sheet",
        icon: AppIcon::Coins,
    },
    SlashCommandSpec {
        cmd: "/sustainability",
        category: "Module",
        description: "Open 6D Embodied Carbon, Solar OTTV & Circularity sheet",
        icon: AppIcon::Leaf,
    },
    SlashCommandSpec {
        cmd: "/facility",
        category: "Module",
        description: "Open 7D Digital Twin & Live SHM Telemetry sheet",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/safety",
        category: "Module",
        description: "Open 8D Crane Sweep, Formwork & PTW Safety sheet",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/construction",
        category: "Module",
        description: "Open 9D Lean Takt, QA/QC Lab & Cutting Stock sheet",
        icon: AppIcon::Recycle,
    },
    SlashCommandSpec {
        cmd: "/automation",
        category: "Module",
        description: "Open 10D DfMA Prefab, 3DCP & OpenBIM IFC sheet",
        icon: AppIcon::Cpu,
    },
    SlashCommandSpec {
        cmd: "/prediction",
        category: "Module",
        description: "Open AI Aging, Chloride Ingress & Seismic Triage sheet",
        icon: AppIcon::Pulse,
    },
    SlashCommandSpec {
        cmd: "/report",
        category: "Module",
        description: "Open PBG Calculation Book, Sheets & Handover Publisher",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/settings",
        category: "View",
        description: "Open Workspace Settings & Feature Registry",
        icon: AppIcon::SettingsGear,
    },
    SlashCommandSpec {
        cmd: "/classic",
        category: "View",
        description: "Switch to Classic 15-Pillar Sidebar Workspace layout",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/add-folder",
        category: "Vault",
        description: "Add or switch local Folder connected as Engineering Vault",
        icon: AppIcon::Folder,
    },
    SlashCommandSpec {
        cmd: "/context",
        category: "Agent",
        description: "Open @ Add Context picker to attach BIM, FEM, Earth, or Vault files",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/ref-image",
        category: "Agent",
        description: "Upload a building reference photo (.jpg/.png/.webp) for EigenThink visual-to-BIM synthesis",
        icon: AppIcon::UploadImport,
    },
    SlashCommandSpec {
        cmd: "/world-portfolio",
        category: "World",
        description: "Jump Earth 3D to next unlocated Staging or critical Risk building across Vault",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/deform",
        category: "Lens",
        description: "Toggle live 6-DOF elastic deformed shape & inter-story drift lens on Earth 3D",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/modal",
        category: "Lens",
        description: "Animate 3D dynamic modal eigenmodes (Mode 1–3, natural period T & frequency f)",
        icon: AppIcon::Pulse,
    },
    SlashCommandSpec {
        cmd: "/n1",
        category: "Analysis",
        description: "Simulate N-1 single-member removal on selected or worst critical element",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/restore",
        category: "Analysis",
        description: "Restore intact structure and clear any active N-1 disruption overlay",
        icon: AppIcon::CheckCircle,
    },
    SlashCommandSpec {
        cmd: "/day",
        category: "Earth",
        description: "Set Earth Vector solar lighting to crisp afternoon Daylight (13:30)",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/dusk",
        category: "Earth",
        description: "Set Earth Vector solar lighting to Golden Hour Dusk (17:30)",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/night",
        category: "Earth",
        description: "Set Earth Vector solar lighting to Night Cyber-Twin with glowing facades (22:00)",
        icon: AppIcon::Moon,
    },
    SlashCommandSpec {
        cmd: "/gpu",
        category: "Earth",
        description: "Show 100% Pure WebGPU (WGSL) 3D Vector Earth status (always enabled)",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/ifcx",
        category: "Export",
        description: "Export active georeferenced site & BIM model as pure IFCX (IFC 5 JSON ECS)",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/earth-ifcx",
        category: "Export",
        description: "Export composed Living Earth Globe (earth_globe.ifcx) + active site layer",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/road",
        category: "City",
        description: "Author pure-vector IFCX IfcRoad multi-lane corridor on Earth 3D (2 clicks)",
        icon: AppIcon::MapPin,
    },
    SlashCommandSpec {
        cmd: "/bridge",
        category: "City",
        description: "Author elevated IFCX IfcBridge deck & piers on Earth 3D (2 clicks)",
        icon: AppIcon::BridgeSpan,
    },
    SlashCommandSpec {
        cmd: "/zone",
        category: "City",
        description: "Stamp IFCX IfcSpatialZone urban parcel with context towers & trees (1 click)",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/gradepad",
        category: "City",
        description: "Auto-grade flat foundation pad onto IfcSite TIN terrain & compute Cut/Fill m3",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/seismic",
        category: "Hazard",
        description: "Toggle animated SNI 1726 / ASCE 7 traveling seismic wavefield & pounding simulation",
        icon: AppIcon::Pulse,
    },
    SlashCommandSpec {
        cmd: "/wind",
        category: "Hazard",
        description: "Toggle Venturi urban wind channeling streamlines & speed-up audit",
        icon: AppIcon::Wind,
    },
    SlashCommandSpec {
        cmd: "/flood",
        category: "Hazard",
        description: "Toggle 3D flood / sea-level plane against IfcSite TIN contours (optional meters)",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/hazard",
        category: "Hazard",
        description: "Run coupled District Multi-Hazard audit (seismic + pounding + Venturi + flood)",
        icon: AppIcon::AlertTriangle,
    },
    SlashCommandSpec {
        cmd: "/ai-capture",
        category: "IFCX",
        description: "Stream AI real-building massing .ifcx onto Earth parcel with auto frame inference & EigenGate triage",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/retrofit",
        category: "AI",
        description: "Synthesize automated structural retrofit (BRB, RC jacketing, shear wall) & .ifcx delta",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/brb",
        category: "AI",
        description: "Inject 3D Buckling-Restrained Braces (BRB) across low-EigenGate structural bays",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/jacket",
        category: "AI",
        description: "Apply RC column/beam jacketing & foundation footing enlargement",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/retrofit-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::bim::retrofit_delta .ifcx strengthening layer",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/cascade",
        category: "Analysis",
        description: "Run Two-Stage EigenGate + StructGNN-CRC conformal screening & 3D progressive collapse cascade",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/crc",
        category: "AI",
        description: "Evaluate Two-Stage EigenGate + StructGNN-CRC conformal scenario reduction & safety recall",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/cascade-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::crc_cascade .ifcx conformal overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/ssi",
        category: "Geotech",
        description: "Toggle 6-DOF Winkler Soil-Structure Interaction & subsurface borehole audit",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/borehole",
        category: "Geotech",
        description: "Switch stratigraphy preset or place spatial IDW boreholes (`[soft|liquefy|stiff|rock|add <e> <n> [qa] [gwt]|grid|list|clear]`)",
        icon: AppIcon::Database,
    },
    SlashCommandSpec {
        cmd: "/liquefaction",
        category: "Hazard",
        description: "Toggle Seed-Idriss seismic liquefaction trigger & p-y spring degradation",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/subsurface",
        category: "View",
        description: "Toggle 3D WebGPU subsurface geological stratigraphy & groundwater X-Ray cutaway",
        icon: AppIcon::SectionCut,
    },
    SlashCommandSpec {
        cmd: "/ssi-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::geotech::stratigraphy & ssi_springs .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/snapshot",
        category: "IFCX",
        description: "Capture baseline .ifcx snapshot for multi-layer visual diffing",
        icon: AppIcon::Camera,
    },
    SlashCommandSpec {
        cmd: "/diff",
        category: "IFCX",
        description: "Open Multi-Layer IFCX visual diff inspector & 3D color overlay",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/diff-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::ifcx::diff_manifest .ifcx layer",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/dossier",
        category: "Export",
        description: "Export publication-grade 100% Pure-Vector SVG engineering calculation dossier",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/binder",
        category: "Export",
        description: "Export Unified Multi-Sheet Dossier Binder (S-000 + active sheets, print-ready A3 HTML/SVG)",
        icon: AppIcon::Book,
    },
    SlashCommandSpec {
        cmd: "/ded",
        category: "Export",
        description: "Export 6-sheet true-scale Auto DED 2D construction drawing set (S-200–S-205, ISO 128 A3 HTML/SVG)",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/vv-cert",
        category: "Analysis",
        description: "Run Open V&V Trust Lab (10 canonical + OpenSeesPy checks) & export Sheet S-099 SVG certificate",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/solver-bench",
        category: "Analysis",
        description: "Benchmark CSR Sparse FEM backend [auto|cpu|gpu] with DOFs, compression & residual telemetry",
        icon: AppIcon::ChartBar,
    },
    SlashCommandSpec {
        cmd: "/profile",
        category: "View",
        description: "Switch Dynamic Island Workspace Profile [core|arch|resilience|full]",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/infoview",
        category: "Analysis",
        description: "Toggle live reactive Fluid BIM Info View [off|dcr|load|eigengate|sni|cost|clash]",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/autoframe",
        category: "BIM",
        description: "Generate Polygon Auto-Frame [rc|core|steel|clt] [stories] [bay_m] as atomic BimDelta",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/walkthrough",
        category: "View",
        description: "Toggle 1.65m eye-level WASD walkthrough camera [on|off]",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/fluid",
        category: "BIM",
        description: "Switch Fluid BIM authoring mode [straight|arc|bezier|chain|bay|upgrade|off]",
        icon: AppIcon::Pencil,
    },
    SlashCommandSpec {
        cmd: "/stair",
        category: "BIM",
        description: "Compute Blondel ergonomic adaptive stair geometry [story_height_m]",
        icon: AppIcon::RulerSquare,
    },
    SlashCommandSpec {
        cmd: "/perf-cache",
        category: "Analysis",
        description: "Inspect Dirty-Region WebGPU mesh cache hit ratio, latency & dual-speed physics status",
        icon: AppIcon::Cpu,
    },
    SlashCommandSpec {
        cmd: "/launchpad",
        category: "View",
        description: "Open 60-second FTUE Launchpad & 5 curated parametric starter templates",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/template",
        category: "BIM",
        description: "Load curated starter template [res2|office6|tower15|steel|curved|list]",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/vault-health",
        category: "Vault",
        description: "Inspect OPFS/IndexedDB storage quota, capabilities & SHA-256 checkpoint health",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/checkpoints",
        category: "Vault",
        description: "List up to 10 rolling crash-recovery checkpoints with integrity status",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/restore-slot",
        category: "Vault",
        description: "Restore a verified rolling crash-recovery checkpoint [slot_id]",
        icon: AppIcon::Undo,
    },
    SlashCommandSpec {
        cmd: "/save-direct",
        category: "Vault",
        description: "Bind or save in-place .eigen.json via File System Access API (fallback download)",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/gpu-diag",
        category: "View",
        description: "Inspect WebGPU adapter, DeviceLost recovery count, shadow tier & EMA frame time",
        icon: AppIcon::Cpu,
    },
    SlashCommandSpec {
        cmd: "/gpu-tier",
        category: "View",
        description: "Set adaptive WebGPU quality tier [auto|ultra|balanced|mobile]",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/gpu-recover",
        category: "View",
        description: "Invalidate GPU caches and mark WebGPU recovery state healthy",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/titleblock",
        category: "Export",
        description: "Show custom firm title-block profile (EOR, PE/SKA/IPTB, Project No., rev log)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/titleblock-set",
        category: "Export",
        description: "Update title block: firm=...; proj=...; client=...; eor=...; license=...; checker=...",
        icon: AppIcon::Pencil,
    },
    SlashCommandSpec {
        cmd: "/titleblock-rev",
        category: "Export",
        description: "Append revision row to title block: /titleblock-rev <Rev B> <Description>",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/preview-sheet",
        category: "Export",
        description: "Open interactive pan/zoom A3 pure-vector sheet previewer [s200..s205]",
        icon: AppIcon::RulerSquare,
    },
    SlashCommandSpec {
        cmd: "/export-boq",
        category: "Export",
        description: "Export 5D BOQ/RAB quantity take-off [csv|json]",
        icon: AppIcon::Coins,
    },
    SlashCommandSpec {
        cmd: "/export-members",
        category: "Export",
        description: "Export live Member Design Summary table [csv|json]",
        icon: AppIcon::ChartBar,
    },
    SlashCommandSpec {
        cmd: "/export-bcf",
        category: "Export",
        description: "Export 3D BCF / Clash Issue Register [csv|json|xml]",
        icon: AppIcon::AlertTriangle,
    },
    SlashCommandSpec {
        cmd: "/portfolio",
        category: "AI",
        description: "Run autonomous multi-building district EigenGate retrofit Pareto optimization",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/pareto",
        category: "AI",
        description: "Open District Portfolio Budget/Carbon Pareto Frontier drawer inside Dynamic Island",
        icon: AppIcon::ChartBar,
    },
    SlashCommandSpec {
        cmd: "/budget",
        category: "AI",
        description: "Set district retrofit budget cap in USD (e.g. /budget 300k)",
        icon: AppIcon::Coins,
    },
    SlashCommandSpec {
        cmd: "/portfolio-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::portfolio::retrofit_plan .ifcx district overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/replay",
        category: "AI",
        description: "Run background async StructGNN-CRC & live 60 FPS earthquake ground-motion replay",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/record",
        category: "AI",
        description: "Switch benchmark earthquake record (northridge, kobe, elcentro, chichi, sumatra)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/hinges",
        category: "View",
        description: "Toggle 3D ASCE 41-17 plastic hinge beacons and jump to peak seismic drift",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/replay-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::time_history_replay .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/at2",
        category: "AI",
        description: "Upload PEER NGA (.at2) or (.csv) accelerogram (/at2 sample | clear)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/tridir",
        category: "AI",
        description: "Switch 1D X / 2D XY / 3D XYZ seismic excitation coupling (/tridir xyz)",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/match-sa",
        category: "AI",
        description: "Auto-scale ground motion Sa(T1) to SNI 1726 / ASCE 7-22 design spectrum",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/fragility",
        category: "AI",
        description: "Open real-time FEMA P-58 fragility curves & 3D per-story loss halo",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/fragility-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::fema_p58_fragility .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/shm",
        category: "AI",
        description: "Open Live SHM Digital Twin & Modal Fingerprint Identification (PSD + MAC)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/sensors",
        category: "AI",
        description: "Ingest streamed or sample SHM CSV/JSON sensor logs (/sensors sample | upload | clear)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/placard",
        category: "Safety",
        description: "Run automated ATC-20 post-earthquake Green/Yellow/Red placard & district triage",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/shm-fault",
        category: "AI",
        description: "Inject calibrated structural fault (/shm-fault soft_story 80 1 | column_loss | liquefaction)",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/shm-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::shm_digital_twin + atc20_placard .ifcx",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/evac",
        category: "Safety",
        description: "Compute A* safe evacuation & emergency responder routes avoiding Red cordons & flood",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/lifelines",
        category: "Safety",
        description: "Open Post-Disaster Road Network Connectivity & Emergency Lifelines Inspector",
        icon: AppIcon::Globe,
    },
    SlashCommandSpec {
        cmd: "/safezone",
        category: "GIS",
        description: "Place a safe assembly Park zone at the site perimeter & recompute evacuation routes",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/evac-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::evacuation_lifelines .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/watchdog",
        category: "AI",
        description: "Open Live WebSocket SHM Telemetry Stream & Rolling STA/LTA Anomaly Watchdog",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/ws",
        category: "AI",
        description: "Connect live WebSocket SHM telemetry stream (/ws wss://host/ws/telemetry)",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/ws-stop",
        category: "AI",
        description: "Disconnect active WebSocket SHM telemetry stream and stop Watchdog simulator",
        icon: AppIcon::Close,
    },
    SlashCommandSpec {
        cmd: "/ws-sim",
        category: "AI",
        description: "Run live SHM stream simulator (/ws-sim ambient | aftershock | soft_story | off)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/watchdog-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::shm_watchdog .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/gpu-compute",
        category: "AI",
        description: "Open WebGPU @compute Multi-Hazard Particles & FEMA P-58 Monte Carlo drawer",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/mc",
        category: "AI",
        description: "Run FEMA P-58 probabilistic Monte Carlo fragility (/mc 1024 | 4096 | 16384)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/particles",
        category: "Hazard",
        description: "Toggle 60 FPS WebGPU @compute seismic wave & Venturi wind particles (optional count)",
        icon: AppIcon::Waves,
    },
    SlashCommandSpec {
        cmd: "/mc-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::gpu_monte_carlo_loss .ifcx overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/checkpoint",
        category: "Collab",
        description: "Capture SHA-256 signed multi-layer .ifcx governance checkpoint (/checkpoint <label>)",
        icon: AppIcon::CheckCircle,
    },
    SlashCommandSpec {
        cmd: "/approve",
        category: "Collab",
        description: "Sign off & approve the active .ifcx governance checkpoint",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/merge-ifcx",
        category: "Collab",
        description: "Run deterministic 3-way IFCX merge, batch resolve (`resolve <idx|all> <local|incoming|layered>`), or commit checkpoint (`commit [label]`)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/risk-map",
        category: "Hazard",
        description: "Toggle 3D Pure WebGPU District Risk Field Heatmap (/risk-map composite|pml90|eigengate|isolation)",
        icon: AppIcon::Flame,
    },
    SlashCommandSpec {
        cmd: "/collab-ifcx",
        category: "Export",
        description: "Export or verify signed .ifcx-bundle.json handover package with sealed BCF 2.1 review pins (`/collab-ifcx [verify]`)",
        icon: AppIcon::SaveDisk,
    },
    SlashCommandSpec {
        cmd: "/trade-study",
        category: "AI",
        description: "Run 6-scenario Trade-Study Matrix (/trade-study balanced|safety|cost|carbon)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/permit-check",
        category: "Safety",
        description: "Audit 10-clause SNI 1726 / SNI 2847 / ASCE 7 / UFC Permit Compliance Matrix",
        icon: AppIcon::CheckCircle,
    },
    SlashCommandSpec {
        cmd: "/permit-svg",
        category: "Export",
        description: "Export A3 Sheet S-102 Pure-Vector Permit Compliance & Trade-Study Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/relay",
        category: "Collab",
        description: "Connect or disconnect Live Peer IFCX Sync Relay (/relay wss://... | off)",
        icon: AppIcon::Pulse,
    },
    SlashCommandSpec {
        cmd: "/sync-peer",
        category: "Collab",
        description: "Synchronize incoming peer IFCX delta via Relay & 3-Way Merge",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/eigengate",
        category: "Safety",
        description: "Run Branch 1 EigenGate Linear Pre-Analysis & SVD Kinematic Guard screening",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/eigenflow",
        category: "Safety",
        description: "Run Branch 2 EigenFlow Non-Linear Woodbury P1->P2 screening & open Studio",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/eigenflow-studio",
        category: "Analysis",
        description: "Open the 2-tab EigenFlow Non-Linear Studio drawer (Woodbury & ADRS)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/pushover",
        category: "Analysis",
        description: "Run P-Delta Pushover analysis (/pushover modal | uniform | triangular)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/adrs",
        category: "Analysis",
        description: "Open ATC-40 / ASCE 41-17 Pushover & ADRS Capacity Spectrum tab",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/eigenflow-3d",
        category: "Analysis",
        description: "Toggle 3D Pure WebGPU EigenFlow P1->P2 flow conduits & Pushover hinges",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/eigenflow-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::eigenflow IFCX layer (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/eigenflow-svg",
        category: "Export",
        description: "Export A3 Sheet S-104 Pure-Vector EigenFlow Pushover, ADRS & Woodbury Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/extreme",
        category: "Safety",
        description: "Open Extreme Events Studio (Blast UFC 3-340-02 & Structural Fire ISO 834/EC)",
        icon: AppIcon::AlertTriangle,
    },
    SlashCommandSpec {
        cmd: "/blast",
        category: "Safety",
        description: "Run Kingery-Bulmash Blast & EigenFlow coupling (/blast <kg> <standoff_m>)",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/fire",
        category: "Safety",
        description: "Run ISO 834 / Eurocode Structural Fire & thermal EigenFlow (/fire <minutes>)",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/fire-story",
        category: "Safety",
        description: "Select ignited building story for 3D Structural Fire compartment (/fire-story <1..n>)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/extreme-3d",
        category: "Safety",
        description: "Toggle 3D Pure WebGPU Blast shockwave rings & Fire thermal plume",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/extreme-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::hazard::extreme_events IFCX layer (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/extreme-svg",
        category: "Export",
        description: "Export A3 Sheet S-105 Pure-Vector Extreme Events Blast & Fire Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/isolation",
        category: "Safety",
        description: "Open Seismic Base Isolation & Damper 3D Studio (ASCE 7-22 Ch. 17-18)",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/lrb",
        category: "Safety",
        description: "Evaluate Lead-Rubber Bearing (LRB) base isolation & moat gap",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/fps",
        category: "Safety",
        description: "Evaluate Friction Pendulum System (FPS) sliding base isolation",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/fvd",
        category: "Safety",
        description: "Evaluate Fluid Viscous Damper (FVD) supplementary damping",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/isolation-3d",
        category: "Safety",
        description: "Toggle 3D Pure WebGPU base isolator pads, moat ring & FVD dampers",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/isolation-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::seismic_isolation IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/isolation-svg",
        category: "Export",
        description: "Export A3 Sheet S-106 Pure-Vector Base Isolation & Damper Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/wind-studio",
        category: "Wind",
        description: "Open Wind Aeroelasticity & ISO 10137 Comfort 3D Studio (ASCE 7-22 Ch. 26-30)",
        icon: AppIcon::Wind,
    },
    SlashCommandSpec {
        cmd: "/wind-dir",
        category: "Wind",
        description: "Set basic wind speed (m/s) and/or azimuth deg (/wind-dir 48 270)",
        icon: AppIcon::Wind,
    },
    SlashCommandSpec {
        cmd: "/wind-exposure",
        category: "Wind",
        description: "Set terrain exposure category (/wind-exposure B | C | D)",
        icon: AppIcon::Wind,
    },
    SlashCommandSpec {
        cmd: "/wind-3d",
        category: "Wind",
        description: "Toggle 3D Pure WebGPU facade cladding pressures & wind flow vectors",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/wind-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::wind_aeroelasticity IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/wind-svg",
        category: "Export",
        description: "Export A3 Sheet S-107 Pure-Vector Wind & ISO 10137 Comfort Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/shear-wall",
        category: "Safety",
        description: "Open Special RC Shear Wall & Boundary Element (SBE) 3D Studio (ACI 318-19 §18.10)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/sbe",
        category: "Safety",
        description: "Evaluate Special Boundary Element confinement & thickness (/sbe 350 35)",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/coupling-beam",
        category: "Safety",
        description: "Configure diagonally reinforced X-Cage coupling beam (/coupling-beam 1.6 0.95)",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/shear-wall-3d",
        category: "Safety",
        description: "Toggle 3D Pure WebGPU Shear Wall SBE zones & X-Cage coupling beams",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/shear-wall-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::shear_wall_sbe IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/shear-wall-svg",
        category: "Export",
        description: "Export A3 Sheet S-108 Pure-Vector Shear Wall, SBE & Coupling Beam Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/connection",
        category: "Safety",
        description: "Open Steel Seismic Connection, Bolts & Panel-Zone 3D Studio (AISC 358/360)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/endplate",
        category: "Safety",
        description: "Evaluate 4E Extended End-Plate moment connection (/endplate 24 24)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/shear-tab",
        category: "Safety",
        description: "Evaluate Single-Plate Shear Tab pinned connection (/shear-tab 20 12)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/connection-3d",
        category: "Safety",
        description: "Toggle 3D Pure WebGPU steel joint plates, bolt pins & panel-zone halos",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/connection-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::steel_connection IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/connection-svg",
        category: "Export",
        description: "Export A3 Sheet S-109 Pure-Vector Steel Connection & Panel-Zone Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/prestress",
        category: "Analysis",
        description: "Open Post-Tensioned Tendon Drape, Losses & Camber 3D Studio (ACI 318 Ch. 24)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/tendon",
        category: "Analysis",
        description: "Configure PT tendon drape profile & strands (/tendon parabolic 20)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/pt-losses",
        category: "Analysis",
        description: "Inspect immediate & time-dependent prestress loss waterfall & camber",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/prestress-3d",
        category: "Analysis",
        description: "Toggle 3D Pure WebGPU draped tendon ducts & anchorage blocks",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/prestress-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::prestress_tendon IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/prestress-svg",
        category: "Export",
        description: "Export A3 Sheet S-110 Pure-Vector PT Tendon Drape & Losses Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/composite",
        category: "Analysis",
        description: "Open Composite Steel-Concrete Deck & AISC DG11 Vibration 3D Studio",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/studs",
        category: "Analysis",
        description: "Configure headed shear stud count & rib pattern (/studs 48 perpendicular)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/floor-vib",
        category: "Analysis",
        description: "Inspect AISC Design Guide 11 walking vibration & L/360 deflection audit",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/composite-3d",
        category: "Analysis",
        description: "Toggle 3D Pure WebGPU composite slab strips & headed shear stud pins",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/composite-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::composite_deck IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/composite-svg",
        category: "Export",
        description: "Export A3 Sheet S-111 Pure-Vector Composite Deck & DG11 Vibration Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/reliability",
        category: "Analysis",
        description: "Open Structural Reliability FORM/SORM Beta-Index & Sensitivity 3D Studio",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/form",
        category: "Analysis",
        description: "Run Rackwitz-Fiessler Hasofer-Lind FORM reliability index (/form 3.5)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/sorm",
        category: "Analysis",
        description: "Run Breitung curvature-corrected SORM reliability index (/sorm 3.8)",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/beta-fragility",
        category: "Analysis",
        description: "Inspect Reliability FORM/SORM sensitivity alpha^2 tornado & fragility curves",
        icon: AppIcon::ChartLine,
    },
    SlashCommandSpec {
        cmd: "/reliability-3d",
        category: "Analysis",
        description: "Toggle 3D Pure WebGPU structural member beta contours & risk hotspot beacons",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/reliability-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::reliability_form IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/reliability-svg",
        category: "Export",
        description: "Export A3 Sheet S-112 Pure-Vector Reliability FORM/SORM & Fragility Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/foundation",
        category: "Geotech",
        description: "Open Deep Foundation Pile Group, Winkler Springs & Punching Shear 3D Studio",
        icon: AppIcon::Hammer,
    },
    SlashCommandSpec {
        cmd: "/pile-group",
        category: "Geotech",
        description: "Size pile group layout & embedment (/pile-group 3x3 24m soft)",
        icon: AppIcon::Hammer,
    },
    SlashCommandSpec {
        cmd: "/punching",
        category: "Geotech",
        description: "Audit ACI 318-19 / SNI 2847 two-way punching shear around column base",
        icon: AppIcon::Shield,
    },
    SlashCommandSpec {
        cmd: "/winkler-cap",
        category: "Geotech",
        description: "Inspect 6-DOF Winkler subgrade springs & Wolf/Veletsos-Meek SSI shift",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/foundation-3d",
        category: "Geotech",
        description: "Toggle 3D Pure WebGPU deep pile caps, pile shafts & Winkler spring nodes",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/foundation-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::deep_foundation IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/foundation-svg",
        category: "Export",
        description: "Export A3 Sheet S-113 Pure-Vector Deep Foundation & Punching Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/4d-studio",
        category: "Schedule",
        description: "Open 4D CPM Sequence, 5D Cost S-Curve & 6D Carbon LCA 3D Studio",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/sequence",
        category: "Schedule",
        description: "Set 4D day & material LCA mix (/sequence 120 dri geopolymer)",
        icon: AppIcon::Clock,
    },
    SlashCommandSpec {
        cmd: "/scurve",
        category: "Schedule",
        description: "Inspect 5D Permen PUPR AHSP cost S-curve & earned budget",
        icon: AppIcon::Coins,
    },
    SlashCommandSpec {
        cmd: "/lca",
        category: "Sustainability",
        description: "Inspect 6D EN 15978 A1-A5 embodied carbon LCA & GBCI/LEED tier",
        icon: AppIcon::Leaf,
    },
    SlashCommandSpec {
        cmd: "/4d-3d",
        category: "Schedule",
        description: "Toggle 3D Pure WebGPU story sequence prisms & slewing tower crane",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/4d-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::analysis::construction_4d5d6d IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/4d-svg",
        category: "Export",
        description: "Export A3 Sheet S-114 Pure-Vector 4D/5D/6D & Carbon LCA Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/master-dossier",
        category: "Export",
        description: "Export Sheet S-000 Master Engineering Dossier Index (S-100..S-118) .svg",
        icon: AppIcon::Book,
    },
    SlashCommandSpec {
        cmd: "/dossier-index",
        category: "Export",
        description: "Alias for /master-dossier — export Master Drawing Index Sheet S-000",
        icon: AppIcon::Book,
    },
    SlashCommandSpec {
        cmd: "/zoning",
        category: "Design",
        description: "Open Site Zoning & 3D Buildable Envelope Studio (/zoning cbd|mixed|res|inst|sub)",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/envelope",
        category: "Design",
        description: "Toggle 3D Pure WebGPU Buildable Envelope & Sun Path overlay (/zoning-3d)",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/far",
        category: "Design",
        description: "Evaluate KLB / FAR, KDB / BCR & GSB setback envelope (/far 4.5)",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/sunpath",
        category: "Design",
        description: "Open Solar Path, Altitude & Daylight Exposure tab inside Site Zoning Studio",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/zoning-3d",
        category: "Design",
        description: "Toggle 3D Pure WebGPU Buildable Envelope prisms, setback cage & Sun Path",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/zoning-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::zoning_envelope IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/program",
        category: "Design",
        description: "Open Spatial Program, Adjacency & 3D Stack/Pack Studio (/program mixed|office|apt|hosp|campus)",
        icon: AppIcon::BoxPackage,
    },
    SlashCommandSpec {
        cmd: "/stack",
        category: "Design",
        description: "Stack building spaces vertically into zoning podium/tower plates",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/pack",
        category: "Design",
        description: "Run deterministic 2D floor-plate packing & inspect room blocks",
        icon: AppIcon::Grid,
    },
    SlashCommandSpec {
        cmd: "/adjacency",
        category: "Design",
        description: "Inspect AEC department adjacency scores & 2D packed floor-plate plan",
        icon: AppIcon::NodesGraph,
    },
    SlashCommandSpec {
        cmd: "/program-3d",
        category: "Design",
        description: "Toggle 3D Pure WebGPU stacked & packed department blocks",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/program-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::spatial_program IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/massing",
        category: "Design",
        description: "Compare 4 architectural massing options (Podium-Tower, Courtyard, Bar, Stepped)",
        icon: AppIcon::Building,
    },
    SlashCommandSpec {
        cmd: "/mass-to-bim",
        category: "Design",
        description: "Convert the selected 3D massing option into a full Engineered BIM + live EigenGate",
        icon: AppIcon::CheckCircle,
    },
    SlashCommandSpec {
        cmd: "/massing-3d",
        category: "Design",
        description: "Toggle 3D Pure WebGPU Multi-Option Massing Explorer overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/massing-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::massing_study IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/design",
        category: "Design",
        description: "Run chained 6-stage AI Building Design Agent (/design <RFP or building brief>)",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/rfp",
        category: "Design",
        description: "Execute concept-to-engineered-BIM workflow from architectural RFP parameters",
        icon: AppIcon::Sparkles,
    },
    SlashCommandSpec {
        cmd: "/sheet-s115",
        category: "Export",
        description: "Export A3 Pure-Vector Sheet S-115 Zoning, Spatial Program & Feasibility Brief (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sheet-s116",
        category: "Export",
        description: "Export A3 Pure-Vector Sheet S-116 Building MEP Systems Annex (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sheet-s117",
        category: "Export",
        description: "Export A3 Pure-Vector Sheet S-117 3D Clash & BCF 2.1 Coordination Annex (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sheet-s118",
        category: "Export",
        description: "Export A3 Pure-Vector Sheet S-118 Subsurface Urban Utilities & Smart Intersections Annex (.svg)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/design-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::concept_pipeline IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/solar",
        category: "Design",
        description: "Run 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV Facade Analysis",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/ottv",
        category: "Design",
        description: "Evaluate SNI 6389 / ASHRAE 90.1 facade OTTV & RTTV thermal compliance",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/shadow",
        category: "Design",
        description: "Inspect 3D cast ground shadow polygon and sun altitude/azimuth",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/solar-3d",
        category: "Design",
        description: "Toggle 3D Pure WebGPU solar irradiance & cast shadow overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/solar-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::solar_ottv IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/daylight",
        category: "Design",
        description: "Run 3D Interior Daylight Autonomy (sDA 300/50%, ASE, DGP) & Room Finishes",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/lux",
        category: "Design",
        description: "Inspect floor-plate work-plane Lux Heatmap & SNI 6197 lighting savings",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/sda",
        category: "Design",
        description: "Evaluate LEED v4.1 EQ Daylight Credits & EN 17037 compliance",
        icon: AppIcon::Sun,
    },
    SlashCommandSpec {
        cmd: "/daylight-3d",
        category: "Design",
        description: "Toggle 3D Pure WebGPU interior work-plane lux heatmap overlay",
        icon: AppIcon::Cube3D,
    },
    SlashCommandSpec {
        cmd: "/daylight-ifcx",
        category: "Export",
        description: "Export non-destructive eigengraph::design::daylight_interior IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/bbs",
        category: "Field",
        description: "Run 1D Rebar BBS Cutting-Stock Optimization (/bbs 12 | 6 m stock bars)",
        icon: AppIcon::Wrench,
    },
    SlashCommandSpec {
        cmd: "/cutlist",
        category: "Field",
        description: "Open Field QA/QC & Rebar BBS Cut-List visualizer drawer",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/qaqc-3d",
        category: "Field",
        description: "Toggle 3D Pure WebGPU Field QA/QC Pour-Strips & NCR Beacon Pins",
        icon: AppIcon::Target,
    },
    SlashCommandSpec {
        cmd: "/waypoint",
        category: "Field",
        description: "Fly 3D Earth camera to next Field QA/QC ITP / NCR spatial waypoint",
        icon: AppIcon::Compass,
    },
    SlashCommandSpec {
        cmd: "/shop-svg",
        category: "Export",
        description: "Export A3 Sheet S-103 Pure-Vector Rebar BBS & Field QA/QC Shop Annex .svg",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/browser",
        category: "Workspace",
        description: "Open Unified Project Browser (Model Tree, Layers / VG & Vault) in Dynamic Island",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/properties",
        category: "Workspace",
        description: "Open Live Properties & Smart Element Inspector inside Dynamic Island",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/layers",
        category: "Workspace",
        description: "Open Visibility/Graphics (VG) BIM Categories, IFCX Overlays & 2D CAD Layers",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/vg",
        category: "Workspace",
        description: "Alias for /layers — open Revit-style Visibility/Graphics & 2D CAD Layer manager",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/ifcx-stack",
        category: "Workspace",
        description: "Open Interactive IFCX Multi-Layer Stage Stack (Mute, Solo, Reorder, Delta & Flatten)",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/delta-layer",
        category: "Drafting",
        description: "Capture current model edits as a non-destructive IFCX Delta layer",
        icon: AppIcon::Plus,
    },
    SlashCommandSpec {
        cmd: "/flatten-ifcx",
        category: "Export",
        description: "Export composed active IFCX stage layers into a flattened .ifcx",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/stage-delta-ifcx",
        category: "Export",
        description: "Export the currently selected IFCX stage layer / delta (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/variants",
        category: "Workspace",
        description: "Open IFCX Variant Sets & Controlled Comparative Research Matrix",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/variant-suite",
        category: "Analysis",
        description: "Generate controlled 5-option structural research Variant Set inside IFCX",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/variant-capture",
        category: "Drafting",
        description: "Capture current BIM state as a new evaluated IFCX design variant",
        icon: AppIcon::Plus,
    },
    SlashCommandSpec {
        cmd: "/variant-ifcx",
        category: "Export",
        description: "Export single-file multi-variant IFCX document (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/variant-csv",
        category: "Export",
        description: "Export comparative Variant Set engineering metrics table (.csv)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/variant-latex",
        category: "Export",
        description: "Export publication-ready LaTeX booktabs Variant Set table (.tex)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/apply-retrofit",
        category: "Analysis",
        description: "Apply top EigenGate Sensitivity retrofit candidate as non-destructive Delta .ifcx + Before/After validation",
        icon: AppIcon::CheckCircle,
    },
    SlashCommandSpec {
        cmd: "/export-tab",
        category: "Export",
        description: "Switch Ribbon to the unified Export hub tab beside Industrialization",
        icon: AppIcon::UploadImport,
    },
    SlashCommandSpec {
        cmd: "/sweep",
        category: "Analysis",
        description: "Run Parametric Experiment Sweep (Column/Beam/Lambda/Slab) & plot sensitivity curve",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/sweep-ifcx",
        category: "Export",
        description: "Export Parametric Experiment Sweep dataset as IFCX (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sweep-csv",
        category: "Export",
        description: "Export Parametric Experiment Sweep table (.csv)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sweep-latex",
        category: "Export",
        description: "Export Parametric Experiment Sweep LaTeX booktabs table (.tex)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/sweep-svg",
        category: "Export",
        description: "Export pure-vector Experiment Sweep dual-curve chart (.svg)",
        icon: AppIcon::Printer,
    },
    SlashCommandSpec {
        cmd: "/export-drafting-ifcx",
        category: "Export",
        description: "Export IFCX 2D drafting layers, sketch entities & VG view (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/export-vg-ifcx",
        category: "Export",
        description: "Export Visibility/Graphics (VG) filtered IFCX view snapshot (.ifcx)",
        icon: AppIcon::Document,
    },
    SlashCommandSpec {
        cmd: "/bylayer",
        category: "Drafting",
        description: "Toggle ByLayer color override for 2D drafting entities, SVG & IFCX exports",
        icon: AppIcon::SlidersPanel,
    },
    SlashCommandSpec {
        cmd: "/preset-aia",
        category: "Drafting",
        description: "Apply standard AIA Structural & MEP CAD drafting layer preset",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/preset-iso",
        category: "Drafting",
        description: "Apply ISO 13567 international CAD drafting layer preset",
        icon: AppIcon::Layers,
    },
    SlashCommandSpec {
        cmd: "/eigenflow-cascade",
        category: "Analysis",
        description: "Run EigenFlow sequential collapse cascade (N-1 -> N-k + UFC DIF) & open Cascade Studio",
        icon: AppIcon::Bolt,
    },
    SlashCommandSpec {
        cmd: "/retrofit-advisor",
        category: "Analysis",
        description: "Run EigenGate spectral sensitivity & rank optimal structural retrofit upgrades",
        icon: AppIcon::Shield,
    },
];

/// Side-effect requests produced by the Antigravity Spatial HUD for `EigenGraphApp` to commit.
#[derive(Debug, Default)]
pub struct SpatialHudActions {
    pub sync_fem_and_earth: bool,
    pub fit_camera: bool,
    pub export_archive: bool,
    pub export_ifcx: bool,
    pub export_earth_ifcx: bool,
    pub save_audit_note: bool,
    pub toggle_theme: bool,
    pub open_settings: bool,
    pub switch_to_classic_ui: bool,
    pub toggle_n1_member: Option<usize>,
    pub restore_n1_simulation: bool,
    pub run_auto_repair: bool,
    pub add_vault_folder: bool,
    pub connect_indexeddb_vault: Option<String>,
    pub connect_vault_path: Option<String>,
    pub create_vault_path_and_name: Option<(String, String)>,
    pub disconnect_vault: bool,
    pub save_active_to_vault: bool,
    pub refresh_vault: bool,
    pub open_vault_project: Option<crate::core::vault::PersonalVaultProjectEntry>,
    pub pick_local_context_file: bool,
    pub pick_reference_image: bool,
    pub anchor_and_build_site: Option<(f64, f64)>,
    pub apply_site_seismic: bool,
    pub fly_to_next_world_building: Option<crate::core::gis::WorldPortfolioFilter>,
    pub rotate_active_world_heading_deg: Option<f64>,
    pub undo: bool,
    pub redo: bool,
    pub run_district_hazard_audit: bool,
    pub ingest_ai_real_building_capture: bool,
    pub run_structural_retrofit: Option<crate::core::retrofit::RetrofitStrategy>,
    pub toggle_retrofit_before_after: bool,
    pub export_retrofit_delta_ifcx: bool,
    pub run_crc_cascade_screening: Option<f64>,
    pub export_crc_cascade_ifcx: bool,
    pub run_subsurface_ssi_sync: bool,
    pub export_subsurface_ssi_ifcx: bool,
    pub capture_ifcx_baseline: bool,
    pub run_ifcx_visual_diff: bool,
    pub export_ifcx_diff_manifest: bool,
    pub export_vector_dossier_svg: bool,
    pub run_portfolio_retrofit: bool,
    pub export_portfolio_retrofit_ifcx: bool,
    pub run_async_ground_motion_replay: bool,
    pub export_ground_motion_replay_ifcx: bool,
    pub open_accelerogram_file_picker: bool,
    pub export_fragility_loss_ifcx: bool,
    pub run_shm_digital_twin: bool,
    pub open_shm_telemetry_picker: bool,
    pub export_shm_atc20_ifcx: bool,
    pub run_evacuation_routing: bool,
    pub export_evacuation_ifcx: bool,
    pub connect_shm_ws: Option<String>,
    pub disconnect_shm_ws: bool,
    pub export_watchdog_ifcx: bool,
    pub run_gpu_monte_carlo: Option<u32>,
    pub export_monte_carlo_ifcx: bool,
    pub create_checkpoint_label: Option<String>,
    pub approve_checkpoint: bool,
    pub run_ifcx_three_way_merge: bool,
    pub commit_ifcx_merge_checkpoint: Option<String>,
    pub export_bcf_21_xml: bool,
    pub refresh_district_risk_field: bool,
    pub export_collab_bundle_ifcx: bool,
    pub run_trade_study: Option<crate::core::trade_study::TradeStudyObjective>,
    pub adopt_trade_study_scenario: Option<crate::core::trade_study::TradeScenarioArchetype>,
    pub export_trade_study_ifcx: bool,
    pub run_permit_compliance: bool,
    pub export_permit_annex_svg: bool,
    pub open_collab_bundle_picker: bool,
    pub connect_collab_relay: Option<String>,
    pub disconnect_collab_relay: bool,
    pub sync_peer_relay_delta: bool,
    pub run_field_fabrication: Option<f64>,
    pub toggle_field_qaqc_3d: bool,
    pub fly_to_waypoint_idx: Option<usize>,
    pub clear_waypoint_hold: Option<String>,
    pub log_field_ncr_quick: bool,
    pub export_shop_drawing_svg: bool,
    pub export_bbs_csv: bool,
    pub export_cutlist_csv: bool,
    pub export_field_qaqc_ifcx: bool,
    // Phase 83: EigenFlow Non-Linear Studio
    pub run_eigenflow_studio: bool,
    pub toggle_eigenflow_3d: bool,
    pub export_eigenflow_ifcx: bool,
    pub export_eigenflow_svg: bool,
    pub eigenflow_select_element: Option<usize>,
    pub eigenflow_set_lambda: Option<f64>,
    pub eigenflow_set_pattern: Option<crate::core::pushover::LateralLoadPattern>,
    // Phase 84: Extreme Events Studio (Blast & Structural Fire)
    pub run_extreme_events: bool,
    pub toggle_extreme_events_3d: bool,
    pub export_extreme_events_ifcx: bool,
    pub export_extreme_events_svg: bool,
    pub extreme_send_to_eigenflow: Option<(usize, f64)>,
    // Update v0.8.4.1 (1/10 -> v0.8.5): Base Isolation & Damper Studio
    pub run_isolation_studio: bool,
    pub toggle_isolation_3d: bool,
    pub export_isolation_ifcx: bool,
    pub export_isolation_svg: bool,
    // Update v0.8.4.2 (2/10 -> v0.8.5): Wind Aeroelasticity & ISO 10137 Comfort Studio
    pub run_wind_studio: bool,
    pub toggle_wind_3d: bool,
    pub export_wind_ifcx: bool,
    pub export_wind_svg: bool,
    // Update v0.8.4.3 (3/10 -> v0.8.5): Special RC Shear Wall, SBE & Coupling Beam Studio
    pub run_shear_wall_studio: bool,
    pub toggle_shear_wall_3d: bool,
    pub export_shear_wall_ifcx: bool,
    pub export_shear_wall_svg: bool,
    // Update v0.8.4.4 (4/10 -> v0.8.5): Steel Seismic Connection & Panel-Zone Studio
    pub run_connection_studio: bool,
    pub toggle_connection_3d: bool,
    pub export_connection_ifcx: bool,
    pub export_connection_svg: bool,
    // Update v0.8.4.5 (5/10 -> v0.8.5): Post-Tensioned Tendon Drape & Losses Studio
    pub run_prestress_studio: bool,
    pub toggle_prestress_3d: bool,
    pub export_prestress_ifcx: bool,
    pub export_prestress_svg: bool,
    // Update v0.8.4.6 (6/10 -> v0.8.5): Composite Deck, Studs & AISC DG11 Studio
    pub run_composite_studio: bool,
    pub toggle_composite_3d: bool,
    pub export_composite_ifcx: bool,
    pub export_composite_svg: bool,
    // Update v0.8.4.7 (7/10 -> v0.8.5): Structural Reliability FORM/SORM & Fragility Studio
    pub run_reliability_studio: bool,
    pub toggle_reliability_3d: bool,
    pub export_reliability_ifcx: bool,
    pub export_reliability_svg: bool,
    // Update v0.8.4.8 (8/10 -> v0.8.5): Deep Foundation Pile Group & Punching Studio
    pub run_foundation_studio: bool,
    pub toggle_foundation_3d: bool,
    pub export_foundation_ifcx: bool,
    pub export_foundation_svg: bool,
    // Update v0.8.4.9 (9/10 -> v0.8.5): 4D/5D/6D Construction Sequence & Carbon LCA Studio
    pub run_construction_lca_studio: bool,
    pub toggle_construction_3d: bool,
    pub export_construction_ifcx: bool,
    pub export_construction_svg: bool,
    // Update 10/10 (v0.8.5): Master Engineering Dossier Index (S-000)
    pub export_master_dossier_svg: bool,
    // Update v0.8.5.6 (6/10 -> v0.8.6): Site Zoning & 3D Buildable Envelope + Sun Path
    pub run_zoning_agent: bool,
    pub toggle_zoning_3d: bool,
    pub export_zoning_ifcx: bool,
    // Update v0.8.5.7 (7/10 -> v0.8.6): Spatial Programming, Adjacency & 3D Stack/Pack
    pub run_spatial_program: bool,
    pub toggle_program_3d: bool,
    pub export_program_ifcx: bool,
    // Update v0.8.5.8 (8/10 -> v0.8.6): Multi-Option Massing Explorer & 1-Click Mass-to-BIM
    pub run_massing_study: bool,
    pub adopt_massing_to_bim: Option<usize>,
    pub toggle_massing_3d: bool,
    pub export_massing_ifcx: bool,
    // Update v0.8.5.9 (9/10 -> v0.8.6): Chained 6-Stage AI Building Design Agent + Sheet S-115
    pub run_design_pipeline: Option<String>,
    pub export_feasibility_s115: bool,
    pub export_design_ifcx: bool,
    // Update v0.8.6.1 (1/10 -> v0.8.7): 3D Solar Irradiation, Cast Shadow & SNI 6389 OTTV
    pub run_solar_envelope: bool,
    pub toggle_solar_3d: bool,
    pub export_solar_ifcx: bool,
    // Update v0.8.6.4 (4/10 -> v0.8.7): Interior Daylight Autonomy (sDA/ASE/DGP) & Finishes
    pub run_daylight_interior: bool,
    pub toggle_daylight_3d: bool,
    pub export_daylight_ifcx: bool,
    // Update v0.8.7.5 (5/10 -> v0.8.8): Building MEP Systems (HVAC, Plumbing, Electrical, Fire)
    pub run_mep_systems: bool,
    pub toggle_mep_3d: bool,
    pub export_mep_ifcx: bool,
    // Update v0.8.7.6 (6/10 -> v0.8.8): Unified 3D Clash Detection & BCF Coordination Guardrail
    pub run_clash_guardrail: bool,
    pub toggle_clash_3d: bool,
    pub auto_resolve_clashes: bool,
    pub export_clash_ifcx: bool,
    // Update v0.8.7.7 (7/10 -> v0.8.8): Subsurface Urban Utilities Network & Underground X-Ray
    pub run_urban_utilities: bool,
    pub toggle_urban_utilities_3d: bool,
    pub toggle_urban_utilities_xray: bool,
    pub export_urban_utilities_ifcx: bool,
    // Update v0.8.7.8 (8/10 -> v0.8.8): Interactive City-to-BIM Promotion & Smart Road Intersections
    pub promote_city_zone_to_bim: Option<Option<usize>>,
    // Update v0.9.1.4 (4/10 -> v0.9.2): 1-Click Replace OSM Footprint with LOD 400 BIM + Grade
    pub replace_osm_footprint_lod400: Option<Option<usize>>,
    pub run_road_intersections: bool,
    pub toggle_roundabout_mode: bool,
    pub export_intersections_ifcx: bool,
    // Update v0.8.7.9 (9/10 -> v0.8.8): Archival Pure-Vector Engineering Sheets S-116..S-118
    pub export_mep_s116: bool,
    pub export_clash_s117: bool,
    pub export_city_infra_s118: bool,
    // Update v0.8.9.3 (3/10 -> v0.9.0): IFCX-Native 2D Drafting Layers & Sketch Export
    pub export_drafting_ifcx: bool,
    // Update v0.8.8.3 (3/10 -> v0.8.9): VG-Filtered IFCX View Snapshot
    pub export_vg_filtered_ifcx: bool,
    // Update v0.8.9.4 (4/10 -> v0.9.0): Interactive IFCX Multi-Layer Stage Stack Exports
    pub export_flattened_ifcx: bool,
    pub export_delta_ifcx: bool,
    // Update v0.8.9.5 (5/10 -> v0.9.0): IFCX Variant Sets & Research Exports
    pub export_variant_set_ifcx: bool,
    pub export_variant_csv: bool,
    pub export_variant_latex: bool,
    // Update v0.8.9.6 (6/10 -> v0.9.0): 1-Click Retrofit Delta Application
    pub apply_eigengate_retrofit_candidate: Option<(usize, crate::core::RetrofitStrategyKind)>,
    // Update v0.8.9.7 (7/10 -> v0.9.0): Parametric Experiment Sweep Exports
    pub export_sweep_ifcx: bool,
    pub export_sweep_csv: bool,
    pub export_sweep_latex: bool,
    pub export_sweep_svg: bool,
    // Update v0.9.0.5 (5/10 -> v0.9.1): Real-World Earth Pad Grading shortcut
    pub auto_grade_pad: bool,
    // Update v0.9.10 (10/10 -> v0.9.1): Eigen-Fusion 4-Pillar Cockpit & Dissertation Exporters
    pub run_eigen_fusion_audit: bool,
    pub run_eigen_fusion_auto_converge: bool,
    pub export_eigen_fusion_latex: bool,
    pub export_eigen_fusion_csv: bool,
    pub export_eigen_fusion_ifcx: bool,
    // Update v0.9.1.5 (5/10 -> v0.9.2): 3D WebGPU Eigen-Fusion Lens & Sheet S-119 SVG
    pub toggle_eigen_fusion_3d: bool,
    pub export_eigen_fusion_s119: bool,
    // Update v0.9.1.9 (9/10 -> v0.9.2): SNI 2847 Rebar BBS Audit & Archival Sheet S-120
    pub export_rebar_bbs_s120: bool,
    // Update v0.9.3.7 (7/10 -> v0.9.4): Sheet S-121 Force Diagrams Dossier & IFCX 3D Measurements Overlay
    pub export_force_diagrams_s121: bool,
    pub export_measurements_3d_ifcx: bool,
    // Update v0.9.5 (7/10): Sheet S-122 Drift & Slab Audit + 3D BCF Review Pins IFCX Overlay
    pub export_sheet_s122_drift_slab: bool,
    // Update v1.0.6 (7/10): Sheet S-123 Site-to-Code Audit Trace & CSV/JSON Site Deliverables
    pub export_sheet_s123_site_audit: bool,
    pub export_site_audit_csv: bool,
    pub export_site_audit_json: bool,
    pub export_earthwork_csv: bool,
    pub export_earthwork_json: bool,
    pub export_review_pins_ifcx: bool,
    // Update v0.9.5 (9/10): Unified Multi-Sheet Dossier Binder (S-000 + active sheets A3 HTML/SVG)
    pub export_unified_dossier_binder: bool,
    pub export_ded_drawing_set: bool,
    pub export_vv_certificate_s099: bool,
    pub load_starter_template: Option<crate::core::StarterTemplateId>,
    pub restore_recovery_slot: Option<u64>,
    pub save_direct_disk: bool,
    pub export_boq_rab_csv: bool,
    pub export_boq_rab_json: bool,
    pub export_member_summary_csv: bool,
    pub export_member_summary_json: bool,
    pub export_bcf_register_csv: bool,
    pub export_bcf_register_json: bool,
}

/// Manual CAD/BIM/Earth drawing & measurement commands surfaced directly inside the Dynamic Island.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialManualTool {
    OrbitPan,
    Column,
    Beam,
    Wall,
    Footing,
    Slab,
    Door,
    Window,
    Line2D,
    Rect2D,
    Measure,
    Terraform,
}

impl SpatialManualTool {
    pub const ALL: &'static [Self] = &[
        Self::OrbitPan,
        Self::Column,
        Self::Beam,
        Self::Wall,
        Self::Footing,
        Self::Slab,
        Self::Door,
        Self::Window,
        Self::Line2D,
        Self::Rect2D,
        Self::Measure,
        Self::Terraform,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OrbitPan => "Orbit",
            Self::Column => "Column",
            Self::Beam => "Beam",
            Self::Wall => "Wall",
            Self::Footing => "Footing",
            Self::Slab => "Slab",
            Self::Door => "Door",
            Self::Window => "Window",
            Self::Line2D => "Line",
            Self::Rect2D => "Rect",
            Self::Measure => "Measure",
            Self::Terraform => "Terraform",
        }
    }

    /// Compact single-line button label used inside the Dynamic Island Quick-Draw Strip.
    pub fn short_label(self) -> &'static str {
        match self {
            Self::OrbitPan => "Orbit",
            Self::Column => "Col",
            Self::Beam => "Beam",
            Self::Wall => "Wall",
            Self::Footing => "Foot",
            Self::Slab => "Slab",
            Self::Door => "Door",
            Self::Window => "Win",
            Self::Line2D => "Line",
            Self::Rect2D => "Rect",
            Self::Measure => "Meas",
            Self::Terraform => "Earth",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::OrbitPan => "Orbit Earth / Navigate 3D scene & select elements",
            Self::Column => "Place manual structural Column directly on Earth 3D",
            Self::Beam => "Draw manual structural Beam (click start & end on Earth 3D)",
            Self::Wall => "Draw manual shear/partition Wall (click start & end on Earth 3D)",
            Self::Footing => "Place manual isolated Footing on ground origin",
            Self::Slab => "Draw rectangular floor/roof Slab on active Story plane (2 corner clicks)",
            Self::Door => "Insert CSG Single Door (900x2100mm) by clicking any 3D Wall",
            Self::Window => "Insert CSG Window (1800x1400mm) by clicking any 3D Wall",
            Self::Line2D => "Draw 2D vector CAD line segment on Earth 3D",
            Self::Rect2D => "Draw 2D rectangular boundary / slab outline on Earth 3D",
            Self::Measure => "Measure geodesic distance across Earth / site coordinates",
            Self::Terraform => "Cycle 3D Earth sculpting & megaproject brush (Uplift / Carve / Seawall / Bridge)",
        }
    }

    pub fn icon(self) -> AppIcon {
        match self {
            Self::OrbitPan => AppIcon::CursorPan,
            Self::Column => AppIcon::Column,
            Self::Beam => AppIcon::Beam,
            Self::Wall => AppIcon::Wall,
            Self::Footing => AppIcon::Slab,
            Self::Slab => AppIcon::Layers,
            Self::Door => AppIcon::Wrench,
            Self::Window => AppIcon::Grid,
            Self::Line2D => AppIcon::LineSeg,
            Self::Rect2D => AppIcon::RectShape,
            Self::Measure => AppIcon::DimensionRuler,
            Self::Terraform => AppIcon::Mountain,
        }
    }

    pub fn is_active(
        self,
        _canvas_mode: SpatialCanvasMode,
        universal_canvas: &UniversalCanvasState,
        build_view: &BuildView,
    ) -> bool {
        use crate::views::universal_canvas::EarthBimTool;
        match self {
            Self::OrbitPan => {
                !universal_canvas.measure_active
                    && !universal_canvas.measure_3d.active
                    && universal_canvas.earth_bim_author.active_tool == EarthBimTool::None
                    && build_view.ground_author_tool == Ground3DAuthorTool::Orbit
                    && universal_canvas.active_tool == UniversalCanvasTool::SelectPan
            }
            Self::Column => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::Column
                    || build_view.ground_author_tool == Ground3DAuthorTool::Column
            }
            Self::Beam => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::Beam
                    || build_view.ground_author_tool == Ground3DAuthorTool::Beam
            }
            Self::Wall => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::Wall
                    || build_view.ground_author_tool == Ground3DAuthorTool::Wall
            }
            Self::Footing => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::Footing
                    || build_view.ground_author_tool == Ground3DAuthorTool::Footing
            }
            Self::Slab => universal_canvas.earth_bim_author.active_tool == EarthBimTool::Slab,
            Self::Door => universal_canvas.earth_bim_author.active_tool == EarthBimTool::Door,
            Self::Window => universal_canvas.earth_bim_author.active_tool == EarthBimTool::Window,
            Self::Line2D => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::None
                    && universal_canvas.active_tool == UniversalCanvasTool::Line
            }
            Self::Rect2D => {
                universal_canvas.earth_bim_author.active_tool == EarthBimTool::None
                    && universal_canvas.active_tool == UniversalCanvasTool::Rectangle
            }
            Self::Measure => {
                universal_canvas.measure_3d.active || universal_canvas.measure_active
            }
            Self::Terraform => universal_canvas.active_tool.is_earth_tool(),
        }
    }

    pub fn apply(
        self,
        spatial: &mut SpatialWorkspaceState,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
    ) -> SpatialHudActions {
        use crate::views::universal_canvas::EarthBimTool;
        let actions = SpatialHudActions::default();
        spatial.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
        universal_canvas.globe_mode = true;
        universal_canvas.measure_active = false;
        universal_canvas.measure_3d.active = false;
        universal_canvas.measure_3d.clear_pending();
        let zoom_in_if_high_altitude = |uc: &mut UniversalCanvasState| {
            if uc.world_map.zoom_level < 17.0 {
                let target = if uc.ground_origin_anchored {
                    uc.ground_origin_lat_lon
                } else {
                    uc.world_map.center_lat_lon
                };
                uc.ground_origin_lat_lon = target;
                uc.ground_origin_anchored = true;
                uc.earth_world.camera.tilt_deg = uc.earth_world.camera.tilt_deg.clamp(12.0, 48.0);
                uc.earth_world.start_fly_to(&uc.world_map, target.0, target.1, 18.2, "Earth 3D Draw");
            }
        };
        match self {
            Self::OrbitPan => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                spatial.push_trace("Earth 3D Orbit & Select mode", true);
            }
            Self::Column => {
                build_view.ground_author_tool = Ground3DAuthorTool::Column;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Column;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Column directly on Earth 3D (click point)", true);
            }
            Self::Beam => {
                build_view.ground_author_tool = Ground3DAuthorTool::Beam;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Beam;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Beam directly on Earth 3D (click 2 pts)", true);
            }
            Self::Wall => {
                build_view.ground_author_tool = Ground3DAuthorTool::Wall;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Wall;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Wall directly on Earth 3D (click 2 pts)", true);
            }
            Self::Footing => {
                build_view.ground_author_tool = Ground3DAuthorTool::Footing;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Footing;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Footing directly on Earth 3D (click point)", true);
            }
            Self::Slab => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Slab;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Slab on Earth 3D (click 2 opposite corners)", true);
            }
            Self::Door => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Door;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Insert Door: click any 3D Wall on Earth 3D", true);
            }
            Self::Window => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::Window;
                universal_canvas.earth_bim_author.pending_start_mm = None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                universal_canvas.ground_origin_anchored = true;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Insert Window: click any 3D Wall on Earth 3D", true);
            }
            Self::Line2D => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                universal_canvas.active_tool = UniversalCanvasTool::Line;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Vector Line directly on Earth 3D", true);
            }
            Self::Rect2D => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                universal_canvas.active_tool = UniversalCanvasTool::Rectangle;
                zoom_in_if_high_altitude(universal_canvas);
                spatial.push_trace("Draw Rectangle boundary directly on Earth 3D", true);
            }
            Self::Measure => {
                universal_canvas.measure_active = true;
                universal_canvas.measure_3d.active = true;
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                universal_canvas.active_tool = UniversalCanvasTool::SelectPan;
                spatial.push_trace(
                    "3D Measure active (Distance / Clear-Height / Area — click points or BIM vertices)",
                    true,
                );
            }
            Self::Terraform => {
                build_view.ground_author_tool = Ground3DAuthorTool::Orbit;
                universal_canvas.earth_bim_author.active_tool = EarthBimTool::None;
                let next_tool = match universal_canvas.active_tool {
                    UniversalCanvasTool::EarthUplift => UniversalCanvasTool::EarthCarve,
                    UniversalCanvasTool::EarthCarve => UniversalCanvasTool::EarthSeawall,
                    UniversalCanvasTool::EarthSeawall => UniversalCanvasTool::EarthBridge,
                    _ => UniversalCanvasTool::EarthUplift,
                };
                universal_canvas.active_tool = next_tool;
                spatial.push_trace(
                    format!("Earth Brush: {}", next_tool.short_label()),
                    true,
                );
            }
        }
        actions
    }
}


impl SpatialHudActions {
    pub fn merge(&mut self, other: Self) {
        self.sync_fem_and_earth |= other.sync_fem_and_earth;
        self.fit_camera |= other.fit_camera;
        self.export_archive |= other.export_archive;
        self.export_ifcx |= other.export_ifcx;
        self.export_earth_ifcx |= other.export_earth_ifcx;
        self.save_audit_note |= other.save_audit_note;
        self.toggle_theme |= other.toggle_theme;
        self.open_settings |= other.open_settings;
        self.switch_to_classic_ui |= other.switch_to_classic_ui;
        if other.toggle_n1_member.is_some() {
            self.toggle_n1_member = other.toggle_n1_member;
        }
        self.restore_n1_simulation |= other.restore_n1_simulation;
        self.run_auto_repair |= other.run_auto_repair;
        self.add_vault_folder |= other.add_vault_folder;
        if other.connect_indexeddb_vault.is_some() {
            self.connect_indexeddb_vault = other.connect_indexeddb_vault;
        }
        if other.connect_vault_path.is_some() {
            self.connect_vault_path = other.connect_vault_path;
        }
        if other.create_vault_path_and_name.is_some() {
            self.create_vault_path_and_name = other.create_vault_path_and_name;
        }
        self.disconnect_vault |= other.disconnect_vault;
        self.save_active_to_vault |= other.save_active_to_vault;
        self.refresh_vault |= other.refresh_vault;
        if other.open_vault_project.is_some() {
            self.open_vault_project = other.open_vault_project;
        }
        self.pick_local_context_file |= other.pick_local_context_file;
        self.pick_reference_image |= other.pick_reference_image;
        if other.anchor_and_build_site.is_some() {
            self.anchor_and_build_site = other.anchor_and_build_site;
        }
        self.apply_site_seismic |= other.apply_site_seismic;
        if other.fly_to_next_world_building.is_some() {
            self.fly_to_next_world_building = other.fly_to_next_world_building;
        }
        if other.rotate_active_world_heading_deg.is_some() {
            self.rotate_active_world_heading_deg = other.rotate_active_world_heading_deg;
        }
        self.undo |= other.undo;
        self.redo |= other.redo;
        self.run_district_hazard_audit |= other.run_district_hazard_audit;
        self.ingest_ai_real_building_capture |= other.ingest_ai_real_building_capture;
        if other.run_structural_retrofit.is_some() {
            self.run_structural_retrofit = other.run_structural_retrofit;
        }
        self.toggle_retrofit_before_after |= other.toggle_retrofit_before_after;
        self.export_retrofit_delta_ifcx |= other.export_retrofit_delta_ifcx;
        if other.run_crc_cascade_screening.is_some() {
            self.run_crc_cascade_screening = other.run_crc_cascade_screening;
        }
        self.export_crc_cascade_ifcx |= other.export_crc_cascade_ifcx;
        self.run_subsurface_ssi_sync |= other.run_subsurface_ssi_sync;
        self.export_subsurface_ssi_ifcx |= other.export_subsurface_ssi_ifcx;
        self.capture_ifcx_baseline |= other.capture_ifcx_baseline;
        self.run_ifcx_visual_diff |= other.run_ifcx_visual_diff;
        self.export_ifcx_diff_manifest |= other.export_ifcx_diff_manifest;
        self.export_vector_dossier_svg |= other.export_vector_dossier_svg;
        self.run_portfolio_retrofit |= other.run_portfolio_retrofit;
        self.export_portfolio_retrofit_ifcx |= other.export_portfolio_retrofit_ifcx;
        self.run_async_ground_motion_replay |= other.run_async_ground_motion_replay;
        self.export_ground_motion_replay_ifcx |= other.export_ground_motion_replay_ifcx;
        self.open_accelerogram_file_picker |= other.open_accelerogram_file_picker;
        self.export_fragility_loss_ifcx |= other.export_fragility_loss_ifcx;
        self.run_shm_digital_twin |= other.run_shm_digital_twin;
        self.open_shm_telemetry_picker |= other.open_shm_telemetry_picker;
        self.export_shm_atc20_ifcx |= other.export_shm_atc20_ifcx;
        self.run_evacuation_routing |= other.run_evacuation_routing;
        self.export_evacuation_ifcx |= other.export_evacuation_ifcx;
        if other.connect_shm_ws.is_some() {
            self.connect_shm_ws = other.connect_shm_ws;
        }
        self.disconnect_shm_ws |= other.disconnect_shm_ws;
        self.export_watchdog_ifcx |= other.export_watchdog_ifcx;
        if other.run_gpu_monte_carlo.is_some() {
            self.run_gpu_monte_carlo = other.run_gpu_monte_carlo;
        }
        self.export_monte_carlo_ifcx |= other.export_monte_carlo_ifcx;
        if other.create_checkpoint_label.is_some() {
            self.create_checkpoint_label = other.create_checkpoint_label;
        }
        self.approve_checkpoint |= other.approve_checkpoint;
        self.run_ifcx_three_way_merge |= other.run_ifcx_three_way_merge;
        if other.commit_ifcx_merge_checkpoint.is_some() {
            self.commit_ifcx_merge_checkpoint = other.commit_ifcx_merge_checkpoint;
        }
        self.export_bcf_21_xml |= other.export_bcf_21_xml;
        self.refresh_district_risk_field |= other.refresh_district_risk_field;
        self.export_collab_bundle_ifcx |= other.export_collab_bundle_ifcx;
        if other.run_trade_study.is_some() {
            self.run_trade_study = other.run_trade_study;
        }
        if other.adopt_trade_study_scenario.is_some() {
            self.adopt_trade_study_scenario = other.adopt_trade_study_scenario;
        }
        self.export_trade_study_ifcx |= other.export_trade_study_ifcx;
        self.run_permit_compliance |= other.run_permit_compliance;
        self.export_permit_annex_svg |= other.export_permit_annex_svg;
        self.open_collab_bundle_picker |= other.open_collab_bundle_picker;
        if other.connect_collab_relay.is_some() {
            self.connect_collab_relay = other.connect_collab_relay;
        }
        self.disconnect_collab_relay |= other.disconnect_collab_relay;
        self.sync_peer_relay_delta |= other.sync_peer_relay_delta;
        self.run_eigenflow_studio |= other.run_eigenflow_studio;
        self.toggle_eigenflow_3d |= other.toggle_eigenflow_3d;
        self.export_eigenflow_ifcx |= other.export_eigenflow_ifcx;
        self.export_eigenflow_svg |= other.export_eigenflow_svg;
        if other.eigenflow_select_element.is_some() {
            self.eigenflow_select_element = other.eigenflow_select_element;
        }
        if other.eigenflow_set_lambda.is_some() {
            self.eigenflow_set_lambda = other.eigenflow_set_lambda;
        }
        if other.eigenflow_set_pattern.is_some() {
            self.eigenflow_set_pattern = other.eigenflow_set_pattern;
        }
        self.run_extreme_events |= other.run_extreme_events;
        self.toggle_extreme_events_3d |= other.toggle_extreme_events_3d;
        self.export_extreme_events_ifcx |= other.export_extreme_events_ifcx;
        self.export_extreme_events_svg |= other.export_extreme_events_svg;
        if other.extreme_send_to_eigenflow.is_some() {
            self.extreme_send_to_eigenflow = other.extreme_send_to_eigenflow;
        }
        self.run_isolation_studio |= other.run_isolation_studio;
        self.toggle_isolation_3d |= other.toggle_isolation_3d;
        self.export_isolation_ifcx |= other.export_isolation_ifcx;
        self.export_isolation_svg |= other.export_isolation_svg;
        self.run_wind_studio |= other.run_wind_studio;
        self.toggle_wind_3d |= other.toggle_wind_3d;
        self.export_wind_ifcx |= other.export_wind_ifcx;
        self.export_wind_svg |= other.export_wind_svg;
        self.run_shear_wall_studio |= other.run_shear_wall_studio;
        self.toggle_shear_wall_3d |= other.toggle_shear_wall_3d;
        self.export_shear_wall_ifcx |= other.export_shear_wall_ifcx;
        self.export_shear_wall_svg |= other.export_shear_wall_svg;
        self.run_connection_studio |= other.run_connection_studio;
        self.toggle_connection_3d |= other.toggle_connection_3d;
        self.export_connection_ifcx |= other.export_connection_ifcx;
        self.export_connection_svg |= other.export_connection_svg;
        self.run_prestress_studio |= other.run_prestress_studio;
        self.toggle_prestress_3d |= other.toggle_prestress_3d;
        self.export_prestress_ifcx |= other.export_prestress_ifcx;
        self.export_prestress_svg |= other.export_prestress_svg;
        self.run_composite_studio |= other.run_composite_studio;
        self.toggle_composite_3d |= other.toggle_composite_3d;
        self.export_composite_ifcx |= other.export_composite_ifcx;
        self.export_composite_svg |= other.export_composite_svg;
        self.run_reliability_studio |= other.run_reliability_studio;
        self.toggle_reliability_3d |= other.toggle_reliability_3d;
        self.export_reliability_ifcx |= other.export_reliability_ifcx;
        self.export_reliability_svg |= other.export_reliability_svg;
        self.run_foundation_studio |= other.run_foundation_studio;
        self.toggle_foundation_3d |= other.toggle_foundation_3d;
        self.export_foundation_ifcx |= other.export_foundation_ifcx;
        self.export_foundation_svg |= other.export_foundation_svg;
        self.run_construction_lca_studio |= other.run_construction_lca_studio;
        self.toggle_construction_3d |= other.toggle_construction_3d;
        self.export_construction_ifcx |= other.export_construction_ifcx;
        self.export_construction_svg |= other.export_construction_svg;
        self.export_master_dossier_svg |= other.export_master_dossier_svg;
        self.run_zoning_agent |= other.run_zoning_agent;
        self.toggle_zoning_3d |= other.toggle_zoning_3d;
        self.export_zoning_ifcx |= other.export_zoning_ifcx;
        self.run_spatial_program |= other.run_spatial_program;
        self.toggle_program_3d |= other.toggle_program_3d;
        self.export_program_ifcx |= other.export_program_ifcx;
        self.run_massing_study |= other.run_massing_study;
        if other.adopt_massing_to_bim.is_some() {
            self.adopt_massing_to_bim = other.adopt_massing_to_bim;
        }
        self.toggle_massing_3d |= other.toggle_massing_3d;
        self.export_massing_ifcx |= other.export_massing_ifcx;
        if other.run_design_pipeline.is_some() {
            self.run_design_pipeline = other.run_design_pipeline.clone();
        }
        self.export_feasibility_s115 |= other.export_feasibility_s115;
        self.export_design_ifcx |= other.export_design_ifcx;
        self.run_solar_envelope |= other.run_solar_envelope;
        self.toggle_solar_3d |= other.toggle_solar_3d;
        self.export_solar_ifcx |= other.export_solar_ifcx;
        self.run_daylight_interior |= other.run_daylight_interior;
        self.toggle_daylight_3d |= other.toggle_daylight_3d;
        self.export_daylight_ifcx |= other.export_daylight_ifcx;
        self.run_mep_systems |= other.run_mep_systems;
        self.toggle_mep_3d |= other.toggle_mep_3d;
        self.export_mep_ifcx |= other.export_mep_ifcx;
        self.run_clash_guardrail |= other.run_clash_guardrail;
        self.toggle_clash_3d |= other.toggle_clash_3d;
        self.auto_resolve_clashes |= other.auto_resolve_clashes;
        self.export_clash_ifcx |= other.export_clash_ifcx;
        self.run_urban_utilities |= other.run_urban_utilities;
        self.toggle_urban_utilities_3d |= other.toggle_urban_utilities_3d;
        self.toggle_urban_utilities_xray |= other.toggle_urban_utilities_xray;
        self.export_urban_utilities_ifcx |= other.export_urban_utilities_ifcx;
        if other.promote_city_zone_to_bim.is_some() {
            self.promote_city_zone_to_bim = other.promote_city_zone_to_bim;
        }
        if other.replace_osm_footprint_lod400.is_some() {
            self.replace_osm_footprint_lod400 = other.replace_osm_footprint_lod400;
        }
        self.run_road_intersections |= other.run_road_intersections;
        self.toggle_roundabout_mode |= other.toggle_roundabout_mode;
        self.export_intersections_ifcx |= other.export_intersections_ifcx;
        self.export_mep_s116 |= other.export_mep_s116;
        self.export_clash_s117 |= other.export_clash_s117;
        self.export_city_infra_s118 |= other.export_city_infra_s118;
        self.export_drafting_ifcx |= other.export_drafting_ifcx;
        self.export_vg_filtered_ifcx |= other.export_vg_filtered_ifcx;
        self.export_flattened_ifcx |= other.export_flattened_ifcx;
        self.export_delta_ifcx |= other.export_delta_ifcx;
        self.export_variant_set_ifcx |= other.export_variant_set_ifcx;
        self.export_variant_csv |= other.export_variant_csv;
        self.export_variant_latex |= other.export_variant_latex;
        if other.apply_eigengate_retrofit_candidate.is_some() {
            self.apply_eigengate_retrofit_candidate = other.apply_eigengate_retrofit_candidate;
        }
        self.export_sweep_ifcx |= other.export_sweep_ifcx;
        self.export_sweep_csv |= other.export_sweep_csv;
        self.export_sweep_latex |= other.export_sweep_latex;
        self.export_sweep_svg |= other.export_sweep_svg;
        self.auto_grade_pad |= other.auto_grade_pad;
        self.run_eigen_fusion_audit |= other.run_eigen_fusion_audit;
        self.run_eigen_fusion_auto_converge |= other.run_eigen_fusion_auto_converge;
        self.export_eigen_fusion_latex |= other.export_eigen_fusion_latex;
        self.export_eigen_fusion_csv |= other.export_eigen_fusion_csv;
        self.export_eigen_fusion_ifcx |= other.export_eigen_fusion_ifcx;
        self.toggle_eigen_fusion_3d |= other.toggle_eigen_fusion_3d;
        self.export_eigen_fusion_s119 |= other.export_eigen_fusion_s119;
        self.export_rebar_bbs_s120 |= other.export_rebar_bbs_s120;
        self.export_force_diagrams_s121 |= other.export_force_diagrams_s121;
        self.export_measurements_3d_ifcx |= other.export_measurements_3d_ifcx;
        self.export_sheet_s122_drift_slab |= other.export_sheet_s122_drift_slab;
        self.export_sheet_s123_site_audit |= other.export_sheet_s123_site_audit;
        self.export_site_audit_csv |= other.export_site_audit_csv;
        self.export_site_audit_json |= other.export_site_audit_json;
        self.export_earthwork_csv |= other.export_earthwork_csv;
        self.export_earthwork_json |= other.export_earthwork_json;
        self.export_review_pins_ifcx |= other.export_review_pins_ifcx;
        self.export_unified_dossier_binder |= other.export_unified_dossier_binder;
        self.export_ded_drawing_set |= other.export_ded_drawing_set;
        self.export_vv_certificate_s099 |= other.export_vv_certificate_s099;
        if other.load_starter_template.is_some() {
            self.load_starter_template = other.load_starter_template;
        }
        if other.restore_recovery_slot.is_some() {
            self.restore_recovery_slot = other.restore_recovery_slot;
        }
        self.save_direct_disk |= other.save_direct_disk;
        self.export_boq_rab_csv |= other.export_boq_rab_csv;
        self.export_boq_rab_json |= other.export_boq_rab_json;
        self.export_member_summary_csv |= other.export_member_summary_csv;
        self.export_member_summary_json |= other.export_member_summary_json;
        self.export_bcf_register_csv |= other.export_bcf_register_csv;
        self.export_bcf_register_json |= other.export_bcf_register_json;
    }
}
