//! The outdoor scene hosts no other list stands (src/scenes/*Host.js), and the draws of the render passes they and
//! the combat list feed (`draw`). Each host is made once and stepped from the client's frame after the exterior's and
//! the dungeon's, reading the same [`HostFrame`] and writing into the same [`HostOut`]: sounds, lines and requests.
//! The land hosts (roads, landforms, sweeps, town meets, trees) answer the stream's asks and are not stepped here.
//! What a host would decide in the JS goes to the server as a request; a rule not yet in the app is a seam named in
//! the host's own file.

// shortcut: the hosts' answer doors (an escrow held, a fall heard, a caravan's choice ...) wait for the online driver
// (NetWorld) that calls them; drop this allow when dfo-app drives a NetWorld.
#![allow(dead_code)]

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
pub mod snow_cover;
pub mod snow_feed;
pub mod sweeps;
pub mod tamriel_roads;
pub mod town_meets;
pub mod trees;
pub mod weather;
pub mod wild_drop;
pub mod wild_escrow;
pub mod wild_seize;
pub mod witches;

pub use crate::hosts::combat::ask;
pub use crate::hosts::exterior::{HostFrame, HostOut};
use dfo_travel::clock::shared_classic_minutes;

/// This list's hosts and passes.
pub struct Scenes3Hosts {
    pub passes: draw::Passes,
    pub sheet: draw::FlatSheet,
    pub rite: rite::RiteSceneHost,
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
    pub saddle: saddle::SaddleHost,
    pub town_meets: town_meets::TownMeetsHost,
    /// The online sky's relay clock (ms) and storms' approach (`NetWorld::sky_clock`); None offline.
    pub sky: Option<(f64, f64)>,
    /// The game's data, read for the snow lane's climates.
    pub arena2: Option<std::path::PathBuf>,
    /// The snow lane's lattice, loaded on the lane's first frame (None: not yet asked; Some(None): no data).
    pub snow_feed: Option<Option<snow_feed::SnowFeed>>,
    /// The Bay lane's breach the rite stands at, loaded on the first online frame (as `snow_feed`).
    pub bay_gate: Option<Option<rite_feed::BayGate>>,
    /// The Starfall's nights over the gate's scan (the online rows' stars).
    pub stars: online_feed::StarNights,
    /// The Bay's places by pixel, for the town meets.
    bay_places: land::BayPlaces,
    /// The towns the eye's pixel meets, read at `meets_at`.
    pub meets: Option<Vec<(i32, i32, town_meets::Outline)>>,
    meets_at: Option<(i32, i32)>,
    /// The weather map over the land and the snow's lattice, made at the first ground.
    pub weather: Option<weather::Weather>,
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
            monuments: Default::default(),
            aurum: Default::default(),
            town_map_id: None,
            towns: Default::default(),
            ports: ports::PortsHost,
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
            saddle: Default::default(),
            town_meets: Default::default(),
            sky: None,
            snow_feed: None,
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

    /// The overworld forecast (overworldForecastHost.js `line`, which the travel view's sky shows): read off the weather
    /// map at the eye and said on the HUD when it changes.
    // shortcut: no journey is handed in (Travel Options' way ahead), so the line is always the place's own.
    fn forecast_frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        let (Some(w), Some(g)) = (self.weather.as_ref(), f.loaded.and_then(|l| l.ground.as_ref())) else { return };
        let field = weather::field_of([f.eye[0], f.eye[2]], g.origin());
        let minute = dfo_travel::clock::shared_classic_minutes(f.wall_ms);
        let at = |x: f64, z: f64, m: f64| w.forecast_at(x, z, m);
        let line = self.forecast.line(f.wall_ms, field, minute, false, &at, None, &|_, _, _| String::new());
        if f.outside && !line.is_empty() && line != self.forecast_said {
            out.says.push(line.clone());
            self.forecast_said = line;
        }
    }

    /// The snow host's tick over the lattice: on the enhanced lane outdoors, once the world's whole clock is known
    /// (offline the app keeps the minute of the day only, and the pack would roll back each midnight).
    fn tick_snow(&mut self, f: &HostFrame) {
        let now = self.sky.map(|(ms, _)| shared_classic_minutes(ms)).filter(|_| f.enhanced && f.outside);
        if now.is_some() && self.snow_feed.is_none() {
            let loaded = self.arena2.as_deref().map(snow_feed::SnowFeed::load);
            if let Some(Err(e)) = &loaded {
                eprintln!("snow cover: {e}");
            }
            self.snow_feed = Some(loaded.and_then(Result::ok));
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
        self.serpent.frame(f, out);
        self.tick_snow(f);
        // outhosts: the forecast line off the weather map
        self.forecast_frame(f, out);
        let feet = f.ground_at(f.eye[0], f.eye[2]).map(|y| [f.eye[0], y, f.eye[2]]);
        self.dragon_keep.tick(feet);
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
}
