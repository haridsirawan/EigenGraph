//! sheet_preview_ui.rs — `v1.0.3` Update `9/10`: Interactive In-App Pure-Vector A3 Sheet
//! Previewer (Pan/Zoom `S-200`–`S-205`), Title-Block Stamp Inspection & One-Click Print Binder.
//!
//! Renders actual SVG geometry primitives (`<rect>`, `<line>`, `<polyline>`, `<polygon>`,
//! `<circle>`, `<text>`) directly onto an `egui::Painter` A3 landscape (`420 × 297 mm`) canvas
//! with 0% raster pixels, clamped cleanly across Desktop (`1280px`), Tablet (`768px`), and
//! Mobile (`390px`) viewports.

use egui::{
    Align, Align2, Color32, Context, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, Sense, Stroke, Vec2,
};

use crate::core::{build_all_ded_sheets, DedPlanConfig, DedSheetExport, TitleBlockProfile};
use crate::core::bim::BimProject;
use crate::theme::MacTheme;

use super::{SpatialHudActions, SpatialWorkspaceState};

/// State for the interactive in-app pure-vector A3 sheet previewer.
#[derive(Clone, Debug)]
pub struct SheetPreviewState {
    pub open: bool,
    pub active_sheet_idx: usize,
    pub zoom: f32,
    pub pan_px: Vec2,
    cached_rev_key: String,
    pub cached_sheets: Vec<DedSheetExport>,
}

impl Default for SheetPreviewState {
    fn default() -> Self {
        Self {
            open: false,
            active_sheet_idx: 1, // Default to S-201 Framing Plan
            zoom: 1.0,
            pan_px: Vec2::ZERO,
            cached_rev_key: String::new(),
            cached_sheets: Vec::new(),
        }
    }
}

impl SheetPreviewState {
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan_px = Vec2::ZERO;
    }

    pub fn ensure_sheets(&mut self, project: &BimProject, profile: &TitleBlockProfile) {
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            project.content_revision_hash(),
            project.project_name,
            profile.firm_name,
            profile.project_number,
            profile.license_number,
            profile.current_revision,
            profile.revisions.len(),
        );
        if self.cached_rev_key == key && !self.cached_sheets.is_empty() {
            return;
        }
        let mut cfg = DedPlanConfig::default();
        cfg.revision = profile.current_revision.clone();
        cfg.drawn_by = profile.drawn_by.clone();
        cfg.title_block = Some(profile.clone());
        let (sheets, _) = build_all_ded_sheets(project, &cfg, None);
        self.cached_sheets = sheets;
        self.cached_rev_key = key;
        if self.active_sheet_idx >= self.cached_sheets.len() {
            self.active_sheet_idx = 0;
        }
    }
}

impl SpatialWorkspaceState {
    /// Renders the non-blocking interactive A3 pure-vector sheet previewer overlay.
    /// Does NOT push onto `self.hud_rects` so docked Dynamic Island invariants stay intact.
    pub(crate) fn render_sheet_preview_overlay(
        &mut self,
        ctx: &Context,
        theme: &MacTheme,
        project: &BimProject,
        actions: &mut SpatialHudActions,
    ) {
        if !self.sheet_preview.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.sheet_preview.open = false;
            return;
        }

        self.sheet_preview
            .ensure_sheets(project, &self.title_block_profile);
        let screen = ctx.content_rect();
        let win_w = (screen.width() - 28.0).clamp(280.0, 960.0);
        let win_h = (screen.height() - 108.0).clamp(260.0, 640.0);
        let pos = Pos2::new(
            (screen.center().x - win_w * 0.5).max(screen.left() + 8.0),
            (screen.top() + 44.0).clamp(screen.top() + 8.0, (screen.bottom() - 240.0).max(8.0)),
        );

        egui::Area::new(egui::Id::new("eigengraph_a3_sheet_previewer"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(theme.bg_card.gamma_multiply(0.98))
                    .stroke(Stroke::new(1.1, theme.accent_blue.linear_multiply(0.60)))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(win_w - 24.0);
                        ui.set_height(win_h - 24.0);

                        // Header bar
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("A3 Vector Sheet Previewer (0% Raster)")
                                    .size(13.0)
                                    .strong()
                                    .color(theme.text_primary),
                            );
                            let mut picked_tab: Option<usize> = None;
                            for (idx, sh) in self.sheet_preview.cached_sheets.iter().enumerate() {
                                let sel = idx == self.sheet_preview.active_sheet_idx;
                                if ui
                                    .selectable_label(sel, RichText::new(&sh.sheet_code).size(10.5))
                                    .clicked()
                                {
                                    picked_tab = Some(idx);
                                }
                            }
                            if let Some(idx) = picked_tab {
                                self.sheet_preview.active_sheet_idx = idx;
                                self.sheet_preview.reset_view();
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✕").clicked() {
                                    self.sheet_preview.open = false;
                                }
                                if ui.small_button("Print A3 PDF").clicked() {
                                    actions.export_ded_drawing_set = true;
                                }
                                if ui.small_button("BOQ CSV").clicked() {
                                    actions.export_boq_rab_csv = true;
                                }
                            });
                        });

                        // Zoom controls bar
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("−").clicked() {
                                self.sheet_preview.zoom =
                                    (self.sheet_preview.zoom / 1.25).clamp(0.4, 3.5);
                            }
                            ui.label(
                                RichText::new(format!("{:.0}%", self.sheet_preview.zoom * 100.0))
                                    .size(10.0)
                                    .monospace()
                                    .color(theme.text_secondary),
                            );
                            if ui.small_button("+").clicked() {
                                self.sheet_preview.zoom =
                                    (self.sheet_preview.zoom * 1.25).clamp(0.4, 3.5);
                            }
                            if ui.small_button("Fit").clicked() {
                                self.sheet_preview.reset_view();
                            }
                            if let Some(sh) = self
                                .sheet_preview
                                .cached_sheets
                                .get(self.sheet_preview.active_sheet_idx)
                            {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · Scale {} · SHA-256 {}…",
                                        sh.title,
                                        sh.scale_label,
                                        &sh.sha256_seal[..sh.sha256_seal.len().min(12)]
                                    ))
                                    .size(9.5)
                                    .color(theme.text_muted),
                                );
                            }
                        });

                        ui.add_space(4.0);

                        // Interactive Pan/Zoom A3 Pure-Vector Canvas
                        let avail = Vec2::new(
                            (win_w - 24.0).max(200.0),
                            (win_h - 92.0).max(120.0),
                        );
                        let (canvas_rect, resp) =
                            ui.allocate_exact_size(avail, Sense::drag());
                        if resp.dragged() {
                            self.sheet_preview.pan_px += resp.drag_delta();
                        }
                        if resp.hovered() {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll.abs() > 0.5 {
                                let factor = if scroll > 0.0 { 1.10 } else { 0.91 };
                                self.sheet_preview.zoom =
                                    (self.sheet_preview.zoom * factor).clamp(0.4, 3.5);
                            }
                        }

                        let painter = ui.painter().with_clip_rect(canvas_rect);
                        painter.rect_filled(canvas_rect, 6.0, Color32::from_rgb(15, 23, 42));

                        // Maintain exact ISO A3 landscape aspect ratio (420 : 297)
                        let fit_scale = ((canvas_rect.width() - 24.0) / 420.0)
                            .min((canvas_rect.height() - 24.0) / 297.0)
                            .max(0.2);
                        let scale = fit_scale * self.sheet_preview.zoom;
                        let paper_size = Vec2::new(420.0 * scale, 297.0 * scale);
                        let paper_rect = Rect::from_center_size(
                            canvas_rect.center() + self.sheet_preview.pan_px,
                            paper_size,
                        );
                        painter.rect_filled(
                            paper_rect.translate(Vec2::new(3.0, 4.0)),
                            2.0,
                            Color32::from_rgba_unmultiplied(0, 0, 0, 110),
                        );
                        painter.rect_filled(paper_rect, 0.0, Color32::WHITE);

                        if let Some(sh) = self
                            .sheet_preview
                            .cached_sheets
                            .get(self.sheet_preview.active_sheet_idx)
                        {
                            paint_a3_svg_primitives(
                                &painter,
                                &sh.svg_content,
                                paper_rect.min,
                                scale,
                            );
                        }
                    });
            });
    }
}

/// Lightweight pure-vector SVG primitive painter mapping `420×297 mm` SVG coordinates to screen pixels.
pub(crate) fn paint_a3_svg_primitives(
    painter: &egui::Painter,
    svg: &str,
    origin: Pos2,
    scale: f32,
) {
    let pt = |x: f32, y: f32| Pos2::new(origin.x + x * scale, origin.y + y * scale);
    let mut in_defs = false;
    for raw_line in svg.lines() {
        let line = raw_line.trim();
        if line.contains("<defs") {
            in_defs = true;
            continue;
        }
        if line.contains("</defs>") {
            in_defs = false;
            continue;
        }
        if in_defs {
            continue;
        }
        if line.starts_with("<line ") {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                attr_f32(line, "x1"),
                attr_f32(line, "y1"),
                attr_f32(line, "x2"),
                attr_f32(line, "y2"),
            ) {
                let col = attr_hex(line, "stroke").unwrap_or(Color32::from_rgb(15, 23, 42));
                let sw = (attr_f32(line, "stroke-width").unwrap_or(0.25) * scale).max(0.6);
                painter.line_segment([pt(x1, y1), pt(x2, y2)], Stroke::new(sw, col));
            }
        } else if line.starts_with("<rect ") {
            if let (Some(x), Some(y), Some(w), Some(h)) = (
                attr_f32(line, "x"),
                attr_f32(line, "y"),
                attr_f32(line, "width"),
                attr_f32(line, "height"),
            ) {
                let r = Rect::from_min_size(pt(x, y), Vec2::new(w * scale, h * scale));
                if let Some(fill) = attr_hex(line, "fill") {
                    painter.rect_filled(r, 0.0, fill);
                }
                if let Some(stroke_col) = attr_hex(line, "stroke") {
                    let sw = (attr_f32(line, "stroke-width").unwrap_or(0.25) * scale).max(0.6);
                    painter.rect_stroke(r, 0.0, Stroke::new(sw, stroke_col), egui::StrokeKind::Inside);
                }
            }
        } else if line.starts_with("<circle ") {
            if let (Some(cx), Some(cy), Some(r)) = (
                attr_f32(line, "cx"),
                attr_f32(line, "cy"),
                attr_f32(line, "r"),
            ) {
                if let Some(fill) = attr_hex(line, "fill") {
                    painter.circle_filled(pt(cx, cy), (r * scale).max(1.0), fill);
                }
                if let Some(stroke_col) = attr_hex(line, "stroke") {
                    let sw = (attr_f32(line, "stroke-width").unwrap_or(0.25) * scale).max(0.6);
                    painter.circle_stroke(pt(cx, cy), (r * scale).max(1.0), Stroke::new(sw, stroke_col));
                }
            }
        } else if line.starts_with("<polyline ") || line.starts_with("<polygon ") {
            if let Some(pts_raw) = attr_str(line, "points") {
                let pts: Vec<Pos2> = pts_raw
                    .split_whitespace()
                    .filter_map(|pair| {
                        let (xs, ys) = pair.split_once(',')?;
                        Some(pt(xs.parse().ok()?, ys.parse().ok()?))
                    })
                    .collect();
                if pts.len() >= 2 {
                    let is_poly = line.starts_with("<polygon ");
                    let col = attr_hex(line, "stroke").unwrap_or(Color32::from_rgb(15, 23, 42));
                    let sw = (attr_f32(line, "stroke-width").unwrap_or(0.25) * scale).max(0.6);
                    if is_poly {
                        if let Some(fill) = attr_hex(line, "fill") {
                            painter.add(egui::Shape::convex_polygon(pts.clone(), fill, Stroke::NONE));
                        }
                        painter.add(egui::Shape::closed_line(pts, Stroke::new(sw, col)));
                    } else {
                        painter.add(egui::Shape::line(pts, Stroke::new(sw, col)));
                    }
                }
            }
        } else if line.starts_with("<text ") {
            if let (Some(x), Some(y), Some(body)) = (
                attr_f32(line, "x"),
                attr_f32(line, "y"),
                text_body(line),
            ) {
                let fs = (attr_f32(line, "font-size").unwrap_or(2.6) * scale).clamp(5.0, 28.0);
                let col = attr_hex(line, "fill").unwrap_or(Color32::from_rgb(15, 23, 42));
                let align = match attr_str(line, "text-anchor").as_deref() {
                    Some("middle") => Align2::CENTER_BOTTOM,
                    Some("end") => Align2::RIGHT_BOTTOM,
                    _ => Align2::LEFT_BOTTOM,
                };
                if scale >= 0.7 || fs >= 6.5 {
                    painter.text(pt(x, y), align, body, FontId::proportional(fs), col);
                }
            }
        }
    }
}

fn attr_str(line: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = line.find(&needle)? + needle.len();
    let end = line[start..].find('"')?;
    Some(line[start..start + end].to_string())
}

fn attr_f32(line: &str, name: &str) -> Option<f32> {
    attr_str(line, name)?.parse::<f32>().ok()
}

fn attr_hex(line: &str, name: &str) -> Option<Color32> {
    let val = attr_str(line, name)?;
    if val == "none" {
        return None;
    }
    let hex = val.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

fn text_body(line: &str) -> Option<String> {
    let gt = line.find('>')?;
    let end = line.rfind("</text>")?;
    if end <= gt {
        return None;
    }
    let raw = &line[gt + 1..end];
    Some(
        raw.replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'"),
    )
}
