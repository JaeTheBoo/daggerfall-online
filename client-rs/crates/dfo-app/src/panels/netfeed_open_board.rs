//! The Notice board and its Seat tab online: the town the player stands in (world.js openNoticeBoard's `town`, its
//! region and `seatHere(town.mapId)`), and the board's model (src/ui/noticeWindow.js createNoticeWindow's state: the
//! board read, the writs read, `me`, `word`, `stale`) and the seat tab's (src/ui/seatTab.js createSeatTab's `data`,
//! `error`, `loading`) from the account answers the net world kept ([`dfo_net::ui::inbound_open::OpenBook`]).
//! The reads are asked when the window opens (client.rs `open_doors_step`).

use std::cell::RefCell;

use dfo_assets::maps::{MapsFile, REGION_NAMES};
use dfo_intent::{Place, WorldSource};
use dfo_net::intent::NetWorld;
use dfo_net::ui::inbound_open::Town;
use dfo_ui_social::notices::{
    BoardRead, Card, GuildBoard, GuildBoardEmpty, Me, Note, NotesRead, NoticeState, Poster, Seal, WorkRead, Writ,
};
use dfo_ui_social::seat::{Pledge, Seat, SeatData, SeatLine, SeatMine, SeatRead, SeatState, Standing};
use serde_json::Value;

use super::Feed;

thread_local! {
    /// MAPS.BSA, read once (None: no ARENA2 here).
    static MAPS: RefCell<Option<Option<[Vec<u8>; 3]>>> = const { RefCell::new(None) };
}

/// The location's map id and its seat (seatOfLocation, systems/town/townSeats.js), by its region and name.
fn town_of(region: &str, location: &str) -> Town {
    let names = (region.to_string(), location.to_string());
    let r = REGION_NAMES.iter().position(|n| *n == region);
    let mut t = Town { names, region: r.map(|r| r as i64), ..Town::default() };
    MAPS.with(|m| {
        let mut m = m.borrow_mut();
        let bytes = m.get_or_insert_with(|| crate::places::maps_bytes(&dfo_assets::arena2_path()?).ok());
        let Some([a, b, c]) = bytes.as_ref() else { return };
        let Ok(maps) = MapsFile::new(a, b, c) else { return };
        let Some(ri) = maps.region_index(region) else { return };
        let Ok(reg) = maps.region(ri) else { return };
        let Some(li) = reg.location_by_name(location) else { return };
        let Ok(loc) = maps.location_in(&reg, ri, li) else { return };
        t.map_id = Some(loc.map_table_data.map_id as i64);
        let v = serde_json::to_value(&loc).unwrap_or(Value::Null);
        let name_of = |r: i64| dfo_rulesd::systems::town::seats::default_region_name(r);
        // world.js townSeats' isHub: regionHubs.byMapId (regionHubs.js pickRegionHubs) over the region's own rows; one
        // region's rows decide its hub, so only this region's are read
        let rows: Vec<Value> = (0..reg.location_count as usize)
            .filter_map(|i| maps.location_in(&reg, ri, i).ok())
            .filter_map(|l| serde_json::to_value(&l).ok())
            .collect();
        let hubs =
            dfo_realm::region::hubs::pick_region_hubs(&rows, &dfo_realm::region::hubs::region_name_of, &|_| true);
        let is_hub = |k: u32| hubs.by_map_id.iter().any(|(m, _)| *m == k);
        t.seat = dfo_rulesd::systems::town::seats::seat_of_location(&v, &name_of, &is_hub);
    });
    t
}

/// Once a frame online: the town looked up when the player moves to another, the books the board's presses read
/// set, and the board's and the seat's windows fed.
pub fn fill_board(feed: &mut Feed, world: &mut NetWorld, items: Vec<Value>) {
    let here = match world.view().place.clone() {
        Some(Place::Exterior { region, location, .. }) if !location.is_empty() => Some((region, location)),
        // the net world's street names no town: MAPS's row on the pixel does (townPanelHost.js panelTownOf)
        Some(Place::Exterior { px, py, .. }) => maps_names(px, py),
        // a building's room keeps the street's town
        Some(Place::Interior { .. }) => world.open.town.as_ref().map(|t| t.names.clone()),
        _ => None,
    };
    let Some((region, location)) = here else {
        world.open.town = None;
        feed.notice = None;
        feed.seat = None;
        return;
    };
    if world.open.town.as_ref().map(|t| &t.names) != Some(&(region.clone(), location.clone())) {
        world.open.town = Some(town_of(&region, &location));
        (world.open.board, world.open.writs, world.open.standings, world.open.word) = (None, None, None, None);
        (world.open.forts, world.open.gifts, world.open.guild_board) = (None, None, None);
        world.open.seen_open = None;
    }
    let Some(town) = world.open.town.clone() else { return };
    let b = &mut world.books.social;
    b.board_map = town.map_id;
    b.region = town.region;
    b.seat_key = town.seat.as_ref().and_then(|s| s["key"].as_i64());
    b.seat_region = town.seat.as_ref().and_then(|s| s["region"].as_i64());
    let notes = world.open.board.as_ref().and_then(|r| r.as_ref().ok()).and_then(|d| d["notes"].as_array());
    for n in notes.into_iter().flatten() {
        if let Some(id) = n["id"].as_str() {
            b.notes.insert(format!("note:{id}"), id.to_string());
        }
    }
    let gnotes = world.open.guild_board.as_ref().and_then(|r| r.as_ref().ok()).and_then(|d| d["notes"].as_array());
    for n in gnotes.into_iter().flatten() {
        if let Some(id) = n["id"].as_str() {
            b.notes.insert(format!("gnote:{id}"), id.to_string());
        }
    }
    let mine = world.open.standings.as_ref().and_then(|r| r.as_ref().ok()).map(|d| d["mine"].clone());
    b.seat_tribute_room = mine.as_ref().and_then(|m| m["tributeRoom"].as_i64());
    if town.map_id.is_none() {
        feed.notice = None;
        feed.seat = None;
        return;
    }
    // noticeWindow.js load: `seenAtOpen = book.seenAt(map)`, then `book.markSeen(map)` (noticeBook.js: the newest `at`)
    // CLIENT-DECIDES: the marks are kept in the config folder's notice_seen.json, as the JS keeps them in the page's storage
    let path = crate::store::config_dir().map(|d| d.join("notice_seen.json"));
    if world.open.seen_at.is_empty() {
        let kept = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
        let kept: std::collections::HashMap<String, f64> =
            kept.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        world.open.seen_at.extend(kept.into_iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))));
    }
    let map = town.map_id.unwrap_or(0);
    let data = world.open.board.as_ref().and_then(|r| r.as_ref().ok());
    if let (Some(d), None) = (data, world.open.seen_open) {
        world.open.seen_open = Some(world.open.seen_at.get(&map).copied());
        let ats = ["notices", "notes"].into_iter().filter_map(|k| d[k].as_array()).flatten();
        let newest = ats.filter_map(|x| x["at"].as_f64()).fold(0.0, f64::max);
        world.open.seen_at.insert(map, newest);
        let out: std::collections::HashMap<String, f64> =
            world.open.seen_at.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        if let (Some(p), Ok(text)) = (path.as_ref(), serde_json::to_string(&out)) {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, text);
        }
    }
    // the boards' times are the service's wall clock, seconds
    let now_s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    feed.notice = Some(Box::new(NetNotice {
        town: location.clone(),
        region_name: region.clone(),
        board: world.open.board.clone(),
        writs: world.open.writs.clone(),
        word: world.open.word.clone(),
        seat: town.seat.is_some(),
        now_s,
        seen_at: world.open.seen_open.flatten(),
        items,
        lines: world.open.lines.clone(),
        guild_board: world.open.guild_board.clone(),
        // CLIENT-DECIDES: online the bounty board stands in every town (world.js bountyHost)
        bounty: true,
        rumour: world.open.rumour.clone(),
        gate: world.open.gate_card.clone(),
        sd: world.open.sd_card.clone(),
    }));
    let ok = |r: &Option<Result<Value, String>>| r.as_ref().and_then(|r| r.as_ref().ok()).cloned();
    let (forts, gifts) = (ok(&world.open.forts), ok(&world.open.gifts));
    let data = ok(&world.open.standings);
    let b = &mut world.books.social;
    let (mut orders, mut chronicle) = (Vec::new(), Vec::new());
    if let (Some(seat), Some(d)) = (town.seat.as_ref(), data.as_ref()) {
        use crate::panels::seat_open::{orders as orders_of, Typed};
        let o = &mut world.open;
        let [day, hour, aside] = o.seat_more;
        let mut typed = Typed {
            tithe: o.seat_tithe,
            edict: o.seat_edict.clone(),
            day: day.map(|d| d as usize),
            hour: hour.map(|h| h as usize),
            aside,
            gift_counts: o.seat_gifts.clone(),
            giving: giving(&world.prof.book),
            ..Typed::default()
        };
        // a stepper press: which field its line holds, then the lines read again with it applied
        if let Some((i, dir)) = o.seat_step.take() {
            let mut scratch = b.draft.clone();
            let mut laid = typed.clone();
            orders_of(seat, d, forts.as_ref(), gifts.as_ref(), &mut scratch, &mut laid);
            typed.step_on = laid.fields.get(i).copied().flatten();
            typed.dir = dir;
        }
        let pairs = orders_of(seat, d, forts.as_ref(), gifts.as_ref(), &mut b.draft, &mut typed);
        (o.seat_tithe, o.seat_edict) = (typed.tithe, typed.edict);
        o.seat_gifts = std::mem::take(&mut typed.gift_counts);
        o.seat_more = [typed.day.map(|d| d as i64), typed.hour.map(|h| h as i64), typed.aside];
        b.seat_orders = pairs.iter().map(|(_, n)| n.clone()).collect();
        orders = pairs.into_iter().map(|(l, _)| l).collect();
        chronicle = crate::panels::seat_open::chronicle(seat, d);
        b.seat_tithe_cap = Some(dfo_seats::seat_law::seat_tithe_cap(Some(seat)) as i64);
    }
    feed.seat = town.seat.clone().map(|seat| {
        Box::new(NetSeat { seat, standings: world.open.standings.clone(), now_s, orders, chronicle })
            as Box<dyn SeatState>
    });
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// noticeWindow.js noticeCards: a note's or a notice's card.
/// `seen`: the board's seen mark when the window opened (noticeWindow.js seenAtOpen).
fn card(n: &Value, notice: bool, seen: Option<f64>) -> Card {
    let id = s(&n["id"]);
    let guild = n["guild"].as_object().map(|g| (s(&g["tag"].clone()), s(&g["name"].clone())));
    let note = (!notice).then(|| Note {
        id: id.clone(),
        button: n["button"].as_str().map(str::to_string),
        guild: guild.clone(),
        title: n["title"].as_str().map(str::to_string),
        mine: n["mine"].as_bool().unwrap_or(false),
        hidden: n["hidden"].as_bool().unwrap_or(false),
        reports: n["reports"].as_u64().unwrap_or(0) as u32,
    });
    Card {
        key: format!("{}:{id}", if notice { "notice" } else { "note" }),
        seal: if notice {
            Seal::Server
        } else if guild.is_some() {
            Seal::Guild
        } else {
            Seal::Player
        },
        subject: s(&n["subject"]),
        body: s(&n["body"]),
        from: n["from"].as_str().map(str::to_string),
        expires_at: n["expiresAt"].as_f64(),
        // boardLaw.js noteIsNew
        is_new: n["at"].as_f64().is_some_and(|at| seen.is_none_or(|s| at > s)),
        note,
        notice,
        line: false,
    }
}

/// createNoticeWindow's state online.
struct NetNotice {
    town: String,
    region_name: String,
    board: Option<Result<Value, String>>,
    writs: Option<Result<Value, String>>,
    word: Option<(bool, String)>,
    seat: bool,
    now_s: f64,
    /// The seen mark the board had when it was read this visit (noticeWindow.js seenAtOpen).
    seen_at: Option<f64>,
    /// The pack's records (craftWritHost.js `player().items`).
    items: Vec<Value>,
    /// questlineOffers.js board: the lines on offer here, `(id, title, giver, letter)`.
    lines: Vec<(String, String, String, String)>,
    /// The reader's guild board (`accountBoard.guildRead`), None while it is read.
    guild_board: Option<Result<Value, String>>,
    /// The town's rumour rows and the gate's card (world.js townPanel news, noticeGateCard).
    rumour: Vec<String>,
    gate: Option<(String, String)>,
    /// The Super dungeon's card (world.js noticeSdCard).
    sd: Option<(String, String)>,
    /// Whether a bounty board stands in the town (townPanelHost.js `host.bounty()`).
    bounty: bool,
}

impl NetNotice {
    fn data(&self) -> Option<&Value> {
        self.board.as_ref()?.as_ref().ok()
    }
}

impl NoticeState for NetNotice {
    fn town(&self) -> String {
        self.town.clone()
    }
    fn board(&self) -> BoardRead {
        let list = |k: &str, notice: bool| -> Vec<Card> {
            self.data()
                .and_then(|d| d[k].as_array())
                .map(|a| a.iter().map(|n| card(n, notice, self.seen_at)).collect())
                .unwrap_or_default()
        };
        BoardRead {
            town: self.town.clone(),
            notices: list("notices", true),
            notes: self.data().map(|_| list("notes", false)),
            bounty_line: self.bounty,
            rumour: self.rumour.clone(),
            gate: self.gate.clone(),
            sd: self.sd.clone(),
        }
    }
    // noticeWindow.js boardBody's Help wanted: each line on offer, under the town's seal, taken with Take it
    // the card is the giver's letter (firstLetterTokens, letterText) from the giver (`from: l.giver`)
    fn questlines(&self) -> Vec<Card> {
        self.lines
            .iter()
            .map(|(id, title, giver, text)| Card {
                key: format!("ql:{id}"),
                seal: Seal::Town,
                subject: title.clone(),
                body: text.clone(),
                from: Some(giver.clone()).filter(|g| !g.is_empty()),
                line: true,
                ..Card::default()
            })
            .collect()
    }
    // noticeWindow.js recruitPosters: the town's recruitment notes that still recruit
    fn posters(&self) -> Vec<Poster> {
        let notes = self.data().and_then(|d| d["notes"].as_array());
        notes
            .into_iter()
            .flatten()
            .filter(|n| n["button"] == "guild" && n["guild"].is_object())
            .map(|n| Poster {
                card: card(n, false, self.seen_at),
                tag: s(&n["guild"]["tag"]),
                name: s(&n["guild"]["name"]),
            })
            .collect()
    }
    // noticeWindow.js guildsBody: the reader's guild's notes, or why there are none
    fn guild_board(&self) -> Option<Result<GuildBoard, GuildBoardEmpty>> {
        Some(match self.guild_board.as_ref()? {
            Err(e) if e == "no-guild" => Err(GuildBoardEmpty::NoGuild),
            Err(e) if matches!(e.as_str(), "board-closed" | "no-session" | "auth") => Err(GuildBoardEmpty::Shut),
            Err(_) => Err(GuildBoardEmpty::Slow),
            Ok(d) => {
                let g = &d["guild"];
                let notes: Vec<Card> = d["notes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|n| {
                        let mut c = card(n, false, self.seen_at);
                        (c.key, c.seal) = (format!("gnote:{}", s(&n["id"])), Seal::Guild);
                        c
                    })
                    .collect();
                if notes.is_empty() {
                    let name = g["name"].as_str().unwrap_or("your guild").to_string();
                    return Some(Err(GuildBoardEmpty::None(name)));
                }
                Ok(GuildBoard { tag: s(&g["tag"]), name: s(&g["name"]), notes, me: self.me() })
            }
        })
    }
    fn notes_read(&self) -> NotesRead {
        match &self.board {
            None => NotesRead::Reading,
            Some(Ok(_)) => NotesRead::Read,
            // AUDIT 28 N11: a board closed to this account says so
            Some(Err(e)) if matches!(e.as_str(), "board-closed" | "no-session" | "auth") => NotesRead::Closed,
            Some(Err(_)) => NotesRead::Slow,
        }
    }
    fn me(&self) -> Me {
        // noticeWindow.js me(): `board?.me ?? { canPin: false, live: 0, max: 3 }`
        let m = self.data().map(|d| &d["me"]);
        let b = |k: &str| m.and_then(|m| m[k].as_bool()).unwrap_or(false);
        let n = |k: &str, d: u64| m.and_then(|m| m[k].as_u64()).unwrap_or(d) as u32;
        Me {
            can_pin: b("canPin"),
            live: n("live", 0),
            max: n("max", 3),
            developer: b("developer"),
            moderator: b("moderator"),
            // CLIENT-DECIDES: a reader who may pin is registered; the guest's word is the service's refusal otherwise
            registered: b("canPin") || b("registered"),
        }
    }
    fn shown(&self) -> [bool; 5] {
        // work, market, vendors, guilds, seat
        // shortcut: Work and Market show wherever the region is known (the JS asks profBook.open); Guilds waits on
        // its window (the guild board read). Vendors: noticeWindow.js `vendorHost` stands online (vendorTab.js, the
        // Vendors screen in panels/vendor_tab.rs, pkg-panels-trade)
        let work = !matches!(&self.writs, Some(Err(e)) if e == "prof-closed");
        [work, true, true, true, self.seat] // pkg-panels-trade
    }
    fn work(&self) -> Option<WorkRead> {
        let mut w = WorkRead { region: self.region_name.clone(), max: 3, ..WorkRead::default() };
        match &self.writs {
            None => {}
            Some(Err(_)) => w.writs = Some(Err(false)),
            Some(Ok(d)) => {
                let today = &d["today"];
                w.filled = today["filled"].as_u64().unwrap_or(0) as u32;
                w.max = today["max"].as_u64().unwrap_or(3) as u32;
                let list = d["writs"].as_array().map(|a| a.iter().map(writ).collect()).unwrap_or_default();
                w.writs = Some(Ok(list));
                // noticeWindow.js craftNode: writs.crafts' writs and their day
                let crafts = &d["crafts"];
                let day = |k: &str, or: u64| crafts["today"][k].as_u64().unwrap_or(or) as u32;
                w.crafts_today = (day("filled", 0), day("max", 3));
                let full = w.crafts_today.0 >= w.crafts_today.1;
                w.crafts = crafts["writs"]
                    .as_array()
                    .map(|a| a.iter().map(|c| craft(c, full, self.now_s, &self.items)).collect())
                    .unwrap_or_default();
            }
        }
        Some(w)
    }
    fn word(&self) -> Option<(bool, String)> {
        self.word.clone()
    }
    fn now_s(&self) -> f64 {
        self.now_s
    }
}

/// A writ's row (noticeWindow.js writNode's reads).
fn writ(w: &Value) -> Writ {
    let n = |k: &str| w[k].as_u64().unwrap_or(0);
    Writ {
        kind: w["kind"].as_str().unwrap_or("court").to_string(),
        poster: w["faction"].as_str().map(str::to_string),
        qty: n("qty") as u32,
        // shortcut: the material's key stands for materialCountLabel's name
        goods: s(&w["material"]),
        pay: n("pay"),
        renown: n("renown"),
        earns_merit: w["merit"].as_bool().unwrap_or(false),
        state: w["state"].as_str().unwrap_or("open").to_string(),
        expires_at: w["expiresAt"].as_f64().unwrap_or(0.0),
        ..Writ::default()
    }
}

/// craftWritLaw.js craftProductOf over the catalogues: the potions (alchemyLaw POTIONS), the dishes (recipeLaw DISHES)
/// and the Repair Kits (RECIPES' `kit` products), each with its asking guild (CRAFT_GUILDS); the guilds' names
/// (npcChapterLaw.js hallPosterName) and the tracks' (professionLaw.js professionName).
// shortcut: every potion and kit is listed (WRIT_POTIONS' brewFirstPays and WRIT_KITS' UNYIELDED / EMBER_MADE sifts are
// not run), and a product's cost is not read: only its name, kind, tier and guild show. Upgrade when the writ's pay is
// priced on the client.
pub fn craft_book() -> &'static dfo_economy::craft_writ::CraftBook {
    use dfo_economy::craft_writ::{CraftBook, CraftProduct};
    static BOOK: std::sync::OnceLock<CraftBook> = std::sync::OnceLock::new();
    BOOK.get_or_init(|| {
        // guildFactions.js GUILD_FACTION_IDS / DIVINES
        let (fighters, mages, mara, stendarr) = (41.0, 40.0, 24.0, 33.0);
        let mut book = CraftBook::default();
        let mut put = |p: CraftProduct| _ = book.products.insert(p.key.clone(), p);
        for p in dfo_magic::alchemy::potions() {
            let faction = match p.id.as_str() {
                "healing" | "healTrue" | "cureDisease" | "curePoison" | "purification" => stendarr,
                "orcStrength" | "stamina" => fighters,
                _ => mages,
            };
            let (key, id, name) = (format!("potion:{}", p.id), p.id.clone(), p.name.clone());
            let potion_key = Some(f64::from(p.key));
            put(CraftProduct { key, kind: "potion".into(), id, name, tier: p.tier as f64, faction, potion_key });
        }
        for (i, (id, _, name, _)) in dfo_trades::professions::items::DISHES.iter().enumerate() {
            let faction = if matches!(*id, "stew" | "supper") { fighters } else { mara };
            let (key, tier) = (format!("dish:{id}"), [1.0, 1.0, 2.0, 6.0][i]);
            let (id, name) = (id.to_string(), name.to_string());
            put(CraftProduct { key, kind: "dish".into(), id, name, tier, faction, potion_key: None });
        }
        let str_of = |r: &Value, k: &str| r[k].as_str().unwrap_or_default().to_string();
        for r in dfo_rulesd::net::recipe_law::recipes() {
            if r["product"] == "kit" {
                let (key, name, tier) = (str_of(r, "id"), str_of(r, "name"), r["tier"].as_f64().unwrap_or(1.0));
                let id = key.clone();
                put(CraftProduct { key, kind: "kit".into(), id, name, tier, faction: fighters, potion_key: None });
            }
        }
        book.dish_recipes = dfo_rulesd::net::recipe_law::recipes()
            .iter()
            .filter(|r| r["kind"] == "dish")
            .map(|r| str_of(r, "id"))
            .collect();
        for f in [fighters, mages, mara, stendarr] {
            if let Some(n) = dfo_events::board::chapter::hall_poster_name(f) {
                book.guild_names.insert(f as i64, n.to_string());
            }
        }
        for p in dfo_trades::professions::law::PROFESSIONS.iter() {
            book.track_names.insert(p.id.to_string(), dfo_trades::professions::law::profession_name(p.id).to_string());
        }
        book
    })
}

/// A crafting writ's card (noticeWindow.js craftNode, craftWritLaw.js craftNeedText / craftMadeText / craftPayText),
/// and craftWritHost.js held over the pack: its goods there, what the service counts as the character's own, and
/// whether they cover the count (Deliver greys with craftShortText's reason).
fn craft(c: &Value, full: bool, now_s: f64, items: &[Value]) -> dfo_ui_social::notices::CraftCard {
    use dfo_economy::craft_writ::{held_text, short_text};
    let book = craft_book();
    let f = |k: &str| c[k].as_f64().unwrap_or(0.0);
    let product = c["product"].as_str().unwrap_or("").to_string();
    let shown = dfo_economy::craft_writ::WritShown {
        product: product.clone(),
        kind: c["kind"].as_str().unwrap_or("").to_string(),
        qty: f("qty"),
        pay: f("pay"),
        xp: f("xp"),
        renown: f("renown"),
        faction: f("faction"),
        track: c["track"].as_str().unwrap_or("").to_string(),
    };
    let state = c["state"].as_str().unwrap_or("open");
    // craftWritHost.js held: a potion's bottles in the pack and its witnessed brews; a dish's or kit's own pieces
    // (`w.pieces`, the service's list) in the pack
    let pack = book.craft_goods_held(items, &product);
    let (made, ready) = if shown.kind == "potion" {
        let made = f("brewed").max(0.0);
        (made, pack >= shown.qty && made >= shown.qty)
    } else {
        let own: Vec<&str> =
            c["pieces"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let mine =
            |it: &&Value| it["provenance"].as_str().is_some_and(|p| own.contains(&p)) && book.piece_of(it, &product);
        let made = items.iter().filter(mine).count() as f64;
        (made, made >= shown.qty)
    };
    let why = match (ready, full) {
        (false, _) => Some(short_text(&shown.kind, shown.qty, pack, made)),
        (true, true) => Some("You have filled today's crafting writs".to_string()),
        _ => None,
    };
    dfo_ui_social::notices::CraftCard {
        id: c["id"].as_str().unwrap_or("").to_string(),
        need: book.need_text(&product, shown.qty, shown.faction),
        made: book.made_text(&product).to_string(),
        pay: book.pay_text(&shown),
        left: match state {
            "mine" => "Filled by you".into(),
            _ => dfo_ui_social::notices::time_left_text(f("expiresAt"), now_s),
        },
        open: state == "open",
        held: (state == "open").then(|| held_text(&shown.kind, pack, made)),
        why: (state == "open").then_some(why).flatten(),
    }
}

/// seatTab host.giving: each gift material's spendable Stores (storesHeld: own and bought) and the bag's counted units
/// (the carried count's own and bought, bagLaw.js carriedUsable).
// shortcut: the bag is the carried record, not checked against the pack's items; upgrade with the ProfHost's carryHeld.
fn giving(book: &dfo_trades::professions::book::ProfBook) -> std::collections::HashMap<String, (f64, f64)> {
    dfo_seats::gift::gift_materials("camp")
        .into_iter()
        .map(|k| {
            let c = dfo_trades::professions::ground::clamp_carried(&book.carried(k), 1e9);
            (k.to_string(), (book.stores_held(k), c.own + c.bought))
        })
        .collect()
}

/// createSeatTab's state online: the seat, and the standings' answer (`data`, `error`; none yet: loading).
struct NetSeat {
    seat: Value,
    standings: Option<Result<Value, String>>,
    now_s: f64,
    /// seat_open::orders' lines (their presses are the social books' `seat_orders`).
    orders: Vec<SeatLine>,
    chronicle: Vec<String>,
}

impl NetSeat {
    fn data(&self) -> Option<&Value> {
        self.standings.as_ref()?.as_ref().ok()
    }
}

impl SeatState for NetSeat {
    fn seat(&self) -> Seat {
        Seat {
            key: self.seat["key"].as_i64().unwrap_or(0),
            name: s(&self.seat["name"]),
            region: self.seat["region"].as_i64().unwrap_or(0),
        }
    }
    fn read(&self) -> SeatRead {
        match &self.standings {
            None => SeatRead::Reading,
            Some(Err(e)) => {
                // townSeatBook.js SHUT: the seats not open to this account are said, never retried
                let shut = matches!(e.as_str(), "seats-closed" | "no-session" | "auth");
                let text = if shut { dfo_ui_social::seat::SHUT } else { dfo_ui_social::seat::SLOW };
                SeatRead::Failed { text: text.into(), retry: !shut }
            }
            Some(Ok(d)) => {
                let m = &d["mine"];
                let rank = m["rank"].as_f64().unwrap_or(f64::NAN);
                let mine = m.is_object().then(|| SeatMine {
                    may_pledge: dfo_seats::seat_law::seat_may(rank, "pledge"),
                    may_tribute: dfo_seats::seat_law::seat_may(rank, "tribute"),
                    pledges: m["pledges"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .map(|p| Pledge {
                                    region: p["region"].as_i64().unwrap_or(-1),
                                    key: p["key"].as_i64().unwrap_or(0),
                                    held: p["held"].as_bool().unwrap_or(false),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    seasoned: m["seasoned"].as_bool().unwrap_or(true),
                    bound_elsewhere: m["boundElsewhere"].as_bool().unwrap_or(false),
                    tribute_room: m["tributeRoom"].as_i64().unwrap_or(0),
                });
                SeatRead::Data(SeatData {
                    phase: s(&d["phase"]),
                    reckoning_at: d["reckoningAt"].as_f64(),
                    turning_at: d["turningAt"].as_f64(),
                    mine,
                })
            }
        }
    }
    fn now_s(&self) -> f64 {
        self.now_s
    }
    fn name_of(&self, key: i64) -> Option<String> {
        (self.seat["key"].as_i64() == Some(key)).then(|| s(&self.seat["name"]))
    }
    fn charter(&self) -> Vec<String> {
        let holder = self.data().map(|d| &d["holder"]["guild"]).filter(|h| h.is_object());
        let mut out = vec![dfo_seats::seat_law::seat_info_line(&self.seat, holder)];
        out.extend(dfo_seats::seat_law::seat_rule_line(&self.seat, holder));
        out
    }
    fn guide(&self) -> Vec<(String, String)> {
        crate::panels::seat_open::seat_guide(&self.seat)
    }
    fn glossary(&self) -> Vec<(String, String)> {
        crate::panels::seat_open::seat_words(&self.seat)
    }
    fn week(&self) -> Vec<String> {
        let Some(d) = self.data() else { return vec![] };
        let at = |k: &str| d[k].as_f64().unwrap_or(f64::NAN);
        vec![dfo_seats::seat_law::seat_week_line(
            d["phase"].as_str().unwrap_or(""),
            at("reckoningAt"),
            at("turningAt"),
            self.now_s,
        )]
    }
    fn battle(&self) -> Vec<SeatLine> {
        let line = self.data().and_then(|d| dfo_seats::seat_law::seat_battle_line(d.get("battle")));
        line.map(|text| SeatLine { text, button: None, step: None }).into_iter().collect()
    }
    fn standings(&self) -> Vec<Standing> {
        let Some(d) = self.data() else { return vec![] };
        let mine = d["mine"]["guild"].clone();
        let rows = d["standings"].as_array().cloned().unwrap_or_default();
        rows.iter()
            .enumerate()
            .map(|(i, r)| Standing {
                line: dfo_seats::seat_law::seat_standing_line(r, i),
                share: crate::panels::seat_open::bar_share(&self.seat, d, r),
                mine: !mine.is_null() && r["guild"]["id"] == mine,
            })
            .collect()
    }
    fn standings_notes(&self) -> Vec<String> {
        let Some(d) = self.data() else { return vec![] };
        let mut out = Vec::new();
        if d["standings"].as_array().is_none_or(Vec::is_empty) {
            out.push(dfo_seats::seat_law::seat_no_standings_line(&self.seat));
        }
        out.push(dfo_seats::seat_law::seat_claim_line(&self.seat, d["defence"].as_f64()));
        out
    }
    fn mine_lines(&self) -> Vec<SeatLine> {
        let mine = self.data().map(|d| &d["mine"]).filter(|m| m.is_object());
        let name = |k: &Value| (k == &self.seat["key"]).then(|| s(&self.seat["name"]));
        dfo_seats::seat_law::seat_mine_lines(&self.seat, mine, name)
            .into_iter()
            .map(|text| SeatLine { text, button: None, step: None })
            .collect()
    }
    fn orders(&self) -> Vec<SeatLine> {
        self.orders.clone()
    }
    // seatTab.js: the holder's Guildmaster gives the Charter up
    fn may_relinquish(&self) -> bool {
        let Some(d) = self.data() else { return false };
        let holder = &d["holder"]["guild"];
        holder.is_object()
            && d["mine"]["guild"] == holder["id"]
            && d["mine"]["rank"].as_f64() == Some(dfo_seats::castle::GUILD_RANK_MASTER)
    }
    fn chronicle(&self) -> Vec<String> {
        self.chronicle.clone()
    }
    fn can_read_records(&self) -> bool {
        self.data().is_some()
    }
}

/// MAPS.BSA's region and place names on world pixel `(px, py)`, read once from ARENA2.
// BAY-OWN: MAPS.BSA's rows are the Bay's own data; a town past the Bay names none here, as the town panel's index
fn maps_names(px: i32, py: i32) -> Option<(String, String)> {
    use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile, REGION_NAMES};
    use dfo_travel::world::world_pixel_key;
    use std::collections::HashMap;
    static AT: std::sync::OnceLock<HashMap<i64, (String, String)>> = std::sync::OnceLock::new();
    let at = AT.get_or_init(|| {
        let mut at = HashMap::new();
        let Some(bytes) = dfo_assets::arena2_path().and_then(|a| crate::places::maps_bytes(&a).ok()) else { return at };
        let [m, c, p] = &bytes;
        let Ok(maps) = MapsFile::new(m, c, p) else { return at };
        for r in 0..maps.region_count() {
            let (Ok(reg), Some(rn)) = (maps.region(r), REGION_NAMES.get(r)) else { continue };
            for (e, name) in reg.map_table.iter().zip(&reg.map_names) {
                let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                at.entry(world_pixel_key(i64::from(x), i64::from(y))).or_insert_with(|| (rn.to_string(), name.clone()));
            }
        }
        at
    });
    at.get(&world_pixel_key(i64::from(px), i64::from(py))).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_board_reads_its_answer() {
        let mut n = NetNotice {
            town: "Daggerfall".into(),
            region_name: "Daggerfall".into(),
            board: None,
            writs: None,
            word: None,
            seat: false,
            now_s: 0.0,
            seen_at: Some(5.0),
            items: Vec::new(),
            lines: vec![("intro".into(), "A Line".into(), "a herald".into(), "Come.".into())],
            guild_board: None,
            bounty: true,
            rumour: vec!["The king is ill.".into()],
            gate: Some(("Dagon's Breach".into(), "Near X.".into())),
            sd: None,
        };
        assert_eq!(n.questlines()[0].key, "ql:intro");
        assert!(n.guild_board().is_none());
        assert_eq!(n.notes_read(), NotesRead::Reading);
        n.board =
            Some(Ok(json!({"notes": [{"id": "a", "subject": "Hi", "body": "x"}], "me": {"canPin": true, "live": 1}})));
        let b = n.board();
        assert_eq!(b.notes.as_ref().map(Vec::len), Some(1));
        assert_eq!(b.notes.as_ref().unwrap()[0].key, "note:a");
        assert!(!b.notes.unwrap()[0].is_new, "a note with no `at` is never new");
        assert_eq!((n.me().can_pin, n.me().live, n.me().max), (true, 1, 3));
        n.board = Some(Ok(json!({"notes": [{"id": "b", "at": 9.0}, {"id": "c", "at": 4.0}]})));
        let news: Vec<bool> = n.board().notes.unwrap().iter().map(|c| c.is_new).collect();
        assert_eq!(news, [true, false], "new past the seen mark (boardLaw.js noteIsNew)");
        n.board = Some(Err("board-closed".into()));
        assert_eq!(n.notes_read(), NotesRead::Closed);
        n.writs =
            Some(Ok(json!({"writs": [{"kind": "court", "qty": 3, "material": "iron", "pay": 10, "state": "open"}]})));
        assert!(matches!(n.work().unwrap().writs, Some(Ok(w)) if w.len() == 1));
        n.writs = Some(Ok(json!({"writs": [], "crafts": {"today": {"filled": 1, "max": 3},
            "writs": [{"id": "cw1", "product": "p", "qty": 2, "state": "open"}]}})));
        let w = n.work().unwrap();
        assert_eq!((w.crafts.len(), w.crafts[0].id.as_str(), w.crafts[0].open), (1, "cw1", true));
    }

    #[test]
    fn a_craft_writ_names_its_product_and_greys_deliver_from_the_pack() {
        let book = craft_book();
        let (key, p) = book.products.iter().find(|(_, p)| p.kind == "dish").expect("a dish");
        let w = json!({"id": "cw1", "product": key, "kind": "dish", "qty": 1, "faction": p.faction, "state": "open",
            "pieces": ["pv1"]});
        let c = craft(&w, false, 0.0, &[]);
        assert!(c.need.contains(&p.name), "{}", c.need);
        assert!(c.why.is_some(), "nothing in the pack: Deliver greys");
        assert!(c.held.is_some());
    }

    #[test]
    fn the_seat_reads_its_standings() {
        let seat = json!({"key": 7, "name": "Wayrest", "region": 17});
        let mut t = NetSeat { seat, standings: None, now_s: 0.0, orders: Vec::new(), chronicle: Vec::new() };
        assert_eq!(t.read(), SeatRead::Reading);
        t.standings =
            Some(Ok(json!({"phase": "muster", "standings": [{"guild": {"id": 1, "name": "A"}, "influence": 5}],
            "mine": {"guild": 1, "rank": 0, "pledges": []}})));
        assert!(matches!(t.read(), SeatRead::Data(d) if d.mine.as_ref().is_some_and(|m| m.may_pledge)));
        assert!(t.standings()[0].mine);
    }
}
