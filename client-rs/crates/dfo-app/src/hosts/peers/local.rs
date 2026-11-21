//! The peers' local run: two whole clients on the local servers (client-rs/tools/local-play/run.sh) in one town, both
//! wearing a longsword and a steel cuirass. The second account's client is framed, never drawn; the first backs off,
//! turns to it and shoots it as the class sprite and as the dressed doll, its name over it. It runs only when
//! DFO_LOCAL_PLAY names the servers' run file, and refuses any server that is not on 127.0.0.1.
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

    // two whole clients on one GPU: the dressed peer (framed, never drawn, so its motor walks and poses) and the viewer
    let gpu = Gpu::headless().expect("a GPU adapter");
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    let client = |front: &Front| {
        let mut c = Client::new(
            &gpu,
            dfo_render::OFFSCREEN_FORMAT,
            Box::new(world(&servers, front)),
            Some(a.clone()),
            true,
            W as f32 / H as f32,
        );
        c.front = Some(front.clone());
        c
    };
    let (peer_front, front) = (Front::default(), Front::default());
    let mut peer = client(&peer_front);
    let mut c = client(&front);

    let both = |c: &mut Client, peer: &mut Client, secs: f64, done: &dyn Fn(&Client, &Client) -> bool| {
        let end = Instant::now() + Duration::from_secs_f64(secs);
        let mut n = 0;
        while Instant::now() < end {
            n += 1;
            if n % 50 == 0 {
                eprintln!("local peers: frame {n}");
            }
            peer.frame(&gpu, 1.0 / 60.0).expect("a frame");
            c.frame(&gpu, 1.0 / 60.0).expect("a frame");
            // nothing is drawn between shots: a submit lets the uploads' staging go, as a drawn frame's would
            gpu.queue.submit([]);
            _ = gpu.device.poll(dfo_render::wgpu::PollType::Poll);
            if done(c, peer) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    };
    let stage = |c: &Client| c.front.as_ref().map(|f| f.lock().stage.clone());

    sign_in(&peer_front, &servers["leveler"]);
    sign_in(&front, &servers);
    let picked = both(&mut c, &mut peer, 90.0, &|c, p| stage(c) == Some(Stage::Pick) && stage(p) == Some(Stage::Pick));
    let note = |c: &Client| {
        c.front.as_ref().map(|f| {
            let f = f.lock();
            format!("{:?} {:?}", f.stage, f.note)
        })
    };
    assert!(picked, "both reach the pick: viewer {:?}, peer {:?}", note(&c), note(&peer));
    peer_front.lock().key(Key::Enter);
    front.lock().key(Key::Enter);
    let outdoors = |c: &Client| matches!(c.source.view().place, Some(Place::Exterior { .. }));
    let entered = both(&mut c, &mut peer, 60.0, &|c, p| outdoors(c) && outdoors(p));
    assert!(entered, "both enter the town: viewer {:?}, peer {:?}", stage(&c), stage(&peer));

    let seen = both(&mut c, &mut peer, 20.0, &|c, _| !c.peers.rows.is_empty());
    let room = |c: &mut Client| {
        let w = c.source.as_any_mut().downcast_mut::<OnlineWorld>()?;
        let eye = w.view().pose.eye;
        w.driver.relay.as_ref().map(|r| {
            let peers: Vec<String> =
                r.peers.values().map(|p| format!("{} pose {} shown {}", p.id, p.pose, p.play.shown)).collect();
            format!("room {:?} status {:?} eye {eye:?} peers {peers:?}", r.room, r.status)
        })
    };
    assert!(seen, "the viewer never drew the peer: viewer {:?}, peer {:?}", room(&mut c), room(&mut peer));
    both(&mut c, &mut peer, 1.5, &|_, _| false);

    // the viewer walks off a few seconds, so the peer (under its level-up window) stands apart
    let start = c.source.view().pose.eye;
    c.key(KeyCode::KeyW, true, false);
    // by distance, not time: a software adapter draws few frames a second
    let off = |c: &Client| {
        let e = c.source.view().pose.eye;
        (e[0] - start[0]).hypot(e[2] - start[2]) > 5.0
    };
    both(&mut c, &mut peer, 90.0, &|c, _| off(c));
    c.key(KeyCode::KeyW, false, false);
    eprintln!("local peers: the viewer walked {start:?} -> {:?}", c.source.view().pose.eye);

    // face it
    let row = c.peers.rows[0].clone();
    eprintln!("local peers: the peer {} at {:?}, look {}", row.id, row.feet, row.look);
    let e = c.source.view().pose.eye.map(f64::from);
    let d = [row.feet[0] - e[0], row.feet[1] + 1.0 - e[1], row.feet[2] - e[2]];
    let flat = d[0].hypot(d[2]);
    // the input's own look is said each tick: turn it
    (c.input.yaw, c.input.pitch) = (d[0].atan2(d[2]) as f32, d[1].atan2(flat) as f32);
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v17_peer_class_sprite.png"));
    // the hello's look carries the class (composeLook): its sprite is that class's, not the Thief
    assert!(row.look["class"].is_string(), "the look names a class: {}", row.look);
    let mobile = crate::hosts::peers::mobile_id(&row.id);
    let names = |c: &Client| c.panels.feed.names.iter().map(|n| (n.name.clone(), n.y)).collect::<Vec<_>>();
    eprintln!("local peers: sprite names {:?}", names(&c));
    c.peers.sprites_on = false;
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v18_peer_doll.png"));
    eprintln!("local peers: doll names {:?}", names(&c));
    let worn = row.look["items"].as_array().map_or(0, Vec::len);
    assert!(worn >= 2, "the peer is drawn dressed: {}", row.look);
    assert!(!c.panels.feed.names.is_empty(), "its name stands over it");
    // the Rust peer sends no `cv` or `rd` yet: the viewer's rows take them, as a JS peer's pose would carry them
    c.peers.sprites_on = true;
    c.skin_override = Some("enhanced".into());
    c.peers.tweak = Some(|r| r.cv = 2);
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v19_peer_veiled.png"));
    assert_eq!(c.peers.veils().first().map(|v| v.0), Some(mobile), "the concealed peer is veiled");
    assert!(c.panels.feed.names.is_empty(), "and carries no name");
    c.peers.tweak = Some(|r| r.rd = 3);
    both(&mut c, &mut peer, 1.0, &|_, _| false);
    shot(&mut c, &gpu, &shots.join("v20_peer_dragon.png"));
    assert_eq!(c.world.scene.sections.riders.len(), 1, "the rider stands as their dragon");
}
