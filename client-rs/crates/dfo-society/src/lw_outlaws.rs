//! The outlaws (`src/systems/livingWorld/outlaws.js`): the road's trouble with a face and a home. A region (an area
//! past the Bay) keeps a band or a few, each at a hideout off the road between two of its towns; a band holds it for
//! a generation till the dice rout it (or the character does), and its people, name and take are drawn off its key.
//!
//! CLIENT-DECIDES: the hold-up (`bandTrouble`, src/systems/livingWorld/outlaws.js:334) and the band's take (`takeOf`, src/systems/livingWorld/outlaws.js:360: the
//! chest's gold and goods count) are rolled on the client; the game server rolls the chest's own pieces.

use crate::lw_caravan_door::{caravan_quality, purse_of};
use crate::lw_day_plan::DAY_MIN;
use crate::lw_seed::{lw_rng, lw_seed, pick_of, roll_int, text_seed};
use crate::lw_trips::{Town, Trip, NATIVE_PIXEL, WORLD_PIXEL_SPAN};
use crate::lw_ways::WayPlan;
use crate::town_js::{order, text_order, u32_of};
use crate::town_tables::{mobile as m, FEMALE, MALE};
use dfo_sheet::js::{max, min, round};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A region keeps a band for every `BAND_TOWNS_PER` of its towns, and one more, to `BANDS_MAX`.
pub const BAND_TOWNS_PER: f64 = 40.0;
pub const BANDS_MAX: f64 = 4.0;
/// A band's leg runs between two towns this far apart (map pixels), each of this size.
pub const BAND_LEG_PX: [f64; 2] = [3.0, 14.0];
pub const BAND_TOWN_BLOCKS: i32 = 4;
/// A hideout stands this far off its road (map pixels).
pub const HIDEOUT_OFF_PX: [f64; 2] = [1.0, 2.0];
/// A trip's trouble within this of a hideout may be the band's, in this share.
pub const OUTLAW_REACH_PX: f64 = 2.0;
pub const BAND_SHARE: f64 = 0.6;
/// An era's days, a rout's chance in it (patrolled, wild), and the days a hideout stands empty after.
pub const BAND_ERA_DAYS: f64 = 60.0;
pub const ROUT_CHANCE: [f64; 2] = [0.45, 0.15];
pub const BAND_VACANT_DAYS: f64 = 20.0;
/// A city this big keeps a court, and patrols.
pub const COURT_BLOCKS: i32 = 16;
/// A band's people: how many.
pub const BAND_SIZE: [f64; 2] = [4.0, 8.0];
/// Their classes.
pub const OUTLAW_CLASSES: [i32; 6] = [m::THIEF, m::ROGUE, m::BURGLAR, m::NIGHTBLADE, m::BARBARIAN, m::ARCHER];
/// The chest holds this many days' take; each robbery a share of a purse (or `ROB_GOLD`) and its goods.
pub const TAKE_DAYS: f64 = 14.0;
pub const TAKE_PURSE_SHARE: f64 = 0.25;
pub const ROB_GOLD: f64 = 40.0;
pub const TAKE_GOODS: f64 = 2.0;
pub const TAKE_GOODS_MAX: f64 = 16.0;
/// A band's name's words.
pub const BAND_WORDS: [&str; 12] =
    ["Black", "Red", "Grey", "Iron", "Broken", "Hollow", "Night", "Ash", "Bitter", "Crooked", "Silent", "Hanged"];
pub const BAND_NOUNS: [&str; 10] =
    ["Hand", "Wolves", "Knives", "Crows", "Company", "Brothers", "Hounds", "Blades", "Ravens", "Fangs"];
const HIDE: f64 = 0x68696465u32 as f64;
const BAND: f64 = 0x62616e64u32 as f64;
const ROUT: f64 = 0x726f7574u32 as f64;

/// src/world/worldWide/worldGrid.js: the Bay's areas (its regions), a district's side and the areas past the Bay.
pub const BAY_AREA_COUNT: f64 = 62.0;
pub const DISTRICT_PX: f64 = 96.0;
const THEATRE_SLOTS: f64 = 16.0;
/// `DISTRICTS_ACROSS`: districts across the world's grid, each way.
pub const DISTRICTS_ACROSS: f64 = 171.0;
pub const AREA_COUNT: f64 = BAY_AREA_COUNT + THEATRE_SLOTS * DISTRICTS_ACROSS * DISTRICTS_ACROSS;
/// The Iliac Bay's theatre, and its map (src/world/tamriel/tamrielFrame.js `BAY_W`, `BAY_H`).
pub const BAY_THEATRE: f64 = 0.0;
pub const BAY_W: f64 = 1000.0;
pub const BAY_H: f64 = 500.0;

fn is_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// `isBayArea(a)`.
pub fn is_bay_area(a: f64) -> bool {
    is_int(a) && a >= 0.0 && a < BAY_AREA_COUNT
}

/// `theatreOfArea(a)`: 0 the Bay's, 1..9 a province's, -1 none.
pub fn theatre_of_area(a: f64) -> f64 {
    if !is_int(a) || a < 0.0 || a >= AREA_COUNT {
        -1.0
    } else if a < BAY_AREA_COUNT {
        BAY_THEATRE
    } else {
        ((a - BAY_AREA_COUNT) % THEATRE_SLOTS) + 1.0
    }
}

/// `inWorldGrid(px, py)`.
pub fn in_world_grid(px: f64, py: f64) -> bool {
    is_int(px) && is_int(py) && px.abs() < WORLD_PIXEL_SPAN && py.abs() < WORLD_PIXEL_SPAN
}

/// src/world/tamriel/tamrielFrame.js `inBay(x, y)`.
pub fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < BAY_W && y < BAY_H
}

/// What the hideouts ask of the host: an area's towns, the ways between them, the towns near a pixel, the ground,
/// whether the area's land is still being laid, and the province a pixel past the Bay stands in.
pub trait OutlawWorld {
    fn towns_in(&self, area: f64) -> Vec<Rc<Town>>;
    /// `None` while asked, `Some(None)` for no way.
    fn route_of(&self, a: &Town, b: &Town) -> Option<Option<WayPlan>>;
    fn towns_near(&self, px: f64, py: f64, r: f64) -> Vec<Rc<Town>>;
    /// The ground at a native point; `None` when the host reads none.
    fn dry_at(&self, _nx: f64, _nz: f64) -> Option<bool> {
        None
    }
    fn waiting_area(&self, _area: f64) -> bool {
        false
    }
    /// src/world/worldWide/worldGrid.js `theatreAt(px, py)` (the provinces' picture: game data).
    fn theatre_at(&self, px: f64, py: f64) -> f64;
}

/// The names a band's people bear (src/characters/personNames.js over the name banks: game data).
pub trait OutlawNames {
    /// src/characters/areaNameBank.js `nameBankOfArea(area)`.
    fn name_bank_of_area(&self, area: f64) -> i32;
    /// src/characters/personNames.js `seededPersonName(seed, bank, gender, { region })`.
    fn person_name(&self, seed: u32, bank: i32, gender: i32, region: f64) -> String;
}

/// A band's place: `x`/`z` native, `a`/`b` its leg's towns' map ids, `top` its area's greatest town's blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct Hideout {
    pub key: String,
    pub area: f64,
    pub i: f64,
    pub px: f64,
    pub py: f64,
    pub x: f64,
    pub z: f64,
    pub a: f64,
    pub b: f64,
    pub patrolled: bool,
    pub top: f64,
}

/// One of a band.
#[derive(Clone, Debug, PartialEq)]
pub struct Outlaw {
    pub id: String,
    pub name: String,
    pub cls: i32,
    pub level: f64,
    pub gender: i32,
    pub sex: &'static str,
}

/// A band at its hideout: its key, generation, heir, the minute it formed, its name, level and people.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub key: String,
    pub hideout: Hideout,
    pub gen: f64,
    pub heir: f64,
    pub formed_t: f64,
    pub name: String,
    pub level: f64,
    pub people: Vec<Outlaw>,
}

/// A band's trouble on the road: the band, its foes (classes) and their level.
#[derive(Clone, Debug, PartialEq)]
pub struct BandTrouble {
    pub band: Band,
    pub foes: Vec<f64>,
    pub level: f64,
}

/// `bandCount(n)`: how many bands a region of `n` towns keeps.
pub fn band_count(n: f64) -> f64 {
    if n > 1.0 {
        min(BANDS_MAX, 1.0 + (n / BAND_TOWNS_PER).floor())
    } else {
        0.0
    }
}

/// `pixelNative(px, py)`: a map pixel's centre, native.
pub fn pixel_native(px: f64, py: f64) -> (f64, f64) {
    (px * NATIVE_PIXEL + NATIVE_PIXEL / 2.0, (499.0 - py) * NATIVE_PIXEL + NATIVE_PIXEL / 2.0)
}

fn cheb(a: &Town, b: &Town) -> f64 {
    max(
        (a.px.unwrap_or(f64::NAN) - b.px.unwrap_or(f64::NAN)).abs(),
        (a.py.unwrap_or(f64::NAN) - b.py.unwrap_or(f64::NAN)).abs(),
    )
}

/// `hideoutsOf(area, world)`: an area's hideouts, or `None` while a road one needs is not planned yet.
pub fn hideouts_of(area: f64, world: &dyn OutlawWorld) -> Option<Vec<Hideout>> {
    if world.waiting_area(area) {
        return None;
    }
    let mut towns = world.towns_in(area);
    dfo_js::sort_by(&mut towns, |p, q| (order(p.map_id - q.map_id)) as i8 as f64);
    let n = band_count(towns.len() as f64);
    if n == 0.0 {
        return Some(Vec::new());
    }
    let big: Vec<&Rc<Town>> = towns.iter().filter(|t| t.block_count() >= BAND_TOWN_BLOCKS).collect();
    let mut legs: Vec<(&Rc<Town>, &Rc<Town>)> = Vec::new();
    for i in 0..big.len() {
        for j in i + 1..big.len() {
            let d = cheb(big[i], big[j]);
            if d >= BAND_LEG_PX[0] && d <= BAND_LEG_PX[1] {
                legs.push((big[i], big[j]));
            }
        }
    }
    if legs.is_empty() {
        return Some(Vec::new());
    }
    let top = towns.iter().fold(f64::NEG_INFINITY, |a, t| max(a, f64::from(t.block_count())));
    let patrolled = top >= f64::from(COURT_BLOCKS);
    let ua = f64::from(u32_of(area));
    let theatre = if is_bay_area(area) { BAY_THEATRE } else { theatre_of_area(area) };
    let mut out = Vec::new();
    let mut taken = HashSet::new();
    let mut i = 0.0;
    while i < min(n, legs.len() as f64) {
        let mut k = lw_seed(&[ua, i, HIDE]) as usize % legs.len();
        while taken.contains(&k) {
            k = (k + 1) % legs.len();
        }
        taken.insert(k);
        let (a, b) = legs[k];
        let plan = world.route_of(a, b)?;
        let at = plan
            .filter(|p| !p.pixels.is_empty())
            .and_then(|p| hideout_off(&p.pixels, lw_seed(&[ua, i, HIDE, 1.0]), world, theatre));
        if let Some((px, py)) = at {
            let (x, z) = pixel_native(px, py);
            out.push(Hideout {
                key: format!("O{}.{}", u32_of(area), i),
                area: ua,
                i,
                px,
                py,
                x,
                z,
                a: a.map_id,
                b: b.map_id,
                patrolled,
                top,
            });
        }
        i += 1.0;
    }
    Some(out)
}

/// A point off the middle of a road's pixels, to the seed's side: dry, on no town, in the band's own theatre.
fn hideout_off(pixels: &[[i64; 2]], seed: u32, world: &dyn OutlawWorld, theatre: f64) -> Option<(f64, f64)> {
    let len = pixels.len() as i64;
    let mid = len / 2;
    let off = HIDEOUT_OFF_PX[(seed % 2) as usize];
    let side = if (seed >> 1) % 2 == 1 { 1.0 } else { -1.0 };
    for shift in [0, 1, -1, 2, -2] {
        let mi = (mid + shift).clamp(0, len - 1) as usize;
        let p = pixels[mi];
        let q = pixels[(mi + 1).min(len as usize - 1)];
        let o = pixels[mi.saturating_sub(1)];
        let dx = (q[0] - o[0]).signum() as f64;
        let dy = (q[1] - o[1]).signum() as f64;
        let perp = if dx != 0.0 || dy != 0.0 { (-dy, dx) } else { (1.0, 0.0) };
        for d in [off, HIDEOUT_OFF_PX[0] + HIDEOUT_OFF_PX[1] - off] {
            for s in [side, -side] {
                let px = p[0] as f64 + perp.0 * d * s;
                let py = p[1] as f64 + perp.1 * d * s;
                let outside = if theatre == BAY_THEATRE {
                    !in_bay(px, py)
                } else {
                    !in_world_grid(px, py) || world.theatre_at(px, py) != theatre
                };
                if outside || !world.towns_near(px, py, 0.0).is_empty() {
                    continue;
                }
                let (cx, cz) = pixel_native(px, py);
                if world.dry_at(cx, cz) == Some(false) {
                    continue;
                }
                return Some((px, py));
            }
        }
    }
    None
}

/// `routOfEra(h, e)`: the dice's rout minute of an era, or none.
pub fn rout_of_era(h: &Hideout, e: f64) -> Option<f64> {
    let mut rng = lw_rng(&[f64::from(text_seed(&h.key)), ROUT, e]);
    if rng.next_f64() >= (if h.patrolled { ROUT_CHANCE[0] } else { ROUT_CHANCE[1] }) {
        return None;
    }
    let era = BAND_ERA_DAYS * DAY_MIN;
    Some(e * era + era * (0.1 + 0.8 * rng.next_f64()))
}

/// The dice's generation at a minute: the routs done, the minute the standing band formed, and whether the hideout
/// stands empty now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gen {
    pub gen: f64,
    pub formed_t: f64,
    pub vacant: bool,
}

/// `genAt(h, t)`. The JS keeps its walk of the eras; the walk is pure, so it is made again here.
pub fn gen_at(h: &Hideout, t: f64) -> Gen {
    let era = BAND_ERA_DAYS * DAY_MIN;
    let vac = BAND_VACANT_DAYS * DAY_MIN;
    let k = max(0.0, (t / era).floor());
    let (mut gen, mut formed_t) = (0.0, f64::NEG_INFINITY);
    let mut e = 0.0;
    while e < k - 1.0 {
        if let Some(r) = rout_of_era(h, e) {
            gen += 1.0;
            formed_t = r + vac;
        }
        e += 1.0;
    }
    let mut vacant = false;
    let mut e = max(0.0, k - 1.0);
    while e <= k {
        if let Some(r) = rout_of_era(h, e) {
            if r <= t {
                if t < r + vac {
                    vacant = true;
                } else {
                    gen += 1.0;
                    formed_t = r + vac;
                }
            }
        }
        e += 1.0;
    }
    Gen { gen, formed_t, vacant }
}

/// `outlawBandAt(h, t, routs, bankOf)`: the band at a hideout at minute `t` for this character, or none while it
/// stands empty (`routs` the character's `routed` tales: key to minute).
pub fn outlaw_band_at(
    h: &Hideout,
    t: f64,
    routs: Option<&HashMap<String, f64>>,
    names: &dyn OutlawNames,
) -> Option<Band> {
    let g = gen_at(h, t);
    if g.vacant {
        return None;
    }
    let (mut heir, mut formed_t) = (0.0, g.formed_t);
    let vac = BAND_VACANT_DAYS * DAY_MIN;
    let gen = dfo_sheet::js::number_to_string(g.gen);
    let mut r = routs.and_then(|m| m.get(&format!("{}@{}.0", h.key, gen)).copied());
    while let Some(rt) = r {
        if rt > t {
            break;
        }
        if t < rt + vac {
            return None;
        }
        heir += 1.0;
        formed_t = rt + vac;
        r = routs.and_then(|m| m.get(&format!("{}@{}.{}", h.key, gen, heir)).copied());
    }
    let key = if heir > 0.0 { format!("{}~{}h{}", h.key, gen, heir) } else { format!("{}~{}", h.key, gen) };
    let people = band_people(h, &key, names);
    let name = outlaw_band_name(&key, people.first().map_or("", |p| p.name.as_str()));
    let level = people.iter().fold(f64::NEG_INFINITY, |a, p| max(a, p.level));
    Some(Band { key, hideout: h.clone(), gen: g.gen, heir, formed_t, name, level, people })
}

/// `outlawBandName(key, leader)`: "the <word> <noun>", or the leader's "<name>'s <noun>" one time in three.
pub fn outlaw_band_name(key: &str, leader: &str) -> String {
    let mut rng = lw_rng(&[f64::from(text_seed(key)), BAND, 0x6e616d65 as f64]);
    let noun = pick_of(&mut rng, &BAND_NOUNS).copied().unwrap_or_default();
    let word = pick_of(&mut rng, &BAND_WORDS).copied().unwrap_or_default();
    let first = leader.split(' ').next().unwrap_or_default();
    if rng.next_f64() < 1.0 / 3.0 && !first.is_empty() {
        format!("{first}'s {noun}")
    } else {
        format!("the {word} {noun}")
    }
}

/// `bandPeople(h, key, bankOf)`: a band's people off its key, the leader first and the strongest.
pub fn band_people(h: &Hideout, key: &str, names: &dyn OutlawNames) -> Vec<Outlaw> {
    let ks = f64::from(text_seed(key));
    let mut rng = lw_rng(&[ks, BAND]);
    let n = roll_int(&mut rng, BAND_SIZE[0], BAND_SIZE[1]);
    let base = max(2.0, min(14.0, 2.0 + (f64::from(dfo_sheet::js::to_int32(h.top)) / 6.0).floor()));
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < n {
        let female = rng.next_f64() < 0.3;
        let gender = if female { FEMALE } else { MALE };
        let cls = if i == 0.0 {
            *pick_of(&mut rng, &[m::NIGHTBLADE, m::BARBARIAN, m::ROGUE]).unwrap_or(&m::ROGUE)
        } else {
            *pick_of(&mut rng, &OUTLAW_CLASSES).unwrap_or(&m::THIEF)
        };
        let level = max(1.0, base + if i == 0.0 { 3.0 } else { roll_int(&mut rng, -1.0, 2.0) });
        let name = names.person_name(lw_seed(&[ks, i, 0x6e6d as f64]), names.name_bank_of_area(h.area), gender, h.area);
        out.push(Outlaw {
            id: format!("{key}.{i}"),
            name,
            cls,
            level,
            gender,
            sex: if female { "female" } else { "male" },
        });
        i += 1.0;
    }
    out
}

/// `bandTrouble(trip, px, py, t, hideouts, routs, max)`: whether a trip's trouble at a pixel is a band's, and its
/// foes. Its own draw on the trip, never the trouble's stream.
#[allow(clippy::too_many_arguments)]
pub fn band_trouble(
    trip: &Trip,
    px: f64,
    py: f64,
    t: f64,
    hideouts: &[Hideout],
    routs: Option<&HashMap<String, f64>>,
    most: usize,
    names: &dyn OutlawNames,
) -> Option<BandTrouble> {
    let d = |h: &Hideout| max((h.px - px).abs(), (h.py - py).abs());
    let mut near: Vec<&Hideout> = hideouts.iter().filter(|h| d(h) <= OUTLAW_REACH_PX).collect();
    dfo_js::sort_by(&mut near, |a, b| {
        ({
            let x = d(a) - d(b);
            if x != 0.0 {
                order(x)
            } else {
                text_order(&a.key, &b.key)
            }
        }) as i8 as f64
    });
    if near.is_empty() {
        return None;
    }
    if lw_rng(&[f64::from(text_seed(&trip.id)), BAND]).next_f64() >= BAND_SHARE {
        return None;
    }
    for h in near {
        let Some(band) = outlaw_band_at(h, t, routs, names) else { continue };
        let who: Vec<&Outlaw> = band.people.iter().take(most).collect();
        let level = round(who.iter().fold(0.0, |a, p| a + p.level) / who.len() as f64);
        let foes = who.iter().map(|p| f64::from(p.cls)).collect();
        return Some(BandTrouble { band, foes, level });
    }
    None
}

/// What a band's chest holds: the parties it robbed, the gold and the goods count.
#[derive(Clone, Debug)]
pub struct Take {
    pub robbed: Vec<Rc<Trip>>,
    pub gold: f64,
    pub goods: f64,
}

/// `takeOf(band, trips, t)`: the parties a band robbed since it formed and within `TAKE_DAYS` of `t`.
pub fn take_of(band: &Band, trips: &[Rc<Trip>], t: f64) -> Take {
    let from = max(band.formed_t, t - TAKE_DAYS * DAY_MIN);
    let mut seen = HashSet::new();
    let robbed: Vec<Rc<Trip>> = trips
        .iter()
        .filter(|tr| {
            let Some(e) = &tr.enc else { return false };
            if e.kind != "robbed"
                || e.band.as_deref() != Some(band.key.as_str())
                || e.t0 < from
                || e.t0 > t
                || seen.contains(&tr.id)
            {
                return false;
            }
            seen.insert(tr.id.clone());
            true
        })
        .cloned()
        .collect();
    let gold = robbed.iter().fold(0.0, |a, tr| {
        a + if matches!(tr.kind.as_str(), "merchant" | "carter" | "pedlar") {
            round(purse_of(caravan_quality(tr)) * TAKE_PURSE_SHARE)
        } else {
            ROB_GOLD
        }
    });
    let goods = min(TAKE_GOODS_MAX, TAKE_GOODS * robbed.len() as f64);
    Take { robbed, gold, goods }
}
