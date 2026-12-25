//! Undo/redo, CAD precision transforms, snapping, and camera fit operations.

use super::*;
use egui::{Pos2, Rect, Vec2};

use crate::core::gis::SlippyMapState;
use crate::core::BimProject;
use crate::models::NavigationPillar;

impl UniversalCanvasState {
    /// Pushes current entity list to undo history before mutating.
    pub(super) fn push_undo(&mut self) {
        self.undo_stack.push(self.entities.clone());
        if self.undo_stack.len() > 30 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.entities.clone());
            if self.redo_stack.len() > 30 {
                self.redo_stack.remove(0);
            }
            self.entities = prev;
            if let Some(sel) = self.selected_entity_id {
                if !self.entities.iter().any(|e| e.id == sel) {
                    self.selected_entity_id = None;
                }
            }
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.entities.clone());
            if self.undo_stack.len() > 30 {
                self.undo_stack.remove(0);
            }
            self.entities = next;
            if let Some(sel) = self.selected_entity_id {
                if !self.entities.iter().any(|e| e.id == sel) {
                    self.selected_entity_id = None;
                }
            }
            true
        } else {
            false
        }
    }

    /// Polls CAD keyboard shortcuts only when no text field holds focus.
    pub fn poll_cad_shortcuts(ctx: &egui::Context, is_frozen: bool) -> CadShortcutFeedback {
        if ctx.egui_wants_keyboard_input() {
            return CadShortcutFeedback::default();
        }
        ctx.input(|i| {
            let mut fb = CadShortcutFeedback::default();
            if i.key_pressed(egui::Key::Space) && !i.modifiers.any() {
                fb.toggle_freeze = true;
            }
            if is_frozen {
                return fb;
            }
            fb.escape = i.key_pressed(egui::Key::Escape);
            fb.delete_selected =
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace);
            fb.undo = i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z);
            fb.redo = (i.modifiers.command && i.key_pressed(egui::Key::Y))
                || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Z));
            fb.toggle_ortho = i.key_pressed(egui::Key::F8);
            fb.toggle_snap = i.key_pressed(egui::Key::F3);
            fb.toggle_osnap = i.key_pressed(egui::Key::F4);

            if !i.modifiers.command && !i.modifiers.ctrl && !i.modifiers.alt {
                if i.key_pressed(egui::Key::Z) {
                    fb.fit_model = true;
                } else {
                    const KEYS: [(egui::Key, char); 14] = [
                        (egui::Key::W, 'W'),
                        (egui::Key::B, 'B'),
                        (egui::Key::C, 'C'),
                        (egui::Key::F, 'F'),
                        (egui::Key::L, 'L'),
                        (egui::Key::R, 'R'),
                        (egui::Key::D, 'D'),
                        (egui::Key::M, 'M'),
                        (egui::Key::O, 'O'),
                        (egui::Key::X, 'X'),
                        (egui::Key::E, 'E'),
                        (egui::Key::T, 'T'),
                        (egui::Key::A, 'A'),
                        (egui::Key::V, 'V'),
                    ];
                    for (key, ch) in KEYS {
                        if i.key_pressed(key) {
                            fb.letter_key = Some(ch);
                            break;
                        }
                    }
                }
            }
            fb
        })
    }

    /// Constraints `end_mm` orthogonally relative to `start_mm` when `ortho_mode` is enabled.
    pub fn apply_ortho(&self, start_mm: [f64; 2], end_mm: [f64; 2]) -> [f64; 2] {
        if !self.ortho_mode {
            return end_mm;
        }
        let dx = (end_mm[0] - start_mm[0]).abs();
        let dy = (end_mm[1] - start_mm[1]).abs();
        if dx >= dy {
            [end_mm[0], start_mm[1]]
        } else {
            [start_mm[0], end_mm[1]]
        }
    }

    pub(super) fn target_entity_idx(&self) -> Option<usize> {
        if let Some(sel) = self.selected_entity_id {
            if let Some(pos) = self.entities.iter().position(|e| e.id == sel) {
                return Some(pos);
            }
        }
        self.entities.len().checked_sub(1)
    }

    pub(super) fn target_entity_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = if !self.selected_entity_ids.is_empty() {
            self.entities
                .iter()
                .enumerate()
                .filter(|(_, e)| self.selected_entity_ids.contains(&e.id))
                .map(|(i, _)| i)
                .collect()
        } else {
            Vec::new()
        };
        if indices.is_empty() {
            if let Some(idx) = self.target_entity_idx() {
                indices.push(idx);
            }
        }
        indices
    }

    pub(super) fn is_entity_selected(&self, id: usize) -> bool {
        self.selected_entity_id == Some(id) || self.selected_entity_ids.contains(&id)
    }

    pub fn set_single_selection(&mut self, id: Option<usize>) {
        self.selected_entity_id = id;
        self.selected_entity_ids.clear();
        if let Some(eid) = id {
            self.selected_entity_ids.push(eid);
        }
    }

    pub(super) fn translate_kind(kind: &mut CanvasShapeKind, dx_mm: f64, dy_mm: f64) {
        match kind {
            CanvasShapeKind::Line { start_mm, end_mm }
            | CanvasShapeKind::CenterLine { start_mm, end_mm }
            | CanvasShapeKind::BreakLine { start_mm, end_mm }
            | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
            | CanvasShapeKind::MatchLine { start_mm, end_mm }
            | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
            | CanvasShapeKind::StairRun { start_mm, end_mm }
            | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
            | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
            | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
            | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
            | CanvasShapeKind::Dimension { start_mm, end_mm }
            | CanvasShapeKind::RadialDim {
                center_mm: start_mm,
                edge_mm: end_mm,
            }
            | CanvasShapeKind::LeaderNote {
                tip_mm: start_mm,
                tail_mm: end_mm,
                ..
            } => {
                start_mm[0] += dx_mm;
                start_mm[1] += dy_mm;
                end_mm[0] += dx_mm;
                end_mm[1] += dy_mm;
            }
            CanvasShapeKind::AngularDim {
                vertex_mm,
                arm1_mm,
                arm2_mm,
            } => {
                for p in [vertex_mm, arm1_mm, arm2_mm] {
                    p[0] += dx_mm;
                    p[1] += dy_mm;
                }
            }
            CanvasShapeKind::Rectangle { min_mm, max_mm }
            | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
            | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
            | CanvasShapeKind::Wipeout { min_mm, max_mm }
            | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                min_mm[0] += dx_mm;
                min_mm[1] += dy_mm;
                max_mm[0] += dx_mm;
                max_mm[1] += dy_mm;
            }
            CanvasShapeKind::Circle { center_mm, .. }
            | CanvasShapeKind::Polygon { center_mm, .. }
            | CanvasShapeKind::Ellipse { center_mm, .. }
            | CanvasShapeKind::Donut { center_mm, .. } => {
                center_mm[0] += dx_mm;
                center_mm[1] += dy_mm;
            }
            CanvasShapeKind::Arc {
                start_mm,
                mid_mm,
                end_mm,
            } => {
                for p in [start_mm, mid_mm, end_mm] {
                    p[0] += dx_mm;
                    p[1] += dy_mm;
                }
            }
            CanvasShapeKind::Freehand { points_mm }
            | CanvasShapeKind::Polyline { points_mm, .. } => {
                for p in points_mm {
                    p[0] += dx_mm;
                    p[1] += dy_mm;
                }
            }
            CanvasShapeKind::Spline { control_pts_mm } => {
                for p in control_pts_mm {
                    p[0] += dx_mm;
                    p[1] += dy_mm;
                }
            }
            CanvasShapeKind::Callout { pos_mm, .. }
            | CanvasShapeKind::SpotElevation { pos_mm, .. }
            | CanvasShapeKind::ElevationMark { pos_mm, .. }
            | CanvasShapeKind::NorthArrow { pos_mm, .. }
            | CanvasShapeKind::RoomTag { pos_mm, .. }
            | CanvasShapeKind::NodePoint { pos_mm }
            | CanvasShapeKind::MText { pos_mm, .. } => {
                pos_mm[0] += dx_mm;
                pos_mm[1] += dy_mm;
            }
        }
    }

    pub(super) fn entity_aabb(kind: &CanvasShapeKind) -> ([f64; 2], [f64; 2]) {
        match kind {
            CanvasShapeKind::Line { start_mm, end_mm }
            | CanvasShapeKind::CenterLine { start_mm, end_mm }
            | CanvasShapeKind::BreakLine { start_mm, end_mm }
            | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
            | CanvasShapeKind::MatchLine { start_mm, end_mm }
            | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
            | CanvasShapeKind::StairRun { start_mm, end_mm }
            | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
            | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
            | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
            | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
            | CanvasShapeKind::Dimension { start_mm, end_mm }
            | CanvasShapeKind::RadialDim {
                center_mm: start_mm,
                edge_mm: end_mm,
            }
            | CanvasShapeKind::LeaderNote {
                tip_mm: start_mm,
                tail_mm: end_mm,
                ..
            } => (
                [start_mm[0].min(end_mm[0]), start_mm[1].min(end_mm[1])],
                [start_mm[0].max(end_mm[0]), start_mm[1].max(end_mm[1])],
            ),
            CanvasShapeKind::AngularDim {
                vertex_mm,
                arm1_mm,
                arm2_mm,
            } => (
                [
                    vertex_mm[0].min(arm1_mm[0]).min(arm2_mm[0]),
                    vertex_mm[1].min(arm1_mm[1]).min(arm2_mm[1]),
                ],
                [
                    vertex_mm[0].max(arm1_mm[0]).max(arm2_mm[0]),
                    vertex_mm[1].max(arm1_mm[1]).max(arm2_mm[1]),
                ],
            ),
            CanvasShapeKind::Rectangle { min_mm, max_mm }
            | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
            | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
            | CanvasShapeKind::Wipeout { min_mm, max_mm }
            | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => (*min_mm, *max_mm),
            CanvasShapeKind::Circle { center_mm, radius_mm }
            | CanvasShapeKind::Polygon { center_mm, radius_mm, .. }
            | CanvasShapeKind::Donut { center_mm, outer_r_mm: radius_mm, .. } => (
                [center_mm[0] - radius_mm, center_mm[1] - radius_mm],
                [center_mm[0] + radius_mm, center_mm[1] + radius_mm],
            ),
            CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => (
                [center_mm[0] - rx_mm, center_mm[1] - ry_mm],
                [center_mm[0] + rx_mm, center_mm[1] + ry_mm],
            ),
            CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                let pts = circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 16);
                let mut mn = pts[0];
                let mut mx = pts[0];
                for p in pts {
                    mn[0] = mn[0].min(p[0]);
                    mn[1] = mn[1].min(p[1]);
                    mx[0] = mx[0].max(p[0]);
                    mx[1] = mx[1].max(p[1]);
                }
                (mn, mx)
            }
            CanvasShapeKind::Freehand { points_mm }
            | CanvasShapeKind::Polyline { points_mm, .. } => {
                if points_mm.is_empty() {
                    ([0.0, 0.0], [0.0, 0.0])
                } else {
                    let mut mn = points_mm[0];
                    let mut mx = points_mm[0];
                    for p in points_mm {
                        mn[0] = mn[0].min(p[0]);
                        mn[1] = mn[1].min(p[1]);
                        mx[0] = mx[0].max(p[0]);
                        mx[1] = mx[1].max(p[1]);
                    }
                    (mn, mx)
                }
            }
            CanvasShapeKind::Spline { control_pts_mm } => {
                if control_pts_mm.is_empty() {
                    ([0.0, 0.0], [0.0, 0.0])
                } else {
                    let mut mn = control_pts_mm[0];
                    let mut mx = control_pts_mm[0];
                    for p in control_pts_mm {
                        mn[0] = mn[0].min(p[0]);
                        mn[1] = mn[1].min(p[1]);
                        mx[0] = mx[0].max(p[0]);
                        mx[1] = mx[1].max(p[1]);
                    }
                    (mn, mx)
                }
            }
            CanvasShapeKind::Callout { pos_mm, .. }
            | CanvasShapeKind::SpotElevation { pos_mm, .. }
            | CanvasShapeKind::ElevationMark { pos_mm, .. }
            | CanvasShapeKind::NorthArrow { pos_mm, .. }
            | CanvasShapeKind::RoomTag { pos_mm, .. }
            | CanvasShapeKind::NodePoint { pos_mm }
            | CanvasShapeKind::MText { pos_mm, .. } => (*pos_mm, *pos_mm),
        }
    }

    /// Selects entities inside marquee `[a_mm, b_mm]`. Left->Right (`b_mm[0] >= a_mm[0]`) uses Window (fully enclosed); Right->Left (`b_mm[0] < a_mm[0]`) uses Crossing (intersecting/overlapping).
    pub fn select_marquee(&mut self, a_mm: [f64; 2], b_mm: [f64; 2]) -> usize {
        let min_x = a_mm[0].min(b_mm[0]);
        let max_x = a_mm[0].max(b_mm[0]);
        let min_y = a_mm[1].min(b_mm[1]);
        let max_y = a_mm[1].max(b_mm[1]);
        let is_window = b_mm[0] >= a_mm[0];

        self.selected_entity_ids.clear();
        for ent in &self.entities {
            if !self.visibility_graphics.is_cad_layer_visible(&ent.layer_id) {
                continue;
            }
            let (e_min, e_max) = Self::entity_aabb(&ent.kind);
            let matched = if is_window {
                e_min[0] >= min_x && e_max[0] <= max_x && e_min[1] >= min_y && e_max[1] <= max_y
            } else {
                e_max[0] >= min_x && e_min[0] <= max_x && e_max[1] >= min_y && e_min[1] <= max_y
            };
            if matched {
                self.selected_entity_ids.push(ent.id);
            }
        }
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        self.selected_entity_ids.len()
    }

    fn unlocked_target_entity_indices(&mut self) -> Vec<usize> {
        let raw = self.target_entity_indices();
        if raw.is_empty() {
            return raw;
        }
        let unlocked: Vec<usize> = raw
            .into_iter()
            .filter(|&idx| {
                self.entities.get(idx).is_some_and(|e| {
                    !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                        && !self.pinned_entity_ids.contains(&e.id)
                })
            })
            .collect();
        if unlocked.is_empty() {
            self.status_message = Some(
                "Action blocked: selected entity is pinned or on a locked CAD layer."
                    .to_string(),
            );
        }
        unlocked
    }

    /// Translates the selected entities (or latest entity) by `(dx_mm, dy_mm)` with undo support.
    pub fn translate_selected_or_last(&mut self, dx_mm: f64, dy_mm: f64) -> bool {
        let indices = self.unlocked_target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let mut moved_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            if let Some(ent) = self.entities.get_mut(idx) {
                Self::translate_kind(&mut ent.kind, dx_mm, dy_mm);
                moved_ids.push(ent.id);
            }
        }
        self.selected_entity_ids = moved_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Creates a parallel/outward offset duplicate of the selected entities (or latest entity).
    pub fn offset_selected_or_last(&mut self, offset_mm: f64) -> bool {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let mut new_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            let mut cloned = self.entities[idx].clone();
            match &mut cloned.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::CenterLine { start_mm, end_mm }
                | CanvasShapeKind::BreakLine { start_mm, end_mm }
                | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                | CanvasShapeKind::MatchLine { start_mm, end_mm }
                | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                | CanvasShapeKind::StairRun { start_mm, end_mm }
                | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                | CanvasShapeKind::Dimension { start_mm, end_mm }
                | CanvasShapeKind::RadialDim {
                    center_mm: start_mm,
                    edge_mm: end_mm,
                }
                | CanvasShapeKind::LeaderNote {
                    tip_mm: start_mm,
                    tail_mm: end_mm,
                    ..
                } => {
                    let vx = end_mm[0] - start_mm[0];
                    let vy = end_mm[1] - start_mm[1];
                    let len = vx.hypot(vy).max(1.0);
                    let nx = -vy / len * offset_mm;
                    let ny = vx / len * offset_mm;
                    start_mm[0] += nx;
                    start_mm[1] += ny;
                    end_mm[0] += nx;
                    end_mm[1] += ny;
                }
                CanvasShapeKind::AngularDim {
                    vertex_mm,
                    arm1_mm,
                    arm2_mm,
                } => {
                    for p in [vertex_mm, arm1_mm, arm2_mm] {
                        p[0] += offset_mm;
                        p[1] += offset_mm;
                    }
                }
                CanvasShapeKind::Rectangle { min_mm, max_mm }
                | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                | CanvasShapeKind::Wipeout { min_mm, max_mm }
                | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                    min_mm[0] -= offset_mm;
                    min_mm[1] -= offset_mm;
                    max_mm[0] += offset_mm;
                    max_mm[1] += offset_mm;
                }
                CanvasShapeKind::Circle { radius_mm, .. }
                | CanvasShapeKind::Polygon { radius_mm, .. } => {
                    *radius_mm = (*radius_mm + offset_mm).max(100.0);
                }
                CanvasShapeKind::Donut { inner_r_mm, outer_r_mm, .. } => {
                    *inner_r_mm = (*inner_r_mm + offset_mm).max(50.0);
                    *outer_r_mm = (*outer_r_mm + offset_mm).max(*inner_r_mm + 50.0);
                }
                CanvasShapeKind::Ellipse { rx_mm, ry_mm, .. } => {
                    *rx_mm = (*rx_mm + offset_mm).max(100.0);
                    *ry_mm = (*ry_mm + offset_mm).max(100.0);
                }
                CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                    for p in [start_mm, mid_mm, end_mm] {
                        p[0] += offset_mm;
                        p[1] += offset_mm;
                    }
                }
                CanvasShapeKind::Freehand { points_mm }
                | CanvasShapeKind::Polyline { points_mm, .. } => {
                    for p in points_mm {
                        p[0] += offset_mm;
                        p[1] += offset_mm;
                    }
                }
                CanvasShapeKind::Spline { control_pts_mm } => {
                    for p in control_pts_mm {
                        p[0] += offset_mm;
                        p[1] += offset_mm;
                    }
                }
                CanvasShapeKind::Callout { pos_mm, .. }
                | CanvasShapeKind::SpotElevation { pos_mm, .. }
                | CanvasShapeKind::ElevationMark { pos_mm, .. }
                | CanvasShapeKind::NorthArrow { pos_mm, .. }
                | CanvasShapeKind::RoomTag { pos_mm, .. }
                | CanvasShapeKind::NodePoint { pos_mm }
                | CanvasShapeKind::MText { pos_mm, .. } => {
                    pos_mm[0] += offset_mm;
                    pos_mm[1] += offset_mm;
                }
            }
            let new_id = self.next_entity_id;
            self.next_entity_id += 1;
            cloned.id = new_id;
            self.entities.push(cloned);
            new_ids.push(new_id);
        }
        self.selected_entity_ids = new_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Creates a mirrored duplicate of the selected entities (or latest entity) across vertical axis `x = mirror_x_mm`.
    pub fn mirror_selected_or_last(&mut self, mirror_x_mm: f64) -> bool {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let mx = |x: f64| 2.0 * mirror_x_mm - x;
        let mut new_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            let mut cloned = self.entities[idx].clone();
            match &mut cloned.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::CenterLine { start_mm, end_mm }
                | CanvasShapeKind::BreakLine { start_mm, end_mm }
                | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                | CanvasShapeKind::MatchLine { start_mm, end_mm }
                | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                | CanvasShapeKind::StairRun { start_mm, end_mm }
                | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                | CanvasShapeKind::Dimension { start_mm, end_mm }
                | CanvasShapeKind::RadialDim {
                    center_mm: start_mm,
                    edge_mm: end_mm,
                }
                | CanvasShapeKind::LeaderNote {
                    tip_mm: start_mm,
                    tail_mm: end_mm,
                    ..
                } => {
                    start_mm[0] = mx(start_mm[0]);
                    end_mm[0] = mx(end_mm[0]);
                }
                CanvasShapeKind::AngularDim {
                    vertex_mm,
                    arm1_mm,
                    arm2_mm,
                } => {
                    vertex_mm[0] = mx(vertex_mm[0]);
                    arm1_mm[0] = mx(arm1_mm[0]);
                    arm2_mm[0] = mx(arm2_mm[0]);
                }
                CanvasShapeKind::Rectangle { min_mm, max_mm }
                | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                | CanvasShapeKind::Wipeout { min_mm, max_mm }
                | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                    let nx0 = mx(max_mm[0]);
                    let nx1 = mx(min_mm[0]);
                    min_mm[0] = nx0.min(nx1);
                    max_mm[0] = nx0.max(nx1);
                }
                CanvasShapeKind::Circle { center_mm, .. }
                | CanvasShapeKind::Polygon { center_mm, .. }
                | CanvasShapeKind::Ellipse { center_mm, .. }
                | CanvasShapeKind::Donut { center_mm, .. } => {
                    center_mm[0] = mx(center_mm[0]);
                }
                CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                    start_mm[0] = mx(start_mm[0]);
                    mid_mm[0] = mx(mid_mm[0]);
                    end_mm[0] = mx(end_mm[0]);
                }
                CanvasShapeKind::Freehand { points_mm }
                | CanvasShapeKind::Polyline { points_mm, .. } => {
                    for p in points_mm {
                        p[0] = mx(p[0]);
                    }
                }
                CanvasShapeKind::Spline { control_pts_mm } => {
                    for p in control_pts_mm {
                        p[0] = mx(p[0]);
                    }
                }
                CanvasShapeKind::Callout { pos_mm, .. }
                | CanvasShapeKind::SpotElevation { pos_mm, .. }
                | CanvasShapeKind::ElevationMark { pos_mm, .. }
                | CanvasShapeKind::NorthArrow { pos_mm, .. }
                | CanvasShapeKind::RoomTag { pos_mm, .. }
                | CanvasShapeKind::NodePoint { pos_mm }
                | CanvasShapeKind::MText { pos_mm, .. } => {
                    pos_mm[0] = mx(pos_mm[0]);
                }
            }
            let new_id = self.next_entity_id;
            self.next_entity_id += 1;
            cloned.id = new_id;
            self.entities.push(cloned);
            new_ids.push(new_id);
        }
        self.selected_entity_ids = new_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Parses CAD Cartesian (`@dx,dy` or `dx,dy`) or polar (`@dist<deg` or `dist<deg`) coordinate vectors in mm.
    pub fn parse_cad_delta_expr(raw: &str) -> Option<(f64, f64)> {
        let s = raw.trim().trim_start_matches('@');
        if let Some((d_str, a_str)) = s.split_once('<') {
            let dist = d_str.trim().parse::<f64>().ok()?;
            let rad = a_str.trim().parse::<f64>().ok()?.to_radians();
            return Some((dist * rad.cos(), dist * rad.sin()));
        }
        if let Some((x_str, y_str)) = s.split_once(',') {
            let dx = x_str.trim().parse::<f64>().ok()?;
            let dy = y_str.trim().parse::<f64>().ok()?;
            return Some((dx, dy));
        }
        None
    }

    /// Creates a displaced duplicate of the selected entities (or latest entity) by `(dx_mm, dy_mm)` with undo support.
    pub fn duplicate_selected_or_last(&mut self, dx_mm: f64, dy_mm: f64) -> bool {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let mut new_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            let mut cloned = self.entities[idx].clone();
            Self::translate_kind(&mut cloned.kind, dx_mm, dy_mm);
            let new_id = self.next_entity_id;
            self.next_entity_id += 1;
            cloned.id = new_id;
            self.entities.push(cloned);
            new_ids.push(new_id);
        }
        self.selected_entity_ids = new_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Computes engineering summary metrics for a single 2D CAD sketch entity by ID.
    pub fn entity_summary(&self, id: usize) -> Option<(&'static str, f64, f64, f64, String, [u8; 3], f32)> {
        let ent = self.entities.iter().find(|e| e.id == id)?;
        let (kind_label, length_m, area_m2, radius_m, detail) = match &ent.kind {
            CanvasShapeKind::Line { start_mm, end_mm } => {
                let dx = (end_mm[0] - start_mm[0]) * 0.001;
                let dy = (end_mm[1] - start_mm[1]) * 0.001;
                let len = dx.hypot(dy);
                (
                    "Line Segment",
                    len,
                    0.0,
                    0.0,
                    format!(
                        "({:.2}, {:.2}) -> ({:.2}, {:.2}) m",
                        start_mm[0] * 0.001,
                        start_mm[1] * 0.001,
                        end_mm[0] * 0.001,
                        end_mm[1] * 0.001
                    ),
                )
            }
            CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                let w = (max_mm[0] - min_mm[0]).abs() * 0.001;
                let h = (max_mm[1] - min_mm[1]).abs() * 0.001;
                ("Rectangle", 2.0 * (w + h), w * h, 0.0, format!("{w:.2}m x {h:.2}m"))
            }
            CanvasShapeKind::Circle { center_mm, radius_mm } => {
                let r = (*radius_mm).abs() * 0.001;
                (
                    "Circle",
                    2.0 * std::f64::consts::PI * r,
                    std::f64::consts::PI * r * r,
                    r,
                    format!(
                        "Center ({:.2}, {:.2}) m",
                        center_mm[0] * 0.001,
                        center_mm[1] * 0.001
                    ),
                )
            }
            CanvasShapeKind::Dimension { start_mm, end_mm } => {
                let len =
                    ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Dimension", len, 0.0, 0.0, format!("Span {len:.3} m"))
            }
            CanvasShapeKind::Freehand { points_mm } => {
                let mut len = 0.0;
                for w in points_mm.windows(2) {
                    len += ((w[1][0] - w[0][0]) * 0.001).hypot((w[1][1] - w[0][1]) * 0.001);
                }
                ("Freehand", len, 0.0, 0.0, format!("{} vertices", points_mm.len()))
            }
            CanvasShapeKind::Polyline { points_mm, closed } => {
                let mut len = 0.0;
                for w in points_mm.windows(2) {
                    len += ((w[1][0] - w[0][0]) * 0.001).hypot((w[1][1] - w[0][1]) * 0.001);
                }
                if *closed && points_mm.len() >= 3 {
                    let a = points_mm[points_mm.len() - 1];
                    let b = points_mm[0];
                    len += ((b[0] - a[0]) * 0.001).hypot((b[1] - a[1]) * 0.001);
                }
                (
                    if *closed { "Closed Polyline" } else { "Polyline Chain" },
                    len,
                    0.0,
                    0.0,
                    format!("{} vertices", points_mm.len()),
                )
            }
            CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                let r = (*radius_mm).abs() * 0.001;
                let n = (*sides).max(3) as f64;
                let side_len = 2.0 * r * (std::f64::consts::PI / n).sin();
                let area = 0.5 * n * r * r * (2.0 * std::f64::consts::PI / n).sin();
                (
                    "Regular Polygon",
                    side_len * n,
                    area,
                    r,
                    format!("{}-gon @ ({:.2}, {:.2}) m", sides, center_mm[0] * 0.001, center_mm[1] * 0.001),
                )
            }
            CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => {
                let a = (*rx_mm).abs() * 0.001;
                let b = (*ry_mm).abs() * 0.001;
                let perim = std::f64::consts::PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
                (
                    "Ellipse",
                    perim,
                    std::f64::consts::PI * a * b,
                    a.max(b),
                    format!("rx={a:.2}m ry={b:.2}m @ ({:.2}, {:.2})", center_mm[0] * 0.001, center_mm[1] * 0.001),
                )
            }
            CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                let pts = circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 24);
                let mut len = 0.0;
                for w in pts.windows(2) {
                    len += ((w[1][0] - w[0][0]) * 0.001).hypot((w[1][1] - w[0][1]) * 0.001);
                }
                ("3-Point Arc", len, 0.0, 0.0, format!("Arc length {len:.3} m"))
            }
            CanvasShapeKind::Spline { control_pts_mm } => {
                let pts = catmull_rom_spline_points(control_pts_mm, 10);
                let mut len = 0.0;
                for w in pts.windows(2) {
                    len += ((w[1][0] - w[0][0]) * 0.001).hypot((w[1][1] - w[0][1]) * 0.001);
                }
                ("Smooth Spline", len, 0.0, 0.0, format!("{} control pts", control_pts_mm.len()))
            }
            CanvasShapeKind::HatchRegion { min_mm, max_mm, pattern } => {
                let w = (max_mm[0] - min_mm[0]).abs() * 0.001;
                let h = (max_mm[1] - min_mm[1]).abs() * 0.001;
                ("Filled Region", 2.0 * (w + h), w * h, 0.0, format!("{} · {w:.2}m x {h:.2}m", pattern.label()))
            }
            CanvasShapeKind::RevisionCloud { min_mm, max_mm, note } => {
                let w = (max_mm[0] - min_mm[0]).abs() * 0.001;
                let h = (max_mm[1] - min_mm[1]).abs() * 0.001;
                ("Revision Cloud", 2.0 * (w + h), w * h, 0.0, format!("{} ({w:.2}x{h:.2}m)", note))
            }
            CanvasShapeKind::CenterLine { start_mm, end_mm } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Centerline Axis", len, 0.0, 0.0, format!("C/L {len:.3} m"))
            }
            CanvasShapeKind::BreakLine { start_mm, end_mm } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Break Line", len, 0.0, 0.0, format!("Cut span {len:.3} m"))
            }
            CanvasShapeKind::SectionMark { start_mm, end_mm, label } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Section Mark", len, 0.0, 0.0, format!("Section {label} ({len:.2} m)"))
            }
            CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                let deg = angle_between_arms_deg(*vertex_mm, *arm1_mm, *arm2_mm);
                ("Angular Dimension", 0.0, 0.0, 0.0, format!("{deg:.1}°"))
            }
            CanvasShapeKind::RadialDim { center_mm, edge_mm } => {
                let r = ((edge_mm[0] - center_mm[0]) * 0.001).hypot((edge_mm[1] - center_mm[1]) * 0.001);
                ("Radial Dimension", 0.0, 0.0, r, format!("R={r:.3} m (Ø{:.3} m)", 2.0 * r))
            }
            CanvasShapeKind::SpotElevation { pos_mm, elev_m } => (
                "Spot Elevation",
                0.0,
                0.0,
                0.0,
                format!("EL {elev_m:+.2} m @ ({:.2}, {:.2})", pos_mm[0] * 0.001, pos_mm[1] * 0.001),
            ),
            CanvasShapeKind::SlopeArrow { start_mm, end_mm, slope_pct } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                let ratio = if slope_pct.abs() > 0.01 { format!("1:{:.0}", 100.0 / slope_pct.abs()) } else { "Flat".to_string() };
                ("Spot Slope", len, 0.0, 0.0, format!("i={slope_pct:.1}% ({ratio})"))
            }
            CanvasShapeKind::ElevationMark { pos_mm, label, dir_deg } => (
                "Elevation Marker",
                0.0,
                0.0,
                0.0,
                format!("{label} ({dir_deg:.0}°) @ ({:.2}, {:.2})", pos_mm[0] * 0.001, pos_mm[1] * 0.001),
            ),
            CanvasShapeKind::DetailCallout { min_mm, max_mm, ref_label } => {
                let w = (max_mm[0] - min_mm[0]).abs() * 0.001;
                let h = (max_mm[1] - min_mm[1]).abs() * 0.001;
                ("Detail Callout", 2.0 * (w + h), w * h, 0.0, format!("{ref_label} ({w:.2}x{h:.2}m)"))
            }
            CanvasShapeKind::MatchLine { start_mm, end_mm } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Matchline", len, 0.0, 0.0, format!("Sheet split {len:.2} m"))
            }
            CanvasShapeKind::NorthArrow { pos_mm, rotation_deg } => (
                "North Arrow",
                0.0,
                0.0,
                0.0,
                format!("N @ {rotation_deg:.0}° ({:.2}, {:.2})", pos_mm[0] * 0.001, pos_mm[1] * 0.001),
            ),
            CanvasShapeKind::RoomTag { name, number, area_m2, .. } => (
                "Room Tag",
                0.0,
                *area_m2,
                0.0,
                format!("{name} #{number} · {area_m2:.1} m²"),
            ),
            CanvasShapeKind::DoorSwing { hinge_mm, latch_mm } => {
                let w = ((latch_mm[0] - hinge_mm[0]) * 0.001).hypot((latch_mm[1] - hinge_mm[1]) * 0.001);
                ("2D Door Swing", w, 0.0, w, format!("Leaf {w:.2} m (90°)"))
            }
            CanvasShapeKind::StairRun { start_mm, end_mm } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                let treads = ((len * 1000.0) / 280.0).round().max(2.0) as usize;
                ("Stair Run", len, 0.0, 0.0, format!("{treads} treads · {len:.2} m"))
            }
            CanvasShapeKind::InsulationBatt { start_mm, end_mm } => {
                let len = ((end_mm[0] - start_mm[0]) * 0.001).hypot((end_mm[1] - start_mm[1]) * 0.001);
                ("Batt Insulation", len, 0.0, 0.0, format!("INS {len:.2} m"))
            }
            CanvasShapeKind::XLine { base_mm, dir_mm } => {
                let ang = (dir_mm[1] - base_mm[1]).atan2(dir_mm[0] - base_mm[0]).to_degrees();
                ("Construction Line (XL)", 0.0, 0.0, 0.0, format!("∞ @ {ang:.1}°"))
            }
            CanvasShapeKind::Ray { start_mm, through_mm } => {
                let ang = (through_mm[1] - start_mm[1]).atan2(through_mm[0] - start_mm[0]).to_degrees();
                ("Construction Ray", 0.0, 0.0, 0.0, format!("→ @ {ang:.1}°"))
            }
            CanvasShapeKind::NodePoint { pos_mm } => (
                "Node Point (PO)",
                0.0,
                0.0,
                0.0,
                format!("({:.2}, {:.2}) m", pos_mm[0] * 0.001, pos_mm[1] * 0.001),
            ),
            CanvasShapeKind::Donut { inner_r_mm, outer_r_mm, .. } => {
                let ri = inner_r_mm * 0.001;
                let ro = outer_r_mm * 0.001;
                let area = std::f64::consts::PI * (ro * ro - ri * ri).max(0.0);
                ("Donut (DO)", 2.0 * std::f64::consts::PI * ro, area, ro, format!("ID={:.2}m OD={:.2}m", 2.0 * ri, 2.0 * ro))
            }
            CanvasShapeKind::Wipeout { min_mm, max_mm } => {
                let w = (max_mm[0] - min_mm[0]).abs() * 0.001;
                let h = (max_mm[1] - min_mm[1]).abs() * 0.001;
                ("Wipeout Mask", 2.0 * (w + h), w * h, 0.0, format!("{w:.2}m x {h:.2}m"))
            }
            CanvasShapeKind::MText { pos_mm, text } => (
                "MText Block",
                0.0,
                0.0,
                0.0,
                format!("{text} @ ({:.2}, {:.2}) m", pos_mm[0] * 0.001, pos_mm[1] * 0.001),
            ),
            CanvasShapeKind::LeaderNote { tip_mm, tail_mm, text } => {
                let len = ((tail_mm[0] - tip_mm[0]) * 0.001).hypot((tail_mm[1] - tip_mm[1]) * 0.001);
                ("Leader Note", len, 0.0, 0.0, format!("{text} ({len:.2} m)"))
            }
            CanvasShapeKind::Callout { pos_mm, text } => (
                "Annotation Callout",
                0.0,
                0.0,
                0.0,
                format!(
                    "{} @ ({:.2}, {:.2}) m",
                    text,
                    pos_mm[0] * 0.001,
                    pos_mm[1] * 0.001
                ),
            ),
        };
        Some((
            kind_label,
            length_m,
            area_m2,
            radius_m,
            detail,
            ent.color_rgb,
            ent.stroke_width,
        ))
    }

    /// Updates stroke width and RGB color for a single CAD sketch entity with undo support.
    pub fn update_entity_style(&mut self, id: usize, color_rgb: [u8; 3], stroke_width: f32) -> bool {
        if !self.entities.iter().any(|e| e.id == id) {
            return false;
        }
        self.push_undo();
        if let Some(ent) = self.entities.iter_mut().find(|e| e.id == id) {
            ent.color_rgb = color_rgb;
            ent.stroke_width = stroke_width.clamp(0.8, 12.0);
        }
        true
    }

    /// Duplicates a specific CAD sketch entity with `(dx_mm, dy_mm)` offset and undo support.
    pub fn duplicate_offset_entity(&mut self, id: usize, dx_mm: f64, dy_mm: f64) -> Option<usize> {
        let idx = self.entities.iter().position(|e| e.id == id)?;
        self.push_undo();
        let mut cloned = self.entities[idx].clone();
        Self::translate_kind(&mut cloned.kind, dx_mm, dy_mm);
        let new_id = self.next_entity_id;
        self.next_entity_id += 1;
        cloned.id = new_id;
        self.entities.push(cloned);
        self.set_single_selection(Some(new_id));
        Some(new_id)
    }

    /// Deletes a specific CAD sketch entity by ID with undo support.
    pub fn delete_entity_by_id(&mut self, id: usize) -> bool {
        let Some(pos) = self.entities.iter().position(|e| e.id == id) else {
            return false;
        };
        self.push_undo();
        self.entities.remove(pos);
        self.selected_entity_ids.retain(|&eid| eid != id);
        if self.selected_entity_id == Some(id) {
            self.selected_entity_id = self.selected_entity_ids.first().copied();
        }
        true
    }

    /// Reassigns a CAD sketch entity to `target_layer_id`, enforcing both source and destination layer locks.
    pub fn reassign_entity_layer(&mut self, entity_id: usize, target_layer_id: &str) -> bool {
        let target_key = if target_layer_id.trim().is_empty() {
            "0-Sketch"
        } else {
            target_layer_id.trim()
        };
        let Some(target_rgb) = self.visibility_graphics.layer_color_rgb(target_key) else {
            return false;
        };
        if self.visibility_graphics.is_cad_layer_locked(target_key) {
            return false;
        }
        let Some(cur_layer) = self
            .entities
            .iter()
            .find(|e| e.id == entity_id)
            .map(|e| {
                if e.layer_id.trim().is_empty() {
                    "0-Sketch".to_string()
                } else {
                    e.layer_id.trim().to_string()
                }
            })
        else {
            return false;
        };
        if cur_layer == target_key || self.visibility_graphics.is_cad_layer_locked(&cur_layer) {
            return false;
        }
        self.push_undo();
        let by_layer = self.visibility_graphics.color_by_layer;
        if let Some(ent) = self.entities.iter_mut().find(|e| e.id == entity_id) {
            ent.layer_id = target_key.to_string();
            if by_layer {
                ent.color_rgb = target_rgb;
            }
        }
        true
    }

    /// Deletes a non-locked custom CAD layer and safely migrates any entities on it to `"0-Sketch"`.
    pub fn delete_cad_layer_and_reassign_entities(&mut self, layer_id: &str) -> Option<usize> {
        let key = layer_id.trim();
        if key.is_empty() || key == "0-Sketch" {
            return None;
        }
        let exists_unlocked = self
            .visibility_graphics
            .cad_layers
            .iter()
            .any(|l| l.id == key && !l.locked);
        if !exists_unlocked {
            return None;
        }
        let migrate_count = self
            .entities
            .iter()
            .filter(|e| e.layer_id == key)
            .count();
        if migrate_count > 0 {
            self.push_undo();
            for ent in &mut self.entities {
                if ent.layer_id == key {
                    ent.layer_id = "0-Sketch".to_string();
                }
            }
        }
        if self.visibility_graphics.delete_custom_layer(key) {
            Some(migrate_count)
        } else {
            None
        }
    }

    /// Clears recorded geodesic and 3D spatial measurement vertices & pins.
    pub fn clear_measure(&mut self) {
        self.measure_points_lat_lon.clear();
        self.measure_3d.clear_all();
    }

    /// Computes live geodesic measurement summary: `(polyline_m, optional_polygon_area_m2, vertex_count)`.
    pub fn geodesic_measure_summary(&self) -> (f64, Option<f64>, usize) {
        let total_m = crate::core::gis::SlippyMapState::geodetic_polyline_length_m(
            &self.measure_points_lat_lon,
        );
        let area_m2 = if self.measure_area_mode && self.measure_points_lat_lon.len() >= 3 {
            Some(crate::core::gis::SlippyMapState::geodetic_polygon_area_m2(
                &self.measure_points_lat_lon,
            ))
        } else {
            None
        };
        (total_m, area_m2, self.measure_points_lat_lon.len())
    }

    /// Adds a precision parametric 2D Line anchored at `(0, 0)` with exact length `length_m` and azimuth `angle_deg`.
    pub fn commit_parametric_2d_line(
        &mut self,
        length_m: f64,
        angle_deg: f64,
        pillar_badge: &str,
        pillar_name: &str,
    ) -> usize {
        self.push_undo();
        let len_mm = length_m.abs().max(0.1) * 1000.0;
        let rad = angle_deg.to_radians();
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(CanvasEntity {
            id,
            pillar_badge: pillar_badge.to_string(),
            pillar_name: pillar_name.to_string(),
            kind: CanvasShapeKind::Line {
                start_mm: [0.0, 0.0],
                end_mm: [len_mm * rad.cos(), len_mm * rad.sin()],
            },
            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
            stroke_width: 2.2,
            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
        });
        self.set_single_selection(Some(id));
        id
    }

    /// Adds a precision parametric 2D Rectangle centered at the origin with `width_m` x `height_m`.
    pub fn commit_parametric_2d_rect(
        &mut self,
        width_m: f64,
        height_m: f64,
        pillar_badge: &str,
        pillar_name: &str,
    ) -> usize {
        self.push_undo();
        let hw = width_m.abs().max(0.1) * 500.0;
        let hh = height_m.abs().max(0.1) * 500.0;
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(CanvasEntity {
            id,
            pillar_badge: pillar_badge.to_string(),
            pillar_name: pillar_name.to_string(),
            kind: CanvasShapeKind::Rectangle {
                min_mm: [-hw, -hh],
                max_mm: [hw, hh],
            },
            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
            stroke_width: 2.2,
            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
        });
        self.set_single_selection(Some(id));
        id
    }

    /// Adds a precision parametric 2D Circle centered at the origin with `radius_m`.
    pub fn commit_parametric_2d_circle(
        &mut self,
        radius_m: f64,
        pillar_badge: &str,
        pillar_name: &str,
    ) -> usize {
        self.push_undo();
        let r_mm = radius_m.abs().max(0.1) * 1000.0;
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(CanvasEntity {
            id,
            pillar_badge: pillar_badge.to_string(),
            pillar_name: pillar_name.to_string(),
            kind: CanvasShapeKind::Circle {
                center_mm: [0.0, 0.0],
                radius_mm: r_mm,
            },
            color_rgb: self.visibility_graphics.active_cad_layer_color_rgb(),
            stroke_width: 2.2,
            layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
        });
        self.set_single_selection(Some(id));
        id
    }

    /// Rotates the selected entities (or latest entity) around each entity centroid by `angle_deg` degrees with undo support.
    pub fn rotate_selected_or_last(&mut self, angle_deg: f64) -> bool {
        let indices = self.unlocked_target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let rad = angle_deg.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        let rot_pt = |pt: [f64; 2], pivot: [f64; 2]| -> [f64; 2] {
            let rx = pt[0] - pivot[0];
            let ry = pt[1] - pivot[1];
            [pivot[0] + rx * c - ry * s, pivot[1] + rx * s + ry * c]
        };
        let mut rot_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            if let Some(ent) = self.entities.get_mut(idx) {
                match &mut ent.kind {
                    CanvasShapeKind::Line { start_mm, end_mm }
                    | CanvasShapeKind::CenterLine { start_mm, end_mm }
                    | CanvasShapeKind::BreakLine { start_mm, end_mm }
                    | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                    | CanvasShapeKind::MatchLine { start_mm, end_mm }
                    | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                    | CanvasShapeKind::StairRun { start_mm, end_mm }
                    | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                    | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                    | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                    | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                    | CanvasShapeKind::Dimension { start_mm, end_mm }
                    | CanvasShapeKind::RadialDim {
                        center_mm: start_mm,
                        edge_mm: end_mm,
                    }
                    | CanvasShapeKind::LeaderNote {
                        tip_mm: start_mm,
                        tail_mm: end_mm,
                        ..
                    } => {
                        let pivot = [
                            0.5 * (start_mm[0] + end_mm[0]),
                            0.5 * (start_mm[1] + end_mm[1]),
                        ];
                        *start_mm = rot_pt(*start_mm, pivot);
                        *end_mm = rot_pt(*end_mm, pivot);
                    }
                    CanvasShapeKind::AngularDim {
                        vertex_mm,
                        arm1_mm,
                        arm2_mm,
                    } => {
                        let pivot = *vertex_mm;
                        *arm1_mm = rot_pt(*arm1_mm, pivot);
                        *arm2_mm = rot_pt(*arm2_mm, pivot);
                    }
                    CanvasShapeKind::Rectangle { min_mm, max_mm }
                    | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                    | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                    | CanvasShapeKind::Wipeout { min_mm, max_mm }
                    | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                        let pivot = [0.5 * (min_mm[0] + max_mm[0]), 0.5 * (min_mm[1] + max_mm[1])];
                        let corners = [
                            rot_pt([min_mm[0], min_mm[1]], pivot),
                            rot_pt([max_mm[0], min_mm[1]], pivot),
                            rot_pt([max_mm[0], max_mm[1]], pivot),
                            rot_pt([min_mm[0], max_mm[1]], pivot),
                        ];
                        let x0 = corners.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
                        let x1 = corners.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
                        let y0 = corners.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
                        let y1 = corners.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
                        *min_mm = [x0, y0];
                        *max_mm = [x1, y1];
                    }
                    CanvasShapeKind::Ellipse { rx_mm, ry_mm, .. } => {
                        if (angle_deg.abs() - 90.0).abs() < 15.0 {
                            std::mem::swap(rx_mm, ry_mm);
                        }
                    }
                    CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                        let pivot = [
                            (start_mm[0] + mid_mm[0] + end_mm[0]) / 3.0,
                            (start_mm[1] + mid_mm[1] + end_mm[1]) / 3.0,
                        ];
                        *start_mm = rot_pt(*start_mm, pivot);
                        *mid_mm = rot_pt(*mid_mm, pivot);
                        *end_mm = rot_pt(*end_mm, pivot);
                    }
                    CanvasShapeKind::Freehand { points_mm }
                    | CanvasShapeKind::Polyline { points_mm, .. }
                        if !points_mm.is_empty() =>
                    {
                        let n = points_mm.len() as f64;
                        let pivot = [
                            points_mm.iter().map(|p| p[0]).sum::<f64>() / n,
                            points_mm.iter().map(|p| p[1]).sum::<f64>() / n,
                        ];
                        for p in points_mm {
                            *p = rot_pt(*p, pivot);
                        }
                    }
                    CanvasShapeKind::Spline { control_pts_mm } if !control_pts_mm.is_empty() => {
                        let n = control_pts_mm.len() as f64;
                        let pivot = [
                            control_pts_mm.iter().map(|p| p[0]).sum::<f64>() / n,
                            control_pts_mm.iter().map(|p| p[1]).sum::<f64>() / n,
                        ];
                        for p in control_pts_mm {
                            *p = rot_pt(*p, pivot);
                        }
                    }
                    CanvasShapeKind::NorthArrow { rotation_deg, .. } => {
                        *rotation_deg = (*rotation_deg + angle_deg).rem_euclid(360.0);
                    }
                    CanvasShapeKind::ElevationMark { dir_deg, .. } => {
                        *dir_deg = (*dir_deg + angle_deg).rem_euclid(360.0);
                    }
                    CanvasShapeKind::Circle { .. }
                    | CanvasShapeKind::Polygon { .. }
                    | CanvasShapeKind::Donut { .. }
                    | CanvasShapeKind::Callout { .. }
                    | CanvasShapeKind::SpotElevation { .. }
                    | CanvasShapeKind::RoomTag { .. }
                    | CanvasShapeKind::NodePoint { .. }
                    | CanvasShapeKind::MText { .. }
                    | CanvasShapeKind::Freehand { .. }
                    | CanvasShapeKind::Polyline { .. }
                    | CanvasShapeKind::Spline { .. } => {}
                }
                rot_ids.push(ent.id);
            }
        }
        self.selected_entity_ids = rot_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Generates an orthogonal CAD structural grid (`nx` columns by `ny` rows at spacing `dx_mm`, `dy_mm`).
    pub fn generate_structural_grid(
        &mut self,
        nx: usize,
        ny: usize,
        dx_mm: f64,
        dy_mm: f64,
        active_pillar: NavigationPillar,
        origin_mm: [f64; 2],
    ) -> usize {
        let cols = nx.clamp(2, 16);
        let rows = ny.clamp(2, 16);
        let sx = dx_mm.clamp(500.0, 30_000.0);
        let sy = dy_mm.clamp(500.0, 30_000.0);
        self.push_undo();

        let total_w = (cols - 1) as f64 * sx;
        let total_h = (rows - 1) as f64 * sy;
        let badge = active_pillar.badge().to_string();
        let pname = active_pillar.clean_name().to_string();
        let col = self.active_color_rgb();
        let mut created_ids = Vec::with_capacity(cols + rows);

        for ix in 0..cols {
            let x = origin_mm[0] + ix as f64 * sx;
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: badge.clone(),
                pillar_name: pname.clone(),
                kind: CanvasShapeKind::Line {
                    start_mm: [x, origin_mm[1]],
                    end_mm: [x, origin_mm[1] + total_h],
                },
                color_rgb: col,
                stroke_width: self.stroke_width,
                layer_id: "S-Grid".to_string(),
            });
            created_ids.push(id);
        }
        for iy in 0..rows {
            let y = origin_mm[1] + iy as f64 * sy;
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: badge.clone(),
                pillar_name: pname.clone(),
                kind: CanvasShapeKind::Line {
                    start_mm: [origin_mm[0], y],
                    end_mm: [origin_mm[0] + total_w, y],
                },
                color_rgb: col,
                stroke_width: self.stroke_width,
                layer_id: "S-Grid".to_string(),
            });
            created_ids.push(id);
        }
        let n = created_ids.len();
        self.selected_entity_ids = created_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        n
    }

    /// Creates a rectangular CAD `ARRAY` of `cols x rows` clones spaced by `(dx_mm, dy_mm)`.
    pub fn array_selected_or_last(&mut self, cols: usize, rows: usize, dx_mm: f64, dy_mm: f64) -> usize {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return 0;
        }
        let c_cnt = cols.clamp(1, 12);
        let r_cnt = rows.clamp(1, 12);
        self.push_undo();
        let mut new_ids = Vec::new();
        for idx in indices {
            let template = self.entities[idx].clone();
            for r in 0..r_cnt {
                for c in 0..c_cnt {
                    if c == 0 && r == 0 {
                        continue;
                    }
                    let mut cloned = template.clone();
                    Self::translate_kind(&mut cloned.kind, c as f64 * dx_mm, r as f64 * dy_mm);
                    let nid = self.next_entity_id;
                    self.next_entity_id += 1;
                    cloned.id = nid;
                    self.entities.push(cloned);
                    new_ids.push(nid);
                }
            }
        }
        let added = new_ids.len();
        if added > 0 {
            self.selected_entity_ids = new_ids;
            self.selected_entity_id = self.selected_entity_ids.first().copied();
        }
        added
    }

    /// Promotes selected (or latest) 2D sketch lines, rectangles, and dimensions into native 3D BIM elements (`BimWall`, `BimRun`, `BimColumn`, `BimSlab`).
    pub fn promote_selection_to_bim(&mut self, bim_project: &mut BimProject) -> (usize, usize, usize) {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return (0, 0, 0);
        }
        let base_lvl_id = bim_project.levels.first().map(|l| l.id).unwrap_or(1);
        let top_lvl_id = bim_project.levels.get(1).map(|l| l.id).unwrap_or(base_lvl_id);
        let mut walls_added = 0usize;
        let mut runs_added = 0usize;
        let mut slabs_added = 0usize;

        for idx in indices {
            if let Some(ent) = self.entities.get(idx) {
                match &ent.kind {
                    CanvasShapeKind::Line { start_mm, end_mm } => {
                        let p0 = crate::core::P2(start_mm[0], start_mm[1]);
                        let p1 = crate::core::P2(end_mm[0], end_mm[1]);
                        if p0.dist(p1) >= 150.0 {
                            let wid = bim_project.alloc_id();
                            bim_project.walls.push(crate::core::BimWall {
                                id: wid,
                                name: format!("Sketch Wall W-{wid}"),
                                base_level_id: base_lvl_id,
                                top_level_id: Some(top_lvl_id).filter(|&t| t != base_lvl_id),
                                unconnected_height_mm: 3600.0,
                                start: p0,
                                end: p1,
                                thickness_mm: 200.0,
                                is_structural: true,
                                layers: crate::core::BimWall::default_compound_layers(200.0),
                                openings: Vec::new(),
                                alignment: None,
                            });
                            walls_added += 1;

                            let rid = bim_project.alloc_id();
                            bim_project.runs.push(crate::core::BimRun {
                                id: rid,
                                name: format!("Sketch Beam B-{rid}"),
                                category: crate::core::RunCategory::StructuralBeam,
                                level_id: top_lvl_id,
                                start: p0,
                                end: p1,
                                start_offset_mm: 0.0,
                                end_offset_mm: 0.0,
                                justify: crate::core::RunJustify::Top,
                                profile_name: "WF 250x125".to_string(),
                                width_mm: 250.0,
                                depth_mm: 400.0,
                                is_round: false,
                                is_wf_profile: true,
                                system_name: "CAD Promote".to_string(),
                                alignment: None,
                            });
                            runs_added += 1;

                            // Ensure end columns exist near endpoints for full FEA continuity
                            for pt in [p0, p1] {
                                let exists = bim_project.columns.iter().any(|c| c.pos.dist(pt) < 120.0);
                                if !exists {
                                    let cid = bim_project.alloc_id();
                                    bim_project.columns.push(crate::core::BimColumn {
                                        id: cid,
                                        name: format!("Col C-{cid}"),
                                        base_level_id: base_lvl_id,
                                        top_level_id: top_lvl_id,
                                        pos: pt,
                                        width_mm: 350.0,
                                        depth_mm: 350.0,
                                        rotation_deg: 0.0,
                                        is_round: false,
                                        is_wf_profile: false,
                                        profile_name: "RC 350x350".to_string(),
                                    });
                                }
                            }
                        }
                    }
                    CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                        let c0 = crate::core::P2(min_mm[0], min_mm[1]);
                        let c1 = crate::core::P2(max_mm[0], min_mm[1]);
                        let c2 = crate::core::P2(max_mm[0], max_mm[1]);
                        let c3 = crate::core::P2(min_mm[0], max_mm[1]);
                        if c0.dist(c1) >= 200.0 && c1.dist(c2) >= 200.0 {
                            let sid = bim_project.alloc_id();
                            bim_project.slabs.push(crate::core::BimSlab {
                                id: sid,
                                name: format!("Sketch Slab S-{sid}"),
                                level_id: base_lvl_id,
                                boundary: vec![c0, c1, c2, c3],
                                openings: Vec::new(),
                                thickness_mm: 160.0,
                                is_roof: false,
                                roof_slope_deg: 0.0,
                                boundary_curves: Vec::new(),
                            });
                            slabs_added += 1;
                            for (p0, p1) in [(c0, c1), (c1, c2), (c2, c3), (c3, c0)] {
                                let wid = bim_project.alloc_id();
                                bim_project.walls.push(crate::core::BimWall {
                                    id: wid,
                                    name: format!("Perimeter Wall W-{wid}"),
                                    base_level_id: base_lvl_id,
                                    top_level_id: Some(top_lvl_id).filter(|&t| t != base_lvl_id),
                                    unconnected_height_mm: 3600.0,
                                    start: p0,
                                    end: p1,
                                    thickness_mm: 200.0,
                                    is_structural: true,
                                    layers: crate::core::BimWall::default_compound_layers(200.0),
                                    openings: Vec::new(),
                                    alignment: None,
                                });
                                walls_added += 1;
                            }
                            for pt in [c0, c1, c2, c3] {
                                let exists = bim_project.columns.iter().any(|c| c.pos.dist(pt) < 120.0);
                                if !exists {
                                    let cid = bim_project.alloc_id();
                                    bim_project.columns.push(crate::core::BimColumn {
                                        id: cid,
                                        name: format!("Col C-{cid}"),
                                        base_level_id: base_lvl_id,
                                        top_level_id: top_lvl_id,
                                        pos: pt,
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
                    }
                    CanvasShapeKind::Dimension { start_mm, end_mm } => {
                        let did = bim_project.alloc_id();
                        bim_project.dimensions.push(crate::core::BimDimension {
                            id: did,
                            start: crate::core::P2(start_mm[0], start_mm[1]),
                            end: crate::core::P2(end_mm[0], end_mm[1]),
                            offset_mm: 350.0,
                        });
                    }
                    CanvasShapeKind::Polyline { points_mm, closed } if points_mm.len() >= 2 => {
                        let count = if *closed && points_mm.len() >= 3 {
                            points_mm.len()
                        } else {
                            points_mm.len() - 1
                        };
                        for i in 0..count {
                            let p0 = crate::core::P2(points_mm[i][0], points_mm[i][1]);
                            let p1 = crate::core::P2(
                                points_mm[(i + 1) % points_mm.len()][0],
                                points_mm[(i + 1) % points_mm.len()][1],
                            );
                            if p0.dist(p1) >= 150.0 {
                                let wid = bim_project.alloc_id();
                                bim_project.walls.push(crate::core::BimWall {
                                    id: wid,
                                    name: format!("Chain Wall W-{wid}"),
                                    base_level_id: base_lvl_id,
                                    top_level_id: Some(top_lvl_id).filter(|&t| t != base_lvl_id),
                                    unconnected_height_mm: 3600.0,
                                    start: p0,
                                    end: p1,
                                    thickness_mm: 200.0,
                                    is_structural: true,
                                    layers: crate::core::BimWall::default_compound_layers(200.0),
                                    openings: Vec::new(),
                                    alignment: None,
                                });
                                walls_added += 1;
                            }
                        }
                        if *closed && points_mm.len() >= 3 {
                            let sid = bim_project.alloc_id();
                            bim_project.slabs.push(crate::core::BimSlab {
                                id: sid,
                                name: format!("Chain Slab S-{sid}"),
                                level_id: base_lvl_id,
                                boundary: points_mm.iter().map(|p| crate::core::P2(p[0], p[1])).collect(),
                                openings: Vec::new(),
                                thickness_mm: 160.0,
                                is_roof: false,
                                roof_slope_deg: 0.0,
                                boundary_curves: Vec::new(),
                            });
                            slabs_added += 1;
                        }
                    }
                    CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                        let pts = regular_polygon_points(*center_mm, *radius_mm, *sides);
                        if pts.len() >= 3 {
                            let sid = bim_project.alloc_id();
                            bim_project.slabs.push(crate::core::BimSlab {
                                id: sid,
                                name: format!("Poly Slab S-{sid}"),
                                level_id: base_lvl_id,
                                boundary: pts.iter().map(|p| crate::core::P2(p[0], p[1])).collect(),
                                openings: Vec::new(),
                                thickness_mm: 160.0,
                                is_roof: false,
                                roof_slope_deg: 0.0,
                                boundary_curves: Vec::new(),
                            });
                            slabs_added += 1;
                        }
                    }
                    CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                        let p0 = crate::core::P2(start_mm[0], start_mm[1]);
                        let pm = crate::core::P2(mid_mm[0], mid_mm[1]);
                        let p1 = crate::core::P2(end_mm[0], end_mm[1]);
                        if p0.dist(p1) >= 150.0 {
                            let wid = bim_project.alloc_id();
                            bim_project.walls.push(crate::core::BimWall {
                                id: wid,
                                name: format!("Curved Wall W-{wid}"),
                                base_level_id: base_lvl_id,
                                top_level_id: Some(top_lvl_id).filter(|&t| t != base_lvl_id),
                                unconnected_height_mm: 3600.0,
                                start: p0,
                                end: p1,
                                thickness_mm: 200.0,
                                is_structural: true,
                                layers: crate::core::BimWall::default_compound_layers(200.0),
                                openings: Vec::new(),
                                alignment: Some(crate::core::bim_topology::AlignmentCurve::Arc3Pt {
                                    start: p0,
                                    mid: pm,
                                    end: p1,
                                }),
                            });
                            walls_added += 1;
                        }
                    }
                    CanvasShapeKind::HatchRegion { min_mm, max_mm, .. } => {
                        let c0 = crate::core::P2(min_mm[0], min_mm[1]);
                        let c1 = crate::core::P2(max_mm[0], min_mm[1]);
                        let c2 = crate::core::P2(max_mm[0], max_mm[1]);
                        let c3 = crate::core::P2(min_mm[0], max_mm[1]);
                        if c0.dist(c1) >= 200.0 && c1.dist(c2) >= 200.0 {
                            let sid = bim_project.alloc_id();
                            bim_project.slabs.push(crate::core::BimSlab {
                                id: sid,
                                name: format!("Filled Slab S-{sid}"),
                                level_id: base_lvl_id,
                                boundary: vec![c0, c1, c2, c3],
                                openings: Vec::new(),
                                thickness_mm: 160.0,
                                is_roof: false,
                                roof_slope_deg: 0.0,
                                boundary_curves: Vec::new(),
                            });
                            slabs_added += 1;
                        }
                    }
                    CanvasShapeKind::DoorSwing { hinge_mm, latch_mm } => {
                        let mid = crate::core::P2(
                            0.5 * (hinge_mm[0] + latch_mm[0]),
                            0.5 * (hinge_mm[1] + latch_mm[1]),
                        );
                        let width_mm = (latch_mm[0] - hinge_mm[0])
                            .hypot(latch_mm[1] - hinge_mm[1])
                            .clamp(600.0, 2400.0);
                        if let Some((w_idx, dist)) = bim_project
                            .walls
                            .iter()
                            .enumerate()
                            .map(|(i, w)| (i, point_to_segment_dist([mid.0, mid.1], [w.start.0, w.start.1], [w.end.0, w.end.1])))
                            .min_by(|a, b| a.1.total_cmp(&b.1))
                        {
                            if dist <= 1500.0 {
                                let w = &mut bim_project.walls[w_idx];
                                let len = w.start.dist(w.end).max(1.0);
                                let offset = ((mid.0 - w.start.0) * (w.end.0 - w.start.0)
                                    + (mid.1 - w.start.1) * (w.end.1 - w.start.1))
                                    / len;
                                let oid = w.openings.len() + 1;
                                w.openings.push(crate::core::BimOpening {
                                    id: oid,
                                    mark: format!("D-{oid}"),
                                    kind: crate::core::OpeningKind::SingleDoor,
                                    offset_along_mm: offset.clamp(width_mm * 0.5, (len - width_mm * 0.5).max(width_mm * 0.5)),
                                    width_mm,
                                    height_mm: 2100.0,
                                    sill_height_mm: 0.0,
                                    flip_facing: false,
                                    flip_hand: false,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if walls_added > 0 {
            bim_project.detect_rooms_on_level(base_lvl_id);
        }
        (walls_added, runs_added, slabs_added)
    }

    pub(super) fn parse_nx_ny_spacing(args: &str, default_n: (usize, usize), default_s: (f64, f64)) -> ((usize, usize), (f64, f64)) {
        let mut toks = args.split_whitespace();
        let (nx, ny) = if let Some(first) = toks.next() {
            if let Some((a, b)) = first.split_once('x') {
                (
                    a.trim().parse::<usize>().unwrap_or(default_n.0),
                    b.trim().parse::<usize>().unwrap_or(default_n.1),
                )
            } else {
                default_n
            }
        } else {
            default_n
        };
        let dx = toks
            .next()
            .and_then(|s| s.trim_end_matches("mm").parse::<f64>().ok())
            .unwrap_or(default_s.0);
        let dy = toks
            .next()
            .and_then(|s| s.trim_end_matches("mm").parse::<f64>().ok())
            .unwrap_or(dx);
        ((nx, ny), (dx, dy))
    }

    /// Executes a typed precision CAD command (`@dx,dy`, `@dist<deg`, `move`, `ro`, `cp`, `o`, `grid`, `array`, `promote`, tools).
    pub fn execute_precision_command(
        &mut self,
        raw: &str,
        active_pillar: NavigationPillar,
        bim_project: &mut BimProject,
    ) -> String {
        let trimmed = raw.trim();
        let lower = trimmed.to_lowercase();
        let anchor = self
            .entities
            .last()
            .and_then(|e| match &e.kind {
                CanvasShapeKind::Line { end_mm, .. } => Some(*end_mm),
                CanvasShapeKind::Rectangle { max_mm, .. } => Some(*max_mm),
                CanvasShapeKind::Circle { center_mm, .. } => Some(*center_mm),
                _ => None,
            })
            .unwrap_or(self.cursor_world_mm);

        if trimmed.starts_with('@') {
            if let Some((dx, dy)) = Self::parse_cad_delta_expr(trimmed) {
                self.push_undo();
                let id = self.next_entity_id;
                self.next_entity_id += 1;
                let end = [anchor[0] + dx, anchor[1] + dy];
                self.entities.push(CanvasEntity {
                    id,
                    pillar_badge: active_pillar.badge().to_string(),
                    pillar_name: active_pillar.clean_name().to_string(),
                    kind: CanvasShapeKind::Line {
                        start_mm: anchor,
                        end_mm: end,
                    },
                    color_rgb: self.active_color_rgb(),
                    stroke_width: self.stroke_width,
                    layer_id: self.visibility_graphics.active_cad_layer_id.clone(),
                });
                self.set_single_selection(Some(id));
                return format!(
                    "Drew relative segment ({:.0}, {:.0}) -> ({:.0}, {:.0}) mm",
                    anchor[0], anchor[1], end[0], end[1]
                );
            }
        }

        if let Some(rest) = lower.strip_prefix("move ") {
            if let Some((dx, dy)) = Self::parse_cad_delta_expr(rest) {
                return if self.translate_selected_or_last(dx, dy) {
                    format!("Moved selection by ({dx:.0}, {dy:.0}) mm")
                } else {
                    "No entity selected or present to move".to_string()
                };
            }
        } else if let Some(rest) = lower.strip_prefix("cp ").or_else(|| lower.strip_prefix("copy ")) {
            if let Some((dx, dy)) = Self::parse_cad_delta_expr(rest) {
                return if self.duplicate_selected_or_last(dx, dy) {
                    format!("Duplicated selection by ({dx:.0}, {dy:.0}) mm")
                } else {
                    "No entity selected or present to duplicate".to_string()
                };
            }
        } else if let Some(rest) = lower.strip_prefix("ro ").or_else(|| lower.strip_prefix("rotate ")) {
            if let Ok(deg) = rest.trim().parse::<f64>() {
                return if self.rotate_selected_or_last(deg) {
                    format!("Rotated selection {deg:.1}°")
                } else {
                    "No entity selected or present to rotate".to_string()
                };
            }
        } else if let Some(rest) = lower.strip_prefix("o ").or_else(|| lower.strip_prefix("offset ")) {
            if let Ok(d) = rest.trim().parse::<f64>() {
                return if self.offset_selected_or_last(d) {
                    format!("Offset duplicate by {d:.0} mm")
                } else {
                    "No entity selected or present to offset".to_string()
                };
            }
        } else if lower == "grid" || lower.starts_with("grid ") {
            let args = lower.strip_prefix("grid").unwrap_or("").trim();
            let ((nx, ny), (dx, dy)) = Self::parse_nx_ny_spacing(args, (4, 3), (6000.0, 5000.0));
            let lines = self.generate_structural_grid(nx, ny, dx, dy, active_pillar, [0.0, 0.0]);
            return format!("Generated {nx}x{ny} structural grid ({lines} axes @ {dx:.0}x{dy:.0} mm)");
        } else if lower == "array" || lower.starts_with("array ") {
            let args = lower.strip_prefix("array").unwrap_or("").trim();
            let ((c, r), (dx, dy)) = Self::parse_nx_ny_spacing(args, (3, 2), (self.cad_step_mm.max(1000.0), self.cad_step_mm.max(1000.0)));
            let added = self.array_selected_or_last(c, r, dx, dy);
            return if added > 0 {
                format!("Arrayed {c}x{r} (+{added} clones @ {dx:.0}x{dy:.0} mm)")
            } else {
                "Select or draw an entity before running ARRAY".to_string()
            };
        }

        match lower.as_str() {
            "v" | "box" | "marquee" => {
                self.active_tool = UniversalCanvasTool::BoxSelect;
                "Active tool: Box Marquee Select (V) — Window L->R | Crossing R->L".to_string()
            }
            "osnap" | "f4" => {
                self.osnap_enabled = !self.osnap_enabled;
                format!("Object Snap (OSNAP F4) = {}", if self.osnap_enabled { "ON" } else { "OFF" })
            }
            "promote" | "tobim" | "bim" => {
                let (w, r, s) = self.promote_selection_to_bim(bim_project);
                if w + r + s > 0 {
                    format!("Promoted CAD selection -> +{w} Walls, +{r} Beams, +{s} Slabs in 3D BIM")
                } else {
                    "Select Lines or Rectangles first to promote into 3D BIM".to_string()
                }
            }
            "l" | "line" => {
                self.active_tool = UniversalCanvasTool::Line;
                "Active tool: Line (L)".to_string()
            }
            "r" | "rect" | "rectangle" => {
                self.active_tool = UniversalCanvasTool::Rectangle;
                "Active tool: Rectangle (R)".to_string()
            }
            "c" | "circle" => {
                self.active_tool = UniversalCanvasTool::Circle;
                "Active tool: Circle (C)".to_string()
            }
            "d" | "dim" | "dimension" => {
                self.active_tool = UniversalCanvasTool::Dimension;
                "Active tool: Dimension (D)".to_string()
            }
            "t" | "text" | "callout" => {
                self.active_tool = UniversalCanvasTool::Callout;
                "Active tool: Callout (T)".to_string()
            }
            "e" | "erase" => {
                self.active_tool = UniversalCanvasTool::Eraser;
                "Active tool: Eraser (E)".to_string()
            }
            "ro" | "rotate" => {
                if self.rotate_selected_or_last(self.cad_rotate_deg) {
                    format!("Rotated selection {:.1}°", self.cad_rotate_deg)
                } else {
                    "No entity to rotate".to_string()
                }
            }
            "cp" | "copy" | "dup" => {
                if self.duplicate_selected_or_last(self.cad_step_mm, 0.0) {
                    format!("Copied selection +{:.0} mm East", self.cad_step_mm)
                } else {
                    "No entity to duplicate".to_string()
                }
            }
            "m" | "move" => {
                if self.translate_selected_or_last(self.cad_step_mm, 0.0) {
                    format!("Moved selection +{:.0} mm East", self.cad_step_mm)
                } else {
                    "No entity to move".to_string()
                }
            }
            "x" | "mirror" => {
                let mx = bim_project
                    .plan_extents_mm()
                    .map_or(0.0, |(a, b)| 0.5 * (a[0] + b[0]));
                if self.mirror_selected_or_last(mx) {
                    format!("Mirrored across X={mx:.0} mm")
                } else {
                    "No entity to mirror".to_string()
                }
            }
            "undo" | "u" => {
                if self.undo() {
                    "Undo applied".to_string()
                } else {
                    "Nothing to undo".to_string()
                }
            }
            "redo" => {
                if self.redo() {
                    "Redo applied".to_string()
                } else {
                    "Nothing to redo".to_string()
                }
            }
            "fit" | "z" => {
                self.fit_world_to_bim_extents(bim_project.plan_extents_mm());
                "Fitted camera to BIM footprint (Z)".to_string()
            }
            "freeze" => {
                self.is_frozen = !self.is_frozen;
                format!("Canvas Frozen = {}", self.is_frozen)
            }
            _ => format!("Unknown CAD command '{}' — try @5000,0 | grid 4x3 6000 | array 3x2 | promote", trimmed),
        }
    }

    /// Deletes the selected entities (or latest entity) with undo support.
    pub fn delete_selected_or_last(&mut self) -> bool {
        let mut indices = self.unlocked_target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        indices.sort_unstable_by(|a, b| b.cmp(a));
        indices.dedup();
        for idx in indices {
            if idx < self.entities.len() {
                self.entities.remove(idx);
            }
        }
        self.set_single_selection(None);
        true
    }

    pub fn clear_entities(&mut self, active_pillar: Option<NavigationPillar>) {
        self.push_undo();
        match active_pillar {
            Some(p) => {
                let badge = p.badge();
                self.entities.retain(|e| e.pillar_badge != badge);
            }
            None => self.entities.clear(),
        }
        self.selected_entity_id = None;
    }

    pub fn count_for_pillar(&self, pillar: NavigationPillar) -> usize {
        let badge = pillar.badge();
        self.entities
            .iter()
            .filter(|e| e.pillar_badge == badge)
            .count()
    }

    /// Builds a single synchronized workspace archive across all 15 modules.
    /// Fits either the active site drawing footprint (if non-empty) or resets to the Global World Map overview.
    pub fn fit_world_or_site(&mut self, has_bim_elements: bool) {
        if self.ground_origin_anchored || !self.entities.is_empty() || has_bim_elements {
            self.world_map.zoom_to_ground_site(
                self.ground_origin_lat_lon.0,
                self.ground_origin_lat_lon.1,
                17.5,
            );
        } else {
            self.world_map.reset_to_global_view();
        }
        self.pan = Vec2::ZERO;
        self.zoom = 1.0;
    }

    /// Auto-fits the World Map camera smoothly around planar BIM extents `[min_mm, max_mm]`.
    pub fn fit_world_to_bim_extents(&mut self, extents_mm: Option<([f64; 2], [f64; 2])>) {
        if let Some((min_mm, max_mm)) = extents_mm {
            let cx = 0.5 * (min_mm[0] + max_mm[0]);
            let cy = 0.5 * (min_mm[1] + max_mm[1]);
            let (lat, lon) = crate::core::gis::SlippyMapState::world_mm_to_lat_lon(
                self.ground_origin_lat_lon,
                [cx, cy],
            );
            let span_m = ((max_mm[0] - min_mm[0]).abs().max((max_mm[1] - min_mm[1]).abs())
                / 1000.0)
                .max(6.0);
            let cos_lat = lat.to_radians().cos().abs().max(0.2);
            let desired_res_m_px = (span_m / 420.0).max(0.01);
            let target_zoom = ((156_543.03392 * cos_lat / desired_res_m_px).log2() as f32)
                .clamp(14.0, 19.0);
            self.ground_origin_anchored = true;
            self.world_map.zoom_to_ground_site(lat, lon, target_zoom);
            self.pan = Vec2::ZERO;
            self.zoom = 1.0;
        } else {
            self.fit_world_or_site(false);
        }
    }

    /// Converts a viewport screen position into `(lat_deg, lon_deg, hit_globe)` using exact ray-sphere picking when in 3D Globe mode.
    pub fn screen_to_lat_lon_with_hit(&self, screen: Pos2, rect: Rect) -> (f64, f64, bool) {
        if self.globe_mode {
            let xform = self
                .last_globe_xform
                .as_ref()
                .filter(|x| x.rect == rect)
                .cloned()
                .unwrap_or_else(|| {
                    GlobeScreenTransform::from_view(
                        rect,
                        self.world_map.center_lat_lon.0,
                        self.world_map.center_lat_lon.1,
                        self.world_map.zoom_level,
                        &self.earth_world.camera,
                    )
                });
            xform.screen_to_lat_lon(screen)
        } else {
            let (lat, lon) = self.world_map.screen_to_lat_lon(screen, rect);
            (lat, lon, true)
        }
    }

    /// Anchors ground `(0, 0) mm` origin to `screen_pos` on Earth if the workspace is still blank.
    pub fn ensure_ground_origin_at_screen(&mut self, screen_pos: Pos2, rect: Rect) {
        if !self.ground_origin_anchored && self.entities.is_empty() {
            let (lat, lon, hit) = self.screen_to_lat_lon_with_hit(screen_pos, rect);
            if hit {
                self.ground_origin_lat_lon = (lat, lon);
                self.ground_origin_anchored = true;
            }
        }
    }

    pub fn world_origin_and_scale(&self, rect: Rect) -> (Pos2, f32) {
        let origin = self.world_to_screen(rect, [0.0, 0.0]);
        let scale = self.world_map.pixels_per_mm_at_origin(self.ground_origin_lat_lon);
        (origin, scale)
    }

    pub fn world_to_screen(&self, rect: Rect, world_mm: [f64; 2]) -> Pos2 {
        if self.ortho_2d.is_active() {
            return self.ortho_2d.world_to_screen(rect, world_mm);
        }
        if self.globe_mode {
            let xform = self
                .last_globe_xform
                .as_ref()
                .filter(|x| x.rect == rect)
                .cloned()
                .unwrap_or_else(|| {
                    GlobeScreenTransform::from_view(
                        rect,
                        self.world_map.center_lat_lon.0,
                        self.world_map.center_lat_lon.1,
                        self.world_map.zoom_level,
                        &self.earth_world.camera,
                    )
                });
            let (lat, lon) =
                SlippyMapState::world_mm_to_lat_lon(self.ground_origin_lat_lon, world_mm);
            if let Some((pos, _cam_z, visible)) = xform.project_lat_lon_elev(lat, lon, 0.0) {
                if visible {
                    return pos;
                }
            }
            return Pos2::new(-1e6, -1e6);
        }
        self.world_map
            .world_mm_to_screen(self.ground_origin_lat_lon, world_mm, rect)
    }

    pub fn screen_to_world(&self, rect: Rect, screen: Pos2) -> [f64; 2] {
        if self.ortho_2d.is_active() {
            return self.ortho_2d.screen_to_world(rect, screen);
        }
        if self.globe_mode {
            let (lat, lon, _) = self.screen_to_lat_lon_with_hit(screen, rect);
            return SlippyMapState::lat_lon_to_world_mm(self.ground_origin_lat_lon, lat, lon);
        }
        self.world_map
            .screen_to_world_mm(self.ground_origin_lat_lon, screen, rect)
    }

    /// Snaps `raw_mm` using Object Snap (OSNAP: Endpoint, Midpoint, Perpendicular, Intersection) and grid snap fallback.
    pub fn snap_point(&self, raw_mm: [f64; 2]) -> [f64; 2] {
        self.snap_point_with_osnap(
            raw_mm,
            self.pending_start_mm,
            None,
            self.last_osnap_radius_mm.max(350.0),
        )
        .0
    }

    /// Resolves exact CAD OSNAP (`Endpoint`, `Midpoint`, `Perpendicular`, `Intersection`) against entities and optional `BimProject`, falling back to grid snap.
    pub fn snap_point_with_osnap(
        &self,
        raw_mm: [f64; 2],
        anchor_mm: Option<[f64; 2]>,
        bim_project: Option<&BimProject>,
        tol_mm: f64,
    ) -> ([f64; 2], OsnapKind) {
        if self.osnap_enabled && tol_mm > 1.0 {
            let mut endpoints: Vec<[f64; 2]> = Vec::new();
            let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();

            for ent in &self.entities {
                match &ent.kind {
                    CanvasShapeKind::Line { start_mm, end_mm }
                    | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                    | CanvasShapeKind::MatchLine { start_mm, end_mm }
                    | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                    | CanvasShapeKind::StairRun { start_mm, end_mm }
                    | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                    | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                    | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                    | CanvasShapeKind::Dimension { start_mm, end_mm } => {
                        endpoints.push(*start_mm);
                        endpoints.push(*end_mm);
                        segments.push((*start_mm, *end_mm));
                    }
                    CanvasShapeKind::Rectangle { min_mm, max_mm }
                    | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                    | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                    | CanvasShapeKind::Wipeout { min_mm, max_mm }
                    | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                        let c0 = *min_mm;
                        let c1 = [max_mm[0], min_mm[1]];
                        let c2 = *max_mm;
                        let c3 = [min_mm[0], max_mm[1]];
                        endpoints.extend([c0, c1, c2, c3]);
                        segments.extend([(c0, c1), (c1, c2), (c2, c3), (c3, c0)]);
                    }
                    CanvasShapeKind::Circle {
                        center_mm,
                        radius_mm,
                    }
                    | CanvasShapeKind::Donut {
                        center_mm,
                        outer_r_mm: radius_mm,
                        ..
                    } => {
                        endpoints.push(*center_mm);
                        endpoints.push([center_mm[0] + radius_mm, center_mm[1]]);
                        endpoints.push([center_mm[0] - radius_mm, center_mm[1]]);
                        endpoints.push([center_mm[0], center_mm[1] + radius_mm]);
                        endpoints.push([center_mm[0], center_mm[1] - radius_mm]);
                    }
                    CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                        let pts = regular_polygon_points(*center_mm, *radius_mm, *sides);
                        for i in 0..pts.len() {
                            endpoints.push(pts[i]);
                            segments.push((pts[i], pts[(i + 1) % pts.len()]));
                        }
                    }
                    CanvasShapeKind::Ellipse { center_mm, rx_mm, ry_mm } => {
                        endpoints.push(*center_mm);
                        endpoints.push([center_mm[0] + rx_mm, center_mm[1]]);
                        endpoints.push([center_mm[0] - rx_mm, center_mm[1]]);
                        endpoints.push([center_mm[0], center_mm[1] + ry_mm]);
                        endpoints.push([center_mm[0], center_mm[1] - ry_mm]);
                    }
                    CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                        endpoints.push(*start_mm);
                        endpoints.push(*mid_mm);
                        endpoints.push(*end_mm);
                        let pts = circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 12);
                        for w in pts.windows(2) {
                            segments.push((w[0], w[1]));
                        }
                    }
                    CanvasShapeKind::Freehand { points_mm } => {
                        if let (Some(&first), Some(&last)) = (points_mm.first(), points_mm.last()) {
                            endpoints.push(first);
                            endpoints.push(last);
                        }
                    }
                    CanvasShapeKind::Polyline { points_mm, closed } => {
                        endpoints.extend(points_mm.iter().copied());
                        for w in points_mm.windows(2) {
                            segments.push((w[0], w[1]));
                        }
                        if *closed && points_mm.len() >= 3 {
                            segments.push((points_mm[points_mm.len() - 1], points_mm[0]));
                        }
                    }
                    CanvasShapeKind::Spline { control_pts_mm } => {
                        endpoints.extend(control_pts_mm.iter().copied());
                        let pts = catmull_rom_spline_points(control_pts_mm, 6);
                        for w in pts.windows(2) {
                            segments.push((w[0], w[1]));
                        }
                    }
                    CanvasShapeKind::Callout { pos_mm, .. }
                    | CanvasShapeKind::SpotElevation { pos_mm, .. }
                    | CanvasShapeKind::ElevationMark { pos_mm, .. }
                    | CanvasShapeKind::NorthArrow { pos_mm, .. }
                    | CanvasShapeKind::RoomTag { pos_mm, .. }
                    | CanvasShapeKind::NodePoint { pos_mm }
                    | CanvasShapeKind::MText { pos_mm, .. } => {
                        endpoints.push(*pos_mm);
                    }
                    CanvasShapeKind::CenterLine { start_mm, end_mm }
                    | CanvasShapeKind::BreakLine { start_mm, end_mm }
                    | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                    | CanvasShapeKind::RadialDim { center_mm: start_mm, edge_mm: end_mm }
                    | CanvasShapeKind::LeaderNote { tip_mm: start_mm, tail_mm: end_mm, .. } => {
                        endpoints.push(*start_mm);
                        endpoints.push(*end_mm);
                        segments.push((*start_mm, *end_mm));
                    }
                    CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                        endpoints.extend([*vertex_mm, *arm1_mm, *arm2_mm]);
                        segments.extend([(*vertex_mm, *arm1_mm), (*vertex_mm, *arm2_mm)]);
                    }
                }
            }

            if let Some(bim) = bim_project {
                for w in &bim.walls {
                    let s = [w.start.0, w.start.1];
                    let e = [w.end.0, w.end.1];
                    endpoints.push(s);
                    endpoints.push(e);
                    segments.push((s, e));
                }
                for r in &bim.runs {
                    let s = [r.start.0, r.start.1];
                    let e = [r.end.0, r.end.1];
                    endpoints.push(s);
                    endpoints.push(e);
                    segments.push((s, e));
                }
                for g in &bim.grids {
                    segments.push(([g.start.0, g.start.1], [g.end.0, g.end.1]));
                }
                for c in &bim.columns {
                    endpoints.push([c.pos.0, c.pos.1]);
                }
            }

            let mut best: Option<([f64; 2], OsnapKind, f64)> = None;
            let consider = |best: &mut Option<([f64; 2], OsnapKind, f64)>,
                            pt: [f64; 2],
                            kind: OsnapKind,
                            score_bias: f64| {
                let d = (pt[0] - raw_mm[0]).hypot(pt[1] - raw_mm[1]);
                if d <= tol_mm {
                    let ranked = d * score_bias;
                    if best.is_none_or(|(_, _, bd)| ranked < bd) {
                        *best = Some((pt, kind, ranked));
                    }
                }
            };

            // 1. Endpoint snaps (highest priority right on vertex)
            for &ep in &endpoints {
                consider(&mut best, ep, OsnapKind::Endpoint, 0.90);
            }

            // 2. Segment intersection snaps (cap pairwise checks for responsiveness)
            let seg_cap = segments.len().min(64);
            for i in 0..seg_cap {
                for j in (i + 1)..seg_cap {
                    if let Some(ix) = segment_intersection_2d(segments[i].0, segments[i].1, segments[j].0, segments[j].1) {
                        consider(&mut best, ix, OsnapKind::Intersection, 0.88);
                    }
                }
            }

            // 3. Midpoint & true Perpendicular (from active anchor) snaps
            for &(a, b) in &segments {
                let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
                consider(&mut best, mid, OsnapKind::Midpoint, 0.98);

                if let Some(perp_ref) = anchor_mm {
                    let vx = b[0] - a[0];
                    let vy = b[1] - a[1];
                    let len_sq = vx * vx + vy * vy;
                    if len_sq > 1e-6 {
                        let t = ((perp_ref[0] - a[0]) * vx + (perp_ref[1] - a[1]) * vy) / len_sq;
                        if (0.02..=0.98).contains(&t) {
                            let foot = [a[0] + t * vx, a[1] + t * vy];
                            consider(&mut best, foot, OsnapKind::Perpendicular, 1.04);
                        }
                    }
                }
            }

            if let Some((pt, kind, _)) = best {
                return (pt, kind);
            }
        }

        if !self.snap_to_grid || self.grid_spacing_mm <= 1.0 {
            return (raw_mm, OsnapKind::None);
        }
        let step = self.grid_spacing_mm;
        (
            [
                (raw_mm[0] / step).round() * step,
                (raw_mm[1] / step).round() * step,
            ],
            OsnapKind::Grid,
        )
    }

    /// Revit Split Element (`SL`): splits selected/latest Line, Polyline, or Arc cleanly at midpoint.
    pub fn split_selected_or_last(&mut self) -> bool {
        let indices = self.unlocked_target_entity_indices();
        let Some(&idx) = indices.last() else {
            return false;
        };
        let ent = self.entities[idx].clone();
        let new_pair = match &ent.kind {
            CanvasShapeKind::Line { start_mm, end_mm } => {
                let mid = [0.5 * (start_mm[0] + end_mm[0]), 0.5 * (start_mm[1] + end_mm[1])];
                Some((
                    CanvasShapeKind::Line { start_mm: *start_mm, end_mm: mid },
                    CanvasShapeKind::Line { start_mm: mid, end_mm: *end_mm },
                ))
            }
            CanvasShapeKind::Polyline { points_mm, closed } if points_mm.len() >= 3 && !closed => {
                let mid_i = points_mm.len() / 2;
                let left = points_mm[..=mid_i].to_vec();
                let right = points_mm[mid_i..].to_vec();
                Some((
                    CanvasShapeKind::Polyline { points_mm: left, closed: false },
                    CanvasShapeKind::Polyline { points_mm: right, closed: false },
                ))
            }
            CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                let pts = circumcircle_arc_points(*start_mm, *mid_mm, *end_mm, 8);
                if pts.len() >= 5 {
                    Some((
                        CanvasShapeKind::Arc { start_mm: pts[0], mid_mm: pts[2], end_mm: pts[4] },
                        CanvasShapeKind::Arc { start_mm: pts[4], mid_mm: pts[6], end_mm: pts[pts.len() - 1] },
                    ))
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some((k1, k2)) = new_pair else {
            return false;
        };
        self.push_undo();
        self.entities[idx].kind = k1;
        let id2 = self.next_entity_id;
        self.next_entity_id += 1;
        let mut ent2 = ent;
        ent2.id = id2;
        ent2.kind = k2;
        self.entities.push(ent2);
        self.selected_entity_ids = vec![self.entities[idx].id, id2];
        self.selected_entity_id = Some(id2);
        true
    }

    /// Revit Trim/Extend to Corner (`TR`): computes infinite 2D intersection of the 2 selected
    /// (or last 2) Line entities and trims/extends the closest endpoint of each line to meet cleanly.
    pub fn trim_extend_selected_lines(&mut self) -> bool {
        let mut line_idxs: Vec<usize> = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.selected_entity_ids.contains(&e.id)
                    && matches!(e.kind, CanvasShapeKind::Line { .. })
                    && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
            })
            .map(|(i, _)| i)
            .collect();
        if line_idxs.len() < 2 {
            line_idxs = self
                .entities
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    matches!(e.kind, CanvasShapeKind::Line { .. })
                        && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                })
                .map(|(i, _)| i)
                .collect();
        }
        if line_idxs.len() < 2 {
            return false;
        }
        let i0 = line_idxs[line_idxs.len() - 2];
        let i1 = line_idxs[line_idxs.len() - 1];
        let (CanvasShapeKind::Line { start_mm: a0, end_mm: a1 }, CanvasShapeKind::Line { start_mm: b0, end_mm: b1 }) =
            (&self.entities[i0].kind, &self.entities[i1].kind)
        else {
            return false;
        };
        let Some(ix) = line_intersection_infinite_2d(*a0, *a1, *b0, *b1) else {
            return false;
        };
        let dist2 = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
        self.push_undo();
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i0].kind {
            if dist2(*start_mm, ix) < dist2(*end_mm, ix) {
                *start_mm = ix;
            } else {
                *end_mm = ix;
            }
        }
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i1].kind {
            if dist2(*start_mm, ix) < dist2(*end_mm, ix) {
                *start_mm = ix;
            } else {
                *end_mm = ix;
            }
        }
        self.selected_entity_ids = vec![self.entities[i0].id, self.entities[i1].id];
        self.selected_entity_id = Some(self.entities[i1].id);
        true
    }

    /// Revit Match Type Properties (`MA`): copies stroke width, RGB color, and CAD layer from the
    /// first selected entity to all other selected entities with full Undo support.
    pub fn match_type_properties(&mut self) -> usize {
        if self.selected_entity_ids.len() < 2 {
            return 0;
        }
        let src_id = self.selected_entity_ids[0];
        let Some(src) = self.entities.iter().find(|e| e.id == src_id).cloned() else {
            return 0;
        };
        let target_ids: Vec<usize> = self.selected_entity_ids[1..].to_vec();
        self.push_undo();
        let mut updated = 0usize;
        for ent in &mut self.entities {
            if target_ids.contains(&ent.id)
                && !self.visibility_graphics.is_cad_layer_locked(&ent.layer_id)
            {
                ent.color_rgb = src.color_rgb;
                ent.stroke_width = src.stroke_width;
                ent.layer_id = src.layer_id.clone();
                updated += 1;
            }
        }
        updated
    }

    /// Revit Align (`AL`): aligns all selected unlocked entities' left X edge to the 1st selected entity.
    pub fn align_selected_entities(&mut self) -> usize {
        self.align_selected_mode(AlignMode::Left)
    }

    /// 6-mode Revit alignment (`Left`, `Right`, `CenterX`, `Top`, `Bottom`, `CenterY`).
    pub fn align_selected_mode(&mut self, mode: AlignMode) -> usize {
        if self.selected_entity_ids.len() < 2 {
            return 0;
        }
        let ref_id = self.selected_entity_ids[0];
        let Some(ref_ent) = self.entities.iter().find(|e| e.id == ref_id) else {
            return 0;
        };
        let (rmin, rmax) = Self::entity_aabb(&ref_ent.kind);
        let move_ids: Vec<usize> = self.selected_entity_ids[1..].to_vec();
        self.push_undo();
        let mut moved = 0usize;
        for ent in &mut self.entities {
            if move_ids.contains(&ent.id)
                && !self.visibility_graphics.is_cad_layer_locked(&ent.layer_id)
                && !self.pinned_entity_ids.contains(&ent.id)
            {
                let (cmin, cmax) = Self::entity_aabb(&ent.kind);
                let (dx, dy) = match mode {
                    AlignMode::Left => (rmin[0] - cmin[0], 0.0),
                    AlignMode::Right => (rmax[0] - cmax[0], 0.0),
                    AlignMode::CenterX => (0.5 * (rmin[0] + rmax[0]) - 0.5 * (cmin[0] + cmax[0]), 0.0),
                    AlignMode::Bottom => (0.0, rmin[1] - cmin[1]),
                    AlignMode::Top => (0.0, rmax[1] - cmax[1]),
                    AlignMode::CenterY => (0.0, 0.5 * (rmin[1] + rmax[1]) - 0.5 * (cmin[1] + cmax[1])),
                };
                if dx.hypot(dy) > 1e-4 {
                    Self::translate_kind(&mut ent.kind, dx, dy);
                    moved += 1;
                }
            }
        }
        moved
    }

    /// Revit Distribute Evenly (Vertical Y): spaces 3+ selected unlocked entities uniformly along Y.
    pub fn distribute_selected_vertically(&mut self) -> usize {
        let mut items: Vec<(usize, f64)> = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.selected_entity_ids.contains(&e.id)
                    && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                    && !self.pinned_entity_ids.contains(&e.id)
            })
            .map(|(i, e)| {
                let (mn, mx) = Self::entity_aabb(&e.kind);
                (i, 0.5 * (mn[1] + mx[1]))
            })
            .collect();
        if items.len() < 3 {
            return 0;
        }
        items.sort_by(|a, b| a.1.total_cmp(&b.1));
        let min_y = items.first().unwrap().1;
        let max_y = items.last().unwrap().1;
        let step = (max_y - min_y) / (items.len() - 1) as f64;
        self.push_undo();
        let mut moved = 0usize;
        for (pos, &(idx, cur_y)) in items.iter().enumerate() {
            let target_y = min_y + step * pos as f64;
            let dy = target_y - cur_y;
            if dy.abs() > 1e-4 {
                Self::translate_kind(&mut self.entities[idx].kind, 0.0, dy);
                moved += 1;
            }
        }
        moved
    }

    /// Creates a mirrored duplicate of selected/latest entities across horizontal axis `y = mirror_y_mm`.
    pub fn mirror_selected_across_y(&mut self, mirror_y_mm: f64) -> bool {
        let indices = self.target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let my = |y: f64| 2.0 * mirror_y_mm - y;
        let mut new_ids = Vec::with_capacity(indices.len());
        for idx in indices {
            let mut cloned = self.entities[idx].clone();
            match &mut cloned.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::CenterLine { start_mm, end_mm }
                | CanvasShapeKind::BreakLine { start_mm, end_mm }
                | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                | CanvasShapeKind::MatchLine { start_mm, end_mm }
                | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                | CanvasShapeKind::StairRun { start_mm, end_mm }
                | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                | CanvasShapeKind::Dimension { start_mm, end_mm }
                | CanvasShapeKind::RadialDim { center_mm: start_mm, edge_mm: end_mm }
                | CanvasShapeKind::LeaderNote { tip_mm: start_mm, tail_mm: end_mm, .. } => {
                    start_mm[1] = my(start_mm[1]);
                    end_mm[1] = my(end_mm[1]);
                }
                CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                    vertex_mm[1] = my(vertex_mm[1]);
                    arm1_mm[1] = my(arm1_mm[1]);
                    arm2_mm[1] = my(arm2_mm[1]);
                }
                CanvasShapeKind::Rectangle { min_mm, max_mm }
                | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                | CanvasShapeKind::Wipeout { min_mm, max_mm }
                | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                    let ny0 = my(max_mm[1]);
                    let ny1 = my(min_mm[1]);
                    min_mm[1] = ny0.min(ny1);
                    max_mm[1] = ny0.max(ny1);
                }
                CanvasShapeKind::Circle { center_mm, .. }
                | CanvasShapeKind::Polygon { center_mm, .. }
                | CanvasShapeKind::Ellipse { center_mm, .. }
                | CanvasShapeKind::Donut { center_mm, .. } => {
                    center_mm[1] = my(center_mm[1]);
                }
                CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                    start_mm[1] = my(start_mm[1]);
                    mid_mm[1] = my(mid_mm[1]);
                    end_mm[1] = my(end_mm[1]);
                }
                CanvasShapeKind::Freehand { points_mm }
                | CanvasShapeKind::Polyline { points_mm, .. } => {
                    for p in points_mm { p[1] = my(p[1]); }
                }
                CanvasShapeKind::Spline { control_pts_mm } => {
                    for p in control_pts_mm { p[1] = my(p[1]); }
                }
                CanvasShapeKind::Callout { pos_mm, .. }
                | CanvasShapeKind::SpotElevation { pos_mm, .. }
                | CanvasShapeKind::ElevationMark { pos_mm, .. }
                | CanvasShapeKind::NorthArrow { pos_mm, .. }
                | CanvasShapeKind::RoomTag { pos_mm, .. }
                | CanvasShapeKind::NodePoint { pos_mm }
                | CanvasShapeKind::MText { pos_mm, .. } => {
                    pos_mm[1] = my(pos_mm[1]);
                }
            }
            let new_id = self.next_entity_id;
            self.next_entity_id += 1;
            cloned.id = new_id;
            self.entities.push(cloned);
            new_ids.push(new_id);
        }
        self.selected_entity_ids = new_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        true
    }

    /// Revit Scale (`RE`): uniformly scales selected/last unlocked entities around their AABB center.
    pub fn scale_selected_or_last(&mut self, factor: f64) -> bool {
        let k = factor.clamp(0.1, 10.0);
        let indices = self.unlocked_target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        let scale_pt = |p: &mut [f64; 2], c: [f64; 2]| {
            p[0] = c[0] + (p[0] - c[0]) * k;
            p[1] = c[1] + (p[1] - c[1]) * k;
        };
        for idx in indices {
            if let Some(ent) = self.entities.get_mut(idx) {
                let (mn, mx) = Self::entity_aabb(&ent.kind);
                let c = [0.5 * (mn[0] + mx[0]), 0.5 * (mn[1] + mx[1])];
                match &mut ent.kind {
                    CanvasShapeKind::Line { start_mm, end_mm }
                    | CanvasShapeKind::CenterLine { start_mm, end_mm }
                    | CanvasShapeKind::BreakLine { start_mm, end_mm }
                    | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                    | CanvasShapeKind::MatchLine { start_mm, end_mm }
                    | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                    | CanvasShapeKind::StairRun { start_mm, end_mm }
                    | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                    | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                    | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                    | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                    | CanvasShapeKind::Dimension { start_mm, end_mm }
                    | CanvasShapeKind::RadialDim { center_mm: start_mm, edge_mm: end_mm }
                    | CanvasShapeKind::LeaderNote { tip_mm: start_mm, tail_mm: end_mm, .. } => {
                        scale_pt(start_mm, c);
                        scale_pt(end_mm, c);
                    }
                    CanvasShapeKind::Rectangle { min_mm, max_mm }
                    | CanvasShapeKind::HatchRegion { min_mm, max_mm, .. }
                    | CanvasShapeKind::DetailCallout { min_mm, max_mm, .. }
                    | CanvasShapeKind::Wipeout { min_mm, max_mm }
                    | CanvasShapeKind::RevisionCloud { min_mm, max_mm, .. } => {
                        scale_pt(min_mm, c);
                        scale_pt(max_mm, c);
                    }
                    CanvasShapeKind::Circle { radius_mm, .. }
                    | CanvasShapeKind::Polygon { radius_mm, .. } => {
                        *radius_mm = (*radius_mm * k).max(50.0);
                    }
                    CanvasShapeKind::Donut { inner_r_mm, outer_r_mm, .. } => {
                        *inner_r_mm = (*inner_r_mm * k).max(25.0);
                        *outer_r_mm = (*outer_r_mm * k).max(*inner_r_mm + 25.0);
                    }
                    CanvasShapeKind::Ellipse { rx_mm, ry_mm, .. } => {
                        *rx_mm = (*rx_mm * k).max(50.0);
                        *ry_mm = (*ry_mm * k).max(50.0);
                    }
                    CanvasShapeKind::Arc { start_mm, mid_mm, end_mm } => {
                        scale_pt(start_mm, c);
                        scale_pt(mid_mm, c);
                        scale_pt(end_mm, c);
                    }
                    CanvasShapeKind::AngularDim { vertex_mm, arm1_mm, arm2_mm } => {
                        scale_pt(vertex_mm, c);
                        scale_pt(arm1_mm, c);
                        scale_pt(arm2_mm, c);
                    }
                    CanvasShapeKind::Freehand { points_mm }
                    | CanvasShapeKind::Polyline { points_mm, .. } => {
                        for p in points_mm {
                            scale_pt(p, c);
                        }
                    }
                    CanvasShapeKind::Spline { control_pts_mm } => {
                        for p in control_pts_mm {
                            scale_pt(p, c);
                        }
                    }
                    CanvasShapeKind::Callout { .. }
                    | CanvasShapeKind::SpotElevation { .. }
                    | CanvasShapeKind::ElevationMark { .. }
                    | CanvasShapeKind::NorthArrow { .. }
                    | CanvasShapeKind::RoomTag { .. }
                    | CanvasShapeKind::NodePoint { .. }
                    | CanvasShapeKind::MText { .. } => {}
                }
            }
        }
        true
    }

    /// Revit Chamfer Corner: trims 2 non-parallel Lines back by `dist_mm` from their intersection
    /// and inserts a connecting chamfer bevel Line segment.
    pub fn chamfer_selected_lines(&mut self, dist_mm: f64) -> bool {
        let mut line_idxs: Vec<usize> = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.selected_entity_ids.contains(&e.id)
                    && matches!(e.kind, CanvasShapeKind::Line { .. })
                    && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                    && !self.pinned_entity_ids.contains(&e.id)
            })
            .map(|(i, _)| i)
            .collect();
        if line_idxs.len() < 2 {
            line_idxs = self
                .entities
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    matches!(e.kind, CanvasShapeKind::Line { .. })
                        && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                        && !self.pinned_entity_ids.contains(&e.id)
                })
                .map(|(i, _)| i)
                .collect();
        }
        if line_idxs.len() < 2 {
            return false;
        }
        let i0 = line_idxs[line_idxs.len() - 2];
        let i1 = line_idxs[line_idxs.len() - 1];
        let (CanvasShapeKind::Line { start_mm: a0, end_mm: a1 }, CanvasShapeKind::Line { start_mm: b0, end_mm: b1 }) =
            (&self.entities[i0].kind, &self.entities[i1].kind)
        else {
            return false;
        };
        let Some(ix) = line_intersection_infinite_2d(*a0, *a1, *b0, *b1) else {
            return false;
        };
        let dist2 = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
        let (a_far, a_near_start) = if dist2(*a0, ix) > dist2(*a1, ix) { (*a0, false) } else { (*a1, true) };
        let (b_far, b_near_start) = if dist2(*b0, ix) > dist2(*b1, ix) { (*b0, false) } else { (*b1, true) };
        let la = (a_far[0] - ix[0]).hypot(a_far[1] - ix[1]).max(1.0);
        let lb = (b_far[0] - ix[0]).hypot(b_far[1] - ix[1]).max(1.0);
        let d = dist_mm.max(50.0).min(0.45 * la.min(lb));
        let p_a = [ix[0] + (a_far[0] - ix[0]) / la * d, ix[1] + (a_far[1] - ix[1]) / la * d];
        let p_b = [ix[0] + (b_far[0] - ix[0]) / lb * d, ix[1] + (b_far[1] - ix[1]) / lb * d];
        self.push_undo();
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i0].kind {
            if a_near_start { *start_mm = p_a; } else { *end_mm = p_a; }
        }
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i1].kind {
            if b_near_start { *start_mm = p_b; } else { *end_mm = p_b; }
        }
        let template = self.entities[i0].clone();
        let cid = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(CanvasEntity {
            id: cid,
            pillar_badge: template.pillar_badge,
            pillar_name: template.pillar_name,
            kind: CanvasShapeKind::Line { start_mm: p_a, end_mm: p_b },
            color_rgb: template.color_rgb,
            stroke_width: template.stroke_width,
            layer_id: template.layer_id,
        });
        self.selected_entity_ids = vec![self.entities[i0].id, cid, self.entities[i1].id];
        self.selected_entity_id = Some(cid);
        true
    }

    /// Revit Fillet Arc Corner: rounds the intersection corner of 2 non-parallel Lines with a 3-point Arc.
    pub fn fillet_selected_lines(&mut self, radius_mm: f64) -> bool {
        let mut line_idxs: Vec<usize> = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.selected_entity_ids.contains(&e.id)
                    && matches!(e.kind, CanvasShapeKind::Line { .. })
                    && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                    && !self.pinned_entity_ids.contains(&e.id)
            })
            .map(|(i, _)| i)
            .collect();
        if line_idxs.len() < 2 {
            line_idxs = self
                .entities
                .iter()
                .enumerate()
                .filter(|(_, e)| {
                    matches!(e.kind, CanvasShapeKind::Line { .. })
                        && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                        && !self.pinned_entity_ids.contains(&e.id)
                })
                .map(|(i, _)| i)
                .collect();
        }
        if line_idxs.len() < 2 {
            return false;
        }
        let i0 = line_idxs[line_idxs.len() - 2];
        let i1 = line_idxs[line_idxs.len() - 1];
        let (CanvasShapeKind::Line { start_mm: a0, end_mm: a1 }, CanvasShapeKind::Line { start_mm: b0, end_mm: b1 }) =
            (&self.entities[i0].kind, &self.entities[i1].kind)
        else {
            return false;
        };
        let Some(ix) = line_intersection_infinite_2d(*a0, *a1, *b0, *b1) else {
            return false;
        };
        let dist2 = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
        let (a_far, a_near_start) = if dist2(*a0, ix) > dist2(*a1, ix) { (*a0, false) } else { (*a1, true) };
        let (b_far, b_near_start) = if dist2(*b0, ix) > dist2(*b1, ix) { (*b0, false) } else { (*b1, true) };
        let la = (a_far[0] - ix[0]).hypot(a_far[1] - ix[1]).max(1.0);
        let lb = (b_far[0] - ix[0]).hypot(b_far[1] - ix[1]).max(1.0);
        let ua = [(a_far[0] - ix[0]) / la, (a_far[1] - ix[1]) / la];
        let ub = [(b_far[0] - ix[0]) / lb, (b_far[1] - ix[1]) / lb];
        let dot = (ua[0] * ub[0] + ua[1] * ub[1]).clamp(-0.98, 0.98);
        let half_ang = (dot.acos() * 0.5).clamp(0.08, 1.48);
        let max_t = 0.45 * la.min(lb);
        let r_eff = radius_mm.max(50.0).min(max_t * half_ang.tan());
        let t_dist = (r_eff / half_ang.tan()).min(max_t);
        let p_a = [ix[0] + ua[0] * t_dist, ix[1] + ua[1] * t_dist];
        let p_b = [ix[0] + ub[0] * t_dist, ix[1] + ub[1] * t_dist];
        let bis = [ua[0] + ub[0], ua[1] + ub[1]];
        let bis_l = bis[0].hypot(bis[1]).max(1e-6);
        let oc = r_eff / half_ang.sin();
        let center = [ix[0] + (bis[0] / bis_l) * oc, ix[1] + (bis[1] / bis_l) * oc];
        let mid_arc = [
            center[0] - (bis[0] / bis_l) * r_eff,
            center[1] - (bis[1] / bis_l) * r_eff,
        ];
        self.push_undo();
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i0].kind {
            if a_near_start { *start_mm = p_a; } else { *end_mm = p_a; }
        }
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[i1].kind {
            if b_near_start { *start_mm = p_b; } else { *end_mm = p_b; }
        }
        let template = self.entities[i0].clone();
        let aid = self.next_entity_id;
        self.next_entity_id += 1;
        self.entities.push(CanvasEntity {
            id: aid,
            pillar_badge: template.pillar_badge,
            pillar_name: template.pillar_name,
            kind: CanvasShapeKind::Arc { start_mm: p_a, mid_mm: mid_arc, end_mm: p_b },
            color_rgb: template.color_rgb,
            stroke_width: template.stroke_width,
            layer_id: template.layer_id,
        });
        self.selected_entity_ids = vec![self.entities[i0].id, aid, self.entities[i1].id];
        self.selected_entity_id = Some(aid);
        true
    }

    /// Revit Join / Close Chain: merges 2 selected Lines into a Polyline, or toggles `closed` on a Polyline.
    pub fn join_selected_lines_to_polyline(&mut self) -> bool {
        let indices = self.unlocked_target_entity_indices();
        if indices.len() == 1 {
            let idx = indices[0];
            if let CanvasShapeKind::Polyline { closed, points_mm } = &mut self.entities[idx].kind {
                if points_mm.len() >= 3 {
                    self.push_undo();
                    if let CanvasShapeKind::Polyline { closed, .. } = &mut self.entities[idx].kind {
                        *closed = !*closed;
                    }
                    return true;
                }
                let _ = closed;
            }
            return false;
        }
        if indices.len() < 2 {
            return false;
        }
        let i0 = indices[0];
        let i1 = indices[1];
        let (CanvasShapeKind::Line { start_mm: a0, end_mm: a1 }, CanvasShapeKind::Line { start_mm: b0, end_mm: b1 }) =
            (&self.entities[i0].kind, &self.entities[i1].kind)
        else {
            return false;
        };
        let pts = vec![*a0, *a1, *b0, *b1];
        self.push_undo();
        let kept_id = self.entities[i0].id;
        self.entities[i0].kind = CanvasShapeKind::Polyline { points_mm: pts, closed: false };
        let rm_id = self.entities[i1].id;
        self.entities.retain(|e| e.id != rm_id);
        self.selected_entity_ids = vec![kept_id];
        self.selected_entity_id = Some(kept_id);
        true
    }

    /// Revit Explode (`X`): breaks selected/last Rectangle, Polygon, or Polyline into individual Line segments.
    pub fn explode_selected_or_last(&mut self) -> usize {
        let indices = self.unlocked_target_entity_indices();
        let Some(&idx) = indices.last() else {
            return 0;
        };
        let ent = self.entities[idx].clone();
        let segs: Vec<([f64; 2], [f64; 2])> = match &ent.kind {
            CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                let c0 = *min_mm;
                let c1 = [max_mm[0], min_mm[1]];
                let c2 = *max_mm;
                let c3 = [min_mm[0], max_mm[1]];
                vec![(c0, c1), (c1, c2), (c2, c3), (c3, c0)]
            }
            CanvasShapeKind::Polygon { center_mm, radius_mm, sides } => {
                let pts = regular_polygon_points(*center_mm, *radius_mm, *sides);
                (0..pts.len()).map(|i| (pts[i], pts[(i + 1) % pts.len()])).collect()
            }
            CanvasShapeKind::Polyline { points_mm, closed } if points_mm.len() >= 2 => {
                let mut v: Vec<([f64; 2], [f64; 2])> = points_mm.windows(2).map(|w| (w[0], w[1])).collect();
                if *closed && points_mm.len() >= 3 {
                    v.push((points_mm[points_mm.len() - 1], points_mm[0]));
                }
                v
            }
            _ => Vec::new(),
        };
        if segs.is_empty() {
            return 0;
        }
        self.push_undo();
        self.entities.remove(idx);
        let mut new_ids = Vec::with_capacity(segs.len());
        for (s, e) in segs {
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            new_ids.push(id);
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: ent.pillar_badge.clone(),
                pillar_name: ent.pillar_name.clone(),
                kind: CanvasShapeKind::Line { start_mm: s, end_mm: e },
                color_rgb: ent.color_rgb,
                stroke_width: ent.stroke_width,
                layer_id: ent.layer_id.clone(),
            });
        }
        self.selected_entity_ids = new_ids.clone();
        self.selected_entity_id = new_ids.first().copied();
        new_ids.len()
    }

    /// Revit Pin / Unpin (`PN` / `UP`): toggles pin lock on selected/last entities. Returns `(pinned, unpinned)`.
    pub fn toggle_pin_selected(&mut self) -> (usize, usize) {
        let targets = self.target_entity_indices();
        if targets.is_empty() {
            return (0, 0);
        }
        let mut pinned = 0usize;
        let mut unpinned = 0usize;
        for idx in targets {
            if let Some(ent) = self.entities.get(idx) {
                if let Some(pos) = self.pinned_entity_ids.iter().position(|&id| id == ent.id) {
                    self.pinned_entity_ids.remove(pos);
                    unpinned += 1;
                } else {
                    self.pinned_entity_ids.push(ent.id);
                    pinned += 1;
                }
            }
        }
        (pinned, unpinned)
    }

    /// Revit Draw Order: moves selected entities to the front (drawn last / on top).
    pub fn bring_selected_to_front(&mut self) -> bool {
        if self.selected_entity_ids.is_empty() {
            return false;
        }
        let ids = self.selected_entity_ids.clone();
        let mut rest = Vec::with_capacity(self.entities.len());
        let mut front = Vec::new();
        for e in self.entities.drain(..) {
            if ids.contains(&e.id) {
                front.push(e);
            } else {
                rest.push(e);
            }
        }
        if front.is_empty() {
            self.entities = rest;
            return false;
        }
        rest.extend(front);
        self.entities = rest;
        true
    }

    /// Revit Draw Order: moves selected entities to the back (drawn first / underneath).
    pub fn send_selected_to_back(&mut self) -> bool {
        if self.selected_entity_ids.is_empty() {
            return false;
        }
        let ids = self.selected_entity_ids.clone();
        let mut back = Vec::new();
        let mut rest = Vec::with_capacity(self.entities.len());
        for e in self.entities.drain(..) {
            if ids.contains(&e.id) {
                back.push(e);
            } else {
                rest.push(e);
            }
        }
        if back.is_empty() {
            self.entities = rest;
            return false;
        }
        back.extend(rest);
        self.entities = back;
        true
    }

    /// Revit Pick Lines (`PL`): projects existing BIM Wall, Beam/Run, and Grid centerlines
    /// onto the active 2D drafting layer as editable vector `Line` / `Arc` / `CenterLine` entities.
    pub fn pick_bim_edges_to_sketch(&mut self, bim_project: &BimProject) -> usize {
        if self.visibility_graphics.is_active_cad_layer_locked() {
            return 0;
        }
        let col = self.visibility_graphics.active_cad_layer_color_rgb();
        let layer_id = self.visibility_graphics.active_cad_layer_id.clone();
        let mut added = 0usize;
        self.push_undo();
        for w in &bim_project.walls {
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind: match w.alignment {
                    Some(crate::core::bim_topology::AlignmentCurve::Arc3Pt { start, mid, end }) => {
                        CanvasShapeKind::Arc {
                            start_mm: [start.0, start.1],
                            mid_mm: [mid.0, mid.1],
                            end_mm: [end.0, end.1],
                        }
                    }
                    _ => CanvasShapeKind::Line {
                        start_mm: [w.start.0, w.start.1],
                        end_mm: [w.end.0, w.end.1],
                    },
                },
                color_rgb: col,
                stroke_width: 1.8,
                layer_id: layer_id.clone(),
            });
            added += 1;
        }
        for r in &bim_project.runs {
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind: CanvasShapeKind::Line {
                    start_mm: [r.start.0, r.start.1],
                    end_mm: [r.end.0, r.end.1],
                },
                color_rgb: col,
                stroke_width: 1.4,
                layer_id: layer_id.clone(),
            });
            added += 1;
        }
        for g in &bim_project.grids {
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            self.entities.push(CanvasEntity {
                id,
                pillar_badge: "DRF".to_string(),
                pillar_name: "Drafting".to_string(),
                kind: CanvasShapeKind::CenterLine {
                    start_mm: [g.start.0, g.start.1],
                    end_mm: [g.end.0, g.end.1],
                },
                color_rgb: col,
                stroke_width: 1.0,
                layer_id: layer_id.clone(),
            });
            added += 1;
        }
        added
    }

    /// Revit Radial / Polar Array (`AR`): duplicates the selected/latest entity evenly around a circle.
    pub fn radial_array_selected_or_last(&mut self, count: usize, radius_mm: f64) -> usize {
        let n = count.clamp(2, 36);
        let indices = self.unlocked_target_entity_indices();
        let Some(&src_idx) = indices.last() else {
            return 0;
        };
        let src = self.entities[src_idx].clone();
        let r = radius_mm.max(200.0);
        self.push_undo();
        let mut new_ids = Vec::with_capacity(n);
        for i in 1..n {
            let ang = (i as f64 / n as f64) * std::f64::consts::TAU;
            let dx = r * (ang.cos() - 1.0);
            let dy = r * ang.sin();
            let mut copy = src.clone();
            Self::translate_kind(&mut copy.kind, dx, dy);
            let id = self.next_entity_id;
            self.next_entity_id += 1;
            copy.id = id;
            self.entities.push(copy);
            new_ids.push(id);
        }
        self.selected_entity_ids = new_ids;
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        self.selected_entity_ids.len()
    }

    /// Revit Distribute Evenly: spaces 3+ selected unlocked entities uniformly along the X axis.
    pub fn distribute_selected_horizontally(&mut self) -> usize {
        let mut items: Vec<(usize, f64)> = self
            .entities
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.selected_entity_ids.contains(&e.id)
                    && !self.visibility_graphics.is_cad_layer_locked(&e.layer_id)
                    && !self.pinned_entity_ids.contains(&e.id)
            })
            .map(|(i, e)| {
                let (mn, mx) = Self::entity_aabb(&e.kind);
                (i, 0.5 * (mn[0] + mx[0]))
            })
            .collect();
        if items.len() < 3 {
            return 0;
        }
        items.sort_by(|a, b| a.1.total_cmp(&b.1));
        let min_x = items.first().unwrap().1;
        let max_x = items.last().unwrap().1;
        let step = (max_x - min_x) / (items.len() - 1) as f64;
        self.push_undo();
        let mut moved = 0usize;
        for (pos, &(idx, cur_x)) in items.iter().enumerate() {
            let target_x = min_x + step * pos as f64;
            let dx = target_x - cur_x;
            if dx.abs() > 1e-4 {
                Self::translate_kind(&mut self.entities[idx].kind, dx, 0.0);
                moved += 1;
            }
        }
        moved
    }

    /// Revit Flip (`Space`): swaps start/end orientation of directional annotations & lines in-place.
    pub fn flip_selected_entities(&mut self) -> bool {
        let indices = self.unlocked_target_entity_indices();
        if indices.is_empty() {
            return false;
        }
        self.push_undo();
        for idx in indices {
            if let Some(ent) = self.entities.get_mut(idx) {
                match &mut ent.kind {
                    CanvasShapeKind::Line { start_mm, end_mm }
                    | CanvasShapeKind::CenterLine { start_mm, end_mm }
                    | CanvasShapeKind::BreakLine { start_mm, end_mm }
                    | CanvasShapeKind::SlopeArrow { start_mm, end_mm, .. }
                    | CanvasShapeKind::MatchLine { start_mm, end_mm }
                    | CanvasShapeKind::DoorSwing { hinge_mm: start_mm, latch_mm: end_mm }
                    | CanvasShapeKind::StairRun { start_mm, end_mm }
                    | CanvasShapeKind::InsulationBatt { start_mm, end_mm }
                    | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm }
                    | CanvasShapeKind::Ray { start_mm, through_mm: end_mm }
                    | CanvasShapeKind::SectionMark { start_mm, end_mm, .. }
                    | CanvasShapeKind::Dimension { start_mm, end_mm } => {
                        std::mem::swap(start_mm, end_mm);
                    }
                    CanvasShapeKind::LeaderNote { tip_mm, tail_mm, .. } => {
                        std::mem::swap(tip_mm, tail_mm);
                    }
                    CanvasShapeKind::Arc { start_mm, end_mm, .. } => {
                        std::mem::swap(start_mm, end_mm);
                    }
                    CanvasShapeKind::ElevationMark { dir_deg, .. } => {
                        *dir_deg = (*dir_deg + 180.0).rem_euclid(360.0);
                    }
                    CanvasShapeKind::NorthArrow { rotation_deg, .. } => {
                        *rotation_deg = (*rotation_deg + 180.0).rem_euclid(360.0);
                    }
                    _ => {}
                }
            }
        }
        true
    }

    /// Revit Select All Instances (`SA`): selects every visible entity with the same variant as the selected one.
    pub fn select_similar(&mut self) -> usize {
        let Some(ref_id) = self.selected_entity_id.or_else(|| self.entities.last().map(|e| e.id)) else {
            return 0;
        };
        let Some(ref_ent) = self.entities.iter().find(|e| e.id == ref_id) else {
            return 0;
        };
        let disc = std::mem::discriminant(&ref_ent.kind);
        self.selected_entity_ids = self
            .entities
            .iter()
            .filter(|e| {
                std::mem::discriminant(&e.kind) == disc
                    && self.visibility_graphics.is_cad_layer_visible(&e.layer_id)
            })
            .map(|e| e.id)
            .collect();
        self.selected_entity_id = self.selected_entity_ids.first().copied();
        self.selected_entity_ids.len()
    }

    /// AutoCAD Extend (`EX`): extends the selected/latest Line forward along its ray until
    /// it meets the closest intersecting boundary segment in the drawing.
    pub fn extend_line_to_boundary(&mut self) -> bool {
        let indices = self.unlocked_target_entity_indices();
        let Some(&idx) = indices.last() else {
            return false;
        };
        let CanvasShapeKind::Line { start_mm: a0, end_mm: a1 } = self.entities[idx].kind else {
            return false;
        };
        let dx = a1[0] - a0[0];
        let dy = a1[1] - a0[1];
        let len = dx.hypot(dy);
        if len < 1e-3 {
            return false;
        }
        let ux = dx / len;
        let uy = dy / len;
        let far = [a1[0] + ux * 100_000.0, a1[1] + uy * 100_000.0];
        let mut best: Option<([f64; 2], f64)> = None;
        for (bi, ent) in self.entities.iter().enumerate() {
            if bi == idx {
                continue;
            }
            let b_segs: Vec<([f64; 2], [f64; 2])> = match &ent.kind {
                CanvasShapeKind::Line { start_mm, end_mm }
                | CanvasShapeKind::XLine { base_mm: start_mm, dir_mm: end_mm } => vec![(*start_mm, *end_mm)],
                CanvasShapeKind::Rectangle { min_mm, max_mm } => {
                    let c0 = *min_mm;
                    let c1 = [max_mm[0], min_mm[1]];
                    let c2 = *max_mm;
                    let c3 = [min_mm[0], max_mm[1]];
                    vec![(c0, c1), (c1, c2), (c2, c3), (c3, c0)]
                }
                _ => Vec::new(),
            };
            for (b0, b1) in b_segs {
                if let Some(ix) = line_intersection_infinite_2d(a0, far, b0, b1) {
                    let t_fwd = (ix[0] - a1[0]) * ux + (ix[1] - a1[1]) * uy;
                    if t_fwd > 5.0 && best.is_none_or(|(_, bd)| t_fwd < bd) {
                        best = Some((ix, t_fwd));
                    }
                }
            }
        }
        let Some((target, _)) = best else {
            return false;
        };
        self.push_undo();
        if let CanvasShapeKind::Line { end_mm, .. } = &mut self.entities[idx].kind {
            *end_mm = target;
        }
        true
    }

    /// AutoCAD Lengthen (`LEN`): adjusts the length of selected/last Line by `delta_mm` along its axis.
    pub fn lengthen_selected_line(&mut self, delta_mm: f64) -> bool {
        let indices = self.unlocked_target_entity_indices();
        let Some(&idx) = indices.last() else {
            return false;
        };
        let CanvasShapeKind::Line { start_mm, end_mm } = self.entities[idx].kind else {
            return false;
        };
        let dx = end_mm[0] - start_mm[0];
        let dy = end_mm[1] - start_mm[1];
        let len = dx.hypot(dy);
        if len < 1.0 || (len + delta_mm) < 50.0 {
            return false;
        }
        let scale = (len + delta_mm) / len;
        self.push_undo();
        if let CanvasShapeKind::Line { start_mm, end_mm } = &mut self.entities[idx].kind {
            *end_mm = [start_mm[0] + dx * scale, start_mm[1] + dy * scale];
        }
        true
    }

    /// AutoCAD Break with Gap (`BR`): splits a Line leaving a centered gap of `gap_mm`.
    pub fn break_line_gap(&mut self, gap_mm: f64) -> bool {
        let indices = self.unlocked_target_entity_indices();
        let Some(&idx) = indices.last() else {
            return false;
        };
        let ent = self.entities[idx].clone();
        let CanvasShapeKind::Line { start_mm, end_mm } = ent.kind else {
            return false;
        };
        let dx = end_mm[0] - start_mm[0];
        let dy = end_mm[1] - start_mm[1];
        let len = dx.hypot(dy);
        let half = gap_mm.abs().max(50.0) * 0.5;
        if len <= half * 2.4 {
            return false;
        }
        let ux = dx / len;
        let uy = dy / len;
        let mid = [0.5 * (start_mm[0] + end_mm[0]), 0.5 * (start_mm[1] + end_mm[1])];
        let p_left = [mid[0] - ux * half, mid[1] - uy * half];
        let p_right = [mid[0] + ux * half, mid[1] + uy * half];
        self.push_undo();
        self.entities[idx].kind = CanvasShapeKind::Line { start_mm, end_mm: p_left };
        let id2 = self.next_entity_id;
        self.next_entity_id += 1;
        let mut ent2 = ent;
        ent2.id = id2;
        ent2.kind = CanvasShapeKind::Line { start_mm: p_right, end_mm };
        self.entities.push(ent2);
        self.selected_entity_ids = vec![self.entities[idx].id, id2];
        self.selected_entity_id = Some(id2);
        true
    }

    /// AutoCAD Purge (`PU`): removes degenerate zero-length Lines and empty Polylines/Splines.
    pub fn purge_degenerate_entities(&mut self) -> usize {
        let before = self.entities.len();
        self.push_undo();
        self.entities.retain(|e| match &e.kind {
            CanvasShapeKind::Line { start_mm, end_mm } => {
                (end_mm[0] - start_mm[0]).hypot(end_mm[1] - start_mm[1]) >= 1.0
            }
            CanvasShapeKind::Polyline { points_mm, .. } => points_mm.len() >= 2,
            CanvasShapeKind::Spline { control_pts_mm } => control_pts_mm.len() >= 2,
            CanvasShapeKind::Freehand { points_mm } => points_mm.len() >= 2,
            _ => true,
        });
        let removed = before.saturating_sub(self.entities.len());
        if removed == 0 {
            self.undo_stack.pop();
        }
        removed
    }

    /// AutoCAD Area / List Inquiry (`AA` / `LIST`): returns `(total_area_m2, total_len_m, count)` for selection.
    pub fn area_perimeter_inquiry(&self) -> (f64, f64, usize) {
        let ids: Vec<usize> = if self.selected_entity_ids.is_empty() {
            self.entities.iter().map(|e| e.id).collect()
        } else {
            self.selected_entity_ids.clone()
        };
        let mut area = 0.0;
        let mut len = 0.0;
        let mut cnt = 0usize;
        for id in ids {
            if let Some((_, l, a, _, _, _, _)) = self.entity_summary(id) {
                len += l;
                area += a;
                cnt += 1;
            }
        }
        (area, len, cnt)
    }
}

/// Computes the vertices of a regular inscribed polygon (`sides >= 3`) in world millimetres.
pub(crate) fn regular_polygon_points(center: [f64; 2], radius: f64, sides: u8) -> Vec<[f64; 2]> {
    let n = sides.max(3) as usize;
    let r = radius.abs().max(1.0);
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let ang = (i as f64 / n as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        pts.push([center[0] + r * ang.cos(), center[1] + r * ang.sin()]);
    }
    pts
}

/// Computes smooth points along the circular arc passing through `(start, mid, end)`.
/// Falls back cleanly to a straight chord if the 3 points are nearly collinear.
pub(crate) fn circumcircle_arc_points(
    start: [f64; 2],
    mid: [f64; 2],
    end: [f64; 2],
    segs: usize,
) -> Vec<[f64; 2]> {
    let n = segs.max(2);
    let ax = start[0];
    let ay = start[1];
    let bx = mid[0];
    let by = mid[1];
    let cx = end[0];
    let cy = end[1];
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if d.abs() < 1e-4 {
        return vec![start, mid, end];
    }
    let a2 = ax * ax + ay * ay;
    let b2 = bx * bx + by * by;
    let c2 = cx * cx + cy * cy;
    let ux = (a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by)) / d;
    let uy = (a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax)) / d;
    let r = (ax - ux).hypot(ay - uy);
    if !r.is_finite() || r > 1e9 {
        return vec![start, mid, end];
    }
    let a_s = (ay - uy).atan2(ax - ux);
    let a_m = (by - uy).atan2(bx - ux);
    let a_e = (cy - uy).atan2(cx - ux);
    let norm_pos = |a: f64| a.rem_euclid(std::f64::consts::TAU);
    let ccw_me = norm_pos(a_m - a_s);
    let ccw_ee = norm_pos(a_e - a_s);
    let sweep = if ccw_me <= ccw_ee {
        ccw_ee
    } else {
        ccw_ee - std::f64::consts::TAU
    };
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let ang = a_s + sweep * (i as f64 / n as f64);
        out.push([ux + r * ang.cos(), uy + r * ang.sin()]);
    }
    out
}

/// Evaluates a smooth Catmull-Rom cubic spline passing through every control point.
pub(crate) fn catmull_rom_spline_points(ctrl: &[[f64; 2]], segs_per_span: usize) -> Vec<[f64; 2]> {
    if ctrl.len() < 3 {
        return ctrl.to_vec();
    }
    let steps = segs_per_span.max(2);
    let n = ctrl.len();
    let mut out = Vec::with_capacity((n - 1) * steps + 1);
    for i in 0..(n - 1) {
        let p0 = ctrl[i.saturating_sub(1)];
        let p1 = ctrl[i];
        let p2 = ctrl[i + 1];
        let p3 = ctrl[(i + 2).min(n - 1)];
        for s in 0..steps {
            let t = s as f64 / steps as f64;
            let t2 = t * t;
            let t3 = t2 * t;
            let x = 0.5
                * ((2.0 * p1[0])
                    + (-p0[0] + p2[0]) * t
                    + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2
                    + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3);
            let y = 0.5
                * ((2.0 * p1[1])
                    + (-p0[1] + p2[1]) * t
                    + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2
                    + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3);
            out.push([x, y]);
        }
    }
    out.push(ctrl[n - 1]);
    out
}

/// Computes the 2D intersection point of two infinite lines `(a0, a1)` and `(b0, b1)`.
fn line_intersection_infinite_2d(
    a0: [f64; 2],
    a1: [f64; 2],
    b0: [f64; 2],
    b1: [f64; 2],
) -> Option<[f64; 2]> {
    let d1x = a1[0] - a0[0];
    let d1y = a1[1] - a0[1];
    let d2x = b1[0] - b0[0];
    let d2y = b1[1] - b0[1];
    let denom = d1x * d2y - d1y * d2x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = ((b0[0] - a0[0]) * d2y - (b0[1] - a0[1]) * d2x) / denom;
    let ix = a0[0] + t * d1x;
    let iy = a0[1] + t * d1y;
    if ix.is_finite() && iy.is_finite() {
        Some([ix, iy])
    } else {
        None
    }
}

/// Computes the acute/obtuse included angle (`0.0..=180.0` degrees) between two arms from `vertex`.
pub(crate) fn angle_between_arms_deg(vertex: [f64; 2], arm1: [f64; 2], arm2: [f64; 2]) -> f64 {
    let u = [arm1[0] - vertex[0], arm1[1] - vertex[1]];
    let v = [arm2[0] - vertex[0], arm2[1] - vertex[1]];
    let lu = u[0].hypot(u[1]);
    let lv = v[0].hypot(v[1]);
    if lu < 1e-6 || lv < 1e-6 {
        return 0.0;
    }
    let cos_a = ((u[0] * v[0] + u[1] * v[1]) / (lu * lv)).clamp(-1.0, 1.0);
    cos_a.acos().to_degrees()
}
