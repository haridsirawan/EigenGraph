//! theme.rs — Modern macOS Sequoia / Pro Dark & Engineering Daylight Visual System.

use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    ProDark,
    EngineeringLight,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::ProDark => "Cloudflare Dark",
            Self::EngineeringLight => "Engineering Daylight",
        }
    }

    pub fn app_icon(self) -> crate::icons::AppIcon {
        match self {
            Self::ProDark => crate::icons::AppIcon::Moon,
            Self::EngineeringLight => crate::icons::AppIcon::Sun,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MacTheme {
    pub mode: ThemeMode,
    pub bg_canvas: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_hero: Color32,
    pub accent_blue: Color32,
    pub accent_green: Color32,
    pub accent_orange: Color32,
    pub accent_red: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub border_subtle: Color32,
    pub border_card: Color32,
}

impl Default for MacTheme {
    fn default() -> Self {
        Self::for_mode(ThemeMode::ProDark)
    }
}

impl MacTheme {
    /// Builds a theme palette for the requested [`ThemeMode`].
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::ProDark => Self {
                mode,
                // Cloudflare Dark Mode palette (#121214 -> #404041 -> #F48120 -> #FAAD3F)
                bg_canvas: Color32::from_rgb(18, 18, 20),
                bg_sidebar: Color32::from_rgb(26, 26, 29),
                bg_card: Color32::from_rgb(34, 34, 37),
                bg_card_hover: Color32::from_rgb(46, 46, 50),
                bg_hero: Color32::from_rgb(42, 36, 32),
                // Cloudflare Orange (#F48120) primary & Amber (#FAAD3F) highlights
                accent_blue: Color32::from_rgb(244, 129, 32),
                accent_green: Color32::from_rgb(34, 197, 94),
                accent_orange: Color32::from_rgb(250, 173, 63),
                accent_red: Color32::from_rgb(239, 68, 68),
                // High-contrast Cloudflare neutral typography
                text_primary: Color32::from_rgb(244, 244, 245),
                text_secondary: Color32::from_rgb(212, 212, 216),
                text_muted: Color32::from_rgb(161, 161, 170),
                // Cloudflare Charcoal Gray (#404041) structural borders
                border_subtle: Color32::from_rgb(64, 64, 65),
                border_card: Color32::from_rgb(82, 82, 85),
            },
            ThemeMode::EngineeringLight => Self {
                mode,
                // Cloudflare Daylight drafting paper with #F48120 orange & #404041 charcoal ink
                bg_canvas: Color32::from_rgb(246, 246, 247),
                bg_sidebar: Color32::from_rgb(238, 238, 240),
                bg_card: Color32::from_rgb(255, 255, 255),
                bg_card_hover: Color32::from_rgb(232, 232, 235),
                bg_hero: Color32::from_rgb(254, 243, 232),
                // Cloudflare Orange (#F48120) & warm amber accents on daylight canvas
                accent_blue: Color32::from_rgb(244, 129, 32),
                accent_green: Color32::from_rgb(22, 163, 74),
                accent_orange: Color32::from_rgb(217, 119, 6),
                accent_red: Color32::from_rgb(220, 38, 38),
                // Deep charcoal ink typography
                text_primary: Color32::from_rgb(24, 24, 27),
                text_secondary: Color32::from_rgb(64, 64, 65),
                text_muted: Color32::from_rgb(113, 113, 122),
                // Crisp daylight neutral borders
                border_subtle: Color32::from_rgb(212, 212, 216),
                border_card: Color32::from_rgb(161, 161, 170),
            },
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == ThemeMode::ProDark
    }
    /// Card frame with modern rounded corners and subtle architectural border
    pub fn card_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_card)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0, self.border_card))
            .inner_margin(Margin::same(16))
    }

    /// Hero Featured Banner Frame
    pub fn hero_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_hero)
            .corner_radius(CornerRadius::same(14))
            .stroke(Stroke::new(1.2, self.accent_blue.gamma_multiply(0.55)))
            .inner_margin(Margin::same(20))
    }

    /// Sidebar Translucent Frame
    pub fn sidebar_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_sidebar)
            .stroke(Stroke::new(1.0, self.border_subtle))
            .inner_margin(Margin::symmetric(12, 14))
    }

    /// Full-height Apple macOS Left Navigation Sidebar Frame
    pub fn mac_sidebar_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_sidebar)
            .stroke(Stroke::new(1.0, self.border_subtle))
            .inner_margin(Margin::symmetric(12, 12))
    }

    /// Content Top Header Bar Frame (Clean macOS Toolbar)
    pub fn content_top_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_sidebar)
            .stroke(Stroke::new(1.0, self.border_subtle))
            .inner_margin(Margin::symmetric(18, 10))
    }

    /// Bottom Status Bar Frame
    pub fn status_bar_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_sidebar)
            .stroke(Stroke::new(1.0, self.border_subtle))
            .inner_margin(Margin::symmetric(16, 7))
    }

    /// Top Navigation Bar Frame
    pub fn top_bar_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_sidebar)
            .stroke(Stroke::new(1.0, self.border_subtle))
            .inner_margin(Margin::symmetric(16, 10))
    }

    /// Floating Dynamic Island / Pill Frame (Collapsed Liquid Glass Capsule)
    pub fn floating_pill_frame(&self) -> Frame {
        self.glass_capsule_frame(22, Margin::symmetric(14, 7))
    }

    /// Floating Dynamic Island Expanded Console Frame (Liquid Glass Console)
    pub fn floating_island_expanded_frame(&self) -> Frame {
        self.glass_capsule_frame(16, Margin::same(14))
    }

    /// Frosted Liquid Glass outer capsule with Cloudflare Dark obsidian backdrop,
    /// warm Cloudflare orange specular rim (#F48120), and soft ambient drop shadow.
    pub fn glass_capsule_frame(&self, corner_r: u8, pad: Margin) -> Frame {
        let (fill, rim_col, shadow) = if self.is_dark() {
            (
                Color32::from_rgba_unmultiplied(20, 20, 22, 232),
                Color32::from_rgba_unmultiplied(244, 129, 32, 130),
                egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 22,
                    spread: 1,
                    color: Color32::from_black_alpha(135),
                },
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(248, 248, 250, 232),
                Color32::from_rgba_unmultiplied(64, 64, 65, 110),
                egui::epaint::Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(18, 18, 20, 40),
                },
            )
        };
        Frame::new()
            .fill(fill)
            .corner_radius(CornerRadius::same(corner_r))
            .stroke(Stroke::new(1.15, rim_col))
            .shadow(shadow)
            .inner_margin(pad)
    }

    /// Recessed frosted glass sub-container for grouping related controls inside Dynamic Island.
    pub fn glass_subpill_frame(&self, corner_r: u8, pad: Margin) -> Frame {
        let (fill, rim) = if self.is_dark() {
            (
                Color32::from_rgba_unmultiplied(36, 36, 39, 176),
                Color32::from_rgba_unmultiplied(64, 64, 65, 190),
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(236, 236, 240, 165),
                Color32::from_rgba_unmultiplied(161, 161, 170, 115),
            )
        };
        Frame::new()
            .fill(fill)
            .corner_radius(CornerRadius::same(corner_r))
            .stroke(Stroke::new(0.85, rim))
            .inner_margin(pad)
    }

    /// Returns `(text_color, bg_fill, border_stroke)` for pill chips rendered inside Liquid Glass containers.
    pub fn glass_chip_style(&self, active: bool, active_accent: Color32) -> (Color32, Color32, Stroke) {
        if active {
            if self.is_dark() {
                (
                    Color32::WHITE,
                    active_accent.gamma_multiply(0.92),
                    Stroke::new(1.1, Color32::from_rgba_unmultiplied(250, 173, 63, 215)),
                )
            } else {
                (
                    Color32::WHITE,
                    active_accent.gamma_multiply(0.92),
                    Stroke::new(1.1, Color32::from_rgba_unmultiplied(255, 255, 255, 200)),
                )
            }
        } else if self.is_dark() {
            (
                self.text_primary,
                Color32::from_rgba_unmultiplied(40, 40, 43, 185),
                Stroke::new(0.85, Color32::from_rgba_unmultiplied(64, 64, 65, 165)),
            )
        } else {
            (
                self.text_primary,
                Color32::from_rgba_unmultiplied(255, 255, 255, 205),
                Stroke::new(0.85, Color32::from_rgba_unmultiplied(64, 64, 65, 72)),
            )
        }
    }

    /// Paints a delicate top refractive specular sheen along a Liquid Glass capsule border.
    pub fn paint_glass_specular_sheen(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        corner_r: f32,
    ) {
        if !rect.is_positive() || rect.width() <= corner_r * 2.0 + 4.0 {
            return;
        }
        let sheen_col = if self.is_dark() {
            Color32::from_rgba_unmultiplied(250, 173, 63, 95)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 210)
        };
        let y = rect.top() + 1.2;
        painter.line_segment(
            [
                egui::pos2(rect.left() + corner_r, y),
                egui::pos2(rect.right() - corner_r, y),
            ],
            Stroke::new(1.0, sheen_col),
        );
    }

    /// Plot / chart canvas fill aligned with Cloudflare Dark obsidian and Engineering Daylight.
    pub fn chart_surface_fill(&self) -> Color32 {
        if self.is_dark() {
            Color32::from_rgba_unmultiplied(18, 18, 20, 145)
        } else {
            Color32::from_rgba_unmultiplied(236, 236, 240, 210)
        }
    }

    /// Ribbon tray backdrop fill aligned with Cloudflare Dark obsidian and Engineering Daylight.
    pub fn ribbon_tray_fill(&self) -> Color32 {
        if self.is_dark() {
            Color32::from_rgba_unmultiplied(24, 24, 27, 178)
        } else {
            Color32::from_rgba_unmultiplied(244, 244, 246, 228)
        }
    }

    /// Ribbon group footer pill fill aligned with Cloudflare Charcoal Gray (`#404041`).
    pub fn ribbon_group_footer_fill(&self) -> Color32 {
        if self.is_dark() {
            Color32::from_rgba_unmultiplied(64, 64, 65, 92)
        } else {
            Color32::from_rgba_unmultiplied(64, 64, 65, 22)
        }
    }

    /// Prompt composer `(fill, border_stroke)` aligned with Cloudflare Dark (`#1E1E22` / `#F48120` / `#404041`) and Engineering Daylight.
    pub fn composer_surface(&self, focused: bool) -> (Color32, Color32) {
        if self.is_dark() {
            (
                Color32::from_rgba_unmultiplied(30, 30, 34, 212),
                if focused {
                    Color32::from_rgba_unmultiplied(244, 129, 32, 220)
                } else {
                    Color32::from_rgba_unmultiplied(64, 64, 65, 195)
                },
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(255, 255, 255, 232),
                if focused {
                    self.accent_blue.gamma_multiply(0.90)
                } else {
                    Color32::from_rgba_unmultiplied(161, 161, 170, 145)
                },
            )
        }
    }

    /// User chat bubble surface fill aligned with Cloudflare Dark warm charcoal and Engineering Daylight.
    pub fn user_chat_bubble_fill(&self) -> Color32 {
        if self.is_dark() {
            Color32::from_rgb(44, 34, 26)
        } else {
            self.accent_blue.gamma_multiply(0.12)
        }
    }

    /// Apply modern Cloudflare Dark or Engineering Daylight visuals to the global egui Context
    pub fn apply_to_ctx(&self, ctx: &egui::Context) {
        let is_dark = self.is_dark();
        let mut visuals = if is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg_canvas;
        visuals.window_fill = self.bg_card;
        visuals.extreme_bg_color = if is_dark {
            Color32::from_rgb(12, 12, 14)
        } else {
            Color32::from_rgb(236, 236, 240)
        };
        visuals.faint_bg_color = if is_dark {
            Color32::from_rgb(24, 24, 27)
        } else {
            Color32::from_rgb(248, 248, 250)
        };

        visuals.selection.bg_fill = self.accent_blue.gamma_multiply(0.32);
        visuals.selection.stroke = Stroke::new(1.0, self.accent_blue);

        visuals.widgets.noninteractive.bg_fill = self.bg_card;
        visuals.widgets.noninteractive.weak_bg_fill = self.bg_card;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_secondary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

        visuals.widgets.inactive.bg_fill = if is_dark {
            Color32::from_rgb(38, 38, 41)
        } else {
            Color32::from_rgb(232, 232, 236)
        };
        visuals.widgets.inactive.weak_bg_fill = if is_dark {
            Color32::from_rgb(30, 30, 33)
        } else {
            Color32::from_rgb(240, 240, 243)
        };
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border_card);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

        let hover_fg = if is_dark {
            Color32::WHITE
        } else {
            self.text_primary
        };
        visuals.widgets.hovered.bg_fill = self.bg_card_hover;
        visuals.widgets.hovered.weak_bg_fill = self.bg_card_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent_blue);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, hover_fg);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

        visuals.widgets.active.bg_fill = self.accent_blue;
        visuals.widgets.active.weak_bg_fill = self.accent_blue;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);

        visuals.widgets.open.bg_fill = self.bg_card_hover;
        visuals.widgets.open.weak_bg_fill = self.bg_card_hover;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, self.accent_blue);
        visuals.widgets.open.fg_stroke = Stroke::new(1.2, hover_fg);
        visuals.widgets.open.corner_radius = CornerRadius::same(8);

        ctx.set_visuals(visuals);
    }

    /// Viewport width threshold below which phone-first compact stacking applies.
    pub const MOBILE_BREAKPOINT: f32 = 640.0;

    /// Viewport width threshold below which the sidebar collapses into an overlay drawer.
    pub const COMPACT_BREAKPOINT: f32 = 960.0;

    /// Returns the safe content viewport size, clamped against transient zero-sized frames.
    pub fn viewport_size(ctx: &egui::Context) -> Vec2 {
        ctx.content_rect().size().max(Vec2::new(280.0, 320.0))
    }

    /// Returns `true` on narrow mobile viewports (`width < 640px`).
    pub fn is_mobile(ctx: &egui::Context) -> bool {
        Self::viewport_size(ctx).x < Self::MOBILE_BREAKPOINT
    }

    /// Returns `true` on mobile and portrait/narrow tablet viewports (`width < 960px`).
    pub fn is_compact(ctx: &egui::Context) -> bool {
        Self::viewport_size(ctx).x < Self::COMPACT_BREAKPOINT
    }

    /// Clamps a desired modal/window size against an explicit viewport dimension.
    pub fn clamp_modal_for_viewport(vp: Vec2, desired: Vec2) -> Vec2 {
        let safe_vp = vp.max(Vec2::new(280.0, 320.0));
        Vec2::new(
            (safe_vp.x - 24.0).clamp(240.0, desired.x.max(240.0)),
            (safe_vp.y - 48.0).clamp(240.0, desired.y.max(240.0)),
        )
    }

    /// Clamps a desired modal/window size so it always fits inside the current viewport.
    pub fn clamp_modal_size(ctx: &egui::Context, desired: Vec2) -> Vec2 {
        Self::clamp_modal_for_viewport(Self::viewport_size(ctx), desired)
    }

    /// Maximum modal size bounded cleanly inside the active viewport.
    pub fn modal_max_size(ctx: &egui::Context) -> Vec2 {
        let vp = Self::viewport_size(ctx);
        Vec2::new((vp.x - 16.0).max(260.0), (vp.y - 32.0).max(240.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_modal_size_clamps_for_mobile_tablet_and_desktop() {
        let desired = Vec2::new(620.0, 560.0);

        // Mobile viewport (375x667) must clamp horizontally below 375px
        let mobile = MacTheme::clamp_modal_for_viewport(Vec2::new(375.0, 667.0), desired);
        assert_eq!(mobile, Vec2::new(351.0, 560.0));

        // Ultra-compact landscape phone (320x300) still clamps safely
        let small = MacTheme::clamp_modal_for_viewport(Vec2::new(320.0, 300.0), desired);
        assert_eq!(small, Vec2::new(296.0, 272.0));

        // Desktop (1440x900) keeps desired size untouched
        let desktop = MacTheme::clamp_modal_for_viewport(Vec2::new(1440.0, 900.0), desired);
        assert_eq!(desktop, desired);
    }
}
