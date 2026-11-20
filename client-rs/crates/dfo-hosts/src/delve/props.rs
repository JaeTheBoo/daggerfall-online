//! The pieces a delve's site stands (src/scenes/delve/delveProps.js): the Court's crystals at a room's size for the sources, the seals
//! and the Vigil's relic, tinted by kind; the flames on the braziers, at the heart and lying where one fell; the
//! weights at home, on a plate or on the floor. Daggerfall's own models stand under them: a pedestal under each
//! brazier, a boulder for each weight, the camp fire's flame. Pure: dfo-render draws the lists.

use super::{dp, DelveLook};
use dfo_events::delve::law::{
    brazier_spots, seal_spots, spring_count, spring_spots, weigh_plates, weight_spots, DelveSite, VIGIL_LIGHT,
};

/// `DELVE_PEDESTAL_MODEL`, `DELVE_WEIGHT_MODEL`: Daggerfall's pedestal (PED) and boulder (ST1).
pub const DELVE_PEDESTAL_MODEL: u32 = 74237;
pub const DELVE_WEIGHT_MODEL: u32 = 60512;
/// `DELVE_PEDESTAL_TOP`: the pedestal's top over the floor (m), where a lit brazier's flame stands.
pub const DELVE_PEDESTAL_TOP: f64 = 0.9;
/// `DELVE_CRYSTAL_SCALE`: a crystal's size against the Court's.
pub const SCALE_SOURCE: f64 = 0.42;
pub const SCALE_SEAL: f64 = 0.4;
pub const SCALE_RELIC: f64 = 0.32;
/// src/render/courtCrystals.js CRYSTAL_GROW_MS and CRYSTAL_SHATTER_MS.
pub const CRYSTAL_GROW_MS: f64 = 1400.0;
pub const CRYSTAL_SHATTER_MS: f64 = 900.0;

/// `DELVE_CRYSTAL_COLORS`: a tomb's bone-violet, a pool's cold green, an altar's ember red, a seal's violet, the
/// relic's gold. Any other name is the altar's.
pub fn crystal_color(look: &str) -> [f64; 3] {
    match look {
        "tomb" => [0.78, 0.7, 1.0],
        "pool" => [0.35, 0.95, 0.8],
        "seal" => [0.62, 0.42, 1.0],
        "relic" => [1.0, 0.82, 0.38],
        _ => [1.0, 0.38, 0.22],
    }
}

/// `sourceLook`: the sources' look by the dungeon's type (src/formats/mapsFile.js DUNGEON_TYPES): a cracked tomb where the dead
/// lie, a pool in a cave, else a broken altar.
pub fn source_look(dungeon_type: i64) -> &'static str {
    match dungeon_type {
        0 | 4 | 8 | 18 => "tomb",
        5 | 6 | 10 | 12 | 14 | 16 | 17 => "pool",
        _ => "altar",
    }
}

/// One crystal of the pass (src/render/courtCrystals.js's shape): where it stands, its turn and seed, how far it has grown, when
/// it broke (s ago, -1 whole), its health share, its tint and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crystal {
    pub at: [f64; 3],
    pub yaw: f64,
    pub seed: f64,
    pub grow: f64,
    pub broke: f64,
    pub hp: f64,
    pub color: [f64; 3],
    pub scale: f64,
}

fn crystal(at: [f64; 3], seed: f64, grow: f64, broke: f64, hp: f64, color: [f64; 3], scale: f64) -> Crystal {
    Crystal { at, yaw: seed * 1.7, seed, grow, broke, hp, color, scale }
}

/// What a site's crystals read besides its ledger: the sources' look, the dungeon's seed, the clock `s` (s), each
/// piece's moment of breaking `broke` (s, by index; NaN: whole), when the seals last rose, and whether the site is won.
#[derive(Clone, Debug, PartialEq)]
pub struct CrystalClock<'a> {
    pub look: &'a str,
    pub seed: f64,
    pub s: f64,
    pub broke: &'a [f64],
    pub rose: f64,
    pub won: bool,
}

impl Default for CrystalClock<'_> {
    fn default() -> Self {
        CrystalClock { look: "altar", seed: 0.0, s: 0.0, broke: &[], rose: 0.0, won: false }
    }
}

/// `pieceCrystals`: a site's crystals now, `view` its ledger (None: not started). A Wellsprings' sources stand from
/// the first, whole until they pour; the relic stands with its light; the seals only while they stand. A broken piece
/// shows while it shatters.
pub fn piece_crystals(site: &DelveSite, view: Option<&DelveLook>, c: &CrystalClock) -> Vec<Crystal> {
    let mut out = Vec::new();
    let gone = |j: usize| c.broke.get(j).filter(|b| b.is_finite()).map_or(-1.0, |b| c.s - b);
    let shattering = |j: usize| gone(j) >= 0.0 && gone(j) < CRYSTAL_SHATTER_MS / 1000.0;
    let share = |v: &DelveLook, j: usize| {
        if v.hx > 0.0 {
            v.hp.get(j).copied().unwrap_or(0.0).max(0.0) / v.hx
        } else {
            0.0
        }
    };
    if site.kind == "wellsprings" && !c.won {
        let k = view.map(|v| v.k).filter(|&k| k != 0.0 && !k.is_nan()).unwrap_or_else(|| spring_count(c.seed, site.i));
        let pouring = view.filter(|v| v.p == dp("spring") || v.p == dp("captain"));
        for (j, p) in spring_spots(site, k).into_iter().enumerate() {
            let hp = pouring.map_or(1.0, |v| share(v, j));
            if pouring.is_some() && hp <= 0.0 && !shattering(j) {
                continue;
            }
            let broke = if pouring.is_some() && hp <= 0.0 { gone(j) } else { -1.0 };
            let seed = site.i * 7.0 + j as f64;
            out.push(crystal(p, seed, 1.0, broke, hp.max(0.05), crystal_color(c.look), SCALE_SOURCE));
        }
    } else if site.kind == "vigil" && !c.won {
        let lt = view.filter(|v| v.p != dp("idle")).map_or(1.0, |v| v.lt.unwrap_or(VIGIL_LIGHT) / VIGIL_LIGHT);
        let at = [site.x, site.y, site.z];
        out.push(crystal(at, site.i * 7.0, 1.0, -1.0, lt.max(0.05), crystal_color("relic"), SCALE_RELIC));
    } else if let Some(v) = view.filter(|v| site.kind == "seals" && (v.p == dp("work") || v.p == dp("sunk"))) {
        let grow = (((c.s - c.rose) * 1000.0) / CRYSTAL_GROW_MS).clamp(0.0, 1.0);
        for (j, p) in seal_spots(site, v.k).into_iter().enumerate() {
            let hp = if v.p == dp("work") { share(v, j) } else { 0.0 };
            if hp <= 0.0 && !shattering(j) {
                continue;
            }
            let broke = if hp <= 0.0 { gone(j) } else { -1.0 };
            let seed = site.i * 7.0 + j as f64;
            out.push(crystal(p, seed, grow, broke, hp.max(0.05), crystal_color("seal"), SCALE_SEAL));
        }
    }
    out
}

/// src/net/delve/delveLaw.js FLAME: the heart's, carried, lying.
const FLAME_HEART: f64 = 0.0;
const FLAME_LYING: f64 = 2.0;
/// src/net/delve/delveLaw.js WEIGHT: carried, on a plate, on the floor.
const WEIGHT_CARRIED: f64 = 1.0;
const WEIGHT_PLATE: f64 = 2.0;
const WEIGHT_FLOOR: f64 = 3.0;

/// `siteFlames`: where each of a site's flames stands now (its foot), by key: each lit brazier's (`b<j>`) on its
/// pedestal, the heart's while the flame is there, one lying where it fell. A carried flame is its carrier's to show.
pub fn site_flames(site: &DelveSite, view: Option<&DelveLook>, won: bool) -> Vec<(String, [f64; 3])> {
    let mut out = Vec::new();
    if site.kind != "brazier" {
        return out;
    }
    let k = view.map(|v| v.k).filter(|&k| k != 0.0 && !k.is_nan()).unwrap_or(3.0);
    let lit = view.map_or(0, |v| v.lb);
    for (j, b) in brazier_spots(site, k).into_iter().enumerate() {
        if won || lit & (1 << j) != 0 {
            out.push((format!("b{j}"), [b[0], b[1] + DELVE_PEDESTAL_TOP, b[2]]));
        }
    }
    if won {
        return out;
    }
    match view {
        Some(v) if v.p != dp("idle") && v.fl != Some(FLAME_HEART) && v.p == dp("work") => {
            if let (true, Some(fx)) = (v.fl == Some(FLAME_LYING), v.fx) {
                out.push(("lying".into(), fx));
            }
        }
        _ => out.push(("heart".into(), [site.x, site.y, site.z])),
    }
    out
}

/// `weightPlaces`: where each weight lies now, by index, or None while carried (its carrier's to show).
pub fn weight_places(site: &DelveSite, view: Option<&DelveLook>) -> Vec<Option<[f64; 3]>> {
    let plates = weigh_plates(site);
    weight_spots(site)
        .into_iter()
        .enumerate()
        .map(|(j, home)| match view.and_then(|v| v.wt.get(j)) {
            Some(t) if t.s == WEIGHT_CARRIED => None,
            Some(t) if t.s == WEIGHT_PLATE && t.p >= 0.0 && (t.p as usize) < plates.len() && t.p.fract() == 0.0 => {
                Some(plates[t.p as usize])
            }
            Some(t) if t.s == WEIGHT_FLOOR => Some([t.x, t.y, t.z]),
            _ => Some(home),
        })
        .collect()
}
