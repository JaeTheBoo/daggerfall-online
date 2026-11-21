//! The Stable page's acts online (src/ui/holdingsPages.js `stableAct`) on the character's save: horseCart.js
//! `summonTransport`, `sendTransportAway` and `renameHorse` on the Horse Cart and Cargo record
//! (`modData['horse-cart-and-cargo']`), and upkeepRuntime.js `act` (feed, treat, kit) on the pack.
// shortcut: no horse or wagon stands in this client's world, so a summon brings the pair to the player's side
// (WithPlayer, unstabled) instead of parking it a step behind (commitDeployment); the frame runtime is not ported.
// Upgrade when the world hosts horseCart.js's runtime.

use dfo_items::Item;
use dfo_powers::mounts::law::hcc_text;
use dfo_trades::horse::law::{
    normalize_save_data, resolve_horse_name_input, resolve_persistence_enabled_state, SaveData, HCC_VENDOR,
};
use dfo_travel::wagon::{horse_mode, wagon_mode};
use serde_json::Value;

/// What the Stable page reads beside the save: the switch, whether the player is indoors, and the upkeep's tiers.
#[derive(Clone, Copy, Debug, Default)]
pub struct StableIn {
    pub hcc: bool,
    pub inside: bool,
    pub care: Option<dfo_trades::upkeep::HorseCareRules>,
    pub wagon: Option<dfo_travel::wagon::WagonUpkeepRules>,
    /// The character's clock, minutes.
    pub now: f64,
}

fn items(save: &Value) -> Vec<Item> {
    let list = save.get("items").and_then(Value::as_array);
    list.into_iter().flatten().map(|v| Item(v.as_object().cloned().unwrap_or_default())).collect()
}

fn record(save: &Value) -> SaveData {
    normalize_save_data(save.pointer(&format!("/modData/{HCC_VENDOR}")), 1.0).unwrap_or_default()
}

fn keep(save: &mut Value, s: &SaveData) {
    if !save["modData"].is_object() {
        save["modData"] = serde_json::json!({});
    }
    save["modData"][HCC_VENDOR] = serde_json::to_value(s).unwrap_or(Value::Null);
}

fn text(k: &str) -> String {
    hcc_text(k).unwrap_or("Not here.").to_string()
}

/// horseCart.js `transportOut` for a player on foot.
fn out(s: &SaveData, has_horse: bool, has_cart: bool) -> bool {
    s.mode == wagon_mode::DEPLOYED
        || s.mode == wagon_mode::FOLLOWING_PLAYER
        || s.horse_mode == horse_mode::LOOSE_STATIONARY
        || s.horse_mode == horse_mode::FOLLOWING_PLAYER
        || (has_cart && s.mode == wagon_mode::WITH_PLAYER && !s.wagon_stabled)
        || (has_horse && s.horse_mode == horse_mode::WITH_PLAYER && !s.horse_stabled)
}

/// The Stable's act `verb` on `save`: whether it changed, and the word said.
pub fn stable_act(verb: &str, args: &[String], save: &mut Value, at: StableIn) -> (bool, String) {
    if matches!(verb, "HorseCare" | "WagonCare") {
        return care(verb, args, save, at);
    }
    if !at.hcc {
        return (false, super::inbound_acct::stable_said(verb));
    }
    let pack = items(save);
    let (has_horse, has_cart) =
        (dfo_sysa::inventory_session::has_horse(&pack), dfo_sysa::inventory_session::has_cart(&pack));
    let mut s = record(save);
    // the persistence's normalization a record from before the switch gets (resolvePersistenceEnabledState)
    if save.pointer(&format!("/modData/{HCC_VENDOR}")).is_none() {
        let r = resolve_persistence_enabled_state("Foot", has_cart, has_horse);
        (s.mode, s.horse_mode) = (r.wagon_mode, r.horse_mode);
    }
    match verb {
        // summonTransport: refused indoors, with nothing owned, or with the pair already beside the player
        "Summon" => {
            if at.inside {
                return (false, text("summonOutdoorsOnly"));
            }
            if !has_horse && !has_cart {
                return (false, text("doNotOwnHorseOrWagon"));
            }
            if out(&s, has_horse, has_cart) {
                return (false, text("alreadyWithYou"));
            }
            let r = resolve_persistence_enabled_state("Foot", has_cart, has_horse);
            (s.mode, s.horse_mode) = (r.wagon_mode, r.horse_mode);
            (s.wagon_stabled, s.horse_stabled) = (false, false);
            keep(save, &s);
            let k = match (has_horse, has_cart) {
                (true, true) => "summonedBoth",
                (false, true) => "summonedWagon",
                _ => "summonedHorse",
            };
            (true, text(k))
        }
        // sendTransportAway: the pair stabled, as the persistence's own WithPlayer record
        "SendAway" => {
            if at.inside {
                return (false, text("sendAwayOutdoorsOnly"));
            }
            if !has_horse && !has_cart {
                return (false, text("doNotOwnHorseOrWagon"));
            }
            if !out(&s, has_horse, has_cart) {
                return (false, text("alreadyAway"));
            }
            let r = resolve_persistence_enabled_state("Foot", has_cart, has_horse);
            (s.mode, s.horse_mode) = (r.wagon_mode, r.horse_mode);
            (s.wagon_stabled, s.horse_stabled) = (has_cart, has_horse);
            keep(save, &s);
            let k = match (has_horse, has_cart) {
                (true, true) => "sentBoth",
                (false, true) => "sentWagon",
                _ => "sentHorse",
            };
            (true, text(k))
        }
        // renameHorse: resolveHorseNameInput (an empty name keeps the old)
        "SaveName" => {
            if !has_horse {
                return (false, "Not here.".into());
            }
            let input = Value::String(args.first().map(|a| a.trim().to_string()).unwrap_or_default());
            s.horse_name = resolve_horse_name_input(&Value::String(s.horse_name.clone()), &input);
            keep(save, &s);
            (true, format!("Your horse is now called {}.", s.horse_name))
        }
        _ => (false, "Not here.".into()),
    }
}

/// The care lines' verbs, by line (CLIENT-DECIDES: the horse's Feed then Treat, the wagon's Kit).
pub const HORSE_CARE_VERBS: [&str; 2] = ["feed", "treat"];
pub const WAGON_CARE_VERBS: [&str; 1] = ["kit"];

/// upkeepRuntime.js `act` on the pack: the line's verb on the first horse (arg 0).
fn care(verb: &str, args: &[String], save: &mut Value, at: StableIn) -> (bool, String) {
    let line: usize = args.first().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
    let list: &[&str] = if verb == "HorseCare" { &HORSE_CARE_VERBS } else { &WAGON_CARE_VERBS };
    let Some(v) = list.get(line) else { return (false, "Not here.".into()) };
    let s = record(save);
    let mut pack: Vec<Value> = save.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let (mut stores, mut bags, mut said) = (Vec::new(), Vec::new(), dfo_trades::upkeep::runtime::Out::default());
    let mut rand = || 0.5;
    let where_ = if s.horse_stabled { "stabled" } else { "with" };
    let mut d = dfo_trades::upkeep::runtime::Doors {
        items: &mut pack,
        now: at.now,
        horse_care: at.care,
        wagon_upkeep: at.wagon,
        where_,
        stores: &mut stores,
        dragon_keep: None,
        bags: &mut bags,
        dragon_aloft: false,
        rand: &mut rand,
        out: &mut said,
    };
    let opts = dfo_trades::upkeep::runtime::ActOpts { stabled: s.horse_stabled, ..Default::default() };
    let r = dfo_trades::upkeep::runtime::Upkeep::new().act(&mut d, v, 0.0, &opts);
    if r.ok {
        save["items"] = Value::Array(pack);
    }
    (r.ok, r.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn horse_save() -> Value {
        let t = dfo_sysa::inventory_session::TRANSPORT_HORSE_TEMPLATE;
        json!({ "items": [{ "group": "Transportation", "templateIndex": t }] })
    }

    #[test]
    fn the_horse_is_sent_away_summoned_and_renamed_on_the_save() {
        let mut save = horse_save();
        let on = StableIn { hcc: true, ..Default::default() };
        let (ok, _) = stable_act("SendAway", &[], &mut save, on);
        assert!(ok, "a horse with the player, not stabled, is out");
        assert_eq!(save.pointer("/modData/horse-cart-and-cargo/HorseStabled"), Some(&json!(true)));
        assert_eq!(stable_act("SendAway", &[], &mut save, on).1, text("alreadyAway"));
        assert_eq!(stable_act("Summon", &[], &mut save, on), (true, text("summonedHorse")));
        assert!(stable_act("SaveName", &["Shadowmere".into()], &mut save, on).0);
        assert_eq!(save.pointer("/modData/horse-cart-and-cargo/HorseName"), Some(&json!("Shadowmere")));
        let inside = StableIn { inside: true, ..on };
        assert_eq!(stable_act("Summon", &[], &mut save, inside).1, text("summonOutdoorsOnly"));
        assert!(!stable_act("Summon", &[], &mut save, StableIn::default()).0, "the switch off");
    }
}
