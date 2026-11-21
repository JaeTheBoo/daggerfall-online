//! An Identify spell's pass over the pieces staged in the trade window (`src/systems/identifyAsk.js`): where the
//! server holds it, the staged pieces go up as a deed and the home's tally is said; elsewhere the page rolls the pass
//! itself, as the trade window always did.

use dfo_economy::trade_modes::{identified_tally_text, identify_spell_pass};
use dfo_items::Item;
use serde_json::{json, Value};

/// `DEED_IDENTIFY_MOST` (src/net/gsDeedLaw.js): the most pieces one `id` deed names.
pub const DEED_IDENTIFY_MOST: usize = 256;

/// The three doors the served path needs, as they stand now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Served {
    /// `homeLaysServed()`: the home holds the rules.
    pub home_lays: bool,
    /// `deedServed()`: a game server takes deeds.
    pub deed: bool,
    /// `servedCasts()`: the cast went to a game server.
    pub casts: bool,
}

/// A piece's uid as the deed can name it: sixteen lowercase hex.
fn uid_ok(it: &Value) -> bool {
    it.get("uid")
        .and_then(Value::as_str)
        .is_some_and(|u| u.len() == 16 && u.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// `identifyServed(staged)`.
pub fn identify_served(s: Served, staged: &[Value]) -> bool {
    s.home_lays
        && s.deed
        && s.casts
        && !staged.is_empty()
        && staged.len() <= DEED_IDENTIFY_MOST
        && staged.iter().all(uid_ok)
}

/// `identifyCast(staged, chance)`'s answer, and the deed it tells (None where the page rolled).
#[derive(Clone, Debug, PartialEq)]
pub struct Cast {
    pub success_count: usize,
    pub total: usize,
    /// The staged indices identified here (set `isIdentified` on each).
    pub identified: Vec<usize>,
    pub spend_magicka: bool,
    /// Whether the page says the tally (false where the home will).
    pub said: bool,
    /// The deed told to the game server: `{ k: 'id', u: [uids] }`.
    pub deed: Option<Value>,
}

/// `identifyCast(staged, chance)`. `rolls` are the page's own draws (`Math.random`), one per piece not yet known.
/// The local roll is the page deciding: it stands only where no server holds the cast.
pub fn identify_cast(s: Served, staged: &[Value], chance: f64, rolls: &[f64]) -> Cast {
    if identify_served(s, staged) {
        let uids: Vec<Value> = staged.iter().map(|it| it.get("uid").cloned().unwrap_or(Value::Null)).collect();
        return Cast {
            success_count: 0,
            total: staged.len(),
            identified: Vec::new(),
            spend_magicka: !staged.is_empty(),
            said: false,
            deed: Some(json!({ "k": "id", "u": uids })),
        };
    }
    let items: Vec<Item> = staged.iter().map(|v| Item::from_value(v).unwrap_or_else(|| Item::new("", -1))).collect();
    let p = identify_spell_pass(&items, chance, rolls);
    Cast {
        success_count: p.success_count,
        total: p.total,
        identified: p.identified,
        spend_magicka: p.spend_magicka,
        said: true,
        deed: None,
    }
}

/// `identifyTold(f)`: the home's tally of a pass it laid, as the HUD says it; None for a frame that is not one.
pub fn identify_told(f: &Value) -> Option<String> {
    if f.get("w").and_then(Value::as_str) != Some("idfy") {
        return None;
    }
    let s = f.get("s").and_then(Value::as_f64).filter(|x| crate::js::is_safe_integer(*x))?;
    let n = f.get("n").and_then(Value::as_f64).filter(|x| crate::js::is_safe_integer(*x))?;
    Some(identified_tally_text(s, n))
}
