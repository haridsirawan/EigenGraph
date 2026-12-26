//! gis/mod.rs — GIS Site Inception & Geotechnical Foundation Suite (Phases 23–26).
//!
//! Provides Web Mercator Slippy Map Quadtree Engine (`walkers`), Geodetic CRS transformations (`proj4rs`),
//! Digital Elevation Model (DEM) TIN Surface Meshing, Borehole Stratigraphy, and PusGeN Seismic Spectrum Integration.

pub mod map_widget;
pub mod crs_projection;
pub mod tin_surface;
pub mod earth_globe;
pub mod world_index;
pub mod vector_layers;
pub mod dem_stream;
pub mod neighborhood_physics;
pub mod world_vectors;
pub mod city_builder;
pub mod city_promotion;
pub mod district_hazard;
pub mod urban_utilities;
pub mod real_world_stream;
pub mod earth_tiles;
pub mod earth_dem_tiles;
pub mod earth_osm_tiles;
pub mod site_parcel;
pub mod terrain_analysis;

pub use terrain_analysis::{
    compute_parcel_profile_transect, evaluate_live_slope_hazard_grid, extract_live_dem_contours,
    sample_terrain_elevation_profile, LiveContourSegment, LiveContourSet, SlopeHazardCell,
    SlopeHazardClass, SlopeHazardGridReport, TerrainElevationProfile, TerrainProfileSample,
};
pub use tin_surface::{DrainageFlowPath, DrainagePondingSink, SiteDrainageReport};

pub use site_parcel::{
    build_parcel_from_osm_building, build_rectangular_site_parcel, build_site_fitted_bim_project,
    build_site_fitted_bim_project_with_config, build_site_parcel_from_lat_lon,
    build_site_parcel_ifcx_node, check_point_against_parcel_enu,
    compute_parcel_principal_azimuth_deg, grade_tin_to_site_parcel,
    min_distance_to_polygon_edge_m, point_in_polygon_enu, snap_enu_to_parcel_buildable,
    ParcelGradingReport, ParcelSetbackCheck, SiteFrameConfig, SiteFrameGenerationReport,
    SiteFrameSystem, SiteParcelBoundary, NS_EG_SITE_PARCEL,
};

pub use earth_osm_tiles::{
    parse_overpass_tile_json, EarthOsmContextCache, LiveOsmBuilding, LiveOsmRoad, LiveOsmWaterway,
    OsmTileKey, OsmTilePayload, OSM_MIN_DISPLAY_ZOOM, OSM_MIN_STREAM_ZOOM,
    OSM_TILE_CACHE_CAPACITY, OSM_TILE_ZOOM,
};

pub use earth_dem_tiles::{
    decode_terrarium_rgb, DemCursorTelemetry, DemTileGrid, DemTileKey, EarthDemTileCache,
    DEM_CACHE_CAPACITY, DEM_GRID_RES, DEM_MAX_ZOOM, DEM_MIN_ZOOM,
};

pub use earth_tiles::{
    compute_visible_tiles, tile_bounds_lat_lon, EarthTileAtlasCache, EarthTileKey,
    PendingTileUpload, RealEarthBasemapMode, ResolvedEarthTile, EARTH_TILE_ATLAS_LAYERS,
    EARTH_TILE_SIZE,
};

pub use real_world_stream::{
    build_elevation_sample_grid, build_real_world_bundle_from_payloads,
    build_real_world_ifcx_node, build_tin_from_elevation_grid,
    compute_real_world_site_hazard_profile, parse_nominatim_geocode_json,
    parse_open_meteo_elevation_to_tin, parse_osm_building_semantics_tags,
    parse_overpass_osm_to_geobim, parse_overpass_osm_to_geobim_with_semantics, parse_raw_lat_lon,
    search_offline_city_catalog, synthesize_offline_real_world_bundle, OsmBuildingSemantics,
    OsmRoofShape, RealWorldGeocodeHit, RealWorldSiteBundle, RealWorldSiteHazardProfile,
    NS_EG_REAL_WORLD_SITE,
};

pub use city_promotion::{
    detect_and_evaluate_road_intersections, promote_city_building_to_bim,
    CityIntersectionConfig, CityIntersectionNetworkReport, CityIntersectionsIfcxOverlay,
    CityRoadIntersection, CityToBimPromotionSummary, IntersectionKind, IntersectionLosGrade,
    NS_EG_CITY_INTERSECTIONS,
};

pub use urban_utilities::{
    evaluate_urban_utilities, UrbanUtilitiesConfig, UrbanUtilitiesIfcxOverlay,
    UrbanUtilitiesReport, UrbanUtilityCapacityBalance, UrbanUtilityDiscipline,
    UrbanUtilityPlantNode3D, UrbanUtilitySegment3D, NS_EG_URBAN_UTILITIES,
};

pub use district_hazard::{
    evaluate_district_flood, evaluate_district_multi_hazard,
    evaluate_seismic_wave_displacement_m, to_ifcx_hazard_node, DistrictFloodAssessment,
    DistrictHazardConfig, DistrictMultiHazardReport, VenturiStreamlineSegment,
    NS_EG_DISTRICT_HAZARD,
};

pub use city_builder::{
    BuildingShadowQuad, CityAmbienceConfig, CityDistrictMetrics, ForestTreeInstance,
    IfcxCityScene, IfcxGradedPad, IfcxRoadKind, IfcxRoadSegment, IfcxSpatialZone, IfcxZoneKind,
    ProceduralCityBuilding, RoadDrawMode, RoadParcelSnapHit, RoadProfileSample,
    TrafficVehicleSample, ZoneDensityTier, NS_EG_CITY_BUILDING, NS_EG_CITY_PAD, NS_EG_CITY_ROAD,
    NS_EG_CITY_ZONE,
};

pub use world_vectors::{
    TileSource, VectorEarthPalette, VectorEarthTheme, WORLD_INLAND_WATERS, WORLD_LANDMASSES,
    WORLD_MAJOR_RIVERS, WORLD_MOUNTAIN_RIDGES,
};

pub use map_widget::{
    SiteGeodeticPin, SlippyMapState, SlippyMapTelemetry, WebMercator,
    EARTH_HALF_CIRCUMFERENCE, EARTH_RADIUS_METERS, GLOBAL_CITY_CATALOG, MAX_LATITUDE, MIN_LATITUDE,
};

pub use world_index::{
    GeoPlacementSource, WorldBuildingProxy, WorldClusterBeacon, WorldPortfolioFilter,
    WorldPortfolioSummary, WorldSpatialIndex, STAGING_CAMPUS_ORIGIN, WORLD_INDEX_FILENAME,
};

pub use vector_layers::{
    parse_geojson_features, UrbanVectorFeature, UrbanVectorKind, UrbanVectorLayerCache,
};

pub use dem_stream::{build_tin_from_3d_triangles, parse_survey_xyz_to_tin};

pub use neighborhood_physics::{
    bim_footprint_hull_m, evaluate_neighborhood_coupling, polygon_min_distance_m,
    NeighborPoundingContact, NeighborhoodAuditReport, PoundingSeverity,
};

pub use earth_globe::{
    estimate_baseline_elevation_m, great_circle_arc, is_point_on_landmass,
    lat_lon_to_unit_sphere, nice_metric_scale_bar, unit_sphere_to_lat_lon, EarthBiome,
    EarthBrushAction, EarthCellMod, EarthMegastructure, EarthScenario, GlobeCamera,
    GlobeFlyTarget, GlobeScreenTransform, MegastructureKind, PlanetaryVitals,
    PlanetaryWorldState,
};

pub use crs_projection::{
    GeoProjectionEngine, IfcMapConversionMatrix, UtmZoneInfo,
    UTM_FALSE_EASTING, UTM_FALSE_NORTHING_SOUTH, UTM_SCALE_FACTOR_CENTRAL,
    WGS84_FIRST_ECCENTRICITY_SQ, WGS84_FLATTENING, WGS84_SECOND_ECCENTRICITY_SQ,
    WGS84_SEMI_MAJOR_AXIS, WGS84_SEMI_MINOR_AXIS,
};

pub use tin_surface::{
    ContourPolyline, CutFillVolumeReport, DemTerrainPreset, SiteTerraformIfcxOverlay,
    TerrainSculptBrush, TerrainSculptConfig, TerrainSculptStrokeResult, TinPoint, TinSurfaceMesh,
    TinTriangle,
};
