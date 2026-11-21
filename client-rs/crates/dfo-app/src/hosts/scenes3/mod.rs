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
pub mod landform_sites;
pub mod monument;
pub mod online_feed;
pub mod ports;
pub mod raid;
pub mod raid_sites;
pub mod ride;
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
    /// The view's riding state: the transport the saddle and the dragon's view read.
    pub ride: ride::Ride,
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
            ride: Default::default(),
            town_meets: Default::default(),
            sky: None,
            arena2: None,
            snow_feed: None,
            bay_gate: None,
            stars: online_feed::StarNights::new(arena2),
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
    }

    /// The ride's frame (exterior.js's saddle step, then the dragon's view): the rider put on foot indoors, the
    /// saddle's pace and read, and my dragon under me. `plus` the Enhanced Plus skin (the panel's gate), `staff_dragon`
    /// an Admin's `/dragon`, `yaw` the camera's, `gallop` the run held, `pref` the panel's choice (`saddlePanel`).
    /// Answers the panel's data, None out of the saddle.
    pub fn ride_frame(
        &mut self,
        f: &HostFrame,
        plus: bool,
        staff_dragon: bool,
        yaw: f64,
        gallop: bool,
        pref: &str,
    ) -> Option<dfo_ui_enhanced::play::saddle::SaddleData> {
        use dfo_motor::ride::TransportMode;
        self.ride.place(f.outside);
        let feet = [f.eye[0], f.eye[1] - dfo_motor::motor::EYE_HEIGHT, f.eye[2]];
        self.saddle.roll(if f.paused { 0.0 } else { f.dt }, feet, gallop);
        // shortcut: no Horse Cart and Cargo runtime, upkeep or wagon in the app: the read names no horse, no
        // supplies and no wagon, and the panel's key has no binding yet (toggle false).
        let ride = dfo_rulesl::saddle_read::RideIn::default();
        let read = self
            .saddle
            .frame(plus && f.outside, self.ride.word(), &ride, None, None, [0.0; 3], f.paused, false)
            .cloned();
        self.saddle.mounted_ms = read.as_ref().map(|_| self.saddle.mounted_ms.unwrap_or(f.wall_ms));
        self.dragon_view.ride(self.ride.mode == TransportMode::Dragon || staff_dragon);
        // shortcut: the app has no third-person camera (player/mwView.js); out of the head is never true, so my
        // dragon stands in the world only once that camera lands.
        self.dragon_view.frame(feet, yaw, false, f.dt);
        let saddle = read?;
        Some(dfo_ui_enhanced::play::saddle::SaddleData {
            saddle: Some(saddle),
            mode: pref.to_owned(),
            open: self.saddle.open,
            since: self.saddle.mounted_ms.map(|m| f.wall_ms - m),
            mouse_free: true,
            free_key: "Y".into(),
            ..Default::default()
        })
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

    #[test]
    fn the_saddle_stands_only_astride_outdoors_and_a_door_puts_the_rider_on_foot() {
        let mut h = Scenes3Hosts::new(dfo_render::wgpu::TextureFormat::Rgba8Unorm, None);
        let f = frame_at(1000.0);
        assert!(h.ride_frame(&f, true, false, 0.0, false, "auto").is_none(), "on foot");
        h.ride.pick("Horse", false);
        assert!(h.ride_frame(&f, false, false, 0.0, false, "auto").is_none(), "the panel is Enhanced Plus's");
        let d = h.ride_frame(&f, true, false, 0.0, false, "auto").expect("astride");
        assert_eq!((d.saddle.unwrap().mode.as_str(), d.since), ("Horse", Some(0.0)));
        let later = frame_at(3000.0);
        assert_eq!(h.ride_frame(&later, true, false, 0.0, false, "auto").unwrap().since, Some(2000.0));
        let indoors = HostFrame { outside: false, ..frame_at(4000.0) };
        assert!(h.ride_frame(&indoors, true, false, 0.0, false, "auto").is_none());
        assert_eq!(h.ride.word(), "Foot");
        h.ride.pick("Dragon", true);
        h.ride_frame(&f, true, false, 0.0, false, "auto");
        assert!(h.dragon_view.ride(true) > 0.0 && !h.dragon_view.shown(), "ridden, but only first person here");
    }
}
