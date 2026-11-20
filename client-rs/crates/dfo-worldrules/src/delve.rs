//! src/world/dungeon/delveSites.js: where a dungeon's Delve encounters stand. A disc of level floor with walls round it,
//! clear of the doors, the markers, the fires and the way in, chosen deepest first and spread apart, its kind drawn off
//! the dungeon's seed. Every client stands the same sites, so nothing of them rides the wire.
//!
//! The collider's answers come in through [`SiteProbe`] (`colliderSiteProbe` asks the scene's collider; the host
//! keeps it). A curated block's anchors come in as [`Anchor`]s (src/world/dungeon/curatedBlocks.js reads the shipped records). The
//! census tally the tools read is left out.
//!
//! CLIENT-DECIDES: src/world/dungeon/delveSites.js:336 `siteKinds` and :382 `delveSitePlan`: the Delve sites and their
//! kinds come from the client's layout and collider. Server: compute the plan from the layout (with a collider of its
//! own), or check a reported site against the layout.

use dfo_motor::jsmath::{self, floor, min};

use crate::js::{hash32, round};

/// One site law: the large rooms' ([`dsite`]) or the small rooms' ([`dsite_small`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SiteLaw {
    /// The disc of level, clear floor a site needs.
    pub r: f64,
    /// A floor this flat (its normal's y) or flatter.
    pub flat_ny: f64,
    /// Level to this on every ring.
    pub level_m: f64,
    /// The rings the floor is asked on, the last the disc's edge.
    pub rings: Vec<f64>,
    pub ceiling_m: f64,
    pub enclosed_m: f64,
    pub enclosed_rays: f64,
    /// The candidates' grid over a block.
    pub grid_m: f64,
    pub door_m: f64,
    pub enemy_m: f64,
    pub item_m: f64,
    pub start_m: f64,
    pub fire_m: f64,
    pub dry_m: f64,
    /// The height band that stands in for a storey.
    pub storey_m: f64,
    pub spacing_m: f64,
    pub per_blocks: f64,
    pub max: f64,
}

/// The large rooms' law.
pub fn dsite() -> SiteLaw {
    SiteLaw {
        r: 4.0,
        flat_ny: 0.99,
        level_m: 0.25,
        rings: vec![1.5, 3.0, 4.0],
        ceiling_m: 12.0,
        enclosed_m: 30.0,
        enclosed_rays: 4.0,
        grid_m: 4.0,
        door_m: 4.5,
        enemy_m: 2.0,
        item_m: 4.0,
        start_m: 20.0,
        fire_m: 12.0,
        dry_m: 0.5,
        storey_m: 6.0,
        spacing_m: 60.0,
        per_blocks: 2.0,
        max: 3.0,
    }
}

/// The small rooms' law: the second pass, a 3 m disc on a 2 m grid, nearer the doors, markers, way in and fires.
pub fn dsite_small() -> SiteLaw {
    SiteLaw {
        r: 3.0,
        rings: vec![1.5, 3.0],
        grid_m: 2.0,
        door_m: 3.5,
        item_m: 3.0,
        start_m: 12.0,
        fire_m: 8.0,
        ..dsite()
    }
}

/// One dungeon block's side in metres (src/world/rdbLayout.js RDB_SIDE).
pub const RDB_SIDE: f64 = 2048.0 * GLOBAL_SCALE;
/// The meshes' scale (src/world/meshReader.js).
const GLOBAL_SCALE: f64 = 0.025;
/// A block with no water (src/world/dungeon/dungeonFires.js).
const WATER_NONE: f64 = 10000.0;
/// How far under its storey a floor ray reaches (src/world/dungeon/dungeonFires.js DFIRE.floorM).
const DFIRE_FLOOR_M: f64 = 4.0;
/// The enemy markers' records, and the item markers' (src/world/dungeon/dungeonFires.js).
const ENEMY_MARKER_RECORDS: [f64; 2] = [15.0, 16.0];
const FIRE_MARKER_RECORDS: [f64; 5] = [10.0, 8.0, 19.0, 11.0, 18.0];
const FIXED_TREASURE_ARCHIVE: f64 = 216.0;
const SITE_SALT: f64 = 0x5d17 as f64;
/// A site keeps this clear over its floor: a body, and a hand over it.
const CLEAR_H: f64 = 2.5;

const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The eight bearings, in src/world/dungeon/dungeonFires.js ringOf's order.
const EIGHT: [[f64; 2]; 8] =
    [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [R2, R2], [R2, -R2], [-R2, R2], [-R2, -R2]];
/// The Litany's plates' bearings: four for a regular dungeon, five for an elite one.
const PLATES4: [[f64; 2]; 4] = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
const PLATES5: [[f64; 2]; 5] =
    [[0.0, 1.0], [0.951057, 0.309017], [0.587785, -0.809017], [-0.587785, -0.809017], [-0.951057, 0.309017]];
/// The plates' ring about a site's heart (src/net/delve/delveLaw.js).
pub const LITANY_RING_M: f64 = 2.5;

/// The kinds by name in their numbers' order, with their family (src/net/delve/delveLaw.js).
pub const DELVE_KINDS: [(&str, &str); 7] = [
    ("hold", "wave"),
    ("litany", "puzzle"),
    ("wellsprings", "wave"),
    ("vigil", "wave"),
    ("brazier", "puzzle"),
    ("weighing", "puzzle"),
    ("seals", "puzzle"),
];
/// The families a dungeon of two sites or more holds one of each.
pub const DELVE_FAMILIES: [&str; 2] = ["wave", "puzzle"];
/// The kinds whose vault stands at the heart.
pub const DELVE_HEART_VAULTS: [&str; 2] = ["litany", "seals"];

fn family_of(kind: &str) -> Option<&'static str> {
    DELVE_KINDS.iter().find(|k| k.0 == kind).map(|k| k.1)
}

type V3 = [f64; 3];

/// A layout marker: its place in the block, and its flat (`archive` none for an editor marker).
#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub archive: Option<f64>,
    pub record: f64,
}

/// What the site law reads of a block's layout.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlockLayout {
    pub castle_block: bool,
    pub water_level: Option<f64>,
    pub markers: Vec<Marker>,
    /// The start markers' places in the block.
    pub start_markers: Vec<V3>,
}

/// A block of a dungeon's layout.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Block {
    pub name: String,
    pub origin_x: f64,
    pub origin_z: f64,
    pub is_starting_block: bool,
    pub layout: Option<BlockLayout>,
}

fn is_border_block(name: &str) -> bool {
    name.starts_with(['B', 'b'])
}

fn block_water_y(lay: &BlockLayout) -> f64 {
    match lay.water_level {
        Some(w) if w.is_finite() && w != WATER_NONE => -w * GLOBAL_SCALE,
        _ => f64::NEG_INFINITY,
    }
}

fn is_palace_layout(blocks: &[Block]) -> bool {
    blocks.iter().any(|b| b.layout.as_ref().is_some_and(|l| l.castle_block))
}

/// The start marker the dungeon is entered at, in the dungeon's frame.
pub fn dungeon_start(blocks: &[Block]) -> Option<V3> {
    blocks.iter().filter(|b| b.is_starting_block).find_map(|b| {
        let m = b.layout.as_ref()?.start_markers.first()?;
        Some([m[0] + b.origin_x, m[1], m[2] + b.origin_z])
    })
}

fn marks(blocks: &[Block], keep: impl Fn(&Marker) -> bool) -> Vec<V3> {
    blocks
        .iter()
        .flat_map(|b| {
            b.layout
                .iter()
                .flat_map(|l| l.markers.iter())
                .filter(|m| keep(m))
                .map(|m| [m.x + b.origin_x, m.y, m.z + b.origin_z])
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Every enemy marker, in the dungeon's frame.
pub fn enemy_marks(blocks: &[Block]) -> Vec<V3> {
    marks(blocks, |m| m.archive.is_none() && ENEMY_MARKER_RECORDS.contains(&m.record))
}

/// Every start, enter, treasure, quest and fixed-treasure marker, in the dungeon's frame.
pub fn item_marks(blocks: &[Block]) -> Vec<V3> {
    marks(blocks, |m| {
        m.archive == Some(FIXED_TREASURE_ARCHIVE) || (m.archive.is_none() && FIRE_MARKER_RECORDS.contains(&m.record))
    })
}

fn d2(a: V3, b: V3) -> f64 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

fn flat2(a: V3, b: V3) -> f64 {
    let (x, z) = (a[0] - b[0], a[2] - b[2]);
    x * x + z * z
}

/// The distance squared with height counted twice.
fn deep(a: V3, b: V3) -> f64 {
    let (x, y, z) = (a[0] - b[0], 2.0 * (a[1] - b[1]), a[2] - b[2]);
    x * x + y * y + z * z
}

fn cm(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// A world box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBox {
    pub min: V3,
    pub max: V3,
}

/// Whether a world box reaches into the disc of radius `r` at `p` (its floor), up to 2.5 m over it.
pub fn box_meets_disc(b: &WorldBox, p: V3, r: f64) -> bool {
    if b.max[1] < p[1] - 0.25 || b.min[1] > p[1] + CLEAR_H {
        return false;
    }
    let dx = jsmath::max(jsmath::max(b.min[0] - p[0], 0.0), p[0] - b.max[0]);
    let dz = jsmath::max(jsmath::max(b.min[2] - p[2], 0.0), p[2] - b.max[2]);
    dx * dx + dz * dz < r * r
}

/// How many sites a layout stands: one for two non-border blocks, one to three; none in a palace.
pub fn delve_site_count(blocks: &[Block]) -> f64 {
    if is_palace_layout(blocks) {
        return 0.0;
    }
    let law = dsite();
    let n = blocks.iter().filter(|b| !is_border_block(&b.name)).count() as f64;
    jsmath::max(1.0, min(law.max, floor(n / law.per_blocks)))
}

/// A spot a site may stand on: its place, its block (layout order), whether that is the starting block, and the
/// block's water height (minus infinity for a dry block).
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub pos: V3,
    pub block: usize,
    pub start: bool,
    pub water: f64,
    /// The eight chest-height rays' walls (infinity where none), once the spot has landed.
    pub walls: Vec<f64>,
}

/// The candidates: a grid `grid_m` apart over every non-border block, at each storey its markers stand on, in layout
/// order (block, storey, row, column). A palace's castle block holds none.
pub fn site_candidates(blocks: &[Block], grid_m: f64) -> Vec<Candidate> {
    let law = dsite();
    let mut out = Vec::new();
    let n = floor(RDB_SIDE / grid_m);
    let pad = (RDB_SIDE - (n - 1.0) * grid_m) / 2.0;
    let steps = if n.is_finite() && n > 0.0 { n as usize } else { 0 };
    for (bi, b) in blocks.iter().enumerate() {
        let Some(lay) = &b.layout else { continue };
        if lay.castle_block || is_border_block(&b.name) {
            continue;
        }
        let water = block_water_y(lay);
        let mut ys: Vec<f64> = lay.markers.iter().filter(|m| m.archive.is_none()).map(|m| m.y).collect();
        dfo_js::sort_by(&mut ys, |a, c| a - c);
        if ys.is_empty() {
            ys.push(0.0);
        }
        let mut storeys: Vec<f64> = Vec::new();
        for y in ys {
            if storeys.last().is_none_or(|&s| y - s >= law.storey_m) {
                storeys.push(y);
            }
        }
        for y in storeys {
            for gz in 0..steps {
                for gx in 0..steps {
                    out.push(Candidate {
                        pos: [b.origin_x + pad + gx as f64 * grid_m, y, b.origin_z + pad + gz as f64 * grid_m],
                        block: bi,
                        start: b.is_starting_block,
                        water,
                        walls: Vec::new(),
                    });
                }
            }
        }
    }
    out
}

/// A floor the collider found: its height and its normal's y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    pub y: f64,
    pub ny: f64,
}

/// The collider's answers the site law asks.
pub trait SiteProbe {
    /// The floor under a point (within 4 m below, 1 m above), or none.
    fn floor(&self, p: V3) -> Option<Floor>;
    /// A room round `p` of radius `r` (no mover or door in the disc, a ceiling, walls round, the body fits): the eight
    /// rays' walls, or none.
    fn room(&self, p: V3, r: f64) -> Option<Vec<f64>>;
}

/// Whether the floor is level and flat round `pos` on every ring of `law` at the eight bearings (the outer ring
/// first), and on every piece's own spot: the tier's plates, the gates, the vault's four.
fn level_disc(probe: &dyn SiteProbe, pos: V3, law: &SiteLaw, tier: &str) -> bool {
    let flat = |x: f64, z: f64| {
        probe.floor([x, pos[1], z]).is_some_and(|g| g.ny > law.flat_ny && (g.y - pos[1]).abs() <= law.level_m)
    };
    for ring in law.rings.iter().rev() {
        if !EIGHT.iter().all(|[dx, dz]| flat(pos[0] + dx * ring, pos[2] + dz * ring)) {
            return false;
        }
    }
    let plates: &[[f64; 2]] = if tier == "elite" { &PLATES5 } else { &PLATES4 };
    if !plates.iter().all(|[dx, dz]| flat(pos[0] + dx * LITANY_RING_M, pos[2] + dz * LITANY_RING_M)) {
        return false;
    }
    let g = law.r - 0.5;
    let v = law.r - 0.6;
    EIGHT[4..].iter().all(|[dx, dz]| flat(pos[0] + dx * g, pos[2] + dz * g))
        && EIGHT[..4].iter().all(|[dx, dz]| flat(pos[0] + dx * v, pos[2] + dz * v))
}

/// What the landing rule keeps clear of, in the dungeon's frame.
#[derive(Default)]
pub struct Marks<'a> {
    pub doors: &'a [V3],
    pub enemies: &'a [V3],
    pub items: &'a [V3],
    pub fires: &'a [V3],
    pub start: Option<V3>,
}

/// Land and keep: each candidate on its floor where every rule of `law` holds (a flat floor, dry, clear of the doors,
/// the markers, the way in and the fires, level all round, a room round it), with the room's walls, in layout order.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN normal is no floor, as in the JS
pub fn land_delve_sites(
    cands: &[Candidate],
    probe: &dyn SiteProbe,
    m: &Marks,
    law: &SiteLaw,
    tier: &str,
) -> Vec<Candidate> {
    let storey_clear = |list: &[V3], pos: V3, d: f64| {
        list.iter().all(|q| flat2(*q, pos) >= d * d || (q[1] - pos[1]).abs() >= law.storey_m)
    };
    let mut out = Vec::new();
    for c in cands {
        let at = c.pos;
        let Some(f) = probe.floor(at) else { continue };
        if !f.y.is_finite() || !(f.ny > law.flat_ny) {
            continue;
        }
        let pos = [at[0], f.y, at[2]];
        if pos[1] < c.water + law.dry_m
            || m.doors.iter().any(|d| d2(*d, pos) < law.door_m * law.door_m)
            || !storey_clear(m.enemies, pos, law.enemy_m)
            || !storey_clear(m.items, pos, law.item_m)
            || m.start.is_some_and(|s| d2(s, pos) < law.start_m * law.start_m)
            || m.fires.iter().any(|q| d2(*q, pos) < law.fire_m * law.fire_m)
            || !level_disc(probe, pos, law, tier)
        {
            continue;
        }
        let Some(walls) = probe.room(pos, law.r) else { continue };
        out.push(Candidate { pos, walls, ..c.clone() });
    }
    out
}

/// The choice: the deepest first (farthest from the way in, height counted twice) where nothing stands yet, then the
/// farthest spread 60 m from every site and every `taken` spot, a storey with none served first; every tie by the
/// dungeon's seed. Answers up to `count`, in order.
pub fn choose_sites(valid: &[Candidate], seed: f64, start: Option<V3>, count: f64, taken: &[V3]) -> Vec<Candidate> {
    let spacing = dsite().spacing_m;
    let storey = dsite().storey_m;
    let mut pool: Vec<(Candidate, u32)> =
        valid.iter().enumerate().map(|(i, c)| (c.clone(), hash32(&[seed, i as f64, SITE_SALT]))).collect();
    let mut chosen: Vec<Candidate> = Vec::new();
    if pool.is_empty() || count <= 0.0 {
        return chosen;
    }
    let better = |a: u32, b: u32, sa: f64, sb: f64| if sa != sb { sa > sb } else { a < b };
    let best_by = |pool: &[(Candidate, u32)], idx: &[usize], score: &dyn Fn(&Candidate) -> f64| {
        let mut best: Option<usize> = None;
        for &i in idx {
            best = match best {
                Some(b) if !better(pool[i].1, pool[b].1, score(&pool[i].0), score(&pool[b].0)) => Some(b),
                _ => Some(i),
            };
        }
        best
    };
    let from = start.unwrap_or(pool[0].0.pos);
    if taken.is_empty() {
        let all: Vec<usize> = (0..pool.len()).collect();
        if let Some(i) = best_by(&pool, &all, &|c| deep(c.pos, from)) {
            chosen.push(pool.remove(i).0);
        }
    }
    let band = |p: V3| floor(p[1] / storey);
    while (chosen.len() as f64) < count {
        let near: Vec<V3> = taken.iter().copied().chain(chosen.iter().map(|q| q.pos)).collect();
        let open: Vec<usize> =
            (0..pool.len()).filter(|&i| near.iter().all(|q| d2(*q, pool[i].0.pos) >= spacing * spacing)).collect();
        if open.is_empty() {
            break;
        }
        let lit: Vec<f64> = near.iter().map(|q| band(*q)).collect();
        let has = |b: f64| lit.iter().any(|&l| l == b || (l.is_nan() && b.is_nan()));
        let unserved: Vec<usize> = open.iter().copied().filter(|&i| !has(band(pool[i].0.pos))).collect();
        let score = |c: &Candidate| near.iter().fold(f64::INFINITY, |s, q| min(s, d2(*q, c.pos)));
        let from_list = if unserved.is_empty() { &open } else { &unserved };
        match best_by(&pool, from_list, &score) {
            Some(i) => chosen.push(pool.remove(i).0),
            None => break,
        }
    }
    chosen
}

/// The kinds: drawn off the seed, a site at a time, from `kinds` (the ones built); two sites or more hold one of each
/// family where both are offered. `first` are the kinds already stood, which the draw goes on from.
pub fn site_kinds(count: usize, seed: f64, kinds: &[&str], first: &[String]) -> Vec<String> {
    let pool: Vec<&str> = DELVE_KINDS.iter().map(|k| k.0).filter(|k| kinds.contains(k)).collect();
    if pool.is_empty() {
        return first.iter().take(count).cloned().collect();
    }
    let fam: Vec<&str> =
        DELVE_FAMILIES.iter().copied().filter(|f| pool.iter().any(|k| family_of(k) == Some(f))).collect();
    let mut out: Vec<String> = first.to_vec();
    for i in out.len()..count {
        let h = hash32(&[seed, i as f64, SITE_SALT + 1.0]);
        let mut f = fam[h as usize % fam.len()];
        if i == 1 && fam.len() > 1 {
            let f0 = family_of(&out[0]);
            if let Some(x) = fam.iter().find(|x| Some(**x) != f0) {
                f = x;
            }
        }
        let of: Vec<&str> = pool.iter().copied().filter(|k| family_of(k) == Some(f)).collect();
        out.push(of[(h >> 8) as usize % of.len()].to_string());
    }
    out
}

/// The vault's spot: a Litany's or the seals' at its heart; every other kind's toward the nearest wall of the four
/// axis bearings (the first on a tie), the disc less 0.6 m out. The walls are compared to the centimetre.
pub fn vault_spot(pos: V3, walls: &[f64], r: f64, kind: &str) -> V3 {
    if DELVE_HEART_VAULTS.contains(&kind) {
        return [cm(pos[0]), cm(pos[1]), cm(pos[2])];
    }
    let wall = |k: usize| cm(walls.get(k).copied().unwrap_or(f64::NAN));
    let mut j = 0;
    for k in 1..4 {
        if wall(k) < wall(j) {
            j = k;
        }
    }
    let g = r - 0.6;
    [cm(pos[0] + EIGHT[j][0] * g), cm(pos[1]), cm(pos[2] + EIGHT[j][1] * g)]
}

/// Whether a candidate is certainly within 60 m of a site taken, wherever its floor lands (4 m under its storey), so
/// the choice would never take it.
pub fn too_near_taken(pos: V3, taken: &[V3]) -> bool {
    let s = dsite().spacing_m * dsite().spacing_m;
    taken.iter().any(|q| {
        let dx = pos[0] - q[0];
        let dz = pos[2] - q[2];
        let dy = (pos[1] - q[1]).abs() + DFIRE_FLOOR_M;
        dx * dx + dz * dz + dy * dy < s
    })
}

/// A curated block's encounter, as designed: its kind, heart, disc and vault.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub kind: String,
    pub at: V3,
    pub r: f64,
    pub vault: V3,
}

/// A site as src/net/delve/delveLaw.js reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub i: usize,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
    pub tier: String,
    pub vault: V3,
}

/// The plan: the sites, and the census's counts.
#[derive(Debug, Clone, PartialEq)]
pub struct SitePlan {
    pub sites: Vec<Site>,
    pub candidates: usize,
    pub valid: usize,
    pub small: usize,
    pub anchored: usize,
}

/// What the whole law reads: the layout, the collider, its doors and fires, the dungeon's seed and tier, the kinds
/// built, whether it stands none, and a curated block's anchors.
pub struct PlanInput<'a> {
    pub blocks: &'a [Block],
    pub probe: &'a dyn SiteProbe,
    pub doors: &'a [V3],
    pub fires: &'a [V3],
    pub seed: f64,
    pub tier: &'a str,
    pub kinds: &'a [&'a str],
    pub none: bool,
    pub anchors: &'a [Anchor],
}

/// The whole law: a curated block's anchors first (those a fire or the way in crowds give way), then the large rooms,
/// then the small ones for what they leave short; each site's kind and vault.
pub fn delve_site_plan(p: &PlanInput) -> SitePlan {
    let (big, small_law) = (dsite(), dsite_small());
    let start = dungeon_start(p.blocks);
    let law_of = |a: &Anchor| if a.r == big.r { &big } else { &small_law };
    let fixed: Vec<&Anchor> = if p.none {
        Vec::new()
    } else {
        p.anchors
            .iter()
            .filter(|a| {
                let l = law_of(a);
                p.kinds.contains(&a.kind.as_str())
                    && p.fires.iter().all(|q| d2(*q, a.at) >= l.fire_m * l.fire_m)
                    && start.is_none_or(|s| d2(s, a.at) >= l.start_m * l.start_m)
            })
            .collect()
    };
    let count = if p.none { 0.0 } else { jsmath::max(0.0, delve_site_count(p.blocks) - fixed.len() as f64) };
    let cands = site_candidates(p.blocks, big.grid_m);
    if count <= 0.0 && fixed.is_empty() {
        return SitePlan { sites: Vec::new(), candidates: cands.len(), valid: 0, small: 0, anchored: 0 };
    }
    let (enemies, items) = (enemy_marks(p.blocks), item_marks(p.blocks));
    let marks = Marks { doors: p.doors, enemies: &enemies, items: &items, fires: p.fires, start };
    let held: Vec<V3> = fixed.iter().map(|a| a.at).collect();
    let valid: Vec<Candidate> = if count > 0.0 {
        land_delve_sites(&cands, p.probe, &marks, &big, p.tier)
            .into_iter()
            .filter(|c| !too_near_taken(c.pos, &held))
            .collect()
    } else {
        Vec::new()
    };
    let large: Vec<(Candidate, f64)> =
        choose_sites(&valid, p.seed, start, count, &held).into_iter().map(|c| (c, big.r)).collect();
    let mut small: Vec<(Candidate, f64)> = Vec::new();
    if (large.len() as f64) < count {
        let taken: Vec<V3> = held.iter().copied().chain(large.iter().map(|(c, _)| c.pos)).collect();
        let cands2: Vec<Candidate> = site_candidates(p.blocks, small_law.grid_m)
            .into_iter()
            .filter(|c| !too_near_taken(c.pos, &taken))
            .collect();
        let spots = land_delve_sites(&cands2, p.probe, &marks, &small_law, p.tier);
        small = choose_sites(&spots, p.seed, start, count - large.len() as f64, &taken)
            .into_iter()
            .map(|c| (c, small_law.r))
            .collect();
    }
    let small_n = small.len();
    let chosen: Vec<(Candidate, f64)> = large.into_iter().chain(small).collect();
    let first: Vec<String> = fixed.iter().map(|a| a.kind.clone()).collect();
    let kind_of = site_kinds(fixed.len() + chosen.len(), p.seed, p.kinds, &first);
    let kind = |i: usize| kind_of.get(i).cloned().unwrap_or_default();
    let mut sites: Vec<Site> = fixed
        .iter()
        .enumerate()
        .map(|(i, a)| Site {
            i,
            kind: a.kind.clone(),
            x: cm(a.at[0]),
            y: cm(a.at[1]),
            z: cm(a.at[2]),
            r: a.r,
            tier: p.tier.to_string(),
            vault: a.vault.map(cm),
        })
        .collect();
    for (k, (c, r)) in chosen.iter().enumerate() {
        let i = fixed.len() + k;
        sites.push(Site {
            i,
            kind: kind(i),
            x: cm(c.pos[0]),
            y: cm(c.pos[1]),
            z: cm(c.pos[2]),
            r: *r,
            tier: p.tier.to_string(),
            vault: vault_spot(c.pos, &c.walls, *r, &kind(i)),
        });
    }
    SitePlan { sites, candidates: cands.len(), valid: valid.len(), small: small_n, anchored: fixed.len() }
}
