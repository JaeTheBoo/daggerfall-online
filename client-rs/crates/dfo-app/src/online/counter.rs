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

use crate::hosts::interior::people::Met;

/// A Words reader with no runtime strings: each label reads its English.
struct English;
impl dfo_society::guild_words::Words for English {}

/// The person last pressed, whose popup's presses this answers.
#[derive(Default)]
pub struct Counter {
    met: Option<Met>,
    /// pkg-dungeon: the building services used since the last take (gsPlaceUses.js placeUsed), for the vitals host.
    pub places_used: Vec<f64>,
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
                // pkg-dungeon: guildServiceFlow.js onPushEffects on entering the service window: a member's free heal
                // or recharge restores the pools and says the place used to the vitals host
                self.places_used.extend(push_effects(world, m.npc_faction).into_iter().map(|c| c as f64));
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

    /// The tick's presses this answers taken out; the rest for the world.
    pub fn answer(&mut self, world: &mut NetWorld, intents: &[Intent]) -> Vec<Intent> {
        intents.iter().filter(|i| !self.take(world, i)).cloned().collect()
    }

    fn take(&mut self, world: &mut NetWorld, i: &Intent) -> bool {
        let Some(m) = &self.met else { return false };
        let banking = m.route == NpcRoute::Merchant { service: "banking" };
        let greeting = m.greeting.clone();
        let Some(p) = world.player_mut() else { return false };
        let trade = |mode| Some(Trade { mode, ..Trade::default() });
        match i {
            Intent::Shop(ShopAsk::Exit) if p.shop.is_some() => p.shop = None,
            Intent::Shop(ShopAsk::Talk) if p.shop.is_some() => {
                p.shop = None;
                p.talk = Some(Talk { lines: greeting, options: Vec::new() });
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

/// pkg-dungeon: `onPushEffects` over the page's pools for the guild of `faction`: the places it used.
// shortcut: the client holds no realm memberships, so the review and the members' free services find no membership
// and use nothing; pass the realm's memberships, reputation and the character's date once they reach the client.
fn push_effects(world: &mut NetWorld, faction: i64) -> Vec<i64> {
    use dfo_society::guild_service_flow::{on_push_effects, Vitals};
    use dfo_society::guild_services::{free_healing, free_magicka_recharge};
    let Some(guild) = dfo_society::guilds::guild_of_faction(faction, false, None) else { return Vec::new() };
    let mut memberships = dfo_society::guilds::Memberships::new();
    let m = memberships.get(&guild.faction_id);
    let (heal, recharge) = (free_healing(&guild, m), free_magicka_recharge(&guild, m, false));
    let hud = dfo_intent::WorldSource::view(world).hud;
    let mut v = Vitals {
        health: f64::from(hud.health.0),
        max_health: f64::from(hud.health.1),
        magicka: f64::from(hud.magicka.0),
        max_magicka: f64::from(hud.magicka.1),
    };
    let date = dfo_society::guild_rank::GameDate { year: 0.0, month: 0.0, day: 0.0 };
    let store = dfo_sheet::faction::FactionRep::default();
    let mut ctx = dfo_society::guilds::ReviewCtx::default();
    let skill = |_: i64| 0.0;
    let out =
        on_push_effects(&mut v, &[], None, &skill, &guild, &mut memberships, &store, date, heal, recharge, &mut ctx);
    out.places_used
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Item, Player, WorldSource};

    fn met(route: NpcRoute) -> Met {
        Met { route, greeting: vec!["Well met.".into()], npc_faction: 0, building_type: 0 }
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
}
