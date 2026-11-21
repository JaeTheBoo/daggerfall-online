//! pkg-panels-shops: a shop counter's Portal Stone row online (scenes/portalCounter.js createPortalCounter): the
//! count, the offer, and on Yes the realm's `portalBuy` act (systems/portalAsk.js buyPortalsAsked). The home spends
//! the shards and lands the stones; the save follows its answer, so nothing is minted here.

use super::{realm_act, Counter, Flow};
use dfo_intent::{Intent, ShopAsk, WorldSource};
use dfo_net::intent::NetWorld;
use dfo_scenerules::scenes::top::portal_counter::{counter_ask, counter_count, CounterAsk};
use serde_json::{json, Value};

/// The save's pack as the law reads it.
fn pack(save: &Value) -> Vec<dfo_items::Item> {
    save["items"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(dfo_items::Item::from_value).collect())
}

/// The stack the stones land on (itemRules findExistingStack): the pack's Portal Stones, when held.
fn onto(save: &Value) -> Option<f64> {
    let stone = dfo_events::gate::spoils::PORTAL_STONE_TEMPLATE;
    save["items"]
        .as_array()?
        .iter()
        .find(|v| v["templateIndex"].as_f64() == Some(stone))
        .map(|v| v["stackCount"].as_f64().unwrap_or(1.0))
}

impl Counter {
    /// The row's press and its prompt's answers; None when `i` is not the portal flow's.
    pub(super) fn portal_step(
        &mut self,
        world: &mut NetWorld,
        i: &Intent,
        save: Option<&Value>,
    ) -> Option<Vec<Intent>> {
        match i {
            Intent::Shop(ShopAsk::Portal) if world.player().is_some_and(|p| p.shop.is_some()) => {
                let save = save?;
                let items = pack(save);
                if let Some(p) = world.player_mut() {
                    p.shop = None;
                }
                match counter_ask(&items, onto(save)) {
                    CounterAsk::Refused(t) => self.flow_ask(world, vec![t], Flow::Said, Vec::new(), None),
                    CounterAsk::Offer { n, text } => {
                        self.flow_ask(world, vec![text], Flow::PortalOffer { n }, Vec::new(), None)
                    }
                    CounterAsk::Count(f) => {
                        let max = onto_max(&items, onto(save));
                        self.flow_ask(
                            world,
                            Vec::new(),
                            Flow::PortalCount { max },
                            Vec::new(),
                            Some((f.label, f.initial.into())),
                        )
                    }
                }
                Some(Vec::new())
            }
            _ => None,
        }
    }

    /// The portal flow's answers (portalCounter.js count's onInput, offer's onYes).
    pub(super) fn portal_answer(
        &mut self,
        world: &mut NetWorld,
        flow: &Flow,
        text: Option<&str>,
        yes: bool,
        save: &Value,
    ) -> Option<Vec<Intent>> {
        match flow {
            Flow::PortalCount { max } => {
                // an answer the parse refuses ends the chain with nothing taken
                let next = text.and_then(|t| counter_count(&pack(save), t, *max));
                match next {
                    Some((n, offer)) => self.flow_ask(world, vec![offer], Flow::PortalOffer { n }, Vec::new(), None),
                    None => close(world),
                }
                Some(Vec::new())
            }
            Flow::PortalOffer { n } => {
                close(world);
                // shortcut: the home's answer line (bought or refused) is not said; upgrade when realm answers reach the counter
                Some(if yes { vec![realm_act("portalBuy", json!({ "n": *n as i64 }))] } else { Vec::new() })
            }
            _ => None,
        }
    }
}

fn close(world: &mut NetWorld) {
    if let Some(p) = world.player_mut() {
        p.prompt = None;
    }
}

fn onto_max(items: &[dfo_items::Item], onto: Option<f64>) -> f64 {
    use dfo_sysb::nr::portal_stone::{portal_stone_max, shards_held};
    portal_stone_max(shards_held(items), onto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::interior::people::Met;
    use dfo_intent::{Player, Prompt};

    fn shop_world() -> (NetWorld, Counter) {
        let mut w = NetWorld::new();
        w.set_player(Some(Player::default()));
        let mut c = Counter::default();
        let route = dfo_society::guild_service_flow::NpcRoute::Merchant { service: "sell" };
        c.met(
            &mut w,
            Met {
                route,
                greeting: vec![],
                npc_faction: 0,
                building_type: 0,
                quality: 0.0,
                region: -1.0,
                climate: 232.0,
                resident: None,
                topics: Vec::new(),
            },
        );
        (w, c)
    }

    fn prompt(w: &NetWorld) -> Prompt {
        w.player().unwrap().prompt.clone().expect("a prompt")
    }

    #[test]
    fn the_portal_row_counts_offers_and_asks_the_realms_portal_buy() {
        let (mut w, mut c) = shop_world();
        let mut save = json!({"items": [{"id": 1, "templateIndex": 571, "stackCount": 12}]});
        c.answer_on(&mut w, &[Intent::Shop(ShopAsk::Portal)], Some(&mut save));
        let p = prompt(&w);
        assert!(p.field.as_ref().is_some_and(|f| f.0.contains("max 2") && f.1 == "1"));
        let id = p.id.to_string();
        let ui = |v: &str, a: &str| {
            Intent::Ui(dfo_intent::UiAsk { screen: "prompt".into(), verb: v.into(), args: vec![id.clone(), a.into()] })
        };
        c.answer_on(&mut w, &[ui("text", "2")], Some(&mut save));
        let p = prompt(&w);
        assert!(p.yes_no);
        let sent = c.answer_on(&mut w, &[Intent::Answer { id: p.id, yes: true }], Some(&mut save));
        assert!(matches!(sent.as_slice(), [Intent::Ui(u)] if u.verb == "portalBuy" && u.args[0] == r#"{"n":2}"#));
        assert!(w.player().unwrap().prompt.is_none());
    }

    #[test]
    fn a_short_purse_is_refused_at_once() {
        let (mut w, mut c) = shop_world();
        let mut save = json!({"items": []});
        let sent = c.answer_on(&mut w, &[Intent::Shop(ShopAsk::Portal)], Some(&mut save));
        assert!(sent.is_empty());
        assert!(!prompt(&w).rows.is_empty());
    }
}
