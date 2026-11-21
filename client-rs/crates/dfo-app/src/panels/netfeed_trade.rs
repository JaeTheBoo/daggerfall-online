//! The trade panels' feeds online (pkg-panels-trade): the market tab, the Sigil Broker, the Elite Breach's start and
//! boards windows and its tracker card, from the rows dfo-net heard (`NetWorld::trade`, ui/inbound_trade.rs) and the
//! player's entity. Offline these stay the samples; online `fill_trade` replaces them.

use dfo_intent::WorldSource;
use dfo_net::intent::NetWorld;
use dfo_net::ui::inbound_trade::{eg_run, market_rows, market_total, MarketRowIn};
use dfo_ui_social::broker::{BrokerOffer, BrokerPick, BrokerState};
use dfo_ui_social::market::{MarketQuery, MarketRead, MarketRow, MarketSection, MarketState, MarketView};
use dfo_ui_world::elitegates::{board_text, BoardState, BoardView, EgHud, StartModel, StartState, StartTile};
use serde_json::Value;

use super::netfeed::PaneRows;
use super::Feed;

/// The trade panels' rows into `feed`, and the market rows shown into the routes' book (so a Buy reads the row seen).
pub fn fill_trade(feed: &mut Feed, world: &mut NetWorld, rows: &PaneRows) {
    let t = world.trade.clone();
    // the market tab (src/ui/marketTab.js load): the read's rows, else its refusal, else reading
    let (shown, total) = match &t.market {
        Some((data, _)) => (market_rows(data), market_total(data)),
        None => (Vec::new(), None),
    };
    world.books.social.market_rows = shown
        .iter()
        .map(|r| dfo_net::ui::social::MarketRow {
            id: r.id.clone(),
            gold: r.gold,
            next: r.next,
            price: r.price,
            region: r.region,
            // shortcut: the courier's road is not in the read's row; a Buy goes without it until the hubs' roads are read
            road: None,
            mine: r.mine,
        })
        .collect();
    let read = if let Some(why) = &t.market_fail {
        MarketRead::Failed { text: why.clone(), retry: true }
    } else if t.market.is_some() {
        MarketRead::Rows(shown.iter().map(row_of).collect())
    } else {
        MarketRead::Reading
    };
    let items = rows.entity.and_then(|e| e.get("items")).cloned().unwrap_or(Value::Null);
    let silver = rows.entity.and_then(|e| e.get("marks")).and_then(Value::as_i64).unwrap_or(0);
    feed.market = Some(Box::new(LiveMarket { read, total, silver }));
    // the Broker (src/ui/brokerWindow.js): the purse is the pack's Sigil Stones, spendable and locked
    use dfo_tail::sigil::broker as sb;
    let count = |locked| sb::stone_count_of(&items, &sb::stones_locked(&items, locked)) as i64;
    let now_ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    feed.broker =
        Some(Box::new(LiveBroker { purse: (count(false), count(true)), turns_in: sb::broker_turns_in(now_ms) }));
    // the Elite Breach's windows open from the start's door word (NetWorld::set_door)
    let door = world.player().and_then(|p| p.door.clone());
    let eg_door = matches!(door.as_deref(), Some("egstart" | "egboard"));
    feed.eg_start =
        eg_door.then(|| Box::new(LiveStart { wager: world.books.world.eg_wager.clone() }) as Box<dyn StartState>);
    feed.eg_board = eg_door.then(|| Box::new(LiveBoards) as Box<dyn BoardState>);
    // the tracker card (egHud.js egHudModel's head) while a breach's word stands
    feed.eg_hud = t.eg.as_ref().map(|v| {
        let r = eg_run(v);
        let clock = r.left_s.map(|s| format!("{}:{:02}", (s.max(0.0) / 60.0) as i64, (s.max(0.0) as i64) % 60));
        EgHud {
            kicker: "Elite Breach".into(),
            title: if r.halls > 0 {
                format!("Hall {} of {}", r.hall + 1, r.halls)
            } else {
                format!("Hall {}", r.hall + 1)
            },
            count: clock.unwrap_or_default(),
            count_cls: dfo_ui_world::elitegates::eg_hud_count_class(r.ended, false, r.left_s.unwrap_or(0.0) * 1000.0)
                .into(),
            line: r.state,
            company: r.company.join(", "),
            ..EgHud::default()
        }
    });
    // shortcut: the Spire's HUD needs egSpireHud.js's model (1340 lines), unported; feed.spire stays None online
    feed.spire = None;
}

fn row_of(r: &MarketRowIn) -> MarketRow {
    let price = if r.gold {
        dfo_economy::market::gold_text(r.price as f64)
    } else {
        dfo_economy::market::marks_text(r.price as f64)
    };
    let where_ = dfo_assets::maps::REGION_NAMES.get(r.region.max(0) as usize).map_or("", |n| n).to_string();
    MarketRow {
        name: if r.units > 1 { format!("{} x{}", r.name, r.units) } else { r.name.clone() },
        cols: vec![format!("{price} each"), where_],
        mine: r.mine,
        reports: r.reports,
        units: r.units.clamp(1, u32::MAX as i64) as u32,
        ..MarketRow::default()
    }
}

struct LiveMarket {
    read: MarketRead,
    total: Option<u64>,
    silver: i64,
}

impl MarketState for LiveMarket {
    fn wallet(&self) -> String {
        format!("Your silver: {}", dfo_economy::market::marks_text(self.silver as f64))
    }
    // shortcut: the courier list and My listings/Orders/History sections are not read yet (marketTab.js roadNode,
    // sectionsOf); upgrade when marketBook's kept lists are ported.
    fn road(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self, _q: &MarketQuery) -> MarketRead {
        self.read.clone()
    }
    fn total(&self) -> Option<u64> {
        self.total
    }
    fn families(&self, _view: MarketView) -> Vec<String> {
        Vec::new()
    }
    fn qualities(&self) -> Vec<String> {
        ["Fine", "Superior", "Masterwork"].map(String::from).to_vec()
    }
    fn gold_ok(&self) -> bool {
        false
    }
    fn query(&self, _view: MarketView) -> String {
        String::new()
    }
    // CLIENT-DECIDES: the ask's words only; the price charged is the service's
    fn ask(&self, row: usize, units: u32) -> (String, bool) {
        match &self.read {
            MarketRead::Rows(r) if row < r.len() => (format!("Buy {units} of {}?", r[row].name), !r[row].mine),
            _ => (String::new(), false),
        }
    }
    fn sections(&self, _view: MarketView) -> Vec<MarketSection> {
        Vec::new()
    }
}

struct LiveBroker {
    purse: (i64, i64),
    turns_in: f64,
}

impl BrokerState for LiveBroker {
    // shortcut: sigilBroker.js brokerStock mints the day's six wares (the item mint is unported); no offers show
    fn offers(&self) -> Vec<BrokerOffer> {
        Vec::new()
    }
    fn purse(&self) -> (i64, i64) {
        self.purse
    }
    fn turns_in_ms(&self) -> f64 {
        self.turns_in
    }
    fn panoply_price(&self) -> i64 {
        dfo_tail::sigil::broker::EG_SINK_EMBERS as i64
    }
    fn card(&self, _pick: BrokerPick) -> Vec<String> {
        Vec::new()
    }
}

struct LiveStart {
    wager: Vec<i64>,
}

impl StartState for LiveStart {
    // egStartWindow.js egStartRows: Hall 1 always; shortcut: the keys and the deeper starts are the service's
    // (accountEg keys/starts), not yet asked, so the window shows no keys
    fn model(&self) -> StartModel {
        StartModel {
            keys: 0,
            rehearsal: true,
            board: true,
            starts: vec![StartTile { ew: 0, name: "Hall 1".into(), ..StartTile::default() }],
            wager: self.wager.clone(),
            ..StartModel::default()
        }
    }
}

struct LiveBoards;

impl BoardState for LiveBoards {
    // shortcut: accountEg.board is not asked yet; the window reads as loading (egBoardWindow.js openEgBoard)
    fn view(&self, _tab: &str) -> BoardView {
        BoardView { note: board_text::READING.into(), ..BoardView::default() }
    }
}
