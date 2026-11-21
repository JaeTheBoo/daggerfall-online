//! The local play run: the whole client, headless, against local copies of the account service, the relay and the
//! game server (client-rs/tools/local-play/servers.mjs, started by tools/local-play/run.sh). It signs in, picks,
//! enters, walks ten seconds, goes through a town door and back out, casts one spell, gathers one thing, opens the
//! inventory's paper doll, rejoins to see the harvest kept, skins one body and casts the net once, and writes each
//! step's outcome and a frame after each step. It runs only when DFO_LOCAL_PLAY names the servers' run file.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dfo_actors::player::doors::{door_world_normal, door_world_position};
use dfo_intent::{Intent, Place};
use dfo_net::identity::MemStorage;
use dfo_net::wire_io::{SockEvent, Wire};
use dfo_render::Gpu;
use dfo_trades::professions::law::SKINNING_KNIFE;
use dfo_trades::professions::materials::hide_of_foe;
use dfo_travel::forage_loot::ft;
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
    let place = r.c.source.view().place.clone();
    let ways = r.c.interior.doors_here();
    let feet = r.feet();
    let d2 = |w: &crate::hosts::interior::doors::WayDoor| {
        let q = door_world_position(&w.door);
        (q[0] - feet[0]).powi(2) + (q[2] - feet[2]).powi(2)
    };
    let pick = ways
        .iter()
        .filter(|w| !building || w.kind == dfo_scene::mesh::DoorType::Building)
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

    // 5. spells from the book, readied and released by the attack press. Wizard's Fire flies as a missile; the town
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

    // 6. gather one thing: the book opens on the service's word, the nodes stand on the streamed ground, the act is
    // played at the nearest herb patch, and the harvest it asks goes to the service and comes back answered
    let open = r.until(40, |r| r.online().world.prof.book.state.open == Some(true) && !r.c.gather_nodes().is_empty());
    let feet = r.feet();
    let d2 = |n: &Node| (n.at[0] - feet[0]).powi(2) + (n.at[2] - feet[2]).powi(2);
    let nodes = r.c.gather_nodes();
    let pick = nodes.iter().filter(|n| n.kind == Kind::Herb).min_by(|a, b| d2(a).total_cmp(&d2(b))).cloned();
    let asked = open && pick.as_ref().is_some_and(|n| gather(&mut r, n, false));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true));
    let key = pick.map(|n| n.key).unwrap_or_default();
    let said = json!({"open": open, "nodes": nodes.len(), "node": key, "asked": asked,
        "reply": reply, "character": r.online().world.prof.character.clone()});
    all &= r.step("gather", ok, said);

    // 7. the paper doll: the inventory opened by its key (the classic screen, or its Enhanced twin window) draws the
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

    // 8. the windows read the world's rows, never the viewer's samples: the held map's sheet stands the player on the
    // save's pixel, the transport pane reads the save's items, the spellbook lists the save's book and the notebook
    // opens on the save's notes
    let samples = r.c.panels.feed.chat.is_some() || r.c.panels.feed.notice.is_some();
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

    // 9. a trip over land asked on the travel map is refused with the lane's words, and nothing goes up for it
    let sent = (r.relay_sent.lock().unwrap().len(), r.gs_said("travel").len());
    r.c.input.push(Intent::Travel { px: px.0 as i32 + 40, py: px.1 as i32 });
    let refusal = dfo_realm::online::lane::ONLINE_LAND_TRAVEL_REFUSAL;
    let said_it = r.until(5, |r| r.c.hud.as_ref().is_some_and(|h| h.text.lines.iter().any(|l| l == refusal)));
    let stayed = at(&r);
    let ok = said_it && stayed && r.gs_said("travel").len() == sent.1;
    let said = json!({"refused": said_it, "stayed": stayed, "place": format!("{:?}", r.c.source.view().place),
        "relay_frames": r.relay_sent.lock().unwrap().len() - sent.0});
    all &= r.step("travel_refused", ok, said);

    // 10. rejoin: the connection made again from scratch (a new online world on the same store, so the kept session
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

    // 9. hunt: a kill of mine stamps a body where it fell (the town holds no foe the server runs, so the stamp the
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
    let asked = body.as_ref().is_some_and(|n| gather(&mut r, n, true));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true) && v["data"]["kind"] == json!("hide"));
    let said = json!({"foe": foe, "node": body.map(|n| n.key), "asked": asked, "reply": reply});
    all &= r.step("hunt", ok, said);

    // 10. fish: the net's cast stands at the player's pixel on its streamed ground (the town has no water to swim in,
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
    let asked = cast.as_ref().is_some_and(|n| gather(&mut r, n, true));
    let answered = asked && r.until(20, |r| r.online().driver.last_harvest.is_some());
    let reply = r.online().driver.last_harvest.clone();
    let ok = answered && reply.as_ref().is_some_and(|v| v["ok"] == json!(true) && v["data"]["kind"] == json!("fish"));
    let said = json!({"pixel": here, "node": cast.map(|n| n.key), "asked": asked, "reply": reply});
    all &= r.step("fish", ok, said);

    let report = Path::new(&run_file).with_file_name("local-play.json");
    write_report(&report, &r);
    assert!(all, "a step failed: {}", report.display());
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
/// `gentle` plays it under the Gentle acts setting (the knife's line held, not drawn; the net's tug taken by itself).
fn gather(r: &mut Run, n: &Node, gentle: bool) -> bool {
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
    };
    let mut intents = Vec::new();
    // a net's wait runs to half a minute of the act's own clock
    for i in 0..2400 {
        let wall_ms = super::driver_wall_s() * 1000.0;
        let f =
            GatherFrame { dt: 0.05, now_ms: wall_ms, wall_ms, eye, fwd, feet: eye, live: true, ..Default::default() };
        let input = GatherInput { press: i == 0, held: i > 0, ..Default::default() };
        intents = host.step(&f, &rows, &input).intents;
        if !intents.is_empty() {
            break;
        }
    }
    let asked = !intents.is_empty();
    intents.into_iter().for_each(|i| r.c.input.push(i));
    asked
}
