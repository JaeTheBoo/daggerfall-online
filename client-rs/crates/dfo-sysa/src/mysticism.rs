//! Mysticism's effects as the page plays them (`src/systems/mysticism.js`, DFU's Mysticism effects): Open and Lock on
//! a door, Dispel on a bundle, a spell the player ends, the soul gems a Soul Trap fills, and Silence's refusal.
//!
//! A Dispel's and a Soul Trap's rolls are drawn on the page here: the page decides a fight's outcome.

// `!(x < y)` is the JS's test: it is true for NaN as well.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use serde_json::Value;

use crate::js::truthy;

/// A Mysticism effect's key and its tables' ranges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MysticismEffect {
    pub name: &'static str,
    pub kind: i64,
    pub sub_type: i64,
}

/// `MYSTICISM_EFFECTS`: the ten, by DFU's effect key.
pub const MYSTICISM_EFFECTS: [MysticismEffect; 10] = [
    MysticismEffect { name: "DispelMagic", kind: 6, sub_type: 0 },
    MysticismEffect { name: "DispelUndead", kind: 6, sub_type: 1 },
    MysticismEffect { name: "DispelDaedra", kind: 6, sub_type: 2 },
    MysticismEffect { name: "CreateItem", kind: 2, sub_type: 255 },
    MysticismEffect { name: "SoulTrap", kind: 12, sub_type: 255 },
    MysticismEffect { name: "Lock", kind: 16, sub_type: 255 },
    MysticismEffect { name: "Open", kind: 17, sub_type: 255 },
    MysticismEffect { name: "Silence", kind: 19, sub_type: 255 },
    MysticismEffect { name: "Teleport", kind: 43, sub_type: 255 },
    MysticismEffect { name: "ComprehendLanguages", kind: 44, sub_type: 255 },
];

pub const SUPPORTS_MAGNITUDE: bool = false;
/// `EFFECT_FLAGS.Magic`.
pub const MYSTICISM_ELEMENT_FLAG: i64 = 2;
/// The soul gem's template (MiscItems).
pub const SOUL_TRAP_TEMPLATE: f64 = 274.0;
/// The monster ids a soul gem holds.
pub const SOUL_BOUND_MONSTER_ID_COUNT: f64 = 43.0;
/// A clockwork's id: no soul to trap.
pub const DWARVEN_DRAGON_ID: f64 = 512.0;
/// `ARTIFACTS.AzurasStar` and the enchantment type that names an artifact.
pub const AZURAS_STAR: f64 = 9.0;
pub const SPECIAL_ARTIFACT_EFFECT: f64 = 26.0;

/// `isMysticism(e)`: the effect's type and its subtype's low byte name one of the ten.
pub fn is_mysticism(kind: Option<f64>, sub_type: Option<f64>) -> bool {
    let sub = f64::from(crate::js::to_int32(sub_type.unwrap_or(f64::NAN)) & 0xff);
    MYSTICISM_EFFECTS.iter().any(|m| Some(m.kind as f64) == kind && m.sub_type as f64 == sub)
}

/// `castBySkeletonKey(item)`: the Skeleton's Key artifact.
pub fn cast_by_skeleton_key(item: Option<&Value>) -> bool {
    let Some(it) = item else { return false };
    it.get("artifact") == Some(&Value::Bool(true))
        && it.get("worldTextureArchive").and_then(Value::as_f64) == Some(432.0)
        && it.get("worldTextureRecord").and_then(Value::as_f64) == Some(20.0)
}

/// A door as Open and Lock read and write it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Door {
    pub current_lock_value: f64,
    /// `'start'` shut, `'end'` open.
    pub state: String,
}

/// `triggerOpen`'s answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opened {
    pub unlocked: bool,
    pub opened: bool,
    pub alert: Option<&'static str>,
}

/// `triggerOpen(door, holderLevel, { castBySkeletonKey })`.
pub fn trigger_open(door: &mut Door, holder_level: f64, skeleton_key: bool) -> Opened {
    let mut out = Opened::default();
    if door.current_lock_value > 0.0 {
        if skeleton_key || door.current_lock_value <= holder_level {
            door.current_lock_value = 0.0;
            out.unlocked = true;
        } else {
            out.alert = Some("openFailed");
        }
    }
    if door.current_lock_value == 0.0 && door.state == "start" {
        out.opened = true;
    }
    out
}

/// `triggerLock(door, holderLevel)`: `(locked, closed, alert)`.
pub fn trigger_lock(door: &mut Door, holder_level: f64) -> (bool, bool, &'static str) {
    if door.current_lock_value > 0.0 {
        return (false, false, "doorAlreadyLocked");
    }
    door.current_lock_value = holder_level;
    (true, door.state == "end", "doorLocked")
}

/// `triggerExteriorOpen(buildingLockValue, holderLevel)`: `(opened, alert)`.
pub fn trigger_exterior_open(building_lock_value: f64, holder_level: f64) -> (bool, Option<&'static str>) {
    if holder_level < building_lock_value {
        (false, Some("openFailed"))
    } else {
        (true, None)
    }
}

/// `dispelNearby(nearby, rollChance)`: the indices of the things a roll took.
pub fn dispel_nearby(nearby: &[Value], roll_chance: &mut dyn FnMut() -> bool) -> Vec<usize> {
    let mut gone = Vec::new();
    for (i, o) in nearby.iter().enumerate() {
        if truthy(o) && roll_chance() {
            gone.push(i);
        }
    }
    gone
}

/// `DISPELLABLE_BUNDLE_TYPES`.
pub const DISPELLABLE_BUNDLE_TYPES: [&str; 2] = ["Spell", "HeldMagicItem"];

/// `dispellableBundles(bundles)`: the indices of the bundles a Dispel may take.
pub fn dispellable_bundles(bundles: &[Value]) -> Vec<usize> {
    (0..bundles.len())
        .filter(|&i| {
            let b = &bundles[i];
            b.get("bundleType").and_then(Value::as_str).is_some_and(|t| DISPELLABLE_BUNDLE_TYPES.contains(&t))
                && b.get("showIcon") != Some(&Value::Bool(false))
        })
        .collect()
}

/// `liveBundles(entity)`: the bundles the entity's live effects make, each with its entries, in first-seen order.
pub fn live_bundles(entity: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let list = entity.and_then(|e| e.get("activeEffects")).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    for a in list {
        let id = a.get("bundleId");
        if a.get("ended").is_some_and(truthy) || id.is_none_or(Value::is_null) {
            continue;
        }
        let id = id.cloned().unwrap_or(Value::Null);
        let pos = match out.iter().position(|b| same_key(&b["bundleId"], &id)) {
            Some(p) => p,
            None => {
                let or = |k: &str, d: Value| a.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
                out.push(serde_json::json!({
                    "bundleId": id,
                    "name": or("bundleName", Value::from("")),
                    "spellIndex": or("bundleSpellIndex", Value::Null),
                    "bundleType": or("bundleType", Value::from("Spell")),
                    "icon": or("bundleIcon", Value::from(0)),
                    "selfCast": a.get("bundleSelfCast").is_some_and(truthy),
                    "ally": a.get("bundleAlly").is_some_and(truthy),
                    "entries": [],
                    "showIcon": false,
                }));
                out.len() - 1
            }
        };
        let b = &mut out[pos];
        if let Some(e) = b["entries"].as_array_mut() {
            e.push(a.clone());
        }
        let kind = a.get("kind").and_then(Value::as_str);
        let no_icon = matches!(kind, Some("openArmed" | "lockArmed" | "waterWalkingSilent"));
        if !no_icon || b["bundleType"].as_str() == Some("HeldMagicItem") {
            b["showIcon"] = Value::Bool(true);
        }
    }
    out
}

/// A Map key's SameValueZero for the JSON a bundle id can be.
fn same_key(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b && !a.is_object() && !a.is_array(),
    }
}

/// `dispelBundle(entity, bundleId, { selfCast, roll01, chance })`: `(removed, alert)`.
pub fn dispel_bundle(
    entity: &mut Value,
    bundle_id: &Value,
    self_cast: bool,
    roll01: f64,
    chance: f64,
) -> (usize, Option<&'static str>) {
    let Some(list) = entity.get("activeEffects").and_then(Value::as_array) else { return (0, None) };
    let doomed = list.iter().filter(|a| strict(a.get("bundleId"), bundle_id)).count();
    if doomed == 0 {
        return (0, None);
    }
    if !self_cast && !((roll01 * 100.0).floor() < chance) {
        return (0, Some("dispelMagicFailed"));
    }
    let kept: Vec<Value> = list.iter().filter(|a| !strict(a.get("bundleId"), bundle_id)).cloned().collect();
    entity["activeEffects"] = Value::Array(kept);
    (doomed, Some("dispelMagicSuccess"))
}

/// `===` of a field against a value.
fn strict(a: Option<&Value>, b: &Value) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Some(x), y) if !x.is_object() && !x.is_array() => x == y,
        _ => false,
    }
}

/// `ENDABLE_KINDS`: the effects a player may end by hand.
pub const ENDABLE_KINDS: [&str; 31] = [
    "shield",
    "fortifyAttribute",
    "regenerate",
    "elementalResistance",
    "spellAbsorption",
    "spellReflection",
    "spellResistance",
    "comprehendLanguages",
    "healHealth",
    "healFatigue",
    "healSpellPoints",
    "healAttribute",
    "dishStamina",
    "slowfall",
    "waterWalking",
    "chameleonNormal",
    "levitate",
    "waterBreathing",
    "invisNormal",
    "invisTrue",
    "shadeNormal",
    "shadeTrue",
    "chameleonTrue",
    "freeAction",
    "jumping",
    "climbing",
    "detectMagic",
    "detectEnemy",
    "detectTreasure",
    "light",
    "sharedCartography",
];

/// `canEndBundle(bundle)`.
pub fn can_end_bundle(bundle: Option<&Value>) -> bool {
    let Some(b) = bundle.filter(|b| truthy(b)) else { return false };
    if b.get("bundleType").and_then(Value::as_str) == Some("HeldMagicItem") {
        return false;
    }
    let entries = b.get("entries").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    !entries.is_empty()
        && entries.iter().all(|a| {
            !a.get("bundleDuel").is_some_and(truthy)
                && !a.get("permanent").is_some_and(truthy)
                && a.get("kind").and_then(Value::as_str).is_some_and(|k| ENDABLE_KINDS.contains(&k))
        })
}

/// `endBundle(entity, bundleId)`: the spell's name (its `!` marks off), or None where it may not be ended.
pub fn end_bundle(entity: &mut Value, bundle_id: &Value) -> Option<String> {
    let bundles = live_bundles(Some(entity));
    let bundle = bundles.iter().find(|b| strict(b.get("bundleId"), bundle_id));
    if !can_end_bundle(bundle) {
        return None;
    }
    let name = bundle.map(|b| crate::js::js_string(&b["name"])).unwrap_or_default();
    dispel_bundle(entity, bundle_id, true, 0.0, 0.0);
    let name = name.trim_start_matches('!');
    Some(if name.is_empty() { "The spell".into() } else { name.into() })
}

/// `endedSpellText(name)`.
pub fn ended_spell_text(name: &str) -> String {
    format!("{name} ends.")
}

/// `DISPEL_MAGIC_TEXT`.
pub fn dispel_magic_text(key: &str) -> Option<&'static str> {
    match key {
        "dispelMagicSuccess" => Some("Dispel magic was a success..."),
        "dispelMagicFailed" => Some("Dispel magic failed..."),
        _ => None,
    }
}

/// `hasArtifactSubtype(item, AzurasStar)`.
pub fn is_azuras_star(it: &Value) -> bool {
    it.get("enchantments").and_then(Value::as_array).is_some_and(|m| {
        m.iter().any(|e| {
            e.get("type").and_then(Value::as_f64) == Some(SPECIAL_ARTIFACT_EFFECT)
                && e.get("param").and_then(Value::as_f64) == Some(AZURAS_STAR)
        })
    })
}

/// A soul gem (MiscItems' template).
pub fn is_soul_trap(it: &Value) -> bool {
    it.get("group").and_then(Value::as_str) == Some("MiscItems")
        && it.get("templateIndex").and_then(Value::as_f64) == Some(SOUL_TRAP_TEMPLATE)
}

/// `trappedSoulType ?? null`.
fn soul(it: &Value) -> Option<&Value> {
    it.get("trappedSoulType").filter(|v| !v.is_null())
}

/// `enumerateFilledTraps(items)`: the souls the gems and Azura's Star hold, in first-seen order.
pub fn enumerate_filled_traps(items: &[Value]) -> Vec<Value> {
    let mut found: Vec<Value> = Vec::new();
    for it in items {
        let Some(s) = soul(it) else { continue };
        let take =
            (is_soul_trap(it) && s.as_f64().is_some_and(|n| n < SOUL_BOUND_MONSTER_ID_COUNT)) || is_azuras_star(it);
        if take && !found.iter().any(|f| same_key(f, s)) {
            found.push(s.clone());
        }
    }
    found
}

/// `removeFilledTrap(items, monsterID)`: a gem holding the soul is taken out (answered); else every Azura's Star
/// holding it is emptied (the first answered).
pub fn remove_filled_trap(items: &mut Vec<Value>, monster_id: f64) -> Option<Value> {
    if !(monster_id >= 0.0) || monster_id >= SOUL_BOUND_MONSTER_ID_COUNT {
        return None;
    }
    let id = |it: &Value| it.get("trappedSoulType").and_then(Value::as_f64) == Some(monster_id);
    if let Some(i) = items.iter().position(|it| is_soul_trap(it) && id(it)) {
        return Some(items.remove(i));
    }
    let mut emptied = None;
    for it in items.iter_mut() {
        if is_azuras_star(it) && id(it) {
            it["trappedSoulType"] = Value::Null;
            if emptied.is_none() {
                emptied = Some(it.clone());
            }
        }
    }
    emptied
}

/// `fillEmptyTrap(items, soulType, { azurasStarOnly })` (src/systems/soulTraps.js): an empty Azura's Star first, then an empty
/// gem; answers the index filled.
pub fn fill_empty_trap(items: &mut [Value], soul_type: &Value, azuras_star_only: bool) -> Option<usize> {
    if soul_type.as_f64() == Some(DWARVEN_DRAGON_ID) {
        return None;
    }
    let mut i = items.iter().position(|it| is_azuras_star(it) && soul(it).is_none());
    if i.is_none() && azuras_star_only {
        return None;
    }
    if i.is_none() {
        i = items.iter().position(|it| is_soul_trap(it) && soul(it).is_none());
    }
    let i = i?;
    items[i]["trappedSoulType"] = soul_type.clone();
    Some(i)
}

/// `SOUL_TRAP_TEXT`.
pub fn soul_trap_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "trapActive" => "Trap active.",
        "trapHumanoid" => "Trap will not work on humanoids.",
        "trapSuccess" => "Trapped soul.",
        "trapFail" => "Trap failed.",
        "trapNoneEmpty" => "You have no empty soul traps!",
        _ => return None,
    })
}

/// `attemptSoulTrap`'s answer: whether the death stands, the alert, and the index of the gem filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoulTrap {
    pub allow_death: bool,
    pub alert: Option<&'static str>,
    pub filled: Option<usize>,
}

/// The target's live soul trap, if any.
fn trap_of(target: Option<&Value>) -> Option<&Value> {
    target?
        .get("activeEffects")?
        .as_array()?
        .iter()
        .find(|a| a.get("kind").and_then(Value::as_str) == Some("soulTrap") && !a.get("ended").is_some_and(truthy))
}

/// `attemptSoulTrap(target, soulType, items, roll01, { azurasStarOnly })`.
pub fn attempt_soul_trap(
    target: Option<&Value>,
    soul_type: &Value,
    items: &mut [Value],
    roll01: f64,
    azuras_star_only: bool,
) -> SoulTrap {
    let Some(trap) = trap_of(target).filter(|_| soul_type.as_f64() != Some(DWARVEN_DRAGON_ID)) else {
        return SoulTrap { allow_death: true, alert: None, filled: None };
    };
    let chance = trap.get("chance").filter(|v| !v.is_null()).map_or(0.0, |v| crate::js::to_number(Some(v)));
    if !((roll01 * 100.0).floor() < chance) {
        return SoulTrap { allow_death: true, alert: Some("trapFail"), filled: None };
    }
    match fill_empty_trap(items, soul_type, azuras_star_only) {
        Some(i) => SoulTrap { allow_death: true, alert: Some("trapSuccess"), filled: Some(i) },
        None => SoulTrap { allow_death: false, alert: Some("trapNoneEmpty"), filled: None },
    }
}

/// `peerSoulTrapOf(target)`: a soul trap another player cast (its `by`).
pub fn peer_soul_trap_of(target: Option<&Value>) -> Option<&Value> {
    trap_of(target).filter(|t| t.get("by").is_some_and(Value::is_string))
}

/// `soulTrapNameSuffix(item, enemyName)`: ` (Name)` for a filled gem.
pub fn soul_trap_name_suffix(item: &Value, enemy_name: impl Fn(&Value) -> Option<String>) -> String {
    if !is_soul_trap(item) {
        return String::new();
    }
    let Some(s) = soul(item) else { return String::new() };
    match enemy_name(s).filter(|n| !n.is_empty()) {
        Some(n) => format!(" ({n})"),
        None => String::new(),
    }
}

/// `isSilenced(entity)`: the flag, or a live Silence.
pub fn is_silenced(entity: Option<&Value>) -> bool {
    let Some(e) = entity else { return false };
    e.get("isSilenced").is_some_and(truthy)
        || e.get("activeEffects").and_then(Value::as_array).is_some_and(|l| {
            l.iter().any(|a| {
                a.get("kind").and_then(Value::as_str) == Some("silenced") && !a.get("ended").is_some_and(truthy)
            })
        })
}

/// `silenceBlocksCast(entity, { costsSpellPoints })`.
pub fn silence_blocks_cast(entity: Option<&Value>, costs_spell_points: bool) -> bool {
    costs_spell_points && is_silenced(entity)
}

/// `DOOR_SPELL_TEXT`.
pub fn door_spell_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "readyToOpen" => "Ready to open.",
        "openFailed" => "Lock is too powerful.",
        "readyToLock" => "Ready to lock.",
        "doorLocked" => "Door is now locked.",
        "doorAlreadyLocked" => "Door already locked.",
        "spellEffectFailed" => "Spell effect failed.",
        _ => return None,
    })
}

/// `silencedText()`.
pub const SILENCED_TEXT: &str = "You are silenced.";
/// `pressButtonToFireSpellText()`.
pub const PRESS_BUTTON_TO_FIRE_SPELL: &str = "Press button to fire spell.";
