//! pkg-panels-open: the player trade settled through the realm's escrow, against the local servers
//! (client-rs/tools/local-play/run.sh with LOCAL_PLAY_TEST=online::local_trade_open::local_player_trade). Two headless pages
//! sign in; the first offers its gem, the second 100 gold; both lock and confirm. Each save must end with exactly one
//! gem and the gold moved once, and the realm's answer asked again must move nothing.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dfo_net::identity::MemStorage;
use dfo_net::wire_io::Wire;
use serde_json::{json, Value};

use super::driver::{Config, Driver, WireSockets};
use super::front::{Front, Key, Stage};
use super::OnlineWorld;
use dfo_intent::{Intent, UiAsk, WorldSource};

const GEM: u64 = 9004;

/// The transport, keeping each trade half asked, so the test can ask one again.
struct Keep(dfo_net::account_io::HttpTransport, Arc<Mutex<Vec<dfo_net::account::Request>>>);
impl dfo_net::account_io::Transport for Keep {
    fn send(
        &self,
        req: dfo_net::account::Request,
    ) -> futures_util::future::BoxFuture<'static, Result<dfo_net::account::Answer, dfo_net::account::Failure>> {
        if req.url.ends_with(dfo_net::ui::escrow_open::TRADE_PATH) {
            self.1.lock().unwrap().push(req.clone());
        }
        self.0.send(req)
    }
}

fn page(servers: &Value, handle: &str, password: &str, kept: &Arc<Mutex<Vec<dfo_net::account::Request>>>) -> (OnlineWorld, Front) {
    let front = Front::default();
    let cfg = Config {
        base: servers["account"].as_str().unwrap().into(),
        relay: servers["relay"].as_str().unwrap().into(),
        store: Arc::new(MemStorage::new()),
        transport: Arc::new(Keep(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20)), Arc::clone(kept))),
        relay_socks: Box::new(WireSockets(Wire::new())),
        gs_socks: Box::new(WireSockets(Wire::new())),
        hub_socks: Box::new(WireSockets(Wire::new())),
    };
    {
        let mut f = front.lock();
        f.text(handle);
        f.key(Key::Tab);
        f.text(password);
        f.key(Key::Enter);
    }
    let mut driver = Driver::new(cfg, front.clone()).unwrap();
    driver.home_on = true;
    (OnlineWorld::new(driver), front)
}

fn gems(w: &OnlineWorld) -> usize {
    let items = w.driver.entity.as_ref().and_then(|e| e["items"].as_array().cloned()).unwrap_or_default();
    items.iter().filter(|i| i["id"].as_u64() == Some(GEM)).count()
}

fn gold(w: &OnlineWorld) -> i64 {
    w.driver.entity.as_ref().and_then(|e| e["goldPieces"].as_i64()).unwrap_or(0)
}

/// What netfeed_open.rs fills each drawn frame: the pack from the save, and the peer near.
fn feed(w: &mut OnlineWorld) {
    let peers: Vec<String> = w.driver.relay.as_ref().map(|r| r.peers.keys().cloned().collect()).unwrap_or_default();
    for p in peers {
        w.world.open.trade.near.insert(p, true);
    }
    if let Some(e) = w.driver.entity.clone().filter(|_| w.world.open.trade.session.is_some()) {
        w.world.open.trade.pack = Some(Box::new(dfo_net::ui::trade_pack_open::EntityPack::new(e)));
    }
}

fn ui(verb: &str, arg: &str) -> Intent {
    Intent::Ui(UiAsk { screen: "peermenu".into(), verb: verb.into(), args: vec![arg.into()] })
}

#[test]
fn local_player_trade() {
    let Ok(run_file) = std::env::var("DFO_LOCAL_PLAY") else {
        return eprintln!("skipped: DFO_LOCAL_PLAY names no local servers (client-rs/tools/local-play/run.sh)");
    };
    let servers: Value = serde_json::from_str(&std::fs::read_to_string(&run_file).unwrap()).unwrap();
    for k in ["account", "relay"] {
        assert!(servers[k].as_str().unwrap().contains("//127.0.0.1:"), "the run reaches local servers only");
    }
    let kept = Arc::new(Mutex::new(Vec::new()));
    let pw = servers["password"].as_str().unwrap();
    let (a, fa) = page(&servers, servers["handle"].as_str().unwrap(), pw, &kept);
    let (b, fb) = page(&servers, servers["leveler"]["handle"].as_str().unwrap(), pw, &kept);
    let mut w = [a, b];
    let fronts = [fa, fb];
    let until = |w: &mut [OnlineWorld; 2], ins: [Vec<Intent>; 2], secs: u64, done: &dyn Fn(&mut [OnlineWorld; 2]) -> bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        let mut ins = Some(ins);
        while Instant::now() < end {
            let now = ins.take().unwrap_or_default();
            for (i, x) in w.iter_mut().enumerate() {
                feed(x);
                x.tick(1.0 / 60.0, now.get(i).map_or(&[][..], Vec::as_slice));
                for f in [&fronts[0], &fronts[1]] {
                    let mut f = f.lock();
                    if f.stage == Stage::Pick && f.note.as_deref().is_some_and(|n| n.contains("saves this character")) {
                        f.note = None;
                        f.key(Key::Enter);
                    }
                }
            }
            if done(w) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    };
    let none = || [Vec::new(), Vec::new()];
    assert!(until(&mut w, none(), 30, &|_| fronts.iter().all(|f| f.lock().stage == Stage::Pick)), "no pick");
    fronts.iter().for_each(|f| f.lock().key(Key::Enter));
    let seen = |w: &mut [OnlineWorld; 2]| {
        w.iter().all(|x| x.player().is_some() && x.driver.relay.as_ref().is_some_and(|r| !r.peers.is_empty()))
            && w.iter().all(|x| x.world.open.trade.escrow.is_some())
    };
    assert!(until(&mut w, none(), 90, &seen), "the two pages never met: {:?} {:?}", fronts[0].lock().note, w[1].driver.said);
    let (g0, g1) = (gold(&w[0]), gold(&w[1]));
    assert_eq!((gems(&w[0]), gems(&w[1])), (1, 0), "the seed: the first page holds the gem");
    let peer_of = |x: &OnlineWorld| x.driver.relay.as_ref().unwrap().peers.keys().next().unwrap().clone();
    let (to_b, to_a) = (peer_of(&w[0]), peer_of(&w[1]));
    // the ask, and its answer the other way (mgr.request on an ask of theirs accepts it)
    assert!(until(&mut w, [vec![ui("trade.request", &to_b)], vec![]], 10, &|w| !w[1].world.open.trade.incoming.is_empty()));
    let open = |w: &mut [OnlineWorld; 2]| w.iter().all(|x| x.world.open.trade.session.as_ref().is_some_and(|s| s.phase == "open"));
    assert!(until(&mut w, [vec![], vec![ui("trade.request", &to_a)]], 10, &open), "the trade never opened");
    let offered = |w: &mut [OnlineWorld; 2]| {
        w[1].world.open.trade.session.as_ref().is_some_and(|s| !s.their_raw.is_empty())
            && w[0].world.open.trade.session.as_ref().is_some_and(|s| s.their_gold == 100)
    };
    let gem_key = GEM;
    assert!(
        until(&mut w, [vec![ui("trade.offer", &format!("{gem_key}:1"))], vec![ui("trade.gold", "100")]], 10, &offered),
        "the offers never crossed: {:?} {:?}",
        w[0].world.open.trade.said,
        w[1].world.open.trade.said
    );
    let locked = |w: &mut [OnlineWorld; 2]| w.iter().all(|x| x.world.open.trade.session.as_ref().is_some_and(|s| s.both_locked()));
    assert!(until(&mut w, [vec![ui("trade.lock", "")], vec![ui("trade.lock", "")]], 10, &locked), "never locked");
    let over = |w: &mut [OnlineWorld; 2]| w.iter().all(|x| x.world.open.trade.session.as_ref().is_none_or(|s| s.is_over()));
    let done = until(&mut w, [vec![ui("trade.confirm", "")], vec![ui("trade.confirm", "")]], 120, &over);
    let said = (w[0].driver.said.clone(), w[1].driver.said.clone());
    assert!(done, "the trade never ended: {said:?}");
    // both leases back
    assert!(until(&mut w, none(), 30, &|w| w.iter().all(|x| !x.driver.escrow_busy())), "a lease never came back");
    assert_eq!((gems(&w[0]), gems(&w[1])), (0, 1), "exactly one gem, on the second page: {said:?}");
    assert_eq!((gold(&w[0]), gold(&w[1])), (g0 + 100, g1 - 100), "the gold moved once: {said:?}");
    // the realm's answer asked again: the same outcome, and nothing moves
    let halves = kept.lock().unwrap().clone();
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let http = dfo_net::account_io::HttpTransport::new(Duration::from_secs(20));
    for h in halves.iter().rev().take(2) {
        let a = rt.block_on(dfo_net::account_io::Transport::send(&http, h.clone())).unwrap();
        let st = a.body.as_ref().map(|b| b["state"].clone());
        assert!(st != Some(json!("waiting")), "a settled half is never waiting again: {:?}", a.body);
        let out = json!({ "ok": true, "seq": 0, "items": a.body.as_ref().map_or(json!([]), |b| b["items"].clone()),
            "gold": a.body.as_ref().map_or(json!(0), |b| b["gold"].clone()) });
        for x in w.iter_mut() {
            x.world.open.trade.settled(&out, "them");
        }
    }
    until(&mut w, none(), 3, &|_| false);
    assert_eq!((gems(&w[0]), gems(&w[1])), (0, 1), "a replayed answer moved a gem");
    assert_eq!((gold(&w[0]), gold(&w[1])), (g0 + 100, g1 - 100), "a replayed answer moved gold");
    eprintln!("local player trade: gem moved once, 100 gold moved once, {said:?}");
}
