//! The living world stood in the app (src/scenes/pixelBuild.js's `new LivingTown(nav, ...)`, stepped as
//! src/scenes/world.js steps `p.population.update`): one dfo-society LivingTown a built town pixel, made when the
//! streamed world reports the pixel's town built and dropped with the pixel. Each frame every town lays its people
//! for the day, and the people on the street come back as the frame's townsfolk mobiles.
//!
//! The streamed world hands the towns in through [`PixelBuilds`] (a plain trait: the build owns the nav grid, the
//! buildings and the doors). The roads' word (who is away, who visits) comes through [`RoadsDoor`]: the trips over
//! the world's registry (world/living_trips.rs, world/living_books.rs) stand where the registry does.
//!
//! The living world decides nothing the server keeps: its people are the client's own street (CLIENT-DECIDES,
//! as the JS's). Its rules are dfo-society's.

use std::cell::Cell;
use std::rc::Rc;

use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_items::dfrandom::DfRandom;
use dfo_society::lw_census::{CensusWorld, LwBuilding, LwTown};
use dfo_society::lw_living_town::{LivingHost, LivingTown, RoadsWord, TownInput};
use dfo_society::lw_places::Door;
use dfo_society::lw_town_paths::NavGrid;

/// src/systems/worldTick.js CLASSIC_MINUTES_PER_SECOND: the living clock's rate offline.
pub const CLASSIC_MINUTES_PER_SECOND: f64 = 12.0 / 60.0;
/// src/characters/mobile/mobilePerson.js PERSON_MOVE_SPEED (m/s).
pub const PERSON_MOVE_SPEED: f64 = 1.3;
/// The mobiles' ids the living world's people take: above every server id the source hands out.
pub const LIVING_ID_BASE: u64 = 1 << 48;

/// A town pixel built by the streamed world: what `new LivingTown(nav, livingOf)` reads.
pub struct TownBuilt {
    /// The pixel's world key (`worldPixelKey`).
    pub key: i64,
    pub grid: Box<dyn NavGrid>,
    pub town: LwTown,
    pub buildings: Vec<LwBuilding>,
    pub doors: Vec<Door>,
    pub town_name: Option<String>,
    pub region_name: Option<String>,
    /// The location frame's origin in scene metres (x, z): a body's place is in that frame.
    pub origin: [f64; 2],
}

/// The streamed world's per-pixel build events, as the living world takes them.
pub trait PixelBuilds {
    /// A town pixel is built (its nav grid, buildings and doors laid).
    fn town_built(&mut self, built: TownBuilt);
    /// A pixel's build is dropped.
    fn pixel_dropped(&mut self, key: i64);
}

/// The roads' word for a town's day (src/scenes/world.js `livingTripsOf`): None while its ways are still asked.
pub trait RoadsDoor {
    fn trips_of(&mut self, town: &LwTown, day: f64) -> Option<RoadsWord>;
}

/// The census's world reads (src/world/worldWide/worldGrid.js `areaRace`, src/characters/areaNameBank.js
/// `nameBankOfArea`, src/characters/personNames.js `personName`) over the crates' tables.
pub struct AppCensus;

impl CensusWorld for AppCensus {
    fn area_race(&self, area: f64) -> Option<String> {
        let a = area as i64;
        if dfo_events::gate::site::is_bay_area(a) {
            let red = dfo_assets::maps::REGION_RACES.get(a as usize) == Some(&1);
            return Some(if red { "Redguard" } else { "Breton" }.into());
        }
        let t = dfo_travel::world::theatre_of_area(area);
        if t <= 0 {
            return None;
        }
        let key = dfo_rulesg::past_bay_rows::THEATRE_KEYS.get(t as usize)?;
        let race = dfo_rulesg::tamriel_people::PROVINCE_RACES.iter().find(|p| p.0 == *key).and_then(|p| p.1);
        Some(race.unwrap_or("Imperial").into())
    }
    fn theatre_of_area(&self, area: f64) -> f64 {
        dfo_travel::world::theatre_of_area(area) as f64
    }
    fn biome_key_at(&self, _px: f64, _py: f64) -> Option<String> {
        // shortcut: src/world/tamriel/tamrielBiomes.js tamrielBiomeAt is not ported; a town's dress then reads
        // its race alone. Port it with the land past the Bay's biomes.
        None
    }
    fn name_bank_of_area(&self, area: f64) -> i32 {
        use dfo_rulesg::tamriel_people::{name_bank_of_race, BANK_IMPERIAL};
        // shortcut: a Bay area reads its race's bank; the JS reads getNameBankOfRegion, whose few special regions
        // are not ported (src/characters/nameHelper.js getNameBankOfRegion).
        match self.area_race(area).as_deref() {
            Some("Imperial") => BANK_IMPERIAL as i32,
            r => name_bank_of_race(r.unwrap_or("Breton")) as i32,
        }
    }
    fn person_name(&self, srand: u32, bank: i32, gender: i32, race: &str, region: f64, home: Option<&str>) -> String {
        let mut rng = DfRandom::new(srand);
        let name =
            dfo_netrest::names::region::person_name(&mut rng, bank as f64, gender as f64, Some(race), region, home);
        name.unwrap_or_default()
    }
    fn full_name(&self, srand: u32, bank: i32, gender: i32) -> String {
        let mut rng = DfRandom::new(srand);
        dfo_items::painting::full_name(&mut rng, bank.clamp(0, 7) as usize, gender == 1, "sen")
    }
}

/// What a town asks of the app: the clock, its rate, the player's name, the roads' word.
struct AppLiving {
    clock: Rc<Cell<f64>>,
    player: Rc<std::cell::RefCell<Option<String>>>,
    roads: Option<Rc<std::cell::RefCell<dyn RoadsDoor>>>,
    town: LwTown,
}

impl LivingHost for AppLiving {
    fn clock(&self) -> f64 {
        self.clock.get()
    }
    fn rate(&self) -> f64 {
        // shortcut: online the JS reads livingBaseRate (the shared clock's); the app's sky runs the classic rate.
        CLASSIC_MINUTES_PER_SECOND
    }
    fn player_name(&self) -> Option<String> {
        self.player.borrow().clone()
    }
    fn has_trips(&self) -> bool {
        self.roads.is_some()
    }
    fn trips_of(&mut self, day: f64) -> Option<RoadsWord> {
        self.roads.as_ref()?.borrow_mut().trips_of(&self.town, day)
    }
}

/// One standing town.
struct Standing {
    key: i64,
    town: LivingTown,
    origin: [f64; 2],
    /// pkg-winrows-streetpress: each building's key and quality, for a walker's Met.
    quality: Vec<(f64, f64)>,
}

/// The living world's host.
#[derive(Default)]
pub struct LivingWorld {
    towns: Vec<Standing>,
    /// The sky's minute since the epoch, as the frame's minute of the day carries it.
    clock: Rc<Cell<f64>>,
    last_minute: Option<u16>,
    player: Rc<std::cell::RefCell<Option<String>>>,
    pub roads: Option<Rc<std::cell::RefCell<dyn RoadsDoor>>>,
    // pkg-winrows-residents: the last frame's street bodies (feet in scene metres, town, pool row), for a press.
    street: Vec<([f64; 3], usize, usize)>,
}

impl PixelBuilds for LivingWorld {
    fn town_built(&mut self, b: TownBuilt) {
        self.pixel_dropped(b.key);
        let host = AppLiving {
            clock: self.clock.clone(),
            player: self.player.clone(),
            roads: self.roads.clone(),
            town: b.town.clone(),
        };
        let quality = b.buildings.iter().map(|x| (x.key, x.quality.unwrap_or(0.0))).collect();
        // pixelBuild.js: mpm PERSON_MOVE_SPEED / livingBaseRate()
        let input = TownInput {
            grid: b.grid,
            town: b.town,
            buildings: b.buildings,
            doors: b.doors,
            places: None,
            mpm: PERSON_MOVE_SPEED / CLASSIC_MINUTES_PER_SECOND,
            town_name: b.town_name,
            region_name: b.region_name,
            world: &AppCensus,
        };
        self.towns.push(Standing {
            key: b.key,
            town: LivingTown::new(input, Box::new(host)),
            origin: b.origin,
            quality,
        });
    }
    fn pixel_dropped(&mut self, key: i64) {
        self.towns.retain(|t| t.key != key);
    }
}

impl LivingWorld {
    pub fn new() -> LivingWorld {
        LivingWorld::default()
    }

    // pkg-winrows-lastrows
    /// The towns standing (each its census row), for the census's reads by map id.
    pub fn towns_standing(&self) -> Vec<LwTown> {
        self.towns.iter().map(|s| s.town.town.clone()).collect()
    }

    /// How many towns stand.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.towns.len()
    }

    /// One frame: the clock carried, every town's day laid (`population.update(dt, local, yaw, ...)`), and the
    /// people on its street as mobiles in scene metres. `paused` freezes the street (a talk window's `dt` 0).
    pub fn frame(&mut self, dt: f64, minute: u16, eye: [f64; 3], yaw: f64, player: Option<&str>) -> Vec<Mobile> {
        if let Some(last) = self.last_minute {
            self.clock.set(self.clock.get() + (minute as f64 - last as f64).rem_euclid(1440.0));
        } else {
            self.clock.set(minute as f64);
        }
        self.last_minute = Some(minute);
        *self.player.borrow_mut() = player.map(str::to_string);
        let mut out = Vec::new();
        self.street.clear();
        for (ti, s) in self.towns.iter_mut().enumerate() {
            let local = [eye[0] - s.origin[0], eye[1], eye[2] - s.origin[1]];
            for row in s.town.update(dt, local, yaw) {
                let Some(r) = s.town.pool.get(row) else { continue };
                let b = &r.body;
                let feet = [b.pos[0] + s.origin[0], b.pos[1], b.pos[2] + s.origin[1]];
                self.street.push((feet, ti, row)); // pkg-winrows-residents
                out.push(Mobile {
                    id: LIVING_ID_BASE + (s.key as u64 & 0xffff_ffff) * 1024 + row as u64,
                    kind: MobileKind::Person { archive: b.archive.max(0) as u16 },
                    anim: if b.moving { MobileAnim::Move } else { MobileAnim::Idle },
                    feet: [(b.pos[0] + s.origin[0]) as f32, b.pos[1] as f32, (b.pos[2] + s.origin[1]) as f32],
                    yaw: b.yaw as f32,
                });
            }
        }
        out
    }
}

impl LivingWorld {
    /// hosts3-peers2: the last frame's street walkers, each its resident's name (mobilePersonName) and its feet.
    pub fn street_people(&self) -> Vec<(Option<String>, [f64; 3])> {
        let name = |ti: usize, row: usize| Some(self.towns.get(ti)?.town.pool.get(row)?.res.as_ref()?.name.clone());
        self.street.iter().map(|&(feet, ti, row)| (name(ti, row), feet)).collect()
    }
}

// pkg-winrows-residents
/// A census resident as the JS object reads (src/systems/livingWorld/census.js `mintResident`'s keys), for the legacy
/// host's topic rows and the talk's `resident`.
pub fn resident_json(r: &dfo_society::lw_census::Resident) -> serde_json::Value {
    serde_json::json!({
        "id": r.id, "town": r.town, "slot": r.slot, "roll": r.roll.to_string(), "name": r.name,
        "gender": r.gender, "sex": r.sex, "race": r.race, "variant": r.variant, "archive": r.archive,
        "face": r.face, "guard": r.guard, "job": r.job, "home": r.home, "work": r.work, "temper": r.temper,
        "social": r.social, "pious": r.pious, "drink": r.drink, "cls": r.cls, "level": r.level,
        "faction": r.faction, "civvies": r.civvies,
    })
}

// pkg-winrows-streetpress
/// What a street press weighs besides the walkers: the place's walls (OnlineWorld::floor's collider), the nearest
/// door along the aim, and the climate at a map pixel (None reads the world's own, CLIMATE.PAK and the continent).
#[derive(Default)]
pub struct PressWorld<'a> {
    pub walls: Option<&'a dfo_motor::collider::Collider>,
    pub door: Option<f64>,
    pub climate: Option<&'a dyn Fn(i32, i32) -> i32>,
}

/// The world's climate (groundClimateIndex Tamriel-wide), read once a run; None without ARENA2.
fn world_climate() -> Option<&'static crate::hosts::scenes3::snow_feed::WorldClimate> {
    use std::sync::OnceLock;
    static C: OnceLock<Option<crate::hosts::scenes3::snow_feed::WorldClimate>> = OnceLock::new();
    C.get_or_init(|| crate::hosts::scenes3::snow_feed::WorldClimate::load(&dfo_assets::arena2_path()?).ok()).as_ref()
}

impl LivingWorld {
    /// src/scenes/townTalk.js: a press on a street walker within reach opens a talk with the census resident the
    /// body stands for (`target.person.living`). As actionSystem.js activate casts one ray and the nearest hit takes
    /// it, a wall before the walker stops the press there and a door before them leaves it to the door; a walker
    /// before the door takes it. The press is taken; a walker out of reach or behind leaves it.
    /// CLIENT-DECIDES: the street is the client's own.
    pub fn take_press(
        &self,
        mut intents: Vec<dfo_intent::Intent>,
        eye: [f32; 3],
        dir: [f32; 3],
        world: &PressWorld<'_>,
    ) -> (Vec<dfo_intent::Intent>, Option<crate::hosts::interior::people::Met>) {
        use crate::hosts::interior::people::{self, Person};
        let Some(at) = intents.iter().position(|i| *i == dfo_intent::Intent::Activate) else { return (intents, None) };
        let bodies: Vec<Person> =
            self.street.iter().map(|(f, _, _)| Person { at: [f[0], f[1] + 0.9, f[2]], faction_id: 0 }).collect();
        let Some((i, t)) = crate::hosts::windows::aim::nearest(
            eye.map(f64::from),
            dir.map(f64::from),
            &bodies,
            people::PERSON_REACH,
            |p, e, d| people::hit(p, e, d),
        ) else {
            return (intents, None);
        };
        if world.door.is_some_and(|d| d < t) {
            return (intents, None);
        }
        if world.walls.is_some_and(|w| w.raycast(eye.map(f64::from), dir.map(f64::from), t, true) < t) {
            return (intents, None);
        }
        let (_, ti, row) = self.street[i];
        let Some(s) = self.towns.get(ti) else { return (intents, None) };
        let Some(res) = s.town.pool.get(row).and_then(|r| r.res.clone()) else { return (intents, None) };
        intents.remove(at);
        let town = &s.town.town;
        // shortcut: a street has no building of its own; the walker's work (else home) building's quality stands in,
        // 0 with neither. Upgrade when townTalk.js names a street quality.
        let quality = [res.work, res.home]
            .into_iter()
            .flatten()
            .find_map(|k| s.quality.iter().find(|q| q.0 == k).map(|q| q.1))
            .unwrap_or(0.0);
        let climate = match (town.px, town.py) {
            (Some(x), Some(y)) => match world.climate {
                Some(f) => Some(f(x as i32, y as i32)),
                None => world_climate().map(|c| c.at(x as i32, y as i32)),
            },
            _ => None,
        };
        let met = people::Met {
            route: dfo_society::guild_service_flow::NpcRoute::Talk { spymaster: false },
            greeting: Vec::new(),
            npc_faction: res.faction as i64,
            building_type: -1,
            quality,
            region: town.region.unwrap_or(-1.0),
            climate: climate.map_or(232.0, f64::from),
            resident: Some(resident_json(&res)),
            topics: Vec::new(),
            building_key: None,
        };
        (intents, Some(met))
    }
}
// pkg-winrows-streetpress end

#[cfg(test)]
mod tests {
    use super::*;

    /// An open square of street.
    struct Open(usize);
    impl NavGrid for Open {
        fn width(&self) -> usize {
            self.0
        }
        fn height(&self) -> usize {
            self.0
        }
        fn weight_at(&self, _: i64, _: i64) -> f64 {
            1.0
        }
    }

    fn built(key: i64) -> TownBuilt {
        TownBuilt {
            key,
            grid: Box::new(Open(32)),
            town: LwTown {
                map_id: 7.0,
                name: Some("Ashby".into()),
                px: Some(200.0),
                py: Some(210.0),
                blocks: 1.0,
                ..LwTown::default()
            },
            buildings: Vec::new(),
            doors: Vec::new(),
            town_name: Some("Ashby".into()),
            region_name: Some("Daggerfall".into()),
            origin: [100.0, 50.0],
        }
    }

    #[test]
    fn a_built_pixel_stands_a_town_and_a_dropped_one_takes_it() {
        let mut w = LivingWorld::new();
        w.town_built(built(5));
        w.town_built(built(5));
        assert_eq!(w.len(), 1, "a pixel built again stands one town");
        w.town_built(built(6));
        assert_eq!(w.len(), 2);
        w.pixel_dropped(5);
        assert_eq!(w.len(), 1);
    }

    #[test]
    fn a_frame_lays_the_street_in_scene_metres() {
        let mut w = LivingWorld::new();
        w.town_built(built(5));
        let mut seen = Vec::new();
        for i in 0..20 {
            seen = w.frame(0.1, 600 + i, [116.0, 0.0, 66.0], 0.0, Some("Hero"));
        }
        for m in &seen {
            assert!(m.id >= LIVING_ID_BASE);
            assert!(matches!(m.kind, MobileKind::Person { .. }));
        }
        assert!(w.clock.get() >= 619.0, "the clock carried the minutes");
    }

    #[test]
    fn the_census_reads_the_bay_and_the_provinces() {
        let c = AppCensus;
        assert!(matches!(c.area_race(0.0).as_deref(), Some("Breton" | "Redguard")));
        assert!(!c.full_name(12345, 0, 0).is_empty());
    }

    // pkg-winrows-residents
    #[test]
    fn a_press_on_a_street_walker_meets_their_resident() {
        // the Bay's pixel and one past it (Morrowind's side)
        for px in [200.0, 2100.0] {
            let mut w = LivingWorld::new();
            let mut b = built(5);
            b.town.px = Some(px);
            w.town_built(b);
            // a body stood for a census resident, as the street's dress lays it
            let town = w.towns[0].town.town.clone();
            let r = dfo_society::lw_census::mint_resident(&AppCensus, &town, 't', 3.0, "smith", Default::default());
            let id = r.id.clone();
            let pool = &mut w.towns[0].town.pool;
            pool.push(dfo_society::lw_living_town::Row { res: Some(Rc::new(r)), ..Default::default() });
            w.street.push(([120.0, 0.0, 66.0], 0, pool.len() - 1));
            let eye = [118.0, 0.9, 66.0];
            let (left, met) =
                w.take_press(vec![dfo_intent::Intent::Activate], eye, [1.0, 0.0, 0.0], &PressWorld::default());
            assert!(left.is_empty(), "the press is taken");
            let met = met.expect("a met");
            let res = met.resident.expect("a resident");
            assert_eq!(res["id"].as_str(), Some(id.as_str()));
            let (_, none) =
                w.take_press(vec![dfo_intent::Intent::Activate], eye, [-1.0, 0.0, 0.0], &PressWorld::default());
            assert!(none.is_none(), "a press away from them meets no one");
        }
    }

    // pkg-winrows-streetpress
    fn stood_walker(px: f64) -> LivingWorld {
        let mut w = LivingWorld::new();
        let mut b = built(5);
        b.town.px = Some(px);
        b.town.region = Some(if px > 1000.0 { 61.0 } else { 17.0 });
        b.buildings = vec![LwBuilding { key: 9.0, kind: 3.0, quality: Some(14.0), faction_id: None }];
        w.town_built(b);
        let town = w.towns[0].town.town.clone();
        let mut r = dfo_society::lw_census::mint_resident(&AppCensus, &town, 't', 3.0, "smith", Default::default());
        r.work = Some(9.0);
        let pool = &mut w.towns[0].town.pool;
        pool.push(dfo_society::lw_living_town::Row { res: Some(Rc::new(r)), ..Default::default() });
        w.street.push(([120.0, 0.0, 66.0], 0, pool.len() - 1));
        w
    }

    #[test]
    fn a_wall_or_a_nearer_door_takes_the_press_from_the_walker() {
        let (eye, dir) = ([118.0f32, 0.9, 66.0], [1.0f32, 0.0, 0.0]);
        let press = || vec![dfo_intent::Intent::Activate];
        let w = stood_walker(200.0);
        // a door behind the walker leaves them the press; a door before them takes it
        let behind = PressWorld { door: Some(3.0), ..Default::default() };
        assert!(w.take_press(press(), eye, dir, &behind).1.is_some());
        let before = PressWorld { door: Some(0.5), ..Default::default() };
        let (left, met) = w.take_press(press(), eye, dir, &before);
        assert!(met.is_none() && left.len() == 1, "the door's press is left for it");
        // a wall between eye and walker stops the press
        let mut c = dfo_motor::collider::Collider::new();
        let q = [119.0, -5.0, 60.0, 119.0, 5.0, 60.0, 119.0, 5.0, 72.0, 119.0, -5.0, 72.0];
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        c.add_mesh("wall", &q, &[0, 1, 2, 0, 2, 3], &id, None);
        let walled = PressWorld { walls: Some(&c), ..Default::default() };
        assert!(w.take_press(press(), eye, dir, &walled).1.is_none(), "no press through a wall");
    }

    #[test]
    fn a_walker_s_met_reads_the_town_stood_in() {
        let (eye, dir) = ([118.0f32, 0.9, 66.0], [1.0f32, 0.0, 0.0]);
        let clim = |x: i32, _y: i32| if x > 1000 { 230 } else { 227 };
        // the Bay's pixel and one past it
        for (px, region, climate) in [(200.0, 17.0, 227.0), (2100.0, 61.0, 230.0)] {
            let w = stood_walker(px);
            let world = PressWorld { climate: Some(&clim), ..Default::default() };
            let met = w.take_press(vec![dfo_intent::Intent::Activate], eye, dir, &world).1.expect("a met");
            assert_eq!((met.region, met.climate, met.quality), (region, climate, 14.0));
        }
    }
}
