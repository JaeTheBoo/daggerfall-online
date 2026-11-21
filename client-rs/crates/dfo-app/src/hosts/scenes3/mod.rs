//! The outdoor scene hosts no other list stands (src/scenes/*Host.js), and the draws of the render passes they and
//! the combat list feed (`draw`). Each host is made once and stepped from the client's frame after the exterior's and
//! the dungeon's, reading the same [`HostFrame`] and writing into the same [`HostOut`]: sounds, lines and requests.
//! The land hosts (roads, landforms, sweeps, town meets, trees) answer the stream's asks and are not stepped here.
//! What a host would decide in the JS goes to the server as a request; a rule not yet in the app is a seam named in
//! the host's own file.

// shortcut: the hosts' answer doors (an escrow held, a fall's answer, a caravan's choice ...) wait for the online
// routes of their requests (dfo-net ui::route has none of these screens) and the window presses that call them; drop
// this allow once those land.
#![allow(dead_code)]

pub mod answers;
pub mod aurum;
pub mod automap_toggle;
pub mod caravan;
pub mod dragon;
pub mod draw;
pub mod forecast;
pub mod land;
pub mod landform_sites;
pub mod monument;
pub mod online_feed;
pub mod ports;
pub mod raid;
pub mod raid_sites;
pub mod rite;
pub mod rite_feed;
pub mod saddle;
pub mod serpent;
pub mod skyline;
pub mod snow_cover;
pub mod snow_feed;
pub mod sweeps;
pub mod tamriel_roads;
pub mod town_meets;
pub mod trees;
pub mod wild_drop;
pub mod wild_escrow;
pub mod wild_seize;
pub mod witches;
pub mod workers;

pub use crate::hosts::combat::ask;
pub use crate::hosts::exterior::{HostFrame, HostOut};
use dfo_arena::pvp::receipt::{read_wild_receipt, wild_fall_grace_s};
use dfo_rulesl::lefay;
use dfo_travel::clock::shared_classic_minutes;
use serde_json::Value;

/// A town the stream stands: its pixel's key, its map id and, in Gothway Garden, the monument's spot and the
/// location frame's corner (scene x, z).
struct StoodTown {
    key: i64,
    map_id: i64,
    monument: Option<((lefay::Monument, lefay::Spot), [f64; 2])>,
}

/// The town's walking grid as the monument's search reads it (a weight in each cell's high nibble).
fn lefay_nav(g: &dyn dfo_society::lw_town_paths::NavGrid) -> lefay::Nav {
    let (w, h) = (g.width() as i64, g.height() as i64);
    let grid = (0..h).flat_map(|y| (0..w).map(move |x| (y, x))).map(|(y, x)| (g.weight_at(x, y) as u8) << 4).collect();
    lefay::Nav { width: w, height: h, grid }
}

/// This list's hosts and passes.
pub struct Scenes3Hosts {
    pub passes: draw::Passes,
    pub sheet: draw::FlatSheet,
    pub rite: rite::RiteSceneHost,
    pub broker: crate::hosts::broker_trade::BrokerHost, // pkg-panels-trade
    /// The notice board's gate card (world.js noticeGateCard). // pkg-panels-open
    pub gate_card: Option<(String, String)>,
    cage: Option<(f64, f64, f64)>, // pkg-panels-trade
    pub serpent: serpent::SerpentHost,
    pub snow_cover: snow_cover::SnowCoverHost,
    pub caravan: caravan::CaravanHost,
    pub dragon_keep: dragon::DragonKeepHost,
    pub dragon_view: dragon::DragonView,
    pub witches: witches::WitchesHost,
    pub monuments: monument::Monuments,
    pub aurum: aurum::AurumHost,
    /// The town's map id under the player (pixelBuild.js `homeTown`), off the streamed towns' map ids by pixel key.
    pub town_map_id: Option<i64>,
    /// The streamed towns' map ids by world pixel key.
    pub towns: std::collections::HashMap<i64, i64>,
    /// The towns the stream stands (`town_built`): each map id (`town_map_of`) and Gothway Garden's monument.
    stood_towns: Vec<StoodTown>,
    pub ports: ports::PortsHost,
    pub wild_drop: wild_drop::WildDropHost,
    pub wild_escrow: wild_escrow::WildEscrowHost,
    pub wild_seize: wild_seize::WildSeizeHost,
    /// The online session is live (the online driver's seam: none offline).
    pub wild_session: bool,
    pub raid: raid::RaidHost,
    /// The raid on the town the player stands in (the relay's word; none offline).
    pub raid_word: Option<raid::RaidWord>,
    pub raid_sites: raid_sites::RaidSites,
    pub forecast: forecast::ForecastHost,
    pub roads: tamriel_roads::TamrielRoadsHost,
    pub landform_sites: landform_sites::LandformSites,
    pub sweeps: sweeps::SweepsHost,
    pub skyline: skyline::SkylineHost,
    /// The Imperial City's centre pixel (tamrielCapitals.js `capitalCentrePixel(0)`), off the places bake.
    pub capital_centre: Option<[i32; 2]>,
    /// The far ring's ground grid (farRing.js `_ringY`): None until the far ring's relief is built in the app.
    pub far_ring: Option<skyline::RingGround>,
    pub saddle: saddle::SaddleHost,
    pub town_meets: town_meets::TownMeetsHost,
    pub trees: trees::TreesHost,
    /// The online sky's relay clock (ms) and storms' approach (`NetWorld::sky_clock`); None offline.
    pub sky: Option<(f64, f64)>,
    /// The game's data, read for the snow lane's climates.
    pub arena2: Option<std::path::PathBuf>,
    /// The land's weather map, loaded on the first frame that reads it (None: not yet asked; Some(None): no data).
    pub weather: Option<Option<snow_feed::LandWeather>>,
    /// The snow lane's lattice over [`Scenes3Hosts::weather`], made on the lane's first frame (as `weather`).
    pub snow_feed: Option<Option<snow_feed::SnowFeed>>,
    /// The Overworld's forecast line this frame (`owForecast.line`), empty off the weather map's lane.
    pub forecast_line: String,
    /// The Bay lane's breach the rite stands at, loaded on the first online frame (as `snow_feed`).
    pub bay_gate: Option<Option<rite_feed::BayGate>>,
    /// The Starfall's nights over the gate's scan (the online rows' stars).
    pub stars: online_feed::StarNights,
    /// The Bay's places by pixel, for the town meets.
    bay_places: land::BayPlaces,
    /// The towns the eye's pixel meets, read at `meets_at`.
    pub meets: Option<Vec<(i32, i32, town_meets::Outline)>>,
    meets_at: Option<(i32, i32)>,
    /// The forecast line last said.
    forecast_said: String,
}

impl Scenes3Hosts {
    pub fn new(format: dfo_render::wgpu::TextureFormat, arena2: Option<std::path::PathBuf>) -> Scenes3Hosts {
        Scenes3Hosts {
            passes: draw::Passes::new(format),
            sheet: draw::FlatSheet::default(),
            rite: Default::default(),
            serpent: Default::default(),
            snow_cover: Default::default(),
            caravan: Default::default(),
            dragon_keep: Default::default(),
            dragon_view: Default::default(),
            witches: Default::default(),
            broker: Default::default(), // pkg-panels-trade
            gate_card: None,            // pkg-panels-open
            cage: None,                 // pkg-panels-trade
            monuments: Default::default(),
            aurum: Default::default(),
            town_map_id: None,
            towns: Default::default(),
            stood_towns: Vec::new(),
            ports: Default::default(),
            wild_drop: Default::default(),
            wild_escrow: Default::default(),
            wild_seize: Default::default(),
            wild_session: false,
            raid: Default::default(),
            raid_word: None,
            raid_sites: Default::default(),
            forecast: Default::default(),
            roads: Default::default(),
            landform_sites: Default::default(),
            sweeps: Default::default(),
            skyline: Default::default(),
            capital_centre: None,
            far_ring: None,
            saddle: Default::default(),
            town_meets: {
                let mut t = town_meets::TownMeetsHost::default();
                t.worker = arena2.clone().and_then(town_meets::meets_worker);
                t
            },
            trees: trees::TreesHost::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")),
            sky: None,
            snow_feed: None,
            forecast_line: String::new(),
            bay_gate: None,
            stars: online_feed::StarNights::new(arena2.clone()),
            arena2,
            bay_places: Default::default(),
            meets: None,
            meets_at: None,
            weather: None,
            forecast_said: String::new(),
        }
    }

    /// The forecast line (overworldForecastHost.js `line`) said on the HUD when it changes, outdoors.
    fn forecast_frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        if f.outside && !self.forecast_line.is_empty() && self.forecast_line != self.forecast_said {
            out.says.push(self.forecast_line.clone());
            self.forecast_said.clone_from(&self.forecast_line);
        }
    }

    /// The land's weather map, loaded once (said once when the data will not load).
    pub fn land_weather(&mut self) -> Option<snow_feed::LandWeather> {
        if self.weather.is_none() {
            let loaded = self.arena2.as_deref().map(snow_feed::LandWeather::load);
            if let Some(Err(e)) = &loaded {
                eprintln!("weather map: {e}");
            }
            self.weather = Some(loaded.and_then(Result::ok));
        }
        self.weather.flatten()
    }

    /// The forecast line off the land's weather map (`owForecast.line`): on the weather map's lane (weatherSim.js
    /// weatherMapOn: Enhanced, its environments and weather events) outdoors, once the world's whole clock is known.
    // shortcut: no Travel Options journey drives in the app, so the line is always here's (no way-ahead pass) and
    // Sun Baby's held sky is not read; hand `line` a Journey and the hold when they come.
    fn tick_forecast(&mut self, f: &HostFrame) {
        let on = f.enhanced && f.outside && f.pref("enhancedEnvironments", true) && f.pref("weatherEvents", true);
        let (Some((ms, _)), Some(w), true) = (self.sky, f.where_at(f.eye[0], f.eye[2]), on) else {
            self.forecast_line.clear();
            return;
        };
        let Some(lw) = self.land_weather() else { return };
        let (x, z) = dfo_travel::weather_field::field_of_pixel_local(f64::from(w.px), f64::from(w.py), w.lx, w.lz);
        let at = |x, z, m| Some(lw.forecast_at(x, z, m));
        let word = |x, z, m| lw.word_at(x, z, m);
        let minute = shared_classic_minutes(ms);
        self.forecast_line = self.forecast.line(f.wall_ms, [x, z], minute, false, &at, None, &word);
    }

    /// The snow host's tick over the lattice: on the enhanced lane outdoors, once the world's whole clock is known
    /// (offline the app keeps the minute of the day only, and the pack would roll back each midnight).
    fn tick_snow(&mut self, f: &HostFrame) {
        let now = self.sky.map(|(ms, _)| shared_classic_minutes(ms)).filter(|_| f.enhanced && f.outside);
        if now.is_some() && self.snow_feed.is_none() {
            self.snow_feed = Some(self.land_weather().map(snow_feed::SnowFeed::new));
        }
        match (now, self.snow_feed.as_mut().and_then(Option::as_mut)) {
            (Some(now), Some(feed)) => {
                let (lattice, climate) = feed.parts();
                let cap_ash = |cx, cy| snow_feed::SnowFeed::cap_ash(climate, cx, cy);
                self.snow_cover.tick(f, Some((lattice, &cap_ash, now)));
            }
            _ => self.snow_cover.tick(f, None),
        }
    }

    /// The rite's site off the Bay lane's omen (gateLanes.js `nearCurrent`): online only, as the gate is.
    fn feed_rite(&mut self, out: &mut HostOut) {
        let Some((now, _)) = self.sky else {
            self.rite.feed.site = None;
            self.gate_card = None; // pkg-panels-open
            return;
        };
        if self.bay_gate.is_none() {
            let loaded = self.arena2.as_deref().map(rite_feed::BayGate::load);
            if let Some(Err(e)) = &loaded {
                eprintln!("gate omen: {e}");
            }
            self.bay_gate = Some(loaded.and_then(Result::ok));
        }
        let rite = &self.rite;
        let site = self
            .bay_gate
            .as_mut()
            .and_then(Option::as_mut)
            .and_then(|g| g.frame(now, &|day, px, py| rite.is_broken(day, px, py), &mut out.says));
        self.rite.feed.site = site;
        self.gate_card = self.bay_gate.as_mut().and_then(Option::as_mut).and_then(|g| g.notice_card(now)); // pkg-panels-open
        self.cage = self.bay_gate.as_mut().and_then(Option::as_mut).and_then(|g| g.cage_site(now));
        // pkg-panels-trade
    }

    /// A relay word for these hosts (dfo-net `SCENE3_WORDS`, world.js `online.onWildRef`, `onWildRoom`):
    /// `me` my wild self (wildSelf: the hub's account), `now` the wall clock (ms).
    pub fn heard(&mut self, on: &str, args: &[Value], me: Option<&str>, now: f64, out: &mut HostOut) {
        let (w, room) = (args.first().unwrap_or(&Value::Null), args.get(1).and_then(Value::as_str));
        match (on, w.get("k").and_then(Value::as_str)) {
            ("onWildRef", Some("rc")) => self.wild_rc_in(w, room, me, now, out),
            ("onSerpent", _) => self.serpent.heard(w, now, out),
            // wildRemains.js onWord `cr`: the room's collect of my piece in escrow, carried to the service
            ("onWildRoom", Some("cr")) => {
                if let (Some(cr), Some(r)) = (w.get("cr").and_then(Value::as_str), w.get("r").and_then(Value::as_str)) {
                    self.wild_escrow.collect_heard(cr, r);
                }
            }
            _ => {}
        }
    }

    /// world.js `wildRcIn`: a fall signed. Mine: my drop taken now; my foe's: seized once its grace has gone by.
    fn wild_rc_in(&mut self, g: &Value, room: Option<&str>, me: Option<&str>, now: f64, out: &mut HostOut) {
        let rc = g.get("rc").unwrap_or(&Value::Null);
        let (Some(c), Some(me)) = (read_wild_receipt(rc).map(|c| Value::Object(c.claims)), me) else { return };
        let (r, word_r) = (c.get("r").and_then(Value::as_str), g.get("r").and_then(Value::as_str));
        let Some(r) = r.filter(|r| Some(*r) == word_r) else { return };
        if c.get("f").and_then(Value::as_str) == Some(me) {
            self.wild_drop.take(rc, room, self.wild_session, out);
            return;
        }
        let (Some(receipt), Some(room)) = (rc.as_str(), room) else { return };
        if c.get("k").and_then(Value::as_str) != Some(me) {
            return;
        }
        // shortcut: the body's place (world.js `_wildFellAt`, from the fall word's duel frame) is not kept here; the
        // service lays the remains at the receipt's own spot.
        let due = now + (wild_fall_grace_s(Some(&c)) + 5.0) * 1000.0;
        let s = wild_seize::Seize {
            receipt: receipt.to_owned(),
            room: room.to_owned(),
            at: None,
            due,
            tries: 0,
            grace_waited: false,
        };
        self.wild_seize.owe(r, s);
    }

    /// A town the stream stood on its pixel (the living world's `TownBuilt`): its map id kept, and in Gothway Garden
    /// the monument's spot on its walking grid (lefayMonument.js `monumentSpotOf`).
    pub fn town_built(&mut self, b: &crate::hosts::living::TownBuilt) {
        self.town_dropped(b.key);
        let region = b.town.region.map_or(-1, |r| r as i64);
        let lefay = b.town.name.as_deref().is_some_and(|n| lefay::is_lefay_town(region, n));
        let monument = lefay
            .then(|| lefay_nav(&*b.grid))
            .and_then(|nav| lefay::monument_spot_of(false, true, Some(&nav)))
            .map(|s| (s, b.origin));
        self.stood_towns.push(StoodTown { key: b.key, map_id: b.town.map_id as i64, monument });
    }

    /// A pixel's town let go.
    pub fn town_dropped(&mut self, key: i64) {
        self.stood_towns.retain(|t| t.key != key);
    }

    /// The map id of the town stood on the place's pixel, None where none stands.
    pub fn town_map_of(&self, place: Option<&dfo_intent::Place>) -> Option<i64> {
        let here = place.and_then(dfo_intent::Place::pixel);
        let here = here.filter(|&(x, y)| dfo_intent::world_pixel_ok(x) && dfo_intent::world_pixel_ok(y));
        let key = here.map(|(x, y)| i64::from(dfo_intent::world_pixel_key(x, y)));
        self.stood_towns.iter().find(|t| Some(t.key) == key).map(|t| t.map_id)
    }

    /// The monument where its town stands (world.js `site(id)`).
    // shortcut: the Stewart slice (the Imperial City's) is not built in the app, so only LeFay's monument stands.
    /// The land workers' frame: the roads re-ordered about the player's pixel `at` and their worker pumped; a road
    /// layer that landed sweeps the built pixels `held` it reaches (tamrielSweepsHost.js `arenaRoadsLanded`), and the
    /// landform sites' table refreshed (landformSitesHost.js `refresh`). Answers the pixels to build again.
    // shortcut: the ground keeps its in-flight pixel and owed list to itself; a pixel in flight as a site moves is not
    // asked again once it publishes (the door passes over owed ones). Hand them in when the ground answers them.
    pub fn land_step(&mut self, at: Option<(i32, i32)>, held: impl Iterator<Item = (i32, i32)>) -> sweeps::Sweep {
        self.roads.frame(at);
        let held: Vec<[i32; 2]> = held.map(|(x, y)| [x, y]).collect();
        let sites = self.landform_sites.refresh(self.ports.sites.take(), &held, &[], |_| false);
        let mut sweep = sweeps::Sweep { far: sites.again, ..sweeps::Sweep::default() };
        if self.roads.pump().is_empty() {
            return sweep;
        }
        let built: Vec<_> =
            held.iter().map(|&[px, py]| dfo_hosts::land::sweeps::BuiltPixel { px, py, ..Default::default() }).collect();
        let layer = &self.roads.layer;
        sweep.far.extend(self.sweeps.roads_landed(&built, |x, y| layer.touches(x, y), false, |_, _| false).far);
        sweep
    }

    /// tamrielSweepsHost.js `sweepCapitalPixels`' skyline and prebuild sweeps, outdoors on the stream's ground, and
    /// the Arena port near the player (tamrielPortsHost.js `arenaPortNear`).
    fn sweep_skyline(&mut self, f: &HostFrame) {
        let g = f.loaded.and_then(|l| l.ground.as_ref()).filter(|_| f.outside);
        let eye = f.eye.map(|v| v as f32);
        let current = g.map(|g| g.pixel_at(eye)).map(|(x, y)| [x, y]);
        self.ports.step(current.map(|[x, y]| (x, y)), self.arena2.as_deref());
        self.capital_centre = self.ports.capital_centre(0);
        let at = skyline::SkylineIn { current, centre: self.capital_centre, ring: self.far_ring.as_ref() };
        let built = |x, y| g.is_some_and(|g| g.built((x, y)).is_some());
        self.skyline.sweep(&at, g.map(|g| g.origin()), built, &mut self.passes.landmarks);
    }

    fn stand_towns(&mut self) {
        let stood = self.stood_towns.iter().find_map(|t| t.monument);
        // the location frame's corner; its height only keys the ground's read again (the stone stands on the ground)
        self.monuments.stand(stood.map(|(m, _)| m), stood.map_or([0.0; 3], |(_, o)| [o[0], 0.0, o[1]]));
    }

    /// The hosts' frame, in world.js's order.
    pub fn step(&mut self, f: &HostFrame, out: &mut HostOut) {
        let online = self.wild_session;
        let wind = self.sky.map(|(ms, approach)| (shared_classic_minutes(ms), approach));
        self.passes.tick_wind(f.enhanced, f.view.minute as f64, &f.view.weather, wind);
        self.feed_rite(out);
        // outhosts: without the Bay lane's omen data, the rite's circle stands where the stars' gate scan puts it
        if online && matches!(self.bay_gate, Some(None)) {
            self.rite.feed.site = self.stars.rite_site(f.wall_ms);
        }
        self.rite.frame(f, online, out);
        let rite = &self.rite;
        self.broker.frame(f, self.cage.filter(|_| online), &|d, x, y| rite.is_broken(d, x, y), out); // pkg-panels-trade
        let origin = f.loaded.and_then(|l| l.ground.as_ref()).map(|g| g.origin());
        self.serpent.place(origin.filter(|_| f.outside), f.sea);
        self.serpent.frame(f, out);
        self.passes.particles = self.serpent.particles();
        self.sweep_skyline(f);
        self.tick_snow(f);
        self.tick_forecast(f);
        self.saddle.step(f);
        // outhosts: the forecast line said on the HUD when it changes
        self.forecast_frame(f, out);
        let feet = f.ground_at(f.eye[0], f.eye[2]).map(|y| [f.eye[0], y, f.eye[2]]);
        self.dragon_keep.tick(feet);
        self.stand_towns();
        self.witches.frame(f, self.town_map_id, online, out);
        self.monuments.frame(f);
        let alive = f.view.hud.health.0 > 0.0;
        self.wild_escrow.frame(f, self.wild_session, alive, out);
        // shortcut: whether a room signs the collect is the relay's room word, not in the app; none do here.
        self.wild_seize.frame(f, |_| false, out);
        // shortcut: the watch's refusals (raid_defenders_allowed) need the forms entity and the crime, not in the
        // app; the watch is not asked to defend until they are.
        self.raid.frame(self.raid_word.as_ref(), false, out);
        // outhosts: the saddle's read off the view's transport mode
        self.saddle.step(f);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use dfo_intent::WorldView;

    static VIEW: std::sync::LazyLock<WorldView> = std::sync::LazyLock::new(WorldView::default);
    static STORE: std::sync::LazyLock<crate::store::Store> = std::sync::LazyLock::new(crate::store::Store::default);

    /// A frame at the shared clock `wall_ms`, outdoors, with nothing loaded.
    pub fn frame_at(wall_ms: f64) -> HostFrame<'static> {
        HostFrame {
            dt: 0.05,
            wall_ms,
            view: &VIEW,
            eye: [0.0, 1.7, 0.0],
            fwd: [0.0, 0.0, 1.0],
            outside: true,
            loaded: None,
            sea: None,
            enhanced: false,
            own_sounds: false,
            paused: false,
            fog: [0.5; 3],
            store: &STORE,
        }
    }

    /// A fall receipt over `claims` as the wire carries it (`f1.<b64url claims>.<sig>`).
    fn receipt(claims: serde_json::Value) -> Value {
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let bytes = claims.to_string().into_bytes();
        let mut s = String::new();
        for ch in bytes.chunks(3) {
            let n = ch.iter().enumerate().fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
            (0..=ch.len()).for_each(|i| s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char));
        }
        Value::String(format!("f1.{s}.sig"))
    }

    fn fall(f: &str, k: &str) -> Value {
        let c = serde_json::json!({"f": f, "k": k, "c": "", "r": "0123456789ab", "w": -1, "i": 1000, "e": 2000});
        serde_json::json!({"k": "rc", "r": "0123456789ab", "rc": receipt(c)})
    }

    #[test]
    fn a_fall_signed_takes_my_drop_or_owes_my_foes_seizure() {
        let mut h = Scenes3Hosts::new(dfo_render::wgpu::TextureFormat::Bgra8Unorm, None);
        let mut out = HostOut::default();
        h.wild_session = true;
        let room = Value::String("w:1,2".into());
        h.heard("onWildRef", &[fall("me01", "them"), room.clone()], Some("me01"), 0.0, &mut out);
        assert_eq!(out.intents.len(), 1, "my own drop taken at once: {:?}", out.intents);
        h.heard("onWildRef", &[fall("them", "me01"), room.clone()], Some("me01"), 0.0, &mut out);
        h.heard("onWildRef", &[fall("them", "me01"), room], Some("me01"), 9e9, &mut out);
        assert_eq!(h.wild_seize.owed(), 1, "my foe's drop owed once, its first due kept");
        // someone else's fall, and none read without my self
        h.heard("onWildRef", &[fall("them", "else"), Value::Null], Some("me01"), 0.0, &mut out);
        h.heard("onWildRef", &[fall("me01", "them"), Value::Null], None, 0.0, &mut out);
        assert_eq!((out.intents.len(), h.wild_seize.owed()), (1, 1));
    }

    #[test]
    fn a_stood_town_keeps_its_map_id_and_gothway_garden_stands_its_monument() {
        use crate::hosts::living::TownBuilt;
        use crate::world::stream::living::CityNav;
        let mut h = Scenes3Hosts::new(dfo_render::wgpu::TextureFormat::Bgra8Unorm, None);
        let mut nav = CityNav::new(4, 4);
        nav.grid.iter_mut().for_each(|c| *c = 7 << 4);
        let town = |key: u32, name: &str, nav: CityNav| TownBuilt {
            key: i64::from(key),
            grid: Box::new(nav),
            town: dfo_society::lw_census::LwTown {
                map_id: 4242.0,
                name: Some(name.into()),
                region: Some(17.0),
                ..Default::default()
            },
            buildings: Vec::new(),
            doors: Vec::new(),
            town_name: Some(name.into()),
            region_name: None,
            origin: [100.0, 200.0],
        };
        let key = dfo_intent::world_pixel_key(120, 150);
        h.town_built(&town(key, "Gothway Garden", nav));
        h.town_built(&town(dfo_intent::world_pixel_key(5, 5), "Elsewhere", CityNav::new(1, 1)));
        let view = WorldView {
            place: Some(dfo_intent::Place::Exterior {
                px: 120,
                py: 150,
                region: String::new(),
                location: String::new(),
            }),
            ..WorldView::default()
        };
        h.stand_towns();
        assert_eq!(h.town_map_of(view.place.as_ref()), Some(4242));
        let site = h.monuments.sites[0].expect("LeFay's stone stands");
        assert!(site[0] > 100.0 && site[1] > 200.0, "inside the town's frame: {site:?}");
        assert!(h.monuments.sites[1].is_none());
        h.town_dropped(i64::from(key));
        h.stand_towns();
        assert_eq!((h.town_map_of(view.place.as_ref()), h.monuments.sites[0]), (None, None));
    }
}
