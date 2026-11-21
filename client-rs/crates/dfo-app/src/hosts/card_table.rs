//! The seat at the relay's Hold'em table (src/scenes/worldModes.js openCardGame, cardSit, cardRemoteFrame,
//! cardPress, cardStand, paintCardGame): my chair asked of the room's relay, its frames laid on dfo-arena's
//! [`RemoteCardTable`], the table panel's model made each frame, and the panel's presses said back as words.
//!
//! The client decides nothing of the game: every word goes to the relay, which deals and answers with the table.

use dfo_arena::card::hud::{card_hud_model, event_line, holdem_refusal, HudIn, HudModel, HudOnline};
use dfo_arena::card::law::Action;
use dfo_arena::card::remote::RemoteCardTable;
use dfo_arena::card::session::{buy_in_range, seat_patrons, CardTableSession, PlayerIn, SessionEvent, Stakes};
use serde_json::{json, Value};

/// worldModes.js CARD_SIT_AGAIN_MS: a sit the gate or a `busy` kept is said again after this.
const SIT_AGAIN_MS: f64 = 1500.0;
/// CARD_LOOK_AGAIN_MS: a table's whole asked again after this.
const LOOK_AGAIN_MS: f64 = 2000.0;
/// CARD_CLOTH_REST_MS: the settled cloth's beat before the next deal.
const CLOTH_REST_MS: f64 = 1200.0;
/// FRIENDLY_CHIPS_BB: a friendly game's chips, in big blinds.
const FRIENDLY_CHIPS_BB: i64 = 100;
/// The log's last lines kept (`g.log.slice(-12)`).
const LOG_KEPT: usize = 12;

/// One seat at the relay's table.
pub struct Seated {
    pub table: i64,
    chair: i64,
    chairs: i64,
    stakes: Stakes,
    remote: Option<RemoteCardTable>,
    welcomes: u64,
    sit_at: f64,
    look_at: f64,
    log: Vec<String>,
    /// `buyin`, `playing` or `over`.
    phase: String,
    why: Option<String>,
    painted_at: f64,
    /// CARDS6: the gold table - the stake the service holds, asked before the sit (cardGoldSit).
    gold: bool,
    my_id: String,
    /// The record's gold the stake may come from (realmWallet.gold), read each frame.
    pub purse: f64,
    staking: bool,
    refused: Option<String>,
    /// The service's order the sit carries, its stake's id, and whether the relay sat it.
    stake_word: Option<Value>,
    stake_id: Option<String>,
    stake_seated: bool,
    /// CARDS4: the regulars' game at this cloth (cardTableSession.js), its regulars' names and the chairs free for them.
    local: Option<CardTableSession<fn() -> u32>>,
    names: Vec<String>,
    free: Vec<usize>,
    /// The table's chairs, and the tavern its regulars are seeded by.
    chair_seats: Vec<dfo_scene::cards::tables::Seat>,
    folk: Folk,
    /// Each regular's seed, bank and gender, by name order (regularSeeds).
    seeds: Vec<(u32, u32, u32)>,
    /// cardBark: a regular's line over his head, `(session seat, text, said at)`.
    barks: Vec<(usize, String, f64)>,
    /// The table's frame, and the regulars' game on its cloth (cardScene.js).
    frame: Option<dfo_scene::cards::tables::Frame>,
    cloth: Option<dfo_scene::cards::scene::CardScene>,
}

/// The tavern the regulars belong to: its building key, its town's map id and the region stood in (-1 unknown).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Folk {
    pub key: i64,
    pub town: u32,
    pub region: i64,
}

/// worldModes.js cardRand32: the table's own source.
fn rand32() -> u32 {
    (crate::online::driver::rand01() * 4_294_967_296.0) as u32
}

/// worldModes.js regularSeeds: each regular's seed (the building's key and its town), name bank and gender.
// shortcut: the bank is the region's (mapsTables.js REGION_NAME_BANKS, Daggerfall's for none); past the Bay the JS reads
// the province's people (host.provinceBank); read it when the client keeps the province's bank.
fn regular_seeds(f: Folk, n: usize) -> Vec<(u32, u32, u32)> {
    let banks = &dfo_sysb::naval::ship_name_bank::REGION_NAME_BANKS;
    let bank = usize::try_from(f.region).ok().and_then(|r| banks.get(r)).copied().unwrap_or(banks[0]) as u32;
    let town = f.town.wrapping_mul(0x9E37_79B1);
    (0..n)
        .map(|i| {
            let seed = ((f.key as u32).wrapping_mul(31).wrapping_add(i as u32 * 7919).wrapping_add(1)) ^ town;
            (seed, bank, (i % 2) as u32)
        })
        .collect()
}

/// worldModes.js tavernRegulars: the same names each evening at this building, one for each free chair (1 to 5).
fn tavern_regulars(f: Folk, n: usize) -> (Vec<String>, Vec<(u32, u32, u32)>) {
    let seeds = regular_seeds(f, n.clamp(1, 5));
    let names = seeds
        .iter()
        .enumerate()
        .map(|(i, &(seed, bank, gender))| {
            let region = f.region as f64;
            dfo_netrest::names::region::seeded_person_name(
                f64::from(seed),
                f64::from(bank),
                f64::from(gender),
                None,
                region,
                None,
            )
            .unwrap_or_else(|| format!("Regular {}", i + 1))
        })
        .collect();
    (names, seeds)
}

/// cardRegulars.js regularBark: a regular's words for his play (`act`, `won`, `leave`), or None.
pub fn regular_bark(e: &Value, roll: f64) -> Option<String> {
    let one = |l: &[&str]| l[((roll * l.len() as f64).floor() as usize).min(l.len() - 1)].to_string();
    let to = num(&e["to"]);
    match e["t"].as_str()? {
        "act" if e["allIn"] == json!(true) => Some(one(&["All of it.", "Everything I have.", "I'm all in."])),
        "act" => match e["type"].as_str()? {
            "raise" if e["bet"] == json!(true) => Some(one(&[&format!("{to}."), &format!("Bet {to}.")])),
            "raise" => Some(one(&[&format!("Raise. {to}."), &format!("Make it {to}.")])),
            "call" => Some(one(&["I'll see that.", "Call.", "I'm in."])),
            "check" => Some(one(&["Check.", "I'll knock."])),
            "fold" => Some(one(&["Not this one.", "I'm out.", "Fold."])),
            _ => None,
        },
        "won" => Some(one(&["Mine, I think.", "Ha! Pay up.", "Lady luck."])),
        "leave" => Some(one(&["That's me cleaned out.", "Gods. I'm done for the night."])),
        _ => None,
    }
}

/// The id a regular is drawn by: his table's key and his seat (`card:${key}:${i}`), hashed.
fn regular_id(f: Folk, table: i64, i: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("card:{}:{}:{table}:{i}", f.town, f.key).hash(&mut h);
    h.finish() | (1 << 63)
}

/// A JS number's words (a whole number without its point).
fn num(v: &Value) -> String {
    match v.as_f64() {
        Some(f) if f.fract() == 0.0 => format!("{}", f as i64),
        Some(f) => format!("{f}"),
        None => "undefined".into(),
    }
}

/// Where the seated player looks from (cardSeat's eye, yaw and pitch), and the body's eye when it sat: a body that
/// moves from there stands him up (worldModes.js: whatever would move the body stands it up first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatView {
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub body: [f32; 3],
    /// The chair itself: the pose the others read (`modes.seatPose`).
    pub seat: dfo_scene::cards::tables::Seat,
}

/// The card table host: the seat, the words due to the relay, and the stands it kept.
#[derive(Default)]
pub struct CardTable {
    pub seat: Option<Seated>,
    /// The seat's view while seated (the client's camera stands there).
    pub view: Option<SeatView>,
    /// Words for the room's table (`host.cardOnline.send`), said in order by the driver.
    pub out: Vec<Value>,
    /// Lines for the player (`say`).
    pub said: Vec<String>,
    /// cardStandsDue: tables whose stand did not go yet.
    stands_due: Vec<i64>,
    /// Gold stakes to ask of the service (`{table, bb, amount, place}`), cash-outs the relay handed over, and stakes
    /// the relay sat - each the gold book's (online/gold_act.rs).
    pub stake_asks: Vec<Value>,
    pub cashouts: Vec<(Value, Value)>,
    pub stakes_sat: Vec<String>,
    /// The last stake asked's amount, said once it is held.
    stake_asks_amount: Option<i64>,
    /// The clock at the last frame, for a press's act.
    now: f64,
    cloth_draw: super::card_cloth::ClothDraw,
}

impl CardTable {
    /// openCardGame online: a seat at the relay's table `table`, chair `chair` of `chairs`, at the tavern's stakes;
    /// the sit said at once. `my_id` the relay's id for me, `welcomes` its welcome count now.
    /// At the gold table (`gold`) the panel first asks the stake (the buy-in phase), and the sit waits for it.
    #[allow(clippy::too_many_arguments)]
    pub fn sit(
        &mut self,
        (table, chair, chairs): (i64, i64, i64),
        stakes: Stakes,
        my_id: &str,
        welcomes: u64,
        gold: bool,
        now: f64,
    ) {
        self.stand();
        self.stands_due.retain(|t| *t != table);
        let mut s = Seated {
            table,
            chair,
            chairs,
            stakes,
            remote: (!gold).then(|| RemoteCardTable::new(Some(my_id.to_string()), chair)),
            welcomes,
            sit_at: 0.0,
            look_at: 0.0,
            log: Vec::new(),
            phase: if gold { "buyin" } else { "playing" }.into(),
            why: None,
            painted_at: now,
            gold,
            my_id: my_id.into(),
            purse: 0.0,
            staking: false,
            refused: None,
            stake_word: None,
            stake_id: None,
            stake_seated: false,
            local: None,
            names: Vec::new(),
            free: Vec::new(),
            chair_seats: Vec::new(),
            folk: Folk::default(),
            seeds: Vec::new(),
            barks: Vec::new(),
            frame: None,
            cloth: None,
        };
        if !gold {
            self.out.push(sit_word(&mut s, now));
        }
        self.said.push("You take a seat at the card table.".into());
        self.seat = Some(s);
    }

    /// openCardGame with no relay that deals: the regulars' game's buy-in, `free` chairs left for them.
    // shortcut: always the friendly game (chips, no regulars' book); the native client keeps no offline purse, so the
    // gold game and regularsFor/regularsAfter's book wait for one.
    pub fn sit_regulars(&mut self, (table, chair, chairs): (i64, i64, i64), stakes: Stakes, now: f64) {
        self.sit((table, chair, chairs), stakes, "", 0, false, now);
        if let Some(g) = self.seat.as_mut() {
            (g.remote, g.phase) = (None, "buyin".into());
        }
        self.out.retain(|w| w["op"] != "sit");
    }

    /// The chairs at the seat's table (`seats`), those free for the regulars, and whose tavern it is.
    pub fn chairs(
        &mut self,
        seats: &[dfo_scene::cards::tables::Seat],
        free: Vec<usize>,
        folk: Folk,
        frame: Option<dfo_scene::cards::tables::Frame>,
    ) {
        let Some(g) = self.seat.as_mut() else { return };
        g.frame = frame;
        (g.names, g.seeds) = tavern_regulars(folk, free.len());
        (g.chair_seats, g.free, g.folk) = (seats.to_vec(), free, folk);
    }

    /// cardRegularsNow over regularsToStand: the regulars still at the table, each in his chair, as the room's people.
    // shortcut: drawn as a townsperson's standing sprite of his race (the sprite lane), without his clothes or the
    // seated pose; the Morrowind body layers pose him when the client draws peers' bodies.
    pub fn regulars_now(&self) -> Vec<dfo_intent::Mobile> {
        let Some(g) = self.seat.as_ref() else { return Vec::new() };
        let Some(s) = g.local.as_ref() else { return Vec::new() };
        let mut out = Vec::new();
        for (i, seat) in s.seats.iter().enumerate() {
            if seat.kind != "patron" || seat.gone {
                continue;
            }
            let Some(at) = i.checked_sub(1).and_then(|k| g.free.get(k)).and_then(|c| g.chair_seats.get(*c)) else {
                continue;
            };
            let Some(&(seed, bank, gender)) = g.names.iter().position(|n| *n == seat.name).and_then(|k| g.seeds.get(k))
            else {
                continue;
            };
            let look = dfo_scene::cards::regulars::regular_look(seed, bank, gender, None);
            let archive = dfo_mobiles::person_archive(&look.race, gender == 1, look.face_index as usize);
            out.push(dfo_intent::Mobile {
                id: regular_id(g.folk, g.table, i),
                kind: dfo_intent::MobileKind::Person { archive },
                anim: dfo_intent::MobileAnim::Idle,
                feet: at.feet.map(|v| v as f32),
                yaw: at.yaw as f32,
            });
        }
        out
    }

    /// The cloth's bodies now, as views on the renderer.
    pub fn cloth_views(
        &mut self,
        gpu: &dfo_render::Gpu,
        r: &mut dfo_render::Renderer,
        now: f64,
    ) -> Result<Vec<dfo_render::movers::MeshView>, String> {
        let Some(g) = self.seat.as_mut() else { return Ok(Vec::new()) };
        let Some(c) = g.cloth.as_mut() else { return Ok(Vec::new()) };
        // the relay's view is the session view's shape (RemoteCardTable view)
        let view = match (g.local.as_ref(), g.remote.as_ref()) {
            (Some(s), _) => Some(super::card_cloth::view_of(&s.view())),
            (None, Some(r)) => r
                .view()
                .and_then(|v| serde_json::from_value::<dfo_arena::card::session::SessionView>(v).ok())
                .map(|v| super::card_cloth::view_of(&v)),
            (None, None) => return Ok(Vec::new()),
        };
        let p = c.poses(now / 1000.0, view.as_ref(), None);
        self.cloth_draw.views(gpu, r, &p)
    }

    /// The regulars' lines over their heads now (BARK_MS each), at the head over each one's chair.
    pub fn barks_now(&self, now: f64) -> Vec<([f64; 3], &str)> {
        let Some(g) = self.seat.as_ref() else { return Vec::new() };
        let head = dfo_scene::cards::regulars::REGULAR_HEAD_M;
        g.barks
            .iter()
            .filter(|b| now - b.2 < dfo_scene::cards::regulars::BARK_MS)
            .filter_map(|(i, text, _)| {
                let at = i.checked_sub(1).and_then(|k| g.free.get(k)).and_then(|c| g.chair_seats.get(*c))?;
                Some(([at.feet[0], at.feet[1] + head, at.feet[2]], text.as_str()))
            })
            .collect()
    }

    /// The regulars' game's frame (cardGameFrame): the patrons' thought and the deal, the events into the log.
    pub fn local_frame(&mut self, now: f64) {
        self.now = now;
        let Some(g) = self.seat.as_mut() else { return };
        let Some(s) = g.local.as_mut() else { return };
        // the next hand waits for the cloth to settle (CARD_CLOTH_REST_MS)
        if let (None, Some(c)) = (s.hand.as_ref(), g.cloth.as_ref()) {
            s.next_deal_at = s.next_deal_at.max(c.settled_at() * 1000.0 + CLOTH_REST_MS);
        }
        s.tick(now);
        let events = s.drain();
        if let Some(c) = g.cloth.as_mut().filter(|_| !events.is_empty()) {
            let v = s.view();
            for e in events.iter().filter_map(super::card_cloth::event_of) {
                c.on_event(&e, |seat, r| super::card_cloth::hole_of(&v, seat, r));
            }
        }
        let names: Vec<String> = s.seats.iter().map(|x| x.name.clone()).collect();
        let you = s.player_seat() as i64;
        for e in events.iter().filter_map(|e| serde_json::to_value(e).ok()) {
            let line = event_line(&e, &names, you);
            if !line.is_empty() {
                g.log.push(line);
            }
            // cardBark: a regular says his play; a showdown's winners their win
            let roll = f64::from(rand32()) / 4_294_967_296.0;
            let (said, by): (Value, Vec<usize>) = match e["t"].as_str() {
                Some("act" | "leave") => (e.clone(), e["seat"].as_u64().map(|k| k as usize).into_iter().collect()),
                Some("showdown") => (
                    json!({ "t": "won" }),
                    dfo_arena::card::hud::showdown_winners(&e)
                        .iter()
                        .flat_map(|w| w.seats.iter().filter_map(|x| x.as_u64().map(|k| k as usize)))
                        .collect(),
                ),
                _ => continue,
            };
            for k in by.into_iter().filter(|k| s.seats.get(*k).is_some_and(|x| x.kind == "patron")) {
                if let Some(text) = regular_bark(&said, roll) {
                    g.barks.retain(|b| b.0 != k);
                    g.barks.push((k, text, now));
                }
            }
        }
        g.barks.retain(|b| now - b.2 < dfo_scene::cards::regulars::BARK_MS);
        let cut = g.log.len().saturating_sub(LOG_KEPT);
        g.log.drain(..cut);
        if let Some(why) = s.over.clone().filter(|_| g.phase != "over") {
            (g.phase, g.why) = ("over".into(), Some(why));
        }
    }

    /// standFromCardTable / cardStand: up from the table; the stand said (again each frame until it goes).
    pub fn stand(&mut self) {
        self.view = None;
        if let Some(mut s) = self.seat.take() {
            if let Some(mut l) = s.local.take() {
                l.leave(0.0);
                self.said.push("You leave the friendly game.".into());
            }
            if s.remote.is_some() {
                self.stands_due.push(s.table);
            }
        }
    }

    /// cardStandsFrame and cardRemoteFrame: the stands due, then the seat's frame - `frames` the relay's Hold'em
    /// frames since the last (online.onHoldem), `welcomes` its welcome count, `now` the local clock (ms).
    pub fn frame(&mut self, frames: &[Value], welcomes: u64, now: f64) {
        for t in self.stands_due.drain(..) {
            self.out.push(json!({ "op": "stand", "table": t }));
        }
        // CARDS6: a cash-out is gold - kept and claimed wherever the player is now, and the room told it is held
        for f in frames.iter().filter(|f| f["cashout"].is_string()) {
            self.cashouts.push((f["cashout"].clone(), f["table"].clone()));
        }
        let Some(g) = self.seat.as_mut() else { return };
        let Some(r) = g.remote.as_mut() else { return };
        for f in frames {
            // another table's frame is a watcher's
            if f["cashout"].is_string() || f.get("table").and_then(Value::as_i64) != Some(g.table) {
                continue;
            }
            r.ingest(f);
        }
        if let (true, Some(id), false) = (r.confirmed, g.stake_id.as_ref(), g.stake_seated) {
            g.stake_seated = true;
            self.stakes_sat.push(id.clone());
        }
        if welcomes != g.welcomes {
            g.welcomes = welcomes;
            r.resit();
            g.sit_at = now;
        }
        if !r.confirmed && r.lost.is_none() && now >= g.sit_at {
            let w = sit_word(g, now);
            self.out.push(w);
        }
        let Some(r) = g.remote.as_mut() else { return };
        if r.need_look && now >= g.look_at {
            g.look_at = now + LOOK_AGAIN_MS;
            self.out.push(json!({ "op": "look", "table": g.table }));
            r.need_look = false;
        }
        let events = r.drain();
        // cardSceneForTable: the relay's seats are the room's chairs, mine the one I sit in; a table of other chairs
        // is no cloth of this room's
        let chairs = r.state.as_ref().and_then(|s| s["chairs"].as_u64()).map(|n| n as usize);
        if g.cloth.is_none() && chairs == Some(g.chair_seats.len()) {
            let seat_of: Vec<usize> = (0..g.chair_seats.len()).collect();
            let mine = g.chair as usize;
            g.cloth = g.frame.as_ref().and_then(|f| super::card_cloth::scene_for(f, &g.chair_seats, &seat_of, mine, 0));
        } else if chairs.is_some_and(|n| n != g.chair_seats.len()) {
            g.cloth = None;
        }
        if let Some(c) = g.cloth.as_mut() {
            let evs = events.iter().filter_map(|e| serde_json::from_value::<SessionEvent>(e.clone()).ok());
            for e in evs.filter_map(|e| super::card_cloth::event_of(&e)) {
                c.on_event(&e, |seat, k| r.hole_of(seat as i64, k) as i32);
            }
        }
        let names: Vec<String> = r
            .state
            .as_ref()
            .and_then(|s| s["seats"].as_array())
            .map(|a| a.iter().map(|x| x["name"].as_str().unwrap_or_default().to_string()).collect())
            .unwrap_or_default();
        let you = r.lost.as_ref().map_or(r.player_seat(), |l| l.chair);
        for e in &events {
            let line = event_line(e, &names, you);
            if !line.is_empty() {
                g.log.push(line);
            }
        }
        let cut = g.log.len().saturating_sub(LOG_KEPT);
        g.log.drain(..cut);
        if let Some(lost) = r.lost.take() {
            if lost.why == "refused" {
                let error = r.error.clone().unwrap_or_default();
                let why = holdem_refusal(&error).unwrap_or("Another player took that chair.");
                self.said.push(why.into());
                (self.seat, self.view) = (None, None); // the relay never sat me: nothing to stand from
                return;
            }
            if let Some(w) = holdem_refusal(&lost.why).filter(|_| lost.why == "other game") {
                self.said.push(w.into());
            }
            (g.phase, g.why, g.remote) = ("over".into(), Some(lost.why), None);
        }
    }

    /// cardPress at the relay's table: stand, or an act said to it. Iliac Hand, the King's Gambit, the house's packs
    /// and the regulars' game are not offered here (`iliac`, `gambit` and `regulars` off in the model).
    pub fn press(&mut self, id: &str, value: Option<i64>) {
        let now = self.now;
        if id == "stand" {
            self.stand();
            return;
        }
        let Some(g) = self.seat.as_mut() else { return };
        // cardGoldSit: the gold table's Deal me in asks the stake, clamped to the buy-in the purse allows
        if id == "deal" && g.gold && g.phase == "buyin" && !g.staking {
            let Some(b) = buy_in_range(g.purse, g.stakes.bb) else { return };
            let amount = value.unwrap_or(b.min).clamp(b.min, b.max);
            (g.staking, g.refused, g.why) = (true, None, None);
            self.stake_asks.push(json!({ "table": g.table, "bb": g.stakes.bb, "amount": amount }));
            return;
        }
        // cardPress alone: Play the regulars leaves the relay's table for the regulars' buy-in
        if id == "regulars" && g.remote.is_some() && !g.free.is_empty() {
            self.stands_due.push(g.table);
            (g.remote, g.phase) = (None, "buyin".into());
            g.log.clear();
            return;
        }
        if g.remote.is_none() && !g.gold {
            self.press_local(id, value, now);
            return;
        }
        if g.remote.is_none() {
            return;
        }
        if matches!(id, "fold" | "check" | "call" | "raise") {
            let action = if id == "raise" {
                json!({ "type": "raise", "to": value.unwrap_or(0) })
            } else {
                json!({ "type": id })
            };
            self.out.push(json!({ "op": "act", "table": g.table, "action": action }));
        }
    }

    /// cardPress at the regulars' game: Deal me in seats them (seatPatrons), the rest are acts on the session.
    fn press_local(&mut self, id: &str, value: Option<i64>, now: f64) {
        let Some(g) = self.seat.as_mut() else { return };
        if id == "deal" {
            if g.phase != "buyin" {
                return;
            }
            if g.free.is_empty() {
                self.said.push("There is no chair left at this table for a regular.".into());
                return;
            }
            let Some(b) = buy_in_range((FRIENDLY_CHIPS_BB * g.stakes.bb) as f64, g.stakes.bb) else { return };
            let amount = value.unwrap_or(b.min).clamp(b.min, b.max);
            let mut r: fn() -> u32 = rand32;
            let patrons = seat_patrons(&g.names, g.stakes.bb, &mut r, g.free.len() + 1);
            let you = PlayerIn { id: "you".into(), name: "You".into(), stack: amount };
            let session = CardTableSession::new(you, &patrons, g.stakes, rand32 as fn() -> u32, now);
            // cardSceneFor: the player in his chair, the regulars round the free ones in order
            let seat_of: Vec<usize> = (0..session.seats.len())
                .map(|i| if i == 0 { g.chair as usize } else { g.free.get(i - 1).copied().unwrap_or(usize::MAX) })
                .collect();
            let seed = dfo_scene::cards::motion::hash_seed(&[i64::from(g.folk.town), g.folk.key, g.table]);
            g.cloth = g
                .frame
                .as_ref()
                .and_then(|f| super::card_cloth::scene_for(f, &g.chair_seats, &seat_of, session.player_seat(), seed));
            g.local = Some(session);
            g.phase = "playing".into();
            self.said.push(format!("You sit in for {amount} chips."));
        } else if let Some(s) = g.local.as_mut().filter(|_| matches!(id, "fold" | "check" | "call" | "raise")) {
            let to = (id == "raise").then(|| value.unwrap_or(0) as f64);
            s.player_act(&Action { kind: id.into(), to }, now);
        }
        self.local_frame(now);
    }

    /// cardGoldSit's answer: the service's order sat with (the relay's table opened), or the refusal said.
    pub fn staked(&mut self, r: &Value, now: f64) {
        let Some(g) = self.seat.as_mut().filter(|g| g.gold && g.staking) else { return };
        g.staking = false;
        if r["ok"] != json!(true) {
            let key = if r["unknown"] == json!(true) { "unknown" } else { r["error"].as_str().unwrap_or_default() };
            let why = stake_refusal(key).unwrap_or("The realm could not hold your stake. Try again.");
            g.refused = Some(why.into());
            self.said.push(why.into());
            return;
        }
        let amount = self.stake_asks_amount.take();
        (g.stake_word, g.stake_id) = (Some(r["stake"].clone()), r["id"].as_str().map(str::to_string));
        g.remote = Some(RemoteCardTable::new(Some(g.my_id.clone()), g.chair));
        g.phase = "playing".into();
        let w = sit_word(g, now);
        self.out.push(w);
        if let Some(a) = amount {
            self.said.push(format!("You stake {a} gold at the table."));
        }
    }

    /// paintCardGame: the panel's model now, None while not seated.
    pub fn model(&mut self, now: f64) -> Option<HudModel> {
        let g = self.seat.as_mut()?;
        g.painted_at = now;
        let r = g.remote.as_ref();
        let online = r.map(|r| HudOnline {
            waiting: r.seated() < 2 && r.state.as_ref().is_none_or(|s| s["hand"].is_null()),
            clock: (r.clock_left(now) / 1000.0).ceil(),
            error: r.error.clone(),
            regulars: Some(!g.free.is_empty()),
            gold: g.gold,
        });
        let buy_in = if g.gold { g.purse } else { (FRIENDLY_CHIPS_BB * g.stakes.bb) as f64 };
        Some(card_hud_model(&HudIn {
            phase: g.phase.clone(),
            view: r.and_then(RemoteCardTable::view).or_else(|| local_value(g.local.as_ref().map(|s| s.view()))),
            legal: r.and_then(RemoteCardTable::legal).or_else(|| local_value(g.local.as_ref().and_then(|s| s.legal()))),
            buy_in: buy_in_range(buy_in, g.stakes.bb),
            stakes: g.stakes,
            friendly: !g.gold,
            log: g.log.clone(),
            why: g.why.clone(),
            refused: g.refused.clone(),
            gold: g.gold,
            staking: g.staking,
            online,
            ..HudIn::default()
        }))
    }
}

fn local_value<T: serde::Serialize>(v: Option<T>) -> Option<Value> {
    v.and_then(|v| serde_json::to_value(v).ok())
}

/// sitAtCardTable: a press on the room's table `i` - the nearest free seat to the body, the view moved to it, and
/// the relay's table asked for that chair; with no relay that deals, the regulars' game. At the gold table the player
/// is told why not where it cannot seat him.
pub fn sit_at(
    ct: &mut CardTable,
    tables: &[crate::hosts::interior::tables::RoomTable],
    i: usize,
    body: [f32; 3],
    quality: f64,
    online: Option<&mut crate::online::OnlineWorld>,
    now: f64,
) {
    let Some(t) = tables.get(i) else { return };
    // worldModes.js sitAtCardTable: another player's chair is theirs (takenSeats over host.seatedPeers)
    let peers = online.as_ref().map(|o| o.seated_peer_feet()).unwrap_or_default();
    let folk = Folk { key: t.keyed.0, town: t.keyed.1, region: online.as_ref().map_or(-1, |o| o.region()) };
    let free_of = |k: usize, taken: &[usize]| (0..t.seats.len()).filter(|c| *c != k && !taken.contains(c)).collect();
    let regulars = |ct: &mut CardTable, taken: &[usize]| {
        let Some(k) =
            dfo_scene::cards::tables::nearest_free_seat(&t.seats, f64::from(body[0]), f64::from(body[2]), taken)
        else {
            ct.said.push("Every seat at this table is taken.".into());
            return;
        };
        let stakes = dfo_arena::card::session::stakes_for(quality);
        ct.sit_regulars((i as i64, k as i64, t.seats.len() as i64), stakes, now);
        ct.chairs(&t.seats, free_of(k, taken), folk, Some(t.frame));
        let st = t.seats[k];
        ct.view = Some(SeatView {
            eye: st.eye.map(|v| v as f32),
            yaw: st.yaw as f32,
            pitch: st.pitch as f32,
            body,
            seat: st,
        });
    };
    let Some(o) = online else {
        if t.gold {
            ct.said.push(GOLD_BARRED_REALM.into());
        } else {
            regulars(ct, &[]);
        }
        return;
    };
    // cardGoldBarred: the gold table seats a realm character's stake, at a relay that deals
    let realm = o.driver.realm_character().is_some();
    let Some(r) = o.driver.relay.as_ref().filter(|r| r.ok("holdem")) else {
        if t.gold {
            ct.said.push(GOLD_BARRED_RELAY.into());
        } else {
            regulars(ct, &dfo_scene::cards::tables::taken_seats(&t.seats, &peers));
        }
        return;
    };
    if t.gold && !realm {
        ct.said.push(GOLD_BARRED_REALM.into());
        return;
    }
    let seats = &t.seats;
    let taken = dfo_scene::cards::tables::taken_seats(seats, &peers);
    let pick = dfo_scene::cards::tables::nearest_free_seat(seats, f64::from(body[0]), f64::from(body[2]), &taken);
    let Some(k) = pick else {
        ct.said.push("Every seat at this table is taken.".into());
        return;
    };
    let st = seats[k];
    let stakes = dfo_arena::card::session::stakes_for(quality);
    ct.sit((i as i64, k as i64, seats.len() as i64), stakes, &r.id, r.welcomes, t.gold, now);
    ct.chairs(seats, free_of(k, &taken), folk, Some(t.frame));
    let eye = st.eye.map(|v| v as f32);
    ct.view = Some(SeatView { eye, yaw: st.yaw as f32, pitch: st.pitch as f32, body, seat: st });
}

/// seatPose.js seatTopByte: the table's top above the feet in SEAT_TOP_STEP steps, 1..POSE_SEAT_TOP_MAX (wire.js).
pub fn seat_top_byte(top: f64) -> i64 {
    ((top / 0.05).round() as i64).clamp(1, 40)
}

/// CARD_GOLD_BARRED, and the friendly game's absence offline.
const GOLD_BARRED_REALM: &str =
    "This table plays for gold, and only a realm character may stake at it. The green table plays for chips.";
const GOLD_BARRED_RELAY: &str =
    "This table plays for gold and is not dealing right now. The green table plays for chips.";

/// CARD_STAKE_REFUSALS.
fn stake_refusal(key: &str) -> Option<&'static str> {
    Some(match key {
        "realm-gold" => "Your purse cannot cover that stake.",
        "bad-buy-in" => "That stake is outside the table's buy-in.",
        "cards-closed" => "The realm is not holding stakes right now.",
        "unknown" => "The realm did not answer. Your stake will be settled when it does.",
        "offline" => "The realm could not be reached. Try again.",
        "busy" => "The realm is settling something else. Try again in a moment.",
        "cards-kept-full" => {
            "You have too many stakes waiting to be settled. Visit the tables where you placed them first."
        }
        _ => return None,
    })
}

/// The frame's turn online: the room's Hold'em frames in, the words out on the table's gate (`sendHoldem`), the lines
/// said. A stand the gate kept is said again next frame (cardStandsDue); any other word kept is dropped, as the JS's
/// (a sit is said again by its own wait).
pub fn tick(
    ct: &mut CardTable,
    world: &mut dfo_net::intent::NetWorld,
    driver: &mut crate::online::driver::Driver,
    now: f64,
) {
    let frames = world.take_holdem();
    // worldModes.js modes.seatPose: the seat's feet, its facing and `st` (seatPose.js seatTopByte) while seated
    driver.seat_pose = ct.view.as_ref().map(|v| (v.seat.feet, v.seat.yaw, seat_top_byte(v.seat.top)));
    let character = driver.realm_character();
    // the gold book: its stakes asked, their answers, the relay's cash-outs kept (and acked), the sat stakes marked
    let room = driver.relay.as_ref().and_then(|r| r.room.clone());
    for mut p in ct.stake_asks.drain(..) {
        ct.stake_asks_amount = p["amount"].as_i64();
        p["room"] = json!(room);
        driver.gold.stake(&p, character.as_deref(), 0.0, now);
    }
    for r in std::mem::take(&mut driver.gold.stakes_done) {
        ct.staked(&r, now);
    }
    for (receipt, table) in std::mem::take(&mut ct.cashouts) {
        if let Some(j) = driver.gold.receive(&receipt, 0.0, character.as_deref()) {
            ct.out.push(json!({ "op": "ack", "table": table, "j": j }));
        }
    }
    for id in ct.stakes_sat.drain(..) {
        driver.gold.book.seated(&id);
    }
    ct.said.append(&mut driver.gold.said);
    if let (Some(g), Some(save)) = (ct.seat.as_mut(), driver.entity.as_ref()) {
        g.purse = crate::online::gold_act::purse(save, 0.0);
    }
    let Some(relay) = driver.relay.as_mut() else { return };
    let welcomes = relay.welcomes;
    ct.frame(&frames, welcomes, now);
    let out = std::mem::take(&mut ct.out);
    for w in out {
        if !relay.send_table("holdem", &w, now) && w["op"] == "stand" {
            if let Some(t) = w["table"].as_i64() {
                ct.stands_due.push(t);
            }
        }
    }
    for line in ct.said.drain(..) {
        world.notice(&line);
    }
}

/// cardSit: my sit, said; the next said no sooner than SIT_AGAIN_MS.
fn sit_word(g: &mut Seated, now: f64) -> Value {
    g.sit_at = now + SIT_AGAIN_MS;
    let mut w = json!({ "op": "sit", "table": g.table, "chair": g.chair, "chairs": g.chairs, "bb": g.stakes.bb });
    if let Some(st) = &g.stake_word {
        w["stake"] = st.clone(); // a gold table's sit carries its stake
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seated() -> CardTable {
        let mut c = CardTable::default();
        c.sit((0, 2, 6), Stakes { sb: 1, bb: 2 }, "me", 1, false, 0.0);
        c
    }

    #[test]
    fn a_sit_is_said_and_said_again_while_pending() {
        let mut c = seated();
        assert_eq!(c.out[0]["op"], "sit");
        assert_eq!(c.out[0]["chair"], 2);
        c.out.clear();
        c.frame(&[], 1, 100.0);
        assert!(c.out.is_empty(), "not again before its wait");
        c.frame(&[], 1, 2000.0);
        assert_eq!(c.out.len(), 1);
        c.frame(&[], 2, 2001.0);
        assert_eq!(c.out.len(), 2, "a new socket sits again at once");
    }

    #[test]
    fn a_press_is_a_word_and_a_stand_goes_until_said() {
        let mut c = seated();
        c.out.clear();
        c.press("raise", Some(8));
        assert_eq!(c.out[0], json!({ "op": "act", "table": 0, "action": { "type": "raise", "to": 8 } }));
        c.press("stand", None);
        assert!(c.seat.is_none());
        c.frame(&[], 1, 0.0);
        assert_eq!(c.out.last().unwrap()["op"], "stand");
        assert!(c.model(0.0).is_none());
    }

    #[test]
    fn the_panel_reads_the_seat() {
        let mut c = seated();
        let m = c.model(0.0).expect("seated");
        assert!(m.title.contains("1/2"), "{}", m.title);
    }

    #[test]
    fn the_regulars_deal_without_a_relay_and_the_hand_plays_on() {
        let mut c = CardTable::default();
        c.sit_regulars((0, 0, 4), Stakes { sb: 1, bb: 2 }, 0.0);
        let seat = dfo_scene::cards::tables::Seat {
            x: 0.0,
            z: 0.0,
            floor_y: 0.0,
            side: dfo_scene::cards::tables::Side::PosX,
            feet: [0.0; 3],
            top: 0.8,
            eye: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
        };
        let frame =
            dfo_scene::cards::tables::Frame { centre: [0.0, 0.8, 0.0], axis_yaw: 0.0, half_long: 0.6, half_short: 0.4 };
        c.chairs(&[seat; 4], vec![1, 2, 3], Folk { key: 5, town: 9, region: 17 }, Some(frame));
        assert!(c.out.is_empty(), "no word goes to a relay");
        assert_eq!(c.model(0.0).map(|_| ()), Some(()));
        c.press("deal", Some(200));
        assert!(c.said.iter().any(|l| l == "You sit in for 200 chips."));
        for t in 0..400 {
            c.local_frame(f64::from(t) * 100.0);
        }
        assert!(!c.seat.as_ref().unwrap().log.is_empty(), "the hands are told");
        assert!(!c.regulars_now().is_empty(), "the regulars sit in their chairs");
        let g = c.seat.as_mut().unwrap();
        let (cl, s) = (g.cloth.as_mut().expect("a cloth"), g.local.as_ref().unwrap());
        let p = cl.poses(40.0, Some(&super::super::card_cloth::view_of(&s.view())), None);
        assert!(!super::super::card_cloth::draws_of(&p).is_empty(), "cards and chips lie on the cloth");
        c.stand();
        assert!(c.said.iter().any(|l| l == "You leave the friendly game."));
        assert!(c.out.is_empty());
    }

    #[test]
    fn a_regular_barks_his_play() {
        let raise = json!({ "t": "act", "type": "raise", "to": 12, "bet": true });
        assert_eq!(regular_bark(&raise, 0.9).as_deref(), Some("Bet 12."));
        assert_eq!(regular_bark(&json!({ "t": "won" }), 0.0).as_deref(), Some("Mine, I think."));
        assert_eq!(regular_bark(&json!({ "t": "hand" }), 0.0), None);
    }
}
