//! `src/systems/curseRepair.js`: give back the curse the round clock took. A curse's tagged spells outlive a pruned curse
//! entry (nothing but the cure removes them), so a tagged spell with no curse behind it is a curse the prune took. The
//! clan is read from the vampire's own spells; a lycanthrope's strain is the caller's (Werewolf by default).

use serde_json::Value;

/// `VAMPIRE_CLANS` (the clan factions' own ids) and `LYCANTHROPY_TYPES`.
pub const ANTHOTIS: f64 = 157.0;
pub const WEREWOLF: f64 = 1.0;
/// The curses' spell tags.
pub const LYCANTHROPY_SPELL_TAG: &str = "lycanthrope";
pub const VAMPIRE_SPELL_TAG: &str = "vampire";

/// `VAMPIRE_CLAN_SPELLS` in the order `Object.entries` walks it (integer keys ascending).
pub const VAMPIRE_CLAN_SPELLS: [(f64, &[f64]); 8] = [
    (150.0, &[85.0]),
    (151.0, &[20.0, 33.0]),
    (152.0, &[64.0]),
    (153.0, &[23.0, 6.0]),
    (154.0, &[94.0]),
    (155.0, &[50.0]),
    (156.0, &[17.0]),
    (158.0, &[11.0, 12.0, 13.0]),
];

/// `inferVampireClan(indexes)`: the clan whose clan spells are all among `indexes`; none is Anthotis.
pub fn infer_vampire_clan(indexes: &[Option<f64>]) -> f64 {
    for (clan, ids) in VAMPIRE_CLAN_SPELLS {
        if !ids.is_empty() && ids.iter().all(|id| indexes.contains(&Some(*id))) {
            return clan;
        }
    }
    ANTHOTIS
}

/// What `repairLostCurses` gives back: the curse to restore (`createVampirismCurse(entity, clan, { restore: true })`
/// or `createLycanthropyCurse(entity, type, { restore: true })`), or nothing lost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LostCurse {
    Vampirism { clan: f64 },
    Lycanthropy { strain: f64 },
}

fn live(entity: &Value, racial: &str) -> bool {
    entity.get("activeEffects").and_then(Value::as_array).is_some_and(|l| {
        l.iter().any(|a| {
            a.get("kind").and_then(Value::as_str) == Some("racialOverride")
                && a.get("racial").and_then(Value::as_str) == Some(racial)
                && !a.get("ended").is_some_and(crate::js::truthy)
        })
    })
}

/// `repairLostCurses(entity, { lycanthropyType })`'s decision: idempotent, so a curse live again is not lost.
pub fn lost_curse(entity: &Value, lycanthropy_type: f64) -> Option<LostCurse> {
    let t = |k: &str| entity.get(k).is_some_and(crate::js::truthy);
    if live(entity, "lycanthropy") || live(entity, "vampirism") || t("racialOverride") || t("racialOverridePending") {
        return None;
    }
    let effects = entity.get("activeEffects").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let infected = effects
        .iter()
        .any(|a| a.get("infection").is_some_and(crate::js::truthy) && !a.get("ended").is_some_and(crate::js::truthy));
    if infected {
        return None;
    }
    let spells = entity.get("spells").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let tag = |s: &Value, t: &str| s.get("tag").and_then(Value::as_str) == Some(t);
    let vampire: Vec<Option<f64>> =
        spells.iter().filter(|s| tag(s, VAMPIRE_SPELL_TAG)).map(|s| s.get("index").and_then(Value::as_f64)).collect();
    if !vampire.is_empty() {
        return Some(LostCurse::Vampirism { clan: infer_vampire_clan(&vampire) });
    }
    if spells.iter().any(|s| tag(s, LYCANTHROPY_SPELL_TAG)) {
        return Some(LostCurse::Lycanthropy { strain: lycanthropy_type });
    }
    None
}
