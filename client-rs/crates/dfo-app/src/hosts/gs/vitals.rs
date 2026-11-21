//! src/scenes/gsVitalsHost.js on the page: the vitals host itself is dfo-net's (`gs_hosts::vitals`), routed by the
//! combat list's `GsHostsHere`, and pumped with the others ([`super::pump`]). Here: the server's cut of the count read
//! from what the hosts told the game.

use dfo_intent::Intent;
use dfo_net::gs_hosts::vitals::VitalsEvent;
use dfo_net::gs_hosts::HostEvent;
use serde_json::Value;

/// The server cut the count this frame (`vit`): the pools it wrote are the shown ones.
pub fn cut(told: &[HostEvent]) -> bool {
    told.iter().any(|e| matches!(e, HostEvent::Vitals(VitalsEvent::Cut)))
}

/// src/net/gsItemUses.js `itemUsed`: the templates of the frame's item uses the game server hears of, the pieces found
/// in the save entity `save` by the id the inventory names them by (online/sheet.rs: its `id`, else its place).
// shortcut: told as the use is asked (the client sends intents only), not when the server's use lands; a use the
// server refuses is still named, and the server's own rule then credits nothing.
pub fn items_used(save: &Value, intents: &[Intent]) -> Vec<f64> {
    let items: Vec<dfo_items::Item> =
        save["items"].as_array().into_iter().flatten().filter_map(dfo_items::Item::from_value).collect();
    let by_id = |id: u64| items.iter().enumerate().find(|(i, it)| it.num("id").map_or(*i as u64, |n| n as u64) == id);
    intents
        .iter()
        .filter_map(|i| match i {
            Intent::UseItem { item } => by_id(*item).map(|(_, it)| it),
            _ => None,
        })
        .filter(|it| dfo_items::inventory::use_told_to_game_server(it))
        .filter_map(|it| it.template_index())
        .collect()
}

/// src/combat/pvpPotions.js's drink as its listener hears it (`toldEvery(potionKindsOf(item), potionRecipeKey)`): each
/// potion the frame's uses drink, by the kinds its recipe's bundle lands (dfo-rulesc potion_bundle) and its recipe.
// shortcut: told as the drink is asked; DFU's recipes only (the realm's override rows are not loaded here), and out
// of a fight every effect lands (`whole`), as the page has no PvP fight switch online yet.
pub fn potions_drunk(save: &Value, intents: &[Intent]) -> Vec<(Vec<&'static str>, f64)> {
    let items: Vec<&Value> = save["items"].as_array().into_iter().flatten().filter(|v| v.is_object()).collect();
    let by_id = |id: u64| {
        items
            .iter()
            .enumerate()
            .find(|(i, it)| it.get("id").and_then(Value::as_f64).map_or(*i as u64, |n| n as u64) == id)
    };
    let book = dfo_rulesc::systems::potions::Potions::default();
    intents
        .iter()
        .filter_map(|i| match i {
            Intent::UseItem { item } => by_id(*item).map(|(_, it)| *it),
            _ => None,
        })
        .filter_map(|it| it.get("potionRecipeKey").and_then(Value::as_f64).filter(|k| *k != 0.0))
        .map(|key| {
            let bundle = book.potion_bundle(key as i32);
            let effects = bundle.as_ref().and_then(|b| b.get("effects")).and_then(Value::as_array);
            let kinds = dfo_rulesf::combat::pvp_potions::potion_kinds_of(effects.map_or(&[][..], Vec::as_slice), true);
            (kinds, key)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_is_read() {
        assert!(cut(&[HostEvent::Vitals(VitalsEvent::Cut)]));
        assert!(!cut(&[HostEvent::Vitals(VitalsEvent::Died)]));
    }

    #[test]
    fn a_tonic_used_is_named_and_a_sword_is_not() {
        let save = serde_json::json!({ "items": [
            { "group": "Weapons", "templateIndex": 120 },
            { "group": "UselessItems2", "templateIndex": 1703, "id": 9 },
        ] });
        let used = items_used(&save, &[Intent::UseItem { item: 0 }, Intent::UseItem { item: 9 }, Intent::Rest]);
        assert_eq!(used, vec![1703.0]);
    }

    #[test]
    fn a_potion_is_heard_by_its_recipe() {
        let save =
            serde_json::json!({ "items": [{ "group": "UselessItems1", "templateIndex": 1, "potionRecipeKey": 7 }] });
        let d = potions_drunk(&save, &[Intent::UseItem { item: 0 }]);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].1, 7.0);
        assert!(potions_drunk(&serde_json::json!({ "items": [{}] }), &[Intent::UseItem { item: 0 }]).is_empty());
    }
}
