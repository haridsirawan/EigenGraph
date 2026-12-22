//! bim_delta.rs — Fluid BIM Stage 1 (Update 6/10): Lightweight Patch-Based Undo/Redo Engine.
//!
//! Replaces unconditional full `BimProject::clone()` snapshots during continuous drags, curved
//! authoring strokes, and upgrade brush passes with O(touched) reversible element deltas and
//! automatic drag transaction coalescing.

use crate::core::bim::{
    BimColumn, BimElementKind, BimFooting, BimProject, BimRun, BimSlab, BimWall,
};
use crate::core::geom::P2;
use serde::{Deserialize, Serialize};

/// One atomic reversible change to a single BIM entity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BimDeltaEntry {
    WallUpsert { before: Option<BimWall>, after: BimWall },
    WallRemove { before: BimWall },
    RunUpsert { before: Option<BimRun>, after: BimRun },
    RunRemove { before: BimRun },
    ColumnUpsert { before: Option<BimColumn>, after: BimColumn },
    ColumnRemove { before: BimColumn },
    FootingUpsert { before: Option<BimFooting>, after: BimFooting },
    FootingRemove { before: BimFooting },
    SlabUpsert { before: Option<BimSlab>, after: BimSlab },
    SlabRemove { before: BimSlab },
    PointShift {
        kind: BimElementKind,
        id: usize,
        before: P2,
        after: P2,
    },
}

impl BimDeltaEntry {
    /// Applies this delta forward onto `project`.
    pub fn apply(&self, project: &mut BimProject) {
        match self {
            Self::WallUpsert { after, .. } => upsert_by_id(&mut project.walls, after.clone(), |w| w.id),
            Self::WallRemove { before } => project.walls.retain(|w| w.id != before.id),
            Self::RunUpsert { after, .. } => upsert_by_id(&mut project.runs, after.clone(), |r| r.id),
            Self::RunRemove { before } => project.runs.retain(|r| r.id != before.id),
            Self::ColumnUpsert { after, .. } => {
                upsert_by_id(&mut project.columns, after.clone(), |c| c.id)
            }
            Self::ColumnRemove { before } => project.columns.retain(|c| c.id != before.id),
            Self::FootingUpsert { after, .. } => {
                upsert_by_id(&mut project.footings, after.clone(), |f| f.id)
            }
            Self::FootingRemove { before } => project.footings.retain(|f| f.id != before.id),
            Self::SlabUpsert { after, .. } => upsert_by_id(&mut project.slabs, after.clone(), |s| s.id),
            Self::SlabRemove { before } => project.slabs.retain(|s| s.id != before.id),
            Self::PointShift { kind, id, after, .. } => set_point(project, *kind, *id, *after),
        }
    }

    /// Reverts this delta backward onto `project`.
    pub fn revert(&self, project: &mut BimProject) {
        match self {
            Self::WallUpsert { before: Some(b), .. } => upsert_by_id(&mut project.walls, b.clone(), |w| w.id),
            Self::WallUpsert { before: None, after } => project.walls.retain(|w| w.id != after.id),
            Self::WallRemove { before } => upsert_by_id(&mut project.walls, before.clone(), |w| w.id),
            Self::RunUpsert { before: Some(b), .. } => upsert_by_id(&mut project.runs, b.clone(), |r| r.id),
            Self::RunUpsert { before: None, after } => project.runs.retain(|r| r.id != after.id),
            Self::RunRemove { before } => upsert_by_id(&mut project.runs, before.clone(), |r| r.id),
            Self::ColumnUpsert { before: Some(b), .. } => {
                upsert_by_id(&mut project.columns, b.clone(), |c| c.id)
            }
            Self::ColumnUpsert { before: None, after } => project.columns.retain(|c| c.id != after.id),
            Self::ColumnRemove { before } => upsert_by_id(&mut project.columns, before.clone(), |c| c.id),
            Self::FootingUpsert { before: Some(b), .. } => {
                upsert_by_id(&mut project.footings, b.clone(), |f| f.id)
            }
            Self::FootingUpsert { before: None, after } => project.footings.retain(|f| f.id != after.id),
            Self::FootingRemove { before } => upsert_by_id(&mut project.footings, before.clone(), |f| f.id),
            Self::SlabUpsert { before: Some(b), .. } => upsert_by_id(&mut project.slabs, b.clone(), |s| s.id),
            Self::SlabUpsert { before: None, after } => project.slabs.retain(|s| s.id != after.id),
            Self::SlabRemove { before } => upsert_by_id(&mut project.slabs, before.clone(), |s| s.id),
            Self::PointShift { kind, id, before, .. } => set_point(project, *kind, *id, *before),
        }
    }
}

/// One labeled transactional patch containing one or more atomic element deltas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BimDelta {
    pub label: String,
    pub entries: Vec<BimDeltaEntry>,
}

impl BimDelta {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            entries: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn push(&mut self, entry: BimDeltaEntry) {
        self.entries.push(entry);
    }

    pub fn apply(&self, project: &mut BimProject) {
        for entry in &self.entries {
            entry.apply(project);
        }
    }

    pub fn revert(&self, project: &mut BimProject) {
        for entry in self.entries.iter().rev() {
            entry.revert(project);
        }
    }

    /// Rough memory footprint (bytes) estimate for telemetry and capping.
    pub fn approx_touched_count(&self) -> usize {
        self.entries.len()
    }
}

/// Bounded undo/redo stack powered by lightweight [`BimDelta`] patches with drag coalescing.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BimDeltaHistory {
    pub max_depth: usize,
    undo_stack: Vec<BimDelta>,
    redo_stack: Vec<BimDelta>,
    active_tx: Option<BimDelta>,
}

impl Default for BimDeltaHistory {
    fn default() -> Self {
        Self::new(128)
    }
}

impl BimDeltaHistory {
    pub fn new(max_depth: usize) -> Self {
        Self {
            max_depth: max_depth.max(8),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            active_tx: None,
        }
    }

    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    pub fn in_transaction(&self) -> bool {
        self.active_tx.is_some()
    }

    /// Starts a coalesced transaction (e.g., pointer-down for continuous corner drag or brush paint).
    pub fn begin_transaction(&mut self, label: impl Into<String>) {
        self.active_tx = Some(BimDelta::new(label));
    }

    /// Records a delta entry immediately onto `project`, joining the active transaction if open.
    pub fn record_and_apply(&mut self, project: &mut BimProject, label: &str, entry: BimDeltaEntry) {
        entry.apply(project);
        if let Some(tx) = self.active_tx.as_mut() {
            tx.push(entry);
        } else {
            let mut delta = BimDelta::new(label);
            delta.push(entry);
            self.push_undo(delta);
        }
    }

    /// Commits the open transaction as a single atomic undo step.
    pub fn commit_transaction(&mut self) -> bool {
        let Some(tx) = self.active_tx.take() else {
            return false;
        };
        if tx.is_empty() {
            return false;
        }
        self.push_undo(tx);
        true
    }

    /// Cancels and rolls back the open transaction without polluting history.
    pub fn cancel_transaction(&mut self, project: &mut BimProject) -> bool {
        let Some(tx) = self.active_tx.take() else {
            return false;
        };
        tx.revert(project);
        true
    }

    /// Undoes the most recent patch transaction and returns its label.
    pub fn undo(&mut self, project: &mut BimProject) -> Option<String> {
        let delta = self.undo_stack.pop()?;
        delta.revert(project);
        let label = delta.label.clone();
        self.redo_stack.push(delta);
        Some(label)
    }

    /// Redoes the most recently undone patch transaction and returns its label.
    pub fn redo(&mut self, project: &mut BimProject) -> Option<String> {
        let delta = self.redo_stack.pop()?;
        delta.apply(project);
        let label = delta.label.clone();
        self.undo_stack.push(delta);
        Some(label)
    }

    fn push_undo(&mut self, delta: BimDelta) {
        self.redo_stack.clear();
        self.undo_stack.push(delta);
        if self.undo_stack.len() > self.max_depth {
            let overflow = self.undo_stack.len() - self.max_depth;
            self.undo_stack.drain(0..overflow);
        }
    }
}

fn upsert_by_id<T>(items: &mut Vec<T>, value: T, id_fn: impl Fn(&T) -> usize) {
    let target_id = id_fn(&value);
    if let Some(slot) = items.iter_mut().find(|item| id_fn(item) == target_id) {
        *slot = value;
    } else {
        items.push(value);
    }
}

fn set_point(project: &mut BimProject, kind: BimElementKind, id: usize, pos: P2) {
    match kind {
        BimElementKind::Column => {
            if let Some(c) = project.columns.iter_mut().find(|c| c.id == id) {
                c.pos = pos;
            }
        }
        BimElementKind::Footing => {
            if let Some(f) = project.footings.iter_mut().find(|f| f.id == id) {
                f.pos = pos;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::bim::{BimProject, BimWall};

    #[test]
    fn delta_history_coalesces_drag_transaction_and_reverses_cleanly() {
        let mut project = BimProject::empty();
        let lvl = project.levels[0].id;
        let col = BimColumn {
            id: 100,
            name: "C1".into(),
            base_level_id: lvl,
            top_level_id: lvl,
            pos: P2(0.0, 0.0),
            width_mm: 400.0,
            depth_mm: 400.0,
            rotation_deg: 0.0,
            is_round: false,
            is_wf_profile: false,
            profile_name: "K400x400".into(),
        };
        let mut hist = BimDeltaHistory::new(32);
        hist.record_and_apply(
            &mut project,
            "Add Column C1",
            BimDeltaEntry::ColumnUpsert {
                before: None,
                after: col.clone(),
            },
        );
        assert_eq!(project.columns.len(), 1);
        assert_eq!(hist.undo_len(), 1);

        // Simulate 3 continuous drag frames coalesced into 1 single undo step
        hist.begin_transaction("Drag Column C1");
        hist.record_and_apply(
            &mut project,
            "move",
            BimDeltaEntry::PointShift {
                kind: BimElementKind::Column,
                id: 100,
                before: P2(0.0, 0.0),
                after: P2(500.0, 0.0),
            },
        );
        hist.record_and_apply(
            &mut project,
            "move",
            BimDeltaEntry::PointShift {
                kind: BimElementKind::Column,
                id: 100,
                before: P2(500.0, 0.0),
                after: P2(1200.0, 300.0),
            },
        );
        assert!(hist.commit_transaction());
        assert_eq!(hist.undo_len(), 2);
        assert_eq!(project.columns[0].pos, P2(1200.0, 300.0));

        // Single undo reverts entire drag back to origin
        assert_eq!(hist.undo(&mut project).as_deref(), Some("Drag Column C1"));
        assert_eq!(project.columns[0].pos, P2(0.0, 0.0));

        // Redo reapplies end position
        assert_eq!(hist.redo(&mut project).as_deref(), Some("Drag Column C1"));
        assert_eq!(project.columns[0].pos, P2(1200.0, 300.0));

        // Cancel transaction restores project without growing undo stack
        hist.begin_transaction("Cancelled Wall");
        hist.record_and_apply(
            &mut project,
            "wall",
            BimDeltaEntry::WallUpsert {
                before: None,
                after: BimWall {
                    id: 101,
                    name: "W-Temp".into(),
                    base_level_id: lvl,
                    top_level_id: None,
                    unconnected_height_mm: 3000.0,
                    start: P2(0.0, 0.0),
                    end: P2(4000.0, 0.0),
                    thickness_mm: 200.0,
                    is_structural: true,
                    layers: BimWall::default_compound_layers(200.0),
                    openings: Vec::new(),
                    alignment: None,
                },
            },
        );
        assert_eq!(project.walls.len(), 1);
        assert!(hist.cancel_transaction(&mut project));
        assert!(project.walls.is_empty());
        assert_eq!(hist.undo_len(), 2);
    }
}
