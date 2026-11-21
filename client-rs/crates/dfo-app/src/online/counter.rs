//! The windows a press on a room's person opens online, and their presses that stay on the client's side
//! (src/scenes/worldModes.js openStaticNpc's arms): a merchant's popup (GNRC01I0, its service Sell or Banking), a
//! smith's (REPR01I0), a guild hall's (GILD00I0), the coven's door, and talk. The popup's Talk opens the talk, its
//! Sell and Repair the trade window over the pack, a teller's Banking the bank's door.
//!
//! Every outcome is the server's: a trade's Confirm, a hall's service and a talk's topics are left in the tick's
//! intents for the world, which names them when it has no route.

use dfo_intent::{Intent, Shop, ShopAsk, ShopKind, Talk, Trade, TradeAsk, TradeKind};
use dfo_net::intent::NetWorld;
use dfo_society::guild_service_flow::NpcRoute;
use serde_json::Value;

use crate::hosts::interior::people::Met;

/// A Words reader with no runtime strings: each label reads its English.
struct English;
impl dfo_society::guild_words::Words for English {}

/// The person last pressed, whose popup's presses this answers.
#[derive(Default)]
pub struct Counter {
    met: Option<Met>,
    /// The hall whose spell maker just opened, for the driver to read its chapter's band.
    pub maker_hall: Option<dfo_society::guilds::GuildDef>,
}

impl Counter {
    /// A press on a person: their route's window, over whatever the last person opened.
    pub fn met(&mut self, world: &mut NetWorld, m: Met) {
        self.leave(world);
        let shop = |kind| Some(Shop { kind, portal: None, wardrobe: None });
        // shortcut: a shop's Portal Stone and Wardrobe rows (src/scenes/shopRows.js) and a member's hall art wait on
        // the realm's rows; pass them through once the client holds them.
        let (popup, talk) = match &m.route {
            NpcRoute::Merchant { service: "repair" } => (shop(ShopKind::Repair), false),
            NpcRoute::Merchant { service: "sell" } => (shop(ShopKind::Merchant { service: "Sell".into() }), false),
            NpcRoute::Merchant { service: "banking" } => {
                (shop(ShopKind::Merchant { service: "Banking".into() }), false)
            }
            NpcRoute::GuildService { .. } => {
                let kind = dfo_society::guild_services::npc_service_kind(m.npc_faction).unwrap_or("Training");
                let service = dfo_society::guild_service_flow::service_label(kind, &English);
                let hall = ShopKind::Hall {
                    member: false,
                    service,
                    key: None,
                    reforge: false,
                    lift: false,
                    heal_curse: false,
                };
                (shop(hall), false)
            }
            NpcRoute::WitchesCoven => {
                world.set_door(Some(crate::panels::PanelId::Coven.name().into()));
                (None, false)
            }
            // worldModes.js openStaticNpc `route.service === 'tavern' && openTavern(pn)`: the tavern's window at its
            // door (screens/mounted/doors.rs, src/ui/tavernWindow.js); its rooms and meals are the server's.
            NpcRoute::Merchant { service: "tavern" } => {
                world.set_door(Some(crate::screens::mounted::doors::TAVERN_DOOR.into()));
                (None, false)
            }
            NpcRoute::Merchant { .. } | NpcRoute::Talk { .. } => (None, true),
        };
        if let Some(p) = world.player_mut() {
            p.shop = popup;
            p.talk = talk.then(|| Talk { lines: m.greeting.clone(), options: Vec::new() });
        }
        self.met = Some(m);
    }

    /// The player left the room: every window a person opened closes.
    pub fn leave(&mut self, world: &mut NetWorld) {
        if self.met.take().is_none() {
            return;
        }
        if let Some(p) = world.player_mut() {
            p.items.append(&mut p.trade.take().map(|t| t.remote).unwrap_or_default());
            (p.shop, p.talk) = (None, None);
        }
        world.set_door(None);
    }

    /// The door a hall's service opens on this client (SERVICE_DESTINATION's windows the client draws), or None for a
    /// service the server answers.
    fn hall_door(service: &str) -> Option<&'static str> {
        match dfo_society::guild_service_flow::service_destination(service)? {
            "guildServiceDaedraSummoning" => Some(crate::screens::mounted::DAEDRA_DOOR),
            "guildServiceSpellMaker" => Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR),
            _ => None,
        }
    }

    /// The tick's presses this answers taken out; the rest for the world.
    #[cfg(test)]
    pub fn answer(&mut self, world: &mut NetWorld, intents: &[Intent]) -> Vec<Intent> {
        self.answer_on(world, intents, None)
    }

    /// As [`Counter::answer`], with the character's save: a sale prices its basket and, confirmed, takes the pieces
    /// and pays on the save (worldModes.js commitTrade's Sell arm; the realm's checkpoint carries it, no act of its own).
    pub fn answer_on(&mut self, world: &mut NetWorld, intents: &[Intent], mut save: Option<&mut Value>) -> Vec<Intent> {
        let mut rest = Vec::new();
        for i in intents {
            if !self.take(world, i) && !sell(world, i, save.as_deref_mut()) && !repair(world, i, save.as_deref_mut()) {
                rest.push(i.clone());
            }
        }
        let skills = world_skills(world);
        // the counter's quality is the building record's (shopStock.js `{ quality }`); a room that names none, the average
        let quality = self.met.as_ref().map(|m| m.quality).filter(|q| *q > 0.0).unwrap_or(SHOP_QUALITY);
        if let Some(t) = world.player_mut().and_then(|p| p.trade.as_mut()) {
            if let (Some(save), Some(mode)) = (save.as_deref(), cost_mode(t.mode)) {
                t.cost = trade_price(save, &t.remote, skills, mode, quality);
            }
        }
        rest
    }

    fn take(&mut self, world: &mut NetWorld, i: &Intent) -> bool {
        let Some(m) = &self.met else { return false };
        let banking = m.route == NpcRoute::Merchant { service: "banking" };
        let service = dfo_society::guild_services::npc_service_kind(m.npc_faction).unwrap_or("");
        let greeting = m.greeting.clone();
        let Some(p) = world.player_mut() else { return false };
        let trade = |mode| Some(Trade { mode, ..Trade::default() });
        match i {
            Intent::Shop(ShopAsk::Exit) if p.shop.is_some() => p.shop = None,
            Intent::Shop(ShopAsk::Talk) if p.shop.is_some() => {
                p.shop = None;
                p.talk = Some(Talk { lines: greeting, options: Vec::new() });
            }
            // worldModes.js openGuildService's destinations: the hall's Summon is the daedra's window
            // (guildServiceDaedraSummoning), its Make Spells the spell maker (guildServiceSpellMaker)
            Intent::Shop(ShopAsk::Service)
                if matches!(p.shop.as_ref().map(|s| &s.kind), Some(ShopKind::Hall { .. }))
                    && Self::hall_door(service).is_some() =>
            {
                p.shop = None;
                let door = Self::hall_door(service);
                // the maker's price rides the hall's chapter (worldModes.js makerFactor), read for the hall's guild
                if door == Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR) {
                    if let NpcRoute::GuildService { guild_group, building_faction_id } = m.route {
                        self.maker_hall =
                            dfo_society::guilds::create_guild_for_group(guild_group, building_faction_id, None);
                    }
                }
                world.set_door(door.map(str::to_string));
            }
            Intent::Shop(ShopAsk::Service) if banking => {
                p.shop = None;
                world.set_door(Some(crate::panels::PanelId::Bank.name().into()));
            }
            Intent::Shop(ShopAsk::Service | ShopAsk::Sell)
                if matches!(p.shop.as_ref().map(|s| &s.kind), Some(ShopKind::Merchant { .. } | ShopKind::Repair)) =>
            {
                (p.shop, p.trade) = (None, trade(TradeKind::Sell));
            }
            Intent::Shop(ShopAsk::Repair) if p.shop.as_ref().is_some_and(|s| s.kind == ShopKind::Repair) => {
                (p.shop, p.trade) = (None, trade(TradeKind::Repair));
            }
            Intent::Goodbye if p.talk.is_some() => p.talk = None,
            // tavernWindow.js: Exit closes the tavern's window; Talk closes it and talks (DaggerfallTavernWindow
            // TalkButton_OnMouseClick). Room and Food are the realm's.
            Intent::Ui(u) if u.screen == "tavern" && u.verb == "exit" => world.set_door(None),
            Intent::Ui(u) if u.screen == "tavern" && u.verb == "talk" => {
                p.talk = Some(Talk { lines: greeting, options: Vec::new() });
                world.set_door(None);
            }
            // the basket is staged on the client's side; its price and the deal are the server's
            Intent::Trade(TradeAsk::Pick { item, remote }) if p.trade.is_some() => {
                let t = p.trade.as_mut().unwrap();
                let (from, to) = if *remote { (&mut t.remote, &mut p.items) } else { (&mut p.items, &mut t.remote) };
                if let Some(at) = from.iter().position(|x| x.id == *item) {
                    to.push(from.remove(at));
                }
            }
            Intent::Trade(TradeAsk::Clear) if p.trade.is_some() => {
                p.items.append(&mut p.trade.as_mut().unwrap().remote);
            }
            Intent::Trade(TradeAsk::Close) if p.trade.is_some() => {
                p.items.append(&mut p.trade.take().unwrap().remote);
            }
            _ => return false,
        }
        true
    }
}

/// The haggle's two skills from the sheet: Mercantile and Personality (`calculateTradePrice`'s skills).
fn world_skills(world: &mut NetWorld) -> dfo_economy::trade_modes::Skills {
    let Some(p) = world.player_mut() else { return Default::default() };
    let mercantile = p.skills.iter().find(|s| s.name == "Mercantile").map_or(0.0, |s| s.value as f64);
    dfo_economy::trade_modes::Skills { mercantile, personality: p.stats[5].0 as f64 }
}

/// The counter's quality where the room names none (shopStock.js's average shop).
const SHOP_QUALITY: f64 = 10.0;

/// The cost law's mode for a trade this counter prices here, None for one it does not.
fn cost_mode(k: TradeKind) -> Option<&'static str> {
    match k {
        TradeKind::Sell => Some("Sell"),
        TradeKind::Repair => Some("Repair"),
        _ => None,
    }
}

/// The basket's price (shopStock.js tradeCost, then calculateTradePrice, online): a sale's offer or a repair's bill.
fn trade_price(
    save: &Value,
    staged: &[dfo_intent::Item],
    skills: dfo_economy::trade_modes::Skills,
    mode: &str,
    quality: f64,
) -> i64 {
    use dfo_economy::trade_modes::{calculate_trade_price, CostOptions, Counter as Shop};
    let items: Vec<dfo_items::Item> =
        save_items(save, staged).into_iter().filter_map(|(_, v)| dfo_items::Item::from_value(v)).collect();
    if items.is_empty() {
        return 0;
    }
    let shop = Shop { rules: crate::itemart::rules(), online: true, condition_prices: false, wagon_wear_prices: false };
    let o = CostOptions {
        quality,
        price_adjustment: None,
        holiday: 0.0,
        guild: None,
        reduced_repair_cost: None,
        reduced_identify_cost: None,
        using_identify_spell: false,
        is_being_repaired: None,
    };
    let cost = shop.trade_cost(mode, &items, &o).cost;
    calculate_trade_price(cost, quality, skills, mode == "Sell", true) as i64
}

/// The save's records of the staged pieces, with their places in `items`.
fn save_items<'a>(save: &'a Value, staged: &[dfo_intent::Item]) -> Vec<(usize, &'a Value)> {
    let all = save["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let id_of = |i: usize, v: &Value| v.get("id").and_then(Value::as_f64).map_or(i as u64, |n| n as u64);
    all.iter().enumerate().filter(|(i, v)| staged.iter().any(|s| s.id == id_of(*i, v))).collect()
}

/// A sale confirmed: the staged pieces leave the save and the price joins its purse. Whether `i` was that.
fn sell(world: &mut NetWorld, i: &Intent, save: Option<&mut Value>) -> bool {
    let Intent::Trade(TradeAsk::Confirm) = i else { return false };
    let Some(save) = save else { return false };
    let Some(p) = world.player_mut() else { return false };
    let Some(t) = p.trade.as_mut().filter(|t| t.mode == TradeKind::Sell && !t.remote.is_empty()) else { return false };
    let gone: Vec<usize> = save_items(save, &t.remote).into_iter().map(|(n, _)| n).collect();
    let price = t.cost.max(0);
    if let Some(items) = save["items"].as_array_mut() {
        for n in gone.into_iter().rev() {
            items.remove(n);
        }
    }
    let gold = save["goldPieces"].as_f64().unwrap_or(0.0) + price as f64;
    save["goldPieces"] = serde_json::json!(gold);
    (t.remote, t.cost) = (Vec::new(), 0);
    p.gold = gold as i64;
    true
}

/// A repair confirmed (commitTrade's Repair arm, InstantRepairs): the bill paid off the save's purse, each staged piece
/// whole again, and handed back. Refused when the purse is short (TEXT.RSC 454). Whether `i` was that.
fn repair(world: &mut NetWorld, i: &Intent, save: Option<&mut Value>) -> bool {
    let Intent::Trade(TradeAsk::Confirm) = i else { return false };
    let Some(save) = save else { return false };
    let Some(p) = world.player_mut() else { return false };
    let Some(t) = p.trade.as_mut().filter(|t| t.mode == TradeKind::Repair && !t.remote.is_empty()) else {
        return false;
    };
    let gold = save["goldPieces"].as_f64().unwrap_or(0.0);
    if (t.cost as f64) > gold {
        t.offer = vec!["You do not have enough gold.".into()];
        return true;
    }
    let mended: Vec<usize> = save_items(save, &t.remote).into_iter().map(|(n, _)| n).collect();
    if let Some(items) = save["items"].as_array_mut() {
        for n in mended {
            if let Some(max) = items[n]["maxCondition"].as_f64() {
                items[n]["currentCondition"] = serde_json::json!(max);
            }
        }
    }
    save["goldPieces"] = serde_json::json!(gold - t.cost as f64);
    let mut back = std::mem::take(&mut t.remote);
    for it in &mut back {
        if let Some((_, max)) = it.condition {
            it.condition = Some((max, max));
        }
    }
    t.cost = 0;
    p.items.append(&mut back);
    p.gold = save["goldPieces"].as_f64().unwrap_or(0.0) as i64;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Item, Player, WorldSource};

    fn met(route: NpcRoute) -> Met {
        Met { route, greeting: vec!["Well met.".into()], npc_faction: 0, building_type: 0, quality: 0.0 }
    }

    fn world() -> NetWorld {
        let mut w = NetWorld::new();
        w.set_player(Some(Player { items: vec![Item { id: 7, ..Item::default() }], ..Player::default() }));
        w
    }

    #[test]
    fn a_tavern_keeper_opens_the_tavern_door_and_its_talk() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "tavern" }));
        assert_eq!(w.player().unwrap().door.as_deref(), Some("tavern"));
        let talk = Intent::Ui(dfo_intent::UiAsk { screen: "tavern".into(), verb: "talk".into(), args: vec![] });
        assert!(c.answer(&mut w, &[talk]).is_empty());
        assert!(w.player().unwrap().door.is_none() && w.player().unwrap().talk.is_some());
        let room = Intent::Ui(dfo_intent::UiAsk { screen: "tavern".into(), verb: "room".into(), args: vec![] });
        assert_eq!(c.answer(&mut w, &[room]).len(), 1, "the room is the server's");
    }

    #[test]
    fn a_shopkeepers_popup_opens_talk_and_the_sell_window_and_closes() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        let p = |w: &NetWorld| w.player().cloned().unwrap();
        assert_eq!(p(&w).shop.unwrap().kind, ShopKind::Merchant { service: "Sell".into() });
        assert!(c.answer(&mut w, &[Intent::Shop(ShopAsk::Talk)]).is_empty());
        assert_eq!(p(&w).talk.unwrap().lines, ["Well met."]);
        assert!(p(&w).shop.is_none());
        assert!(c.answer(&mut w, &[Intent::Goodbye]).is_empty());
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Service), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })]);
        let t = p(&w).trade.unwrap();
        assert_eq!((t.mode, t.remote.len(), p(&w).items.len()), (TradeKind::Sell, 1, 0));
        // the deal is the server's: Confirm stays in the intents
        assert_eq!(c.answer(&mut w, &[Intent::Trade(TradeAsk::Confirm)]).len(), 1);
        c.answer(&mut w, &[Intent::Trade(TradeAsk::Close)]);
        assert!(p(&w).trade.is_none() && p(&w).items.len() == 1);
    }

    #[test]
    fn a_teller_opens_the_bank_a_smith_repairs_a_hall_offers_its_service_and_leaving_closes_all() {
        let mut w = world();
        let mut c = Counter::default();
        c.met(&mut w, met(NpcRoute::Merchant { service: "banking" }));
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Service)]);
        assert_eq!(w.player().unwrap().door.as_deref(), Some("bank"));
        c.met(&mut w, met(NpcRoute::Merchant { service: "repair" }));
        assert_eq!(w.player().unwrap().door, None);
        c.answer(&mut w, &[Intent::Shop(ShopAsk::Repair)]);
        assert_eq!(w.player().unwrap().trade.as_ref().unwrap().mode, TradeKind::Repair);
        c.met(&mut w, met(NpcRoute::GuildService { guild_group: 10, building_faction_id: 0 }));
        assert!(matches!(w.player().unwrap().shop.as_ref().unwrap().kind, ShopKind::Hall { .. }));
        // the hall's service is the server's
        assert_eq!(c.answer(&mut w, &[Intent::Shop(ShopAsk::Service)]).len(), 1);
        c.leave(&mut w);
        let p = w.player().unwrap();
        assert!(p.shop.is_none() && p.trade.is_none() && p.talk.is_none() && p.door.is_none());
    }

    #[test]
    fn a_halls_summon_and_make_spells_open_their_windows() {
        assert_eq!(Counter::hall_door("DaedraSummoning"), Some(crate::screens::mounted::DAEDRA_DOOR));
        assert_eq!(Counter::hall_door("MakeSpells"), Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR));
        assert_eq!(Counter::hall_door("Training"), None, "the server's");
    }

    #[test]
    fn a_sale_confirmed_pays_on_the_save_and_takes_the_piece() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 100, "items": [
            {"id": 7, "itemGroup": "Weapons", "templateIndex": 113, "value": 200, "currentCondition": 100, "maxCondition": 100},
            {"id": 8, "itemGroup": "Weapons", "templateIndex": 113}
        ]});
        c.met(&mut w, met(NpcRoute::Merchant { service: "sell" }));
        c.answer_on(
            &mut w,
            &[Intent::Shop(ShopAsk::Service), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })],
            Some(&mut save),
        );
        let cost = w.player().unwrap().trade.as_ref().unwrap().cost;
        assert!(cost > 0, "the basket is priced");
        assert!(c.answer_on(&mut w, &[Intent::Trade(TradeAsk::Confirm)], Some(&mut save)).is_empty());
        assert_eq!(save["goldPieces"].as_f64(), Some(100.0 + cost as f64));
        assert_eq!(save["items"].as_array().unwrap().len(), 1);
        assert_eq!(w.player().unwrap().gold, 100 + cost);
    }

    #[test]
    fn a_repair_confirmed_mends_the_piece_and_bills_the_save() {
        let mut w = world();
        let mut c = Counter::default();
        let mut save = serde_json::json!({"goldPieces": 5000, "items": [
            {"id": 7, "itemGroup": "Weapons", "templateIndex": 113, "value": 200, "currentCondition": 10, "maxCondition": 100}
        ]});
        c.met(&mut w, met(NpcRoute::Merchant { service: "repair" }));
        c.answer_on(
            &mut w,
            &[Intent::Shop(ShopAsk::Repair), Intent::Trade(TradeAsk::Pick { item: 7, remote: false })],
            Some(&mut save),
        );
        let cost = w.player().unwrap().trade.as_ref().unwrap().cost;
        assert!(cost > 0, "the bill is priced");
        assert!(c.answer_on(&mut w, &[Intent::Trade(TradeAsk::Confirm)], Some(&mut save)).is_empty());
        assert_eq!(save["items"][0]["currentCondition"].as_f64(), Some(100.0));
        assert_eq!(save["goldPieces"].as_f64(), Some(5000.0 - cost as f64));
        assert_eq!(w.player().unwrap().items.len(), 1, "the piece is handed back");
    }
}
