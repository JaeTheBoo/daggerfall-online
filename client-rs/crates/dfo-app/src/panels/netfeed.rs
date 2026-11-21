//! The new panes' rows from the wire (dfo-net's pane_feed): the classic bank's ledger, the guild's Ranks page, the
//! transport window, a house's own door and the world's ask box. The game layer holds the rows the relay and the
//! account service said (the entity, the guild's view, the home) and hands them here each time they change; the net
//! world's own staff box is its ask box.

use std::sync::Arc;

use dfo_net::account_io::Account;
use dfo_net::intent::NetWorld;
use dfo_net::pane_feed::{bank_view, transport_owned, HomeDoorRow};
use dfo_net::relay::RelaySession;
use dfo_ui_world::heldmap::{FindEntry, HeldMapState, HeldPick, TravelOpts};
use dfo_ui_world::ink::InkModel;
use dfo_ui_world::town::nameplates::WORLD_PER_PX;
use dfo_ui_world::town::sheet::{Body, Building, Found, TownState};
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
    // pkg-worldhosts-passes: the coven's popup stands online (covenWindow.js needs no rows): the witch's door opens it
    feed.coven = true;
    super::netfeed_trade::fill_trade(feed, world, rows); // pkg-panels-trade
    super::netfeed_open::fill_open(feed, world, rows); // pkg-panels-open
    super::netfeed_acct::fill_acct(feed, world, rows); // pkg-panels-acct
    super::netfeed_open_decor::fill_decor_views(feed, world, rows); // pkg-panels-open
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

/// The held town sheet online (townSheet.js deps): the town's name and the player on the sheet, in its anchor space
/// (`local / WORLD_PER_PX`, exteriorAutomapToggle.js townPlayer).
// shortcut: no building is listed, so no name plate stands (the classic building names are not ported to the app);
// list the town's buildings when a name generator stands.
struct TownHereSheet {
    title: String,
    player: Option<Body>,
}

impl TownState for TownHereSheet {
    fn buildings(&self) -> Vec<Building> {
        Vec::new()
    }
    fn discovered(&self) -> Vec<Found> {
        Vec::new()
    }
    fn player(&self) -> Option<Body> {
        self.player.clone()
    }
    fn title(&self) -> String {
        self.title.clone()
    }
}

/// world/arena/arenaCity.js ARENA_GATE_PEOPLE's Herald: his place in the Arena's block (RMB units).
const HERALD_RMB: (f64, f64) = (2025.0, -200.0);

/// The town sheet's rows into `feed` while the player stands in a town (`feed.town_map`, its block (0, 0) corner at
/// `origin`): its name and the player's feet and heading. Out of a town, none.
pub fn town(feed: &mut Feed, title: Option<String>, eye: [f32; 3], yaw: f32) {
    // arenaGate.js atGate: outdoors within AT_GATE_M of the Herald (world.js arenaHeraldAt: the block's corner and the
    // Herald's RMB place, ARENA_GATE_PEOPLE)
    let herald = feed.town_map.as_ref().and_then(|t| {
        let a = t.arena?;
        let o = t.origin.map(f64::from);
        let (hx, hz) = HERALD_RMB;
        Some([o[0] + a[0] + hx * 0.025, f64::from(eye[1]), o[1] + a[1] + (hz + 4096.0) * 0.025])
    });
    let feet = Some(eye.map(f64::from));
    feed.at_arena_gate = title.is_some() && dfo_arena::arena::scenes::near_arena_gate(feet, herald);
    feed.town = match (&feed.town_map, title) {
        (Some(t), Some(title)) => {
            let local = [f64::from(eye[0] - t.origin[0]), f64::from(eye[2] - t.origin[1])];
            let player = Body {
                x: local[0] / WORLD_PER_PX,
                y: local[1] / WORLD_PER_PX,
                yaw: f64::from(yaw),
                name: String::new(),
            };
            Some(Box::new(TownHereSheet { title, player: Some(player) }))
        }
        _ => None,
    };
}

/// The world sheet's rows, read once from ARENA2: the ink, the places the Find box lists and the regions' names.
pub type SheetRows = (Arc<(InkModel, Vec<FindEntry>)>, Vec<String>);

/// The world sheet's rows as the offline viewer reads them; None without ARENA2.
pub fn sheet_rows() -> Option<SheetRows> {
    let (bay, regions) = super::samples::bay()?;
    Some((Arc::new((bay.model, bay.rows)), regions))
}

/// The held map's world sheet: its ink and the regions' names (set once), and the player where the world stands
/// them (`player`: map pixel and heading).
pub fn map(feed: &mut Feed, rows: &SheetRows, player: Option<(f64, f64, f64)>) {
    if feed.ink.is_none() {
        feed.ink = Some(rows.0 .0.clone());
        feed.region_names = rows.1.clone();
    }
    feed.held = Some(Box::new(WorldSheet { rows: Arc::clone(&rows.0), player }));
}

/// The held world map online.
// shortcut: every Bay place is listed found and the trip card says nothing (online, land trips are walked, not
// priced). Read the save's discovered places and the walked trip's estimate when the accelerated travel is ported.
struct WorldSheet {
    rows: Arc<(InkModel, Vec<FindEntry>)>,
    player: Option<(f64, f64, f64)>,
}

impl HeldMapState for WorldSheet {
    fn frame(&self) -> [f64; 4] {
        [0.0, 0.0, 1000.0, 500.0]
    }
    fn player(&self) -> Option<(f64, f64, f64)> {
        self.player
    }
    fn pick_at(&self, x: f64, y: f64, reach: f64) -> Option<HeldPick> {
        let d = |r: &&FindEntry| (r.pixel.0 as f64 + 0.5 - x).hypot(r.pixel.1 as f64 + 0.5 - y);
        let r = self.rows.1.iter().filter(|r| d(r) < reach).min_by(|a, b| d(a).total_cmp(&d(b)))?;
        Some(HeldPick {
            name: r.name.clone(),
            region_name: r.region_name.clone(),
            pixel: r.pixel,
            coords: false,
            past_bay: r.past_bay,
        })
    }
    fn hover_at(&self, x: f64, y: f64, reach: f64) -> Option<String> {
        self.pick_at(x, y, reach).map(|p| p.name)
    }
    fn find_rows(&self) -> Vec<FindEntry> {
        self.rows.1.clone()
    }
    fn trip_words(&self, _: &HeldPick, _: TravelOpts) -> Vec<String> {
        Vec::new()
    }
    fn teleporting(&self) -> bool {
        false
    }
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

    #[test]
    fn the_world_sheet_stands_the_player_and_picks_the_places_rows() {
        let row = |name: &str, region: &str, pixel| FindEntry {
            name: name.into(),
            region_name: region.into(),
            pixel,
            past_bay: false,
            port: false,
            discovered: true,
        };
        let rows: SheetRows = (
            Arc::new((
                InkModel::default(),
                vec![row("Daggerfall", "Daggerfall", (208, 213)), row("Wayrest", "Wayrest", (850, 200))],
            )),
            vec!["Alik'r Desert".into()],
        );
        let mut f = Feed::default();
        map(&mut f, &rows, Some((208.5, 213.5, 0.0)));
        map(&mut f, &rows, Some((209.5, 213.5, 1.0)));
        let held = f.held.as_deref().expect("the sheet");
        assert_eq!(held.player(), Some((209.5, 213.5, 1.0)), "the latest frame's player");
        let pick = held.pick_at(850.0, 201.0, 4.0).expect("Wayrest within reach");
        assert_eq!((pick.name.as_str(), pick.region_name.as_str(), pick.pixel), ("Wayrest", "Wayrest", (850, 200)));
        assert!(held.pick_at(500.0, 400.0, 4.0).is_none() && held.trip_words(&pick, Default::default()).is_empty());
        assert_eq!((f.ink.is_some(), f.region_names.len(), held.find_rows().len()), (true, 1, 2));
    }

    #[test]
    fn the_town_sheet_stands_the_player_from_the_towns_corner() {
        let mut f = Feed {
            town_map: Some(crate::places::TownMap { origin: [100.0, 200.0], ..Default::default() }),
            ..Default::default()
        };
        town(&mut f, Some("Arkbridge".into()), [100.0 + 2.0 * WORLD_PER_PX as f32, 0.0, 200.0], 0.5);
        let t = f.town.as_deref().expect("in a town");
        let p = t.player().expect("the player");
        assert_eq!((t.title().as_str(), p.x.round(), p.y.round()), ("Arkbridge", 2.0, 0.0));
        town(&mut f, None, [0.0; 3], 0.0);
        assert!(f.town.is_none(), "no town on the pixel");
    }

    #[test]
    fn the_arena_gate_stands_by_the_herald_in_the_arenas_block() {
        let map = crate::places::TownMap { origin: [100.0, 200.0], arena: Some([409.6, 307.2]), ..Default::default() };
        let mut f = Feed { town_map: Some(map), ..Default::default() };
        let herald = [100.0 + 409.6 + 2025.0 * 0.025, 0.0, 200.0 + 307.2 + 3896.0 * 0.025];
        town(&mut f, Some("Daggerfall".into()), herald.map(|v| v as f32), 0.0);
        assert!(f.at_arena_gate);
        town(&mut f, Some("Daggerfall".into()), [herald[0] as f32 + 80.0, 0.0, herald[2] as f32], 0.0);
        assert!(!f.at_arena_gate, "past AT_GATE_M");
        town(&mut f, None, herald.map(|v| v as f32), 0.0);
        assert!(!f.at_arena_gate, "out of the town");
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
