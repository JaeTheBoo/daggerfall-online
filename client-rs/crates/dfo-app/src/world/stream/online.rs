//! The stream's online calls, once a frame for the driver that owns the NetWorld (src/scenes/world.js's frame:
//! poiFeed.tick and the POI host's asset asks, gatherHost.js tick's account asks): the POI feed pumped
//! (dfo-net `poi_feed::pump`), the assets the POI host waits on fetched into it, the stream's built pixels handed to
//! the profession book and its asks sent, each answer handed back.
//!
//! Nothing here decides an outcome; the service answers every ask.

use std::collections::HashMap;

use dfo_net::account_io::Account;
use dfo_net::account_routes::Who;
use dfo_net::identity::Storage;
use dfo_net::intent::NetWorld;
use dfo_net::prof_ground::StoodDungeon;

use super::Hosts;

/// What the online calls go through: the HTTP client, the account service and whose the asks are, the service's
/// address (`account::service_base`), the page's store (the POI feed's kept copy) and who plays.
pub struct Online<'a> {
    pub client: &'a reqwest::Client,
    pub account: &'a Account,
    pub who: Who<'a>,
    pub base: Option<&'a str>,
    pub store: &'a dyn Storage,
    pub character: Option<String>,
    pub account_id: Option<String>,
    /// The dungeon the player stands in (its veins), None outdoors.
    pub dungeon: Option<StoodDungeon>,
}

/// The driver's own memory: when each asset that failed was last asked.
// shortcut: the app drives no NetWorld yet (dfo-app runs the offline viewer); the online driver owns one of these
// and calls `pump` once a frame. Drop the allow when it does.
#[allow(dead_code)]
#[derive(Default)]
pub struct StreamOnline {
    tried: HashMap<String, f64>,
}

#[allow(dead_code)]
impl StreamOnline {
    /// One frame's calls at `now()` (ms, the wall clock).
    pub async fn pump(&mut self, world: &mut NetWorld, hosts: &mut Hosts, on: &Online<'_>, now: &dyn Fn() -> f64) {
        dfo_net::poi_feed::pump(&mut world.poi, on.client, on.base, on.store, now).await;
        let mut missing = std::mem::take(&mut hosts.poi.missing);
        missing.sort();
        missing.dedup();
        for sha in missing {
            if self.tried.get(&sha).is_some_and(|&t| now() - t < dfo_hosts::land::poi::POI_RETRY_MS) {
                continue;
            }
            match world.poi.asset(on.client, on.base, &sha).await {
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
        world.prof.character = on.character.clone();
        world.prof.account = on.account_id.clone();
        world.prof.stand_pixels(hosts.gather.stood());
        world.prof.stand_dungeon(on.dungeon.clone());
        for a in world.prof.take_asks(now()) {
            let answer = a.ask.send(on.account, on.who).await;
            world.prof.heard(a.id, &answer, now());
        }
    }
}
