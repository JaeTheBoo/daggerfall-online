//! The peers' local run: two whole clients on the local servers (client-rs/tools/local-play/run.sh) in one town, both
//! wearing a longsword and a steel cuirass. Each walks while the other hears its steps; then each faces the other and
//! must see its look and its name, ping it and read its name in the ping's caption, and see it veiled while it is
//! invisible. The first is shot as the class sprite, the doll, the veil and a dragon's rider; the second draws nothing.
//! It runs only when DFO_LOCAL_PLAY names the servers' run file, and refuses any server that is not on 127.0.0.1.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dfo_intent::{Place, WorldSource};
use dfo_net::identity::MemStorage;
use dfo_net::wire_io::Wire;
use dfo_render::Gpu;
use serde_json::Value;
use winit::keyboard::KeyCode;

use crate::client::Client;
use crate::online::driver::{Config, Driver, WireSockets};
use crate::online::front::{Front, Key, Stage};
use crate::online::OnlineWorld;

const W: u32 = 960;
const H: u32 = 540;

fn world(servers: &Value, front: &Front) -> OnlineWorld {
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
    // the local relay stands character homes (CHAR_HOME on): a pick enters through the home, as local_level_up's
    driver.home_on = true;
    OnlineWorld::new(driver)
}

fn sign_in(front: &Front, who: &Value) {
    let mut f = front.lock();
    f.text(who["handle"].as_str().unwrap());
    f.key(Key::Tab);
    f.text(who["password"].as_str().unwrap());
    f.key(Key::Enter);
}

fn shot(c: &mut Client, gpu: &Gpu, file: &Path) {
    let target = dfo_ui::gpu::offscreen_target(gpu, W, H);
    c.draw(gpu, &target.create_view(&Default::default()), W, H);
    let rgba = dfo_ui::gpu::read_rgba(gpu, &target);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(file).unwrap()), W, H);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgba).unwrap();
    eprintln!("local peers: {}", file.display());
}

#[test]
fn local_peers() {
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay", "gs"] {
        let u = servers[k].as_str().unwrap();
        assert!(u.contains("//127.0.0.1:"), "the run reaches local servers only: {k} {u}");
    }
    let shots = std::env::var("DFO_LOCAL_SHOTS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Path::new(&run_file).parent().unwrap().join("shots"));
    std::fs::create_dir_all(&shots).unwrap();
    let t0 = Instant::now();
    let said = |what: &str| eprintln!("local peers: {:.1}s {what}", t0.elapsed().as_secs_f64());

    // two whole clients on one GPU, each framed every tick
    let gpu = Gpu::headless().expect("a GPU adapter");
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    // the peer's client reads no ARENA2 of its own (its world still stands the town it walks): two whole drawn towns
    // outgrew a shared 15 GB box
    let client = |front: &Front, drawn: bool| {
        let mut c = Client::new(
            &gpu,
            dfo_render::OFFSCREEN_FORMAT,
            Box::new(world(&servers, front)),
            drawn.then(|| a.clone()),
            true,
            W as f32 / H as f32,
        );
        c.front = Some(front.clone());
        c
    };
    let (peer_front, front) = (Front::default(), Front::default());
    let mut peer = client(&peer_front, false);
    let mut c = client(&front, true);
    said("two clients made");

    let both = |c: &mut Client, peer: &mut Client, secs: f64, done: &dyn Fn(&mut Client, &mut Client) -> bool| {
        let (start, mut frames, mut told) = (Instant::now(), 0u32, Instant::now());
        let end = start + Duration::from_secs_f64(secs);
        while Instant::now() < end {
            // the longest step a frame takes: a debug build with a software adapter frames twice a second or less
            peer.frame(&gpu, crate::client::MAX_DT).expect("a frame");
            c.frame(&gpu, crate::client::MAX_DT).expect("a frame");
            frames += 1;
            // the pace and the sockets, every 10 s of a long wait
            if told.elapsed() > Duration::from_secs(10) {
                told = Instant::now();
                let relay = |c: &mut Client| {
                    let w = c.source.as_any_mut().downcast_mut::<OnlineWorld>()?;
                    w.driver.relay.as_ref().map(|r| format!("{:?} {} peers", r.status, r.peers.len()))
                };
                eprintln!(
                    "local peers: {frames} frame pairs in {:.0}s; relay viewer {:?}, peer {:?}",
                    start.elapsed().as_secs_f64(),
                    relay(c),
                    relay(peer)
                );
            }
            // nothing is drawn between shots: a submit lets the uploads' staging go, as a drawn frame's would
            gpu.queue.submit([]);
            _ = gpu.device.poll(dfo_render::wgpu::PollType::Poll);
            if done(c, peer) {
                return true;
            }
        }
        false
    };
    let stage = |c: &Client| c.front.as_ref().map(|f| f.lock().stage.clone());
    let note = |c: &Client| {
        c.front.as_ref().map(|f| {
            let f = f.lock();
            format!("{:?} {:?}", f.stage, f.note)
        })
    };

    sign_in(&peer_front, &servers["leveler"]);
    sign_in(&front, &servers);
    let picked = both(&mut c, &mut peer, 600.0, &|c, p| stage(c) == Some(Stage::Pick) && stage(p) == Some(Stage::Pick));
    assert!(picked, "both reach the pick: viewer {:?}, peer {:?}", note(&c), note(&peer));
    said("both at the pick");
    peer_front.lock().key(Key::Enter);
    front.lock().key(Key::Enter);
    let outdoors = |c: &Client| matches!(c.source.view().place, Some(Place::Exterior { .. }));
    // a pick the realm moves onto its server comes back to the pick once (the note says so): pick again
    let entered = both(&mut c, &mut peer, 120.0, &|c, p| {
        for f in [&front, &peer_front] {
            let mut f = f.lock();
            if f.stage == Stage::Pick && f.note.as_deref().is_some_and(|n| n.contains("saves this character")) {
                f.note = None;
                f.key(Key::Enter);
            }
        }
        outdoors(c) && outdoors(p)
    });
    assert!(entered, "both enter the town: viewer {:?}, peer {:?}", note(&c), note(&peer));
    said("both in the town");

    let seen = both(&mut c, &mut peer, 120.0, &|c, p| !c.peers.rows.is_empty() && !p.peers.rows.is_empty());
    let room = |c: &mut Client| {
        let w = c.source.as_any_mut().downcast_mut::<OnlineWorld>()?;
        let eye = w.view().pose.eye;
        w.driver.relay.as_ref().map(|r| {
            let peers: Vec<String> =
                r.peers.values().map(|p| format!("{} pose {} shown {}", p.id, p.pose, p.play.shown)).collect();
            format!("room {:?} status {:?} eye {eye:?} peers {peers:?}", r.room, r.status)
        })
    };
    assert!(seen, "each sees the other: viewer {:?}, peer {:?}", room(&mut c), room(&mut peer));
    said("each sees the other");
    // a window up (the leveler's level-up) holds the body and the ping: close it
    for _ in 0..4 {
        for x in [&mut c, &mut peer] {
            if x.screens.is_open() {
                eprintln!("local peers: closing {:?}", x.screens.shown());
                x.key(KeyCode::Escape, true, false);
                x.key(KeyCode::Escape, false, false);
            }
        }
        both(&mut c, &mut peer, 0.5, &|_, _| false);
    }

    // each walks off in turn: the other hears its steps (the pose's `fk`, PEER-FS1)
    let walk = |c: &mut Client, peer: &mut Client, first: bool| {
        let who = if first { &mut *c } else { &mut *peer };
        let start = who.source.view().pose.eye;
        who.key(KeyCode::KeyW, true, false);
        // by distance, not time: a software adapter draws few frames a second
        let gone = move |x: &Client| {
            let e = x.source.view().pose.eye;
            (e[0] - start[0]).hypot(e[2] - start[2]) > 5.0
        };
        let off = both(c, peer, 90.0, &|c, p| gone(if first { c } else { p }));
        let who = if first { &mut *c } else { &mut *peer };
        who.key(KeyCode::KeyW, false, false);
        eprintln!("local peers: {} walked {start:?} -> {:?} ({off})", ["peer", "viewer"][usize::from(first)], who.source.view().pose.eye);
        both(c, peer, 1.0, &|_, _| false);
    };
    walk(&mut c, &mut peer, true);
    walk(&mut c, &mut peer, false);
    eprintln!("local peers: steps heard: viewer {}, peer {}", c.peers.steps_heard, peer.peers.steps_heard);
    assert!(peer.peers.steps_heard > 0, "the peer hears the viewer's steps");
    assert!(c.peers.steps_heard > 0, "the viewer hears the peer's steps");

    // each faces the other (the input's own look is said each tick)
    let face = |c: &mut Client| {
        let row = c.peers.rows[0].clone();
        let e = c.source.view().pose.eye.map(f64::from);
        let d = [row.feet[0] - e[0], row.feet[1] + 1.0 - e[1], row.feet[2] - e[2]];
        (c.input.yaw, c.input.pitch) = (d[0].atan2(d[2]) as f32, d[1].atan2(d[0].hypot(d[2])) as f32);
        row
    };
    let (row, back) = (face(&mut c), face(&mut peer));
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    eprintln!("local peers: the peer {} at {:?}, look {}", row.id, row.feet, row.look);
    eprintln!("local peers: the viewer {} at {:?}, look {}", back.id, back.feet, back.look);
    shot(&mut c, &gpu, &shots.join("v17_peer_class_sprite.png"));
    // the hello's look carries the class (composeLook) and the worn pieces, both ways
    for (r, who) in [(&row, "peer"), (&back, "viewer")] {
        assert!(r.look["class"].is_string(), "the {who}'s look names a class: {}", r.look);
        let worn = r.look["items"].as_array().map_or(0, Vec::len);
        assert!(worn >= 2, "the {who} is drawn dressed: {}", r.look);
    }
    let names = |c: &Client| c.panels.feed.names.iter().map(|n| (n.name.clone(), n.y)).collect::<Vec<_>>();
    eprintln!("local peers: names: viewer {:?}, peer {:?}", names(&c), names(&peer));
    assert!(!c.panels.feed.names.is_empty() && !peer.panels.feed.names.is_empty(), "each sees the other's name");
    c.peers.sprites_on = false;
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v18_peer_doll.png"));
    assert!(!c.panels.feed.names.is_empty(), "its name stands over the doll");
    c.peers.sprites_on = true;

    // each pings the other: the caption names them (partyPingCaption.js pingSubject's crowd)
    let caption = |c: &Client| c.combat.social.ping_draw.labels.iter().map(|l| l.name.clone()).collect::<Vec<_>>();
    c.combat.feed.social.ping_pressed = true;
    peer.combat.feed.social.ping_pressed = true;
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    eprintln!("local peers: captions: viewer {:?}, peer {:?}", caption(&c), caption(&peer));
    assert!(caption(&c).contains(&row.name), "the viewer's ping names the peer {:?}", row.name);
    assert!(caption(&peer).contains(&back.name), "the peer's ping names the viewer {:?}", back.name);

    // each turns invisible in turn: the other, on the Enhanced skin, draws it veiled and nameless (the pose's `cv`)
    let invisible = |c: &mut Client, on: bool| {
        let w = c.source.as_any_mut().downcast_mut::<OnlineWorld>().unwrap();
        let e = w.driver.entity_mut().expect("a save");
        e["activeEffects"] = if on { serde_json::json!([{"kind": "invisNormal"}]) } else { serde_json::json!([]) };
    };
    for x in [&mut c, &mut peer] {
        x.skin_override = Some("enhanced".into());
    }
    let mobile = crate::hosts::peers::mobile_id(&row.id);
    invisible(&mut peer, true);
    let veiled = both(&mut c, &mut peer, 10.0, &|c, _| c.peers.veils().first().map(|v| v.0) == Some(mobile));
    shot(&mut c, &gpu, &shots.join("v19_peer_veiled.png"));
    assert!(veiled, "the viewer draws the invisible peer veiled");
    assert!(c.panels.feed.names.is_empty(), "and carries no name over it");
    invisible(&mut peer, false);
    invisible(&mut c, true);
    let back_mobile = crate::hosts::peers::mobile_id(&back.id);
    let veiled = both(&mut c, &mut peer, 10.0, &|_, p| p.peers.veils().first().map(|v| v.0) == Some(back_mobile));
    assert!(veiled, "the peer draws the invisible viewer veiled");
    assert!(peer.panels.feed.names.is_empty(), "and carries no name over it");
    invisible(&mut c, false);
    both(&mut c, &mut peer, 2.0, &|c, _| c.peers.veils().is_empty());

    // the Rust peer sends no `rd` yet: the viewer's rows take it, as a JS peer's pose would carry it
    c.peers.tweak = Some(|r| r.rd = 3);
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v20_peer_dragon.png"));
    assert_eq!(c.world.scene.sections.riders.len(), 1, "the rider stands as their dragon");
    said("done");
}
