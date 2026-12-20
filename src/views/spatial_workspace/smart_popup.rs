//! Shared Smart Selection target helpers and active structural lens colorbar strip.

use super::*;
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui};

use crate::core::BimProject;
use crate::icons::AppIcon;
use crate::theme::MacTheme;

impl SpatialWorkspaceState {
    pub(super) fn sync_edit_draft_from_target(&mut self, target: SmartSelectionTarget, project: &BimProject) {
        match target {
            SmartSelectionTarget::Column(id) => {
                if let Some(c) = project.columns.iter().find(|c| c.id == id) {
                    self.edit_width_mm = c.width_mm;
                    self.edit_depth_mm = c.depth_mm;
                    self.edit_rot_deg = c.rotation_deg;
                    self.edit_profile_name = c.profile_name.clone();
                }
            }
            SmartSelectionTarget::Beam(id) => {
                if let Some(r) = project.runs.iter().find(|r| r.id == id) {
                    self.edit_width_mm = r.width_mm;
                    self.edit_depth_mm = r.depth_mm;
                    self.edit_profile_name = r.profile_name.clone();
                }
            }
            SmartSelectionTarget::Footing(id) => {
                if let Some(f) = project.footings.iter().find(|f| f.id == id) {
                    self.edit_width_mm = f.width_mm;
                    self.edit_length_mm = f.length_mm;
                    self.edit_thickness_mm = f.thickness_mm;
                }
            }
            SmartSelectionTarget::Wall(id) => {
                if let Some(w) = project.walls.iter().find(|w| w.id == id) {
                    self.edit_thickness_mm = w.thickness_mm;
                    self.edit_is_structural = w.is_structural;
                }
            }
            _ => {}
        }
    }

    pub(super) fn describe_target(
        target: SmartSelectionTarget,
        project: &BimProject,
    ) -> (String, String, AppIcon) {
        match target {
            SmartSelectionTarget::Column(id) => {
                if let Some(c) = project.columns.iter().find(|c| c.id == id) {
                    let z0 = project.level_elevation(c.base_level_id) / 1000.0;
                    let z1 = project.level_elevation(c.top_level_id) / 1000.0;
                    (
                        c.name.clone(),
                        format!(
                            "Column • {:.0}x{:.0} mm • Elev {:.1}m -> {:.1}m",
                            c.width_mm, c.depth_mm, z0, z1
                        ),
                        AppIcon::Column,
                    )
                } else {
                    (format!("Column #{id}"), "Removed or missing".to_string(), AppIcon::Column)
                }
            }
            SmartSelectionTarget::Beam(id) => {
                if let Some(r) = project.runs.iter().find(|r| r.id == id) {
                    (
                        r.name.clone(),
                        format!(
                            "Beam/Run • L={:.2}m • {:.0}x{:.0} mm",
                            r.start.dist(r.end) * 0.001,
                            r.width_mm,
                            r.depth_mm
                        ),
                        AppIcon::Beam,
                    )
                } else {
                    (format!("Beam #{id}"), "Removed or missing".to_string(), AppIcon::Beam)
                }
            }
            SmartSelectionTarget::Wall(id) => {
                if let Some(w) = project.walls.iter().find(|w| w.id == id) {
                    (
                        w.name.clone(),
                        format!(
                            "Wall • L={:.2}m • t={:.0} mm • {} opening(s)",
                            w.length_mm() * 0.001,
                            w.thickness_mm,
                            w.openings.len()
                        ),
                        AppIcon::Wall,
                    )
                } else {
                    (format!("Wall #{id}"), "Removed or missing".to_string(), AppIcon::Wall)
                }
            }
            SmartSelectionTarget::Footing(id) => {
                if let Some(f) = project.footings.iter().find(|f| f.id == id) {
                    (
                        f.name.clone(),
                        format!(
                            "Isolated Footing • {:.0}x{:.0}x{:.0} mm",
                            f.width_mm, f.length_mm, f.thickness_mm
                        ),
                        AppIcon::Slab,
                    )
                } else {
                    (format!("Footing #{id}"), "Removed or missing".to_string(), AppIcon::Slab)
                }
            }
            SmartSelectionTarget::Slab(id) => {
                if let Some(s) = project.slabs.iter().find(|s| s.id == id) {
                    (
                        s.name.clone(),
                        format!(
                            "Structural {} • t={:.0} mm • {} opening(s)",
                            if s.is_roof { "Roof" } else { "Slab" },
                            s.thickness_mm,
                            s.openings.len()
                        ),
                        AppIcon::Slab,
                    )
                } else {
                    (format!("Slab #{id}"), "Removed or missing".to_string(), AppIcon::Slab)
                }
            }
            SmartSelectionTarget::SketchEntity(id) => (
                format!("CAD Sketch #{id}"),
                "2D Vector Annotation Entity".to_string(),
                AppIcon::Pencil,
            ),
            SmartSelectionTarget::EarthSite { lat, lon } => (
                "Earth Site Location".to_string(),
                format!("WGS84 Lat {:.4}°, Lon {:.4}°", lat, lon),
                AppIcon::Globe,
            ),
        }
    }

    /// Renders a compact lens colorbar legend inside Dynamic Island whenever a structural
    /// visualization lens (`DCR%`, `EigenGate`, `Moment/Force`, `Deformed`, `Modal`, `4D`) is active.
    pub(super) fn render_active_lens_colorbar_strip(
        &self,
        ui: &mut Ui,
        theme: &MacTheme,
        max_dcr: f64,
        min_eigengate: f64,
        fem_cache: &crate::views::universal_canvas::EarthStructuralRenderCache,
        active_modal_mode: usize,
        panel_w: f32,
    ) {
        if self.active_lens == SpatialLens::Clean {
            return;
        }
        let strip_w = (panel_w - 8.0).max(160.0);
        Frame::new()
            .fill(theme.bg_sidebar.gamma_multiply(0.85))
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.8, theme.border_subtle))
            .inner_margin(Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.set_max_width(strip_w);
                ui.horizontal_wrapped(|ui| {
                    match self.active_lens {
                        SpatialLens::DcrHeatmap => {
                            ui.label(
                                RichText::new("DCR% Legend:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("<50% Optimal", theme.accent_green),
                                ("50–70% Mod", Color32::from_rgb(56, 189, 248)),
                                ("70–85% High", theme.accent_orange),
                                (">85% Crit", theme.accent_red),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Peak {max_dcr:.0}%"))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::EigenGateRedundancy => {
                            ui.label(
                                RichText::new("EigenGate Legend:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("<0.60 Fragile", theme.accent_red),
                                ("0.60–0.70 Warn", theme.accent_orange),
                                ("0.70–0.85 Good", Color32::from_rgb(56, 189, 248)),
                                (">0.85 Redundant", theme.accent_green),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Min {min_eigengate:.2}"))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::AxialForce
                        | SpatialLens::ShearForce
                        | SpatialLens::BendingMoment => {
                            ui.label(
                                RichText::new("Force Diagrams:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            ui.colored_label(
                                Color32::from_rgb(244, 63, 94),
                                RichText::new("■ Beam 3D BMD (kNm)").size(9.2),
                            );
                            ui.colored_label(
                                Color32::from_rgb(192, 132, 252),
                                RichText::new("■ Col Moment/Shear Fin").size(9.2),
                            );
                            ui.label(
                                RichText::new("3D Force Ribbon Active (kNm / kN)")
                                    .size(9.2)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::DeformedShape => {
                            ui.label(
                                RichText::new("6-DOF Deformed:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Low", Color32::from_rgb(208, 235, 225)),
                                ("Mid", Color32::from_rgb(91, 146, 165)),
                                ("High", Color32::from_rgb(245, 158, 11)),
                                ("Peak Sway", Color32::from_rgb(244, 63, 94)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!(
                                    "Δmax {:.1}mm • Drift {:.2}%",
                                    fem_cache.max_disp_mm,
                                    fem_cache.max_story_drift_ratio * 100.0
                                ))
                                .size(9.2)
                                .monospace()
                                .color(theme.text_primary),
                            );
                        }
                        SpatialLens::ModalVibration => {
                            ui.label(
                                RichText::new("Modal Eigenmode:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Node Base", Color32::from_rgb(208, 235, 225)),
                                ("Mid Amp", Color32::from_rgb(91, 146, 165)),
                                ("Peak Mode", Color32::from_rgb(244, 63, 94)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            let slot = active_modal_mode.min(fem_cache.modal_modes.len().saturating_sub(1));
                            if let Some(m) = fem_cache.modal_modes.get(slot) {
                                ui.label(
                                    RichText::new(format!(
                                        "M{} • T={:.2}s • f={:.2}Hz",
                                        m.mode_number, m.period_s, m.frequency_hz
                                    ))
                                    .size(9.2)
                                    .monospace()
                                    .color(theme.text_primary),
                                );
                            }
                        }
                        SpatialLens::TimeHistoryReplay => {
                            ui.label(
                                RichText::new("EQ Plastic Hinges:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Elastic", Color32::from_rgb(91, 146, 165)),
                                ("IO", Color32::from_rgb(10, 132, 255)),
                                ("LS", Color32::from_rgb(255, 159, 10)),
                                ("CP", Color32::from_rgb(255, 69, 58)),
                                ("Mech", Color32::from_rgb(191, 90, 242)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                        }
                        SpatialLens::ShmDigitalTwin => {
                            ui.label(
                                RichText::new("SHM Stiffness Retention:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Intact >=88%", Color32::from_rgb(34, 197, 94)),
                                ("Warning 72-88%", Color32::from_rgb(245, 158, 11)),
                                ("Severe <72%", Color32::from_rgb(239, 68, 68)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                        }
                        SpatialLens::Erection4D => {
                            ui.label(
                                RichText::new("4D Erection:")
                                    .size(9.3)
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            for (lbl, col) in [
                                ("Ground", Color32::from_rgb(16, 185, 129)),
                                ("Mid Levels", Color32::from_rgb(56, 189, 248)),
                                ("Upper / Roof", Color32::from_rgb(251, 191, 36)),
                            ] {
                                ui.colored_label(col, RichText::new(format!("■ {lbl}")).size(9.2));
                            }
                            ui.label(
                                RichText::new(format!("Day {} Timeline", self.active_4d_day))
                                    .size(9.3)
                                    .monospace()
                                    .color(theme.text_primary),
                            );
                        }
                        SpatialLens::Clean => {}
                    }
                });
            });
    }
}
