//! The character sheet door's rules (`src/ui/charSheetDoor.js`): which level-up screen a character owes and whether
//! its fanfare still sounds, the PvP-30 ask that holds it back (`src/ui/levelUp/pvp30Ask.js`), the sheet page's doors and
//! the wait's words. The screens and the wait's painting are the drawing thread's.

use serde_json::Value;

use crate::js::{template_string, truthy};

pub const RISEN_WAIT_TEXT: &str = "You have risen.";
pub const OGHMA_WAIT_TEXT: &str = "The Oghma Infinium.";
/// How long a paused game may sit blank before the wait is drawn.
pub const LEVELUP_WAIT_MS: f64 = 120.0;
/// `PVP_FLAG.level` (src/systems/wild/pvpFlag.js): the level that opens PvP.
pub const PVP_FLAG_LEVEL: f64 = dfo_arena::pvp::flag::PVP_FLAG.level;

/// `pvp30Asks(e)`: an online character about to rise to the PvP level asks first, until it said Yes (`said`).
pub fn pvp30_asks(e: &Value, said: bool) -> bool {
    e.get("_online") == Some(&Value::Bool(true))
        && e.get("readyToLevelUp") == Some(&Value::Bool(true))
        && !truthy(e.get("oghmaLevelUp"))
        && e.get("level").and_then(Value::as_f64) == Some(PVP_FLAG_LEVEL - 1.0)
        && !said
}

/// The default `virtue` of levelUpScreenFor: no Oghma level, and the character levels by Virtue.
pub fn virtue_default(e: &Value) -> bool {
    !truthy(e.get("oghmaLevelUp")) && e.get("levelingSystem").and_then(Value::as_str) == Some("virtue")
}

/// The screen a level owes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rollout {
    /// The Virtue screen, else DFU's own.
    pub virtue: bool,
    /// The fanfare sounds.
    pub fanfare: bool,
}

/// src/systems/levelCap.js `releaseCapLatch(entity)`: a level latched before the cap (`LEVEL_CAP`, `level ?? 1`) is let go at it,
/// an Oghma level kept. Answers whether one was.
pub fn release_cap_latch(e: &mut Value) -> bool {
    let level = match e.get("level") {
        None | Some(Value::Null) => 1.0,
        v => crate::js::to_number(v),
    };
    // a NaN level is under the cap, as the JS's `level >= LEVEL_CAP` reads it
    let capped = level >= dfo_sheet::level::LEVEL_CAP;
    if !truthy(e.get("readyToLevelUp")) || truthy(e.get("oghmaLevelUp")) || !capped {
        return false;
    }
    let Some(o) = e.as_object_mut() else { return false };
    o.insert("readyToLevelUp".into(), Value::Bool(false));
    o.insert("pendingLevel".into(), Value::Null);
    o.insert("pendingBonusPool".into(), Value::Null);
    true
}

/// `levelUpScreenFor(entity, virtue)` without the screens: the cap's latch let go first ([`release_cap_latch`]), then
/// None with nothing owed or while the PvP-30 ask waits. `fanfare_owed` is the level notice's word for the pending
/// level; `fanfared` the level key this door last sounded for the entity (kept by the host per entity), updated when
/// the fanfare sounds.
pub fn level_up_rollout(
    e: &mut Value,
    virtue: bool,
    pvp30_said: bool,
    fanfare_owed: bool,
    fanfared: &mut Option<String>,
) -> Option<Rollout> {
    release_cap_latch(e);
    if !truthy(e.get("readyToLevelUp")) || pvp30_asks(e, pvp30_said) {
        return None;
    }
    let or = |k: &str, d: &str| match e.get(k) {
        None | Some(Value::Null) => d.to_string(),
        v => template_string(v),
    };
    let level = format!("{}:{}", or("pendingLevel", "oghma"), or("level", "0"));
    let fanfare = fanfare_owed && fanfared.as_deref() != Some(level.as_str());
    if fanfare {
        *fanfared = Some(level);
    }
    Some(Rollout { virtue, fanfare })
}

/// `sheetPageDoors(bag, close)`: which of the host's arms the sheet page offers (pack, spellbook, chronicle, arena) -
/// a door only where the host gave that arm.
pub fn sheet_page_doors(has_arm: impl Fn(&str) -> bool) -> [(&'static str, bool); 4] {
    [
        ("openPack", has_arm("openPack")),
        ("openSpellbook", has_arm("openSpellbook")),
        ("openChronicle", has_arm("openChronicle")),
        ("openArena", has_arm("openArena")),
    ]
}

/// `paintLevelUpWait`'s words: the Oghma Infinium grants no level, so it is never announced as one.
pub fn level_up_wait_text(oghma: bool) -> &'static str {
    if oghma {
        OGHMA_WAIT_TEXT
    } else {
        RISEN_WAIT_TEXT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rollout_owes_once_per_level() {
        let mut e = json!({ "readyToLevelUp": true, "pendingLevel": 5, "level": 4 });
        let mut kept = None;
        assert_eq!(
            level_up_rollout(&mut e, false, false, true, &mut kept),
            Some(Rollout { virtue: false, fanfare: true })
        );
        assert_eq!(kept.as_deref(), Some("5:4"));
        assert_eq!(
            level_up_rollout(&mut e, true, false, true, &mut kept),
            Some(Rollout { virtue: true, fanfare: false })
        );
        let mut oghma = json!({ "readyToLevelUp": true, "oghmaLevelUp": true });
        assert_eq!(level_up_rollout(&mut oghma, false, false, true, &mut kept).map(|r| r.fanfare), Some(true));
        assert_eq!(kept.as_deref(), Some("oghma:0"));
        assert_eq!(level_up_rollout(&mut json!({}), false, false, true, &mut kept), None);
        assert_eq!(
            level_up_rollout(&mut e, false, false, false, &mut None),
            Some(Rollout { virtue: false, fanfare: false })
        );
    }

    #[test]
    fn a_level_latched_past_the_cap_opens_nothing() {
        // src/systems/levelCap.js releaseCapLatch: at LEVEL_CAP 45 with no Oghma level the latch is let go before the rollout
        let mut e = json!({ "readyToLevelUp": true, "level": 45, "pendingLevel": 46, "pendingBonusPool": 3 });
        let mut kept = None;
        assert_eq!(level_up_rollout(&mut e, false, false, true, &mut kept), None);
        assert_eq!(e, json!({ "readyToLevelUp": false, "level": 45, "pendingLevel": null, "pendingBonusPool": null }));
        assert_eq!(kept, None);
        // an Oghma level at the cap is still owed, and below the cap nothing is let go
        let mut oghma = json!({ "readyToLevelUp": true, "level": 45, "oghmaLevelUp": true });
        assert!(level_up_rollout(&mut oghma, false, false, true, &mut None).is_some());
        let mut under = json!({ "readyToLevelUp": true, "level": "44", "pendingLevel": 45 });
        assert!(level_up_rollout(&mut under, false, false, true, &mut None).is_some());
        assert_eq!(under["readyToLevelUp"], json!(true));
    }

    #[test]
    fn pvp30_holds_the_rollout() {
        let mut e = json!({ "_online": true, "readyToLevelUp": true, "level": 29, "pendingLevel": 30 });
        assert!(pvp30_asks(&e, false));
        assert_eq!(level_up_rollout(&mut e, false, false, true, &mut None), None);
        assert!(level_up_rollout(&mut e, false, true, true, &mut None).is_some());
        assert!(!pvp30_asks(&json!({ "_online": true, "readyToLevelUp": true, "level": 28 }), false));
        assert!(!pvp30_asks(&json!({ "_online": 1, "readyToLevelUp": true, "level": 29 }), false));
        assert!(virtue_default(&json!({ "levelingSystem": "virtue" })));
        assert!(!virtue_default(&json!({ "levelingSystem": "virtue", "oghmaLevelUp": true })));
        assert_eq!(level_up_wait_text(true), OGHMA_WAIT_TEXT);
        assert_eq!(sheet_page_doors(|a| a == "openPack")[0], ("openPack", true));
    }
}
