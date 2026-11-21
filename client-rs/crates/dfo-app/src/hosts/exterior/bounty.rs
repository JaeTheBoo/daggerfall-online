//! The bounty host (src/scenes/bountyHost.js `createBountyHost`), stood over dfo-trades `bounty::host::BountyHost`: its
//! `tick` each frame (the lapse, the party's word, the packs, the next notice), reaching the world through
//! [`BountyDeps`] as the JS host does through its deps.
//!
//! CLIENT-DECIDES (dfo-trades names the JS lines): a hunt's pack is stood by the page (world.js _standBountyPack) and
//! its kills counted off the page's foes. Here the stand is asked of the game (`bounty`/`stand` with the order): the
//! server stands the pack round the hunter, so the answer is the pack at the hunter's feet.
//! The ground a pack may stand on (world.js `siteOk`) is read off the Bay's map: land, no location of the game's own,
//! no spawned dungeon, no mountain. Shortcut: past the Bay no pixel is ok (the province's places are the rules
//! thread's). The reward's notice waits for the screen and opens the Payday window (`notice`, taken by the client).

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
        Ok(BayGround { climate, heights, places, open_sea })
    }

    /// world.js openSea on the Bay (BAY-OWN); past it no pixel is the sea here (the province's sea is the rules
    /// thread's).
    pub fn open_sea(&self, x: i32, y: i32) -> bool {
        (0..1000).contains(&x) && (0..500).contains(&y) && self.open_sea[(y * 1000 + x) as usize] == 1
    }

    /// world.js siteOk's Bay branch.
    pub fn site_ok(&self, x: i64, y: i64) -> bool {
        if !(x > 0 && y > 0 && x < 999 && y < 499) {
            return false;
        }
        let i = (y * 1000 + x) as usize;
        let climate = f64::from(self.climate[i]);
        let height = f64::from(self.heights.get(i).copied().unwrap_or(0));
        !self.places.contains(&(x, y))
            && !spawns_dungeon(WORLD_SALT, x as f64, y as f64, ANY_SPAWN_CHANCE)
            && !gate_sea_pixel(climate, height)
            && climate != TV_MOUNTAIN_CLIMATE as f64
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
    // pkg-worldhosts-passes: the dungeon hunt (world.js standDungeonPack: bountyDungeonPack.js in the room's pool)
    fn dungeon_pixel(&self) -> Option<Pixel> {
        match &self.f.view.place {
            Some(p @ dfo_intent::Place::Dungeon { .. }) => {
                p.pixel().map(|(x, y)| Pixel { x: i64::from(x), y: i64::from(y) })
            }
            _ => None,
        }
    }
    fn can_stand_dungeon(&self) -> bool {
        matches!(self.f.view.place, Some(dfo_intent::Place::Dungeon { .. }))
            && !self.f.paused
            && self.f.view.hud.health.0 > 0.0
    }
    fn stand_dungeon_pack(&mut self, o: &StandOrder) -> Option<Stood> {
        let (mobile, count) = (u32::try_from(o.mobile_type).ok()?, u32::try_from(o.count).ok().filter(|&c| c > 0)?);
        self.out.dungeon_pack = Some((mobile, count));
        Some(Stood::Foes { dx: 0.0, dz: 0.0, count: count as usize })
    }
    // pkg-worldhosts-passes end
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
}
