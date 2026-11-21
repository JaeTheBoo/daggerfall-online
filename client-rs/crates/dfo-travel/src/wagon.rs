//! Wagons and horses, their rules but not their motion (the motor crate moves them): the kinds and their teams
//! (src/systems/wagon/wagonKinds.js), wear and mending (src/systems/wagon/wagonUpkeep.js), and the Horse Cart and Cargo
//! rules a journey and the cargo's look read (src/systems/horse/horseCartLaw.js).

use crate::js;
use crate::js::JsMath;
use crate::survival::CarriedItem;

/// The Small Cart's template: every wagon is one, its kind kept on the item.
pub const TRANSPORT_SMALL_CART: i64 = 93;
pub const TRANSPORT_HORSE: i64 = 94;
/// The Small Cart's hit points (its template's), a wagon's whole condition.
pub const WAGON_HIT_POINTS: f64 = 1400.0;
pub const SMALL_CART_KG: f64 = 750.0;

/// A kind of wagon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WagonKind {
    pub key: &'static str,
    pub name: &'static str,
    /// What it carries, kg.
    pub kg: f64,
    pub value: f64,
    pub floor: f64,
    /// How far behind the horse it hitches.
    pub hitch: f64,
    pub seats: u8,
    pub enterable: bool,
    pub icon: u32,
    pub rank: u8,
    /// Horses it needs.
    pub horses: u8,
}
pub const WAGON_KINDS: [WagonKind; 3] = [
    WagonKind {
        key: "cart",
        name: "Small Cart",
        kg: SMALL_CART_KG,
        value: 150.0,
        floor: 150.0,
        hitch: 3.8,
        seats: 0,
        enterable: false,
        icon: 112490,
        rank: 0,
        horses: 1,
    },
    WagonKind {
        key: "openWagon",
        name: "Open Wagon",
        kg: 1500.0,
        value: 9000.0,
        floor: 900.0,
        hitch: 7.1,
        seats: 4,
        enterable: false,
        icon: 112491,
        rank: 1,
        horses: 2,
    },
    WagonKind {
        key: "caravan",
        name: "Caravan",
        kg: 2000.0,
        value: 25000.0,
        floor: 2500.0,
        hitch: 7.7,
        seats: 0,
        enterable: true,
        icon: 112492,
        rank: 2,
        horses: 2,
    },
];

/// A kind by its key, if it is one.
pub fn valid_wagon_kind(k: &str) -> Option<&'static WagonKind> {
    WAGON_KINDS.iter().find(|w| w.key == k)
}
fn kind_or_cart(k: Option<&str>) -> &'static WagonKind {
    k.and_then(valid_wagon_kind).unwrap_or(&WAGON_KINDS[0])
}
/// A kind's number on the wire (an unknown kind is a cart).
pub fn wagon_kind_code(k: Option<&str>) -> usize {
    WAGON_KINDS.iter().position(|w| w.key == kind_or_cart(k).key).unwrap_or(0)
}
/// The kind a wire number names (a cart for anything else).
pub fn wagon_kind_of_code(c: f64) -> &'static str {
    if js::is_integer(c) && c >= 0.0 && (c as usize) < WAGON_KINDS.len() {
        WAGON_KINDS[c as usize].key
    } else {
        "cart"
    }
}
pub fn is_wagon_item(item: &CarriedItem) -> bool {
    item.template_index == TRANSPORT_SMALL_CART
}
/// The item's kind.
pub fn wagon_kind_of(item: &CarriedItem) -> &'static WagonKind {
    kind_or_cart(item.wagon_kind.as_deref())
}
/// The best wagon carried (the highest kind; the first of its kind).
pub fn active_wagon_item(items: &[CarriedItem]) -> Option<usize> {
    let mut best: Option<(usize, u8)> = None;
    for (i, it) in items.iter().enumerate().filter(|(_, it)| is_wagon_item(it)) {
        let r = wagon_kind_of(it).rank;
        if best.is_none_or(|(_, b)| r > b) {
            best = Some((i, r));
        }
    }
    best.map(|(i, _)| i)
}
pub fn active_wagon_kind(items: &[CarriedItem]) -> Option<&'static WagonKind> {
    active_wagon_item(items).map(|i| wagon_kind_of(&items[i]))
}
pub fn wagon_kg_limit_of(k: Option<&str>) -> f64 {
    kind_or_cart(k).kg
}
pub fn wagon_hitch_of(k: Option<&str>) -> f64 {
    kind_or_cart(k).hitch
}
pub fn wagon_horses_of(k: Option<&str>) -> u8 {
    kind_or_cart(k).horses
}
pub fn horse_count_of(items: &[CarriedItem]) -> usize {
    items.iter().filter(|i| i.template_index == TRANSPORT_HORSE).count()
}
/// The line when a wagon has horses but too few to pull it.
pub fn wagon_team_short(items: &[CarriedItem]) -> Option<String> {
    let kind = active_wagon_kind(items)?;
    let have = horse_count_of(items);
    (have > 0 && have < usize::from(kind.horses)).then(|| {
        format!(
            "Your {} needs {} to pull it. Buy another at a town's Stable.",
            kind.name,
            if kind.horses == 2 { "two horses" } else { "a horse" }
        )
    })
}
/// A new wagon of a kind, as a stable sells it.
pub fn new_wagon_item(k: Option<&str>) -> CarriedItem {
    let kind = kind_or_cart(k);
    let mut it = CarriedItem {
        group: Some("Transportation".into()),
        template_index: TRANSPORT_SMALL_CART,
        ..CarriedItem::default()
    };
    if kind.key != "cart" {
        it.wagon_kind = Some(kind.key.into());
        it.value = Some(kind.value);
    }
    it
}
/// A bigger wagon's own name (the cart keeps its template's).
pub fn wagon_item_name(item: &CarriedItem) -> Option<&'static str> {
    let kind = item.wagon_kind.as_deref().and_then(valid_wagon_kind)?;
    (is_wagon_item(item) && kind.key != "cart").then_some(kind.name)
}
pub fn stable_wagon_name(k: Option<&str>) -> &'static str {
    match k.and_then(valid_wagon_kind).map(|w| w.key) {
        Some("openWagon") => "Your open wagon",
        Some("caravan") => "Your caravan",
        _ => "Your wagon",
    }
}

// ---- wear and mending ----

/// A wagon's whole condition.
pub fn wagon_condition_max(item: &CarriedItem) -> f64 {
    match item.max_condition {
        Some(m) if js::is_integer(m) && m > 0.0 => m,
        _ => WAGON_HIT_POINTS,
    }
}
pub fn wagon_condition(item: &CarriedItem) -> f64 {
    match item.current_condition {
        Some(c) if js::is_integer(c) => c.clamp(0.0, wagon_condition_max(item)),
        _ => wagon_condition_max(item),
    }
}
pub fn wagon_soundness(item: &CarriedItem) -> f64 {
    wagon_condition(item) / wagon_condition_max(item)
}
/// An unworn item's condition, minted: a wagon with no maximum yet gets its template's, whole.
pub fn mint_condition(item: &mut CarriedItem) {
    if item.max_condition.is_none() {
        let max = if is_wagon_item(item) { WAGON_HIT_POINTS } else { 0.0 };
        item.max_condition = Some(max);
        item.current_condition = Some(max);
    }
}

/// A wagon's state by its soundness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WagonState {
    pub key: &'static str,
    pub min: f64,
    pub name: &'static str,
    pub tone: &'static str,
    /// Its pace when wear slows.
    pub pace: f64,
}
pub const WAGON_STATES: [WagonState; 4] = [
    WagonState { key: "sound", min: 0.6, name: "Sound", tone: "", pace: 1.0 },
    WagonState { key: "worn", min: 0.3, name: "Worn", tone: "", pace: 1.0 },
    WagonState { key: "rickety", min: 0.1, name: "Rickety", tone: "is-hurt", pace: 0.85 },
    WagonState { key: "failing", min: 0.0, name: "Failing", tone: "is-hurt", pace: 0.7 },
];
pub fn wagon_state(item: &CarriedItem) -> &'static WagonState {
    let s = wagon_soundness(item);
    WAGON_STATES.iter().find(|w| s >= w.min).unwrap_or(&WAGON_STATES[3])
}

pub const WEAR_A_KM: f64 = 0.01;
pub const OFFROAD: f64 = 2.5;
pub const LOAD_WEAR: f64 = 0.75;
pub const JOURNEY_WEAR_A_DAY: f64 = 0.01;
pub const JOURNEY_WEAR_MAX: f64 = 0.2;
pub const THROWN_WEAR: f64 = 0.1;
pub const WEAR_FLOOR: f64 = 1.0;
/// How hard a kind wears.
pub fn kind_wear(k: &str) -> f64 {
    match k {
        "openWagon" => 0.85,
        "caravan" => 0.7,
        _ => 1.0,
    }
}
/// The share of a wagon's condition `metres` of rolling wears, on a road or off it, under a load (0..1).
pub fn roll_wear(metres: f64, kind: &str, road: bool, load: f64) -> f64 {
    if metres.is_nan() || metres <= 0.0 {
        return 0.0;
    }
    let l = if load.is_nan() { 0.0 } else { load.clamp(0.0, 1.0) };
    (metres / 1000.0) * WEAR_A_KM * (if road { 1.0 } else { OFFROAD }) * (1.0 + LOAD_WEAR * l) * kind_wear(kind)
}
/// The share a fast journey of `days` wears.
pub fn journey_wear(days: f64) -> f64 {
    let d = if days.is_nan() { 0.0 } else { days.js_max(0.0) };
    JOURNEY_WEAR_MAX.js_min(d * JOURNEY_WEAR_A_DAY)
}
/// A wagon's state before and after it wore.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wore {
    pub before: &'static WagonState,
    pub after: &'static WagonState,
}
/// Wears a share of a wagon's condition (never below the floor). `None` when nothing changed.
pub fn wear_wagon(item: &mut CarriedItem, share: f64) -> Option<Wore> {
    if !is_wagon_item(item) || share.is_nan() || share <= 0.0 {
        return None;
    }
    mint_condition(item);
    let before = wagon_state(item);
    let (max, now) = (wagon_condition_max(item), wagon_condition(item));
    let after = now.js_min(WEAR_FLOOR).js_max(js::round(now - share * max));
    if after == now {
        return None;
    }
    item.current_condition = Some(after);
    Some(Wore { before, after: wagon_state(item) })
}
/// Wear owed in fractions of a point, paid as whole points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WearAccount {
    owed: f64,
}
impl WearAccount {
    /// Adds a share of wear to one wagon's account, and wears the whole points.
    pub fn add(&mut self, item: &mut CarriedItem, share: f64) -> Option<Wore> {
        if !is_wagon_item(item) || share.is_nan() || share <= 0.0 {
            return None;
        }
        let max = wagon_condition_max(item);
        let total = self.owed + share * max;
        let whole = total.floor();
        self.owed = total - whole;
        if whole > 0.0 {
            wear_wagon(item, whole / max)
        } else {
            None
        }
    }
    /// The fraction of a point still owed.
    pub fn owed(&self) -> f64 {
        self.owed
    }
}

pub const MEND_SHARE: f64 = 0.12;
pub const MEND_LEAST: f64 = 40.0;
pub const MEND_FETCH: f64 = 0.5;
pub const KIT_MEND: f64 = 0.25;
pub const WAGON_KIT_CEILING: f64 = 0.6;
pub const KIT_MINUTES: f64 = 60.0;

/// A Wagon Yard's price to make a wagon whole (half again to fetch one left away).
pub fn mend_price(item: &CarriedItem, away: bool) -> f64 {
    if !is_wagon_item(item) {
        return 0.0;
    }
    let lacks = 1.0 - wagon_soundness(item);
    if lacks <= 0.0 {
        return 0.0;
    }
    let whole = MEND_LEAST.js_max(js::round(MEND_SHARE * wagon_kind_of(item).value));
    js::round(whole * lacks * if away { 1.0 + MEND_FETCH } else { 1.0 }).js_max(1.0)
}
/// The wagon's word in a line.
pub fn wagon_word(item: &CarriedItem) -> &'static str {
    wagon_kind_of(item).name
}
/// Makes a wagon whole; answers the condition it had.
pub fn mend_wagon(item: &mut CarriedItem) -> Option<f64> {
    if !is_wagon_item(item) {
        return None;
    }
    mint_condition(item);
    let had = wagon_condition(item);
    item.current_condition = Some(wagon_condition_max(item));
    Some(had)
}
/// A kit's hour of mending: a quarter back, never past the kit's ceiling. Answers whether it mended, and the line.
pub fn kit_mend_wagon(item: &mut CarriedItem) -> (bool, String) {
    if !is_wagon_item(item) {
        return (false, "You do not own a wagon.".into());
    }
    mint_condition(item);
    let (max, now) = (wagon_condition_max(item), wagon_condition(item));
    let top = js::round(WAGON_KIT_CEILING * max);
    let word = wagon_word(item);
    if now >= top {
        return (false, format!("A kit will do no more for your {word}. A Wagon Yard can make it whole."));
    }
    item.current_condition = Some(top.js_min(now + js::round(KIT_MEND * max)));
    let pct = js::round(wagon_soundness(item) * 100.0);
    (true, format!("You spend an hour mending your {word}. It is {}% sound.", js::num_str(pct)))
}

/// What a wagon upkeep tier turns on (src/systems/upkeep/upkeepTiers.js WAGON_UPKEEP_RULES).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WagonUpkeepRules {
    pub id: &'static str,
    /// Wear slows a wagon.
    pub wear_slows: bool,
    /// Wear lowers a wagon's price.
    pub wear_prices: bool,
    /// A sound wagon's pace.
    pub sound_pace: f64,
}
pub const WAGON_UPKEEP_BOONS: WagonUpkeepRules =
    WagonUpkeepRules { id: "boons", wear_slows: false, wear_prices: false, sound_pace: 1.1 };
pub const WAGON_UPKEEP_HARD: WagonUpkeepRules =
    WagonUpkeepRules { id: "hard", wear_slows: true, wear_prices: true, sound_pace: 1.0 };

/// A wagon's pace multiplier (1 for anything not a wagon).
pub fn wagon_pace(item: &CarriedItem, rules: &WagonUpkeepRules) -> f64 {
    if !is_wagon_item(item) {
        return 1.0;
    }
    let s = wagon_state(item);
    (if rules.wear_slows { s.pace } else { 1.0 }) * if s.key == "sound" { rules.sound_pace } else { 1.0 }
}
/// Does a wagon sell at its whole price, worn or not?
pub fn wagon_sold_whole(item: &CarriedItem, rules: &WagonUpkeepRules) -> bool {
    is_wagon_item(item) && !rules.wear_prices
}

// ---- Horse Cart and Cargo's rules ----

/// Where the wagon is (WagonLocationMode).
pub mod wagon_mode {
    pub const NONE: i64 = 0;
    pub const WITH_PLAYER: i64 = 1;
    pub const DEPLOYED: i64 = 2;
    pub const FOLLOWING_PLAYER: i64 = 3;
}
/// Where the horse is (HorseMode).
pub mod horse_mode {
    pub const HITCHED_TO_WAGON: i64 = 0;
    pub const LOOSE_STATIONARY: i64 = 1;
    pub const WITH_PLAYER: i64 = 2;
    pub const NONE: i64 = 3;
    pub const FOLLOWING_PLAYER: i64 = 4;
}
pub const HORSE_NAME_MAX: usize = 31;
pub const DEFAULT_HORSE_FOLLOW_DISTANCE: f64 = 3.0;
pub const MIN_HORSE_FOLLOW_DISTANCE: f64 = 2.0;
pub const MAX_HORSE_FOLLOW_DISTANCE: f64 = 8.0;
pub const CARGO_TIERS: [u8; 4] = [25, 50, 75, 90];

/// A horse's name: trimmed, at most 31 characters (UTF-16 units, as the JS counts).
pub fn normalize_horse_name(s: &str) -> String {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let units: Vec<u16> = t.encode_utf16().collect();
    if units.len() > HORSE_NAME_MAX {
        String::from_utf16_lossy(&units[..HORSE_NAME_MAX])
    } else {
        t.to_string()
    }
}
pub fn is_horse_transport_available(persistence: bool, has_horse: bool, horse_reachable: bool) -> bool {
    has_horse && (!persistence || horse_reachable)
}
pub fn is_cart_transport_available(persistence: bool, has_cart: bool, has_horse: bool, team_reachable: bool) -> bool {
    has_cart && (!persistence || (has_horse && team_reachable))
}
pub fn is_hitched_team_following(wm: i64, hm: i64) -> bool {
    wm == wagon_mode::FOLLOWING_PLAYER && hm == horse_mode::HITCHED_TO_WAGON
}
/// Does the horse (or the hitched team) come along on a fast journey?
pub fn horse_travels_with_fast_travel(wm: i64, hm: i64, following_travels: bool) -> bool {
    following_travels && (hm == horse_mode::FOLLOWING_PLAYER || is_hitched_team_following(wm, hm))
}
/// Where the wagon and the horse stay when a journey leaves without them: (wagon mode, horse mode).
pub fn resolve_fast_travel_departure_modes(wm: i64, hm: i64, travels: bool) -> (i64, i64) {
    if travels {
        (wm, hm)
    } else if is_hitched_team_following(wm, hm) {
        (wagon_mode::DEPLOYED, hm)
    } else if hm == horse_mode::FOLLOWING_PLAYER {
        (wm, horse_mode::LOOSE_STATIONARY)
    } else {
        (wm, hm)
    }
}
/// The follow distance clamped to 2..8 (2 for anything not a number).
pub fn clamp_horse_follow_distance(v: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    MIN_HORSE_FOLLOW_DISTANCE.js_max(MAX_HORSE_FOLLOW_DISTANCE.js_min(v))
}
/// The cargo's look: how full a wagon is, 0, 25, 50, 75 or 90.
pub fn cargo_tier(weight: f64, limit: f64) -> u8 {
    if limit.is_nan() || limit <= 0.0 || weight.is_nan() {
        return 0;
    }
    let f = (weight / limit).clamp(0.0, 1.0);
    CARGO_TIERS.iter().rev().copied().find(|&t| f >= f64::from(t) / 100.0).unwrap_or(0)
}
