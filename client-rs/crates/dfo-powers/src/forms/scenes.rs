//! The hosts' rules that read a form (src/scenes/*, src/systems/worldTick.js): the hit's feeding, the watch and the
//! beast's halt, the pose byte the others draw, the travel map's door, and the crypt a new vampire wakes in.

use dfo_motor::jsmath::hypot2;
use dfo_travel::world::{area_of_district, district_of, in_bay, BAY_THEATRE};

use super::lycanthropy::{
    consume_racial_override_pending, frighten_chance, frighten_roar, is_transformed_lycanthrope, on_lycanthrope_hit,
    racial_suppress_crime,
};
use super::vampirism::{
    career_fast_travel_block, career_sun_averse, consume_vampirism_pending, on_vampire_hit, racial_fast_travel_block,
    racial_sun_averse, TravelBlock,
};
use super::FormsEntity;

/// src/scenes/arrestFlow.js `BEAST_HALT_LINES`: the halt a beast is shown in place of the surrender question.
pub const BEAST_HALT_LINES: [&str; 2] = ["Halt! The watch has you cornered.", "You cannot surrender in this form."];
/// src/scenes/arrestFlow.js `BEAST_FRIGHTENED_TEXT`.
pub const BEAST_FRIGHTENED_TEXT: &str = "The watch flees in terror. Your crime is forgotten.";
/// src/scenes/arrestFlow.js `BEAST_STOOD_TEXT`.
pub const BEAST_STOOD_TEXT: &str = "The watch stands its ground.";
/// `DUNGEON_TYPES.Cemetery`.
pub const CEMETERY: i64 = 18;

/// src/systems/worldTick.js `playerWeaponHitEntity`: a landed player hit feeds a vampire and, if it killed an innocent, a
/// lycanthrope. `target_health` is the struck one's `health ?? hp ?? 0` after the blow, `None` for no target.
pub fn player_weapon_hit_entity(
    e: &mut FormsEntity,
    target_health: Option<f64>,
    now: f64,
    is_civilian: bool,
    mobile_type: Option<i64>,
) {
    if e.curse.is_none() {
        return;
    }
    on_vampire_hit(e, now);
    on_lycanthrope_hit(e, target_health, now, is_civilian, mobile_type);
}

/// src/systems/worldTick.js `playerWeaponKillReported`: online, the death a peer's owner reports later; the kill half alone.
pub fn player_weapon_kill_reported(e: &mut FormsEntity, now: f64, is_civilian: bool, mobile_type: Option<i64>) {
    if e.curse.is_none() {
        return;
    }
    on_lycanthrope_hit(e, Some(0.0), now, is_civilian, mobile_type);
}

/// src/systems/worldTick.js's curse deployer: a pending infection becomes its curse, the werewolf's hand-off asked first.
pub fn deploy_pending(
    e: &mut FormsEntity,
    now: f64,
    rolls: &mut dyn FnMut() -> f64,
    record_name: &dyn Fn(i64) -> Option<String>,
) -> Option<super::Made> {
    let lyc = consume_racial_override_pending(e, now, rolls, record_name);
    let vamp = consume_vampirism_pending(e, now, record_name);
    lyc.or(vamp)
}

/// src/scenes/hostCombat.js `suppressOptionalCombatVoices`: a beast's grunts and screams are silent (it has its own voices).
pub fn suppress_optional_combat_voices(e: &FormsEntity) -> bool {
    is_transformed_lycanthrope(e)
}

/// src/scenes/legacyHost.js: a vampire or a lycanthrope is ageless and pays no toll.
pub fn ageless_curse(e: &FormsEntity) -> bool {
    e.curse.is_some()
}

/// src/scenes/world.js's pose `wb`: the strain the others draw while the player is a beast; `None` is the wire's omission.
pub fn beast_pose(e: &FormsEntity) -> Option<i64> {
    let l = e.lycanthropy().filter(|l| l.is_transformed)?;
    let t = crate::js::to_int32(l.infection_type as f64);
    (t != 0).then_some(i64::from(t))
}

/// src/scenes/world.js's arrival clamp: a bare-headed vampire or sun-damaged career never arrives by day.
pub fn sun_averse_arrival(e: &FormsEntity) -> bool {
    racial_sun_averse(e) || career_sun_averse(e)
}

/// src/scenes/world.js's travel-map door: the career's refusal first, then the vampire's.
pub fn fast_travel_door(e: &FormsEntity, now: f64, enhanced: bool) -> Option<TravelBlock> {
    career_fast_travel_block(e, now, enhanced).or_else(|| racial_fast_travel_block(e, now, enhanced))
}

/// src/scenes/world.js `_townWatchFrame`: the town watch runs (by the player's switch, or for a raid being defended), never
/// around a beast.
pub fn town_watch_enabled(e: &FormsEntity, pref_on: bool, raid_defending: bool) -> bool {
    (pref_on || raid_defending) && !is_transformed_lycanthrope(e)
}

/// src/scenes/raidHost.js `defendersAllowed`: the watch's two refusals, a crime and a beast.
pub fn raid_defenders_allowed(e: &FormsEntity, crime: bool) -> bool {
    !crime && !is_transformed_lycanthrope(e)
}

/// src/scenes/cityGuards.js: the watch walks away when no crime stands (or the player is in custody), but holds around a beast,
/// who can hold no crime.
pub fn watch_walks_away(e: &FormsEntity, crime: bool, arrested: bool) -> bool {
    (!crime || arrested) && !is_transformed_lycanthrope(e)
}

/// src/scenes/standingHost.js: the watch's look finds nobody to stop in a dead player or a beast.
pub fn standing_look_blocked(e: &FormsEntity) -> bool {
    e.health <= 0.0 || racial_suppress_crime(e)
}

/// src/scenes/arrestFlow.js `onGuardHit`: the halt a beast is shown (frighten or fight); `None` asks the man to surrender.
pub fn halt_box(e: &FormsEntity) -> Option<[&'static str; 2]> {
    is_transformed_lycanthrope(e).then_some(BEAST_HALT_LINES)
}

/// src/scenes/arrestFlow.js `onGuardHit`: a blow that would kill forces a man's surrender, never a beast's.
pub fn fatal_blow_surrenders(e: &FormsEntity, dmg: f64) -> bool {
    !is_transformed_lycanthrope(e) && e.health <= dmg
}

/// src/scenes/arrestFlow.js `surrenderToChallenge`: a stop's surrender is refused in court and in beast form.
pub fn may_surrender_to_challenge(e: &FormsEntity, in_court: bool) -> bool {
    !(in_court || is_transformed_lycanthrope(e))
}

/// What a beast's roar at the watch came to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Roar {
    /// No beast now (the change ended under the box): it fights, and the blow lands.
    Fight,
    /// The watch fled: the crime is forgotten and every watchman runs.
    Fled { clip: Option<i64>, chance: f64 },
    /// The watch stood: the withheld blow lands.
    Stood { clip: Option<i64>, chance: f64 },
}

impl Roar {
    /// The HUD line the roar ends with.
    pub fn text(self) -> Option<&'static str> {
        match self {
            Roar::Fight => None,
            Roar::Fled { .. } => Some(BEAST_FRIGHTENED_TEXT),
            Roar::Stood { .. } => Some(BEAST_STOOD_TEXT),
        }
    }
}

/// src/scenes/arrestFlow.js `roarAtTheWatch`: the strain's bark, and `frightenChance` rolled on the beast's level against the
/// striking guard's (the beast's own when unknown).
pub fn roar_at_the_watch(e: &FormsEntity, guard_level: Option<f64>, rolls: &mut dyn FnMut() -> f64) -> Roar {
    if !is_transformed_lycanthrope(e) {
        return Roar::Fight;
    }
    let clip = frighten_roar(e);
    let chance = frighten_chance(e.level, Some(guard_level.unwrap_or(e.level)));
    if rolls() * 100.0 < chance {
        Roar::Fled { clip, chance }
    } else {
        Roar::Stood { clip, chance }
    }
}

/// One MAPS.BSA location row (the Bay's own data).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BayRow {
    pub dungeon_type: i64,
    pub longitude: f64,
    pub latitude: f64,
}

/// One registry place past the Bay (src/world/worldWide/worldPlaces.js).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub px: i64,
    pub py: i64,
    pub map_id: f64,
    pub has_dungeon: bool,
    pub dungeon_type: i64,
}

/// The world the crypt pick reads.
pub trait CryptWorld {
    /// src/world/worldWide/worldGrid.js `theatreAt`: 0 the Bay, 1..9 a province, -1 the sea.
    fn theatre_at(&self, px: i64, py: i64) -> i64;
    /// MapsFile's region count (the Bay's 62).
    fn region_count(&self) -> i64;
    /// A Bay region's map table; empty for a region the file does not hold.
    fn region_rows(&self, region: i64) -> Vec<BayRow>;
    /// Whether the host has the places registry (the provinces' own cemeteries are read only through it).
    fn has_places(&self) -> bool;
    /// The places registry's `inArea(area)`.
    fn places_in_area(&self, area: i64) -> Vec<Place>;
}

/// `longitudeLatitudeToMapPixel`. BAY-OWN: MAPS.BSA's coordinates are the Bay's.
fn row_pixel(r: &BayRow) -> (f64, f64) {
    ((r.longitude / 128.0).trunc(), 499.0 - (r.latitude / 128.0).trunc())
}

/// src/scenes/vampireCrypt.js `vampireCryptPixel(at, regionIndex, maps, places, roll)`: the map pixel a vampire turned
/// at `(x, y)` wakes in. On the Bay a cemetery of the region's rows, drawn; past it the area's own lair, drawn, else
/// the nearest about it in the province, else the nearest of the Bay's. `None` for a Bay region with none.
pub fn vampire_crypt_pixel(
    x: i64,
    y: i64,
    region: i64,
    world: &dyn CryptWorld,
    roll: &mut dyn FnMut() -> f64,
) -> Option<(f64, f64)> {
    if !in_bay(x as f64, y as f64) {
        let past = if world.has_places() { cemetery_past_bay(world, x, y, roll) } else { None };
        return past.map(|p| (p.px as f64, p.py as f64)).or_else(|| nearest_bay_cemetery(world, x, y));
    }
    let rows = world.region_rows(region);
    let found: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].dungeon_type == CEMETERY).collect();
    let i = draw(found.len(), roll)?;
    Some(row_pixel(&rows[found[i]]))
}

/// DFU's draw: `Math.min(n - 1, Math.floor(roll() * n))`, `None` for an empty list.
fn draw(n: usize, roll: &mut dyn FnMut() -> f64) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let i = (roll() * n as f64).floor();
    Some(if i >= (n - 1) as f64 { n - 1 } else { i.max(0.0) as usize })
}

/// src/world/worldWide/worldCemetery.js `cemeteriesOf`: an area's cemeteries in map-id order.
fn cemeteries_of(world: &dyn CryptWorld, area: i64) -> Vec<Place> {
    if area < 0 {
        return Vec::new();
    }
    let mut list: Vec<Place> =
        world.places_in_area(area).into_iter().filter(|p| p.has_dungeon && p.dungeon_type == CEMETERY).collect();
    dfo_js::sort_by(&mut list, |a, b| a.map_id - b.map_id);
    list
}

/// src/world/worldWide/worldCemetery.js `cemeteryPastBay`: the area's cemetery drawn, else the nearest of the eight districts about it
/// (a tie the lower map id); `None` on the Bay, at sea and where none stands.
pub fn cemetery_past_bay(world: &dyn CryptWorld, px: i64, py: i64, roll: &mut dyn FnMut() -> f64) -> Option<Place> {
    let t = world.theatre_at(px, py);
    if t <= BAY_THEATRE {
        return None;
    }
    let (cx, cy) = district_of(px, py);
    let own = cemeteries_of(world, area_of_district(t, cx, cy));
    if let Some(i) = draw(own.len(), roll) {
        return own.into_iter().nth(i);
    }
    let mut best: Option<Place> = None;
    let mut best_d = f64::INFINITY;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            for p in cemeteries_of(world, area_of_district(t, cx + dx, cy + dy)) {
                let d = hypot2((p.px - px) as f64, (p.py - py) as f64);
                if d < best_d || (d == best_d && best.as_ref().is_some_and(|b| p.map_id < b.map_id)) {
                    best_d = d;
                    best = Some(p);
                }
            }
        }
    }
    best
}

/// src/world/worldWide/worldCemetery.js `nearestBayCemetery`: the nearest of the Bay's cemeteries, any region's (a tie the lower region
/// and row).
pub fn nearest_bay_cemetery(world: &dyn CryptWorld, px: i64, py: i64) -> Option<(f64, f64)> {
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for r in 0..world.region_count() {
        for row in world.region_rows(r).iter().filter(|r| r.dungeon_type == CEMETERY) {
            let p = row_pixel(row);
            let d = hypot2(p.0 - px as f64, p.1 - py as f64);
            if d < best_d {
                best_d = d;
                best = Some(p);
            }
        }
    }
    best
}
