//! Port of `src/systems/allyCast.js`: a spell cast on a party mate, a companion or a stranger. The reaches, the
//! beneficial families each may be given, the frame the caster sends, the record the receiver applies, the gift
//! lines and their quiet gate. Nothing is left out; the host's targeting ray and the send live in the scene
//! (`src/scenes/hostMagic.js`).
//!
//! Spells and frames are JSON as the wire carries them.

use dfo_magic::maker::{MAX_EFFECTS_PER_SPELL, SPELL_ICON_COUNT};
use dfo_sheet::jsval::value_to_js_string;
use dfo_sysa::js::to_number;
use dfo_wire::relay::limits::CAST_LEVEL_MAX;
use serde_json::{json, Value};
use std::collections::HashMap;

/// `src/systems/spellcast.js` TOUCH_RANGE and TOUCH_SPHERE_CAST_RADIUS.
const TOUCH_RANGE: f64 = 3.0;
const TOUCH_SPHERE_CAST_RADIUS: f64 = 0.25;

/// A person's controller radius.
pub const PERSON_RADIUS: f64 = 0.45;
/// How near a mate must stand for a CasterOnly or ByTouch cast: a foe's touch reach plus the person's radius.
pub const ALLY_TOUCH_REACH: f64 = TOUCH_RANGE + TOUCH_SPHERE_CAST_RADIUS + PERSON_RADIUS;
/// The reach of a SingleTargetAtRange cast on a mate.
pub const ALLY_RANGE_REACH: f64 = 24.0;
/// The beneficial effect families a party mate may give.
pub const ALLY_CAST_TYPES: [i64; 22] =
    [3, 8, 9, 10, 13, 14, 15, 18, 20, 21, 22, 23, 24, 25, 26, 27, 28, 30, 31, 35, 39, 44];
/// The gifts only a player reads (Light, Detect, Comprehend Languages): a companion is not given them.
pub const COMPANION_UNREAD_TYPES: [i64; 3] = [15, 39, 44];
/// The families a stranger may give.
pub const STRANGER_CAST_TYPES: [i64; 9] = [3, 8, 9, 10, 18, 20, 27, 30, 35];
/// A mate within this radius at the ready arms a CasterOnly gift.
pub const ALLY_ARM_RADIUS: f64 = 10.0;
pub const ALLY_ARMED_LINE: &str = "Aim at a party member to cast it on them, or anywhere else to cast it on yourself.";
pub const COMPANION_ARMED_LINE: &str =
    "Aim at your companion to cast it on them, or anywhere else to cast it on yourself.";
/// A gift's line is said at most once in this many seconds.
pub const GIFT_LINE_QUIET_S: f64 = 10.0;

/// An effect's type when it is a real one (an integer of 0 or more).
fn real_type(e: &Value) -> Option<i64> {
    let t = e.get("type")?.as_f64()?;
    (t >= 0.0 && t.fract() == 0.0 && t.is_finite()).then_some(t as i64)
}

/// `allyEffect(e)`: one of the beneficial families.
pub fn ally_effect(e: &Value) -> bool {
    real_type(e).is_some_and(|t| ALLY_CAST_TYPES.contains(&t))
}

/// `companionEffect(e)`: a gift a companion can use.
pub fn companion_effect(e: &Value) -> bool {
    real_type(e).is_some_and(|t| ALLY_CAST_TYPES.contains(&t) && !COMPANION_UNREAD_TYPES.contains(&t))
}

/// `strangerEffect(e)`: a gift on the stranger's list.
pub fn stranger_effect(e: &Value) -> bool {
    real_type(e).is_some_and(|t| ALLY_CAST_TYPES.contains(&t) && STRANGER_CAST_TYPES.contains(&t))
}

fn real_effects(spell: &Value) -> Vec<&Value> {
    spell
        .get("effects")
        .and_then(Value::as_array)
        .map_or(Vec::new(), |l| l.iter().filter(|e| real_type(e).is_some()).collect())
}

/// `allyCastable(spell)`: at least one real effect, and every one beneficial.
pub fn ally_castable(spell: &Value) -> bool {
    let fx = real_effects(spell);
    !fx.is_empty() && fx.iter().all(|e| ally_effect(e))
}

/// `companionCastable(spell)`: a gift that carries something a companion can use.
pub fn companion_castable(spell: &Value) -> bool {
    ally_castable(spell) && real_effects(spell).iter().any(|e| companion_effect(e))
}

/// `strangerCastable(spell)`: at least one real effect, and every one on the stranger's list.
pub fn stranger_castable(spell: &Value) -> bool {
    let fx = real_effects(spell);
    !fx.is_empty() && fx.iter().all(|e| stranger_effect(e))
}

fn icon_of(v: &Value) -> f64 {
    v.get("icon")
        .and_then(Value::as_f64)
        .filter(|&i| i.fract() == 0.0 && (0.0..SPELL_ICON_COUNT).contains(&i))
        .unwrap_or(0.0)
}

fn element_of(v: &Value) -> Value {
    v.get("element").filter(|e| !e.is_null()).cloned().unwrap_or(json!(4))
}

/// Which list the receiver keeps of what arrived.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum GiftFrom {
    /// A party mate: every beneficial family.
    #[default]
    Mate,
    /// Anyone else: the stranger's list.
    Stranger,
    /// The caster's own companion: what he can use.
    Companion,
}

/// `allyCastSpell(d, { stranger, companion })`: the record the receiver applies, as a self-cast, reduced to the
/// effects `from` may give; `None` when nothing is left.
pub fn ally_cast_spell(d: &Value, from: GiftFrom) -> Option<Value> {
    let list = d.get("effects")?.as_array()?;
    let keep: fn(&Value) -> bool = match from {
        GiftFrom::Stranger => stranger_effect,
        GiftFrom::Companion => companion_effect,
        GiftFrom::Mate => ally_effect,
    };
    let effects: Vec<Value> = list.iter().filter(|e| keep(e)).take(MAX_EFFECTS_PER_SPELL).cloned().collect();
    if effects.is_empty() {
        return None;
    }
    Some(json!({
        "name": d.get("name").and_then(Value::as_str).unwrap_or(""),
        "element": element_of(d),
        "rangeType": 0,
        "effects": effects,
        "icon": icon_of(d),
        "index": -1,
        "custom": true,
    }))
}

/// `allyReachFor(rangeType)`: touch reach for CasterOnly and ByTouch, range reach for SingleTargetAtRange, `None`
/// for the area types.
pub fn ally_reach_for(range_type: &Value) -> Option<f64> {
    let t = range_type.as_f64()?;
    if t == 0.0 || t == 1.0 {
        Some(ALLY_TOUCH_REACH)
    } else if t == 2.0 {
        Some(ALLY_RANGE_REACH)
    } else {
        None
    }
}

/// `allyCastFrame(spell, level, to)`: the frame the caster sends, its level clamped to the wire's bound and a
/// CasterOnly spell sent as a touch.
pub fn ally_cast_frame(spell: &Value, level: &Value, to: &Value) -> Value {
    let n = to_number(Some(level));
    let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
    let level = (CAST_LEVEL_MAX as f64).min(n.trunc().max(1.0));
    let name = match spell.get("name") {
        None | Some(Value::Null) => String::new(),
        Some(v) => value_to_js_string(v),
    };
    let range = if spell.get("rangeType").and_then(Value::as_f64) == Some(2.0) { 2 } else { 1 };
    let effects: Vec<Value> = real_effects(spell).into_iter().take(MAX_EFFECTS_PER_SPELL).cloned().collect();
    json!({
        "to": to,
        "level": level,
        "spell": { "name": name, "element": element_of(spell), "rangeType": range, "icon": icon_of(spell), "effects": effects },
    })
}

/// `allyCastCasterLine(spellName, who)`.
pub fn ally_cast_caster_line(spell_name: &str, who: &str) -> String {
    format!("You cast {} on {who}.", if spell_name.is_empty() { "a spell" } else { spell_name })
}

/// `allyCastCasterLineMany(spellName, names)`: one line for a gift that reached several.
pub fn ally_cast_caster_line_many(spell_name: &str, names: &[&str]) -> Option<String> {
    let mut list: Vec<&str> = Vec::new();
    for n in names.iter().filter(|n| !n.is_empty()) {
        if !list.contains(n) {
            list.push(n);
        }
    }
    let (last, rest) = list.split_last()?;
    let who = if rest.is_empty() { last.to_string() } else { format!("{} and {last}", rest.join(", ")) };
    Some(ally_cast_caster_line(spell_name, &who))
}

/// `allyCastTargetLine(who, spellName)`.
pub fn ally_cast_target_line(who: &str, spell_name: &str) -> String {
    format!("{who} casts {} on you.", if spell_name.is_empty() { "a spell" } else { spell_name })
}

/// `allyCastPlaqueLine(spellName, who)`.
pub fn ally_cast_plaque_line(spell_name: &str, who: &str) -> String {
    format!("Cast {} on {who}", if spell_name.is_empty() { "the spell" } else { spell_name })
}

/// `createGiftLineGate(nowMs)`: says a gift's line when fresh, never said, or last said the quiet window ago.
#[derive(Clone, Debug, Default)]
pub struct GiftLineGate {
    said: HashMap<String, f64>,
}

impl GiftLineGate {
    /// `pass(key, fresh)` at the real clock `now_ms`.
    pub fn pass(&mut self, key: &str, fresh: bool, now_ms: f64) -> bool {
        let window = GIFT_LINE_QUIET_S * 1000.0;
        if let Some(&last) = self.said.get(key) {
            if !fresh && now_ms - last < window {
                return false;
            }
        }
        self.said.insert(key.to_string(), now_ms);
        if self.said.len() > 64 {
            self.said.retain(|_, at| now_ms - *at < window || (now_ms - *at).is_nan());
        }
        true
    }
}
