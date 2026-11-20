//! Port of src/scenes/naval/treasureFleet.js: the treasure fleet at sea. The sailing's ships (dfo-rulesc
//! `systems::sea::events` fleet_of: where the shared clock puts each) are stood in the naval host's sea, steered along
//! their route, let go out of reach, and the flagship's spoils paid.
//!
//! - Within FLEET_STAND_M of the captain her ships are stood: on water deep enough for each hull, never one already in
//!   the sea (known by her seed), never one spent this sailing, and only by the captain the sea's traffic is stood by.
//!   Each steers her station on the route while she cruises; past FLEET_DROP_M she sails on and fades unless she fights.
//! - The flagship sunk or taken by my hand: her purse and the hub's word are the world's (`fleet_ended`), and with her
//!   purse a piece of the Eltheric Tidemail rolled off her seed's own stream, on the sailing's band's share.
//!
//! LAW (flagged, not decided here): the purse is the world's (`fleet_ended`), and the Tidemail piece's roll is the
//! host's `tidemail` door (dfo-loot `roll_eltheric_piece`); the JS rolls it on the client off the seed's stream.

use std::collections::{HashMap, HashSet};

use dfo_rulesc::systems::sea::events::fleet_of;
use dfo_rulesc::systems::sea::spoils::eltheric_chance;
use dfo_sea::captain::class_by_id;
use dfo_sysb::js::jsmath::hypot2 as hypot;

/// A fleet's ship within this of the captain is stood (m).
pub const FLEET_STAND_M: f64 = 1200.0;
/// Past this she is let go (m).
pub const FLEET_DROP_M: f64 = 1700.0;
/// aetheric.js TIDEMAIL_SALT: the Tidemail roll's stream is her seed's, salted.
pub const TIDEMAIL_SALT: u32 = 0x71de;

/// A ship of the naval host's sea (`sea`'s entries): her entry id, seed, damage state (navalDamage.js SHIP_STATES
/// word), place, whether she is a peer's copy (`owner`), the band she was stood on and her name.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaShip {
    pub id: u64,
    pub seed: u32,
    pub state: String,
    pub pos: [f64; 3],
    pub owner: bool,
    pub ether: Option<String>,
    pub name: String,
}

/// A sailing's ship as the world host's feed places her in the scene: her seed, class, flag, place, yaw and the point
/// of the route she steers for.
#[derive(Clone, Debug, PartialEq)]
pub struct ListShip {
    pub seed: u32,
    pub class_id: String,
    pub flag: bool,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub ahead: [f64; 3],
}

/// The sailing under way about the captain.
#[derive(Clone, Debug, PartialEq)]
pub struct FleetList {
    pub n: f64,
    pub band: String,
    pub ships: Vec<ListShip>,
}

/// A ship to stand (navalHost.js launch's spec).
#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub seed: u32,
    pub class_id: String,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub ether: String,
}

/// Her tag: the sailing, her seed and whether she is its flagship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleetTag {
    pub n: f64,
    pub seed: u32,
    pub flag: bool,
}

/// The naval host's doors (the JS `deps`).
pub trait TreasureWorld {
    fn sea(&self) -> Vec<SeaShip>;
    fn launch(&mut self, spec: &Launch) -> Option<u64>;
    /// Let her go (she sails on and fades).
    fn retire(&mut self, id: u64);
    /// She fights, flees, boards or goes down.
    fn busy(&self, id: u64) -> bool;
    fn set_course(&mut self, id: u64, course: Option<[f64; 2]>);
    fn feet(&self) -> [f64; 3];
    fn is_water(&self, x: f64, z: f64, hull: i64) -> bool;
    fn sea_y(&self) -> f64;
    /// I stand the sea's traffic about me.
    fn launches(&self) -> bool;
    /// The world's: her purse paid once a sailing, the hub told; answers the purse.
    fn fleet_ended(&mut self, n: f64, act: &str) -> f64;
    /// A Tidemail piece off `mulberry32(seed)` at `chance`, given into the boat I sail: its name and its set's, or
    /// `None`.
    fn tidemail(&mut self, seed: u32, chance: f64) -> Option<(String, String)>;
    fn say(&mut self, text: String, s: f64);
}

fn dist2d(a: [f64; 3], b: [f64; 3]) -> f64 {
    hypot(a[0] - b[0], a[2] - b[2])
}

/// `createTreasureFleet`'s answer.
#[derive(Default)]
pub struct TreasureFleet {
    spent: HashSet<u32>,
    sailing: Option<f64>,
    tags: HashMap<u64, FleetTag>,
    retiring: HashSet<u64>,
}

impl TreasureFleet {
    pub fn new() -> TreasureFleet {
        TreasureFleet::default()
    }

    /// The tag an entry carries (a peer's copy too: she is the sailing's by her seed).
    pub fn tag(&self, id: u64) -> Option<FleetTag> {
        self.tags.get(&id).copied()
    }

    /// The fleet's step: `list` the sailing under way about the captain, or `None` in port; `sunk` its flagship is
    /// down.
    pub fn step(&mut self, w: &mut dyn TreasureWorld, list: Option<&FleetList>, sunk: bool) {
        let n = list.map(|l| l.n);
        if n != self.sailing {
            self.sailing = n;
            self.spent.clear();
        }
        let me = w.feet();
        let sea = w.sea();
        self.tags.retain(|id, _| sea.iter().any(|e| e.id == *id));
        for e in &sea {
            if let (std::collections::hash_map::Entry::Vacant(slot), Some(l)) = (self.tags.entry(e.id), list) {
                if let Some(s) = l.ships.iter().find(|x| x.seed == e.seed) {
                    slot.insert(FleetTag { n: l.n, seed: s.seed, flag: s.flag });
                }
            }
            if let Some(t) = self.tags.get(&e.id) {
                if e.state != "afloat" {
                    self.spent.insert(t.seed);
                }
            }
        }
        // mine let go past FLEET_DROP_M - she sails on and fades - unless she fights
        for e in sea.iter().filter(|e| !e.owner && self.tags.contains_key(&e.id)) {
            if dist2d(e.pos, me) <= FLEET_DROP_M {
                self.retiring.remove(&e.id);
                continue;
            }
            if !w.busy(e.id) && !self.retiring.contains(&e.id) {
                self.retiring.insert(e.id);
                w.retire(e.id);
            }
        }
        if let Some(l) = list.filter(|_| !sunk && w.launches()) {
            for s in &l.ships {
                if self.spent.contains(&s.seed) || dist2d(s.pos, me) > FLEET_STAND_M {
                    continue;
                }
                if w.sea().iter().any(|x| x.seed == s.seed && x.state != "sunk") {
                    continue;
                }
                let hull = class_by_id(&s.class_id).map_or(0, |c| c.hull);
                if !w.is_water(s.pos[0], s.pos[2], hull) {
                    continue;
                }
                let spec = Launch {
                    seed: s.seed,
                    class_id: s.class_id.clone(),
                    pos: [s.pos[0], w.sea_y(), s.pos[2]],
                    yaw: s.yaw,
                    ether: l.band.clone(),
                };
                if let Some(id) = w.launch(&spec) {
                    self.tags.insert(id, FleetTag { n: l.n, seed: s.seed, flag: s.flag });
                }
            }
        }
        // each of mine steers her station on the route while she cruises
        for e in w.sea().into_iter().filter(|e| !e.owner) {
            let Some(t) = self.tags.get(&e.id) else { continue };
            let s = list.and_then(|l| l.ships.iter().find(|x| x.seed == t.seed));
            w.set_course(e.id, s.map(|s| [s.ahead[0], s.ahead[2]]));
        }
    }

    /// The flagship's spoils: sunk or taken by my hand, her purse and the hub's word the world's, and with her purse a
    /// piece of the Tidemail, said. Answers the piece's name.
    pub fn ended(&mut self, w: &mut dyn TreasureWorld, e: &SeaShip, act: &str) -> Option<String> {
        let tag = self.tags.get(&e.id).copied().filter(|t| t.flag)?;
        if act != "sink" && act != "board" {
            return None;
        }
        self.spent.insert(tag.seed);
        if w.fleet_ended(tag.n, act).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None; // no purse, no piece
        }
        let band = fleet_of(tag.n).band.to_string();
        let (piece, set) = w.tidemail(tag.seed ^ TIDEMAIL_SALT, eltheric_chance("fleet", &band))?;
        w.say(format!("From the treasure fleet's flagship {}: {piece}, a piece of {set}!", e.name), 6.0);
        Some(piece)
    }

    /// The seeds spent this sailing.
    pub fn spent(&self) -> HashSet<u32> {
        self.spent.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[derive(Default)]
    struct W {
        sea: Vec<SeaShip>,
        courses: HashMap<u64, Option<[f64; 2]>>,
        next: u64,
        feet: [f64; 3],
        calls: Vec<Value>,
        purse: f64,
        said: Vec<String>,
    }

    impl TreasureWorld for W {
        fn sea(&self) -> Vec<SeaShip> {
            self.sea.clone()
        }
        fn launch(&mut self, s: &Launch) -> Option<u64> {
            self.calls.push(json!(["launch", s.seed, s.class_id, s.pos, s.yaw, s.ether]));
            self.next += 1;
            self.sea.push(SeaShip {
                id: self.next,
                seed: s.seed,
                state: "afloat".into(),
                pos: s.pos,
                owner: false,
                ether: Some(s.ether.clone()),
                name: format!("S{}", s.seed),
            });
            Some(self.next)
        }
        fn retire(&mut self, id: u64) {
            self.calls.push(json!(["retire", id]));
        }
        fn busy(&self, id: u64) -> bool {
            self.sea.iter().any(|e| e.id == id && e.seed == 33)
        }
        fn set_course(&mut self, id: u64, course: Option<[f64; 2]>) {
            self.courses.insert(id, course);
        }
        fn feet(&self) -> [f64; 3] {
            self.feet
        }
        fn is_water(&self, x: f64, _z: f64, hull: i64) -> bool {
            !(x > 900.0 && hull >= 4)
        }
        fn sea_y(&self) -> f64 {
            -1.0
        }
        fn launches(&self) -> bool {
            true
        }
        fn fleet_ended(&mut self, _n: f64, _act: &str) -> f64 {
            self.purse
        }
        fn tidemail(&mut self, seed: u32, chance: f64) -> Option<(String, String)> {
            Some((format!("piece {seed} {chance}"), "the Eltheric Tidemail".into()))
        }
        fn say(&mut self, text: String, _s: f64) {
            self.said.push(text);
        }
    }

    fn list(n: f64) -> FleetList {
        let ship = |seed, class_id: &str, flag, pos: [f64; 3], yaw, ahead| ListShip {
            seed,
            class_id: class_id.into(),
            flag,
            pos,
            yaw,
            ahead,
        };
        FleetList {
            n,
            band: "deep".into(),
            ships: vec![
                ship(11, "pirateSloop", false, [500.0, 0.0, 0.0], 0.5, [520.0, 0.0, 10.0]),
                ship(22, "pirateBrig", false, [1500.0, 0.0, 0.0], 1.0, [1500.0, 0.0, 30.0]),
                ship(33, "pirateFlagship", true, [950.0, 0.0, 0.0], 2.0, [960.0, 0.0, 0.0]),
                ship(44, "pirateFlagship", true, [0.0, 0.0, 800.0], 3.0, [0.0, 0.0, 820.0]),
            ],
        }
    }

    /// Numbers as f64, so the JS's integers and Rust's floats of one value compare equal.
    fn nums(v: Value) -> Value {
        match v {
            Value::Number(n) => serde_json::json!(n.as_f64()),
            Value::Array(a) => Value::Array(a.into_iter().map(nums).collect()),
            Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, nums(v))).collect()),
            v => v,
        }
    }

    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-hosts/treasurefleet.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: Value = serde_json::from_str(&text).unwrap();
        let mut w = W::default();
        w.sea.push(SeaShip {
            id: 99,
            seed: 22,
            state: "afloat".into(),
            pos: [1500.0, 0.0, 0.0],
            owner: true,
            ether: None,
            name: String::new(),
        });
        let mut f = TreasureFleet::new();
        let (l1, l2) = (list(1.0), list(2.0));
        let frames: [(Option<&FleetList>, bool); 6] = [
            (Some(&l1), false),
            (Some(&l1), false),
            (Some(&l1), false),
            (Some(&l1), false),
            (Some(&l2), true),
            (None, false),
        ];
        for (i, ((l, sunk), want)) in frames.into_iter().zip(fx["frames"].as_array().unwrap()).enumerate() {
            match i {
                2 => w.feet = [0.0, 0.0, 2000.0],
                3 => {
                    w.sea[1].state = "sinking".into();
                    w.feet = [0.0; 3];
                }
                _ => {}
            }
            w.calls.clear();
            f.step(&mut w, l, sunk);
            assert_eq!(nums(json!(w.calls)), nums(want["calls"].clone()), "frame {i} calls");
            let mut spent: Vec<u32> = f.spent().into_iter().collect();
            spent.sort();
            assert_eq!(nums(json!(spent)), nums(want["spent"].clone()), "frame {i} spent");
            for e in want["sea"].as_array().unwrap() {
                let id = e[0].as_u64().unwrap();
                let course = w.courses.get(&id).copied().flatten();
                assert_eq!(nums(json!(course)), nums(e[2].clone()), "frame {i} ship {id} course");
                let tag = f.tag(id).map(|t| json!({ "n": t.n, "seed": t.seed, "flag": t.flag }));
                assert_eq!(nums(tag.map_or(Value::Null, |t| t)), nums(e[3].clone()), "frame {i} ship {id} tag");
            }
        }
        // the flagship's spoils: none without a purse, then a piece said
        let flag = w.sea.iter().find(|e| e.seed == 44).unwrap().clone();
        assert_eq!(f.ended(&mut w, &flag, "sink"), None, "no purse, no piece");
        w.purse = 100.0;
        assert_eq!(f.ended(&mut w, &flag, "flee"), None);
        assert_eq!(f.ended(&mut w, &flag, "board"), Some(format!("piece {} 1", 44 ^ TIDEMAIL_SALT)));
        assert!(w.said[0].starts_with("From the treasure fleet's flagship S44: piece"));
    }
}
