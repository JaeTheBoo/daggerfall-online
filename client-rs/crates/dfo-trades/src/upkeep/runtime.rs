//! The upkeep a frame at a time (src/systems/upkeep/upkeepRuntime.js createUpkeep): horse care and wagon upkeep run
//! over a host's pack and clock. Each call is handed the host's doors ([`Doors`]): the pack, the clock's minute, the two
//! tiers' rules (None for Off), where the horse is kept, the wagon's load in reach, the tamed dragon's keep and its
//! saddlebags. What the JS says on the HUD, tells the home (a kit's mend) or passes on the clock comes back in [`Out`].
//!
//! The client decides here: a horse's food clock and bond, and a wagon's wear, are written into the pack by this
//! machine. The home would need to run the same keep on its own copy of the save.

use std::collections::HashMap;

use dfo_travel::js;
use dfo_travel::survival::CarriedItem;
use dfo_travel::wagon::{
    active_wagon_item, journey_wear, kit_mend_wagon, mend_price, roll_wear, wagon_condition, wagon_condition_max,
    wagon_horses_of, wagon_kind_of, wagon_pace, wagon_soundness, wagon_state, wagon_word, wear_wagon, WagonState,
    WagonUpkeepRules, WearAccount, Wore, THROWN_WEAR, WAGON_KIT_CEILING,
};
use serde::Serialize;

use super::item::{self, carried, on_carried, Item};
use super::steed::{
    self, breath_share, can_gallop, choose_ridden_horse, dragon_mount_of, fed_until, feed_horse, horses_in,
    hunger_by_key, is_steed_item, steed_food_of, steed_speed_scale, steed_stats, step_breath, team_draft_scale,
    tend_horses, tend_steed, Breath, Said, SteedStats, BOND_TIERS, FULL_AHEAD, SKIP_MINUTES, STEED_STATS,
    STEED_STAT_TEXT,
};
use super::{is_dwarven_oil_item, is_wagon_kit_item, HorseCareRules, DWARVEN_OIL, OATS, WAGON_KIT};
use crate::horse::coats::{active_horse_item, birth_horses, describe_horse_look, horse_look_of, is_horse_item};
use crate::horse::law::{horse_mode, transport, wagon_mode};

/// A breath under this share shows short on the HUD.
pub const BREATH_LOW: f64 = 0.25;

/// The tamed dragon's keep as its door reads it (src/systems/dragon/dragonKeep.js model): where it is ('ridden', 'waiting', 'away'),
/// whether its owner stands by it, and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct DragonKeepView {
    pub where_: String,
    pub near: bool,
    pub title: String,
}
impl DragonKeepView {
    fn reachable(&self) -> bool {
        self.where_ == "ridden" || self.near
    }
}

/// What the machine wants done: lines for the HUD, a kit's mend told to the home (the kit spent, the wagon), minutes
/// passed on the clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    pub said: Vec<String>,
    pub told: Vec<(Item, Vec<Item>)>,
    pub passed: Vec<f64>,
}

/// The host's doors for one call.
pub struct Doors<'a> {
    /// The pack.
    pub items: &'a mut Vec<Item>,
    /// The character's clock, minutes.
    pub now: f64,
    pub horse_care: Option<HorseCareRules>,
    pub wagon_upkeep: Option<WagonUpkeepRules>,
    /// 'with', 'waiting' or 'stabled'.
    pub where_: &'a str,
    /// The wagon's load where it is with its owner, else empty.
    pub stores: &'a mut Vec<Item>,
    pub dragon_keep: Option<&'a DragonKeepView>,
    pub bags: &'a mut Vec<Item>,
    /// The dragon is in the air (its flight spends breath).
    pub dragon_aloft: bool,
    /// Math.random, for a horse's birth.
    pub rand: &'a mut dyn FnMut() -> f64,
    pub out: &'a mut Out,
}
impl Doors<'_> {
    fn say(&mut self, s: impl Into<String>) {
        self.out.said.push(s.into());
    }
    fn dragon(&self) -> Option<usize> {
        dragon_mount_of(self.items)
    }
    fn dragon_where(&self) -> &'static str {
        match self.dragon_keep {
            Some(k) if k.where_ != "ridden" => "waiting",
            _ => "with",
        }
    }
    fn bags_reached(&self) -> bool {
        self.dragon_keep.is_some_and(DragonKeepView::reachable)
    }
}

/// One frame's motion, as the host's motor did it.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// The transport: 'Foot', 'Horse', 'Cart', 'Dragon'...
    pub mode: String,
    pub galloping: bool,
    pub moving: bool,
    /// The odometer's horizontal metres since the last frame.
    pub metres: f64,
    pub road: bool,
    /// The wagon's load share.
    pub load: f64,
    /// The wagon rolls with the player.
    pub wagon_goes: bool,
}
impl Default for Frame {
    fn default() -> Self {
        Frame {
            mode: "Foot".into(),
            galloping: false,
            moving: false,
            metres: 0.0,
            road: true,
            load: 0.0,
            wagon_goes: false,
        }
    }
}

/// The dragon's care words (src/systems/dragon/dragonKeep.js DRAGON_CARE_TEXT, their English).
pub mod dragon_text {
    pub const WINDED: &str = "Your dragon is winded. It will not gallop or take off until it has its breath back.";
    pub const RESTED: &str = "Your dragon has its breath back.";
    pub const HUNGRY: &str = "Your dragon is hungry.";
    pub const STARVING: &str = "Your dragon is too weak to gallop. Feed it Dwarven Oil.";
    pub const NONE: &str = "You have no dragon.";
    pub const NOT_HERE: &str = "Your dragon is not here to feed.";
    pub const YOUR_DRAGON: &str = "Your dragon";
    pub fn ate_on_the_road(n: u32) -> String {
        if n == 1 {
            "Your dragon drank a flask of Dwarven Oil from your packs.".into()
        } else {
            format!("Your dragon drank {n} flasks of Dwarven Oil from your packs.")
        }
    }
}
/// Wagon upkeep's words the upkeep says (src/systems/wagon/wagonUpkeep.js WAGON_UPKEEP_TEXT).
pub mod wagon_text {
    pub const NO_WAGON: &str = "You do not own a wagon.";
    pub const NO_KIT: &str = "You have no Wagon Repair Kit. A Wagon Yard sells them.";
    pub fn failing(name: &str, slows: bool) -> String {
        if slows {
            format!("Your {name} is falling apart and slow. A Wagon Yard or a Wagon Repair Kit will mend it.")
        } else {
            format!("Your {name} is falling apart. A Wagon Yard or a Wagon Repair Kit will mend it.")
        }
    }
    pub fn rickety(name: &str, slows: bool) -> String {
        if slows {
            format!("Your {name} is rickety and slow. A Wagon Yard can mend it.")
        } else {
            format!("Your {name} is rickety. A Wagon Yard can mend it.")
        }
    }
    pub fn kit_not_near(name: &str) -> String {
        format!("Your {name} is not here to mend.")
    }
}

/// bondWay: the points a bond's word was reached at, and the next word and its points (None at Kindred).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BondWay {
    pub tier_at: f64,
    pub next: Option<NextBond>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NextBond {
    pub name: &'static str,
    pub at: f64,
}
pub fn bond_way(bond: f64) -> BondWay {
    let next = BOND_TIERS.iter().find(|t| t.0 > bond).map(|t| NextBond { name: t.1, at: t.0 });
    BondWay { tier_at: BOND_TIERS.iter().rev().find(|t| bond >= t.0).map_or(0.0, |t| t.0), next }
}

/// A stat on a card: its key, its name, born and now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StatRow {
    pub key: &'static str,
    pub name: &'static str,
    pub born: f64,
    pub now: f64,
}
/// A steed's care on a card.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CareCard {
    pub stats: Vec<StatRow>,
    #[serde(flatten)]
    pub way: BondWay,
    pub bond: f64,
    pub tier: &'static str,
    pub bonus: f64,
    pub penalty: f64,
    pub hunger: &'static str,
    pub hunger_key: &'static str,
    pub fed_hours: f64,
    pub full: bool,
    pub breath: f64,
    pub winded: bool,
}
/// A horse on the Stable card: its place, ridden or not, its name and look - and its care where horse care rules.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HorseCard {
    pub i: usize,
    pub ridden: bool,
    pub name: Option<String>,
    pub look: String,
    #[serde(flatten)]
    pub care: Option<CareCard>,
}
/// The dragon on the card: its care and whether a hand can feed it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DragonCard {
    #[serde(flatten)]
    pub care: CareCard,
    pub near: bool,
}
/// A wagon's card.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonCard {
    pub name: &'static str,
    pub state: &'static str,
    pub state_key: &'static str,
    pub tone: &'static str,
    pub condition: f64,
    pub max: f64,
    pub share: f64,
    pub tier: Option<&'static str>,
    pub wear_slows: bool,
    pub kit_works: bool,
    pub mend: f64,
    pub mend_away: f64,
}
/// The supplies to hand: the pack's and the wagon's load's (the oil: the pack's and the saddlebags').
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Supplies {
    pub oats: f64,
    pub apples: f64,
    pub kits: f64,
    pub oil: f64,
}
/// The Stable card's model.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub horse_care: bool,
    pub tier: Option<&'static str>,
    pub hunger_costs: bool,
    pub wagon_upkeep: bool,
    pub near: bool,
    pub horses: Vec<HorseCard>,
    pub wagon: Option<WagonCard>,
    pub dragon: Option<DragonCard>,
    #[serde(flatten)]
    pub supplies: Supplies,
}
/// The saddle panel's horse.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaddleHorse {
    pub breath: Option<f64>,
    pub winded: bool,
    pub hunger: &'static str,
    pub hunger_key: &'static str,
    pub fed_hours: f64,
    pub full: bool,
    pub feed: usize,
    pub team: usize,
    pub tier: &'static str,
    pub bond: f64,
    #[serde(flatten)]
    pub way: BondWay,
    pub hunger_costs: bool,
}
/// The saddle panel's read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Saddle {
    pub horse: Option<SaddleHorse>,
    pub wagon: Option<WagonCard>,
    #[serde(flatten)]
    pub supplies: Supplies,
}
/// The HUD's horse bar.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Bar {
    pub amount: f64,
    pub low: bool,
}
/// Which list an inventory's Use took a piece out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListId {
    Pack,
    Stores,
    Bags,
}
/// An act's reach and its source (src/systems/upkeep/upkeepRuntime.js act's options).
#[derive(Clone, Debug, PartialEq)]
pub struct ActOpts {
    pub near: bool,
    pub stabled: bool,
    pub wagon_near: bool,
    pub who: String,
    pub from: Option<ListId>,
    pub piece: Option<usize>,
}
impl Default for ActOpts {
    fn default() -> Self {
        ActOpts { near: true, stabled: false, wagon_near: true, who: "Your horse".into(), from: None, piece: None }
    }
}

fn active_wagon(items: &[Item]) -> Option<usize> {
    let all: Vec<CarriedItem> = items.iter().map(carried).collect();
    active_wagon_item(&all)
}
fn said(ok: bool, text: impl Into<String>) -> Said {
    Said { ok, text: text.into() }
}
fn hours_of(f: Option<f64>, t: f64) -> (f64, bool) {
    match f {
        Some(f) => (if f > t { (f - t) / 60.0 } else { 0.0 }, f - t >= FULL_AHEAD),
        None => (0.0, false),
    }
}
fn care_card(st: &SteedStats, f: Option<f64>, t: f64, breath: f64, winded: bool) -> CareCard {
    let (fed_hours, full) = hours_of(f, t);
    CareCard {
        stats: (0..4)
            .map(|i| StatRow {
                key: STEED_STATS[i],
                name: STEED_STAT_TEXT[i],
                born: st.born.get(i),
                now: st.stats.get(i),
            })
            .collect(),
        way: bond_way(st.bond),
        bond: st.bond,
        tier: st.tier,
        bonus: st.bonus,
        penalty: st.penalty,
        hunger: hunger_by_key(st.hunger).map_or("Fed", |h| h.name),
        hunger_key: st.hunger,
        fed_hours,
        full,
        breath,
        winded,
    }
}
fn seed_key(it: &Item) -> i32 {
    it.get("horseSeed").and_then(|v| v.as_f64()).map_or(0, js::to_int32)
}
fn first_with(d: &Doors, has: impl Fn(&Item) -> bool, other: ListId) -> ListId {
    let other_list: &[Item] = if other == ListId::Bags { d.bags.as_slice() } else { d.stores.as_slice() };
    if d.items.iter().any(&has) {
        ListId::Pack
    } else if other_list.iter().any(&has) {
        other
    } else {
        ListId::Pack
    }
}

/// createUpkeep's state.
#[derive(Clone, Debug, Default)]
pub struct Upkeep {
    breaths: HashMap<i32, Breath>,
    last_now: Option<f64>,
    tended_at: Option<f64>,
    was_riding: bool,
    was_winded: bool,
    wear: WearAccount,
    dragon_breath: Breath,
    dragon_winded: bool,
    was_dragon: bool,
}

impl Upkeep {
    pub fn new() -> Self {
        Self::default()
    }
    fn breath_of(&mut self, horse: &Item) -> Breath {
        *self.breaths.entry(seed_key(horse)).or_default()
    }
    /// sayWorn: a wagon's state moved down a step, said in its tier's words.
    fn say_worn(d: &mut Doors, name: &str, after: &WagonState, wcare: &WagonUpkeepRules) {
        match after.key {
            "failing" => d.say(wagon_text::failing(name, wcare.wear_slows)),
            "rickety" => d.say(wagon_text::rickety(name, wcare.wear_slows)),
            _ => {}
        }
    }

    /// One frame, `dt` real seconds.
    pub fn tick(&mut self, d: &mut Doors, dt: f64, f: &Frame) {
        let t = d.now;
        if !t.is_finite() {
            return;
        }
        let skipped = self.last_now.is_some_and(|l| t - l >= SKIP_MINUTES);
        if let Some(care) = d.horse_care {
            birth_horses(d.items, &mut *d.rand);
            if skipped || self.tended_at.is_none_or(|a| t.floor() != a) {
                let since = self.tended_at.or(self.last_now);
                let where_ = d.where_;
                let r = tend_horses(d.items, t, since, where_, d.stores, &care);
                if r.ate > 0 {
                    d.say(steed::text::ate_on_the_road(r.ate));
                }
                if let Some(di) = d.dragon() {
                    let dw = d.dragon_where();
                    let dr = if d.bags_reached() {
                        tend_steed(d.items, di, t, since, dw, d.bags, &care)
                    } else {
                        tend_steed(d.items, di, t, since, dw, &mut Vec::new(), &care)
                    };
                    if dr.ate > 0 {
                        d.say(dragon_text::ate_on_the_road(dr.ate));
                    }
                }
                self.tended_at = Some(t.floor());
            }
            if skipped {
                self.breaths.clear();
                self.dragon_breath = Breath::default();
            }
            let riding = f.mode == "Horse";
            if let Some(h) = active_horse_item(d.items) {
                let horse = d.items[h].clone();
                if let Some(st) = steed_stats(&horse, t, &care) {
                    let b0 = self.breath_of(&horse);
                    let b = step_breath(
                        b0,
                        Some(&st.stats),
                        st.hunger,
                        riding && f.galloping,
                        riding && f.moving,
                        dt,
                        &care,
                    );
                    self.breaths.insert(seed_key(&horse), b);
                    if b.winded && !self.was_winded && riding {
                        d.say(steed::text::WINDED);
                    } else if !b.winded && self.was_winded && riding {
                        d.say(steed::text::RESTED);
                    }
                    self.was_winded = b.winded;
                    if riding && !self.was_riding && st.hunger != "fed" {
                        d.say(if st.hunger == "starving" { steed::text::STARVING } else { "Your horse is hungry." });
                    }
                }
            }
            self.was_riding = riding;
            let on_dragon = f.mode == "Dragon";
            let dst = d.dragon().and_then(|i| steed_stats(&d.items[i], t, &care));
            if let Some(dst) = dst {
                self.dragon_breath = step_breath(
                    self.dragon_breath,
                    Some(&dst.stats),
                    dst.hunger,
                    on_dragon && f.moving && (f.galloping || d.dragon_aloft),
                    on_dragon && f.moving,
                    dt,
                    &care,
                );
                if self.dragon_breath.winded && !self.dragon_winded && on_dragon {
                    d.say(dragon_text::WINDED);
                } else if !self.dragon_breath.winded && self.dragon_winded && on_dragon {
                    d.say(dragon_text::RESTED);
                }
                if on_dragon && !self.was_dragon && dst.hunger != "fed" {
                    d.say(if dst.hunger == "starving" { dragon_text::STARVING } else { dragon_text::HUNGRY });
                }
            }
            self.dragon_winded = self.dragon_breath.winded;
            self.was_dragon = on_dragon;
        } else {
            self.breaths.clear();
            self.was_riding = false;
            self.was_winded = false;
            self.tended_at = None;
            self.dragon_breath = Breath::default();
            self.dragon_winded = false;
            self.was_dragon = false;
            // Off, each steed's food clock is carried with the clock: on again, it stands where Off found it
            if let Some(l) = self.last_now.filter(|&l| t > l) {
                for h in d.items.iter_mut() {
                    if let Some(fed) = item::int(h, "horseFed").filter(|&x| x > 0.0) {
                        if is_steed_item(h) {
                            item::set(h, "horseFed", item::jnum(js::round(fed + (t - l))));
                        }
                    }
                }
            }
        }
        if let Some(wcare) = d.wagon_upkeep {
            if let Some(w) = active_wagon(d.items) {
                if f.wagon_goes && f.metres > 0.0 && f.metres < 1000.0 {
                    let wear = &mut self.wear;
                    let r = on_carried(&mut d.items[w], |c| {
                        let share = roll_wear(f.metres, wagon_kind_of(c).key, f.road, f.load);
                        wear.add(c, share)
                    });
                    if let Some(r) = r.filter(|r| r.after.key != r.before.key) {
                        let name = wagon_word(&carried(&d.items[w]));
                        Self::say_worn(d, name, r.after, &wcare);
                    }
                }
            }
        }
        self.last_now = Some(t);
    }

    /// The motor's ride pace, its ride base times this.
    pub fn ride_scale(&self, d: &Doors, mode: &str, load: f64) -> f64 {
        let t = d.now;
        let care = d.horse_care;
        if mode == "Horse" || mode == "Dragon" {
            let Some(care) = care else { return 1.0 };
            let who = if mode == "Dragon" { d.dragon() } else { active_horse_item(d.items) };
            return who
                .and_then(|i| steed_stats(&d.items[i], t, &care))
                .map_or(1.0, |st| steed_speed_scale(st.stats.speed, &care));
        }
        if mode == "Cart" {
            let mut k = 1.0;
            let w = active_wagon(d.items);
            if let (Some(wcare), Some(w)) = (d.wagon_upkeep, w) {
                k *= wagon_pace(&carried(&d.items[w]), &wcare);
            }
            if let (Some(care), Some(w)) = (care, w) {
                let n = usize::from(wagon_horses_of(Some(wagon_kind_of(&carried(&d.items[w])).key)));
                let strengths: Vec<f64> = horses_in(d.items)
                    .into_iter()
                    .take(n)
                    .filter_map(|h| steed_stats(&d.items[h], t, &care).map(|s| s.stats.strength))
                    .filter(|v| v.is_finite())
                    .collect();
                if !strengths.is_empty() {
                    let mean = strengths.iter().sum::<f64>() / strengths.len() as f64;
                    k *= team_draft_scale(mean, load, &care);
                }
            }
            return k;
        }
        1.0
    }

    /// The gallop gate: None for no word; `base` the mod's own word.
    pub fn gallop_gate(&mut self, d: &Doors, mode: &str, base: Option<bool>) -> Option<bool> {
        let care = d.horse_care?;
        if mode != "Horse" && mode != "Dragon" {
            return None;
        }
        if base == Some(false) {
            return Some(false);
        }
        if mode == "Dragon" {
            return match d.dragon().and_then(|i| steed_stats(&d.items[i], d.now, &care)) {
                Some(st) => Some(can_gallop(&self.dragon_breath, st.hunger)),
                None => base,
            };
        }
        let Some(h) = active_horse_item(d.items) else { return base };
        let horse = d.items[h].clone();
        let Some(st) = steed_stats(&horse, d.now, &care) else { return base };
        let b = self.breath_of(&horse);
        Some(can_gallop(&b, st.hunger))
    }
    /// The walk (HORSE-WALK): the horse walks unless it gallops wherever horse care rules its gallop.
    pub fn ride_walks(&self, d: &Doors, mode: &str, run_asked: bool) -> bool {
        let Some(care) = d.horse_care else { return false };
        if mode != "Horse" && mode != "Dragon" {
            return false;
        }
        if run_asked && !care.refused_run_walks {
            return false;
        }
        let who = if mode == "Dragon" { d.dragon() } else { active_horse_item(d.items) };
        who.and_then(|i| steed_stats(&d.items[i], d.now, &care)).is_some()
    }
    /// Whether the rider pays the gallop's fatigue.
    pub fn rider_pays_gallop(&self, d: &Doors, mode: &str) -> bool {
        !(d.horse_care.is_some()
            && ((mode == "Horse" && active_horse_item(d.items).is_some())
                || (mode == "Dragon" && d.dragon().is_some())))
    }
    /// The HUD's bar while riding.
    pub fn bar(&mut self, d: &Doors, mode: &str) -> Option<Bar> {
        let care = d.horse_care?;
        if mode != "Horse" && mode != "Dragon" {
            return None;
        }
        let i = if mode == "Dragon" { d.dragon() } else { active_horse_item(d.items) }?;
        let horse = d.items[i].clone();
        let st = steed_stats(&horse, d.now, &care)?;
        let b = if mode == "Dragon" { self.dragon_breath } else { self.breath_of(&horse) };
        let amount = breath_share(&b, Some(&st.stats));
        Some(Bar { amount, low: b.winded || amount < BREATH_LOW || st.hunger == "starving" })
    }
    fn wear_by(d: &mut Doors, share: f64) -> Option<Wore> {
        let wcare = d.wagon_upkeep?;
        let w = active_wagon(d.items)?;
        let r = on_carried(&mut d.items[w], |c| wear_wagon(c, share));
        if let Some(r) = r.filter(|r| r.after.key != r.before.key) {
            let name = wagon_word(&carried(&d.items[w]));
            Self::say_worn(d, name, r.after, &wcare);
        }
        r
    }
    /// A journey of `days`, the wagon with it: worn by the day.
    pub fn journey(&self, d: &mut Doors, days: f64) -> Option<Wore> {
        Self::wear_by(d, journey_wear(days))
    }
    /// The watch carried the wagon off.
    pub fn thrown(&self, d: &mut Doors) -> Option<Wore> {
        Self::wear_by(d, THROWN_WEAR)
    }

    fn supplies(d: &Doors) -> Supplies {
        let mut out = Supplies::default();
        for it in d.items.iter().chain(d.stores.iter()) {
            match steed_food_of(it).map(|f| f.key) {
                Some("oats") => out.oats += item::stack(it),
                Some("apple") => out.apples += item::stack(it),
                _ => {}
            }
            if is_wagon_kit_item(it) {
                out.kits += item::stack(it);
            }
        }
        let bags: &[Item] = if d.bags_reached() { d.bags.as_slice() } else { &[] };
        for it in d.items.iter().chain(bags.iter()) {
            if is_dwarven_oil_item(it) {
                out.oil += item::stack(it);
            }
        }
        out
    }
    fn wagon_card(w: &Item, wcare: &WagonUpkeepRules) -> WagonCard {
        let c = carried(w);
        let s = wagon_state(&c);
        let share = wagon_soundness(&c);
        WagonCard {
            name: wagon_word(&c),
            state: s.name,
            state_key: s.key,
            tone: s.tone,
            condition: wagon_condition(&c),
            max: wagon_condition_max(&c),
            share,
            tier: Some(wcare.id),
            wear_slows: wcare.wear_slows,
            kit_works: share < WAGON_KIT_CEILING,
            mend: mend_price(&c, false),
            mend_away: mend_price(&c, true),
        }
    }

    /// The Stable card's horses and wagon (every horse owned, its care only where horse care rules).
    pub fn model(&mut self, d: &Doors, near: bool, name: &str) -> Model {
        let t = d.now;
        let care = d.horse_care;
        let wcare = d.wagon_upkeep;
        let mut out = Model {
            horse_care: care.is_some(),
            tier: care.map(|c| c.id),
            hunger_costs: care.is_some_and(|c| c.hunger_costs),
            wagon_upkeep: wcare.is_some(),
            near,
            horses: Vec::new(),
            wagon: None,
            dragon: None,
            supplies: Self::supplies(d),
        };
        for (i, h) in horses_in(d.items).into_iter().enumerate() {
            let horse = d.items[h].clone();
            let mut own = HorseCard {
                i,
                ridden: i == 0,
                name: if i == 0 && !name.is_empty() { Some(name.into()) } else { None },
                look: describe_horse_look(&horse_look_of(Some(&horse))),
                care: None,
            };
            let Some(care) = care else {
                out.horses.push(own);
                continue;
            };
            let Some(st) = steed_stats(&horse, t, &care) else { continue };
            let (breath, winded) = if i == 0 {
                let b = self.breath_of(&horse);
                (breath_share(&b, Some(&st.stats)), b.winded)
            } else {
                (1.0, false)
            };
            own.care = Some(care_card(&st, fed_until(&horse), t, breath, winded));
            out.horses.push(own);
        }
        if let (Some(wcare), Some(w)) = (wcare, active_wagon(d.items)) {
            out.wagon = Some(Self::wagon_card(&d.items[w], &wcare));
        }
        out.dragon = care.and_then(|care| {
            let di = d.dragon()?;
            let st = steed_stats(&d.items[di], t, &care)?;
            let breath = breath_share(&self.dragon_breath, Some(&st.stats));
            Some(DragonCard {
                care: care_card(&st, fed_until(&d.items[di]), t, breath, self.dragon_breath.winded),
                near: d.bags_reached(),
            })
        });
        out
    }

    /// The saddle panel's read: the horse ridden, or the team's hungriest, and the wagon.
    pub fn saddle(&mut self, d: &Doors, mode: &str) -> Saddle {
        let t = d.now;
        let mut out = Saddle { horse: None, wagon: None, supplies: Self::supplies(d) };
        if let Some(care) = d.horse_care {
            if let Some(h) = active_horse_item(d.items) {
                let horse = d.items[h].clone();
                if let Some(st) = steed_stats(&horse, t, &care) {
                    let riding = mode == "Horse";
                    let b = self.breath_of(&horse);
                    let horses = horses_in(d.items);
                    let team: Vec<usize> = match active_wagon(d.items) {
                        Some(w) if !riding => {
                            let n = usize::from(wagon_horses_of(Some(wagon_kind_of(&carried(&d.items[w])).key)));
                            horses.iter().copied().take(n.max(1)).collect()
                        }
                        _ => vec![h],
                    };
                    let fed = |i: usize| fed_until(&d.items[i]).unwrap_or(f64::INFINITY);
                    let needy = team.iter().copied().fold(h, |a, x| if fed(x) < fed(a) { x } else { a });
                    let ns = steed_stats(&d.items[needy], t, &care).unwrap_or_else(|| st.clone());
                    let (fed_hours, full) = hours_of(fed_until(&d.items[needy]), t);
                    out.horse = Some(SaddleHorse {
                        breath: if riding { Some(breath_share(&b, Some(&st.stats))) } else { None },
                        winded: riding && b.winded,
                        hunger: hunger_by_key(ns.hunger).map_or("Fed", |x| x.name),
                        hunger_key: ns.hunger,
                        fed_hours,
                        full,
                        feed: horses.iter().position(|&x| x == needy).unwrap_or(0),
                        team: team.len(),
                        tier: st.tier,
                        bond: st.bond,
                        way: bond_way(st.bond),
                        hunger_costs: care.hunger_costs,
                    });
                }
            }
        }
        if let Some(wcare) = d.wagon_upkeep {
            if let Some(w) = active_wagon(d.items) {
                out.wagon = Some(Self::wagon_card(&d.items[w], &wcare));
            }
        }
        out
    }

    fn feed_from(
        d: &mut Doors,
        horse: usize,
        kind: &str,
        who: &str,
        from: ListId,
        piece: Option<usize>,
        care: &HorseCareRules,
    ) -> Said {
        let r = match from {
            ListId::Pack => feed_horse(d.items, horse, kind, d.now, who, None, piece, care),
            ListId::Stores => feed_horse(d.items, horse, kind, d.now, who, Some(&mut *d.stores), piece, care),
            ListId::Bags => feed_horse(d.items, horse, kind, d.now, who, Some(&mut *d.bags), piece, care),
        };
        said(r.ok, r.text)
    }

    /// The Stable card's acts: 'ride', 'feed', 'treat', 'feedDragon', 'kit'. `arg` the horse's index among the horses.
    pub fn act(&mut self, d: &mut Doors, verb: &str, arg: f64, o: &ActOpts) -> Said {
        let n = js::to_int32(arg);
        if verb == "ride" {
            if n < 0 {
                return said(false, steed::text::NO_HORSE);
            }
            return choose_ridden_horse(d.items, n as usize);
        }
        if verb == "feed" || verb == "treat" || verb == "feedDragon" {
            let Some(care) = d.horse_care else { return said(false, "Not here.") };
            if verb == "feedDragon" {
                let Some(di) = d.dragon() else { return said(false, dragon_text::NONE) };
                let Some(k) = d.dragon_keep.filter(|k| k.reachable()) else {
                    return said(false, dragon_text::NOT_HERE);
                };
                let who = if k.title.is_empty() { dragon_text::YOUR_DRAGON.to_string() } else { k.title.clone() };
                let from = o.from.unwrap_or_else(|| first_with(d, is_dwarven_oil_item, ListId::Bags));
                return Self::feed_from(d, di, "oil", &who, from, o.piece, &care);
            }
            let horses = horses_in(d.items);
            let Some(&h) = usize::try_from(n).ok().and_then(|i| horses.get(i)) else {
                return said(false, steed::text::NO_HORSE);
            };
            if o.stabled {
                return said(false, steed::text::STABLED);
            }
            if !o.near {
                return said(false, steed::text::NOT_HERE);
            }
            let kind = if verb == "feed" { "oats" } else { "apple" };
            let from = o
                .from
                .unwrap_or_else(|| first_with(d, |x| steed_food_of(x).is_some_and(|f| f.key == kind), ListId::Stores));
            let who = if n == 0 { o.who.clone() } else { "Your horse".to_string() };
            return Self::feed_from(d, h, kind, &who, from, o.piece, &care);
        }
        if verb == "kit" {
            if d.wagon_upkeep.is_none() {
                return said(false, "Not here.");
            }
            let Some(w) = active_wagon(d.items) else { return said(false, wagon_text::NO_WAGON) };
            if !o.wagon_near {
                return said(false, wagon_text::kit_not_near(wagon_word(&carried(&d.items[w]))));
            }
            let from = o.from.unwrap_or_else(|| first_with(d, is_wagon_kit_item, ListId::Stores));
            let kit = {
                let list: &[Item] = match from {
                    ListId::Pack => d.items.as_slice(),
                    ListId::Stores => d.stores.as_slice(),
                    ListId::Bags => d.bags.as_slice(),
                };
                o.piece
                    .filter(|&i| i < list.len() && is_wagon_kit_item(&list[i]))
                    .or_else(|| list.iter().position(is_wagon_kit_item))
            };
            let Some(kit) = kit else { return said(false, wagon_text::NO_KIT) };
            let (ok, text) = on_carried(&mut d.items[w], kit_mend_wagon);
            if !ok {
                return said(false, text);
            }
            let wagon = d.items[w].clone();
            let list: &mut Vec<Item> = match from {
                ListId::Pack => &mut *d.items,
                ListId::Stores => &mut *d.stores,
                ListId::Bags => &mut *d.bags,
            };
            let used = list[kit].clone();
            item::spend(list, kit);
            d.out.told.push((used, vec![wagon]));
            d.out.passed.push(60.0);
            return said(true, text);
        }
        said(false, "Not here.")
    }

    /// The yard's price to mend the wagon driven (`away` it is not at the yard), or 0.
    pub fn mend_price(&self, d: &Doors, away: bool) -> f64 {
        active_wagon(d.items).map_or(0.0, |w| mend_price(&carried(&d.items[w]), away))
    }
    /// The ridden horse's breath (tests).
    pub fn breath_of_ridden(&mut self, d: &Doors) -> Option<Breath> {
        let h = active_horse_item(d.items)?;
        let horse = d.items[h].clone();
        Some(self.breath_of(&horse))
    }
    /// The dragon's breath.
    pub fn dragon_breath(&self) -> Breath {
        self.dragon_breath
    }
    /// Whether the dragon is winded where horse care rules it (src/player/dragonRide.js's winded source).
    pub fn dragon_winded(&self, d: &Doors) -> bool {
        d.horse_care.is_some() && d.dragon().is_some() && self.dragon_breath.winded
    }
    /// A load, a new character: every breath fresh, no span to catch up.
    pub fn reset(&mut self) {
        *self = Upkeep::default();
    }

    /// registerUpkeepUses: an inventory's Use on the three items - None where the switch is off (no use, the item
    /// stays), else the act's line. `piece` the item's index in `from`; `reach` upkeepReach's.
    pub fn use_item(
        &mut self,
        d: &mut Doors,
        template: f64,
        from: ListId,
        piece: usize,
        reach: &ActOpts,
    ) -> Option<String> {
        let o = ActOpts { from: Some(from), piece: Some(piece), ..reach.clone() };
        if template == OATS {
            d.horse_care?;
            return Some(self.act(d, "feed", 0.0, &o).text);
        }
        if template == DWARVEN_OIL {
            d.horse_care?;
            let o = ActOpts { from: Some(from), piece: Some(piece), ..ActOpts::default() };
            return Some(self.act(d, "feedDragon", 0.0, &o).text);
        }
        if template == WAGON_KIT {
            d.wagon_upkeep?;
            return Some(self.act(d, "kit", 0.0, &o).text);
        }
        None
    }
}

/// Horse Cart and Cargo's Stable view, as horseWhereOf reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StableView {
    pub persistence: bool,
    pub has_horse: bool,
    pub transport: String,
    pub horse_mode: i64,
    pub wagon_mode: i64,
    pub horse_stabled: bool,
    pub horse_name: String,
}
/// horseWhereOf: the keep a horse is in - 'with', 'waiting' or 'stabled'.
pub fn horse_where_of(view: Option<&StableView>) -> &'static str {
    let Some(v) = view.filter(|v| v.persistence && v.has_horse) else { return "with" };
    if v.transport == transport::HORSE || v.transport == transport::CART {
        return "with";
    }
    if v.horse_mode == horse_mode::FOLLOWING_PLAYER {
        return "with";
    }
    if v.wagon_mode == wagon_mode::FOLLOWING_PLAYER && v.horse_mode == horse_mode::HITCHED_TO_WAGON {
        return "with";
    }
    if v.horse_mode == horse_mode::LOOSE_STATIONARY {
        return "waiting";
    }
    if v.horse_mode == horse_mode::HITCHED_TO_WAGON && v.wagon_mode == wagon_mode::DEPLOYED {
        return "waiting";
    }
    if v.horse_stabled {
        "stabled"
    } else {
        "with"
    }
}
/// upkeepReach: a horse fed by hand only within the mod's mount reach and never at the stable; a kit spent only where
/// the wagon's load is reached. `view` the runtime's Stable view (None with the mod off).
pub fn upkeep_reach(view: Option<&StableView>, can_mount: bool, wagon_accessible: bool) -> ActOpts {
    let persistent = view.is_some_and(|v| v.persistence);
    ActOpts {
        near: !persistent || can_mount,
        stabled: horse_where_of(view) == "stabled",
        wagon_near: !persistent || wagon_accessible,
        who: view.map(|v| v.horse_name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Your horse".into()),
        from: None,
        piece: None,
    }
}
/// horsesBorn: whether a pack's horses all carry a seed.
pub fn horses_born(items: &[Item]) -> bool {
    items.iter().filter(|it| is_horse_item(it)).all(|h| item::int(h, "horseSeed").is_some_and(|s| s > 0.0))
}
