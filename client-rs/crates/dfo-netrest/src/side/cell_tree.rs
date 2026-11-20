//! `src/net/cellTree.js`: the world's cells as a tree of nodes - a node's key, its bounds and cells, its parent and
//! children, the tree a relay says (which nodes are split, which joined), a fine cell's leaf, and when a node is due
//! to split or merge. dfo-net's relay halo holds `isCoarseNode`, `coversCell` and `nodeOfCells`; those are not
//! repeated here as public items.
// The JS's `!(a < b)` reads a NaN as true; the tests are kept as written.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashSet;

use serde_json::{json, Map, Value};

use super::util::utf16_cmp;
use crate::peer::util::get;

/// src/net/cellTree.js `CELL_LEVEL_MAX`: the coarsest level.
pub const CELL_LEVEL_MAX: i32 = 4;
/// src/net/wire.js `WORLD_CELL`: a level-0 cell's side in map pixels.
pub const WORLD_CELL: f64 = 16.0;
/// src/net/cellTree.js `TREE_NODES_MAX`: the most nodes a tree's list holds.
pub const TREE_NODES_MAX: usize = 4096;

/// A node read off its key: level, x and y (src/net/cellTree.js `parseNode`'s `{ L, nx, ny }`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    /// Its level, 0..=4.
    pub l: i32,
    /// Its column.
    pub nx: f64,
    /// Its row.
    pub ny: f64,
}

/// `-?\d{1,3}` read as `Number` reads it.
fn small_int(s: &str) -> Option<f64> {
    let d = s.strip_prefix('-').unwrap_or(s);
    if !(1..=3).contains(&d.len()) || !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: f64 = d.parse().ok()?;
    Some(if s.starts_with('-') { -n } else { n })
}

fn pair(s: &str) -> Option<(f64, f64)> {
    let (a, b) = s.split_once(',')?;
    Some((small_int(a)?, small_int(b)?))
}

/// src/net/wire.js `cellOfRoom`: a world cell's `world:x,y`, or None.
pub fn cell_of_room(key: &str) -> Option<(f64, f64)> {
    pair(key.strip_prefix("world:")?)
}

/// `cell:L:x,y` for L 1..=4.
fn coarse(key: &str) -> Option<Node> {
    let rest = key.strip_prefix("cell:")?;
    let (l, xy) = rest.split_once(':')?;
    let l = match l {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        "4" => 4,
        _ => return None,
    };
    let (nx, ny) = pair(xy)?;
    Some(Node { l, nx, ny })
}

/// `2 ** level` for the tree's levels.
fn p2(level: i32) -> f64 {
    f64::from(1u32 << level.clamp(0, 30))
}

/// src/net/cellTree.js `nodeSize`: a node's side in map pixels.
pub fn node_size(level: i32) -> f64 {
    WORLD_CELL * p2(level)
}

/// src/net/cellTree.js `cellNodeKey`: `world:x,y` at level 0, `cell:L:x,y` above.
pub fn cell_node_key(level: i32, nx: f64, ny: f64) -> String {
    let n = crate::js::num_str;
    if level == 0 {
        format!("world:{},{}", n(nx), n(ny))
    } else {
        format!("cell:{level}:{},{}", n(nx), n(ny))
    }
}

/// src/net/cellTree.js `parseNode`: a node's level and place, or None.
pub fn parse_node(key: &str) -> Option<Node> {
    if let Some((nx, ny)) = cell_of_room(key) {
        return Some(Node { l: 0, nx, ny });
    }
    coarse(key)
}

/// src/net/cellTree.js `nodeLevelOf`.
pub fn node_level_of(key: &str) -> Option<i32> {
    parse_node(key).map(|n| n.l)
}

/// src/net/cellTree.js `nodeAt`: the node of `level` that holds cell (cx, cy).
pub fn node_at(level: i32, cx: f64, cy: f64) -> String {
    cell_node_key(level, (cx / p2(level)).floor(), (cy / p2(level)).floor())
}

/// src/net/cellTree.js `nodeBounds`: `(x0, y0, x1, y1)` in map pixels.
pub fn node_bounds(key: &str) -> Option<[f64; 4]> {
    let n = parse_node(key)?;
    let s = node_size(n.l);
    Some([n.nx * s, n.ny * s, (n.nx + 1.0) * s, (n.ny + 1.0) * s])
}

/// src/net/cellTree.js `nodeHolds`: does node `key` hold map pixel (px, py).
pub fn node_holds(key: &str, px: f64, py: f64) -> bool {
    node_bounds(key)
        .is_some_and(|b| px.is_finite() && py.is_finite() && px >= b[0] && px < b[2] && py >= b[1] && py < b[3])
}

/// src/net/cellTree.js `nodeHoldsCell`: does `node` hold the world cell `cell_key`.
pub fn node_holds_cell(node: &str, cell_key: &str) -> bool {
    match (parse_node(node), cell_of_room(cell_key)) {
        (Some(p), Some((cx, cy))) => node_at(p.l, cx, cy) == node,
        _ => false,
    }
}

/// src/net/cellTree.js `cellsOfNode`: the level-0 cells a node spans, `[x0, y0, x1, y1)`.
pub fn cells_of_node(key: &str) -> Option<[f64; 4]> {
    let n = parse_node(key)?;
    let s = p2(n.l);
    Some([n.nx * s, n.ny * s, (n.nx + 1.0) * s, (n.ny + 1.0) * s])
}

/// src/net/cellTree.js `parentNode`.
pub fn parent_node(key: &str) -> Option<String> {
    let n = parse_node(key).filter(|n| n.l < CELL_LEVEL_MAX)?;
    Some(cell_node_key(n.l + 1, (n.nx / 2.0).floor(), (n.ny / 2.0).floor()))
}

/// src/net/cellTree.js `childNodes`: the four children, none for a level-0 cell.
pub fn child_nodes(key: &str) -> Vec<String> {
    let Some(n) = parse_node(key).filter(|n| n.l > 0) else { return vec![] };
    [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
        .iter()
        .map(|(dx, dy)| cell_node_key(n.l - 1, n.nx * 2.0 + dx, n.ny * 2.0 + dy))
        .collect()
}

/// The tree a relay says (src/net/cellTree.js's frozen `{ v: 1, base, split, joined }`): at `base` every node is whole;
/// `split` the nodes at or under it cut, `joined` the nodes over it made whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellTree {
    /// The level every cell starts at.
    pub base: i32,
    /// Nodes at or under `base` that are split.
    pub split: Vec<String>,
    /// Nodes over `base` that are whole.
    pub joined: Vec<String>,
}

impl CellTree {
    /// The tree as the JS's record.
    pub fn to_value(&self) -> Value {
        json!({ "v": 1, "base": self.base, "split": self.split, "joined": self.joined })
    }
}

/// src/net/cellTree.js `seedTree`: the tree at one level (L0_TREE at 0), or None.
pub fn seed_tree(level: f64) -> Option<CellTree> {
    (crate::js::is_integer(level) && (0.0..=f64::from(CELL_LEVEL_MAX)).contains(&level)).then(|| CellTree {
        base: level as i32,
        split: vec![],
        joined: vec![],
    })
}

/// src/net/cellTree.js `readTree`: a relay's tree, read, or None.
pub fn read_tree(raw: Option<&Value>) -> Option<CellTree> {
    let raw = raw.filter(|r| r.is_object() || r.is_array())?;
    if get(Some(raw), "v").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let base = get(Some(raw), "base").and_then(Value::as_f64).filter(|b| crate::js::is_integer(*b))?;
    if !(0.0..=f64::from(CELL_LEVEL_MAX)).contains(&base) {
        return None;
    }
    let base = base as i32;
    let list = |listed: Option<&Value>, side: &dyn Fn(i32) -> bool| -> Option<Vec<String>> {
        let empty = Value::Array(vec![]);
        let listed = match listed {
            None | Some(Value::Null) => &empty,
            Some(v) => v,
        };
        let a = listed.as_array().filter(|a| a.len() <= TREE_NODES_MAX)?;
        let mut out: Vec<String> = Vec::new();
        for k in a {
            let k = k.as_str()?;
            let level = coarse(k)?.l;
            if !side(level) || out.iter().any(|o| o == k) {
                return None;
            }
            out.push(k.to_string());
        }
        Some(out)
    };
    let split = list(get(Some(raw), "split"), &|l| l <= base)?;
    let joined = list(get(Some(raw), "joined"), &|l| l > base)?;
    Some(CellTree { base, split, joined })
}

/// src/net/cellTree.js `isSplit`: is node `key` cut in `tree` (a level-0 cell never is).
pub fn is_split(tree: &CellTree, key: &str) -> bool {
    match node_level_of(key) {
        None | Some(0) => false,
        Some(l) if l > tree.base => !tree.joined.iter().any(|k| k == key),
        Some(_) => tree.split.iter().any(|k| k == key),
    }
}

/// src/net/cellTree.js `leafOf`: the leaf that holds a fine cell, or None.
pub fn leaf_of(tree: &CellTree, fine_key: &str) -> Option<String> {
    let (cx, cy) = cell_of_room(fine_key)?;
    let mut level = CELL_LEVEL_MAX;
    let mut node = node_at(level, cx, cy);
    while level > 0 && is_split(tree, &node) {
        level -= 1;
        node = node_at(level, cx, cy);
    }
    Some(node)
}

/// src/net/cellTree.js `isL0Tree`.
pub fn is_l0_tree(tree: &CellTree) -> bool {
    tree.base == 0 && tree.joined.is_empty()
}

/// src/net/cellTree.js `isReached`: every ancestor of `key` split.
pub fn is_reached(tree: &CellTree, key: &str) -> bool {
    if parse_node(key).is_none() {
        return false;
    }
    let mut a = parent_node(key);
    while let Some(k) = a {
        if !is_split(tree, &k) {
            return false;
        }
        a = parent_node(&k);
    }
    true
}

/// src/net/cellTree.js `isLeaf`.
pub fn is_leaf(tree: &CellTree, key: &str) -> bool {
    is_reached(tree, key) && !is_split(tree, key)
}

fn changed(tree: &CellTree, whole: &[String], cut: &[String], drop: &[String]) -> Option<CellTree> {
    let mut split: Vec<String> = tree.split.clone();
    let mut joined: Vec<String> = tree.joined.clone();
    let del = |v: &mut Vec<String>, k: &str| v.retain(|x| x != k);
    let ins = |v: &mut Vec<String>, k: &str| {
        if !v.iter().any(|x| x == k) {
            v.push(k.to_string());
        }
    };
    for k in drop {
        del(&mut split, k);
        del(&mut joined, k);
    }
    for k in whole {
        if node_level_of(k).unwrap_or(0) > tree.base {
            ins(&mut joined, k);
        } else {
            del(&mut split, k);
        }
    }
    for k in cut {
        if node_level_of(k).unwrap_or(0) > tree.base {
            del(&mut joined, k);
        } else {
            ins(&mut split, k);
        }
    }
    if split.len() > TREE_NODES_MAX || joined.len() > TREE_NODES_MAX {
        return None;
    }
    split.sort_by(|a, b| utf16_cmp(a, b));
    joined.sort_by(|a, b| utf16_cmp(a, b));
    Some(CellTree { base: tree.base, split, joined })
}

/// src/net/cellTree.js `splitTree`: the tree with leaf `key` cut into its children, or None.
pub fn split_tree(tree: &CellTree, key: &str) -> Option<CellTree> {
    if !is_leaf(tree, key) || node_level_of(key).unwrap_or(0) == 0 {
        return None;
    }
    changed(tree, &child_nodes(key), &[key.to_string()], &[])
}

/// src/net/cellTree.js `mergeTree`: the tree with `parent`'s four leaves made whole again, or None.
pub fn merge_tree(tree: &CellTree, parent: &str) -> Option<CellTree> {
    let children = child_nodes(parent);
    if children.is_empty()
        || !is_reached(tree, parent)
        || !is_split(tree, parent)
        || !children.iter().all(|k| is_leaf(tree, k))
    {
        return None;
    }
    changed(tree, &[parent.to_string()], &[], &children)
}

/// A move of the tree (src/net/cellTree.js's `TreeMove`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeMove {
    /// "split" or "merge".
    pub kind: &'static str,
    /// The nodes moved from.
    pub from: Vec<String>,
    /// The nodes moved to.
    pub to: Vec<String>,
}

/// src/net/cellTree.js `treeAfter`: the tree after a move, or None.
pub fn tree_after(tree: &CellTree, mv: &TreeMove) -> Option<CellTree> {
    match mv.kind {
        "split" => split_tree(tree, mv.from.first()?),
        "merge" => merge_tree(tree, mv.to.first()?),
        _ => None,
    }
}

/// The relay's split and merge law (src/net/cellTree.js `cellMoveDue`'s `law`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellLaw {
    /// A leaf with more players than this wants to split.
    pub split_at: f64,
    /// ...for this long.
    pub split_dwell_ms: f64,
    /// A split parent whose children hold fewer than this wants to merge.
    pub merge_at: f64,
    /// ...for this long.
    pub merge_dwell_ms: f64,
}

/// Since when each node has wanted its move (src/net/cellTree.js `cellMoveDue`'s `dwell`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dwell {
    /// Leaves over the split count, by key, in the order first seen.
    pub over: Vec<(String, f64)>,
    /// Parents under the merge count.
    pub under: Vec<(String, f64)>,
}

fn since(list: &[(String, f64)], k: &str) -> Option<f64> {
    list.iter().find(|(x, _)| x == k).map(|(_, t)| *t)
}

/// src/net/cellTree.js `cellMoveDue`: the one move due now (the longest-wanted split first; a merge only with none) and the
/// dwell to keep. `counts` the players by leaf in the relay's order; `cool` the nodes resting until a time.
pub fn cell_move_due(
    tree: &CellTree,
    counts: &[(String, f64)],
    dwell: &Dwell,
    cool: &[(String, f64)],
    now: f64,
    law: &CellLaw,
) -> (Option<TreeMove>, Dwell) {
    let movable = |k: &str| !(now < since(cool, k).unwrap_or(f64::NEG_INFINITY));
    let players_in = |k: &str| since(counts, k).unwrap_or(0.0);
    let mut out = Dwell::default();
    let mut splits = Vec::new();
    let mut merges = Vec::new();
    for (key, players) in counts {
        if !(*players > law.split_at) || node_level_of(key).unwrap_or(0) == 0 || !is_leaf(tree, key) || !movable(key) {
            continue;
        }
        let t = since(&dwell.over, key).unwrap_or(now);
        if let Some(e) = out.over.iter_mut().find(|(k, _)| k == key) {
            e.1 = t;
        } else {
            out.over.push((key.clone(), t));
        }
        if now - t >= law.split_dwell_ms {
            splits.push(key.clone());
        }
    }
    let mut parents: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    for (k, _) in counts {
        if let Some(p) = parent_node(k) {
            if seen.insert(p.clone()) {
                parents.push(p);
            }
        }
    }
    for parent in parents {
        let children = child_nodes(&parent);
        if !is_reached(tree, &parent)
            || !is_split(tree, &parent)
            || !children.iter().all(|k| is_leaf(tree, k) && movable(k))
            || !movable(&parent)
        {
            continue;
        }
        let sum: f64 = children.iter().map(|k| players_in(k)).sum();
        if !(sum < law.merge_at) {
            continue;
        }
        let t = since(&dwell.under, &parent).unwrap_or(now);
        out.under.push((parent.clone(), t));
        if now - t >= law.merge_dwell_ms {
            merges.push(parent);
        }
    }
    let first = |mut c: Vec<String>, s: &[(String, f64)]| {
        dfo_js::sort_by(&mut c, |a, b| {
            let d = since(s, a).unwrap_or(f64::NAN) - since(s, b).unwrap_or(f64::NAN);
            if d != 0.0 && !d.is_nan() {
                return d;
            }
            if a < b {
                -1.0
            } else {
                1.0
            }
        });
        c.into_iter().next()
    };
    let splitting = first(splits, &out.over);
    let mv = match splitting {
        Some(s) => Some(TreeMove { kind: "split", to: child_nodes(&s), from: vec![s] }),
        None => first(merges, &out.under).map(|m| TreeMove { kind: "merge", from: child_nodes(&m), to: vec![m] }),
    };
    (mv, out)
}

/// src/net/cellTree.js `cellSeedOf`: a seed setting's level - 0 for none or "off", 1..=4 as written, None for anything else.
pub fn cell_seed_of(value: Option<&Value>) -> Option<f64> {
    match value {
        None | Some(Value::Null) => Some(0.0),
        Some(Value::String(s)) if s.is_empty() || s == "off" => Some(0.0),
        Some(v) => {
            let s = match v {
                Value::String(s) => s.clone(),
                Value::Number(n) => crate::js::num_str(n.as_f64().unwrap_or(f64::NAN)),
                other => other.to_string(),
            };
            matches!(s.as_str(), "1" | "2" | "3" | "4").then(|| s.parse().unwrap_or(0.0))
        }
    }
}

/// src/net/cellTree.js `partitionRows`: each row (its map pixel `pixel_of(row)`) to the first target node that holds it, the
/// rest apart. Answers the rows' indexes by target (in the targets' order) and the rest's.
pub fn partition_rows(pixels: &[Option<(f64, f64)>], targets: &[String]) -> (Vec<(String, Vec<usize>)>, Vec<usize>) {
    let mut by: Vec<(String, Vec<usize>)> = targets.iter().map(|t| (t.clone(), vec![])).collect();
    let mut rest = Vec::new();
    for (i, px) in pixels.iter().enumerate() {
        let t = px.and_then(|(x, y)| targets.iter().position(|k| node_holds(k, x, y)));
        match t {
            // a target named twice keeps its first slot, as the JS's Map does
            Some(ti) => {
                let k = &targets[ti];
                if let Some(e) = by.iter_mut().find(|(t, _)| t == k) {
                    e.1.push(i);
                }
            }
            None => rest.push(i),
        }
    }
    let mut seen = HashSet::new();
    by.retain(|(t, _)| seen.insert(t.clone()));
    (by, rest)
}

/// The dwell as the JS's `{ over, under }` record.
pub fn dwell_value(d: &Dwell) -> Value {
    let m = |l: &[(String, f64)]| Value::Object(l.iter().map(|(k, t)| (k.clone(), json!(t))).collect::<Map<_, _>>());
    json!({ "over": m(&d.over), "under": m(&d.under) })
}
