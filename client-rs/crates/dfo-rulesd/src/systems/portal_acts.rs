//! `src/systems/portalActs.js`: Portal Stones bought as a realm act (`portalBuy`). The sale is src/systems/portalStone.js
//! buyPortalStones, run on the character's pack: the Welkynd Shards go out and the stones come in, all of it or none
//! of it. The judge's run on the home's copy is the one that stands; the page runs the same sale as its half.

use dfo_events::gate::spoils::PORTAL_STONE_SHARDS;
use dfo_items::{Item, ItemRules};
use dfo_sysb::nr::portal_stone::{portal_stone_refusal, portal_stone_refusal_text, shards_held, spend_shards};
use serde_json::Value;

use super::act_place::Seat;
use super::card::card_pack_acts::ActAnswer;

const REFUSED: &str = "The realm refused this change. Try again later.";

/// `buyPortalStones(items, n)`: `n` stones for `n` prices of shards, onto the pack's unlocked stack of stones. `mint`
/// is src/systems/gate/gateSpoils.js `portalStones(count)`, the host's mint. Answers the refusal's reason (`count`, `shards`, `stack`).
pub fn buy_portal_stones(
    rules: &ItemRules,
    items: &mut Vec<Item>,
    n: f64,
    mint: &dyn Fn(f64) -> Item,
) -> Result<(), &'static str> {
    let onto = rules.find_existing_stack(items, &mint(1.0)).map(|i| items[i].num_or("stackCount", 1.0));
    if let Some(why) = portal_stone_refusal(shards_held(items), onto, n) {
        return Err(why);
    }
    if !spend_shards(items, n * PORTAL_STONE_SHARDS) {
        return Err("shards");
    }
    rules.add_item(items, mint(n), false);
    Ok(())
}

/// `PORTAL_RULES.portalBuy(entity, a)`: `a.n` stones bought where the act is seated, a building's interior (the page's
/// own run carries no seat). A purse short of shards, or a stack with no room, is refused in the counter's words.
pub fn portal_buy_rule(
    rules: &ItemRules,
    seat: &Seat,
    items: &mut Vec<Item>,
    a: &Value,
    mint: &dyn Fn(f64) -> Item,
) -> ActAnswer {
    let refused = match seat {
        Seat::Unknown => true,
        Seat::At(p) => p.get("kind").and_then(Value::as_str) != Some("interior"),
        Seat::Unseated => false,
    };
    if refused {
        return ActAnswer { ok: false, text: REFUSED.into() };
    }
    let n = a.get("n").and_then(Value::as_f64).unwrap_or(f64::NAN);
    match buy_portal_stones(rules, items, n, mint) {
        Ok(()) => ActAnswer { ok: true, text: String::new() },
        Err(why) => ActAnswer { ok: false, text: portal_stone_refusal_text(items, why) },
    }
}
