//! The new panes' rows from the wire (dfo-net's pane_feed): the classic bank's ledger, the guild's Ranks page, the
//! transport window, a house's own door and the world's ask box. The game layer holds the rows the relay and the
//! account service said (the entity, the guild's view, the home) and hands them here each time they change; the net
//! world's own staff box is its ask box.

use dfo_net::account_io::Account;
use dfo_net::intent::NetWorld;
use dfo_net::pane_feed::{bank_view, transport_owned, HomeDoorRow};
use dfo_net::relay::RelaySession;
use serde_json::Value;

use super::cards::HomeDoor;
use super::uicards::AskBox;
use super::Feed;

/// What the game layer knows that the panes read.
#[derive(Debug, Default)]
pub struct PaneRows<'a> {
    /// The player's entity (the purse, the wagon, the loan, the items).
    pub entity: Option<&'a Value>,
    /// The bank's region and whether the Empire account answers online.
    pub bank_region: i64,
    pub online: bool,
    /// The character's own clock, minutes (src/systems/worldTick.js `_ownMinutes`).
    pub own_minutes: Option<f64>,
    /// The guild window's view and whether its book is busy.
    pub guild: Option<(&'a Value, bool)>,
    /// A ship can be taken here (src/player/mountRig.js isShipAvailable).
    pub ship: bool,
    /// A house's door: the map, the building and the home's row.
    pub home: Option<(i64, i64, &'a Value)>,
}

/// The panes' rows into `feed`. `world` gives the ask box (its staff box) and keeps how many ranks the guild names,
/// which a powers save's route reads; a row the game layer does not have leaves its pane closed.
pub fn fill(feed: &mut Feed, world: &mut NetWorld, rows: &PaneRows) {
    feed.bank_ledger = rows.entity.and_then(|e| bank_view(e, rows.bank_region, rows.online, rows.own_minutes));
    // Built through the net world, so a press reads the page that was shown.
    feed.ranks = rows.guild.map(|(v, busy)| world.guild_ranks(v, busy));
    feed.transport = rows.entity.map(|e| {
        let items = e.get("items").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        transport_owned(items, rows.ship)
    });
    feed.home_door = rows.home.map(|(map_id, building, home)| door(world.home_door(map_id, building, home)));
    feed.ask_box = world.ask_box().map(|b| AskBox { rows: b.rows, ok_only: b.ok_only });
}

/// Once a frame: the net world's account asks (the staff messages' reads and OKs) sent through the account service,
/// each answer handed back, so the staff box and the Staff chat tab move. The orders an answer carried go to every
/// room the page holds (`links`); a staff cut first lets the minter's token go (`forget`, the minter's `forget`).
// shortcut: the online driver spawns each ask on its runtime instead (online/driver.rs pump); this awaits them in
// turn. Drop one of the two when the window's acts move onto the runtime.
#[allow(dead_code)]
pub async fn pump_account(
    world: &mut NetWorld,
    account: &Account,
    secret: Option<&str>,
    links: &mut [&mut RelaySession],
    forget: &dyn Fn(),
    now: f64,
) {
    for ask in world.take_account_asks() {
        let answer = account.call(secret, &ask.path, ask.body.as_ref(), false).await;
        world.heard_account(&ask, &answer);
        world.carry_orders(links, forget, now);
    }
}

/// The wire's door row as the hand-over window reads it: an offer made to this account is answered.
// shortcut: the row has no word for a decline door, so an offer opens to accept. Upgrade when the house menu's
// choice (accept or decline) is on the row.
fn door(r: HomeDoorRow) -> HomeDoor {
    HomeDoor { map_id: r.map_id, building: r.building, giving: r.giving, answer: r.offer.map(|o| (o, true)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::{ask, PanelId};
    use dfo_intent::Intent;
    use dfo_net::ui::panes::{route, PaneBooks};
    use dfo_net::ui::UiRoute;

    #[test]
    fn the_rows_fill_the_panes_and_the_world_has_no_box_until_staff_speak() {
        let entity = serde_json::json!({ "bankAccounts": [{ "accountGold": 50 }], "items": [] });
        let home = serde_json::json!({ "offer": { "id": "o1", "price": 500 } });
        let rows = PaneRows { entity: Some(&entity), home: Some((7, 42, &home)), ..PaneRows::default() };
        let mut f = Feed::default();
        let mut w = NetWorld::default();
        fill(&mut f, &mut w, &rows);
        assert!(f.bank_ledger.is_some() && f.transport.is_some() && f.ask_box.is_none());
        let d = f.home_door.unwrap();
        assert_eq!(
            (d.map_id, d.building, d.answer.map(|(o, yes)| (o.id, o.price, yes))),
            (7, 42, Some(("o1".into(), 500, true)))
        );
    }

    /// Every ask the panes send is one the net world routes (none falls to Refused).
    #[test]
    fn the_panes_asks_are_the_net_routes() {
        let asks = [
            ask(PanelId::BankLedger, "Commit", vec!["Deposit".into(), "10".into()]),
            ask(PanelId::Potion, "Mix", Vec::new()),
            ask(PanelId::Teleport, "Teleport", vec!["Daggerfall".into()]),
            ask(PanelId::Transport, "Mode", vec!["Horse".into()]),
            ask(PanelId::AskBox, "Yes", Vec::new()),
            ask(PanelId::AskBox, "No", Vec::new()),
        ];
        for a in asks {
            let Intent::Ui(a) = a else { panic!("an ask") };
            let args = dfo_net::ui::args::Args::new(&a.args);
            let r = route(&a.screen, &a.verb, &args, &PaneBooks::default(), Some("c1"));
            assert!(matches!(r, Some(r) if r != UiRoute::Refused), "{} {}", a.screen, a.verb);
        }
    }
}
