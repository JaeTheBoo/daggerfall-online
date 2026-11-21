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
        .filter(|w| !building || (w.kind == dfo_scene::mesh::DoorType::Building && room(w)))
        .min_by(|x, y| d2(x).total_cmp(&d2(y)));
    let Some(w) = pick else { return false };
    let (dp, n) = (door_world_position(&w.door), door_world_normal(&w.door));
    let eye = [dp[0] + n[0] * 2.0, dp[1], dp[2] + n[2] * 2.0];
    let dir = [dp[0] - eye[0], dp[1] - eye[1], dp[2] - eye[2]];
    let l = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let dir = dir.map(|v| (v / l) as f32);
    r.c.interior.take_door(vec![Intent::Activate], place.as_ref(), eye.map(|v| v as f32), dir).is_empty()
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
            transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
            relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(relay_sent))),
            gs_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(gs_sent))),
        };
        OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap())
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
    let said = json!({"pressed": pressed, "room": room, "relay": r.relay_opened(), "seat_open": r.seat_open()});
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
    // shows other lines than that log's, or a notice board, which nothing online fills
    let tabbed = |c: &dyn ChatState| c.tabs().iter().map(|t| c.lines(&t.id)).collect::<Vec<_>>();
    let chat = r.c.panels.feed.chat.as_deref().map(tabbed);
    let log = tabbed(&r.online().world.chat);
    let samples = chat.is_some_and(|c| c != log) || r.c.panels.feed.notice.is_some();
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
    bodies.stamp(1, foe, at, now_ms, std::array::from_fn(|_| (super::prof::dice() * 256.0) as u8));
    let body = bodies.nodes(|_| Some(at), &[SKINNING_KNIFE.template_index], now_ms).pop();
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
    r.c.key(KeyCode::Escape, true, false);
    r.c.key(KeyCode::Escape, false, false);
    r.until(3, |r| r.c.screens.shown().is_none() && !r.c.panels.is_open());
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
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&relay_sent))),
        gs_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&gs_sent))),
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
    let held = |r: &mut Run| {
        let feet = r.feet();
        let pool = &r.c.combat.gs.game.pool;
        let d = |p: [f64; 3]| ((p[0] - feet[0]).powi(2) + (p[2] - feet[2]).powi(2)).sqrt();
        pool.keys()
            .into_iter()
            .filter_map(|k| pool.get(k).filter(|f| !f.dead).map(|f| (k, f.feet)))
            .min_by(|a, b| d(a.1).total_cmp(&d(b.1)))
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
        r.c.input.push(Intent::Look { yaw: d[0].atan2(d[2]) as f32, pitch: d[1].atan2(flat) as f32 });
        r.c.key(KeyCode::KeyW, flat > 1.6, false);
        if flat <= 2.4 {
            r.c.input.push(Intent::Attack);
        }
        for _ in 0..6 {
            r.frame();
        }
        if r.c.combat.gs.game.pool.get(k).is_some_and(|f| f.dead) {
            killed = Some(k);
            break;
        }
    }
    r.c.key(KeyCode::KeyW, false, false);
    let ok = killed.is_some();
    r.step("kill_held_foe", ok, json!({"foe": killed, "hits": r.gs_said("\"t\":\"hit\"").len()}));

    // its body: shut until the server's list comes, then Activate, take the first row, close
    let k = killed.unwrap_or(u64::MAX);
    let filled = r.until(30, |r| r.c.gs.bodies.of(k).is_some_and(|b| b.filled && !b.list.is_empty()));
    let claims = r.gs_said("\"t\":\"claim\"").len();
    let heard = r.gs_sent.lock().unwrap().len();
    if filled {
        if let Some(at) = r.c.combat.gs.game.pool.get(k).map(|f| f.feet) {
            let feet = r.feet();
            let d = [at[0] - feet[0], at[1] - (feet[1] + 1.6), at[2] - feet[2]];
            let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
            r.c.input.push(Intent::Look { yaw: d[0].atan2(d[2]) as f32, pitch: d[1].atan2(flat) as f32 });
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
        r.c.input.push(ui("open", &[&format!("foeCorpse:{k}")]));
        r.frame();
        r.c.input.push(ui("take", &["0", "1"]));
        r.frame();
        r.c.input.push(ui("close", &[]));
    }
    let list = r.c.gs.bodies.of(k).map(|b| b.list.clone());
    r.step("body_opened", filled, json!({"list": list}));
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
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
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

/// pkg-screens: the shop's Folios against the local account service: after the account read, an unlock's ask
/// (`flow.passUnlock`) and a buy's (`flow.passBuy`) each go as the pass's call and come back answered - a yes, or the
/// service's refusal word - for the Folios to say. Headless.
#[test]
fn local_folios() {
    use dfo_intent::{UiAsk, WorldSource};
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    assert!(servers["account"].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    let lv = &servers["leveler"];
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(WireSockets(Wire::new())),
        gs_socks: Box::new(WireSockets(Wire::new())),
    };
    let mut w = OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap());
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
    assert!(until(&mut w, &[], 30, &|w| w.player().is_some()), "the pick never entered: {:?}", front.lock().note);
    // the read goes on entry (accountFlow.js's read, the driver's entry)
    assert!(until(&mut w, &[], 30, &|w| w.world.account_read().is_some()), "the account read never came");
    let read = w.world.account_read().cloned();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    let shop = crate::panels::enh_shop::shop_data(read.as_ref(), now);
    eprintln!("local folios: read pass {} aurum {}", read.as_ref().unwrap()["pass"], read.as_ref().unwrap()["aurum"]);
    assert!(shop.folios.is_some(), "the season's folios are shown");
    for (verb, args) in [("unlock", vec!["s1"]), ("buy", vec!["s1", "glyph:cog"])] {
        let before = w.world.pass_said().0;
        let ask = UiAsk {
            screen: crate::panels::enh_shop::FOLIOS_SCREEN.into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        w.tick(1.0 / 60.0, &[Intent::Ui(ask)]);
        let ok = until(&mut w, &[], 20, &|w| w.world.pass_said().0 > before);
        assert!(ok, "the {verb} was never answered: {:?}", w.driver.said);
        eprintln!("local folios: {verb} answered {:?}", w.world.pass_said());
        assert!(w.world.pass_said().1, "the service refused the {verb}: {:?}", w.world.pass_said());
    }
    // the read's cards patched from the answers: the premium track open and the cog held
    let pass = &w.world.account_read().unwrap()["pass"];
    assert_eq!(pass["tracks"]["premium"], json!(true));
    assert!(pass["bought"].as_array().is_some_and(|b| b.contains(&json!("glyph:cog"))));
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
        transport: Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
        relay_socks: Box::new(Spy(WireSockets(Wire::new()), Arc::clone(&sent))),
        gs_socks: Box::new(WireSockets(Wire::new())),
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
