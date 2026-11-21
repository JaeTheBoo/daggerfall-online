//! Horse care's law (src/systems/steedCare.js): every horse's four stats off its seed, its bond, its hunger, what it
//! eats, its breath under a gallop - and the tamed dragon's, on the same law (src/systems/dragon/dragonMount.js's seed). Pure: each
//! function takes the pack and the clock's minute.
//!
//! A tier's rules decide what the horse pays; a law handed none runs Hard ([`HORSE_CARE_HARD`]).

use dfo_travel::js::{self, JsMath};
use serde::Serialize;

use super::item::{self, int, is_template, jnum, Item};
use super::{HorseCareRules, DWARVEN_OIL, HORSE_CARE_HARD, OATS};
use crate::horse::coats::{is_horse_item, HORSE_SEED_MAX};

pub const STEED_BORN_MIN: f64 = 20.0;
pub const STEED_BORN_MAX: f64 = 80.0;
pub const STEED_STAT_CAP: f64 = 100.0;
/// The four stats' keys and names, in order.
pub const STEED_STATS: [&str; 4] = ["speed", "stamina", "endurance", "strength"];
pub const STEED_STAT_TEXT: [&str; 4] = ["Speed", "Stamina", "Endurance", "Strength"];

// ---- the tamed dragon (src/systems/dragon/dragonMount.js) ----

pub const DRAGON_MOUNT_TEMPLATE: f64 = 1820.0;
pub fn is_dragon_mount(it: &Item) -> bool {
    is_template(it, DRAGON_MOUNT_TEMPLATE)
}
/// dragonSeedOf: its tame id's last four hex (`dg` and sixteen hex), at least 1; 0 for anything else.
pub fn dragon_seed_of(it: &Item) -> f64 {
    let Some(id) = it.get("dragonId").and_then(|v| v.as_str()).filter(|_| is_dragon_mount(it)) else { return 0.0 };
    let ok = id.len() == 18
        && id.starts_with("dg")
        && id[2..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !ok {
        return 0.0;
    }
    f64::from(u32::from_str_radix(&id[14..], 16).unwrap_or(0)).max(1.0)
}
/// The first dragon in a list.
pub fn dragon_mount_of(items: &[Item]) -> Option<usize> {
    items.iter().position(is_dragon_mount)
}

/// The four stats.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Four {
    pub speed: f64,
    pub stamina: f64,
    pub endurance: f64,
    pub strength: f64,
}
impl Four {
    pub fn get(&self, i: usize) -> f64 {
        [self.speed, self.stamina, self.endurance, self.strength][i]
    }
    fn from_fn(f: impl Fn(usize) -> f64) -> Four {
        Four { speed: f(0), stamina: f(1), endurance: f(2), strength: f(3) }
    }
}

/// A 32-bit mix of two integers (murmur3's finaliser), as a share of 2^32.
fn mix(a: u32, b: u32) -> f64 {
    let mut h = (a ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b) ^ b.wrapping_add(0x632b_e5ab).wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    f64::from(h) / 4_294_967_296.0
}
/// A seed the law knows (1..65535), else 0: a horse's own, a dragon's its tame's.
fn seed_of(it: &Item) -> f64 {
    if is_horse_item(it) {
        int(it, "horseSeed").filter(|&s| (1.0..=HORSE_SEED_MAX).contains(&s)).unwrap_or(0.0)
    } else {
        dragon_seed_of(it)
    }
}
/// The stats a horse of `seed` is born with, or None for no seed.
pub fn born_stats(seed: f64) -> Option<Four> {
    if !js::is_integer(seed) || !(1.0..=HORSE_SEED_MAX).contains(&seed) {
        return None;
    }
    let span = STEED_BORN_MAX - STEED_BORN_MIN;
    let s = seed as u32;
    Some(Four::from_fn(|i| {
        let i = i as u32;
        STEED_BORN_MIN + js::round((span * (mix(s, 2 * i + 1) + mix(s, 2 * i + 2))) / 2.0)
    }))
}
pub fn horse_born_stats(it: &Item) -> Option<Four> {
    born_stats(seed_of(it))
}

// ---- the bond ----

pub const BOND_TENTHS_MAX: f64 = 1000.0;
pub const BOND_STEP: f64 = 5.0;
/// The bond's words, from the points each begins at.
pub const BOND_TIERS: [(f64, &str); 6] =
    [(0.0, "Wary"), (15.0, "Accepting"), (35.0, "Familiar"), (55.0, "Trusting"), (75.0, "Devoted"), (95.0, "Kindred")];
pub const DAY_BOND_TENTHS: f64 = 30.0;
pub const STARVING_BOND_TENTHS_A_DAY: f64 = 20.0;
fn bond_tenths(it: &Item) -> f64 {
    int(it, "horseBond").map_or(0.0, |b| b.clamp(0.0, BOND_TENTHS_MAX))
}
/// The bond's word for `points`.
pub fn bond_tier(points: f64) -> &'static str {
    BOND_TIERS.iter().rev().find(|t| points >= t.0).map_or(BOND_TIERS[0].1, |t| t.1)
}
/// The points a bond adds to every stat.
pub fn bond_bonus(points: f64) -> f64 {
    (0.0_f64.js_max(points) / BOND_STEP).floor()
}

// ---- hunger ----

pub const MINUTES_A_DAY: f64 = 1440.0;
pub const NEW_HORSE_FED: f64 = 720.0;
pub const FULL_AHEAD: f64 = 1800.0;
pub const FED_AHEAD_MAX: f64 = 2880.0;
pub const STARVING_AFTER: f64 = 2880.0;
/// A hunger stage: its key, word, penalty on every stat and the breath's pace back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunger {
    pub key: &'static str,
    pub name: &'static str,
    pub penalty: f64,
    pub breath: f64,
}
pub const HUNGER: [Hunger; 3] = [
    Hunger { key: "fed", name: "Fed", penalty: 0.0, breath: 1.0 },
    Hunger { key: "hungry", name: "Hungry", penalty: 10.0, breath: 0.7 },
    Hunger { key: "starving", name: "Starving", penalty: 25.0, breath: 0.4 },
];
pub fn hunger_by_key(k: &str) -> Option<&'static Hunger> {
    HUNGER.iter().find(|h| h.key == k)
}
/// The minute a horse's food runs out, or None where it was never seen fed.
pub fn fed_until(it: &Item) -> Option<f64> {
    int(it, "horseFed").filter(|&f| f > 0.0)
}
/// How hungry a horse is at minute `now`.
pub fn hunger_of(it: &Item, now: f64) -> &'static str {
    let Some(f) = fed_until(it) else { return "fed" };
    if now < f {
        "fed"
    } else if now - f >= STARVING_AFTER {
        "starving"
    } else {
        "hungry"
    }
}
fn fade_by(it: &Item, now: f64) -> f64 {
    let Some(f) = fed_until(it) else { return 0.0 };
    let starved = now - f - STARVING_AFTER;
    if starved > 0.0 {
        ((starved / MINUTES_A_DAY) * STARVING_BOND_TENTHS_A_DAY).floor()
    } else {
        0.0
    }
}
/// A horse's bond at minute `now`, in points: its kept bond less what starving has faded.
pub fn bond_at(it: &Item, now: f64) -> f64 {
    0.0_f64.js_max(bond_tenths(it) - fade_by(it, now)) / 10.0
}
fn set_bond(it: &mut Item, tenths: f64) {
    let t = 0.0_f64.js_max(BOND_TENTHS_MAX.js_min(js::round(tenths)));
    if t > 0.0 {
        item::set(it, "horseBond", jnum(t));
    } else {
        item::del(it, "horseBond");
    }
}
fn set_fed(it: &mut Item, until: f64, now: f64, fades: bool) {
    let fade = if fades { fade_by(it, now) } else { 0.0 };
    if fade > 0.0 {
        let b = bond_tenths(it);
        set_bond(it, b - fade);
    }
    item::set(it, "horseFed", jnum(1.0_f64.js_max(js::round(until))));
}
fn hold_starving(it: &mut Item, now: f64) -> bool {
    let Some(f) = fed_until(it) else { return false };
    if now - f <= STARVING_AFTER {
        return false;
    }
    item::set(it, "horseFed", jnum(1.0_f64.js_max(js::round(now - STARVING_AFTER))));
    true
}

// ---- food ----

pub const APPLE_TEMPLATES: [f64; 2] = [532.0, 1608.0];
/// A food: its key, its words, its hours, the love it is eaten with, whether a hand alone gives it, a dragon's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SteedFood {
    pub key: &'static str,
    pub name: &'static str,
    pub hours: f64,
    pub love: f64,
    pub treat: bool,
    pub dragon: bool,
}
const OIL_FOOD: SteedFood =
    SteedFood { key: "oil", name: "a flask of Dwarven Oil", hours: 24.0, love: 1.0, treat: false, dragon: true };
const OATS_FOOD: SteedFood =
    SteedFood { key: "oats", name: "oats", hours: 24.0, love: 1.0, treat: false, dragon: false };
const APPLE_FOOD: SteedFood =
    SteedFood { key: "apple", name: "an apple", hours: 4.0, love: 1.5, treat: true, dragon: false };
fn food_of_template(t: f64) -> Option<&'static SteedFood> {
    if t == DWARVEN_OIL {
        Some(&OIL_FOOD)
    } else if t == OATS {
        Some(&OATS_FOOD)
    } else if APPLE_TEMPLATES.contains(&t) {
        Some(&APPLE_FOOD)
    } else {
        None
    }
}
fn food_of_kind(kind: &str) -> Option<&'static SteedFood> {
    [&OIL_FOOD, &OATS_FOOD, &APPLE_FOOD].into_iter().find(|f| f.key == kind)
}
/// Whether `steed` eats `f`: a dragon its oil alone, a horse never the oil.
pub fn eats_food(steed: &Item, f: Option<&SteedFood>) -> bool {
    f.is_some_and(|f| if is_dragon_mount(steed) { f.dragon } else { !f.dragon })
}
/// A horse or the tamed dragon.
pub fn is_steed_item(it: &Item) -> bool {
    is_horse_item(it) || is_dragon_mount(it)
}
/// The food a steed eats this item as; a quest's piece never.
pub fn steed_food_of(it: &Item) -> Option<&'static SteedFood> {
    if !it.is_object() || item::truthy(it, "questItem") {
        return None;
    }
    food_of_template(it.get("templateIndex").and_then(|v| v.as_f64())?)
}
/// The first of `kind` a list holds.
pub fn steed_food_in(items: &[Item], kind: &str) -> Option<usize> {
    items.iter().position(|it| steed_food_of(it).is_some_and(|f| f.key == kind))
}

/// The keep's words.
pub mod text {
    pub const NO_HORSE: &str = "You do not own a horse.";
    pub const NOT_HERE: &str = "Your horse is not here to feed.";
    pub const STABLED: &str = "Your horse is at the stable, where it is fed.";
    pub const WINDED: &str = "Your horse is winded.";
    pub const STARVING: &str = "Your horse is too weak to gallop. Feed it.";
    pub const RESTED: &str = "Your horse has its breath back.";
    pub fn full(who: &str) -> String {
        format!("{who} is not hungry.")
    }
    pub fn no_food(kind: &str) -> &'static str {
        match kind {
            "apple" => "You have no apples.",
            "oil" => "You have no Dwarven Oil. A Stable sells it.",
            _ => "You have no oats. A Stable sells them.",
        }
    }
    pub fn ate(who: &str, food: &str, tier: &str, grew: bool) -> String {
        if grew {
            format!("{who} eats {food}. Your bond grows ({tier}).")
        } else {
            format!("{who} eats {food}.")
        }
    }
    pub fn ate_on_the_road(n: u32) -> String {
        if n == 1 {
            "Your horse ate a sack of oats from your packs.".into()
        } else {
            format!("Your horse ate {n} sacks of oats from your packs.")
        }
    }
}

/// A feed's answer: done or not, the line, the bond gained (tenths).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fed {
    pub ok: bool,
    pub text: String,
    pub gained: f64,
}
fn refused(text: impl Into<String>) -> Fed {
    Fed { ok: false, text: text.into(), gained: 0.0 }
}

/// feedHorse: steed `horse` (its index in the pack `items`) eats one `kind` at minute `now`, out of `from` (the pack
/// when None, else the wagon's load or the saddlebags); `food` the very piece in that list, else its first.
#[allow(clippy::too_many_arguments)]
pub fn feed_horse(
    items: &mut Vec<Item>,
    horse: usize,
    kind: &str,
    now: f64,
    who: &str,
    from: Option<&mut Vec<Item>>,
    food: Option<usize>,
    rules: &HorseCareRules,
) -> Fed {
    if horse >= items.len() || !is_steed_item(&items[horse]) {
        return refused(text::NO_HORSE);
    }
    if !eats_food(&items[horse], food_of_kind(kind)) {
        return refused(text::no_food(kind));
    }
    let list: &[Item] = match &from {
        Some(l) => l.as_slice(),
        None => items.as_slice(),
    };
    let piece = food
        .filter(|&i| i < list.len() && steed_food_of(&list[i]).is_some_and(|f| f.key == kind))
        .or_else(|| steed_food_in(list, kind));
    let Some(piece) = piece else { return refused(text::no_food(kind)) };
    eat(items, horse, from, piece, now, rules, who)
}

/// One piece eaten: the food clock moved on by its hours (FED_AHEAD_MAX ahead at most), the bond grown.
fn eat(
    items: &mut Vec<Item>,
    mut horse: usize,
    from: Option<&mut Vec<Item>>,
    food: usize,
    now: f64,
    rules: &HorseCareRules,
    who: &str,
) -> Fed {
    let f = {
        let list: &[Item] = match &from {
            Some(l) => l.as_slice(),
            None => items.as_slice(),
        };
        match list.get(food).and_then(steed_food_of) {
            Some(f) => f,
            None => return refused(text::no_food("oats")),
        }
    };
    let start = now.js_max(fed_until(&items[horse]).unwrap_or(now));
    if start - now >= FULL_AHEAD {
        return refused(text::full(who));
    }
    let until = (now + FED_AHEAD_MAX).js_min(start + f.hours * 60.0);
    let gained = js::round(((until - start) / MINUTES_A_DAY) * DAY_BOND_TENTHS * f.love);
    match from {
        Some(l) => item::spend(l, food),
        None => {
            let before = items.len();
            item::spend(items, food);
            if items.len() < before && food < horse {
                horse -= 1;
            }
        }
    }
    let h = &mut items[horse];
    set_fed(h, until, now, rules.bond_fades);
    let before = bond_tenths(h);
    set_bond(h, before + gained);
    let after = bond_tenths(h);
    Fed { ok: true, text: text::ate(who, f.name, bond_tier(after / 10.0), after > before), gained: after - before }
}

/// Where a horse is, for its keep.
pub const STEED_WHERE: [&str; 3] = ["with", "waiting", "stabled"];
pub const SKIP_MINUTES: f64 = 60.0;
pub const STABLE_FED: f64 = 720.0;
const STABLE_TOP_UNDER: f64 = 360.0;
const GRAZED_BACK: f64 = STARVING_AFTER - 360.0;

/// A keep's answer: whether any field moved, and how many pieces were eaten.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Tended {
    pub changed: bool,
    pub ate: u32,
}

/// tendHorses: every horse in the pack at minute `now`, its last tick at `since`.
pub fn tend_horses(
    items: &mut Vec<Item>,
    now: f64,
    since: Option<f64>,
    where_: &str,
    stores: &mut Vec<Item>,
    rules: &HorseCareRules,
) -> Tended {
    let mut out = Tended::default();
    if !now.is_finite() {
        return out;
    }
    // only food is spent out of the pack, so the k-th horse stays the k-th horse
    let n = items.iter().filter(|it| is_horse_item(it)).count();
    for k in 0..n {
        let Some(h) = horses_in(items).get(k).copied() else { break };
        let r = tend_steed(items, h, now, since, where_, stores, rules);
        out.changed = out.changed || r.changed;
        out.ate += r.ate;
    }
    out
}

/// tendSteed: one steed's keep - a horse on its oats, the dragon on its oil.
pub fn tend_steed(
    items: &mut Vec<Item>,
    mut horse: usize,
    now: f64,
    since: Option<f64>,
    where_: &str,
    stores: &mut Vec<Item>,
    rules: &HorseCareRules,
) -> Tended {
    let mut out = Tended::default();
    if !now.is_finite() || horse >= items.len() {
        return out;
    }
    let kind = if is_dragon_mount(&items[horse]) { "oil" } else { "oats" };
    let Some(fed) = fed_until(&items[horse]) else {
        item::set(&mut items[horse], "horseFed", jnum(1.0_f64.js_max(js::round(now + NEW_HORSE_FED))));
        return Tended { changed: true, ate: 0 };
    };
    let owed_to = match since {
        Some(s) if s < now => s,
        _ => now,
    };
    if where_ == "stabled" {
        if fed < now + STABLE_TOP_UNDER {
            set_fed(&mut items[horse], now + STABLE_FED, owed_to, rules.bond_fades);
            out.changed = true;
        }
        return out;
    }
    if where_ == "waiting" {
        if now - fed > GRAZED_BACK {
            set_fed(&mut items[horse], now - GRAZED_BACK, owed_to, rules.bond_fades);
            out.changed = true;
        }
        return out;
    }
    if let Some(since) = since.filter(|s| now - s >= SKIP_MINUTES) {
        let mut f = fed;
        while f < now {
            let at = f.js_max(since);
            let before = items.len();
            let r = if let Some(i) = steed_food_in(items, kind) {
                let r = eat(items, horse, None, i, at, rules, "Your horse");
                if items.len() < before && i < horse {
                    horse -= 1;
                }
                r
            } else if let Some(i) = steed_food_in(stores, kind) {
                eat(items, horse, Some(&mut *stores), i, at, rules, "Your horse")
            } else {
                break;
            };
            if !r.ok {
                break;
            }
            out.ate += 1;
            out.changed = true;
            match fed_until(&items[horse]) {
                Some(n) => f = n,
                None => break,
            }
        }
    }
    if !rules.bond_fades && hold_starving(&mut items[horse], now) {
        out.changed = true;
    }
    out
}

/// A steed's stats as they stand at minute `now`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SteedStats {
    pub born: Four,
    pub stats: Four,
    pub bond: f64,
    pub tier: &'static str,
    pub bonus: f64,
    pub hunger: &'static str,
    pub penalty: f64,
}
/// steedStats: born, its bond's points on each, its hunger's off each, held to [1, 100]; None for a horse not born.
pub fn steed_stats(it: &Item, now: f64, rules: &HorseCareRules) -> Option<SteedStats> {
    let born = horse_born_stats(it)?;
    let bond = if rules.bond_fades { bond_at(it, now) } else { bond_tenths(it) / 10.0 };
    let hunger = hunger_of(it, now);
    let bonus = bond_bonus(bond);
    let penalty = if rules.hunger_costs { hunger_by_key(hunger).map_or(0.0, |h| h.penalty) } else { 0.0 };
    let stats = Four::from_fn(|i| 1.0_f64.js_max(STEED_STAT_CAP.js_min(born.get(i) + bonus - penalty)));
    Some(SteedStats { born, stats, bond, tier: bond_tier(bond), bonus, hunger, penalty })
}

pub const STEED_PRICE: f64 = 1000.0;
pub const STEED_PRICE_LEAST: f64 = 400.0;
/// A horse's price at a Stable by its born stats.
pub fn steed_value(born: Option<&Four>) -> f64 {
    let Some(b) = born else { return STEED_PRICE };
    let mean = (b.speed + b.stamina + b.endurance + b.strength) / 4.0;
    STEED_PRICE_LEAST.js_max(js::round(STEED_PRICE * (1.0 + (mean - 50.0) / 50.0)))
}
/// SPEED: the ride's pace times this - floored at 1 where the tier floors the pace.
pub fn steed_speed_scale(speed: f64, rules: &HorseCareRules) -> f64 {
    let k = 0.85_f64.js_max(1.15_f64.js_min(0.85 + 0.003 * speed));
    if rules.pace_floor {
        1.0_f64.js_max(k)
    } else {
        k
    }
}
/// STRENGTH: a wagon's pace under its load times this, only where the team drags.
pub fn team_draft_scale(strength: f64, load: f64, rules: &HorseCareRules) -> f64 {
    if !rules.draft_drags {
        return 1.0;
    }
    0.75_f64.js_max(1.0_f64.js_min(1.0 - 0.0_f64.js_max(1.0_f64.js_min(load)) * (0.3 - 0.002 * strength)))
}

// ---- breath ----

pub const STAMINA_BASE: f64 = 40.0;
pub const STAMINA_PER_POINT: f64 = 1.2;
pub const GALLOP_SPEND: f64 = 3.3;
pub const BREATH_BACK: f64 = 2.2;
pub const RIDDEN_BACK: f64 = 0.5;
pub const WINDED_UNTIL: f64 = 0.3;

/// A steed's breath: spent of its most, and winded or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Breath {
    pub spent: f64,
    pub winded: bool,
}
/// A steed's breath at most (`stats` as they stand; Stamina 50 for none).
pub fn breath_max(stats: Option<&Four>) -> f64 {
    STAMINA_BASE + STAMINA_PER_POINT * stats.map_or(50.0, |s| s.stamina)
}
/// One step of a steed's breath, `dt` seconds: galloping it spends, else it comes back.
pub fn step_breath(
    b: Breath,
    stats: Option<&Four>,
    hunger: &str,
    galloping: bool,
    ridden: bool,
    dt: f64,
    rules: &HorseCareRules,
) -> Breath {
    let max = breath_max(stats);
    let end = stats.map_or(50.0, |s| s.endurance);
    let mut spent = 0.0_f64.js_max(max.js_min(b.spent));
    let mut winded = b.winded;
    let t = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
    if galloping && !winded {
        spent += GALLOP_SPEND * (1.25 - end / 200.0) * t;
    } else {
        let hungry = if rules.hunger_costs { hunger_by_key(hunger).map_or(1.0, |h| h.breath) } else { 1.0 };
        spent -= BREATH_BACK * (0.75 + end / 200.0) * hungry * (if ridden { RIDDEN_BACK } else { 1.0 }) * t;
    }
    spent = 0.0_f64.js_max(max.js_min(spent));
    if spent >= max {
        winded = true;
    } else if winded && max - spent >= WINDED_UNTIL * max {
        winded = false;
    }
    Breath { spent, winded }
}
/// The share of its breath a steed has (0-1).
pub fn breath_share(b: &Breath, stats: Option<&Four>) -> f64 {
    let max = breath_max(stats);
    if max > 0.0 {
        0.0_f64.js_max(1.0_f64.js_min((max - b.spent) / max))
    } else {
        1.0
    }
}
/// Whether a steed will gallop: not winded, not starving.
pub fn can_gallop(b: &Breath, hunger: &str) -> bool {
    !b.winded && hunger != "starving"
}

/// The horses of a pack (their indices), in its order - the first the one ridden.
pub fn horses_in(items: &[Item]) -> Vec<usize> {
    items.iter().enumerate().filter(|(_, it)| is_horse_item(it)).map(|(i, _)| i).collect()
}
/// An act's answer: done or not, and its line.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Said {
    pub ok: bool,
    pub text: String,
}
/// chooseRiddenHorse: horse `i` of the pack's horses made the first, moved before the one ridden now.
pub fn choose_ridden_horse(items: &mut Vec<Item>, i: usize) -> Said {
    let horses = horses_in(items);
    let Some(&pick) = horses.get(i) else { return Said { ok: false, text: text::NO_HORSE.into() } };
    if pick == horses[0] {
        return Said { ok: true, text: "You already ride that horse.".into() };
    }
    let it = items.remove(pick);
    items.insert(horses[0], it);
    Said { ok: true, text: "You will ride that horse now.".into() }
}

/// The rules a law handed none runs.
pub fn hard() -> &'static HorseCareRules {
    &HORSE_CARE_HARD
}
