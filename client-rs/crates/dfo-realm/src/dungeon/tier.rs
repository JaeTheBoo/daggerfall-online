//! The dungeon tiers' words (`src/systems/dungeon/dungeonTier.js`). The tier itself is `dfo-events` (elite/spire.rs).

/// `DUNGEON_TIER_TEXT`: each tier's words; the code's `super` is the player's Abyss Dungeon.
pub const DUNGEON_TIER_TEXT: &[(&str, &str)] =
    &[("regular", "Regular Dungeon"), ("elite", "Elite Dungeon"), ("super", "Abyss Dungeon")];

/// `DUNGEON_SIZE_TEXT`.
pub const DUNGEON_SIZE_TEXT: &[(&str, &str)] = &[("small", "Small"), ("medium", "Medium"), ("large", "Large")];

/// The tier of a location's dungeon (src/systems/dungeon/dungeonTier.js `dungeonTier`, as dfo-events holds it): `None` with no dungeon.
pub fn dungeon_tier(has_dungeon: bool, super_tier: bool, elite: bool) -> Option<&'static str> {
    if !has_dungeon {
        return None;
    }
    Some(if super_tier {
        "super"
    } else if elite {
        "elite"
    } else {
        "regular"
    })
}

/// `dungeonTierText(loc)`: the tier's words, or `None` (no dungeon). `loc` is loose JSON.
pub fn dungeon_tier_text(loc: Option<&serde_json::Value>) -> Option<&'static str> {
    let l = loc?;
    let t = dungeon_tier(
        crate::js::truthy(l.get("hasDungeon")),
        l.get("superTier") == Some(&serde_json::Value::Bool(true)),
        l.get("elite") == Some(&serde_json::Value::Bool(true)),
    )?;
    DUNGEON_TIER_TEXT.iter().find(|(k, _)| *k == t).map(|(_, v)| *v)
}

/// `tierShown(online)`: the tiers are said online.
pub fn tier_shown(online: Option<&serde_json::Value>) -> bool {
    online == Some(&serde_json::Value::Bool(true))
}

/// `tierPhrase(label)`: "Regular Dungeon, Large", the size after a comma when known; "" for none.
pub fn tier_phrase(label: Option<&serde_json::Value>) -> String {
    let Some(l) = label else { return String::new() };
    if !crate::js::truthy(l.get("text")) {
        return String::new();
    }
    let text = crate::js::to_js_string(l.get("text"));
    if crate::js::truthy(l.get("size")) {
        format!("{text}, {}", crate::js::to_js_string(l.get("size")))
    } else {
        text
    }
}
