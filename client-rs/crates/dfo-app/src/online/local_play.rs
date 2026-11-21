//! The local play run: the whole client, headless, against local copies of the account service, the relay and the
//! game server (client-rs/tools/local-play/servers.mjs, started by tools/local-play/run.sh). It signs in, picks,
//! enters, walks ten seconds, goes through a town door and back out, opens a townsman's talk and a smith's
//! popup, talk, sell and repair windows, casts one spell, gathers one thing and reads it on the Professions window,
//! opens the inventory's paper doll, rejoins to see the harvest kept, skins one body, casts the net once, reads the
//! town panel, the held town sheet, the transport window and the Portal Book, fells one tree, and writes each step's
//! outcome and a frame after each step. It runs only when DFO_LOCAL_PLAY names the servers' run file.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dfo_actors::player::doors::{door_world_normal, door_world_position};
use dfo_intent::{Intent, Place};
use dfo_net::identity::MemStorage;
use dfo_net::wire_io::{SockEvent, Wire};
use dfo_render::Gpu;
use dfo_society::guild_service_flow::NpcRoute;
use dfo_trades::professions::law::SKINNING_KNIFE;
use dfo_trades::professions::materials::hide_of_foe;
use dfo_travel::forage_loot::ft;
use dfo_ui_social::chat::ChatState;
use serde_json::{json, Value};
use winit::keyboard::KeyCode;

use super::driver::{Config, Driver, Sockets, WireSockets};
use super::front::{Front, Key, Stage};
use super::OnlineWorld;
use crate::client::Client;
use crate::hosts::gather::feed::{BookRows, Kind, Node};
use crate::hosts::gather::fish::{Angler, Casts};
use crate::hosts::gather::hunt::Bodies;
use crate::hosts::gather::{GatherFrame, GatherHosts, GatherInput};
use crate::hosts::interior::doors::WayDoor;
use crate::hosts::interior::people::{self, RoomPeople};
use crate::hosts::interior::Walked;
use crate::screens::Screen;

const W: u32 = 960;
const H: u32 = 540;

/// The real wire, keeping every text sent for the run's checks.
// pkg-panels-open: begin
/// The account calls on the Firmament's routes, each request and its answer written to stderr.
struct AcctSpy(dfo_net::account_io::HttpTransport);
impl dfo_net::account_io::Transport for AcctSpy {
    fn send(
        &self,
        req: dfo_net::account::Request,
    ) -> futures_util::future::BoxFuture<'static, Result<dfo_net::account::Answer, dfo_net::account::Failure>> {
        use futures_util::FutureExt;
        let watch = req.url.contains("/v1/firmament") || std::env::var_os("LOCAL_PLAY_SPY").is_some();
        let line = format!("{} {} {:?}", req.method, req.url, req.body);
        if watch {
            eprintln!("account ask: {line}");
        }
        self.0
            .send(req)
            .map(move |a| {
                if watch {
                    eprintln!("account answer: {line} -> {a:?}");
                }
                a
            })
            .boxed()
    }
}
// pkg-panels-open: end

struct Spy(WireSockets, Arc<Mutex<Vec<String>>>);

impl Sockets for Spy {
    fn open(&mut self, sock: dfo_net::relay::SockId, url: String) {
        self.1.lock().unwrap().push(format!("open {url}"));
        self.0.open(sock, url);
    }
    fn send(&mut self, sock: dfo_net::relay::SockId, text: String) {
        self.1.lock().unwrap().push(text.clone());
        self.0.send(sock, text);
    }
    fn close(&mut self, sock: dfo_net::relay::SockId, code: u16, reason: String) {
        self.0.close(sock, code, reason);
    }
    fn poll(&mut self) -> Option<SockEvent> {
        let ev = self.0.poll();
        if let Some(e) = &ev {
            self.1.lock().unwrap().push(format!("heard {e:?}"));
        }
        ev
    }
}

struct Run {
    c: Client,
    gpu: Gpu,
    shots: PathBuf,
    shot_n: u32,
    relay_sent: Arc<Mutex<Vec<String>>>,
    gs_sent: Arc<Mutex<Vec<String>>>,
    steps: Vec<Value>,
}

impl Run {
    fn online(&mut self) -> &mut OnlineWorld {
        self.c.source.as_any_mut().downcast_mut::<OnlineWorld>().expect("the online build")
    }

    /// One frame of 1/60 s, at about the wall's pace so the sockets and the service answer between frames.
    fn frame(&mut self) {
        self.c.frame(&self.gpu, 1.0 / 60.0).expect("a frame");
        std::thread::sleep(Duration::from_millis(5));
    }

    /// Frames until `done` holds, at most `secs` of wall time; false when it never held.
    fn until(&mut self, secs: u64, mut done: impl FnMut(&mut Run) -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(secs) {
            self.frame();
            if done(self) {
                return true;
            }
        }
        false
    }

    fn shot(&mut self, name: &str) -> String {
        self.shot_n += 1;
        let file = self.shots.join(format!("v{}_{name}.png", self.shot_n));
        let target = dfo_ui::gpu::offscreen_target(&self.gpu, W, H);
        self.c.draw(&self.gpu, &target.create_view(&Default::default()), W, H);
        let rgba = dfo_ui::gpu::read_rgba(&self.gpu, &target);
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&file).unwrap()), W, H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&rgba).unwrap();
        file.display().to_string()
    }

    fn step(&mut self, name: &str, ok: bool, said: Value) -> bool {
        let shot = self.shot(name);
        eprintln!("local play: {name}: {} {said}", if ok { "ok" } else { "FAILED" });
        self.steps.push(json!({"step": name, "ok": ok, "said": said, "shot": shot}));
        ok
    }

    fn gs_said(&self, has: &str) -> Vec<String> {
        self.gs_sent.lock().unwrap().iter().filter(|t| !t.starts_with("heard ") && t.contains(has)).cloned().collect()
    }

    fn relay_opened(&self) -> Vec<String> {
        self.relay_sent.lock().unwrap().iter().filter_map(|t| t.strip_prefix("open ").map(String::from)).collect()
    }

    fn seat_open(&mut self) -> bool {
        self.online().driver.gs.as_ref().is_some_and(|g| g.is_open())
    }

    fn feet(&mut self) -> [f64; 3] {
        self.online().motor.as_ref().map_or([f64::NAN; 3], |m| m.pos.map(f64::from))
    }
}

/// An Activate pressed at the nearest door of `kind` (or any door, None) from two metres out along its normal.
fn press_door(r: &mut Run, building: bool) -> bool {
    press_door_to(r, building, &|_| true)
}

/// The town's doors keep their hours (building_locks): before a press the run holds the shared clock at the day's
/// noon, so a house's door opens whatever hour the run starts at. The local relay's clock is the wall's, and its next
/// room's welcome sets the clock back.
fn hold_noon(r: &mut Run) {
    let law = dfo_travel::clock::SkyLaw::default();
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0;
    // the sky's law has its own stretches: step a real minute at a time to the next sky hour past ten
    let off = (0..60 * 24 * 7)
        .map(|m| f64::from(m) * 60_000.0)
        .find(|off| (600.0..800.0).contains(&law.minutes_at(wall + off).rem_euclid(1440.0)))
        .unwrap_or(0.0);
    // a room's welcome can set the relay's clock back between frames: hold again until the doors read the hour
    for _ in 0..120 {
        r.online().world.hold_clock(off);
        r.frame();
        if (600..800).contains(&r.c.interior.world.minute) {
            break;
        }
    }
}

/// As [`press_door`], at the nearest building door whose room `room` takes.
fn press_door_to(r: &mut Run, building: bool, room: &dyn Fn(&WayDoor) -> bool) -> bool {
    hold_noon(r);
    let place = r.c.source.view().place.clone();
    let ways = r.c.interior.doors_here();
    let feet = r.feet();
    let d2 = |w: &WayDoor| {
        let q = door_world_position(&w.door);
        (q[0] - feet[0]).powi(2) + (q[2] - feet[2]).powi(2)
    };
    let pick = ways
        .iter()
        .filter(|w| !building || (w.kind == dfo_scene::mesh::DoorType::Building && room(w) && open_now(r, w)))
        .min_by(|x, y| d2(x).total_cmp(&d2(y)));
    let Some(w) = pick else { return false };
    let (dp, n) = (door_world_position(&w.door), door_world_normal(&w.door));
    let eye = [dp[0] + n[0] * 2.0, dp[1], dp[2] + n[2] * 2.0];
    let dir = [dp[0] - eye[0], dp[1] - eye[1], dp[2] - eye[2]];
    let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let dir = dir.map(|v| (v / l) as f32);
    r.c.interior.take_door(vec![Intent::Activate], place.as_ref(), eye.map(|v| v as f32), dir).is_empty()
}

/// Whether building door `w` stands open at the world's hour (a house or a shop is shut at night, and the press is
/// then refused), so a step's door does not hang on the wall clock the run starts at.
fn open_now(r: &Run, w: &WayDoor) -> bool {
    let world = &r.c.interior.world;
    w.building.is_none_or(|b| {
        dfo_sysa::building_locks::building_is_unlocked(&dfo_sysa::building_locks::DoorAsk {
            building_type: Some(b.building_type),
            hour: f64::from(world.minute / 60),
            online: world.online,
            faction_id: b.faction_id,
            ..Default::default()
        })
    })
}

#[test]
fn local_play() {
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay", "gs"] {
        let u = servers[k].as_str().unwrap();
        assert!(u.contains("//127.0.0.1:"), "the run reaches local servers only: {k} {u}");
    }
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    let shots = std::env::var("DFO_LOCAL_SHOTS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(&run_file).parent().unwrap().join("shots"));
    std::fs::create_dir_all(&shots).unwrap();
    let (relay_sent, gs_sent) = (Arc::default(), Arc::default());
    let front = Front::default();
    // the device's store, kept across the rejoin as a restarted client keeps its session
    let store = Arc::new(MemStorage::new());
    let online = |relay_sent: &Arc<Mutex<Vec<String>>>, gs_sent: &Arc<Mutex<Vec<String>>>| {
        let cfg = Config {
            base: servers["account"].as_str().unwrap().into(),
            relay: servers["relay"].as_str().unwrap().into(),
            store: store.clone(),
            transport: Arc::new(AcctSpy(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)))), // pkg-panels-open
            relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(relay_sent))),
            gs_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(gs_sent))),
            hub_socks: Box::new(WireSockets(Wire::new())),
        };
        // the hall start's spell maker Buy is a realm act, sent through the character's home (realmHome.js act)
        let mut driver = Driver::new(cfg, front.clone()).unwrap(); // pkg-panels-open
        driver.home_on = std::env::var("LOCAL_PLAY_START").is_ok_and(|s| s == "hall"); // pkg-panels-open
        OnlineWorld::new(driver) // pkg-panels-open
    };
    let world = online(&relay_sent, &gs_sent);
    let gpu = Gpu::headless().expect("a GPU adapter");
    let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(world), Some(a), true, W as f32 / H as f32);
    c.front = Some(front.clone());
    let mut r = Run { c, gpu, shots, shot_n: 0, relay_sent, gs_sent, steps: Vec::new() };
    let mut all = true;

    // 1. sign in with the throwaway account's handle and password
    {
        let mut f = front.lock();
        f.text(servers["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(servers["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    let ok = r.until(30, |_| front.lock().stage == Stage::Pick);
    let note = front.lock().note.clone();
    all &= r.step("sign_in", ok, json!({"stage": format!("{:?}", front.lock().stage), "note": note}));
    assert!(ok, "the sign-in never reached the pick");

    // 2. pick the one character and enter its save's town; the relay room and the game server seat follow
    front.lock().key(Key::Enter);
    let ok = r.until(30, |_| front.lock().stage == Stage::Playing);
    let px = (servers["pixel"]["x"].as_i64().unwrap(), servers["pixel"]["y"].as_i64().unwrap());
    let at = |r: &Run| match r.c.source.view().place {
        Some(Place::Exterior { px: x, py: y, .. }) => (i64::from(x), i64::from(y)) == px,
        _ => false,
    };
    let ok = ok && r.until(60, |r| at(r) && r.seat_open());
    let said = json!({"place": format!("{:?}", r.c.source.view().place), "relay": r.relay_opened(),
        "seat_open": r.seat_open(), "gs_hello": !r.gs_said("\"t\":\"hello\"").is_empty(),
        "book": r.online().book().len(), "note": front.lock().note.clone()});
    all &= r.step("pick_and_enter", ok, said);
    if !ok {
        write_report(&Path::new(&run_file).with_file_name("local-play.json"), &r);
    }
    assert!(ok, "the pick never stood the body in its town with a seat");

    // pkg-winrows-netrows2: two window hosts read the live rows end to end: the town panel names the town at the
    // player's map pixel (NetRows town_here from MAPS) and the town economy witnesses it (econ_town)
    let ok = r.until(10, |r| r.c.windows.town_panel.view.is_some() && r.c.windows.econ_witnessed.is_some());
    let said = json!({"town_panel": r.c.windows.town_panel.view.as_ref().map(|v| v.name.clone()),
        "econ_witnessed": r.c.windows.econ_witnessed});
    all &= r.step("window_rows", ok, said);

    // 3. walk forward ten seconds
    let start = r.feet();
    let ins = r.gs_said("\"t\":\"in\"").len();
    r.c.key(KeyCode::KeyW, true, false);
    for _ in 0..600 {
        r.frame();
    }
    r.c.key(KeyCode::KeyW, false, false);
    let end = r.feet();
    let moved = ((end[0] - start[0]).powi(2) + (end[2] - start[2]).powi(2)).sqrt();
    let walked_ins = r.gs_said("\"t\":\"in\"").len() - ins;
    let poses = r.relay_sent.lock().unwrap().iter().filter(|t| t.contains("\"t\":\"pose\"")).count();
    let ok = moved > 3.0 && walked_ins > 0 && r.seat_open();
    let said = json!({"from": start, "to": end, "metres": moved, "in_frames": walked_ins, "poses": poses,
        "seat_open": r.seat_open()});
    all &= r.step("walk_10s", ok, said);

    // 4. a building's door in, then its door out, each room joined on the relay
    let opened = r.relay_opened().len();
    let pressed = press_door(&mut r, true);
    let inside =
        pressed && r.until(30, |r| r.online().room_at.is_some() && r.relay_opened().len() > opened && r.seat_open());
    let room = r.online().driver.room.clone();
    let said = json!({"pressed": pressed, "room": room, "relay": r.relay_opened(), "seat_open": r.seat_open(),
        "minute": r.c.interior.world.minute});
    all &= r.step("door_in", inside, said);
    let opened = r.relay_opened().len();
    let pressed = inside && press_door(&mut r, false);
    let out =
        pressed && r.until(30, |r| r.online().room_at.is_none() && r.relay_opened().len() > opened && r.seat_open());
    let said = json!({"pressed": pressed, "room": r.online().driver.room.clone(), "relay": r.relay_opened(),
        "walked_street": matches!(r.c.interior.take_walked(), Some(Walked::Street) | None)});
    all &= r.step("door_out", out, said);

    // 5. the people's windows: a townsman's talk; a smith's popup, its talk, its sell and its repair windows. Each
    // a room of the town holding such a person, the person pressed, the window shown, then out again. (The save's
    // town holds no bank and no guild hall: the teller's and the hall's windows are online/counter.rs's tests.)
    let a2 = dfo_assets::arena2_path().unwrap();
    let dict = people::factions(&a2).unwrap();
    let kind = |want: fn(&NpcRoute) -> bool| {
        let (a2, dict) = (a2.clone(), dict.clone());
        move |w: &WayDoor| {
            people::room_people(&a2, &w.block, w.record)
                .is_ok_and(|room| room.people.iter().any(|p| want(&people::route_in(&dict, p.faction_id, &room))))
        }
    };
    // the Mages Guild's hall (faction 40, DFU FactionFile), whose service row is the spell maker // pkg-panels-open
    let halls: fn(&NpcRoute) -> bool = |r| matches!(r, NpcRoute::GuildService { building_faction_id: 40, .. }); // pkg-panels-open
    let talks: fn(&NpcRoute) -> bool = |r| matches!(r, NpcRoute::Talk { .. });
    let smiths: fn(&NpcRoute) -> bool = |r| *r == NpcRoute::Merchant { service: "repair" };
    let lines = |r: &Run| r.c.source.player().and_then(|p| p.talk.clone()).map(|t| t.lines).unwrap_or_default();
    let (met, said) = visit(&mut r, &kind(talks), &dict, talks, Screen::Talk);
    let greeting = lines(&r);
    let open = r.shot("talk_open");
    r.c.input.push(Intent::Goodbye);
    let gone = met && r.until(5, |r| r.c.source.player().is_some_and(|p| p.talk.is_none()) && !shows(r, Screen::Talk));
    let ok = met && !greeting.is_empty() && gone;
    all &= r.step("talk", ok, json!({"visit": said, "greeting": greeting, "goodbye": gone, "open": open}));
    leave(&mut r);

    let (met, said) = visit(&mut r, &kind(smiths), &dict, smiths, Screen::Repair);
    let popup = r.shot("smith_popup_open");
    r.c.input.push(Intent::Shop(dfo_intent::ShopAsk::Talk));
    let talk = met && r.until(5, |r| shows(r, Screen::Talk));
    for _ in 0..60 {
        r.frame();
    }
    let greeting = lines(&r);
    let talk_shot = r.shot("smith_talk_open");
    r.c.input.push(Intent::Goodbye);
    let gone = talk && r.until(5, |r| !shows(r, Screen::Talk));
    all &= r.step(
        "smith_popup",
        met && talk && gone,
        json!({"visit": said, "talk": talk, "greeting": greeting, "open": [popup, talk_shot]}),
    );
    for (ask, mode) in [(dfo_intent::ShopAsk::Sell, "Sell"), (dfo_intent::ShopAsk::Repair, "Repair")] {
        let popup = met && press_person(&mut r, &dict, smiths) && r.until(5, |r| shows(r, Screen::Repair));
        r.c.input.push(Intent::Shop(ask));
        let trade = popup && r.until(5, |r| shows(r, Screen::Trade));
        let shown = r.c.source.player().and_then(|p| p.trade.as_ref().map(|t| format!("{:?}", t.mode)));
        for _ in 0..60 {
            r.frame();
        }
        let ok = trade && shown.as_deref() == Some(mode);
        all &= r.step(&format!("smith_{}", mode.to_lowercase()), ok, json!({"popup": popup, "trade": shown}));
        r.c.input.push(Intent::Trade(dfo_intent::TradeAsk::Close));
        r.until(5, |r| r.c.source.player().is_some_and(|p| p.trade.is_none()));
    }
    leave(&mut r);

    // pkg-screens: a tavern keeper's press stands the tavern's window at its door (worldModes.js openTavern)
    let keepers: fn(&NpcRoute) -> bool = |r| *r == NpcRoute::Merchant { service: "tavern" };
    let opened = r.relay_opened().len();
    let pressed = press_door_to(&mut r, true, &kind(keepers));
    let inside =
        pressed && r.until(30, |r| r.online().room_at.is_some() && r.relay_opened().len() > opened && r.seat_open());
    let door = |r: &Run| r.c.source.player().and_then(|p| p.door.clone());
    let met = inside
        && press_person(&mut r, &dict, keepers)
        && r.until(5, |r| door(r).as_deref() == Some("tavern") && r.c.mounted.veiled());
    for _ in 0..30 {
        r.frame();
    }
    let shot = r.shot("tavern_open");
    // the Room press: the realm act rentRoom through the home for the room the player stands in (DFO_CHAR_HOME=1);
    // with no home the realm's line is said instead
    let said_before = r.online().driver.said.len();
    let seat = r.online().driver.room.clone();
    r.c.input.push(crate::panels::ask_named("tavern", "room", Vec::new()));
    let home = r.online().driver.home_on;
    let rented = met
        && r.until(10, |r| {
            let d = &r.online().driver;
            match home {
                true => d.acts_sent.contains(&"rentRoom") && d.acts_asked.is_empty(),
                false => d.said.len() > said_before,
            }
        });
    let rent_said: Vec<String> = r.online().driver.said.iter().skip(said_before).cloned().collect();
    all &= r.step("tavern_room", rented, json!({"room": seat, "home": home, "said": rent_said}));
    r.c.input.push(crate::panels::ask_named("tavern", "exit", Vec::new()));
    let gone = met && r.until(5, |r| door(r).is_none());
    all &= r.step(
        "tavern_keeper",
        met && gone,
        json!({"pressed": pressed, "inside": inside, "met": met, "exit": gone, "shot": shot}),
    );
    leave(&mut r);

    // 6. spells from the book, readied and released by the attack press. Wizard's Fire flies as a missile; the town
    // holds no foe the server runs, so the JS sends it nowhere either (gsMagicHost.js cast: not counted here). Light
    // lands on the caster, so its release goes up as a `cast` frame.
    let (sent, answer) = cast(&mut r, 0);
    let book: Vec<Value> = r.online().book().iter().map(|s| s["name"].clone()).collect();
    let said = json!({"book": book, "sent": sent, "answer": answer, "frame": format!("{:?}", r.c.magic.feed.frame)});
    all &= r.step("missile", !sent, said);
    let (sent, answer) = cast(&mut r, 1);
    // the seat's verdict: a `spell` frame naming the cost, with no refusal mark
    let taken = answer.iter().any(|a| a.contains(r#"\"t\":\"spell\""#) && !a.contains(r#"\"no\""#));
    // and the HUD shows the magicka the server left
    let (m, most) = r.c.source.view().hud.magicka;
    let taken = taken && m < most;
    let said = json!({"cast": r.gs_said("\"t\":\"cast\"").last(), "answer": answer, "hud": format!("{:?}", r.c.source.view().hud)});
    all &= r.step("cast", sent && taken, said);

    // 7. gather one thing: the book opens on the service's word, the nodes stand on the streamed ground, the act is
    // played at the nearest herb patch, and the harvest it asks goes to the service and comes back answered
    let open = r.until(40, |r| r.online().world.prof.book.state.open == Some(true) && !r.c.gather_nodes().is_empty());
    let feet = r.feet();
    let d2 = |n: &Node| (n.at[0] - feet[0]).powi(2) + (n.at[2] - feet[2]).powi(2);
    let nodes = r.c.gather_nodes();
    let pick = nodes.iter().filter(|n| n.kind == Kind::Herb).min_by(|a, b| d2(a).total_cmp(&d2(b))).cloned();
    let asked = open && pick.as_ref().is_some_and(|n| gather(&mut r, n, false, false));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true));
    let key = pick.map(|n| n.key).unwrap_or_default();
    let said = json!({"open": open, "nodes": nodes.len(), "node": key, "asked": asked,
        "reply": reply, "character": r.online().world.prof.character.clone()});
    all &= r.step("gather", ok, said);

    // 7b. the Professions window opened by its key reads the book the service answered: the herb's XP stands on the
    // Herbalism row (not the offline samples)
    r.c.key(KeyCode::ArrowDown, true, false);
    r.c.key(KeyCode::ArrowDown, false, false);
    let shown = r.until(5, |r| r.c.panels.shown() == Some(crate::panels::PanelId::Professions));
    for _ in 0..30 {
        r.frame();
    }
    let rows = r.c.panels.feed.professions.as_ref().map(|s| s.professions()).unwrap_or_default();
    let herb = rows.iter().find(|p| p.id == "herbalism").map(|p| p.xp_line.clone()).unwrap_or_default();
    let ok = shown && ok && !herb.is_empty() && !herb.starts_with("0 /");
    all &= r.step("professions", ok, json!({"shown": shown, "herbalism": herb, "rows": rows.len()}));
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(5, |r| !r.c.panels.is_open());

    // 8. the paper doll: the inventory opened by its key (the classic screen, or its Enhanced twin window) draws the
    // save's worn longsword and cuirass
    r.c.key(KeyCode::F6, true, false);
    r.c.key(KeyCode::F6, false, false);
    let shown = r.until(5, |r| r.c.screens.shown() == Some(Screen::Inventory) || r.c.panels.is_open());
    // a second for the window to stand up before its frame is taken
    for _ in 0..60 {
        r.frame();
    }
    let worn = r.c.source.player().map(|p| crate::doll::doll_key(p).3).unwrap_or_default();
    let ok = shown && worn.len() == 2;
    all &= r.step("paper_doll", ok, json!({"shown": shown, "worn": format!("{worn:?}")}));
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(5, |r| r.c.screens.shown().is_none() && !r.c.panels.is_open());

    // 9. the windows read the world's rows, never the viewer's samples: the held map's sheet stands the player on the
    // save's pixel, the transport pane reads the save's items, the spellbook lists the save's book and the notebook
    // opens on the save's notes
    // online, the chat window reads the net world's own log (panels::social::feed_chat): a sample is a chat that
    // shows other lines than that log's; the notice board is the town's own read
    let tabbed = |c: &dyn ChatState| c.tabs().iter().map(|t| c.lines(&t.id)).collect::<Vec<_>>();
    let chat = r.c.panels.feed.chat.as_deref().map(tabbed);
    let log = tabbed(&r.online().world.chat);
    let samples = chat.is_some_and(|c| c != log); // pkg-panels-open: the board is fed online now
    let me = r.c.panels.feed.held.as_ref().and_then(|h| h.player());
    let on_pixel = me.is_some_and(|(x, y, _)| (x.floor() as i64, y.floor() as i64) == px);
    let transport = r.c.panels.feed.transport.is_some();
    let (skin, player) = (r.c.skin(), r.c.source.player().cloned().unwrap_or_default());
    let opened = r.c.panels.open(crate::panels::PanelId::HeldMap, skin, &player);
    // the sheet is made at its first draw and rises over the frames after it
    let target = dfo_ui::gpu::offscreen_target(&r.gpu, W, H);
    r.c.draw(&r.gpu, &target.create_view(&Default::default()), W, H);
    for _ in 0..60 {
        r.frame();
    }
    let ok = !samples && on_pixel && transport && opened;
    let said = json!({"samples": samples, "player": me, "pixel": px, "transport": transport, "opened": opened,
        "ink": r.c.panels.feed.ink.is_some(), "places": r.c.panels.feed.held.as_ref().map(|h| h.find_rows().len())});
    all &= r.step("held_map", ok, said);
    r.c.panels.close();
    let book: Vec<Value> = r.online().book().iter().map(|s| s["name"].clone()).collect();
    let spells: Vec<String> = player.spells.iter().map(|s| s.name.clone()).collect();
    let shown = r.c.screens.open(Screen::Spellbook, &crate::screens::Ctx::of(&*r.c.source));
    for _ in 0..30 {
        r.frame();
    }
    let ok = shown && !spells.is_empty() && book.iter().map(|n| n.as_str().unwrap_or_default()).eq(spells.iter());
    all &= r.step("spellbook", ok, json!({"shown": shown, "book": book, "rows": spells}));
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(5, |r| r.c.screens.shown().is_none());
    let shown = r.c.screens.open(Screen::Notebook, &crate::screens::Ctx::of(&*r.c.source));
    for _ in 0..30 {
        r.frame();
    }
    let notes = r.c.source.player().map(|p| (p.notes.len(), p.quests.len()));
    all &= r.step("journal", shown, json!({"shown": shown, "notes_quests": notes}));
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(5, |r| r.c.screens.shown().is_none());

    // 10. a trip over land asked on the travel map is refused with the lane's words, and nothing goes up for it
    let sent = (r.relay_sent.lock().unwrap().len(), r.gs_said("travel").len());
    r.c.input.push(Intent::Travel { px: px.0 as i32 + 40, py: px.1 as i32 });
    let refusal = dfo_realm::online::lane::ONLINE_LAND_TRAVEL_REFUSAL;
    let said_it = r.until(5, |r| r.c.hud.as_ref().is_some_and(|h| h.text.lines.iter().any(|l| l == refusal)));
    let stayed = at(&r);
    let ok = said_it && stayed && r.gs_said("travel").len() == sent.1;
    let said = json!({"refused": said_it, "stayed": stayed, "place": format!("{:?}", r.c.source.view().place),
        "relay_frames": r.relay_sent.lock().unwrap().len() - sent.0});
    all &= r.step("travel_refused", ok, said);

    // 10b. psea: the sea's boards are read from the account service for the picked character: the season's and the
    // bounty's each answered with a board or a refusal's sentence, never left asking
    let ask = |v: &str| crate::hosts::combat::ask("account", v, vec![]);
    r.c.input.push(ask("sea-season"));
    r.c.input.push(ask("sea-bounty"));
    let heard = |b: &crate::hosts::combat::sea::Board| b.board.is_some() || b.line.is_some();
    let ok = r.until(20, |r| heard(&r.c.combat.sea.season) && heard(&r.c.combat.sea.bounty));
    let (s, b) = (&r.c.combat.sea.season, &r.c.combat.sea.bounty);
    let said = json!({"season": s.board, "season_line": s.line, "bounty": b.board, "bounty_line": b.line});
    all &= r.step("sea_boards", ok, said);

    // psea: the Holdings tab's sea windows over the save's ledgers: the captain's stars and the Fleet page open on
    // the world's rows (the save's captain ledger and fleet ledger), and the ether chart's word stands at the pixel
    let (skin, player) = (r.c.skin(), r.c.source.player().cloned().unwrap_or_default());
    let feed = &r.c.panels.feed;
    let level = feed.captain.as_ref().map(|c| c.captain.level);
    let ships = feed.fleet.as_deref().map(|f| f.ships().len());
    let chart = feed.chart.as_deref().map(|c| (c.word().px, c.word().py, c.word().charted.len()));
    let stars = r.c.panels.open(crate::panels::PanelId::Captain, skin, &player);
    r.frame();
    r.c.panels.close();
    let fleet = r.c.panels.open(crate::panels::PanelId::Fleet, skin, &player);
    r.frame();
    r.c.panels.close();
    let ok = level.is_some() && ships.is_some() && chart.is_some() && stars && fleet;
    let said = json!({"captain_level": level, "ships": ships, "chart": chart, "stars": stars, "fleet": fleet});
    all &= r.step("sea_holdings", ok, said);

    // 11. rejoin: the connection made again from scratch (a new online world on the same store, so the kept session
    // lists at once), the character entered once more, and the book read again from the account service stands the
    // harvested node taken, as it stood before
    let taken = |r: &mut Run| ["herbs", "food"].map(|h| r.online().world.prof.book.taken(&key, h));
    let before = taken(&mut r);
    r.c.source = Box::new(online(&r.relay_sent, &r.gs_sent));
    let listed = r.until(30, |_| front.lock().stage == Stage::Pick);
    front.lock().key(Key::Enter);
    let entered =
        listed && r.until(30, |_| front.lock().stage == Stage::Playing) && r.until(60, |r| at(r) && r.seat_open());
    let read = entered && r.until(40, |r| r.online().world.prof.book.state.open == Some(true));
    let after = taken(&mut r);
    let ok = read && before.contains(&true) && after == before;
    let said = json!({"listed": listed, "entered": entered, "read": read, "node": key, "before": before,
        "after": after, "relay": r.relay_opened(), "note": front.lock().note.clone()});
    all &= r.step("rejoin", ok, said);

    // 12. hunt: a kill of mine stamps a body where it fell (the town holds no foe the server runs, so the stamp the
    // encounter pool's word makes is made here at the feet), the Skinning Knife's trace is played over it under Gentle
    // acts, and the hide's harvest goes to the service and comes back answered
    let feet = r.feet();
    let now_ms = super::driver_wall_s() * 1000.0;
    // the first foe whose hide a rank 0 hunter may take
    let foe = (0..256).find(|m| hide_of_foe(*m as f64).is_some_and(|h| h.tier == 1.0)).unwrap_or(0);
    let at = [feet[0] + 1.0, feet[1], feet[2]];
    let mut bodies = Bodies::default();
    bodies.stamp(1, foe, now_ms, std::array::from_fn(|_| (super::prof::dice() * 256.0) as u8));
    let lies =
        dfo_rulesq::hunt_bodies::PoolFoe { dead: true, corpse: true, entity: Some(1), at: Some(at), loot_key: None };
    let body = bodies.nodes("street", &[lies], &[SKINNING_KNIFE.template_index], now_ms).pop();
    r.online().driver.last_harvest = None;
    let asked = body.as_ref().is_some_and(|n| gather(&mut r, n, true, false));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true) && v["data"]["kind"] == json!("hide"));
    let said = json!({"foe": foe, "node": body.map(|n| n.key), "asked": asked, "reply": reply});
    all &= r.step("hunt", ok, said);

    // 13. fish: the net's cast stands at the player's pixel on its streamed ground (the town has no water to swim in,
    // so the swimming body is said here), the net's act is played there under Gentle acts, and the haul's harvest
    // goes to the service and comes back answered
    let here = r.c.source.view().place.as_ref().and_then(Place::pixel);
    let ground = here.and_then(|p| r.c.gather_stood().into_iter().find(|s| (s.x, s.y) == p));
    let feet = r.feet();
    let now_ms = super::driver_wall_s() * 1000.0;
    let cast = ground.as_ref().and_then(|s| {
        let a = Angler {
            pixel: (s.x, s.y),
            climate: s.climate,
            region: s.region,
            in_water: true,
            eye: [feet[0], feet[1] + 1.6, feet[2]],
            fwd: [0.0, 0.0, 1.0],
        };
        Casts::default().node(&a, &[ft::FISHING_NET], now_ms, |_| false, super::prof::dice)
    });
    r.online().driver.last_harvest = None;
    let asked = cast.as_ref().is_some_and(|n| gather(&mut r, n, true, false));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true) && v["data"]["kind"] == json!("fish"));
    let schools = r.c.gather_schools();
    let said = json!({"pixel": here, "node": cast.map(|n| n.key), "asked": asked, "reply": reply, "schools": schools});
    all &= r.step("fish", ok, said);

    // 14. the world and town rows: the town panel, the held town sheet, the transport window and the Portal Book
    all &= pworld(&mut r);

    // 14b. the open package's windows, each by the JS's own door // pkg-panels-open
    all &= popen(&mut r, &kind(halls), &dict); // pkg-panels-open

    // 15. fell: the nearest common tree's chop is played (the test save carries no Wood-Axe, so one is said to be in
    // the pack, as the hunt's knife is); once the service counts its logs taken, the tree leaves the nodes (no mark,
    // no prompt) and its own flat sinks from the ground, its stump stood where it grew
    let feet = r.feet();
    let d2 = |n: &Node| (n.at[0] - feet[0]).powi(2) + (n.at[2] - feet[2]).powi(2);
    let nodes = r.c.gather_nodes();
    let pick =
        nodes.iter().filter(|n| n.kind == Kind::Tree && n.tier <= 1.0).min_by(|a, b| d2(a).total_cmp(&d2(b))).cloned();
    r.online().driver.pack.push(ft::WOOD_AXE);
    r.online().driver.last_harvest = None;
    let asked = pick.as_ref().is_some_and(|n| gather(&mut r, n, true, true));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let plan = pick.as_ref().map(|n| {
        let o = r.online();
        let rows = BookRows {
            book: &o.world.prof.book,
            nodes: Vec::new(),
            pack: o.driver.pack.clone(),
            harvested: Default::default(),
            gentle: true,
            tired: false,
            cards: false,
            collider: None,
            schools: Vec::new(),
            look: ([0.0; 3], [0.0, 0.0, 1.0]),
            firm: None,
            rarity: true,
        };
        let p = crate::hosts::gather::tree::plan(n, &rows);
        format!("{} ({}, ready {})", p.verb, p.rest, p.ready)
    });
    let key = pick.map(|n| n.key).unwrap_or_default();
    let sunk = answered && r.until(20, |r| r.c.felled_trees() > 0 && r.c.gather_nodes().iter().all(|n| n.key != key));
    let ok = sunk && reply.as_ref().is_some_and(|v| v["ok"] == json!(true));
    let said = json!({"trees": nodes.iter().filter(|n| n.kind == Kind::Tree).count(), "node": key, "plan": plan, "asked": asked,
        "reply": reply, "felled": r.c.felled_trees()});
    all &= r.step("fell", ok, said);

    // 16. the trade rows: the Notice's Market tab, /breach's start window, the bounty board, the Vendors tab
    all &= ptrade(&mut r); // pkg-panels-trade

    let report = Path::new(&run_file).with_file_name("local-play.json");
    write_report(&report, &r);
    assert!(all, "a step failed: {}", report.display());
}

/// The world's window `s` is up: the world holds it open and a window (the classic screen or its Enhanced twin)
/// stands for it.
fn shows(r: &Run, s: Screen) -> bool {
    let Some(p) = r.c.source.player() else { return false };
    let held = match s {
        Screen::Talk => p.talk.is_some(),
        Screen::Trade => p.trade.is_some(),
        Screen::Repair => p.shop.as_ref().is_some_and(|s| s.kind == dfo_intent::ShopKind::Repair),
        _ => p.shop.is_some(),
    };
    held && (r.c.screens.shown() == Some(s) || r.c.panels.is_open())
}

/// Into the nearest building whose room `room` takes, its person whose route `want` takes pressed, until the
/// world's window `s` is up: whether it came, and what was seen.
fn visit(
    r: &mut Run,
    room: &dyn Fn(&WayDoor) -> bool,
    dict: &dfo_assets::faction::FactionFile,
    want: fn(&NpcRoute) -> bool,
    s: Screen,
) -> (bool, Value) {
    let opened = r.relay_opened().len();
    let pressed = press_door_to(r, true, room);
    let inside =
        pressed && r.until(30, |r| r.online().room_at.is_some() && r.relay_opened().len() > opened && r.seat_open());
    let met = inside && press_person(r, dict, want) && r.until(5, |r| shows(r, s));
    for _ in 0..60 {
        r.frame();
    }
    let place = format!("{:?}", r.c.interior.shown());
    (met, json!({"pressed": pressed, "inside": inside, "met": met, "place": place, "room": r.online().driver.room}))
}

/// An Activate pressed at the room's first person whose route `want` takes, from a metre and a half off them.
fn press_person(r: &mut Run, dict: &dfo_assets::faction::FactionFile, want: fn(&NpcRoute) -> bool) -> bool {
    let Some(Place::Interior { block, record }) = r.c.interior.shown().cloned() else { return false };
    let a2 = dfo_assets::arena2_path().unwrap();
    let room: RoomPeople = people::room_people(&a2, &block, record).unwrap_or_default();
    let Some(p) = room.people.iter().find(|p| want(&people::route_in(dict, p.faction_id, &room))) else { return false };
    let eye = [p.at[0], p.at[1], p.at[2] - 1.5].map(|v| v as f32);
    let n = r.c.interior.take_door(vec![Intent::Activate], r.c.source.view().place.as_ref(), eye, [0.0, 0.0, 1.0]);
    n.is_empty()
}

/// Every window closed, then out through the room's door (when in one).
fn leave(r: &mut Run) {
    let closed = |r: &mut Run| r.c.screens.shown().is_none() && !r.c.panels.is_open();
    // Escape with nothing up opens the pause window, so it is pressed only while a window still stands.
    if !r.until(1, closed) {
        r.c.key(KeyCode::Escape, true, false);
        r.c.key(KeyCode::Escape, false, false);
        r.until(3, closed);
    }
    let opened = r.relay_opened().len();
    let inside = r.online().room_at.is_some();
    if inside && press_door(r, false) {
        r.until(30, |r| r.online().room_at.is_none() && r.relay_opened().len() > opened && r.seat_open());
    }
}

/// The world and town rows (parity-world): each answers a step.
fn pworld(r: &mut Run) -> bool {
    let mut all = true;
    // the town panel under the compass names the save's town (MAPS's row on the player's pixel)
    let shown = r.until(5, |r| r.c.panels.feed.town_panel.is_some());
    let town = r.c.panels.feed.town_panel.clone();
    let shot = r.shot("town_panel");
    let here = r.online().window_rows().town.map(|t| (t.name, t.px, t.py));
    let ok = shown && town.as_ref().zip(here.as_ref()).is_some_and(|(t, h)| !t.name.is_empty() && t.name == h.0);
    all &= r.step("town_panel", ok, json!({"town": format!("{town:?}"), "maps_row": here, "shot": shot}));
    // the held town sheet stands the player in the save's town, under its name
    let (skin, player) = (r.c.skin(), r.c.source.player().cloned().unwrap_or_default());
    let title = r.c.panels.feed.town.as_ref().map(|t| t.title());
    let opened = r.c.panels.open(crate::panels::PanelId::HeldTown, skin, &player);
    // the sheet is made at its first draw and rises over the frames after it
    r.shot("held_town_first");
    for _ in 0..60 {
        r.frame();
    }
    let shot = r.shot("held_town");
    let me = r.c.panels.feed.town.as_ref().and_then(|t| t.player()).map(|b| (b.x, b.y));
    let ok = opened && title.as_deref() == here.as_ref().map(|h| h.0.as_str()) && me.is_some();
    all &= r.step("held_town", ok, json!({"opened": opened, "title": title, "player": me, "shot": shot}));
    r.c.panels.close();
    // the Transport key opens the transport window on the street
    r.c.input.push(Intent::Transport);
    let ok = r.until(5, |r| r.c.panels.shown() == Some(crate::panels::PanelId::Transport));
    all &= r.step("transport", ok, json!({"shown": format!("{:?}", r.c.panels.shown())}));
    r.c.panels.close();
    // the save's Portal Book used from the pack stands its box with the save's spots and stones
    let entity = r.online().driver.entity.clone().unwrap_or_default();
    let ids = entity["items"].as_array().cloned().unwrap_or_default();
    let book = ids
        .iter()
        .filter_map(|i| i["id"].as_f64())
        .find(|&id| crate::hosts::windows::portal_book::book_of(&entity, id as u64).is_some());
    match book {
        Some(id) => {
            r.c.input.push(Intent::UseItem { item: id as u64 });
            let ok = r.until(5, |r| r.c.windows.portal_book.open.is_some());
            let open = format!("{:?}", r.c.windows.portal_book.open);
            all &= r.step("portal_book", ok, json!({"item": id, "open": open}));
            r.c.key(KeyCode::Escape, true, false);
            r.c.key(KeyCode::Escape, false, false);
        }
        None => all &= r.step("portal_book", true, json!({"skipped": "the save carries no Portal Book"})),
    }
    all
}

// pkg-panels-open: begin
/// A window pressed open waits up to five seconds, stands a second, and leaves a frame.
fn up(r: &mut Run, id: crate::panels::PanelId, name: &str) -> (bool, String) {
    let shown = r.until(5, |r| r.c.panels.shown() == Some(id));
    for _ in 0..60 {
        r.frame();
    }
    (shown, r.shot(name))
}

fn shut(r: &mut Run) {
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(3, |r| r.c.screens.shown().is_none() && !r.c.panels.is_open());
    r.c.panels.close();
}

/// The open package's rows: each window opened the way the JS opens it, reading what the services sent.
fn popen(r: &mut Run, hall: &dyn Fn(&WayDoor) -> bool, dict: &dfo_assets::faction::FactionFile) -> bool {
    use crate::panels::{ask_named, PanelId};
    let mut all = true;
    let ask = |s: &str, v: &str, a: &[&str]| ask_named(s, v, a.iter().map(|x| x.to_string()).collect());
    // world.js keydown Rest -> toggleRest: the Rest window over the world's own vitals
    r.c.key(KeyCode::KeyR, true, false);
    r.c.key(KeyCode::KeyR, false, false);
    let (shown, shot) = up(r, PanelId::Rest, "rest");
    let vitals = r.c.panels.feed.rest.as_ref().and_then(|s| s.vitals());
    let ok = shown && vitals.as_ref().is_some_and(|v| v.max_health > 0.0);
    all &= r.step("rest", ok, json!({"shown": shown, "vitals": format!("{vitals:?}"), "shot": shot}));
    shut(r);
    // world.js openNoticeBoard: the town panel's Notice press, the board read from the hub
    r.c.panels.layers.town_presses.push(dfo_ui_hud::town_panel::TownPress::Notice);
    let (shown, _) = up(r, PanelId::Notice, "notice_first");
    for _ in 0..120 {
        r.frame();
    }
    let shot = r.shot("notice");
    let board = r.c.panels.feed.notice.as_ref().map(|n| n.board());
    let ok = shown && board.as_ref().is_some_and(|b| !b.town.is_empty());
    let said = json!({"shown": shown, "town": board.as_ref().map(|b| b.town.clone()),
        "notices": board.as_ref().map(|b| b.notices.len()), "rumour": board.as_ref().map(|b| b.rumour.clone()), "shot": shot});
    all &= r.step("notice", ok, said);
    shut(r);
    // wardrobeDoor.js: the counter's Wardrobe row, the save's worn pieces
    r.c.input.push(Intent::Shop(dfo_intent::ShopAsk::Wardrobe));
    let (shown, shot) = up(r, PanelId::Wardrobe, "wardrobe");
    let pieces = r.c.panels.feed.wardrobe.as_ref().map(|w| w.pieces().len()).unwrap_or_default();
    all &= r.step("wardrobe", shown && pieces > 0, json!({"shown": shown, "pieces": pieces, "shot": shot}));
    shut(r);
    // enhancedMenu.js PAUSE_TABS growth: the level from the account
    r.c.input.push(ask("pause", "PauseTab", &["growth"]));
    let (shown, shot) = up(r, PanelId::Growth, "growth");
    let level = r.c.panels.feed.growth.as_ref().map(|g| g.level());
    let ok = shown && level.as_ref().is_some_and(|l| !l.none && l.level > 0);
    let said = json!({"shown": shown, "level": level.as_ref().map(|l| l.level), "shot": shot});
    all &= r.step("growth", ok, said);
    // growthTab.js openFirmament: over the Growth page, the account's sky record (firmamentBook.js read on Growth)
    let record = r.until(15, |r| r.c.panels.feed.firmament.is_some());
    r.c.input.push(ask("growth", "OpenFirmament", &[]));
    let (shown, shot) = up(r, PanelId::Firmament, "firmament");
    let nodes = r.c.panels.feed.firmament.as_ref().map(|f| (f.nodes().len(), f.purse()));
    let ok = shown && nodes.is_some_and(|(n, _)| n > 0);
    let who = r.online().world.books.social.character.clone(); // pkg-panels-open
    let said = json!({"shown": shown, "record": record, "nodes_purse": nodes, "character": who, "shot": shot}); // pkg-panels-open
    all &= r.step("firmament", ok, said); // pkg-panels-open
    shut(r);
    // enhancedMenu.js PAUSE_TABS family: the tree
    r.c.input.push(ask("pause", "PauseTab", &["family"]));
    let (shown, shot) = up(r, PanelId::Family, "family");
    let tree = r.c.panels.feed.family.as_ref().map(|f| f.tree().map(|t| t.plates.len()));
    // pkg-panels-open: online a fresh character with no house is refused (netfeed_acct.rs Family::tree, NoFamily::Online)
    // and the panel says noFamilyLine's online line; a house's tree still passes
    use dfo_ui_social::family::{no_family_line, NoFamily}; // pkg-panels-open
    let line = tree.as_ref().and_then(|t| t.as_ref().err()).map(|e| no_family_line(*e)); // pkg-panels-open
    let refused =
        matches!(tree, Some(Err(NoFamily::Online))) && line.as_deref().is_some_and(|l| l.contains("no house")); // pkg-panels-open
    let ok = shown && (refused || matches!(tree, Some(Ok(n)) if n > 0)); // pkg-panels-open
    all &= r.step("family", ok, json!({"shown": shown, "tree": format!("{tree:?}"), "line": line, "shot": shot})); // pkg-panels-open
    shut(r);
    // marketTab.js listForm: the market's List press opens the pack picker
    r.c.input.push(ask("market", "List", &[]));
    let (shown, shot) = up(r, PanelId::PackPick, "packpick");
    all &= r.step("pack_picker", shown, json!({"shown": shown, "shot": shot}));
    shut(r);
    // guildServices.js guildServiceSpellMaker: a hall's service row, where the town holds a hall
    let wants: fn(&NpcRoute) -> bool = |r| matches!(r, NpcRoute::GuildService { building_faction_id: 40, .. });
    let (met, said) = visit(r, hall, dict, wants, Screen::Hall);
    if met {
        r.c.input.push(Intent::Shop(dfo_intent::ShopAsk::Service));
        let (shown, shot) = up(r, PanelId::SpellMaker, "spellmaker");
        // spellMakerWindow.js buy: the Buy press's act, one effect at its blank settings, to the character's home
        let made = r.c.source.player().map_or(0, |p| p.spells.len()); // pkg-panels-open
        let sent = r.relay_sent.lock().unwrap().len(); // pkg-panels-open
        let e = dfo_rulesf::systems::spell::spell_effects::spell_maker_groups()[0]; // pkg-panels-open
        let e = dfo_rulesf::systems::spell::spell_effects::spell_maker_subgroups(e)[0]; // pkg-panels-open
        let mut row = vec![e.kind as i64, e.sub_type as i64]; // pkg-panels-open
        row.extend([1; 11]); // pkg-panels-open
        let args = vec![json!([row]).to_string(), "0".into(), "4".into(), "Local Spark".into(), "3".into()]; // pkg-panels-open
        r.c.input.push(ask_named("spellmaker", "spellMake", args)); // pkg-panels-open
        let went = |r: &Run| {
            r.relay_sent.lock().unwrap()[sent..].iter().any(|t| t.contains(r#""t":"do""#) && t.contains("spellMake"))
        }; // pkg-panels-open
        let reached = r.until(10, |r| went(r)); // pkg-panels-open
        let did = reached && r.until(20, |r| r.c.source.player().is_some_and(|p| p.spells.len() > made)); // pkg-panels-open
        let heard = r.online().driver.said.clone(); // pkg-panels-open
        let said =
            json!({"visit": said, "shown": shown, "shot": shot, "do_sent": reached, "book_grew": did, "said": heard}); // pkg-panels-open
        all &= r.step("spell_maker", shown && reached && did, said); // pkg-panels-open: the Buy settles (GS_GRANT_KEY)
    } else {
        r.step("spell_maker", true, json!({"skipped": "no guild hall reached in the save's town", "visit": said}));
    }
    leave(r);
    all
}
// pkg-panels-open: end
/// The trade rows (pkg-panels-trade): each answers a step.
fn ptrade(r: &mut Run) -> bool {
    let mut all = true;
    let ui = |screen: &str, verb: &str, args: Vec<String>| {
        Intent::Ui(dfo_intent::UiAsk { screen: screen.into(), verb: verb.into(), args })
    };
    let (skin, player) = (r.c.skin(), r.c.source.player().cloned().unwrap_or_default());
    // the Notice's Market tab: its view's read (marketTab.js load) goes to the local service and its rows come back
    let opened = r.c.panels.open(crate::panels::PanelId::Market, skin, &player);
    // the Goods view in gold, where the seeded gear listing stands (servers.mjs `pkg-panels-trade`)
    let q = dfo_ui_social::market::MarketQuery {
        view: dfo_ui_social::market::MarketView::Goods,
        gold: true,
        ..Default::default()
    };
    let q = format!("{q:?}");
    r.c.input.push(ui("market", "Read", vec![q]));
    let heard =
        r.until(20, |r| r.online().world.trade.market.is_some() || r.online().world.trade.market_fail.is_some());
    let t = r.online().world.trade.clone();
    let rows = t.market.as_ref().map(|(d, _)| dfo_net::ui::inbound_trade::market_rows(d).len());
    // the seeded listing (servers.mjs `pkg-panels-trade`) comes back as a row and the panel draws a frame on it
    for _ in 0..10 {
        r.frame();
    }
    let ok = opened && heard && rows.is_some_and(|n| n >= 1);
    let said = json!({"opened": opened, "rows": rows, "fail": t.market_fail, "data": t.market.map(|(d, _)| d)});
    all &= r.step("market", ok, said);
    r.c.panels.close();
    // `/breach` in the chat opens the start window, and its preflight (/v1/eg/starts) answers the keys
    r.c.input.push(ui("chat", "Send", vec!["local".into(), "/breach".into()]));
    let shown = r.until(10, |r| r.c.panels.feed.eg_start.is_some());
    let keyed =
        shown && r.until(20, |r| r.online().world.trade.eg_starts.as_ref().is_some_and(|s| s.get("keys").is_some()));
    let starts = r.online().world.trade.eg_starts.clone();
    let ok = shown && keyed;
    all &=
        r.step("breach", ok, json!({"shown": shown, "panel": format!("{:?}", r.c.panels.shown()), "starts": starts}));
    r.c.input.push(ui("egstart", "Close", vec![]));
    r.until(3, |r| r.c.panels.feed.eg_start.is_none());
    r.c.panels.close();
    // the bounty board's feed fills outside the town's walls (bountyHost.js boardRows) and its window opens on it
    let fed = r.until(5, |r| r.c.panels.feed.bounty.is_some());
    let opened = fed && r.c.panels.open(crate::panels::PanelId::Bounty, skin, &player);
    for _ in 0..30 {
        r.frame();
    }
    all &= r.step(
        "bounty",
        fed && opened,
        json!({"fed": fed, "opened": opened, "panel": format!("{:?}", r.c.panels.shown())}),
    );
    r.c.panels.close();
    // the Vendors tab's read (vendorTab.js load) is sent to the local service and answered
    let before = r.online().world.trade.vendors_heard;
    r.c.input.push(ui("vendors", "Read", vec![]));
    let heard = r.until(20, |r| r.online().world.trade.vendors_heard > before);
    let answer = r.online().world.trade.vendors.clone();
    // the seeded stall's ware is a row of the region's traders
    let rows = answer.as_ref().and_then(|a| a["data"]["rows"].as_array()).map_or(0, Vec::len);
    let opened = r.c.panels.open(crate::panels::PanelId::Vendors, skin, &player);
    for _ in 0..10 {
        r.frame();
    }
    all &= r.step(
        "vendors",
        heard && opened && rows >= 1,
        json!({"heard": heard, "opened": opened, "rows": rows, "answer": answer}),
    );
    r.c.panels.close();
    all
}

/// The dungeon loot claim, run with LOCAL_PLAY_START=dungeon (tools/local-play/run.sh): the save stands in the start
/// dungeon, the run walks to a foe the game server holds and fights it down, Activates its body, takes the first row
/// and closes the window, and the claim must go up and the server's verdict (`y`) come back.
#[test]
fn local_play_dungeon() {
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    if servers["start"] != json!("dungeon") {
        return eprintln!("skipped: the servers stand the save in town (LOCAL_PLAY_START=dungeon)");
    }
    for k in ["account", "relay", "gs"] {
        let u = servers[k].as_str().unwrap();
        assert!(u.contains("//127.0.0.1:"), "the run reaches local servers only: {k} {u}");
    }
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    let shots = Path::new(&run_file).parent().unwrap().join("shots-dungeon");
    std::fs::create_dir_all(&shots).unwrap();
    let relay_sent: Arc<Mutex<Vec<String>>> = Arc::default();
    let gs_sent: Arc<Mutex<Vec<String>>> = Arc::default();
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(AcctSpy(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)))), // pkg-panels-open
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&relay_sent))),
        gs_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&gs_sent))),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let world = OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap());
    let gpu = Gpu::headless().expect("a GPU adapter");
    let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(world), Some(a), true, W as f32 / H as f32);
    c.front = Some(front.clone());
    let mut r = Run { c, gpu, shots, shot_n: 0, relay_sent, gs_sent, steps: Vec::new() };
    let report = Path::new(&run_file).with_file_name("local-play-dungeon.json");

    {
        let mut f = front.lock();
        f.text(servers["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(servers["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    let ok = r.until(30, |_| front.lock().stage == Stage::Pick);
    front.lock().key(Key::Enter);
    let ok = ok && r.until(30, |_| front.lock().stage == Stage::Playing);
    let inside = |r: &Run| matches!(r.c.source.view().place, Some(Place::Dungeon { .. }));
    let ok = ok && r.until(90, |r| inside(r) && r.seat_open());
    let said = json!({"place": format!("{:?}", r.c.source.view().place), "seat_open": r.seat_open()});
    let entered = r.step("enter_dungeon", ok, said);
    if !entered {
        write_report(&report, &r);
        panic!("the save never stood in the dungeon with a seat: {}", report.display());
    }

    // a foe the server holds: the pool's nearest living one
    // the dungeon's held foes, as the server's last `foes` frame lays them (`i`, feet `f`, dead `d`)
    let foes_heard = |r: &Run| -> Vec<(u64, [f64; 3], bool)> {
        let sent = r.gs_sent.lock().unwrap();
        let last = sent.iter().rev().find(|t| t.starts_with("heard Text") && t.contains("\\\"t\\\":\\\"foes\\\""));
        let Some(text) = last.and_then(|t| t.find('"').map(|a| &t[a..])) else { return Vec::new() };
        let Ok(json) = serde_json::from_str::<String>(text.trim_end_matches(')')) else { return Vec::new() };
        let v: Value = serde_json::from_str(&json).unwrap_or_default();
        v["data"]["f"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| {
                let at = f["f"].as_array()?;
                let p = [at.first()?.as_f64()?, at.get(1)?.as_f64()?, at.get(2)?.as_f64()?];
                Some((f["i"].as_u64()?, p, f["d"].as_u64() == Some(1)))
            })
            .collect()
    };
    let held = |r: &mut Run| {
        let feet = r.feet();
        let d = |p: [f64; 3]| (0..3).map(|a| (p[a] - feet[a]).powi(2)).sum::<f64>().sqrt(); // a foe on another floor is far
        foes_heard(r).into_iter().filter(|f| !f.2).map(|f| (f.0, f.1)).min_by(|a, b| d(a.1).total_cmp(&d(b.1)))
    };
    let ok = r.until(60, |r| held(r).is_some());
    let first = held(&mut r);
    r.step("held_foe", ok, json!({"foe": first.map(|f| f.0), "at": first.map(|f| f.1)}));

    // walk to it and swing until it falls, facing it each frame
    let mut killed = None;
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(180) {
        let Some((k, at)) = held(&mut r) else { break };
        let feet = r.feet();
        let d = [at[0] - feet[0], at[1] + 1.0 - (feet[1] + 1.6), at[2] - feet[2]];
        let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
        (r.c.input.yaw, r.c.input.pitch) = (d[0].atan2(d[2]) as f32, d[1].atan2(flat) as f32); // a pushed Look is overridden by the input's own
        r.c.key(KeyCode::KeyW, flat > 1.6, false);
        if flat <= 2.4 {
            r.c.input.push(Intent::Attack);
        }
        for _ in 0..6 {
            r.frame();
        }
        if foes_heard(&r).iter().any(|f| f.0 == k && f.2) {
            killed = Some(k);
            break;
        }
    }
    r.c.key(KeyCode::KeyW, false, false);
    let ok = killed.is_some();
    r.step("kill_held_foe", ok, json!({"foe": killed, "hits": r.gs_said("\"t\":\"hit\"").len()}));

    // its body: shut until the server's list comes, then Activate, take the first row, close
    let k = killed.unwrap_or(u64::MAX);
    // a layout foe's body is the room's container `corpse:N`, laid on the server's loot word
    let canon = format!("corpse:{k}");
    let filled = r.until(30, |r| {
        r.gs_sent
            .lock()
            .unwrap()
            .iter()
            .any(|t| t.starts_with("heard ") && t.contains(&format!("\\\"k\\\":\\\"{canon}\\\"")))
    });
    let claims = r.gs_said("\"t\":\"claim\"").len();
    let heard = r.gs_sent.lock().unwrap().len();
    if filled {
        if let Some(at) = r.c.combat.gs.game.pool.get(k).map(|f| f.feet) {
            let feet = r.feet();
            let d = [at[0] - feet[0], at[1] - (feet[1] + 1.6), at[2] - feet[2]];
            let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
            (r.c.input.yaw, r.c.input.pitch) = (d[0].atan2(d[2]) as f32, d[1].atan2(flat) as f32);
            // a pushed Look is overridden by the input's own
        }
        r.c.input.push(Intent::Activate);
        r.frame();
        let ui = |verb: &str, args: &[&str]| {
            Intent::Ui(dfo_intent::UiAsk {
                screen: crate::hosts::windows::corpse::SCREEN.into(),
                verb: verb.into(),
                args: args.iter().map(|a| a.to_string()).collect(),
            })
        };
        r.c.input.push(ui("open", &[&canon]));
        r.frame();
        r.c.input.push(ui("take", &["0", "1"]));
        r.frame();
        r.c.input.push(ui("close", &[]));
    }
    r.step("body_opened", filled, json!({"body": canon, "window": format!("{:?}", r.c.windows.corpse.window.open)}));
    let sent = filled && r.until(10, |r| r.gs_said("\"t\":\"claim\"").len() > claims);
    let frame = r.gs_said("\"t\":\"claim\"").last().cloned();
    r.step("claim_up", sent, json!({"frame": frame}));
    let verdict =
        |r: &Run| r.gs_sent.lock().unwrap()[heard..].iter().any(|t| t.starts_with("heard ") && t.contains("\\\"y\\\""));
    let answered = sent && r.until(15, |r| verdict(r));
    let after: Vec<String> = r.gs_sent.lock().unwrap()[heard..]
        .iter()
        .filter(|t| t.starts_with("heard ") && t.contains("loot"))
        .cloned()
        .collect();
    r.step("y_verdict", answered, json!({"heard": after, "pending": r.c.gs.bodies.pending()}));
    write_report(&report, &r);
    assert!(answered, "the dungeon loot claim was not answered: {}", report.display());
}

/// The book's spell `index` readied and cast by the attack press: whether a `cast` frame went up within ten seconds,
/// and what the seat said in the second after.
fn cast(r: &mut Run, index: u32) -> (bool, Vec<String>) {
    let casts = r.gs_said("\"t\":\"cast\"").len();
    r.c.input.push(Intent::ReadySpell { spell: index });
    r.frame();
    r.c.input.push(Intent::Attack);
    let sent = r.until(5, |r| r.gs_said("\"t\":\"cast\"").len() > casts);
    let heard = r.gs_sent.lock().unwrap().len();
    for _ in 0..60 {
        r.frame();
    }
    let answer = r.gs_sent.lock().unwrap()[heard..].iter().filter(|t| t.starts_with("heard ")).cloned().collect();
    (sent, answer)
}

/// The steps and both sockets' traffic, for the report.
fn write_report(path: &Path, r: &Run) {
    let (relay, gs) = (r.relay_sent.lock().unwrap().clone(), r.gs_sent.lock().unwrap().clone());
    let v = json!({"steps": r.steps, "relay": relay, "gs": gs});
    std::fs::write(path, serde_json::to_string_pretty(&v).unwrap()).unwrap();
}

/// The gathering host's act at node `n`, played from a stance a metre and a half off it with the eye on its aim
/// point: E pressed, then held until the act asks its harvest, which goes up through the client's input. Whether it
/// asked one.
/// `gentle` plays it under the Gentle acts setting (the knife's line held, not drawn; the net's tug taken by itself);
/// `strike` swings each frame too (an axe's chops, a pick's blows: each lands once the last swing is down).
fn gather(r: &mut Run, n: &Node, gentle: bool, strike: bool) -> bool {
    let aim = [n.at[0], n.at[1] + n.lift, n.at[2]];
    let eye = [aim[0], n.at[1] + 1.6, aim[2] - 1.5];
    let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let fwd = d.map(|v| v / l);
    let mut host = GatherHosts::new();
    let o = r.online();
    let rows = BookRows {
        book: &o.world.prof.book,
        nodes: vec![n.clone()],
        pack: o.driver.pack.clone(),
        harvested: Default::default(),
        gentle,
        tired: false,
        cards: false,
        collider: None,
        schools: Vec::new(),
        look: ([0.0; 3], [0.0, 0.0, 1.0]),
        firm: None,
        rarity: true,
    };
    let mut intents = Vec::new();
    // a net's wait runs to half a minute of the act's own clock
    for i in 0..2400 {
        let wall_ms = super::driver_wall_s() * 1000.0;
        let f =
            GatherFrame { dt: 0.05, now_ms: wall_ms, wall_ms, eye, fwd, feet: eye, live: true, ..Default::default() };
        let input = GatherInput { press: i == 0, held: i > 0, attack: strike && i > 0, ..Default::default() };
        intents = host.step(&f, &rows, &input).intents;
        if !intents.is_empty() {
            break;
        }
    }
    let asked = !intents.is_empty();
    intents.into_iter().for_each(|i| r.c.input.push(i));
    asked
}

/// pkg-screens: a spellbook's new name asked of the character's home (spellbookWindow.js renameButton's spellEdit act):
/// the `do` frame goes and the home's `did` writes the book back.
#[test]
fn local_spell_rename() {
    use dfo_intent::{UiAsk, WorldSource};
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let lv = &servers["leveler"];
    let sent = Arc::new(Mutex::new(Vec::new()));
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(AcctSpy(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)))), // pkg-panels-open
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = true;
    let mut w = OnlineWorld::new(driver);
    let until = |w: &mut OnlineWorld, intents: &[Intent], secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, intents);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(lv["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(lv["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, &[], 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    let ok = until(&mut w, &[], 30, &|w| w.player().is_some_and(|p| !p.spells.is_empty()));
    assert!(ok, "the home never handed over a save with a spellbook: {:?}", front.lock().note);
    let ask = UiAsk { screen: "spellbook".into(), verb: "rename".into(), args: vec!["0".into(), "Local Bolt".into()] };
    w.tick(1.0 / 60.0, &[Intent::Ui(ask)]);
    let frame = r#""k":"spellEdit","a":{"m":"Local Bolt","x":0}"#;
    let went = sent.lock().unwrap().iter().any(|t| t.contains(r#""t":"do""#) && t.contains("spellEdit"));
    assert!(went, "the do frame went ({frame})");
    let ok = until(&mut w, &[], 20, &|w| w.player().is_some_and(|p| p.spells[0].name == "Local Bolt"));
    let said = w.driver.said.clone();
    assert!(ok, "the home's did never wrote the new name: {said:?}");
    eprintln!("local spell rename: done, said {said:?}");
}

/// The level-up through the character's home, end to end on the local servers: the leveler's account signs in, its
/// pick boots through the home (`DFO_CHAR_HOME`'s switch), the rollout offers the owed level, five points go on
/// Strength, and Ascend's `do` frame is answered by the home's `did`, which closes the window at the next level.
/// Headless: the online world alone, no GPU and no ARENA2.
#[test]
fn local_level_up() {
    use dfo_intent::{LevelAsk, WorldSource};
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let lv = &servers["leveler"];
    let sent = Arc::new(Mutex::new(Vec::new()));
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(AcctSpy(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)))), // pkg-panels-open
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let boot = |cfg: Config, front: &Front| {
        let mut driver = Driver::new(cfg, front.clone()).unwrap();
        driver.home_on = true;
        OnlineWorld::new(driver)
    };
    let mut w = boot(cfg, &front);
    let until = |w: &mut OnlineWorld, intents: &[Intent], secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, intents);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(lv["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(lv["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, &[], 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    let ok = until(&mut w, &[], 30, &|w| w.player().is_some_and(|p| p.level_up.is_some()));
    let note = front.lock().note.clone();
    assert!(ok, "the home never handed over a save that owes a level: {note:?} {:?}", w.player().map(|p| p.level));
    let hello =
        sent.lock().unwrap().iter().any(|t| t.starts_with(r#"{"t":"hello","tok":"#) && t.ends_with(r#","hv":2}"#));
    assert!(hello, "the home's hello went");
    let level = w.player().unwrap().level;
    w.tick(1.0 / 60.0, &vec![Intent::LevelUp(LevelAsk::Raise(0)); 5]);
    assert_eq!(w.player().unwrap().level_up.as_ref().map(|l| l.pool), Some(0));
    w.tick(1.0 / 60.0, &[Intent::LevelUp(LevelAsk::Ascend)]);
    let frame = format!(r#""t":"do","n":1,"k":"levelUp","a":{{"to":{},"s":[5,0,0,0,0,0,0,0]}},"m":""#, level + 1);
    assert!(sent.lock().unwrap().iter().any(|t| t.contains(&frame)), "the do frame went: {frame}");
    let ok = until(&mut w, &[], 20, &|w| w.player().is_some_and(|p| p.level == level + 1));
    let said = w.driver.said.clone();
    assert!(ok, "the home's did never took the level: {said:?}");
    // the window closes, or offers the next level owed with a fresh pool (levelUpAct's checkForLevelUp)
    assert!(w.player().unwrap().level_up.as_ref().is_none_or(|l| l.pool == 5), "the rollout moved on");
    // a checkpoint through the home (realmHome.js drain): a page field set, sent, kept (`ckd`); then a second boot's
    // ready hands back the save with it, so the home holds what the page checkpointed
    let landed = w.driver.home_landed();
    let e = w.driver.entity_mut().unwrap();
    let x = e["position"]["mapPixel"]["x"].as_i64().unwrap() + 1;
    e["position"]["mapPixel"]["x"] = json!(x);
    let now = w.driver.clock();
    w.driver.checkpoint(now);
    assert!(sent
        .lock()
        .unwrap()
        .iter()
        .any(|t| t.starts_with(r#"{"t":"ck","n":"#) && t.contains(&format!(r#"\"mapPixel\":{{\"x\":{x},"#))));
    assert!(until(&mut w, &[], 20, &|w| w.driver.home_landed() > landed), "the home never kept the checkpoint");
    // the window hosts' rows: the tracker's lease names the home, and a kept checkpoint told its locks (none here)
    assert!(
        w.world.roll_lease.as_deref().is_some_and(|l| l.starts_with("home.")),
        "roll lease: {:?}",
        w.world.roll_lease
    );
    assert_eq!(w.world.pieces_locked, Some(vec![]), "a landed checkpoint names its locks");
    assert!(w.world.sign_in_line.is_none(), "let in: out of the line");
    // comeBack: the socket drops, the session says hello again on a new token and goes on; a checkpoint lands after
    w.driver.drop_home_socket();
    assert!(until(&mut w, &[], 10, &|w| w.driver.home_away()), "the drop was never heard");
    assert!(until(&mut w, &[], 30, &|w| !w.driver.home_away()), "the home never came back: {:?}", w.driver.said);
    let landed = w.driver.home_landed();
    let now = w.driver.clock();
    w.driver.checkpoint(now);
    assert!(until(&mut w, &[], 20, &|w| w.driver.home_landed() > landed), "no checkpoint landed after the return");
    println!("local come back: the home took the hello again");
    // a money act through the home (realmActs.js doAct): the spec reset, its gold the home's change
    let ask = dfo_intent::UiAsk {
        screen: dfo_net::realm_acts::REALM_ACT_SCREEN.into(),
        verb: "specReset".into(),
        args: vec![r#"{"family":"arcane"}"#.into()],
    };
    w.tick(1.0 / 60.0, &[Intent::Ui(ask)]);
    assert_eq!(w.driver.act_waiting(), Some("specReset"), "the act went: {:?}", w.driver.said);
    assert!(sent.lock().unwrap().iter().any(|t| t.contains(r#""k":"specReset","a":{"family":"arcane","i":""#)));
    let ok = until(&mut w, &[], 20, &|w| w.driver.act_waiting().is_none());
    let e = w.driver.entity_mut().unwrap().clone();
    assert!(
        ok && e["arcanePath"].as_str().is_none() && e["goldPieces"].as_f64() == Some(0.0),
        "the reset: {:?} {}",
        w.driver.said,
        e["goldPieces"]
    );
    println!("local spec reset: the path gone, its gold the home's change");
    w.driver.leave_home();
    w.tick(1.0 / 60.0, &[]);
    std::thread::sleep(Duration::from_millis(500));
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(WireSockets(Wire::new())),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let front = Front::default();
    let mut again = boot(cfg, &front);
    {
        let mut f = front.lock();
        f.text(lv["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(lv["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut again, &[], 30, &|_| front.lock().stage == Stage::Pick), "the second sign-in");
    // the home still holds the character while its linger runs after the first page left: the account mints a
    // token with no idle character in it, and the home refuses it (`token`); the player picks again, as here
    let mut held = false;
    for _ in 0..10 {
        front.lock().note = None;
        front.lock().key(Key::Enter);
        held = until(&mut again, &[], 8, &|w| {
            w.driver.entity_mut().is_some_and(|e| e["position"]["mapPixel"]["x"] == json!(x))
                || front.lock().note.is_some()
        }) && again.driver.entity_mut().is_some_and(|e| e["position"]["mapPixel"]["x"] == json!(x));
        if held {
            break;
        }
    }
    let (stage, note) = {
        let f = front.lock();
        (f.stage.clone(), f.note.clone())
    };
    let pos = again.driver.entity_mut().map(|e| e["position"].clone());
    assert!(held, "the second boot's save lacks the checkpoint: {stage:?} {note:?} {pos:?} want x {x}");
    eprintln!("local level up: {level} -> {}, said {said:?}", level + 1);
}

/// pkg-panels-trade: one Buy at the seeded hired trader (servers.mjs) through the character home's lease: the Vendors
/// read, the Buy press lent by the home (`lend` -> `lent`), the account's buy under the lease, and the ware gone from
/// the region's traders after. Headless: the online world alone, no GPU and no ARENA2.
#[test]
fn local_vendor_buy() {
    use dfo_intent::WorldSource;
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let sent = Arc::new(Mutex::new(Vec::new()));
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(AcctSpy(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)))), // pkg-panels-open
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = true;
    let mut w = OnlineWorld::new(driver);
    let until = |w: &mut OnlineWorld, intents: &[Intent], secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, intents);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(servers["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(servers["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, &[], 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    assert!(
        until(&mut w, &[], 30, &|w| w.player().is_some()),
        "the home never handed over a save: {:?}",
        front.lock().note
    );
    // the region the panels' feed sets from the player's pixel (netfeed_trade.rs): Daggerfall, the seed's
    w.world.books.social.region = Some(17);
    let ui = |verb: &str, args: Vec<String>| {
        Intent::Ui(dfo_intent::UiAsk { screen: "vendors".into(), verb: verb.into(), args })
    };
    let rows = |w: &OnlineWorld| {
        w.world.trade.vendors.as_ref().and_then(|a| a["data"]["rows"].as_array().cloned()).unwrap_or_default()
    };
    let read = |w: &mut OnlineWorld| {
        let before = w.world.trade.vendors_heard;
        w.tick(1.0 / 60.0, &[ui("Read", vec![])]);
        until(w, &[], 20, &|w| w.world.trade.vendors_heard > before)
    };
    assert!(read(&mut w), "the traders' read was never answered");
    let row = rows(&w).into_iter().find(|r| r["mine"] != json!(true)).expect("the seeded ware is a row");
    let id = row["id"].as_str().map_or_else(|| row["id"].to_string(), String::from);
    w.tick(1.0 / 60.0, &[ui("Buy", vec![id.clone()])]);
    let lent = until(&mut w, &[], 20, &|_| sent.lock().unwrap().iter().any(|t| t.contains(r#""t":"lend""#)));
    assert!(lent, "the lend never went to the home");
    let gone = until(&mut w, &[], 30, &|w| !w.driver.trade_busy());
    let said = w.driver.said.clone();
    assert!(gone, "the lease never came back: {said:?}");
    assert!(read(&mut w), "the traders' second read was never answered");
    let left = rows(&w).iter().any(|r| r["id"].as_str().map_or_else(|| r["id"].to_string(), String::from) == id);
    assert!(!left, "the ware is still for sale after the buy: {said:?} {:?}", w.world.trade.said);
    eprintln!("local vendor buy: {id} bought, said {said:?}");
}

/// pkg-dungeon: a peer drawn as its doll, and a tavern keeper's window (tools/local-play/run.sh with
/// LOCAL_PLAY_TEST=online::local_play::local_peer_and_tavern). The second throwaway account stands in the same town
/// on a headless page; the first, on the drawn client, must draw it as a doll from its look. Then into the town's
/// nearest tavern: the keeper's drinks, one poured, its place used.
#[test]
fn local_peer_and_tavern() {
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay", "gs"] {
        let u = servers[k].as_str().unwrap();
        assert!(u.contains("//127.0.0.1:"), "the run reaches local servers only: {k} {u}");
    }
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    let shots = Path::new(&run_file).parent().unwrap().join("shots");
    std::fs::create_dir_all(&shots).unwrap();
    let page =
        |handle: &str, password: &str, relay_sent: &Arc<Mutex<Vec<String>>>, gs_sent: &Arc<Mutex<Vec<String>>>| {
            let front = Front::default();
            let cfg = Config {
                base: servers["account"].as_str().unwrap().into(),
                relay: servers["relay"].as_str().unwrap().into(),
                store: Arc::new(MemStorage::new()),
                transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
                relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(relay_sent))),
                gs_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(gs_sent))),
                hub_socks: Box::new(WireSockets(Wire::new())),
            };
            {
                let mut f = front.lock();
                f.text(handle);
                f.key(Key::Tab);
                f.text(password);
                f.key(Key::Enter);
            }
            // the realm keeps these characters on its server: the pick goes through the character's home
            let mut driver = Driver::new(cfg, front.clone()).unwrap();
            driver.home_on = true;
            (OnlineWorld::new(driver), front)
        };
    let (relay_sent, gs_sent) = (Arc::default(), Arc::default());
    let (world, front) =
        page(servers["handle"].as_str().unwrap(), servers["password"].as_str().unwrap(), &relay_sent, &gs_sent);
    let lv = &servers["leveler"];
    let (other_relay, other_gs) = (Arc::default(), Arc::default());
    let (mut peer, peer_front) =
        page(lv["handle"].as_str().unwrap(), lv["password"].as_str().unwrap(), &other_relay, &other_gs);
    let gpu = Gpu::headless().expect("a GPU adapter");
    let mut c = Client::new(&gpu, dfo_render::OFFSCREEN_FORMAT, Box::new(world), Some(a), true, W as f32 / H as f32);
    c.front = Some(front.clone());
    let mut r = Run { c, gpu, shots, shot_n: 0, relay_sent, gs_sent, steps: Vec::new() };
    let mut all = true;
    // both pages to the pick, then both in: the peer's page ticks with every frame of the drawn one
    let mut both = |r: &mut Run, secs: u64, done: &dyn Fn(&mut Run, &mut OnlineWorld) -> bool| {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(secs) {
            r.frame();
            dfo_intent::WorldSource::tick(&mut peer, 1.0 / 60.0, &[]);
            if done(r, &mut peer) {
                return true;
            }
        }
        false
    };
    let picked = both(&mut r, 30, &|_, _| front.lock().stage == Stage::Pick && peer_front.lock().stage == Stage::Pick);
    front.lock().key(Key::Enter);
    peer_front.lock().key(Key::Enter);
    // a pick the realm moves onto its server comes back to the pick once (the note says so): pick again
    let entered = picked
        && both(&mut r, 90, &|r, p| {
            for f in [&front, &peer_front] {
                let mut f = f.lock();
                if f.stage == Stage::Pick && f.note.as_deref().is_some_and(|n| n.contains("saves this character")) {
                    f.note = None;
                    f.key(Key::Enter);
                }
            }
            r.seat_open()
                && front.lock().stage == Stage::Playing
                && p.driver.relay.as_ref().is_some_and(|x| !x.peers.is_empty())
        });
    // hosts3-peers: the doll side, which this step checks
    r.c.peers.sprites_on = false;
    // the peer's page has no body of its own: it stands two metres off the drawn player's pose, as it hears it
    let drawn = entered
        && both(&mut r, 30, &|r, p| {
            let Some(relay) = p.driver.relay.as_mut() else { return false };
            let theirs = relay.peers.values().find_map(|x| x.pose.as_object().cloned());
            if let Some(mut pose) = theirs {
                let x = pose.get("x").and_then(Value::as_f64).unwrap_or(0.0);
                pose.insert("x".into(), json!(x + 2.0));
                relay.send_pose(Value::Object(pose), driver_now());
            }
            // drawn, and drawn beside the player: its feet in this scene's frame
            let me = r.feet();
            let near = r.online().peers_here().iter().any(|t| (t.feet[0] - me[0]).hypot(t.feet[2] - me[2]) < 10.0);
            r.c.sprites.dolls_shown() > 0 && near
        });
    let peers = |w: &OnlineWorld| w.driver.relay.as_ref().map_or(0, |x| x.peers.len());
    let said = json!({"picked": picked, "entered": entered, "dressed": r.c.gs.dressed.len(),
        "stage": format!("{:?}", front.lock().stage), "seat": r.seat_open(), "peers_seen": peers(r.online()),
        "peer_stage": format!("{:?}", peer_front.lock().stage),
        "note": front.lock().note.clone(), "peer_note": peer_front.lock().note.clone(), "peer_sees": peers(&peer),
        "peer_room": peer.driver.room.clone(), "room": r.online().driver.room.clone(),
        "dolls": r.c.sprites.dolls_shown(),
        "tagged": r.online().peers_here().iter().map(|t| json!([t.id, t.feet, t.concealed])).collect::<Vec<_>>(),
        "poses": r.online().driver.relay.as_ref().map(|x| x.peers.values().map(|p| p.pose.clone()).collect::<Vec<_>>())});
    all &= r.step("peer_doll", drawn, said);

    // the tavern: the keeper's talk lists the drinks; a pick pours one and the talk says how it went down
    let a2 = dfo_assets::arena2_path().unwrap();
    let dict = people::factions(&a2).unwrap();
    let taverns: fn(&NpcRoute) -> bool = |r| *r == NpcRoute::Merchant { service: "tavern" };
    let room = {
        let (a2, dict) = (a2.clone(), dict.clone());
        move |w: &WayDoor| {
            people::room_people(&a2, &w.block, w.record)
                .is_ok_and(|room| room.people.iter().any(|p| taverns(&people::route_in(&dict, p.faction_id, &room))))
        }
    };
    let (met, said) = visit(&mut r, &room, &dict, taverns, Screen::Talk);
    let talk = |r: &Run| r.c.source.player().and_then(|p| p.talk.clone());
    let drinks = talk(&r).map(|t| t.options).unwrap_or_default();
    let before = talk(&r).map(|t| t.lines).unwrap_or_default();
    r.c.input.push(Intent::TalkPick(0));
    let poured = met && !drinks.is_empty() && r.until(5, |r| talk(r).is_some_and(|t| t.lines != before));
    let after = talk(&r).map(|t| t.lines).unwrap_or_default();
    all &= r.step("tavern", poured, json!({"visit": said, "drinks": drinks, "said": after}));
    r.c.input.push(Intent::Goodbye);
    leave(&mut r);
    write_report(&Path::new(&run_file).with_file_name("local-play.json"), &r);
    assert!(all, "a step failed: see local-play.json");
}

/// A wall clock in milliseconds, for a pose sent by hand.
fn driver_now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// The maker's purchase and the watch's surrender, end to end on the local servers through the character's home: the
/// known criminal's account signs in, its maker's `spellMake` is answered with the spell in the book (the maker's rows
/// count it, its inscribed box), then "come quietly" at the watch's stop asks the `arrest`, the plea box opens, and the
/// guilty plea's verdict lands: the prison door with its days, or the court's words and the box shut. Headless.
#[test]
#[ignore = "the headless world's game server seat never opens, and both acts are seated; run it once it does"]
fn local_spell_make_and_court() {
    use dfo_intent::{UiAsk, WorldSource};
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let who = &servers["criminal"];
    let sent = Arc::new(Mutex::new(Vec::new()));
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = true;
    let mut w = OnlineWorld::new(driver);
    let until = |w: &mut OnlineWorld, intents: &[Intent], secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, intents);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(who["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(who["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, &[], 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    assert!(until(&mut w, &[], 30, &|w| w.player().is_some_and(|p| !p.spells.is_empty())), "no save came");
    // a seated act needs the home to know a room the page stands in: the body stood at the place (the seat's
    // pump reads the motor), then the game server's seat, told on by the relay
    let place = w.world.view().place.clone().expect("the save's place");
    w.arrived(&place, dfo_intent::Pose { eye: [0.0, 1.6, 0.0], yaw: 0.0, pitch: 0.0 });
    let seated = until(&mut w, &[], 60, &|w| w.driver.gs.as_ref().is_some_and(|g| g.is_open()));
    assert!(seated, "the seat never opened: gs {} {:?}", w.driver.gs.is_some(), w.driver.said);
    // the maker: one Fire Damage-like effect off the maker's own law, bought; the home's did writes the book
    let spells = w.player().unwrap().spells.len();
    w.world.set_door(Some(crate::screens::mounted::widgets::SPELLMAKER_DOOR.into()));
    let mut m = crate::screens::mounted::maker::Maker::default();
    let (mut win, mut v) = (dfo_ui_panes::spellmaker::SpellMakerWindow::default(), Default::default());
    let buy = m.local_buy(&mut win, &mut v, w.player(), "Local Made");
    // the home answers `again` until the relay has told it the room; the page asks again, as doAct does
    for _ in 0..10 {
        w.tick(1.0 / 60.0, std::slice::from_ref(&buy));
        assert_eq!(w.driver.act_waiting(), Some("spellMake"), "the act went: {:?}", w.driver.said);
        assert!(until(&mut w, &[], 20, &|w| w.driver.act_waiting().is_none()), "spellMake never answered");
        if w.player().is_some_and(|p| p.spells.len() > spells) {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    if let Some(f) = sent.lock().unwrap().iter().find(|t| t.contains("spellMake")) {
        println!("local spell make: {f}");
    }
    let made = w.player().is_some_and(|p| p.spells.len() > spells);
    assert!(made, "the home never wrote the made spell: {:?}", w.driver.said);
    println!("local spell make: {} spells", w.player().unwrap().spells.len());
    w.world.set_door(None);
    // the watch's stop: "come quietly"; the arrest answers the plea box
    let stop = UiAsk { screen: "standing".into(), verb: "surrender".into(), args: vec!["17".into()] };
    let court = super::court::COURT_DOOR;
    let at = |w: &mut OnlineWorld, d: &str| w.player().and_then(|p| p.door.clone()).as_deref() == Some(d);
    for _ in 0..10 {
        w.tick(1.0 / 60.0, &[Intent::Ui(stop.clone())]);
        assert_eq!(w.driver.act_waiting(), Some("arrest"), "the arrest went: {:?}", w.driver.said);
        assert!(until(&mut w, &[], 20, &|w| w.driver.act_waiting().is_none()), "the arrest never answered");
        if at(&mut w, court) {
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    assert!(at(&mut w, court), "the plea box never opened: {:?}", w.driver.said);
    let guilty = crate::panels::ask_named(court, "Yes", Vec::new());
    w.tick(1.0 / 60.0, &[guilty]);
    assert_eq!(w.driver.act_waiting(), Some("plea"), "the plea went: {:?}", w.driver.said);
    assert!(until(&mut w, &[], 20, &|w| w.driver.act_waiting().is_none()), "the plea never answered");
    let prison = w.world.prison_days;
    let door = w.player().and_then(|p| p.door.clone());
    match prison {
        Some(d) => assert_eq!(door.as_deref(), Some("prison"), "{d} days and the prison door"),
        None => assert!(door.is_none(), "the box shut on a verdict without days: {:?}", w.driver.said),
    }
    println!("local court: prison {prison:?}, said {:?}", w.driver.said);
}

/// The join's save with no home (realmSaves.js createRealmSession): the leveler's account signs in with the character
/// homes off, its pick joins over REST, a changed save is checkpointed and its put lands (the session's `savedAt` moves,
/// nothing out), and the leave hands the last save over. Headless.
#[test]
fn local_rest_save() {
    use dfo_intent::WorldSource;
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let who = &servers["criminal"];
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(WireSockets(Wire::new())),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = false;
    let mut w = OnlineWorld::new(driver);
    let until = |w: &mut OnlineWorld, secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, &[]);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(who["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(who["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    assert!(until(&mut w, 30, &|w| w.player().is_some()), "the join never handed a save: {:?}", front.lock().note);
    let status = w.driver.save_status().expect("the join's session");
    assert!(status.lost.is_none() && !status.busy, "{status:?}");
    let e = w.driver.entity_mut().unwrap();
    e["goldPieces"] = json!(123_456);
    let now = w.driver.clock();
    w.driver.checkpoint(now);
    assert!(w.driver.save_status().unwrap().busy, "the put went");
    let landed = until(&mut w, 20, &|w| w.driver.save_status().is_some_and(|s| !s.busy && s.saved_at >= now));
    let status = w.driver.save_status().unwrap();
    assert!(landed && status.lost.is_none(), "the put never landed: {status:?} {:?}", w.driver.said);
    assert!(matches!(status.last, Some(dfo_net::realm_saves::Outcome::Saved { idle: false, .. })), "{status:?}");
    println!("local rest save: {status:?}");
    let now = w.driver.clock();
    w.driver.leave_realm(now);
    assert!(until(&mut w, 20, &|w| w.driver.save_status().is_some_and(|s| !s.busy)), "the leave's put never landed");
}

/// pkg-panels-acct: the save window's Save and a family play-as on the join's REST save (homes off): the Save press
/// asks a checkpoint whose put lands, and a play-as (the family's `leave`) hands the last save over, gives the lease
/// up and joins the member, here the same character again. Headless.
#[test]
fn local_save_window_and_play_as() {
    use dfo_intent::WorldSource;
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else { return };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let who = &servers["criminal"];
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(WireSockets(Wire::new())),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = false;
    let mut w = OnlineWorld::new(driver);
    let until = |w: &mut OnlineWorld, secs: u64, done: &dyn Fn(&mut OnlineWorld) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            w.tick(1.0 / 60.0, &[]);
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    {
        let mut f = front.lock();
        f.text(who["handle"].as_str().unwrap());
        f.key(Key::Tab);
        f.text(who["password"].as_str().unwrap());
        f.key(Key::Enter);
    }
    assert!(until(&mut w, 30, &|_| front.lock().stage == Stage::Pick), "the sign-in never reached the pick");
    front.lock().key(Key::Enter);
    assert!(until(&mut w, 30, &|w| w.player().is_some()), "the join never handed a save: {:?}", front.lock().note);
    // the save window's Save: a checkpoint
    let before = w.driver.save_status().expect("the join's session").saved_at;
    let save = crate::panels::ask_named("save", "Save", vec!["Realm".into()]);
    w.tick(1.0 / 60.0, &[save]);
    let landed = until(&mut w, 20, &|w| w.driver.save_status().is_some_and(|s| !s.busy && s.saved_at > before));
    assert!(landed, "the Save's put never landed: {:?} {:?}", w.driver.save_status(), w.driver.said);
    // a play-as: the family's leave to a realm character of the account
    let id = w.driver.character_id().expect("the picked id");
    w.world.acct.leave = Some(Some(id));
    w.tick(1.0 / 60.0, &[]);
    let rejoined =
        until(&mut w, 30, &|w| w.driver.save_status().is_some_and(|s| s.lost.is_none()) && w.player().is_some());
    assert!(rejoined, "the play-as never joined: {:?} {:?}", w.driver.save_status(), w.driver.said);
    println!("local save window and play-as: {:?}", w.driver.save_status());
}
