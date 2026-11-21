//! The trade panels' feeds online (pkg-panels-trade): the market tab, the Sigil Broker, the Elite Breach's start and
//! boards windows and its tracker card, from the rows dfo-net heard (`NetWorld::trade`, ui/inbound_trade.rs) and the
//! player's entity. Offline these stay the samples; online `fill_trade` replaces them.

use dfo_intent::WorldSource;
use dfo_net::intent::NetWorld;
use dfo_net::ui::inbound_trade::{market_rows, market_total, MarketRowIn};
use dfo_ui_social::broker::{BrokerOffer, BrokerPick, BrokerState};
use dfo_ui_social::market::{MarketQuery, MarketRead, MarketRow, MarketSection, MarketState, MarketView};
use dfo_ui_social::market_list::Listable;
use dfo_ui_world::elitegates::{BoardState, BoardView, StartModel, StartState};

use super::trade_rules::eg::{eg_board_view, eg_start_model};
use super::trade_rules::eg_hud::eg_hud_model;
use super::trade_rules::market::{arrival_text, road_lines, sections_of};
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
            // marketTab.js courierOf: the row's own road (`row.road.road`), as the service sent it
            road: r.road,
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
    let now_s = world.sky_clock().0 / 1000.0;
    let data = t.market.as_ref().map(|(d, _)| d.clone());
    // marketTab.js region(): the region the player stands in (PlayerGPS.CurrentRegionIndex), which the market's and
    // the stalls' reads carry; nothing else on the client fills it
    let place = world.view().place.clone();
    if let Some(dfo_intent::Place::Exterior { px, py, .. }) = &place {
        if let Some(r) = region_at(*px, *py) {
            world.books.social.region = Some(i64::from(r));
        }
        // bankPurchaseWindow.js _buy -> bankActAsk.js shipBuyAsk(s, port): the bank's town a port (world.js
        // csaIsPortTown); past the Bay an Arena port of the places bake
        world.trade.port_here = port_town_at(*px, *py);
    }
    // worldModes.js currentHousesForSale: the town's houses on the market, kept while the player is inside its bank
    if let Some(dfo_intent::Place::Exterior { region, location, .. }) = &place {
        let month = (world.sky_minutes() / (1440.0 * 30.0)).floor();
        feed.bank_houses = houses_here(region, location, month);
    }
    let region = world.books.social.region.unwrap_or(-1);
    let road = data.as_ref().map(|d| road_lines(d, world.books.social.character.as_deref(), now_s)).unwrap_or_default();
    // the post window (enhancedPost.js over serverPost.js): the box's look and the pieces read
    (feed.post_box, feed.post_read) = (world.post_box.clone(), world.post_read.clone());
    // the season window's boards (seasonBookHost.js source): asked as it opens, each row's state and answer
    feed.season = Some(serde_json::json!({ "boards": world.season_boards.clone(), "signedIn": world.signed_in }));
    // the Vendors tab (vendorTab.js load): the traders' last answer, read by the tab
    feed.vendors = Some(Box::new(super::vendor_tab::VendorsFeed {
        answer: t.vendors.clone(),
        heard: t.vendors_heard,
        stall: None,
        region: dfo_assets::maps::REGION_NAMES
            .get(region.max(0) as usize)
            .map_or("the region".into(), |n| n.to_string()),
        now_s,
        purse: None,
        waypoint: None,
        towns: super::vendor_tab::town_names(),
        // marketPiecesHost.js pieceKept: a piece a market or writ act holds under its lease (TradeInbound::kept)
        goods: super::vendor_tab::goods_of(
            items.as_array().map_or(&[][..], Vec::as_slice),
            rows.entity.and_then(|e| e.get("wagonItems")).and_then(Value::as_array).map_or(0, Vec::len),
            &|pv| t.kept.iter().any(|k| k == pv),
        ),
    }));
    // marketPiecesHost.js marketHubs (createMarketHubs): the Bay's hubs off MAPS, read once
    if world.books.social.market_hubs.is_null() {
        world.books.social.market_hubs = market_hubs().clone();
    }
    // the Work tab's guild cards (workTab.js entries): the writs' list, the last act's answer, the Stores' counts
    let stores = rows.entity.and_then(|e| e.get("stores")).and_then(Value::as_object);
    feed.work = Some(Box::new(super::work_tab::WorkFeed {
        data: t.work.clone(),
        heard: t.work_heard,
        said: t.work_said.clone(),
        said_n: t.work_said_n,
        held: stores.map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0))).collect()).unwrap_or_default(),
        region_names: dfo_assets::maps::REGION_NAMES.iter().map(|n| n.to_string()).collect(),
        now_s,
        pack: items.as_array().cloned().unwrap_or_default(),
    }));
    // marketTab.js listForm `held(key)`: the Stores' units by material (shortcut: the bag's carried units not added)
    let listable = stores
        .map(|o| {
            o.iter()
                .filter_map(|(k, v)| {
                    let n = v.as_i64().filter(|n| *n > 0)?;
                    let name = super::trade_rules::names::material_name(k);
                    Some(Listable {
                        key: k.clone(),
                        name: format!("{name} ({n})"),
                        units: n.min(u32::MAX as i64) as u32,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    // marketTab.js listForm `m.goods` / `m.pieces`: the pack's pieces, each by the pack picker's id and its pick
    let goods = items.as_array().map_or_else(Vec::new, |a| list_goods(a));
    // world.js market deps `tithe`: the board's seat's Tithe (boardTithePct), null while the seats' list is unread
    let tithe = (world.seats.open == Some(true)).then(|| {
        let seats = world.seats.list.as_ref().and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        let at = world.books.social.market_board.map(|[x, y]| [x as f64, y as f64]);
        dfo_seats::seat_law::board_tithe_pct(seats, region as f64, at)
    });
    let chosen = world.trade.list_pick.clone();
    feed.market =
        Some(Box::new(LiveMarket { read, total, silver, data, region, now_s, road, listable, goods, chosen, tithe }));
    // the Broker (src/ui/brokerWindow.js): the purse is the pack's Sigil Stones, spendable and locked
    use dfo_tail::sigil::broker as sb;
    let count = |locked| sb::stone_count_of(&items, &sb::stones_locked(&items, locked)) as i64;
    let now_ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    // sigilBroker.js brokerStock: the day's six wares, each with brokerOfferState over the pack's stones.
    // pvpPotions.js pvpPotionDrunk: a bottle used starts each kind it lands (whole where potions are timed, the
    // Spire's way) on its wait
    for id in std::mem::take(&mut world.trade.used) {
        let it = items.as_array().into_iter().flatten().find(|i| i.get("id").and_then(Value::as_u64) == Some(id));
        let Some(key) = it.and_then(|i| i.get("potionRecipeKey")).and_then(Value::as_i64).filter(|k| *k != 0) else {
            continue;
        };
        let bundle = dfo_rulesc::systems::potions::Potions::default().potion_bundle(key as i32);
        let effects =
            bundle.as_ref().and_then(|b| b.get("effects")).and_then(Value::as_array).cloned().unwrap_or_default();
        for k in dfo_rulesf::combat::pvp_potions::potion_kinds_of(&effects, true) {
            world.trade.potion_last.retain(|(x, _)| x != k);
            world.trade.potion_last.push((k.to_string(), now_ms));
        }
    }
    let day = sb::broker_day(now_ms);
    // world.js brokerBought(day): the save's `modData.SigilBroker` record, the day's ids (makeBrokerSale marks them)
    let (rday, bought) = sb::valid_broker_record(rows.entity.and_then(|e| e.pointer("/modData/SigilBroker")));
    let bought = if rday == day { bought } else { Vec::new() };
    let offers = super::trade_rules::broker::stock_of_day(day)
        .iter()
        .map(|w| {
            let st = sb::broker_offer_state(Some(&w.offer()), &items, &bought, Some(day));
            BrokerOffer {
                name: w.item.get("name").and_then(Value::as_str).unwrap_or("A ware").to_string(),
                set_line: super::trade_rules::broker::set_line(w),
                price: w.price as i64,
                state: dfo_ui_social::broker::OfferState {
                    ok: st["ok"] == Value::Bool(true),
                    reason: st["reason"].as_str().unwrap_or("").to_string(),
                },
            }
        })
        .collect();
    feed.broker = Some(Box::new(LiveBroker {
        purse: (count(false), count(true)),
        turns_in: sb::broker_turns_in(now_ms),
        offers,
    }));
    // the Elite Breach's windows open from the start's door word (NetWorld::set_door)
    let door = world.player().and_then(|p| p.door.clone());
    let eg_door = matches!(door.as_deref(), Some("egstart" | "egboard"));
    // src/scenes/eliteGates/egClient.js askStart: the preflight asked as the door opens (keys, starts, Rehearsal)
    let me = world.prof.account.clone().unwrap_or_default();
    // egClient.js askStart: `[{ sub: me(), name: '' }, ...party().filter(m => m.sub !== me())].slice(0, 8)`, my own
    // name the party's row for me
    let party = world.social.picture.party.as_ref();
    let mut members: Vec<(String, String)> = vec![(me.clone(), String::new())];
    for m in party.into_iter().flat_map(|p| p.members.iter()) {
        if m.row.acct == me {
            members[0].1 = m.row.name.clone();
        } else if !m.row.acct.is_empty() {
            members.push((m.row.acct.clone(), m.row.name.clone()));
        }
    }
    members.truncate(8);
    let subs: Vec<String> = members.iter().map(|m| m.0.clone()).collect();
    match door.as_deref() {
        Some(d @ ("egstart" | "egboard")) => world.trade.ask_eg_start(d, &subs),
        _ => world.trade.eg_door_shut(),
    }
    let t = world.trade.clone();
    feed.eg_start = eg_door.then(|| {
        Box::new(LiveStart(eg_start_model(t.eg_starts.as_ref(), &me, &members, &world.books.world.eg_wager, true)))
            as Box<dyn StartState>
    });
    feed.eg_board = eg_door.then(|| Box::new(LiveBoards(t.eg_board.clone())) as Box<dyn BoardState>);
    // the tracker card (egHud.js egHudModel) over the breach's folded words (egLink.js foldEg, dfo-net)
    // shortcut: "in the Spire" is my company row's `in` mark on a live breach (the JS reads the scene standing in the
    // breach's rooms); upgrade when the Spire's scene is on the net world.
    let now = world.sky_clock().0;
    // the bounty board (src/scenes/bountyHost.js openBoard/boardRows): the town the player stands outside
    // the party as bountyHost.js deps.social reads it: my account, whether I am in one, the mates' `{ acct, name, p }`
    let social = world.social.picture.party.as_ref().map(|p| dfo_trades::bounty::host::Social {
        acct: (!me.is_empty()).then(|| me.clone()),
        in_party: p.members.len() > 1,
        mates: p
            .members
            .iter()
            .filter(|m| m.row.acct != me)
            .map(|m| serde_json::json!({ "acct": m.row.acct, "name": m.row.name, "p": m.p, "online": m.row.online }))
            .collect(),
    });
    // bountyHost.js restoreSaveData: the ledger is the save's `modData.bountyBoard` record (BOUNTY_VENDOR) until a press
    // changes it; the changed record is written back to the save (online/mod.rs)
    if world.trade.bounty_save.is_none() {
        world.trade.bounty_save = rows.entity.and_then(|e| e.pointer("/modData/bountyBoard")).cloned();
    }
    let presses = std::mem::take(&mut world.trade.bounty_presses);
    feed.bounty = bounty_at(world, rows).map(|at| {
        let b = super::trade_rules::bounty::LiveBounty::with(at, world.trade.bounty_save.as_ref(), social);
        if !presses.is_empty() {
            let (save, said) = b.apply(&presses);
            world.trade.bounty_save = Some(save.clone());
            for line in said {
                world.trade_said(line);
            }
            return Box::new(super::trade_rules::bounty::LiveBounty::with(b.at.clone(), Some(&save), b.social.clone()))
                as _;
        }
        Box::new(b) as _
    });
    feed.eg_hud = t.eg.as_ref().and_then(|e| {
        let mine = (!me.is_empty()).then_some(me.as_str());
        let in_spire = dfo_events::elite::link::eg_live_held(e)
            && mine.is_some_and(|m| dfo_events::elite::link::eg_member_of(e, m)["in"] == Value::Bool(true));
        eg_hud_model(e, mine, now, in_spire, false)
    });
    // the Spire's HUD (egSpireHud.js egSpireHudModel) over the same state, while I stand in its halls
    // CLIENT-DECIDES: the desktop layout (egFormFactor reads the window; the feed has no size here)
    let here = world.here;
    let yaw = f64::from(world.view().pose.yaw);
    let (mut spire_feet, mut spire_witness) = (None, false);
    feed.spire = t.eg.as_ref().and_then(|e| {
        let mine = (!me.is_empty()).then_some(me.as_str());
        let in_spire = dfo_events::elite::link::eg_live_held(e)
            && mine.is_some_and(|m| dfo_events::elite::link::eg_member_of(e, m)["in"] == Value::Bool(true));
        if in_spire {
            // egClient.js hands in my feet in the hall and the camera's yaw (the door's marker), the potions' waits
            // (pvpPotions.js potionWaits: the Spire times them), the rest's heal share and whether my Spirebridge may
            // be asked (bridgeGap() >= 0)
            let at = here.and_then(|p| feet_in_hall(e, p)).map(|(x, z)| (x, z, yaw));
            let witness = mine.is_some_and(|m| dfo_events::elite::link::eg_member_of(e, m)["wit"] == Value::Bool(true));
            let watch =
                if witness { watched_of(e, mine.unwrap_or(""), t.watch_idx, &world.social.picture) } else { None };
            let wall = now_ms;
            let rest_p = match &t.rest_p {
                Some((b, h, p))
                    if e.get("b").and_then(Value::as_str) == Some(b.as_str()) && e["h"].as_i64() == Some(*h) =>
                {
                    *p
                }
                _ => 1.0,
            };
            let hands = super::trade_rules::eg_spire::Hands {
                at,
                potions: potion_waits(&t.potion_last, now_ms),
                rest_p,
                // egClient.js bridgeGap: none within a second of an ask
                bridge: wall - t.bridge_at >= dfo_net::ui::inbound_trade::EG_BRIDGE_HOLD_MS
                    && mine.is_some_and(|m| bridge_ready(e, m, at)),
                watch,
                ping: if witness { t.ping_left(wall) } else { 0.0 },
                // CLIENT-DECIDES: the touch buttons are drawn on every device: they are this client's press for
                // the ping, the way home, forsaking and the Spirebridge (egTouchButtons; the JS shows them on touch).
                touch: true,
            };
            spire_feet = at.map(|(x, z, _)| (x, z));
            spire_witness = witness;
            super::trade_rules::eg_spire::eg_spire_model_with(e, mine, now, "desktop", false, &hands)
        } else {
            None
        }
    });
    world.trade.spire_feet = spire_feet;
    world.trade.spire_witness = spire_witness;
}

/// egClient.js feetInHall: my feet in hall `h`'s frame (egLocalX of my slot), None off its slot.
fn feet_in_hall(e: &Value, here: [f64; 3]) -> Option<(f64, f64)> {
    use dfo_events::elite::law::{eg_local_x, eg_slot_at, eg_slot_of_hall, EG_HALL_PITCH};
    let h = e.get("h").and_then(Value::as_f64).filter(|h| *h > 0.0)?;
    let [sx, _, z] = dfo_events::super_dungeon::brain::dungeon_to_realm(here[0], here[1], here[2]);
    let slot = eg_slot_of_hall(h);
    (eg_slot_at(sx) == slot).then(|| (eg_local_x((slot - 1.0) * EG_HALL_PITCH, sx), z))
}

/// egClient.js watchedOf: the living member a witness watches (by its index, wrapped), its numeral, name and health's
/// share off the party's pose.
// shortcut: the watched one is chosen by index among the living, not kept by sub across a fall; upgrade with watchStep.
fn watched_of(
    e: &Value,
    me: &str,
    idx: i64,
    social: &dfo_society::social::SocialState,
) -> Option<(String, String, Option<f64>)> {
    use dfo_events::elite::link::eg_member_of;
    let living: Vec<Value> = e["co"]
        .as_array()?
        .iter()
        .filter_map(|t| t.get(0).and_then(Value::as_str))
        .filter(|s| *s != me)
        .map(|s| eg_member_of(e, s))
        .filter(|m| m["alive"] == Value::Bool(true))
        .collect();
    let m = living.get(idx.rem_euclid(living.len().max(1) as i64) as usize)?;
    let sub = m["sub"].as_str().unwrap_or("");
    let pose =
        social.party.as_ref().and_then(|p| p.members.iter().find(|q| q.row.acct == sub)).and_then(|q| q.p.as_ref());
    let pct = pose.and_then(|p| {
        let (h, hm) = (p.get("h")?.as_f64()?, p.get("hm")?.as_f64()?);
        (hm > 0.0).then(|| (h / hm * 100.0).clamp(0.0, 100.0))
    });
    let numeral =
        dfo_hosts::elite::fight::EG_NUMERALS.get(m["n"].as_u64().unwrap_or(0) as usize).copied().unwrap_or("");
    Some((numeral.to_string(), m["name"].as_str().unwrap_or("").to_string(), pct))
}

/// pvpPotions.js potionWaits: each kind still waiting and its whole seconds, in the kinds' order.
fn potion_waits(last: &[(String, f64)], now_ms: f64) -> Vec<(String, f64)> {
    const PVP_POTION_MS: f64 = 15_000.0;
    ["health", "magicka", "other"]
        .iter()
        .filter_map(|k| {
            let at = last.iter().find(|(x, _)| x == k)?.1;
            let s = ((at + PVP_POTION_MS - now_ms) / 1000.0).ceil();
            (s > 0.0).then(|| (k.to_string(), s))
        })
        .collect()
}

/// egClient.js bridgeWhy/bridgeGap: my Spirebridge may be asked - my run's Mastery is it, the hall is in its trial or
/// closing, mine is not spent this hall, and a gap lies ahead of my feet (egBridgeAhead over the laid hall).
fn bridge_ready(e: &Value, me: &str, at: Option<(f64, f64, f64)>) -> bool {
    use dfo_events::elite::link::eg_run_of_member;
    let h = e.get("h").and_then(Value::as_f64).unwrap_or(0.0);
    if e.get("end").is_some_and(|v| !v.is_null() && v != &Value::Bool(false)) || h <= 0.0 {
        return false;
    }
    if eg_run_of_member(e, me).get("mast").and_then(Value::as_f64)
        != Some(dfo_events::elite::vestige::EG_SPIREBRIDGE_ID)
    {
        return false;
    }
    if !matches!(e.get("sg").and_then(Value::as_str), Some("trial" | "closing")) {
        return false;
    }
    let spent = e.pointer("/fight/bridges").and_then(Value::as_array).is_some_and(|l| {
        l.iter()
            .any(|q| q.get("h").and_then(Value::as_f64) == Some(h) && q.get("s").and_then(Value::as_str) == Some(me))
    });
    let Some((x, z, _)) = at.filter(|_| !spent) else { return false };
    let num = |k: &str| e.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    super::trade_rules::eg_hud::laid_hall(num("seed"), h, num("geo"), num("egv"))
        .is_some_and(|spec| dfo_loot::left::eg_hall::span::eg_bridge_ahead(&spec, x, z) >= 0)
}

fn row_of(r: &MarketRowIn) -> MarketRow {
    let price = if r.gold {
        dfo_economy::market::gold_text(r.price as f64)
    } else {
        dfo_economy::market::marks_text(r.price as f64)
    };
    let where_ = dfo_assets::maps::REGION_NAMES.get(r.region.max(0) as usize).map_or("", |n| n).to_string();
    MarketRow {
        name: {
            // marketTab.js: a material by the catalogue, a piece by its minted long name (marketPieceName)
            let n = match &r.piece {
                Some(p) => super::trade_rules::names::minted_piece_name(p),
                None => r.name.clone(),
            };
            if r.units > 1 {
                format!("{n} x{}", r.units)
            } else {
                n
            }
        },
        // marketTab.js: the courier's time on the row's road, or that none knows it (its fee is the pick's, in `ask`)
        cols: vec![
            format!("{price} each"),
            where_,
            match r.road_s {
                Some(sec) => format!("courier {}", arrival_text(sec, 0.0)),
                None => String::new(),
            },
        ],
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
    data: Option<Value>,
    region: i64,
    now_s: f64,
    road: Vec<String>,
    listable: Vec<Listable>,
    goods: Vec<dfo_ui_social::market_list::ListGood>,
    chosen: Option<String>,
    /// The board's seat's Tithe in whole percents (0: unheld), None while the seats' list is unread.
    tithe: Option<f64>,
}

/// marketTab.js listForm's pieces: each pack piece, its pick its place in the save's pack.
// shortcut: a worn piece is not left out here (the pack picker refuses it; the service refuses the rest).
fn list_goods(items: &[Value]) -> Vec<dfo_ui_social::market_list::ListGood> {
    items
        .iter()
        .enumerate()
        .map(|(pick, it)| {
            // the sheet's id (online/sheet.rs): the item's own, else its place
            let id = it.get("id").and_then(Value::as_f64).map_or(pick as u64, |n| n as u64).to_string();
            dfo_ui_social::market_list::ListGood {
                id,
                pick,
                name: super::trade_rules::names::piece_name(it),
                item: it.to_string(),
                provenance: it.get("provenance").and_then(Value::as_str).filter(|p| !p.is_empty()).map(String::from),
                wear: dfo_economy::market::wear_of(it) as u32,
                masterwork: it.get("quality").and_then(Value::as_f64) == Some(dfo_economy::market::MASTERWORK),
            }
        })
        .collect()
}

impl MarketState for LiveMarket {
    fn listable(&self) -> Vec<Listable> {
        self.listable.clone()
    }
    fn list_goods(&self) -> Vec<dfo_ui_social::market_list::ListGood> {
        self.goods.clone()
    }
    fn list_chosen(&self) -> Option<String> {
        self.chosen.clone()
    }
    // marketTab.js listForm refresh: a piece from the pack (gold), an auction and a silver listing, with the Tithe
    fn list_hint_kind(&self, kind: dfo_ui_social::market_list::ListKind, worth: u64) -> (String, bool) {
        use dfo_economy::market as m;
        use dfo_ui_social::market_list::ListKind as K;
        let (base, ok) = self.list_hint(worth);
        if !ok && kind == K::Material {
            return (base, ok);
        }
        let up = self.data.as_ref().and_then(|d| d.pointer("/counts/listings")).and_then(Value::as_f64);
        if up.unwrap_or(0.0) >= m::MARKET_LISTINGS_MAX || worth as f64 > m::MARKET_WORTH_MAX {
            return (base, false);
        }
        let w = worth as f64;
        let pct = self.tithe;
        let less = match pct {
            Some(p) if p > 0.0 => format!("{}% tax and the {p}% Tithe", m::sale_tax(100.0)),
            _ => format!("{}% tax", m::sale_tax(100.0)),
        };
        let fee = m::listing_fee(w);
        match kind {
            K::Item => (
                format!(
                    "No fee to list. Up for 72 hours on every board. If it sells you get {} (after a 1% fee and {}% tax), collected at a bank. It leaves your pack now and comes back if it does not sell.",
                    m::gold_text(m::gold_sale_of(0.0, w).gets),
                    m::sale_tax(100.0)
                ),
                true,
            ),
            K::Auction => (
                format!(
                    "Fee {}, kept if you cancel (only before the first bid). Runs {} hours on every board; each bid beats the last by {}%, and a bid in the last {} minutes adds {} minutes. You get the top bid, less {less}{}.",
                    m::marks_text(fee),
                    m::AUCTION_S / 3600.0,
                    m::AUCTION_RAISE_PCT,
                    m::AUCTION_LATE_S / 60.0,
                    m::AUCTION_ADD_S / 60.0,
                    if pct.is_none() { " and any Tithe" } else { "" }
                ),
                fee <= self.silver as f64,
            ),
            K::Material | K::Piece => (
                format!(
                    "Fee {}, kept if you cancel. Up for 72 hours on every board. If it all sells you get {}, after {less}{}.",
                    m::marks_text(fee),
                    m::marks_text(m::seller_gets(w, pct.unwrap_or(0.0))),
                    if pct.is_none() { ", before any Tithe" } else { "" }
                ),
                fee <= self.silver as f64,
            ),
        }
    }
    // marketTab.js listForm refresh, a silver material: the listings' cap, the worth's bound, the fee, what reaches
    // the seller (list_hint_kind adds the seat's Tithe)
    fn list_hint(&self, worth: u64) -> (String, bool) {
        use dfo_economy::market as m;
        let up = self.data.as_ref().and_then(|d| d.pointer("/counts/listings")).and_then(Value::as_f64);
        if up.unwrap_or(0.0) >= m::MARKET_LISTINGS_MAX {
            let n = m::MARKET_LISTINGS_MAX;
            return (format!("You have {n} listings up, the most allowed here. Cancel one or wait for a sale."), false);
        }
        let worth = worth as f64;
        if worth > m::MARKET_WORTH_MAX {
            let most = m::marks_text(m::MARKET_WORTH_MAX);
            return (format!("A listing is worth at most {most} - list fewer, or ask less."), false);
        }
        let fee = m::listing_fee(worth);
        let hint = format!(
            "Fee {}, kept if you cancel. Up for 72 hours on every board. If it all sells you get {}, after {}% tax, before any Tithe.",
            m::marks_text(fee),
            m::marks_text(m::seller_gets(worth, 0.0)),
            m::sale_tax(100.0)
        );
        (hint, fee <= self.silver as f64)
    }
    fn wallet(&self) -> String {
        format!("Your silver: {}", dfo_economy::market::marks_text(self.silver as f64))
    }
    // marketTab.js roadNode: what is on its way to this account (the read's `road`)
    fn road(&self) -> Vec<String> {
        self.road.clone()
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
    // marketTab.js mineNode, the orders view and historyNode over the read's answer
    fn sections(&self, view: MarketView) -> Vec<MarketSection> {
        sections_of(view, self.data.as_ref(), self.region, self.now_s)
    }
    // marketLaw.js marketCatalogue: the mined, the foods and the herbs, by MATERIAL_FAMILIES then tier
    fn catalogue(&self) -> Vec<(String, String)> {
        market_catalogue()
    }
    // marketTab.js orderForm refresh: the orders' cap, the silver the order holds, the courier's words.
    // shortcut: the cap reads the read's `counts.orders` (marketBook state.counts); none counted is under it
    fn post_hint(&self, units: u32, price: u32) -> (String, bool) {
        use dfo_economy::market as m;
        let orders = self.data.as_ref().and_then(|d| d.pointer("/counts/orders")).and_then(Value::as_f64);
        if orders.unwrap_or(0.0) >= m::MARKET_ORDERS_MAX {
            return (format!("You have {} orders up, the most allowed.", m::MARKET_ORDERS_MAX), false);
        }
        let cost = f64::from(units) * f64::from(price);
        let region = dfo_assets::maps::REGION_NAMES.get(self.region.max(0) as usize).copied().unwrap_or("");
        let hint = format!(
            "{} is held while it stands (7 days, on every board). Sellers outside {region} pay the courier. What is not filled comes back.",
            m::marks_text(cost)
        );
        (hint, cost <= self.silver as f64)
    }
}

/// marketLaw.js `marketCatalogue()`: each material a buy order names, as (key, "Name (tier n)").
fn market_catalogue() -> Vec<(String, String)> {
    use dfo_trades::professions::materials as mat;
    static CAT: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    CAT.get_or_init(|| {
        let herbs = mat::PLANT_GROUPS
            .iter()
            .flat_map(|(g, _)| mat::plant_group_templates(g).iter().map(move |t| format!("{g}:{t}")));
        let keys = mat::mined_keys().into_iter().map(String::from).chain(mat::FOOD_KEYS.map(String::from)).chain(herbs);
        let mut all: Vec<_> = keys
            .filter(|k| !dfo_economy::market::UNYIELDED.contains(&k.as_str()))
            .filter_map(|k| mat::material(&k))
            .collect();
        let at = |f: &str| mat::MATERIAL_FAMILIES.iter().position(|(k, _)| *k == f).map_or(-1, |i| i as i64);
        all.sort_by(|a, b| at(a.family).cmp(&at(b.family)).then(a.tier.total_cmp(&b.tier)));
        all.into_iter()
            .map(|s| {
                let name = super::trade_rules::names::material_name(&s.key);
                (s.key, format!("{name} (tier {})", s.tier))
            })
            .collect()
    })
    .clone()
}

struct LiveBroker {
    purse: (i64, i64),
    turns_in: f64,
    offers: Vec<BrokerOffer>,
}

impl BrokerState for LiveBroker {
    fn offers(&self) -> Vec<BrokerOffer> {
        self.offers.clone()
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

struct LiveStart(StartModel);

impl StartState for LiveStart {
    fn model(&self) -> StartModel {
        self.0.clone()
    }
}

struct LiveBoards(Option<Value>);

impl BoardState for LiveBoards {
    // egBoardWindow.js egBoardView over accountEg.board's answer (asked by the Boards press)
    fn view(&self, tab: &str) -> BoardView {
        eg_board_view(self.0.as_ref(), tab)
    }
}

/// The board's town online: the exterior the player stands at, the level and the world's clock (classic minutes, the
/// character's own clock, else the view's minute of the day).
fn bounty_at(world: &NetWorld, rows: &PaneRows) -> Option<super::trade_rules::bounty::BoardAt> {
    let v = world.view();
    let Some(dfo_intent::Place::Exterior { px, py, location, .. }) = &v.place else { return None };
    let level = world.player().map_or(1.0, |p| f64::from(p.level.max(1)));
    Some(super::trade_rules::bounty::BoardAt {
        now: rows.own_minutes.unwrap_or(f64::from(v.minute)),
        level,
        px: i64::from(*px),
        py: i64::from(*py),
        town: location.clone(),
    })
}

/// regionHubs.js pickRegionHubs over MAPS.BSA's rows, then marketHubs.js marketHubsOf: `{ [region]: [x, y] }`.
// shortcut: no seats' book or world registry is on the client, so the provinces past the Bay have no hub of this
// client's (the witnesses' answer stands there); upgrade when the seats and worldPlaces reach dfo-app.
/// The region of a map pixel (maps.getRegionIndexAt), or None off the Bay's map or without its files.
/// worldModes.js currentHousesForSale over banking.js housesForSale: the town's buildings from BLOCKS, each priced
/// by its model's radius (houseMeshRadius, GetHousePrice). Cached by town and month.
// shortcut: `owned` (a deed or a player's home) and the quest sites are not asked; upgrade with the town answer's homes.
fn houses_here(region: &str, location: &str, month: f64) -> Vec<dfo_ui_desk::bank::PurchaseRow> {
    type Kept = Option<((String, String, i64), Vec<(f64, u32)>)>;
    static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(None);
    let key = (region.to_string(), location.to_string(), month as i64);
    let Ok(mut kept) = KEPT.lock() else { return Vec::new() };
    if kept.as_ref().map(|k| &k.0) != Some(&key) {
        *kept = Some((key, read_houses(region, location, month).unwrap_or_default()));
    }
    let rows = kept.as_ref().map_or(&[][..], |k| k.1.as_slice());
    rows.iter()
        .map(|&(price, model)| dfo_ui_desk::bank::PurchaseRow {
            text: dfo_ui_desk::bank::price_row("Price : %s gold", &(price as i64).to_string()),
            model: Some(model),
        })
        .collect()
}

fn read_houses(region: &str, location: &str, month: f64) -> Option<Vec<(f64, u32)>> {
    use dfo_assets::{arch3d::Arch3dFile, blocks::BlocksFile, maps::MapsFile};
    let (m, c, p) =
        (super::arena2_read("MAPS.BSA")?, super::arena2_read("CLIMATE.PAK")?, super::arena2_read("POLITIC.PAK")?);
    let maps = MapsFile::new(&m, &c, &p).ok()?;
    let r = maps.region_index(region)?;
    let reg = maps.region(r).ok()?;
    let loc = maps.location_in(&reg, r, reg.location_by_name(location)?).ok()?;
    let bb = super::arena2_read("BLOCKS.BSA")?;
    let blocks = BlocksFile::new(&bb).ok()?;
    let ab = super::arena2_read(Arch3dFile::FILENAME)?;
    let mut arch = Arch3dFile::new(&ab).ok()?;
    let e = &loc.exterior.exterior_data;
    let w = e.width as usize;
    let mut types = Vec::new();
    let mut models = Vec::new();
    for name in e.block_names.iter().take(w * e.height as usize) {
        let Some(rmb) = blocks.block_by_name(name).ok().and_then(|b| b.rmb_block) else { continue };
        for (j, b) in rmb.fld_header.building_data_list.iter().enumerate() {
            types.push(f64::from(b.building_type));
            // the building's own model: its sub-record's first exterior model (WD3: none, it stands nowhere)
            let model = rmb.sub_records.get(j).and_then(|s| s.exterior.block3d_object_records.first());
            models.push(model.map_or(0, |m| m.model_id_num.max(0) as u32));
        }
    }
    let mut radius =
        |id: u32| arch.record_index(id).and_then(|r| arch.mesh(r).ok()).map_or(0.0, |m| f64::from(m.radius));
    let radii: Vec<f64> = models.iter().map(|&id| if id == 0 { 0.0 } else { radius(id) }).collect();
    let stands = |i: usize| radii[i] > 0.0;
    let asks = dfo_economy::bank::SaleAsks { stands: Some(&stands), ..Default::default() };
    let map_id = f64::from(loc.map_table_data.map_id as u32);
    let sale = dfo_economy::bank::houses_for_sale(&types, map_id, month, &asks);
    Some(sale.into_iter().map(|i| (dfo_economy::bank::house_price(radii[i]), models[i])).collect())
}

fn port_town_at(x: i32, y: i32) -> bool {
    use dfo_rulesx::harbour_near::HarbourLookups;
    let reg =
        dfo_assets::arena2_path().and_then(|a| crate::online::town_book::Registry::read(std::path::Path::new(&a)));
    crate::online::harbour_rows::Harbour { reg, bake: crate::places::places_bake(), ..Default::default() }
        .is_port_town(i64::from(x), i64::from(y))
}

fn region_at(x: i32, y: i32) -> Option<i32> {
    static MAPS: std::sync::OnceLock<Option<dfo_assets::maps::MapsFile<'static>>> = std::sync::OnceLock::new();
    let maps = MAPS.get_or_init(|| {
        let (m, c, p) =
            (super::arena2_read("MAPS.BSA")?, super::arena2_read("CLIMATE.PAK")?, super::arena2_read("POLITIC.PAK")?);
        // read once for the run, so the files are kept for it
        let keep = |v: Vec<u8>| -> &'static [u8] { Box::leak(v.into_boxed_slice()) };
        dfo_assets::maps::MapsFile::new(keep(m), keep(c), keep(p)).ok()
    });
    // BAY-OWN: POLITIC.PAK covers the Bay's own 1000 x 500 map; past it the region is the province's theatre
    let in_bay = (0..1000).contains(&x) && (0..500).contains(&y);
    maps.as_ref().filter(|_| in_bay).map(|m| m.region_index_at(x, y))
}

fn market_hubs() -> &'static Value {
    static HUBS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    HUBS.get_or_init(|| {
        let read = || -> Option<Value> {
            let (m, c, p) = (
                super::arena2_read("MAPS.BSA")?,
                super::arena2_read("CLIMATE.PAK")?,
                super::arena2_read("POLITIC.PAK")?,
            );
            let maps = dfo_assets::maps::MapsFile::new(&m, &c, &p).ok()?;
            let rows = dfo_scene::build::all_locations(&maps);
            let locs: Vec<Value> = rows.iter().filter_map(|l| serde_json::to_value(l).ok()).collect();
            let name = |r: i64| dfo_realm::region::hubs::region_name_of(r);
            let hubs = dfo_realm::region::hubs::pick_region_hubs(&locs, &name, &|_| true);
            // the provinces past the Bay: the seats' crowns and the registry's places, off the places bake
            let bake = dfo_scene::places::PlacesBake::load_default().ok();
            let (seats, places) = bake.map(|b| province_seats(&b, &rows)).unzip();
            Some(dfo_realm::region::market::market_hubs_of(Some(&hubs), seats.as_ref(), places.as_deref()))
        };
        read().unwrap_or_else(|| serde_json::json!({}))
    })
}

/// src/world/tamrielCapitals.js CAPITALS' `province`, by the capital's key.
const CAPITAL_PROVINCES: [(&str, &str); 7] = [
    ("imperial-city", "Imperial"),
    ("solitude", "Skyrim"),
    ("mournhold", "Morrowind"),
    ("alinor", "Sumurset"),
    ("falinesti", "Valenwood"),
    ("torval", "Elsweyr"),
    ("helstrom", "BlackMarsh"),
];

/// A province key's region (tamrielPlacesHost.js regionOfProvince: its theatre's, PROVINCE_OF_ID's numbering).
fn region_of_province(key: &str) -> Option<f64> {
    let t = dfo_terrain::tamriel_land::PROVINCE_OF_ID.iter().position(|p| *p == key).filter(|t| *t > 0)?;
    Some(dfo_travel::world::region_of_theatre(t as i64) as f64)
}

/// The seats' book and the registry's rows past the Bay as marketHubs.js provinceHubOf reads them: each standing
/// capital a crown seat at its centre (townSeats.js tamrielSeatsOf + replaceSeats over tamrielPlacesHost.js
/// seatPlaces), and each Arena place a row `{mapId, px, py, type, region, blocks}` (worldPlaces' row of
/// pastBayRows.js pastBayPlaceRows, its blocks its template's grid).
// shortcut: the seats are the crowns alone (a palace never outranks a crown, and provinceHubOf reads a crown only),
// a place's region is its province's theatre, not the pixel's (maps.getRegionIndexAt), and the capitals' slices are not
// rows (a crown answers first); upgrade when the client keeps the seats' book and the registry online.
fn province_seats(
    bake: &dfo_scene::places::PlacesBake,
    rows: &[dfo_assets::maps::Location],
) -> (dfo_realm::region::market::SeatsBook, Vec<Value>) {
    let mut seats = dfo_realm::region::market::SeatsBook { version: Some(0.0), ..Default::default() };
    for (k, pin) in bake.capitals.iter().enumerate() {
        let Some(pin) = pin else { continue };
        let province = CAPITAL_PROVINCES.iter().find(|c| c.0 == pin.key).map(|c| c.1);
        let Some(region) = province.and_then(region_of_province) else { continue };
        let key = f64::from(dfo_rulesg::past_bay_rows::capital_place_id(k as f64, 0.0));
        if seats.powers.iter().any(|p| p.0 == region) {
            continue;
        }
        seats.powers.push((region, key));
        seats
            .by_map_id
            .push((key, serde_json::json!({ "tier": "crown", "region": region, "pixel": [pin.px, pin.py] })));
    }
    let templates = dfo_scene::places::Templates::new(rows);
    let places = bake
        .arena
        .iter()
        .filter_map(|p| {
            let region = region_of_province(&p.province)?;
            let kind = dfo_rulesg::past_bay_rows::arena_kind_type(&p.kind)?;
            let t = templates.arena_template(p)?;
            let e = &t.exterior.exterior_data;
            Some(serde_json::json!({
                "mapId": dfo_scene::places::arena_place_id(p),
                "px": p.bx, "py": p.by, "type": kind, "region": region,
                "blocks": f64::from(e.width) * f64::from(e.height),
            }))
        })
        .collect();
    (seats, places)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daggerfall_sells_priced_houses() {
        if arena2_missing() {
            return eprintln!("skipped: no ARENA2");
        }
        let rows = houses_here("Daggerfall", "Daggerfall", 0.0);
        assert!(!rows.is_empty(), "Daggerfall's market has houses");
        assert!(rows.iter().all(|r| r.model.is_some_and(|m| m > 0) && !r.text.contains(": 0 ")));
        assert_eq!(rows.len(), houses_here("Daggerfall", "Daggerfall", 0.0).len(), "the month's list is kept");
    }

    fn arena2_missing() -> bool {
        super::super::arena2_read("MAPS.BSA").is_none()
    }
}
