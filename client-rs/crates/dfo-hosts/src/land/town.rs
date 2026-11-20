//! The towns about the player, their display side: the outlines a pixel's terrain meets a neighbour town's walls by
//! (src/scenes/townMeetsHost.js), the replacement block files read ahead of a town that is about to stand
//! (src/scenes/blockAhead.js), the Imperial City's slices asked ahead (src/scenes/capitalPrebuild.js), the town's
//! texture keys (src/scenes/townScratch.js) and the kept lists of src/scenes/frameKept.js.

use std::collections::HashMap;

/// src/formats/mapsFile.js LOCATION_TYPES: TownCity, TownHamlet, TownVillage - the towns whose walls a neighbour meets.
pub const MEET_TYPES: [u8; 3] = [0, 1, 2];
/// The outlines kept, most recently asked last.
pub const ABOUT_KEPT: usize = 64;

/// The parts of a place `meetsTown` reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct TownFacts {
    pub has_exterior: bool,
    pub location_type: Option<u8>,
    pub spawned: bool,
    pub capital: bool,
}

/// `meetsTown`: a town (city, hamlet, village) with an exterior, not a spawned place nor a capital.
pub fn meets_town(f: &TownFacts) -> bool {
    f.has_exterior && f.location_type.is_some_and(|t| MEET_TYPES.contains(&t)) && !f.spawned && !f.capital
}

/// `createTownMeets`'s keep: each pixel's outline by the place standing there when it was read, the least recently
/// asked let go past ABOUT_KEPT. `L` is a place's identity, `S` its outline (src/world/terrain/terrainTiles.js shape).
#[derive(Debug)]
pub struct TownMeets<L, S> {
    kept: Vec<((i32, i32), L, Option<S>)>,
}

impl<L: PartialEq + Clone, S: Clone> Default for TownMeets<L, S> {
    fn default() -> Self {
        Self { kept: Vec::new() }
    }
}

impl<L: PartialEq + Clone, S: Clone> TownMeets<L, S> {
    /// `outlineAt`: the outline of the town at (x, y), read again only when another place stands there now. `shape`
    /// reads it (None where the place meets no town).
    pub fn outline_at(&mut self, x: i32, y: i32, loc: L, shape: impl FnOnce(&L) -> Option<S>) -> Option<S> {
        let had = self.kept.iter().position(|(k, _, _)| *k == (x, y)).map(|i| self.kept.remove(i));
        let s = match had {
            Some((_, l, s)) if l == loc => s,
            _ => shape(&loc),
        };
        self.kept.push(((x, y), loc, s.clone()));
        while self.kept.len() > ABOUT_KEPT {
            self.kept.remove(0);
        }
        s
    }
    /// `outlineKept`: whether the outline at (x, y) is kept for this place.
    pub fn outline_kept(&self, x: i32, y: i32, loc: &L) -> bool {
        self.kept.iter().any(|(k, l, _)| *k == (x, y) && l == loc)
    }
    /// How many outlines are kept.
    pub fn len(&self) -> usize {
        self.kept.len()
    }
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}

/// `about`: the outlines round (px, py) in the Bay, the pixel's own given, as (x, y, outline); None for none.
/// `outline(x, y)` is `outline_at` on the place standing there.
pub fn towns_about<S>(
    px: i32,
    py: i32,
    own: Option<S>,
    in_bay: impl Fn(i32, i32) -> bool,
    mut outline: impl FnMut(i32, i32) -> Option<S>,
) -> Option<Vec<(i32, i32, S)>> {
    let mut out = Vec::new();
    let mut own = own;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (px + dx, py + dy);
            // BAY-OWN: the town meets read MAPS.BSA's own towns, which stand in the Bay alone.
            if !in_bay(x, y) {
                continue;
            }
            let shape = if dx != 0 || dy != 0 { outline(x, y) } else { own.take() };
            if let Some(s) = shape {
                out.push((x, y, s));
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// src/scenes/blockAhead.js: the longest a town waits for its files (ms), how often it looks (ms), and how many queued pixels a
/// sweep asks ahead for.
pub const BLOCK_AHEAD_WAIT_MS: f64 = 20_000.0;
pub const BLOCK_AHEAD_POLL_MS: f64 = 8.0;
pub const BLOCK_AHEAD_PIXELS: usize = 3;

/// A block file a town owes: its block (bx, by), its name, and the vendor file that replaces it.
#[derive(Clone, Debug, PartialEq)]
pub struct Owed {
    pub bx: usize,
    pub by: usize,
    pub name: String,
    pub vendor: String,
    pub file: String,
}

/// `owedOf`: the replacement files a town's blocks owe, each block name once, the walls' carriers left out.
/// `check(name)` is BlocksFile.checkName (None: no block), `wall(name)` src/world/townShape.js isWallCarrier, and `owed(name)`
/// src/formats/worldData/worldDataReplacement.js blockFileOwed for this town (vendor, file).
pub fn owed_of(
    width: usize,
    height: usize,
    block_names: &[String],
    check: impl Fn(&str) -> Option<String>,
    wall: impl Fn(&str) -> bool,
    owed: impl Fn(&str) -> Option<(String, String)>,
) -> Vec<Owed> {
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for by in 0..height {
        for bx in 0..width {
            let Some(name) = block_names.get(by * width + bx).and_then(|n| check(n)) else { continue };
            if name.is_empty() || seen.contains(&name) || wall(&name) {
                continue;
            }
            seen.push(name.clone());
            if let Some((vendor, file)) = owed(&name) {
                out.push(Owed { bx, by, name, vendor, file });
            }
        }
    }
    out
}

/// `townsAbout`: the eight neighbours of (px, py) in the Bay whose place meets a town and whose outline is not kept.
pub fn neighbour_towns(
    px: i32,
    py: i32,
    in_bay: impl Fn(i32, i32) -> bool,
    wants: impl Fn(i32, i32) -> bool,
) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (px + dx, py + dy);
            // BAY-OWN: the replacement blocks are the Bay's own towns'.
            if (dx == 0 && dy == 0) || !in_bay(x, y) {
                continue;
            }
            if wants(x, y) {
                out.push((x, y));
            }
        }
    }
    out
}

/// The sweep's key: the client's held and taken counts and the first BLOCK_AHEAD_PIXELS queued pixels (a sweep with
/// the same key asks nothing again).
pub fn sweep_key(held: usize, taken: usize, queue: &[(i32, i32)]) -> String {
    let mut at = format!("{held}/{taken}");
    for (x, y) in queue.iter().take(BLOCK_AHEAD_PIXELS) {
        at.push_str(&format!(";{x},{y}"));
    }
    at
}

/// src/world/imperialCity.js IMPERIAL_SPAN and src/world/imperialBlocks.js NEAR_RING.
pub const IMPERIAL_SPAN: i32 = 25;
pub const NEAR_RING: i32 = 1;
/// The slices asked ahead reach this far past the city's edge.
pub const PREBUILD_REACH: i32 = (IMPERIAL_SPAN - 1) / 2 + NEAR_RING + 1;
/// A build asks the next NEED_AHEAD slices' pieces with its own.
pub const NEED_AHEAD: usize = 8;

/// A slice to build ahead: its index in the city's span and whether it is built near (the full blocks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slice {
    pub s: i32,
    pub near: bool,
}

/// `prebuildWanted`: the city's slices ring by ring about the player at (x, y), the city's centre at (px, py); near
/// first in a ring, then nearest, then by index. `heading` (a step's sign) also marks near the ring ahead.
pub fn prebuild_wanted(x: i32, y: i32, px: i32, py: i32, heading: Option<(i32, i32)>) -> Vec<Slice> {
    let r = (IMPERIAL_SPAN - 1) / 2;
    let (dx, dy) = (x - px + r, y - py + r);
    let (hx, hy) = heading.unwrap_or((0, 0));
    let ahead = |ox: i32, oy: i32| (hx != 0 || hy != 0) && (ox - hx).abs().max((oy - hy).abs()) <= NEAR_RING;
    let mut out = Vec::new();
    for ring in 0..=NEAR_RING + 1 {
        let mut here = Vec::new();
        for oy in -ring..=ring {
            for ox in -ring..=ring {
                if ox.abs().max(oy.abs()) != ring {
                    continue;
                }
                let (sx, sy) = (dx + ox, dy + oy);
                if sx >= 0 && sy >= 0 && sx < IMPERIAL_SPAN && sy < IMPERIAL_SPAN {
                    let near = ring <= NEAR_RING || ahead(ox, oy);
                    here.push((sy * IMPERIAL_SPAN + sx, near, ((ox * ox + oy * oy) as f64).sqrt()));
                }
            }
        }
        dfo_js::sort_by(&mut here, |a, b| match (b.1.cmp(&a.1), a.2 - b.2) {
            (std::cmp::Ordering::Equal, d) if d != 0.0 && !d.is_nan() => d,
            (std::cmp::Ordering::Equal, _) => f64::from(a.0.cmp(&b.0) as i8),
            (o, _) => f64::from(o as i8),
        });
        out.extend(here.into_iter().map(|(s, near, _)| Slice { s, near }));
    }
    out
}

/// A slice's piece key: `b:<block name>` or `m:<model id>` (src/world/imperialPrebuild.js sliceWork's kinds).
pub fn piece_key(block: Option<&str>, model: Option<u32>) -> String {
    match (block, model) {
        (Some(b), _) => format!("b:{b}"),
        (None, Some(m)) => format!("m:{m}"),
        (None, None) => String::new(),
    }
}

/// `firstReady`'s plan over the build queue: the first pixel whose slice's pieces are all to hand (moved to the
/// front), and the pieces owed by the next NEED_AHEAD owing pixels, those of pixels not yet built first. `owing(i)`
/// is the pieces pixel i still owes (empty: ready, or no slice there); `built(i)` whether it stands already.
pub fn first_ready(
    n: usize,
    owing: impl Fn(usize) -> Vec<String>,
    built: impl Fn(usize) -> bool,
) -> (Option<usize>, Vec<String>) {
    let (mut first, mut count) = (None, 0usize);
    let (mut holes, mut behind) = (Vec::new(), Vec::new());
    let mut i = 0;
    while i < n && (first.is_none() || count < NEED_AHEAD) {
        let owed = owing(i);
        if owed.is_empty() {
            first.get_or_insert(i);
        } else {
            count += 1;
            if count <= NEED_AHEAD {
                if built(i) {
                    behind.extend(owed);
                } else {
                    holes.extend(owed);
                }
            }
        }
        i += 1;
    }
    holes.extend(behind);
    (first, holes)
}

/// src/scenes/townScratch.js `recordFrameKey`: a record's frame's texture key, `record#frame`.
pub fn record_frame_key(record: i64, frame: i64) -> String {
    format!("{record}#{frame}")
}

/// src/scenes/townScratch.js `createPersonTextureKeys`: a person's picture's texture key, `archive_record#frame`, made once.
#[derive(Debug, Default)]
pub struct PersonTextureKeys(HashMap<(u32, u32, u32), String>);

impl PersonTextureKeys {
    pub fn key(&mut self, archive: u32, record: u32, frame: u32) -> &str {
        self.0.entry((archive, record, frame)).or_insert_with(|| format!("{archive}_{record}#{frame}"))
    }
}

/// src/scenes/frameKept.js `pixelsInto`: the built pixels with their grid distance squared from (x, y), in the map's order, into
/// a kept list (cleared, its storage kept).
pub fn pixels_into<P>(out: &mut Vec<(i64, P)>, built: impl Iterator<Item = ((i32, i32), P)>, x: i32, y: i32) {
    out.clear();
    out.extend(built.map(|((px, py), p)| {
        let (dx, dy) = ((px - x) as i64, (py - y) as i64);
        (dx * dx + dy * dy, p)
    }));
}

/// src/scenes/frameKept.js `bothInto`: `first` then `second` into a kept list.
pub fn both_into<T: Clone>(out: &mut Vec<T>, first: &[T], second: &[T]) {
    out.clear();
    out.extend_from_slice(first);
    out.extend_from_slice(second);
}
