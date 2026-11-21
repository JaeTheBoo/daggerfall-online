//! The card packs' act rules (src/systems/card/cardPackActs.js, src/systems/realmActRules.js ACT_RULES): a pack bought at a tavern's
//! counter and a pack opened off a list, as the judge runs them over the act. The pack's five cards are drawn from the
//! act's own seeded source, so the page and the judge open the same cards. The purse is the host's (src/systems/court.js
//! totalGoldAmount and deductGold, letters of credit and all): `buy` takes the price and puts the pack in, or refuses.

use dfo_items::{Item, ItemRules};
use dfo_magic::prices::{trade_buy_price, Haggler};
use serde_json::{json, Map, Value};

/// `CARD_PACK_BASE_PRICE` (src/systems/card/cardSources.js).
pub const CARD_PACK_BASE_PRICE: f64 = 40.0;
/// src/systems/serviceActs.js `SERVICE_BUILDINGS.tavern`.
const TAVERN: f64 = 15.0;

/// An act's answer: done, or refused with the line.
#[derive(Clone, Debug, PartialEq)]
pub struct ActAnswer {
    pub ok: bool,
    pub text: String,
}
fn done() -> ActAnswer {
    ActAnswer { ok: true, text: String::new() }
}
fn refused() -> ActAnswer {
    ActAnswer { ok: false, text: "The realm refused this change. Try again later.".into() }
}
fn unheld() -> ActAnswer {
    ActAnswer { ok: false, text: "The realm does not hold one of those pieces yet. Try again in a moment.".into() }
}
fn poor() -> ActAnswer {
    ActAnswer { ok: false, text: "You do not have enough gold.".into() }
}

/// `cardPackPrice(quality, skills, { online })`: a pack's price at a counter, at least 1.
pub fn card_pack_price(quality: f64, h: Haggler, online: bool) -> f64 {
    dfo_motor::jsmath::max(1.0, trade_buy_price(CARD_PACK_BASE_PRICE, quality, h, online))
}

/// src/systems/actPlace.js `actPlaceOf(a)`, as the rule reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum ActPlace {
    /// The act names no seat (null): the act's own quality stands.
    Unseated,
    /// A seat the judge cannot read (false).
    Unknown,
    /// The seat's place: its kind and its building's type and quality, when it stands in one.
    At { kind: String, building: Option<(f64, Value)> },
}

/// `packBuyRule(entity, a)`: a pack bought where the act's seat stands, a tavern's interior, at its quality (else the
/// act's `q`). `buy(price)` is buyCardPack's purse: true when it took the price and put the pack in.
pub fn pack_buy_rule(
    place: &ActPlace,
    a: &Value,
    h: Haggler,
    online: bool,
    buy: &mut dyn FnMut(f64) -> bool,
) -> ActAnswer {
    let b = match place {
        ActPlace::Unknown => return refused(),
        ActPlace::At { kind, building } => {
            if kind != "interior" || building.as_ref().is_some_and(|(t, _)| *t != TAVERN) {
                return refused();
            }
            building.as_ref()
        }
        ActPlace::Unseated => None,
    };
    let safe = |v: &Value| v.as_f64().filter(|x| x.trunc() == *x && x.abs() <= 9007199254740991.0);
    let quality =
        b.and_then(|(_, q)| safe(q)).unwrap_or_else(|| a.get("q").and_then(Value::as_f64).unwrap_or(f64::NAN));
    if buy(card_pack_price(quality, h, online)) {
        done()
    } else {
        poor()
    }
}

/// `packOpenRule(entity, a)`: the first pack (not a quest's) in list `a.w` opened, one off its stack, its five cards
/// into that list. `entity` is the character's JSON; the lists are its `items`, `wagonItems` and `bagItems`.
pub fn pack_open_rule(rules: &ItemRules, entity: &mut Map<String, Value>, a: &Value) -> ActAnswer {
    let r = a.get("r").cloned().unwrap_or(Value::Null);
    if !dfo_sysa::law_acts::session_seed(&r) {
        return refused();
    }
    let name = a
        .get("w")
        .and_then(Value::as_str)
        .and_then(|w| dfo_rulesc::net::realm::craft_book::CRAFT_LISTS.iter().find(|(k, _)| *k == w).map(|(_, l)| *l));
    let Some(Value::Array(list)) = name.and_then(|n| entity.get_mut(n)) else { return unheld() };
    let Some(at) = list
        .iter()
        .position(|it| dfo_realm::iliac::items::is_card_pack(it) && !dfo_rulesc::js::truthy(it.get("questItem")))
    else {
        return unheld();
    };
    let stack = match list[at].get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => v.as_f64().unwrap_or(f64::NAN),
    };
    if stack > 1.0 {
        list[at]["stackCount"] = json!(stack - 1.0);
    } else {
        list.remove(at);
    }
    let mut rolls =
        dfo_loot::shared::seeded_rolls(&format!("craft:cardPackOpen:{}", dfo_rulesc::js::template_string(Some(&r))));
    let ids = dfo_arena::card::sources::roll_pack_cards(&mut rolls);
    let mut held: Vec<Item> = list.drain(..).map(|v| Item(v.as_object().cloned().unwrap_or_default())).collect();
    for id in ids {
        if let Some(c) = dfo_realm::iliac::items::mint_iliac_card(&json!(id), None) {
            rules.add_item(&mut held, Item(c.as_object().cloned().unwrap_or_default()), false);
        }
    }
    list.extend(held.into_iter().map(|i| Value::Object(i.0)));
    done()
}
