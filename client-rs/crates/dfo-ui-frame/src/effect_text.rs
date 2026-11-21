//! The cosmetic effects' words and inks (`src/ui/effectText.js`): each kill, portal and mount effect's name, what it
//! looks like, its slot's name, and the colour and glow a card writes its name in. Which effects exist and who holds
//! them is the effect law's (src/net/effectLaw.js); `effects_held_of` here only filters a held list by it.

/// `effectName(slot, key)`: the key itself when unknown.
pub fn effect_name(slot: &str, key: &str) -> String {
    let s = match (slot, key) {
        ("kill", "ashen") => "Ashen Shatter",
        ("kill", "voidrend") => "Voidrend",
        ("kill", "pyre") => "Daedric Pyre",
        ("kill", "tonal") => "Tonal Shatter",
        ("portal", "runic") => "Runic Stone",
        ("portal", "daedric") => "Daedric Stone",
        ("portal", "aetheric") => "Aetheric Stone",
        ("portal", "brass") => "Brass Gate",
        ("mount", "warhorse") => "Daedric Warhorse",
        ("mount", "spectral") => "Spectral Steed",
        ("mount", "dawnfire") => "Dawnfire Charger",
        ("mount", "automaton") => "Brass Automaton",
        _ => return key.to_string(),
    };
    s.into()
}

/// `effectLook(slot, key)`: empty when unknown.
pub fn effect_look(slot: &str, key: &str) -> &'static str {
    match (slot, key) {
        ("kill", "ashen") => "A foe you kill crumbles to ash from the feet up. Bone shards fall, and grey dust rolls out over the ground.",
        ("kill", "voidrend") => "A rift tears open in the foe you kill. Its shards spiral into the void, and the rift snaps shut in a ring of violet light.",
        ("kill", "pyre") => "A Daedric sigil burns into the ground under the foe you kill. A pillar of crimson fire takes it, and embers storm upward.",
        ("kill", "tonal") => "The foe you kill bursts into brass cogs and steam. A blue tonal ring rolls out over the ground.",
        ("portal", "runic") => "Your portals turn ice-blue inside a ring of carved runes that glow as it turns.",
        ("portal", "daedric") => "A jagged arch of black iron thrusts up round a crimson vortex. Its runes crawl, embers rise, and it opens in a burst.",
        ("portal", "aetheric") => "Crystal shards rise off the ground and gather into a turning ring. It opens with a chime of its own.",
        ("portal", "brass") => "A ring of brass cogs turns round a blue aetherium core. Steam vents at its foot.",
        ("mount", "warhorse") => "Your horse turns black and crimson under scaled barding with burning edges. Its mane burns, and smoke and embers roll off its hooves.",
        ("mount", "spectral") => "Your horse turns to a pale blue ghost that fades at the legs. Light wisps off it, and its hooves leave glowing prints.",
        ("mount", "dawnfire") => "Your horse turns radiant gold, its legs burning up from the hooves. Its mane is golden fire, and its hoofprints burn.",
        ("mount", "automaton") => "Your horse wears riveted brass plates set with aetherium studs. Sparks fly off its hooves, and steam breathes from its chest.",
        _ => "",
    }
}

/// `effectSlotName(slot)`.
pub fn effect_slot_name(slot: &str) -> String {
    match slot {
        "kill" => "Kill effect".into(),
        "portal" => "Portals".into(),
        "mount" => "Mount".into(),
        _ => slot.into(),
    }
}

/// `EFFECT_INK`: an effect's name colour and its glow.
pub fn effect_ink(slot: &str, key: &str) -> Option<(&'static str, &'static str)> {
    Some(match (slot, key) {
        ("kill", "ashen") => ("#e4ddd2", "rgba(255, 140, 60, 0.55)"),
        ("kill", "voidrend") => ("#d0adff", "rgba(150, 80, 255, 0.6)"),
        ("kill", "pyre") => ("#ff8f52", "rgba(255, 60, 10, 0.6)"),
        ("kill", "tonal") => ("#ffd27a", "rgba(90, 190, 255, 0.6)"),
        ("portal", "runic") => ("#aee6ff", "rgba(80, 170, 255, 0.6)"),
        ("portal", "daedric") => ("#ff6e4e", "rgba(220, 30, 10, 0.6)"),
        ("portal", "aetheric") => ("#e8ccff", "rgba(170, 110, 255, 0.6)"),
        ("portal", "brass") => ("#f0c060", "rgba(80, 180, 255, 0.5)"),
        ("mount", "warhorse") => ("#ff5e40", "rgba(200, 20, 10, 0.6)"),
        ("mount", "spectral") => ("#d2efff", "rgba(120, 190, 255, 0.7)"),
        ("mount", "dawnfire") => ("#ffd56c", "rgba(255, 150, 30, 0.6)"),
        ("mount", "automaton") => ("#ebc47c", "rgba(90, 200, 255, 0.45)"),
        _ => return None,
    })
}

/// `KIND_INK`: a shop ware's name colour and glow by its kind (a pass's for an unknown kind).
pub fn kind_ink(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "bundle" => ("#ffd27a", "rgba(255, 190, 80, 0.45)"),
        "boost" => ("#9fdcff", "rgba(90, 190, 255, 0.55)"),
        "aurum" => ("#ffe58a", "rgba(255, 200, 80, 0.55)"),
        _ => ("#ffe2a8", "rgba(255, 190, 80, 0.5)"),
    }
}

/// `effectsHeldOf(held)`: each slot's held keys the law knows (`known(slot, key)`, src/net/effectLaw.js `effectOf`).
pub fn effects_held_of(
    slots: &[&str],
    held: &dyn Fn(&str) -> Vec<String>,
    known: &dyn Fn(&str, &str) -> bool,
) -> Vec<(String, Vec<String>)> {
    slots.iter().map(|&s| (s.to_string(), held(s).into_iter().filter(|k| known(s, k)).collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_looks_and_inks() {
        assert_eq!(effect_name("mount", "spectral"), "Spectral Steed");
        assert_eq!(effect_name("mount", "pony"), "pony");
        assert!(effect_look("kill", "pyre").starts_with("A Daedric sigil"));
        assert_eq!(effect_slot_name("portal"), "Portals");
        assert_eq!(effect_ink("kill", "tonal").unwrap().0, "#ffd27a");
        assert_eq!(kind_ink("nope"), kind_ink("pass"));
        let held = effects_held_of(&["kill"], &|_| vec!["ashen".into(), "bogus".into()], &|_, k| k == "ashen");
        assert_eq!(held, vec![("kill".into(), vec!["ashen".into()])]);
    }
}
