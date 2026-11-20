//! The camp (src/systems/survival/camp.js): a tent or a fire set on the ground. Where one may go, its record and fire,
//! a night's fuel, packing and striking, cooking, the menu and the eye's line, a camp on a boat's deck, and the wire.
//!
//! The pool, the renderer and the item mint are the host's. Trig is V8's (`dfo_motor::jsmath`).

use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js::{is_safe_integer, num_str, round, to_int32, JsMath};
use crate::rest_items::{self, EMBER_JAR_MINUTES};
use crate::survival::{self, template, CarriedItem};

pub const TENT_MODEL: i64 = 41606;
pub const FIRE_FLAT: (i64, i64) = (210, 1);
pub const FIRE_LIGHT_RANGE: f64 = 12.0;
pub const CAMP_REACH: f64 = 3.2;
pub const BY_FIRE_REACH: f64 = 4.0;
pub const PLACE_AHEAD: f64 = 2.5;
pub const TENT_BEHIND: f64 = 2.2;
pub const GROUND_PROBE: f64 = 6.0;
pub const FIRE_MINUTES: f64 = 480.0;
pub const COOK_MINUTES: f64 = 30.0;
pub const SKILLET_COOK_MINUTES: f64 = 15.0;
pub const CAMPS_PER_OWNER: f64 = 4.0;
pub const DECK_LOCAL_BOUND: f64 = 120.0;
pub const DECK_LOCAL_Y_BOUND: f64 = 60.0;
/// The wire's pose bounds (wire.js POSE_BOUND, POSE_Y_BOUND).
pub const POSE_BOUND: f64 = 268_435_456.0;
pub const POSE_Y_BOUND: f64 = 1e5;
/// A fresh Camping Equipment's uses and a fresh Campfire's fuel (the survival templates' hit points).
pub const CAMPING_USES: f64 = 50.0;
pub const CAMPFIRE_USES: f64 = 8.0;

pub mod text {
    pub const NO_TENT_BELOW: &str = "There is no room to pitch a tent down here. A fire will do.";
    pub const IN_WATER: &str = "You cannot make camp in the water.";
    pub const NO_GROUND: &str = "There is no level ground here.";
    pub const STRUCK_CAMP: &str = "Your oldest camp is packed away.";
    pub const STRUCK_FIRE: &str = "Your oldest Campfire is packed away.";
    pub const STRUCK_OUT: &str = "Your oldest fire is put out.";
    pub const PACKED_WITH_BOAT: &str = "Your camp aboard was struck and stowed in your pack.";
    pub const NO_SPOT: &str = "You cannot find anywhere to make camp.";
    pub const PITCHED: &str = "You pitch your tent and light a fire.";
    pub const LIT: &str = "You light a campfire.";
    pub const PACKED: &str = "You pack up your camp.";
    pub const STAMPED: &str = "You stamp out the fire.";
    pub const NOT_YOURS: &str = "This is not your camp to pack.";
    pub const STOKED: &str = "You stoke the fire.";
    pub const COLD: &str = "The fire has burned down to embers.";
    pub const WORN_OUT: &str = "Your camping equipment is worn out.";
    pub const NOTHING_TO_COOK: &str = "You have nothing to cook.";
    pub const SEE_OWN_CAMP: &str = "You see your camp.";
    pub const SEE_CAMP: &str = "You see a camp.";
    pub const SEE_OWN_FIRE: &str = "You see your Campfire.";
    pub const SEE_FIRE: &str = "You see a campfire.";
    pub const SEE_OWN_JAR: &str = "You see your Ember Jar fire.";
    pub const SEE_JAR: &str = "You see an Ember Jar fire.";
    pub const SEE_EMBERS: &str = "You see the embers of a fire.";
    pub const SEE_HEARTH: &str = "You see a fire burning.";
    pub const MENU_REST: &str = "Rest here";
    pub const REST_CLOSER: &str = "Move closer to the fire to rest here.";
    pub const MENU_COOK: &str = "Cook food";
    pub const MENU_STOKE: &str = "Stoke the fire";
    pub const MENU_PACK: &str = "Pack up the camp";
    pub const MENU_STAMP: &str = "Put out the fire";
    pub const MENU_PICK_UP: &str = "Pick up the Campfire";
    pub const MENU_RELIGHT: &str = "Relight the fire";
    pub const PICKED_UP: &str = "You pick up your Campfire.";
    pub const RELIT: &str = "You relight the fire.";
    pub const NO_FUEL: &str = "Your Campfire has no fuel left.";
    pub const OUT_OF_FUEL: &str = "Your Campfire burns the last of its fuel.";
    pub const EMBERS_OUT: &str = "The embers die out.";
    pub const CARRIED_OUT: &str = "You take your Campfire with you.";
    pub const CAMP_WORN: &str = "Your camping equipment wears through.";
    /// items.js SURVIVAL_USE_TEXT's camping refusals.
    pub const CAMPING_INDOORS: &str = "You cannot set up camp in here.";
    pub const CAMPING_TOWN: &str = "It is illegal to camp in town.";
    pub const CAMPING_FOES: &str = "There are enemies nearby.";
}
/// "You cook the Raw Fish."
pub fn cooked_text(name: &str) -> String {
    format!("You cook the {name}.")
}
/// "3 nights of fuel".
pub fn fuel_left(n: f64) -> String {
    format!("{} {} of fuel", num_str(n), if n == 1.0 { "night" } else { "nights" })
}

/// `mat4.js wrapAngle`: into (-pi, pi].
pub fn wrap_angle(a: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    let mut r = a % tau;
    if r > std::f64::consts::PI {
        r -= tau;
    }
    if r <= -std::f64::consts::PI {
        r += tau;
    }
    r
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CampKind {
    Tent,
    Fire,
}

/// The piece a camp stands from (a tent's Camping Equipment, a Campfire), or a supply placed down.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampItem {
    pub template_index: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_condition: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_condition: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_count: Option<f64>,
}

/// A camp on a boat: which boat (`mine`, or `peer`'s), her number, and where on her deck.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Deck {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mine: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<String>,
    pub uid: f64,
    pub local: [f64; 3],
    pub yaw: f64,
}

/// A camp's record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camp {
    pub id: String,
    pub owner: Option<String>,
    pub kind: CampKind,
    pub pos: [f64; 3],
    pub yaw: f64,
    /// The minute its fire dies; none for a peer's camp the wire said none of.
    pub lit_until: Option<f64>,
    /// A tent's uses left, a Campfire's nights of fuel.
    pub wear: f64,
    pub placed_at: Option<f64>,
    /// An Ember Jar's one-night fire.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub jar: bool,
    /// A Campfire's own fuel: cold, it stands.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fuel: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gear: Option<CampItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<Deck>,
}
impl Camp {
    fn wear_i(&self) -> f64 {
        f64::from(to_int32(self.wear))
    }
}

/// What the host says about the spot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CampPlace {
    pub inside_building: bool,
    pub inside_dungeon: bool,
    pub in_town: bool,
    pub enemies_nearby: bool,
    pub in_water: bool,
}
/// Where a camp may go (`campDecision`): the refusal's line, or none. `ground` is the probe's y.
pub fn camp_decision(kind: CampKind, place: &CampPlace, ground: Option<f64>) -> Option<&'static str> {
    if place.inside_building {
        Some(text::CAMPING_INDOORS)
    } else if place.in_town {
        Some(text::CAMPING_TOWN)
    } else if place.enemies_nearby {
        Some(text::CAMPING_FOES)
    } else if kind == CampKind::Tent && place.inside_dungeon {
        Some(text::NO_TENT_BELOW)
    } else if place.in_water {
        Some(text::IN_WATER)
    } else if !ground.is_some_and(f64::is_finite) {
        Some(text::NO_GROUND)
    } else {
        None
    }
}

/// The ground probe: from a point, along a direction, up to a distance; the distance hit (NaN for none).
pub type Probe<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> f64;

/// The spot in front of the feet (`campSpot`), on the ground the probe finds; `ground` none where it finds none.
pub fn camp_spot(feet: [f64; 3], yaw: f64, probe: Option<Probe>) -> ([f64; 3], Option<f64>) {
    let x = feet[0] + jsmath::sin(yaw) * PLACE_AHEAD;
    let z = feet[2] + jsmath::cos(yaw) * PLACE_AHEAD;
    let top = feet[1] + 1.0;
    let d = probe.map_or(f64::NAN, |p| p([x, top, z], [0.0, -1.0, 0.0], GROUND_PROBE));
    let ground = (d.is_finite() && d <= GROUND_PROBE).then_some(top - d);
    ([x, ground.unwrap_or(feet[1]), z], ground)
}

fn id_ok(s: &str) -> bool {
    (1..=48).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_:.-".contains(&b))
}
fn finite(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}
/// A deck address projected (`validDeck`), or none.
pub fn valid_deck(d: &Value) -> Option<Deck> {
    let o = d.as_object()?;
    let mine = o.get("mine") == Some(&Value::Bool(true));
    let peer = o.get("peer").and_then(Value::as_str).filter(|p| id_ok(p));
    if !mine && peer.is_none() {
        return None;
    }
    let uid = o.get("uid")?.as_f64().filter(|u| is_safe_integer(*u) && *u >= 1.0)?;
    let l = o.get("local")?.as_array()?;
    if l.len() != 3 {
        return None;
    }
    let local = [finite(&l[0])?, finite(&l[1])?, finite(&l[2])?];
    if local[0].abs() > DECK_LOCAL_BOUND || local[2].abs() > DECK_LOCAL_BOUND || local[1].abs() > DECK_LOCAL_Y_BOUND {
        return None;
    }
    let yaw = finite(o.get("yaw")?)?;
    Some(Deck { mine, peer: if mine { None } else { peer.map(Into::into) }, uid, local, yaw: wrap_angle(yaw) })
}
/// A deck's heading off her node's column-major matrix (`deckYaw`).
pub fn deck_yaw(m: &[f64; 16]) -> f64 {
    jsmath::atan2(m[8], m[10])
}

/// The tent's own spot, behind its fire (`tentPos`).
pub fn tent_pos(camp: &Camp) -> [f64; 3] {
    [camp.pos[0] - jsmath::sin(camp.yaw) * TENT_BEHIND, camp.pos[1], camp.pos[2] - jsmath::cos(camp.yaw) * TENT_BEHIND]
}

/// A fresh record (`newCamp`), its fire lit for eight hours.
pub fn new_camp(id: &str, owner: Option<&str>, kind: CampKind, pos: [f64; 3], yaw: f64, now: f64, wear: f64) -> Camp {
    Camp {
        id: id.into(),
        owner: owner.map(Into::into),
        kind,
        pos,
        yaw: wrap_angle(yaw),
        lit_until: Some(now + FIRE_MINUTES),
        wear: f64::from(to_int32(wear)),
        placed_at: Some(now),
        jar: false,
        fuel: false,
        gear: None,
        deck: None,
    }
}
pub fn fire_lit(camp: &Camp, now: f64) -> bool {
    camp.lit_until.is_some_and(|l| l.is_finite() && now < l)
}
/// Stoke a tent's fire or relight a Campfire for eight hours past `from`, while it has a charge (`stokeFire`).
pub fn stoke_fire(camp: &mut Camp, from: f64) -> bool {
    if camp.wear_i() <= 0.0 {
        return false;
    }
    camp.lit_until = Some(camp.lit_until.unwrap_or(0.0).js_max(from) + FIRE_MINUTES);
    true
}
/// A fire with no fuel of its own goes with its embers (`campExpired`).
pub fn camp_expired(camp: &Camp, now: f64) -> bool {
    camp.kind == CampKind::Fire && !camp.fuel && !fire_lit(camp, now)
}
/// A Field Cook's night at their own Campfire spends no fuel (`fieldCookKeeps`).
pub fn field_cook_keeps(camp: &Camp) -> bool {
    camp.kind == CampKind::Fire && camp.fuel && !camp.jar
}

/// What a night at a camp spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NightSpent {
    pub spent: bool,
    pub empty: bool,
    pub kept: bool,
}
/// A night its owner slept at it spends one charge (`spendCampNight`); the last leaves it cold.
pub fn spend_camp_night(camp: &mut Camp, now: f64, field_cook: bool) -> NightSpent {
    if camp.wear_i() <= 0.0 {
        return NightSpent { spent: false, empty: true, kept: false };
    }
    if field_cook && field_cook_keeps(camp) {
        return NightSpent { spent: false, empty: false, kept: true };
    }
    camp.wear = camp.wear_i() - 1.0;
    camp_worn(camp);
    let empty = camp.wear <= 0.0;
    if empty {
        camp.lit_until = Some(now);
    }
    NightSpent { spent: true, empty, kept: false }
}
/// The camp's wear written on its gear (`campWorn`).
pub fn camp_worn(camp: &mut Camp) {
    let w = camp.wear_i().js_max(0.0);
    if let Some(g) = camp.gear.as_mut() {
        g.current_condition = Some(w);
    }
}

/// What a placing asks of the host (`placeCampItem`'s ctx).
pub struct PlaceCtx<'a> {
    pub now: f64,
    pub owner: Option<&'a str>,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub probe: Option<Probe<'a>>,
    pub place: CampPlace,
    /// The owner's camps standing now.
    pub standing: f64,
    pub id: Option<&'a str>,
}
/// A placing's answer: the line, the camp, whether a supply was spent, how many of the owner's oldest go.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub ok: bool,
    pub text: Option<&'static str>,
    pub camp: Option<Camp>,
    pub spent: bool,
    pub strike: Option<f64>,
}
fn refused(text: Option<&'static str>) -> Placed {
    Placed { ok: false, text, camp: None, spent: false, strike: None }
}
/// Place the piece at `list[at]` (`placeCampItem`): a tent from Camping Equipment, a fire from a Campfire or an Ember
/// Jar. Placed, the piece leaves the list and stands with the camp (a jar is spent, one off its stack). A placing at
/// the cap strikes the owner's oldest.
pub fn place_camp_item(list: &mut Vec<CampItem>, at: usize, ctx: PlaceCtx) -> Placed {
    let Some(item) = list.get(at) else { return refused(None) };
    let jar = item.template_index == rest_items::item::EMBER_JAR;
    let kind = match item.template_index {
        template::CAMPING_EQUIPMENT => CampKind::Tent,
        template::CAMPFIRE => CampKind::Fire,
        _ if jar => CampKind::Fire,
        _ => return refused(None),
    };
    let strike = 0f64.js_max(f64::from(to_int32(ctx.standing)) - CAMPS_PER_OWNER + 1.0);
    let (pos, ground) = camp_spot(ctx.feet, ctx.yaw, ctx.probe);
    if let Some(t) = camp_decision(kind, &ctx.place, ground) {
        return refused(Some(t));
    }
    let uses = 0f64.js_max(item.current_condition.unwrap_or(1.0));
    if uses <= 0.0 {
        return refused(Some(if kind == CampKind::Fire { text::NO_FUEL } else { text::WORN_OUT }));
    }
    let id = ctx.id.map_or_else(|| format!("{}:{}", ctx.owner.unwrap_or("me"), num_str(ctx.now)), Into::into);
    let mut camp = new_camp(&id, ctx.owner, kind, pos, ctx.yaw, ctx.now, if jar { 1.0 } else { uses });
    if jar {
        camp.jar = true;
        camp.lit_until = Some(ctx.now + EMBER_JAR_MINUTES);
        match list[at].stack_count {
            Some(n) if n > 1.0 => list[at].stack_count = Some(n - 1.0),
            _ => {
                list.remove(at);
            }
        }
        return Placed {
            ok: true,
            text: Some(rest_items::text::EMBER_LIT),
            camp: Some(camp),
            spent: true,
            strike: Some(strike),
        };
    }
    if kind == CampKind::Fire {
        camp.fuel = true;
    }
    camp.gear = Some(list.remove(at));
    let text = if kind == CampKind::Tent { text::PITCHED } else { text::LIT };
    Placed { ok: true, text: Some(text), camp: Some(camp), spent: false, strike: Some(strike) }
}

/// Pack a camp (`packCamp`): its piece back with its charges (a fresh one for a camp that carries none); a fire with
/// no fuel of its own is stamped out and gives nothing.
pub fn pack_camp(camp: &Camp) -> (Option<CampItem>, &'static str) {
    let tent = camp.kind == CampKind::Tent;
    if !tent && (camp.kind != CampKind::Fire || !camp.fuel) {
        return (None, text::STAMPED);
    }
    let mut item = camp.gear.clone().unwrap_or_else(|| {
        let (t, n) =
            if tent { (template::CAMPING_EQUIPMENT, CAMPING_USES) } else { (template::CAMPFIRE, CAMPFIRE_USES) };
        CampItem { template_index: t, current_condition: Some(n), max_condition: Some(n), stack_count: Some(1.0) }
    });
    item.current_condition = Some(0f64.js_max(item.max_condition.unwrap_or(camp.wear).js_min(camp.wear_i())));
    (Some(item), if tent { text::PACKED } else { text::PICKED_UP })
}
/// Strike the owner's oldest for a placing at the cap (`strikeCamp`): packCamp's piece, the strike's line.
pub fn strike_camp(camp: &Camp) -> (Option<CampItem>, &'static str) {
    let (item, _) = pack_camp(camp);
    let t = match (&item, camp.kind) {
        (None, _) => text::STRUCK_OUT,
        (Some(_), CampKind::Tent) => text::STRUCK_CAMP,
        _ => text::STRUCK_FIRE,
    };
    (item, t)
}
/// The Campfires a save left standing where the load does not go, packed (`packSavedFires`).
pub fn pack_saved_fires(records: &[Camp]) -> Vec<CampItem> {
    records.iter().filter(|r| r.kind == CampKind::Fire).filter_map(|r| pack_camp(r).0).collect()
}

/// The raw foods a pack holds (`cookables`), by index.
pub fn cookables(items: &[CarriedItem]) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| survival::is_food(&items[i]) && survival::food_of(&items[i]).is_some_and(|f| f.cooks.is_some()))
        .collect()
}
pub fn has_skillet(items: &[CarriedItem]) -> bool {
    items.iter().any(|i| i.template_index == template::SKILLET)
}
/// A dish cooked (`cookFood`): the cooked food a stage nearer fresh, the minutes it takes, the line. The caller takes
/// one raw off its stack and puts the cooked one in the pack. CLIENT-DECIDES: the client mints the cooked food.
pub fn cook_food(item: &CarriedItem, skillet: bool) -> Option<(CarriedItem, f64, String)> {
    let cooks = survival::food_of(item)?.cooks?;
    let stage = 0f64.js_max(survival::food_stage(item) - 1.0);
    let mut cooked = CarriedItem {
        template_index: cooks,
        group: Some(survival::SURVIVAL_GROUP.into()),
        name: survival::food_of_template(cooks).map(|f| f.name),
        ..CarriedItem::default()
    };
    let mut i = 0.0;
    while i < stage {
        survival::rot_once(&mut cooked);
        i += 1.0;
    }
    survival::dress_food(&mut cooked);
    let raw_name = item.name.clone().unwrap_or_else(|| "undefined".into());
    Some((cooked, if skillet { SKILLET_COOK_MINUTES } else { COOK_MINUTES }, cooked_text(&raw_name)))
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    jsmath::hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}
/// The nearest lit fire within `reach` of `pos` (`nearestFire`), by index.
pub fn nearest_fire(camps: &[Camp], pos: [f64; 3], now: f64, reach: f64) -> Option<usize> {
    let mut best = None;
    let mut best_d = reach;
    for (i, c) in camps.iter().enumerate() {
        if !fire_lit(c, now) {
            continue;
        }
        let d = dist(c.pos, pos);
        if d <= best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best
}
pub fn by_fire(camps: &[Camp], pos: [f64; 3], now: f64) -> bool {
    nearest_fire(camps, pos, now, BY_FIRE_REACH).is_some()
}
/// A tent within `reach`, lit or not, anyone's: a roof over a rest (`tentNear`).
pub fn tent_near(camps: &[Camp], pos: Option<[f64; 3]>, reach: f64) -> bool {
    pos.is_some_and(|p| camps.iter().any(|c| c.kind == CampKind::Tent && dist(c.pos, p) <= reach))
}

/// What the eye sees (`campInfoText`).
pub fn camp_info_text(camp: &Camp, now: f64, mine: bool) -> &'static str {
    if camp.kind == CampKind::Tent {
        return if mine { text::SEE_OWN_CAMP } else { text::SEE_CAMP };
    }
    if !fire_lit(camp, now) {
        return text::SEE_EMBERS;
    }
    match (camp.jar, mine) {
        (true, true) => text::SEE_OWN_JAR,
        (true, false) => text::SEE_JAR,
        (false, true) => text::SEE_OWN_FIRE,
        (false, false) => text::SEE_FIRE,
    }
}
/// Your own cold tent or Campfire with a charge left, never a jar (`canStoke`).
pub fn can_stoke(camp: &Camp, now: f64, mine: bool) -> bool {
    mine && !camp.jar && !fire_lit(camp, now) && camp.wear_i() > 0.0
}
/// The camp menu's rows (`campMenu`): (action key, line). Online a cold camp is no rest point but your own tent's.
pub fn camp_menu(camp: &Camp, now: f64, mine: bool, online: bool) -> Vec<(&'static str, &'static str)> {
    let tent = camp.kind == CampKind::Tent;
    let mut rows = vec![("rest", text::MENU_REST)];
    let lit = fire_lit(camp, now);
    if lit {
        rows.push(("cook", text::MENU_COOK));
    }
    if can_stoke(camp, now, mine) {
        rows.push(("stoke", if tent { text::MENU_STOKE } else { text::MENU_RELIGHT }));
    }
    if mine && !camp.jar && (tent || camp.fuel) {
        rows.push(("pack", if tent { text::MENU_PACK } else { text::MENU_PICK_UP }));
    }
    if online && !lit {
        let restable = mine && tent && camp.wear_i() > 0.0;
        let stoke = rows.iter().filter(|r| r.0 == "stoke").copied();
        let rest = rows.iter().filter(|r| (r.0 != "rest" || restable) && r.0 != "stoke").copied();
        return stoke.chain(rest).collect();
    }
    rows
}

// ---- the wire ----

/// One camp as its owner says it: id, kind (0 tent, 1 fire), position, yaw, the minute its fire dies (-1 none), the
/// wear, a deck's address [her owner ('' the sender's), her number, x, y, z, yaw] and an Ember Jar's mark.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WireCamp {
    pub i: String,
    pub k: f64,
    pub p: [f64; 3],
    pub y: f64,
    pub u: f64,
    pub w: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d: Option<(String, f64, f64, f64, f64, f64)>,
    #[serde(skip_serializing_if = "std::ops::Not::not", serialize_with = "one")]
    pub j: bool,
}
fn one<S: serde::Serializer>(_: &bool, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u8(1)
}
/// `Math.round`, keeping the -0 it gives for -0.5 to -0.
fn js_round(x: f64) -> f64 {
    let r = round(x);
    if r == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        r
    }
}
fn q2(v: f64) -> f64 {
    js_round(v * 100.0) / 100.0
}
fn q3(v: f64) -> f64 {
    js_round(v * 1000.0) / 1000.0
}
fn deck_value(d: &Deck) -> Value {
    let mut o = serde_json::Map::new();
    if d.mine {
        o.insert("mine".into(), Value::Bool(true));
    }
    if let Some(p) = &d.peer {
        o.insert("peer".into(), Value::String(p.clone()));
    }
    o.insert("uid".into(), d.uid.into());
    o.insert("local".into(), d.local.iter().map(|&x| Value::from(x)).collect());
    o.insert("yaw".into(), d.yaw.into());
    Value::Object(o)
}
/// A camp put on the wire (`campWire`); `p` is its position already in the world's frame.
pub fn camp_wire(camp: &Camp, p: [f64; 3]) -> WireCamp {
    let d = camp.deck.as_ref().and_then(|d| valid_deck(&deck_value(d))).map(|d| {
        let who = if d.mine { String::new() } else { d.peer.clone().unwrap_or_default() };
        (who, d.uid, q3(d.local[0]), q3(d.local[1]), q3(d.local[2]), q3(d.yaw))
    });
    WireCamp {
        i: camp.id.clone(),
        k: if camp.kind == CampKind::Tent { 0.0 } else { 1.0 },
        p: [q2(p[0]), q2(p[1]), q2(p[2])],
        y: q3(camp.yaw),
        u: camp.lit_until.filter(|l| l.is_finite()).map_or(-1.0, js_round),
        w: f64::from(to_int32(camp.wear)),
        d,
        j: camp.jar,
    }
}
/// A record off the wire projected (`validCampRecord`), or none: a field outside its law refuses it whole.
pub fn valid_camp_record(r: &Value) -> Option<WireCamp> {
    let o = r.as_object()?;
    let i = o.get("i")?.as_str().filter(|s| id_ok(s))?;
    let k = o.get("k")?.as_f64().filter(|k| *k == 0.0 || *k == 1.0)?;
    let p = o.get("p")?.as_array()?;
    if p.len() != 3 {
        return None;
    }
    let p = [finite(&p[0])?, finite(&p[1])?, finite(&p[2])?];
    if p[0].abs() > POSE_BOUND || p[2].abs() > POSE_BOUND || p[1].abs() > POSE_Y_BOUND {
        return None;
    }
    let y = finite(o.get("y")?)?;
    let u = finite(o.get("u")?).filter(|u| (-1.0..=2f64.powi(31)).contains(u))?;
    let w = finite(o.get("w")?).filter(|w| w.trunc() == *w && (0.0..=255.0).contains(w))?;
    let j = match o.get("j") {
        None => false,
        Some(v) if v.as_f64() == Some(1.0) => true,
        Some(_) => return None,
    };
    let d = match o.get("d") {
        None => None,
        Some(a) => {
            let a = a.as_array().filter(|a| a.len() == 6)?;
            let who = a[0].as_str().filter(|w| w.is_empty() || id_ok(w))?;
            let mut deck = serde_json::Map::new();
            if who.is_empty() {
                deck.insert("mine".into(), Value::Bool(true));
            } else {
                deck.insert("peer".into(), who.into());
            }
            deck.insert("uid".into(), a[1].clone());
            deck.insert("local".into(), Value::Array(a[2..5].to_vec()));
            deck.insert("yaw".into(), a[5].clone());
            valid_deck(&Value::Object(deck))?;
            // valid_deck proved each a finite number
            let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
            Some((who.to_string(), n(&a[1]), n(&a[2]), n(&a[3]), n(&a[4]), wrap_angle(n(&a[5]))))
        }
    };
    Some(WireCamp { i: i.into(), k, p, y: wrap_angle(y), u, w, d, j })
}
/// A projected record as a camp of `owner` (`campFromWire`); `p` its position in this scene's frame. The boat is
/// read from where this player (`self_id`) stands.
pub fn camp_from_wire(r: &WireCamp, owner: Option<&str>, p: [f64; 3], self_id: Option<&str>) -> Camp {
    let kind = if r.k == 0.0 { CampKind::Tent } else { CampKind::Fire };
    let mut camp = Camp {
        id: r.i.clone(),
        owner: owner.map(Into::into),
        kind,
        pos: p,
        yaw: r.y,
        lit_until: (r.u >= 0.0).then_some(r.u),
        wear: r.w,
        placed_at: None,
        jar: r.j && kind == CampKind::Fire,
        fuel: false,
        gear: None,
        deck: None,
    };
    if let Some((who, uid, x, y, z, yaw)) = &r.d {
        let mut deck = serde_json::Map::new();
        if who.is_empty() {
            // the sender's own boat is that peer's; an owner that is no string has none to name
            match owner {
                Some(o) => deck.insert("peer".into(), o.into()),
                None => deck.insert("peer".into(), Value::Null),
            };
        } else if self_id == Some(who.as_str()) {
            deck.insert("mine".into(), Value::Bool(true));
        } else {
            deck.insert("peer".into(), who.as_str().into());
        }
        deck.insert("uid".into(), (*uid).into());
        deck.insert("local".into(), Value::Array(vec![(*x).into(), (*y).into(), (*z).into()]));
        deck.insert("yaw".into(), (*yaw).into());
        camp.deck = valid_deck(&Value::Object(deck));
    }
    camp
}
/// An owner's word replaces that owner's camps and no one else's, at most four (`mergeOwnerCamps`). `to_scene` maps
/// the wire's position into this scene's frame.
pub fn merge_owner_camps(
    camps: &[Camp],
    owner: Option<&str>,
    records: &Value,
    to_scene: &dyn Fn([f64; 3]) -> [f64; 3],
    self_id: Option<&str>,
) -> Vec<Camp> {
    let mut out: Vec<Camp> = camps.iter().filter(|c| c.owner.as_deref() != owner).cloned().collect();
    let mut fresh: Vec<Camp> = vec![];
    for raw in records.as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let Some(r) = valid_camp_record(raw) else { continue };
        if fresh.iter().any(|c| c.id == r.i) {
            continue;
        }
        fresh.push(camp_from_wire(&r, owner, to_scene(r.p), self_id));
        if fresh.len() as f64 >= CAMPS_PER_OWNER {
            break;
        }
    }
    out.extend(fresh);
    out
}
