//! Dynamic Island Slash Command autocomplete drawer.

use super::*;
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2};

use crate::icons::{self, AppIcon};
use crate::models::{DatabaseComponent, ProjectItem, StructuralMember};
use crate::theme::MacTheme;
use crate::views::{AiAssistantView, BuildView, UniversalCanvasState};

impl SpatialWorkspaceState {
    /// Shared `/` Slash Command Autocomplete card used in both Side Panel and Collapsed Command Dock.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_slash_palette_box(
        &mut self,
        ui: &mut Ui,
        theme: &MacTheme,
        universal_canvas: &mut UniversalCanvasState,
        build_view: &mut BuildView,
        ai_assistant: &mut AiAssistantView,
        members: &[StructuralMember],
        projects: &[ProjectItem],
        db_components: &mut Vec<DatabaseComponent>,
        pal_w: f32,
        max_h: f32,
        salt: &str,
    ) -> SpatialHudActions {
        let mut actions = SpatialHudActions::default();
        let raw_trimmed = self.command_input.trim_start();
        let lower_trimmed = raw_trimmed.to_ascii_lowercase();
        let fly_query_opt = if let Some(rest) = lower_trimmed
            .strip_prefix("/fly ")
            .or_else(|| lower_trimmed.strip_prefix("/go "))
            .or_else(|| lower_trimmed.strip_prefix("/loc "))
        {
            let prefix_len = raw_trimmed.len() - rest.len();
            Some(raw_trimmed[prefix_len..].trim().to_string())
        } else {
            None
        };

        if let Some(fly_query) = fly_query_opt {
            use crate::core::gis::{
                parse_raw_lat_lon, search_offline_city_catalog, RealWorldGeocodeHit,
            };
            let q_low = fly_query.to_ascii_lowercase();
            let now_secs = ui.ctx().input(|i| i.time);
            if fly_query.len() >= 3
                && parse_raw_lat_lon(&fly_query).is_none()
                && q_low != self.fly_geocode_last_query
                && (self.fly_geocode_last_dispatch_secs == 0.0
                    || now_secs - self.fly_geocode_last_dispatch_secs >= 0.45)
            {
                self.fly_geocode_last_query = q_low.clone();
                self.fly_geocode_last_dispatch_secs = now_secs;
                self.geo_stream_busy = true;
                let _ = crate::core::web_bridge::geo_stream_geocode(&fly_query);
            }

            let mut suggestions: Vec<RealWorldGeocodeHit> =
                search_offline_city_catalog(&fly_query);
            if fly_query.len() >= 2 {
                for live in &self.geo_search_hits {
                    let matches_q = live.display_name.to_ascii_lowercase().contains(&q_low)
                        || q_low == self.fly_geocode_last_query;
                    if !matches_q {
                        continue;
                    }
                    let dup = suggestions.iter().any(|s| {
                        (s.lat - live.lat).abs() < 0.01 && (s.lon - live.lon).abs() < 0.01
                    });
                    if !dup {
                        suggestions.push(live.clone());
                    }
                }
            }
            suggestions.truncate(10);

            let mut chosen_hit: Option<RealWorldGeocodeHit> = None;
            let mut trigger_web_search = false;
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin::symmetric(2, 4))
                .show(ui, |ui| {
                    ui.set_width(pal_w);
                    ui.set_max_width(pal_w);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    ui.horizontal(|ui| {
                        icons::icon_label(
                            ui,
                            AppIcon::MapPin,
                            12.5,
                            theme.accent_blue,
                            "Fly to Place",
                            11.5,
                            theme.text_primary,
                            true,
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let hint = if self.geo_stream_busy {
                                "Searching..."
                            } else {
                                "Enter to fly • Live Search • Esc"
                            };
                            ui.label(RichText::new(hint).size(9.5).color(theme.text_muted));
                        });
                    });
                    ui.add_space(4.0);
                    Self::horizontal_slide_tray(
                        ui,
                        theme,
                        salt,
                        pal_w,
                        max_h.clamp(78.0, 96.0),
                        |ui| {
                            for hit in &suggestions {
                                let short_name = if hit.display_name.chars().count() > 22 {
                                    let p: String = hit.display_name.chars().take(21).collect();
                                    format!("{p}…")
                                } else {
                                    hit.display_name.clone()
                                };
                                Frame::new()
                                    .fill(theme.bg_card.gamma_multiply(0.88))
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(0.8, theme.border_subtle))
                                    .inner_margin(Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_width(164.0);
                                        ui.set_max_width(164.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(150.0);
                                            ui.set_max_width(150.0);
                                            if icons::icon_button(
                                                ui,
                                                AppIcon::MapPin,
                                                &short_name,
                                                10.0,
                                                theme.accent_blue,
                                                theme.accent_blue.gamma_multiply(0.12),
                                                Stroke::NONE,
                                                CornerRadius::same(6),
                                                Vec2::new(148.0, 22.0),
                                            )
                                            .on_hover_text(&hit.display_name)
                                            .clicked()
                                            {
                                                chosen_hit = Some(hit.clone());
                                            }
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {:.3}, {:.3}",
                                                    hit.category, hit.lat, hit.lon
                                                ))
                                                .size(8.6)
                                                .monospace()
                                                .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                            if fly_query.len() >= 2 {
                                Frame::new()
                                    .fill(theme.bg_card.gamma_multiply(0.88))
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(0.8, theme.border_subtle))
                                    .inner_margin(Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_width(136.0);
                                        ui.set_max_width(136.0);
                                        ui.vertical(|ui| {
                                            if icons::icon_button(
                                                ui,
                                                AppIcon::Search,
                                                "Search Web",
                                                10.0,
                                                theme.accent_green,
                                                theme.accent_green.gamma_multiply(0.14),
                                                Stroke::NONE,
                                                CornerRadius::same(6),
                                                Vec2::new(122.0, 22.0),
                                            )
                                            .on_hover_text("Query OpenStreetMap Nominatim now")
                                            .clicked()
                                            {
                                                trigger_web_search = true;
                                            }
                                            ui.label(
                                                RichText::new("Nominatim live")
                                                    .size(8.6)
                                                    .color(theme.text_secondary),
                                            );
                                        });
                                    });
                            }
                        },
                    );
                });

            if trigger_web_search {
                self.fly_geocode_last_query = q_low;
                self.fly_geocode_last_dispatch_secs = now_secs;
                self.geo_stream_busy = true;
                let _ = crate::core::web_bridge::geo_stream_geocode(&fly_query);
            }
            if let Some(hit) = chosen_hit {
                let target_zoom = if hit.category == "Coordinate"
                    || (hit.category != "City Catalog"
                        && hit.category != "city"
                        && hit.category != "administrative")
                {
                    16.5
                } else {
                    14.8
                };
                universal_canvas.ortho_2d.mode =
                    crate::views::universal_canvas::Ortho2DViewMode::Earth3D;
                self.active_canvas_mode = SpatialCanvasMode::EarthGlobe;
                universal_canvas.globe_mode = true;
                universal_canvas.earth_osm_cache.clear_selection();
                universal_canvas.earth_world.start_fly_to(
                    &universal_canvas.world_map,
                    hit.lat,
                    hit.lon,
                    target_zoom,
                    &hit.display_name,
                );
                universal_canvas.ground_origin_lat_lon = (hit.lat, hit.lon);
                universal_canvas.ground_origin_anchored = true;
                self.selected_target = Some(SmartSelectionTarget::EarthSite {
                    lat: hit.lat,
                    lon: hit.lon,
                });
                self.command_input.clear();
                self.push_trace(format!("Flying Earth -> {}", hit.display_name), true);
            }
            return actions;
        }

        let q = self.command_input.trim().to_lowercase();
        let mut queued_cmd: Option<String> = None;

        Frame::new()
            .fill(Color32::TRANSPARENT)
            .inner_margin(Margin::symmetric(2, 4))
            .show(ui, |ui| {
                ui.set_width(pal_w);
                ui.set_max_width(pal_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            ui.horizontal(|ui| {
                icons::icon_label(
                    ui,
                    AppIcon::Sparkles,
                    12.5,
                    theme.accent_blue,
                    "Slash Commands",
                    11.5,
                    theme.text_primary,
                    true,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("Enter to run • Esc")
                            .size(9.5)
                            .color(theme.text_muted),
                    );
                });
            });
            ui.add_space(4.0);
            Self::horizontal_slide_tray(
                ui,
                theme,
                salt,
                pal_w,
                max_h.clamp(78.0, 96.0),
                |ui| {
                    let needle = q.strip_prefix('/').unwrap_or(&q);
                    for spec in SLASH_COMMANDS {
                        let matches = q == "/"
                            || spec.cmd.contains(&q)
                            || spec.category.to_lowercase().contains(needle)
                            || spec.description.to_lowercase().contains(needle);
                        if !matches {
                            continue;
                        }
                        Frame::new()
                            .fill(theme.bg_card.gamma_multiply(0.88))
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(0.8, theme.border_subtle))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(156.0);
                                ui.set_max_width(156.0);
                                ui.vertical(|ui| {
                                    ui.set_width(142.0);
                                    ui.set_max_width(142.0);
                                    if icons::icon_button(
                                        ui,
                                        spec.icon,
                                        spec.cmd,
                                        10.2,
                                        theme.accent_blue,
                                        theme.accent_blue.gamma_multiply(0.12),
                                        Stroke::NONE,
                                        CornerRadius::same(6),
                                        Vec2::new(140.0, 22.0),
                                    )
                                    .on_hover_text(spec.description)
                                    .clicked()
                                    {
                                        queued_cmd = Some(spec.cmd.to_string());
                                    }
                                    ui.label(
                                        RichText::new(format!("[{}] {}", spec.category, spec.description))
                                            .size(8.8)
                                            .color(theme.text_secondary),
                                    );
                                });
                            });
                    }
                },
            );
        });

        if let Some(cmd) = queued_cmd {
            self.command_input.clear();
            let sub = self.execute_spatial_input(
                &cmd,
                universal_canvas,
                build_view,
                ai_assistant,
                members,
                projects,
                db_components,
            );
            actions.merge(sub);
        }
        actions
    }
}
