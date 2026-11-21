//! The bounty host (src/scenes/bountyHost.js `createBountyHost`), stood over dfo-trades `bounty::host::BountyHost`: its
//! `tick` each frame (the lapse, the party's word, the packs, the next notice), reaching the world through
//! [`BountyDeps`] as the JS host does through its deps.
//!
//! CLIENT-DECIDES (dfo-trades names the JS lines): a hunt's pack is stood by the page (world.js _standBountyPack) and
//! its kills counted off the page's foes. Here the stand is asked of the game (`bounty`/`stand` with the order): the
//! server stands the pack round the hunter, so the answer is the pack at the hunter's feet.
//! The ground a pack may stand on (world.js `siteOk`) is read off the Bay's map: land, no location of the game's own,
//! no spawned dungeon, no mountain; past the Bay, no place the world host stands there. The reward's notice waits for the screen and opens the Payday window (`notice`, taken by the client).

use std::collections::HashSet;
use std::path::PathBuf;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_events::gate::site::gate_sea_pixel;
use dfo_scene::build::read_arena2;
use dfo_trades::bounty::host::{BountyDeps, BountyHost as Law, Notice, Pixel, StandOrder, Stood};
use dfo_travel::route::TV_MOUNTAIN_CLIMATE;
use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};

use super::{HostFrame, HostOut};

/// The minutes in a classic day.
const DAY_MINUTES: f64 = 1440.0;

/// The Bay's map as `siteOk` reads it: each pixel's climate and height, and the pixels a location stands on.
pub struct BayGround {
    climate: Vec<i32>,
    /// The continent round the Bay (tamrielGround.js groundMaps, groundWoods): the climate and height siteOk reads
    /// past the Bay. None where its file will not read (then no pixel past the Bay is ok).
    continent: Option<dfo_terrain::continent::Continent>,
    /// Where the game's data is (the places past the Bay are read under it).
    arena2: PathBuf,
    heights: Vec<u8>,
    places: HashSet<(i64, i64)>,
    /// world.js openSea's Bay half (portSites.js openSeaOf over seaPixel): the water the map's border joins.
    open_sea: Vec<u8>,
}

/// src/world/portSites.js openSeaOf: the water cells a flood from the border reaches (4-connected).
pub fn open_sea_of(is_water: &dyn Fn(usize, usize) -> bool, w: usize, h: usize) -> Vec<u8> {
    let n = w * h;
    let mut sea = vec![0u8; n];
    let wet: Vec<bool> = (0..n).map(|i| is_water(i % w, i / w)).collect();
    let mut stack = Vec::new();
    let reach = |i: usize, sea: &mut [u8], stack: &mut Vec<usize>| {
        if wet[i] && sea[i] == 0 {
            sea[i] = 1;
            stack.push(i);
        }
    };
    for x in 0..w {
        reach(x, &mut sea, &mut stack);
        reach((h - 1) * w + x, &mut sea, &mut stack);
    }
    for y in 0..h {
        reach(y * w, &mut sea, &mut stack);
        reach(y * w + w - 1, &mut sea, &mut stack);
    }
    while let Some(c) = stack.pop() {
        let (x, y) = (c % w, c / w);
        if x > 0 {
            reach(c - 1, &mut sea, &mut stack);
        }
        if x + 1 < w {
            reach(c + 1, &mut sea, &mut stack);
        }
        if y > 0 {
            reach(c - w, &mut sea, &mut stack);
        }
        if y + 1 < h {
            reach(c + w, &mut sea, &mut stack);
        }
    }
    sea
}

impl BayGround {
    pub fn load(arena2: &std::path::Path) -> Result<BayGround, String> {
        let (m, c, p) = (
            read_arena2(arena2, "MAPS.BSA")?,
            read_arena2(arena2, "CLIMATE.PAK")?,
            read_arena2(arena2, "POLITIC.PAK")?,
        );
        let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
        let heights = WoodsFile::new(&read_arena2(arena2, "WOODS.WLD")?).map_err(|e| e.0)?.height_map;
        let climate: Vec<i32> =
            (0..500).flat_map(|y| (0..1000).map(move |x| (x, y))).map(|(x, y)| maps.climate_index(x, y)).collect();
        let mut places = HashSet::new();
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for e in &reg.map_table {
                let (x, y) = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                places.insert((i64::from(x), i64::from(y)));
            }
        }
        let water = |x: usize, y: usize| {
            let i = y * 1000 + x;
            gate_sea_pixel(f64::from(climate[i]), f64::from(heights.get(i).copied().unwrap_or(0)))
        };
        let open_sea = open_sea_of(&water, 1000, 500);
        let continent = dfo_terrain::continent::Continent::load_default().ok();
        Ok(BayGround { climate, continent, arena2: arena2.to_path_buf(), heights, places, open_sea })
    }

    /// A pixel's climate and height byte off the Bay, as the composed maps read it: the Eltheric Ocean's in its law's
    /// box (ethericSea.js etherClimateIndex, etherWoods), else the continent's (tamrielGround.js groundClimateIndex,
    /// groundWoods, blended from the Bay's clamped edge). None without the continent.
    fn ground_beyond(&self, x: i32, y: i32) -> Option<(i32, u8)> {
        use dfo_terrain::ether::{ether_climate_at, ether_height_byte, in_ether_law};
        if in_ether_law(x, y) {
            return Some((ether_climate_at(x, y), ether_height_byte(x, y)));
        }
        let c = self.continent.as_ref()?;
        // BAY-OWN: WOODS.WLD's own grid, clamped at its edge as woodsFile.js getHeightMapValue does
        let edge = self.heights.get((y.clamp(0, 499) * 1000 + x.clamp(0, 999)) as usize).copied().unwrap_or(0);
        Some((c.climate(x, y), dfo_terrain::continent::ground_height_byte(edge, c, x, y)))
    }

    /// world.js seaPixel off the Bay: overworldModel.js isWaterPixel over the composed climate and height.
    fn sea_pixel_beyond(&self, x: i32, y: i32) -> bool {
        self.ground_beyond(x, y).is_some_and(|(c, h)| gate_sea_pixel(f64::from(c), f64::from(h)))
    }

    /// world.js openSea: the Eltheric Ocean's water round its isles; on the Bay (BAY-OWN) the water its border joins;
    /// past it the continent's sea, never one of the picture's lakes (arenaPlaces.js pastBayLakeAt), and Lake Rumare's
    /// water the Imperial City's plan leaves the sea's (rumareWaters.js rumareSeaPixel).
    // shortcut: the lands past the Bay are taken as on (shared.js tamrielLandOn); read its switch when the app has one.
    pub fn open_sea(&self, x: i32, y: i32) -> bool {
        if dfo_terrain::ether::in_ether(x, y) {
            return self.sea_pixel_beyond(x, y);
        }
        if dfo_terrain::in_bay(x, y) {
            return self.open_sea[(y * 1000 + x) as usize] == 1;
        }
        let Some(t) = crate::places::past_trace(&self.arena2) else { return false };
        let lake = || {
            dfo_ruleso::arena_places::Land::new(&t.trace, &t.law, &t.lakes, t.fit)
                .past_bay_lake_at(f64::from(x), f64::from(y))
        };
        let rumare = || {
            use dfo_terrain::deepwaters::rumare::{waterfront_canal, Rumare};
            static CITY: std::sync::OnceLock<Option<Rumare>> = std::sync::OnceLock::new();
            let city = CITY.get_or_init(|| {
                waterfront_canal(&t.law, &t.fit)
                    .map(|c| Rumare::at(&c, dfo_scene::makers::imperial_city::imperial_land))
            });
            city.as_ref().is_some_and(|c| c.sea_pixel(x, y))
        };
        (self.sea_pixel_beyond(x, y) && !lake()) || rumare()
    }

    /// world.js siteOk: on the Bay inside its border and off the game's own places, past it off the places the
    /// world host stands there (`placeOnPixel`); never a spawned dungeon's pixel, the sea or a mountain. Past the Bay
    /// the climate and height are the composed maps' ([`Self::ground_beyond`]).
    // shortcut: past the Bay placeOnPixel's lairs (tamrielPlacesHost.js lairAt, its lairStandsAt roll) are not
    // ported, so a lair's pixel may take a pack; port the roll to close it.
    pub fn site_ok(&self, x: i64, y: i64) -> bool {
        let (xi, yi) = (x as i32, y as i32);
        let bay = dfo_terrain::in_bay(xi, yi);
        if bay && !(x > 0 && y > 0 && x < 999 && y < 499) {
            return false;
        }
        let placed =
            if bay { self.places.contains(&(x, y)) } else { crate::places::town_on_pixel_past(&self.arena2, xi, yi) };
        if placed || spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE) {
            return false;
        }
        let (climate, height) = if bay {
            let i = (y * 1000 + x) as usize;
            (self.climate[i], self.heights.get(i).copied().unwrap_or(0))
        } else {
            let Some(g) = self.ground_beyond(xi, yi) else { return false };
            g
        };
        let climate = f64::from(climate);
        !gate_sea_pixel(climate, f64::from(height)) && climate != TV_MOUNTAIN_CLIMATE as f64
    }
}

pub struct BountyHost {
    pub law: Law,
    /// The character's level (`playerEntity.level`), set each frame by the client.
    pub level: f64,
    /// Where the Bay's map is read (the client's ARENA2).
    pub arena2: Option<PathBuf>,
    pub bay: Option<Option<BayGround>>,
    /// The reward's notice raised, for the client's Payday window.
    pub notice: Option<Notice>,
    /// The world's clock in classic minutes, counted from the minute of the day the view tells (a day is added each
    /// time the minute wraps).
    days: f64,
    last_minute: Option<f64>,
}

impl Default for BountyHost {
    fn default() -> Self {
        BountyHost { law: Law::new(), level: 1.0, arena2: None, bay: None, notice: None, days: 0.0, last_minute: None }
    }
}

struct Deps<'a, 'b> {
    now: f64,
    f: &'a HostFrame<'b>,
    out: &'a mut HostOut,
    level: f64,
    bay: Option<&'a BayGround>,
    notice: &'a mut Option<Notice>,
}

impl BountyDeps for Deps<'_, '_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn level(&self) -> f64 {
        self.level
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        match &self.f.view.place {
            Some(p @ dfo_intent::Place::Exterior { location, .. })
                if p.pixel().is_some_and(|(x, y)| (i64::from(x), i64::from(y)) == (px, py)) =>
            {
                location.clone()
            }
            _ => String::new(),
        }
    }
    fn site_ok(&self, x: i64, y: i64) -> bool {
        self.bay.is_some_and(|b| b.site_ok(x, y))
    }
    fn player_pixel(&self) -> Option<Pixel> {
        let (x, y) = self.f.view.place.as_ref()?.pixel()?;
        Some(Pixel { x: i64::from(x), y: i64::from(y) })
    }
    fn can_stand(&self) -> bool {
        // world.js canStand: in the street, a living player, no window over the game
        // shortcut: resting, a journey, swimming and a deck are not in the view; the server refuses those stands
        self.f.outside && !self.f.paused && self.f.view.hud.health.0 > 0.0
    }
    fn stand_pack(&mut self, o: &StandOrder) -> Option<Stood> {
        // CLIENT-DECIDES in the JS (_standBountyPack): the stand is asked of the game
        let order = serde_json::to_string(o).ok()?;
        self.out.intents.push(crate::hosts::combat::ask("bounty", "stand", vec![order]));
        Some(Stood::Foes { dx: 0.0, dz: 0.0, count: o.count.max(0) as usize })
    }
    fn say(&mut self, line: &str) {
        self.out.says.push(line.to_owned());
    }
    fn show_notice(&mut self, n: &Notice) -> bool {
        // the notice waits for the screen: no window over the game, none waiting
        if self.f.paused || self.notice.is_some() {
            return false;
        }
        *self.notice = Some(n.clone());
        true
    }
}

impl BountyHost {
    /// The world's clock, classic minutes.
    pub fn now(&mut self, minute: f64) -> f64 {
        if self.last_minute.is_some_and(|m| minute < m) {
            self.days += 1.0;
        }
        self.last_minute = Some(minute);
        self.days * DAY_MINUTES + minute
    }

    /// `tick(dt)`: indoors and out, as world.js ticks it.
    pub fn tick(&mut self, f: &HostFrame, out: &mut HostOut) {
        let now = self.now(f64::from(f.view.minute));
        if self.bay.is_none() {
            if let Some(a) = self.arena2.as_deref() {
                let b = BayGround::load(a);
                if let Err(e) = &b {
                    eprintln!("bounty: no map ({e})");
                }
                self.bay = Some(b.ok());
            }
        }
        let bay = self.bay.as_ref().and_then(Option::as_ref);
        let mut d = Deps { now, f, out, level: self.level, bay, notice: &mut self.notice };
        self.law.tick(&mut d, f.dt);
    }
}

/// The reward's notice as the Payday window reads it (bountyHost.js mountBountyNotice's rows).
pub fn payday_of(n: &Notice) -> dfo_ui_systems::bounty::PaydayNotice {
    dfo_ui_systems::bounty::PaydayNotice {
        title: n.title.clone(),
        heading: n.heading.clone(),
        story: n.story.clone(),
        by_mate: n.by_mate.clone(),
        gold: n.reward.gold.chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0),
        item: n.reward.item.clone(),
        tier: n.reward.tier.clone(),
        condition: n.reward.condition.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_open_sea_is_the_water_the_border_joins() {
        // a 5 x 4 map: water along the left edge, and a lake in the middle that touches no edge
        let water = |x: usize, y: usize| x == 0 || (x == 2 && y == 2);
        let sea = open_sea_of(&water, 5, 4);
        assert_eq!(sea[0], 1);
        assert_eq!(sea[3 * 5], 1);
        assert_eq!(sea[2 * 5 + 2], 0, "the lake is no sea");
    }

    #[test]
    fn the_bay_ground_refuses_the_edge_a_town_and_the_sea() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let b = BayGround::load(&a).unwrap();
        assert!(!b.site_ok(0, 10) && !b.site_ok(999, 10));
        let town = *b.places.iter().find(|(x, y)| *x > 0 && *y > 0 && *x < 999 && *y < 499).unwrap();
        assert!(!b.site_ok(town.0, town.1));
        assert!((1..999).any(|x| b.site_ok(x, 250)), "some open land");
    }

    #[test]
    fn past_the_bay_a_town_refuses_a_pack_and_open_land_takes_one() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let b = BayGround::load(&a).unwrap();
        let Some(bake) = crate::places::places_bake() else { return };
        let p = bake.arena.iter().find(|p| !dfo_terrain::in_bay(p.bx, p.by)).expect("a place past the Bay");
        assert!(crate::places::town_on_pixel_past(&a, p.bx, p.by), "{} stands on its pixel", p.name);
        assert!(!b.site_ok(i64::from(p.bx), i64::from(p.by)));
        // the land about that town: some pixel takes a pack
        let (x, y) = (i64::from(p.bx), i64::from(p.by));
        let mut near = (-6..=6).flat_map(|dx| (-6..=6).map(move |dy| (x + dx, y + dy)));
        assert!(near.any(|(x, y)| b.site_ok(x, y)), "some open land about {}", p.name);
    }

    #[test]
    fn the_open_sea_reaches_past_the_bay() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let b = BayGround::load(&a).unwrap();
        if crate::places::past_trace(&a).is_none() || b.continent.is_none() {
            return;
        }
        // a port past the Bay stands on the sea's shore: the open sea within a few pixels of it, and its own pixel land
        let Some(bake) = crate::places::places_bake() else { return };
        let port = bake.arena.iter().find(|p| p.port && !dfo_terrain::in_bay(p.bx, p.by)).expect("a port past the Bay");
        let (x, y) = (port.bx, port.by);
        let mut near = (-4..=4).flat_map(|dx| (-4..=4).map(move |dy| (x + dx, y + dy)));
        assert!(near.any(|(x, y)| b.open_sea(x, y)), "the sea by {}", port.name);
        assert!(!b.open_sea(x, y), "{} stands on land", port.name);
    }
}
