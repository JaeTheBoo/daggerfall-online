//! The stream's online calls, once a frame for the driver that owns the NetWorld (src/scenes/world.js's frame:
//! poiFeed.tick and the POI host's asset asks, gatherHost.js tick's account asks): the POI feed's ask, the assets the
//! POI host waits on, the stream's built pixels handed to the profession book and its asks.
//!
//! The frame never waits on the network: each ask is sent on the online driver's runtime and its answer comes back
//! through a channel, handed over at the start of a later frame in the order the answers landed.
//!
//! Nothing here decides an outcome; the service answers every ask.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use dfo_actors::poi::feed::FeedResponse;
use dfo_net::account_io::Account;
use dfo_net::account_routes::Who;
use dfo_net::identity::Storage;
use dfo_net::intent::NetWorld;
use dfo_net::poi_feed::{PoiBook, POI_FEED_CACHE_KEY};
use dfo_net::prof_ground::StoodDungeon;
use serde_json::Value;

use super::Hosts;

/// What the online calls go through: the runtime they run on, the HTTP client, the account service, the service's
/// address (`account::service_base`), the page's store (the kept session the asks go under, the POI feed's kept
/// copy) and who plays.
pub struct Online<'a> {
    pub rt: &'a tokio::runtime::Handle,
    pub client: &'a reqwest::Client,
    pub account: &'a Account,
    pub base: Option<&'a str>,
    pub store: Arc<dyn Storage>,
    pub character: Option<String>,
    pub account_id: Option<String>,
    /// The dungeon the player stands in (its veins), None outdoors.
    pub dungeon: Option<StoodDungeon>,
}

/// An answer back from the runtime.
enum Answer {
    Feed(Result<FeedResponse, String>),
    Asset(String, Result<Vec<u8>, String>),
    Prof(u64, Value),
}

/// The driver's own memory: when each asset that failed was last asked, the assets asked and not yet answered, and
/// the answers' channel.
pub struct StreamOnline {
    tried: HashMap<String, f64>,
    asking: HashSet<String>,
    tx: Sender<Answer>,
    rx: Receiver<Answer>,
}

impl Default for StreamOnline {
    fn default() -> Self {
        let (tx, rx) = channel();
        StreamOnline { tried: HashMap::new(), asking: HashSet::new(), tx, rx }
    }
}

impl StreamOnline {
    /// One frame's calls at `now()` (ms, the wall clock): the answers landed since the last frame handed over, then
    /// the asks due sent. Never waits.
    pub fn pump(&mut self, world: &mut NetWorld, hosts: &mut Hosts, on: &Online<'_>, now: &dyn Fn() -> f64) {
        self.answers(world, hosts, on, now);
        let book = &mut world.poi;
        if !book.started() {
            book.start(on.store.get(POI_FEED_CACHE_KEY).as_deref(), on.base);
        }
        // the feed sends no second ask before its first is answered
        if let Some(ask) = book.ask(now(), on.base) {
            let (client, tx) = (on.client.clone(), self.tx.clone());
            on.rt.spawn(async move {
                let _ = tx.send(Answer::Feed(dfo_net::poi_feed::fetch(&client, &ask).await));
            });
        }
        let mut missing = std::mem::take(&mut hosts.poi.missing);
        missing.sort();
        missing.dedup();
        for sha in missing {
            if self.asking.contains(&sha)
                || self.tried.get(&sha).is_some_and(|&t| now() - t < dfo_hosts::land::poi::POI_RETRY_MS)
            {
                continue;
            }
            self.asking.insert(sha.clone());
            let (client, base, tx) = (on.client.clone(), on.base.map(str::to_string), self.tx.clone());
            on.rt.spawn(async move {
                // a book of its own: its memory is empty, so the asset is fetched and its hash checked
                let got = PoiBook::default().asset(&client, base.as_deref(), &sha).await;
                let _ = tx.send(Answer::Asset(sha, got));
            });
        }
        world.prof.character = on.character.clone();
        world.prof.account = on.account_id.clone();
        world.prof.stand_pixels(hosts.gather.stood());
        world.prof.stand_dungeon(on.dungeon.clone());
        // the book keeps each ask pending until heard, so none is sent twice
        for a in world.prof.take_asks(now()) {
            let (account, store, tx) = (on.account.clone(), on.store.clone(), self.tx.clone());
            on.rt.spawn(async move {
                let answer = a.ask.send(&account, Who::Stored(&*store)).await;
                let _ = tx.send(Answer::Prof(a.id, answer));
            });
        }
    }

    /// The answers landed, in the order they came.
    fn answers(&mut self, world: &mut NetWorld, hosts: &mut Hosts, on: &Online<'_>, now: &dyn Fn() -> f64) {
        while let Ok(a) = self.rx.try_recv() {
            match a {
                Answer::Feed(res) => {
                    if let Some(keep) = world.poi.heard(now(), res) {
                        // a copy that will not keep is fetched again next start
                        on.store.set(POI_FEED_CACHE_KEY, &keep);
                    }
                }
                Answer::Asset(sha, got) => {
                    self.asking.remove(&sha);
                    match got {
                        Ok(bytes) => {
                            self.tried.remove(&sha);
                            hosts.poi.assets.remember(&sha, bytes);
                        }
                        Err(e) => {
                            eprintln!("dfo-app: {e}");
                            self.tried.insert(sha, now());
                        }
                    }
                }
                Answer::Prof(id, answer) => {
                    world.prof.heard(id, &answer, now());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::identity::MemStorage;
    use std::time::{Duration, Instant};

    /// A service that takes the call and never answers: the frames go on, and the feed's ask is sent once and stays
    /// out.
    #[test]
    fn a_service_that_never_answers_holds_no_frame() {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let account = Account::new(
            Arc::new(dfo_net::account_io::HttpTransport::new(Duration::from_secs(20))),
            base.clone(),
            Arc::new(|| 0.0),
            Box::new(|| 0.5),
        );
        let client = reqwest::Client::new();
        let on = Online {
            rt: rt.handle(),
            client: &client,
            account: &account,
            base: Some(&base),
            store: Arc::new(MemStorage::new()),
            character: None,
            account_id: None,
            dungeon: None,
        };
        let (mut world, mut hosts, mut s) = (NetWorld::new(), Hosts::new(None), StreamOnline::default());
        let now = || 1.0e6;
        let t = Instant::now();
        for _ in 0..30 {
            s.pump(&mut world, &mut hosts, &on, &now);
        }
        assert!(t.elapsed() < Duration::from_millis(500), "30 frames took {:?}", t.elapsed());
        let (held, _) = listener.accept().unwrap();
        listener.set_nonblocking(true).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        assert!(listener.accept().is_err(), "one feed ask out at a time");
        drop(held);
    }
}
