//! The naval host's sea (src/scenes/naval/navalHost.js `sea`, `launch`, `retire`, `fadeStep` and the frame's helm):
//! the ships it stands about the captain, each sailed by dfo-sea's helm for her course, faded in as she comes and out
//! once let go, and handed to the world's boats to draw.
//!
//! The treasure fleet (world/treasure_fleet.rs) stands and steers its sailing through [`TreasureWorld`] here.
//! CLIENT-DECIDES as in the JS: the sea's ships are sailed by the client that stands them (dfo-sea helm's docs).

use dfo_sea::captain::{class_by_id, ShipClass};
use dfo_sea::helm::{self, SeaShip as Hull};
use dfo_sysb::js::jsmath::hypot2 as hypot;

use crate::world::boats::SeaBoat;
use crate::world::treasure_fleet::{Launch, SeaShip, TreasureWorld};

/// navalHost.js SHIP_FADE_S: a ship comes in and dissolves over this many seconds.
pub const SHIP_FADE_S: f64 = 4.0;
/// navalHost.js `wind`'s fallback with Come Sail Away's wind not read.
pub const SEA_WIND: [f64; 3] = [0.6, 0.0, 0.8];
/// A course this near is reached: she holds her heading.
const COURSE_REACHED_M: f64 = 1.0;

/// A ship of the sea: her number, seed and class, her hull under the helm, the course she steers for, her fade.
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: u64,
    pub seed: u32,
    pub class: &'static ShipClass,
    pub hull: Hull,
    pub course: Option<[f64; 2]>,
    pub retiring: bool,
    pub fade: f64,
    pub ether: Option<String>,
}

/// What the sea reads from the frame: my feet, the sea's level, and whether a hull floats at a point.
pub struct SeaAt<'a> {
    pub feet: [f64; 3],
    pub sea_y: f64,
    pub water: &'a dyn Fn(f64, f64, i64) -> bool,
    /// I stand the sea's traffic (online with the open sea, or offline).
    pub launches: bool,
}

/// The sea's ships.
#[derive(Default)]
pub struct Sea {
    pub entries: Vec<Entry>,
    next: u64,
}

impl Sea {
    /// `launch`: a ship of `spec`'s class stood at her place, fading in. None for a class the sea has no hull for.
    pub fn launch(&mut self, spec: &Launch) -> Option<u64> {
        let class = class_by_id(&spec.class_id)?;
        self.next += 1;
        let hull = Hull {
            hull: class.hull,
            cls_speed: class.speed,
            cls_turn: class.turn,
            pos: spec.pos,
            yaw: spec.yaw,
            speed: 0.0,
            turn_now: 0.0,
            sails: 1.0,
            heel: 0.0,
            yaw_rate: 0.0,
            heel_vel: 0.0,
            sweeps: 0.0,
            aground: 0.0,
            turn_way: None,
            avoid_heading: None,
            avoid_dir: 0.0,
            avoid_at: f64::NEG_INFINITY,
            way_share: 1.0,
        };
        let e = Entry {
            id: self.next,
            seed: spec.seed,
            class,
            hull,
            course: None,
            retiring: false,
            fade: 0.0,
            ether: Some(spec.ether.clone()),
        };
        self.entries.push(e);
        Some(self.next)
    }

    /// One frame: each ship steered for her course (holding her heading without one) and moved where the water lets
    /// her, faded, and dropped once faded out.
    pub fn step(&mut self, dt: f64, water: &dyn Fn(f64, f64, i64) -> bool) {
        for e in &mut self.entries {
            let p = e.hull.pos;
            let want = match e.course {
                Some(c) if hypot(c[0] - p[0], c[1] - p[2]) > COURSE_REACHED_M => (c[0] - p[0]).atan2(c[1] - p[2]),
                _ => e.hull.yaw,
            };
            helm::helm(&mut e.hull, want, dt, Some(SEA_WIND), 1.0, 0.0);
            let hull = e.hull.hull;
            helm::move_ship(&mut e.hull, dt, Some(&|x, z| water(x, z, hull)));
            let k = dt / SHIP_FADE_S;
            e.fade = if e.retiring { (e.fade - k).max(0.0) } else { (e.fade + k).min(1.0) };
        }
        self.entries.retain(|e| !(e.retiring && e.fade <= 0.0));
    }

    /// The ships as the world's boats draw them, in the sea's order.
    pub fn boats(&self) -> Vec<SeaBoat> {
        (self.entries.iter())
            .map(|e| SeaBoat { hull: e.hull.hull, variant: 0, at: e.hull.pos, yaw: e.hull.yaw })
            .collect()
    }

    /// Every ship let go at once (the sea left: a place change or the host stood down).
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// The treasure fleet's doors on this sea (treasureFleet.js `deps`).
pub struct FleetDoors<'a, 'b> {
    pub sea: &'a mut Sea,
    pub at: &'a SeaAt<'b>,
    /// The flagship's ends the fleet said this frame (sailing, act), for the sea's ventures' book.
    pub ended: Vec<(f64, String)>,
    pub said: Vec<String>,
}

impl TreasureWorld for FleetDoors<'_, '_> {
    fn sea(&self) -> Vec<SeaShip> {
        (self.sea.entries.iter())
            .map(|e| SeaShip {
                id: e.id,
                seed: e.seed,
                state: "afloat".into(),
                pos: e.hull.pos,
                owner: false,
                ether: e.ether.clone(),
                name: e.class.id.into(),
            })
            .collect()
    }
    fn launch(&mut self, spec: &Launch) -> Option<u64> {
        self.sea.launch(spec)
    }
    fn retire(&mut self, id: u64) {
        self.sea.entries.iter_mut().filter(|e| e.id == id).for_each(|e| e.retiring = true);
    }
    fn busy(&self, _id: u64) -> bool {
        // shortcut: the sea fight (engage, board, flee, sinking) is not stood in the client, so no ship is busy; read
        // her mode once navalAI's captains run here.
        false
    }
    fn set_course(&mut self, id: u64, course: Option<[f64; 2]>) {
        self.sea.entries.iter_mut().filter(|e| e.id == id).for_each(|e| e.course = course);
    }
    fn feet(&self) -> [f64; 3] {
        self.at.feet
    }
    fn is_water(&self, x: f64, z: f64, hull: i64) -> bool {
        (self.at.water)(x, z, hull)
    }
    fn sea_y(&self) -> f64 {
        self.at.sea_y
    }
    fn launches(&self) -> bool {
        self.at.launches
    }
    fn fleet_ended(&mut self, n: f64, act: &str) -> f64 {
        self.ended.push((n, act.to_owned()));
        // the purse is the server's: the ventures' book says it and asks for it (SeaHosts::fleet_ended)
        dfo_rulesc::systems::sea::events::fleet_of(n).purse
    }
    fn tidemail(&mut self, _seed: u32, _chance: f64) -> Option<(String, String)> {
        // LAW (treasure_fleet.rs): the Tidemail roll is the server's door, not rolled here.
        None
    }
    fn say(&mut self, text: String, _s: f64) {
        self.said.push(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(seed: u32, pos: [f64; 3]) -> Launch {
        Launch { seed, class_id: "merchantGalleon".into(), pos, yaw: 0.0, ether: "deep".into() }
    }

    #[test]
    fn a_ship_steers_for_her_course_and_fades_in() {
        let mut sea = Sea::default();
        let id = sea.launch(&spec(7, [0.0; 3])).expect("a class with a hull");
        sea.entries[0].course = Some([500.0, 0.0]);
        let water = |_: f64, _: f64, _: i64| true;
        for _ in 0..600 {
            sea.step(1.0 / 30.0, &water);
        }
        let e = &sea.entries[0];
        assert_eq!(e.id, id);
        assert!(e.hull.pos[0] > 1.0, "she turned east and made way: {:?}", e.hull.pos);
        assert_eq!(e.fade, 1.0);
        assert_eq!(sea.boats()[0].hull, e.class.hull);
    }

    #[test]
    fn a_ship_let_go_fades_out_and_is_dropped() {
        let mut sea = Sea::default();
        sea.launch(&spec(1, [0.0; 3]));
        sea.entries[0].fade = 1.0;
        sea.entries[0].retiring = true;
        let water = |_: f64, _: f64, _: i64| true;
        for _ in 0..(SHIP_FADE_S as usize * 10 + 1) {
            sea.step(0.1, &water);
        }
        assert!(sea.entries.is_empty());
    }

    #[test]
    fn land_stops_her() {
        let mut sea = Sea::default();
        sea.launch(&spec(1, [0.0; 3]));
        sea.entries[0].course = Some([0.0, 500.0]);
        let water = |_: f64, z: f64, _: i64| z < 20.0;
        for _ in 0..1200 {
            sea.step(1.0 / 30.0, &water);
        }
        assert!(sea.entries[0].hull.pos[2] < 20.0);
    }
}
