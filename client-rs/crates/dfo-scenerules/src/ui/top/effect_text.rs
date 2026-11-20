//! The effects' words (`src/ui/effectText.js`): each kill effect's, portal skin's and mount look's name and look, each
//! slot's word, and a wardrobe answer's held effects checked against the catalogue. The inks are CSS, the drawing
//! thread's.

use serde_json::{json, Map, Value};

use crate::js::t;

/// `EFFECTS` (src/net/effectLaw.js): every effect as `(slot, key)`, in the catalogue's order.
pub const EFFECTS: [(&str, &str); 12] = [
    ("kill", "ashen"),
    ("kill", "voidrend"),
    ("kill", "pyre"),
    ("kill", "tonal"),
    ("portal", "runic"),
    ("portal", "daedric"),
    ("portal", "aetheric"),
    ("portal", "brass"),
    ("mount", "warhorse"),
    ("mount", "spectral"),
    ("mount", "dawnfire"),
    ("mount", "automaton"),
];

/// `EFFECT_TEXT`: `<slot>:<key>` to the name's text key and English.
const EFFECT_TEXT: [(&str, &str, &str); 12] = [
    ("kill:ashen", "effect.kill.ashen", "Ashen Shatter"),
    ("kill:voidrend", "effect.kill.voidrend", "Voidrend"),
    ("kill:pyre", "effect.kill.pyre", "Daedric Pyre"),
    ("kill:tonal", "effect.kill.tonal", "Tonal Shatter"),
    ("portal:runic", "effect.portal.runic", "Runic Stone"),
    ("portal:daedric", "effect.portal.daedric", "Daedric Stone"),
    ("portal:aetheric", "effect.portal.aetheric", "Aetheric Stone"),
    ("portal:brass", "effect.portal.brass", "Brass Gate"),
    ("mount:warhorse", "effect.mount.warhorse", "Daedric Warhorse"),
    ("mount:spectral", "effect.mount.spectral", "Spectral Steed"),
    ("mount:dawnfire", "effect.mount.dawnfire", "Dawnfire Charger"),
    ("mount:automaton", "effect.mount.automaton", "Brass Automaton"),
];

/// `EFFECT_LOOK`: each effect in a sentence or two.
const EFFECT_LOOK: [(&str, &str, &str); 12] = [
    ("kill:ashen", "effect.look.ashen", "A foe you kill crumbles to ash from the feet up. Bone shards fall, and grey dust rolls out over the ground."),
    ("kill:voidrend", "effect.look.voidrend", "A rift tears open in the foe you kill. Its shards spiral into the void, and the rift snaps shut in a ring of violet light."),
    ("kill:pyre", "effect.look.pyre", "A Daedric sigil burns into the ground under the foe you kill. A pillar of crimson fire takes it, and embers storm upward."),
    ("kill:tonal", "effect.look.tonal", "The foe you kill bursts into brass cogs and steam. A blue tonal ring rolls out over the ground."),
    ("portal:runic", "effect.look.runic", "Your portals turn ice-blue inside a ring of carved runes that glow as it turns."),
    ("portal:daedric", "effect.look.daedric", "A jagged arch of black iron thrusts up round a crimson vortex. Its runes crawl, embers rise, and it opens in a burst."),
    ("portal:aetheric", "effect.look.aetheric", "Crystal shards rise off the ground and gather into a turning ring. It opens with a chime of its own."),
    ("portal:brass", "effect.look.brass", "A ring of brass cogs turns round a blue aetherium core. Steam vents at its foot."),
    ("mount:warhorse", "effect.look.warhorse", "Your horse turns black and crimson under scaled barding with burning edges. Its mane burns, and smoke and embers roll off its hooves."),
    ("mount:spectral", "effect.look.spectral", "Your horse turns to a pale blue ghost that fades at the legs. Light wisps off it, and its hooves leave glowing prints."),
    ("mount:dawnfire", "effect.look.dawnfire", "Your horse turns radiant gold, its legs burning up from the hooves. Its mane is golden fire, and its hoofprints burn."),
    ("mount:automaton", "effect.look.automaton", "Your horse wears riveted brass plates set with aetherium studs. Sparks fly off its hooves, and steam breathes from its chest."),
];

/// `EFFECT_SLOT_TEXT`.
const EFFECT_SLOT_TEXT: [(&str, &str, &str); 3] = [
    ("kill", "effect.slot.kill", "Kill effect"),
    ("portal", "effect.slot.portal", "Portals"),
    ("mount", "effect.slot.mount", "Mount"),
];

fn said(table: &[(&str, &str, &str)], id: &str) -> Option<String> {
    table.iter().find(|r| r.0 == id).map(|r| t(r.1, r.2, &json!({})))
}

/// `effectName(slot, key)`: the effect's name, or its key where it has none.
pub fn effect_name(slot: &str, key: &str) -> String {
    said(&EFFECT_TEXT, &format!("{slot}:{key}")).unwrap_or_else(|| key.to_string())
}

/// `effectLook(slot, key)`: the effect's look, or ''.
pub fn effect_look(slot: &str, key: &str) -> String {
    said(&EFFECT_LOOK, &format!("{slot}:{key}")).unwrap_or_default()
}

/// `effectSlotName(slot)`: the slot's word, or the slot.
pub fn effect_slot_name(slot: &str) -> String {
    said(&EFFECT_SLOT_TEXT, slot).unwrap_or_else(|| slot.to_string())
}

/// `effectOf(slot, key)` answered as a yes: a string key that is an effect of the slot.
pub fn is_effect(slot: &str, key: &Value) -> bool {
    key.as_str().is_some_and(|k| EFFECTS.iter().any(|e| e.0 == slot && e.1 == k))
}

/// `effectsHeldOf(held)`: each slot's keys (kill, portal, mount) that are effects of it; a slot that is not an array
/// holds none.
pub fn effects_held_of(held: &Value) -> Value {
    let mut out = Map::new();
    for (slot, _) in EFFECTS {
        if out.contains_key(slot) {
            continue;
        }
        let keys = held.get(slot).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        out.insert(slot.into(), Value::Array(keys.iter().filter(|k| is_effect(slot, k)).cloned().collect()));
    }
    Value::Object(out)
}
