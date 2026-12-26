//! Modular unit tests for `spatial_workspace` (split in v1.0.7 U08).

use super::island_ui::BorrowedIslandHost;
use super::*;
use crate::icons::AppIcon;
use crate::theme::MacTheme;
use egui::{Color32, Frame, Margin, Vec2};

pub(super) fn theme_helper_for_test() -> crate::theme::MacTheme {
        crate::theme::MacTheme::for_mode(crate::theme::ThemeMode::ProDark)
    }

mod core_phases_tests;
mod ribbon_v09x_tests;
mod studios_v08x_tests;
mod v10x_releases_tests;
