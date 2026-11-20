//! The crafts' rules the judge runs (item/itemActs.js CRAFT_RULES, realmActRules.js ACT_RULES) over the home's copy of
//! the character: hone, reforge, the gems' setting, unsetting and extraction, the curse lifted, the imprint and the
//! salvage. Each is rolled on the home's seed (`a.r`, `craft:<kind>:<seed>`), finds its piece by the uid the home gave
//! it, in the pack alone, and runs reforge.js's own press. The Rust client sends the act and lays the answer through
//! dfo-rulesc's craft book; this port is for the offline game and the conformance.
//!
//! Not ported (their laws wait on JS no crate ports): imbue (loot.js itemLawFindings), fletch (its Gen-held mint),
//! enchant (enchanting.js applyEnchantments), potionMix (inventory.js removeOne) and cook (camp.js cookFood on a list
//! of the Materials Bag). [`craft_rule`] answers `None` for them.

use dfo_items::{js, Item};
use dfo_loot::imprint::{codex_found_in, imprint_piece_of, IMPRINT_PRICE_GOLD, IMPRINT_PRICE_SHARDS};
use dfo_sysb::nr::portal_stone::{shards_held, spend_shards};
use serde_json::Value;

use crate::systems::card::card_pack_acts::{ActAnswer, ActPlace};
use crate::systems::reforge::{Forge, Payer};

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

/// `ruled(r)`: gold short is said so, any other refusal is the realm's.
fn ruled<T>(r: Result<T, &str>) -> ActAnswer {
    match r {
        Ok(_) => done(),
        Err("gold") => poor(),
        Err(_) => refused(),
    }
}

/// `indoors(a)`: a work with a place stands in a building; an act that names no seat stands anywhere.
fn indoors(place: &ActPlace) -> bool {
    match place {
        ActPlace::Unseated => true,
        ActPlace::Unknown => false,
        ActPlace::At { kind, .. } => kind == "interior",
    }
}

/// `packPiece(entity, uid)`: the pack's piece with that uid (`it.uid === uid`).
fn pack_piece(items: &[Item], uid: Option<&Value>) -> Option<usize> {
    items.iter().position(|it| js::strict_eq(it.get("uid"), uid))
}

/// A line index as the press reads `a.x` (anything not a number reads as no line).
fn line(a: &Value) -> f64 {
    a.get("x").and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A socket as the press reads `a.x ?? null`: `None` for the first; a value no socket has reads as none there.
fn socket(a: &Value) -> Option<usize> {
    match a.get("x") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_f64().filter(|x| *x >= 0.0 && x.fract() == 0.0).map_or(usize::MAX, |x| x as usize)),
    }
}

/// The craft kinds this module rules (CRAFT_RULES' keys it ports).
pub const CRAFT_RULED: [&str; 8] =
    ["hone", "reforge", "gemSet", "gemUnset", "gemExtract", "curseLift", "imprint", "salvage"];

/// `CRAFT_RULES[kind](entity, a)`: the craft judged and made on `entity` (its pack and purse), at the act's `place`
/// (actPlace.js actPlaceOf). `None` for a kind not ported here.
pub fn craft_rule(forge: &Forge, kind: &str, entity: &mut Payer, a: &Value, place: &ActPlace) -> Option<ActAnswer> {
    let seed = a.get("r").cloned().unwrap_or(Value::Null);
    if !CRAFT_RULED.contains(&kind) {
        return None;
    }
    if !dfo_sysa::law_acts::session_seed(&seed) {
        return Some(refused());
    }
    if kind == "salvage" {
        return Some(salvage_rule(forge, entity, a));
    }
    let placed = !matches!(kind, "gemSet" | "gemUnset");
    if placed && !indoors(place) {
        return Some(refused());
    }
    let Some(at) = pack_piece(&entity.items, a.get("u")) else { return Some(unheld()) };
    let mut rolls = dfo_loot::shared::seeded_rolls(&format!("craft:{kind}:{}", seed.as_str().unwrap_or("")));
    let answer = match kind {
        "hone" => ruled(forge.hone_piece(entity, at, line(a), &mut rolls)),
        "reforge" => ruled(forge.reforge_piece(entity, at, line(a), &mut rolls)),
        "gemSet" => {
            let gem = a.get("g").and_then(Value::as_str).unwrap_or("");
            ruled(forge.set_gem_piece(entity, at, gem, socket(a), None))
        }
        "gemUnset" => ruled(forge.unset_gem_piece(entity, at, socket(a))),
        "gemExtract" => ruled(forge.extract_gem_piece(entity, at, socket(a))),
        "curseLift" => {
            let gold = entity.total_gold();
            let r = dfo_loot::curse::lift_curse(forge.ladder, &mut entity.items[at], true, gold);
            if let Ok(price) = r {
                entity.deduct_gold(price);
            }
            ruled(r)
        }
        _ => {
            let id = a.get("x").and_then(Value::as_str).unwrap_or("");
            let cx = a.get("cx").cloned().unwrap_or(Value::Null);
            let found = |id: &str| codex_found_in(forge.ladder, &cx, id);
            let (shards, gold) = (shards_held(&entity.items), entity.total_gold());
            let r = imprint_piece_of(forge.ladder, &mut entity.items[at], id, true, shards, gold, &found);
            if r.is_ok() {
                spend_shards(&mut entity.items, IMPRINT_PRICE_SHARDS);
                entity.deduct_gold(IMPRINT_PRICE_GOLD);
            }
            ruled(r)
        }
    };
    Some(answer)
}

/// `salvageRule(entity, a)`: each named piece the pack holds broken; none broken is refused.
fn salvage_rule(forge: &Forge, entity: &mut Payer, a: &Value) -> ActAnswer {
    let uids: Vec<Value> = match a.get("u") {
        Some(Value::Array(l)) => l.clone(),
        Some(Value::String(s)) => s.chars().map(|c| Value::from(c.to_string())).collect(),
        _ => return refused(),
    };
    let mut seen: Vec<Value> = Vec::new();
    for u in uids {
        if !seen.iter().any(|s| js::strict_eq(Some(s), Some(&u))) {
            seen.push(u);
        }
    }
    let mut pieces = Vec::new();
    for u in &seen {
        match pack_piece(&entity.items, Some(u)) {
            Some(i) => pieces.push(i),
            None => return unheld(),
        }
    }
    let (count, _, _) = forge.salvage_many(&mut entity.items, &pieces);
    if count > 0 {
        done()
    } else {
        refused()
    }
}
