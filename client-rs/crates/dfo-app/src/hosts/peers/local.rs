//! The peers' local run: two clients on the local servers (client-rs/tools/local-play/run.sh) in one town. The run's
//! first account (a longsword and a steel cuirass worn) plays headless and walks off; the second, drawn, turns to it
//! and shoots it as the class sprite and as the dressed doll. It runs only when DFO_LOCAL_PLAY names the servers' run
//! file, and refuses any server that is not on 127.0.0.1.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dfo_intent::{Intent, MoveKeys, Place, WorldSource};
use dfo_net::identity::MemStorage;
use dfo_net::wire_io::Wire;
use dfo_render::Gpu;
use serde_json::Value;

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
    };
    OnlineWorld::new(Driver::new(cfg, front.clone()).unwrap())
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

    // the dressed peer, headless
    let peer_front = Front::default();
    let mut peer = world(&servers, &peer_front);
    // the viewer, drawn
    let front = Front::default();
    let gpu = Gpu::headless().expect("a GPU adapter");
    let a = dfo_assets::arena2_path().expect("ARENA2 (set ARENA2_PATH)");
    let mut c = Client::new(
        &gpu,
        dfo_render::OFFSCREEN_FORMAT,
        Box::new(world(&servers, &front)),
        Some(a),
        true,
        W as f32 / H as f32,
    );
    c.front = Some(front.clone());

    let both =
        |c: &mut Client, peer: &mut OnlineWorld, intents: &[Intent], secs: f64, done: &dyn Fn(&Client) -> bool| {
            let end = Instant::now() + Duration::from_secs_f64(secs);
            while Instant::now() < end {
                peer.tick(1.0 / 60.0, intents);
                c.frame(&gpu, 1.0 / 60.0).expect("a frame");
                if done(c) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            false
        };

    sign_in(&peer_front, &servers);
    sign_in(&front, &servers["leveler"]);
    let picked = |c: &Client| c.front.as_ref().is_some_and(|f| f.lock().stage == Stage::Pick);
    assert!(both(&mut c, &mut peer, &[], 30.0, &|c| picked(c) && peer_front.lock().stage == Stage::Pick));
    peer_front.lock().key(Key::Enter);
    front.lock().key(Key::Enter);
    let outdoors = |c: &Client| matches!(c.source.view().place, Some(Place::Exterior { .. }));
    let entered = both(&mut c, &mut peer, &[], 60.0, &|c| outdoors(c) && peer_front.lock().stage == Stage::Playing);
    let (vs, ps) = (
        format!("{:?} {:?}", front.lock().stage, front.lock().note),
        format!("{:?} {:?}", peer_front.lock().stage, peer_front.lock().note),
    );
    assert!(entered, "both enter the town: viewer {vs} {:?}, peer {ps} {:?}", c.source.view().place, peer.view().place);

    // the peer walks off a few seconds, so it stands apart from the viewer
    let walk = [Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() })];
    both(&mut c, &mut peer, &walk, 2.5, &|_| false);
    let seen = both(&mut c, &mut peer, &[], 20.0, &|c| !c.peers.rows.is_empty());
    assert!(seen, "the viewer never drew the peer");
    both(&mut c, &mut peer, &[], 1.5, &|_| false);

    // face it
    let row = c.peers.rows[0].clone();
    eprintln!("local peers: the peer {} at {:?}, look {}", row.id, row.feet, row.look);
    let e = c.source.view().pose.eye.map(f64::from);
    let d = [row.feet[0] - e[0], row.feet[1] + 1.0 - e[1], row.feet[2] - e[2]];
    let flat = d[0].hypot(d[2]);
    c.input.push(Intent::Look { yaw: d[0].atan2(d[2]) as f32, pitch: d[1].atan2(flat) as f32 });
    both(&mut c, &mut peer, &[], 1.0, &|_| false);
    shot(&mut c, &gpu, &shots.join("v1_peer_sprite.png"));
    c.peers.sprites_on = false;
    both(&mut c, &mut peer, &[], 1.0, &|_| false);
    shot(&mut c, &gpu, &shots.join("v2_peer_doll.png"));
    let worn = row.look["items"].as_array().map_or(0, Vec::len);
    assert!(worn >= 2, "the peer is drawn dressed: {}", row.look);
    assert!(!c.panels.feed.names.is_empty(), "its name stands over it");
}
