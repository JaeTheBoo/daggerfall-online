//! src/scenes/naval/cacheHaul.js `cacheHauled`: a treasure chart's cache hauled up - two of a strongbox's lots and the
//! chart's gold, said. Where a home holds the character the captain's `raiseCache` answers a promise and the home's
//! act pays (its answer said through [`promised_words`]); else the lots are the page's own, rolled by `hold`.
//!
//! CLIENT-DECIDES: cacheHaul.js:17 - with no home, the client rolls the cache's lots and gold itself.

use dfo_rulesc::systems::naval::plunder::{STRONGBOX_KEY, STRONGBOX_RARITY_TIER};
use dfo_sysb::naval::sea_acts::CACHE_LOTS;

/// The haul's words (`hauledWords`).
pub fn hauled_words(gold: f64, things: usize, swim: bool, over: bool) -> String {
    format!(
        "You {} up the cache: {}{} {}{}.",
        if swim { "drag" } else { "haul" },
        if gold != 0.0 && !gold.is_nan() { format!("{} gold and ", dfo_js::num_str(gold)) } else { String::new() },
        things,
        if things == 1 { "thing" } else { "things" },
        if over { " (more than you can carry)" } else { "" },
    )
}

/// The home's answer to `raiseCache`, said once it comes: its haul, or its own words (`text ?? ''`).
pub fn promised_words(ok: bool, gold: f64, things: usize, text: Option<&str>, swim: bool) -> String {
    if ok {
        hauled_words(gold, things, swim, false)
    } else {
        text.unwrap_or("").to_string()
    }
}

/// What the captain's `raiseCache(site)` answered: the chart's gold (0 with no captain), or a home's promise.
pub enum Raised {
    Paid(f64),
    Promise,
}

/// The cache of a site hauled, the lots the page's own: `raised` the captain's answer, `hold(key, tier)` a strongbox's
/// lot, `give(items)` the items into the boat (true: more than the pack could carry), `note(items)` the log's plunder,
/// `say(text, seconds)`. A promise: nothing rolled here, the home's answer said when it comes.
pub fn cache_hauled<I>(
    raised: Raised,
    hold: &mut dyn FnMut(&str, f64) -> Vec<I>,
    give: &mut dyn FnMut(&[I]) -> bool,
    note: &mut dyn FnMut(&[I]),
    say: &mut dyn FnMut(String, f64),
    swim: bool,
) {
    let Raised::Paid(paid) = raised else { return };
    let mut items = Vec::new();
    for _ in 0..CACHE_LOTS as usize {
        items.extend(hold(STRONGBOX_KEY, STRONGBOX_RARITY_TIER));
    }
    let over = !items.is_empty() && give(&items);
    if !items.is_empty() {
        note(&items);
    }
    say(hauled_words(paid, items.len(), swim, over), 5.0);
}
