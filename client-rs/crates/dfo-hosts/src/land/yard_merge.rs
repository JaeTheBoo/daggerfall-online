//! Strangers' yards merged a block at a time (src/scenes/yardBlockMerge.js): each block's yards in range are merged into one
//! model once their pieces have stood DECOR_MERGE_SETTLE_MS unchanged, nearest first, within the frame's budget (and
//! always one). The merged mesh and batches are built and drawn by the decor room's pass; this keeps the blocks, what
//! each merge holds and which are due.

use std::collections::{BTreeSet, HashMap};

/// How long one frame spends merging blocks, ms.
pub const YARD_BLOCK_MERGE_BUDGET_MS: f64 = 2.0;
/// src/scenes/decor/decorRoom.js DECOR_MERGE_SETTLE_MS: a block's pieces stand this long unchanged before a merge.
pub const DECOR_MERGE_SETTLE_MS: f64 = 500.0;

/// A yard, by the host's id.
pub type YardId = u64;

/// One block of yards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub px: i32,
    pub py: i32,
    pub yards: BTreeSet<YardId>,
    /// The yards the standing merge holds, and where the merge was stood (None: nothing merged).
    pub held: BTreeSet<YardId>,
    pub merged_at: Option<[f64; 3]>,
    pub changed: bool,
    pub changed_at: f64,
}

/// What a frame's step asks the host to do with a block.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Drop the block's merge and merge these yards again at the block's origin.
    Remerge { key: String, yards: Vec<YardId> },
    /// Drop the merge: no yard of it is in range.
    Drop { key: String },
}

/// The blocks of strangers' yards.
#[derive(Default)]
pub struct YardBlocks {
    pub blocks: HashMap<String, Block>,
}

impl YardBlocks {
    /// door + join: a yard stands in its block.
    pub fn join(&mut self, key: &str, px: i32, py: i32, yard: YardId) {
        let b = self.blocks.entry(key.into()).or_insert_with(|| Block { px, py, ..Default::default() });
        b.yards.insert(yard);
    }

    /// A piece of the block changed (or a yard let its merge go, `let_go`): merged again once it settles. Answers
    /// whether the host drops the standing merge now.
    pub fn changed(&mut self, key: &str, now: f64, let_go: bool) -> bool {
        let Some(b) = self.blocks.get_mut(key) else { return false };
        b.changed = true;
        b.changed_at = now;
        if let_go && b.merged_at.is_some() {
            b.merged_at = None;
            return true;
        }
        false
    }

    /// leave: a yard taken down. Answers whether the host drops the block's merge (it held the yard, or the block goes).
    pub fn leave(&mut self, key: &str, yard: YardId) -> bool {
        let Some(b) = self.blocks.get_mut(key) else { return false };
        b.yards.remove(&yard);
        let mut drop = false;
        if b.held.remove(&yard) {
            b.held.clear();
            drop = b.merged_at.take().is_some();
        }
        if b.yards.is_empty() {
            drop |= b.merged_at.is_some();
            self.blocks.remove(key);
        }
        drop
    }

    /// step: the blocks due a merge, nearest first, while `clock()` (ms) stays within the budget and always one. The
    /// host does each step; the block's held set and flags are kept here. `origin(px, py)` is a block pixel's place now.
    pub fn step(
        &mut self,
        now: f64,
        in_range: impl Fn(YardId) -> bool,
        distance: impl Fn(&Block) -> f64,
        mut clock: impl FnMut() -> f64,
        origin: impl Fn(i32, i32) -> [f64; 3],
    ) -> Vec<Step> {
        let settled_before = now - DECOR_MERGE_SETTLE_MS;
        let mut due: Vec<(f64, String, Vec<YardId>)> = Vec::new();
        for (k, b) in &self.blocks {
            if b.changed_at > settled_before {
                continue;
            }
            let yards: Vec<YardId> = b.yards.iter().copied().filter(|y| in_range(*y)).collect();
            if !b.changed && yards.len() == b.held.len() && yards.iter().all(|y| b.held.contains(y)) {
                continue;
            }
            due.push((distance(b), k.clone(), yards));
        }
        dfo_js::sort_by(&mut due, |a, b| {
            let d = a.0 - b.0;
            if d != 0.0 && !d.is_nan() {
                d
            } else {
                f64::from(a.1.cmp(&b.1) as i8)
            }
        });
        let started = clock();
        let mut out = Vec::new();
        for (_, key, yards) in due {
            if !out.is_empty() && clock() - started >= YARD_BLOCK_MERGE_BUDGET_MS {
                break;
            }
            let b = self.blocks.get_mut(&key).expect("a due block");
            b.changed = false;
            if yards.is_empty() {
                b.held.clear();
                b.merged_at = None;
                out.push(Step::Drop { key });
            } else {
                b.held = yards.iter().copied().collect();
                b.merged_at = Some(origin(b.px, b.py));
                out.push(Step::Remerge { key, yards });
            }
        }
        out
    }

    /// rebase: each merge's step to where its block's pixel stands now (the mesh's matrix and the batches move by it).
    pub fn rebase(&mut self, origin: impl Fn(i32, i32) -> [f64; 3]) -> Vec<(String, [f64; 3])> {
        let mut out = Vec::new();
        for (k, b) in &mut self.blocks {
            let Some(at) = b.merged_at else { continue };
            let o = origin(b.px, b.py);
            let step = [o[0] - at[0], o[1] - at[1], o[2] - at[2]];
            if step != [0.0; 3] {
                b.merged_at = Some(o);
                out.push((k.clone(), step));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_merge_when_settled() {
        let mut y = YardBlocks::default();
        y.join("1,1:0", 1, 1, 10);
        y.join("1,1:0", 1, 1, 11);
        y.join("2,1:0", 2, 1, 20);
        y.changed("2,1:0", 1000.0, false);
        let o = |px: i32, _| [px as f64 * 100.0, 0.0, 0.0];
        let s = y.step(1200.0, |_| true, |b| b.px as f64, || 0.0, o);
        assert_eq!(s, vec![Step::Remerge { key: "1,1:0".into(), yards: vec![10, 11] }]);
        // settled now; nothing due for the first block
        let mut t = 0.0;
        let s = y.step(
            1600.0,
            |id| id != 11,
            |b| b.px as f64,
            || {
                t += 3.0;
                t
            },
            o,
        );
        assert_eq!(s, vec![Step::Remerge { key: "1,1:0".into(), yards: vec![10] }]);
        let s = y.step(1600.0, |id| id != 11, |b| b.px as f64, || 0.0, o);
        assert_eq!(s, vec![Step::Remerge { key: "2,1:0".into(), yards: vec![20] }]);
        assert!(y.step(1700.0, |id| id != 11, |b| b.px as f64, || 0.0, o).is_empty());
        assert_eq!(y.rebase(|px, _| [px as f64 * 100.0 + 5.0, 0.0, 0.0]).len(), 2);
        assert!(y.leave("1,1:0", 10));
        assert!(!y.leave("1,1:0", 11));
        assert!(!y.blocks.contains_key("1,1:0"));
    }
}
