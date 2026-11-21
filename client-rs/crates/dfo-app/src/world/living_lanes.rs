//! Port of src/scenes/livingWorld/livingLanes.js: the living world's lanes as the world host keeps them - how many
//! packets ply a lane, a port town's lanes by sea, and a port's berths (its packets and its sailors). Every book is
//! dropped when the world's lanes or its places move (a province's ports registered past the Bay, the places'
//! generation), so a port's lanes never miss the ones a province added.
//!
//! The law (a lane's packets, a port's packets) is dfo-sysb's `naval::sea_lanes` and dfo-society's `lw_port_crews`.

use std::collections::HashMap;

use dfo_rulesc::systems::travel::ports::mask_map_id;
use dfo_society::lw_port_crews::{port_packets, Berth, Lane as CrewLane};
use dfo_sysb::naval::sea_lanes::packets_count;
use dfo_terrain::ether::in_ether;
use dfo_terrain::{in_bay, in_world_grid, WORLD_PIXEL_SPAN};

/// src/world/worldWide/worldPorts.js PORT_ID_WORLD: a port past the Bay is numbered from here by its pixel's key.
pub const PORT_ID_WORLD: f64 = (1 << 20) as f64;

/// A place as the lanes read it: its map id and its pixel.
pub trait LanePlace {
    fn map_id(&self) -> f64;
    fn px(&self) -> i32;
    fn py(&self) -> i32;
}

/// `portIdOf`: a port's one number, the Bay's masked map id, the world's pixel key past it.
pub fn port_id_of(p: &dyn LanePlace) -> f64 {
    if in_bay(p.px(), p.py()) {
        f64::from(mask_map_id(p.map_id()))
    } else {
        // worldPixelKey in doubles, as the JS adds it (a pixel off the grid keys as the JS's sum does)
        let span = f64::from(WORLD_PIXEL_SPAN);
        PORT_ID_WORLD + (f64::from(p.py()) + span) * (2.0 * span) + (f64::from(p.px()) + span)
    }
}

/// livingIndex.js LIVING_SIDES: the side of the Bay's edge a place is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    None,
    Bay,
    Beyond,
}

/// livingIndex.js `livingSide`.
pub fn living_side(p: &dyn LanePlace) -> Side {
    let (x, y) = (p.px(), p.py());
    if in_bay(x, y) {
        Side::Bay
    } else if in_world_grid(x, y) && !in_ether(x, y) {
        Side::Beyond
    } else {
        Side::None
    }
}

/// A lane of the world (scenes/naval/worldLanes.js `all`): its key, its ends' port ids, and whether it crosses the
/// Bay's edge.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldLane {
    pub key: String,
    pub a: f64,
    pub b: f64,
    pub cross: bool,
}

/// One of a port town's lanes (`from`): the far port's town, the lane's length and key, and whether its passage may
/// take more than one of a traveller's cycles (past the Bay or across its edge).
#[derive(Clone, Debug, PartialEq)]
pub struct LaneFrom<T> {
    pub to: T,
    pub len: f64,
    pub key: String,
    pub far: bool,
}

/// The world's doors (the JS `o`).
pub trait LanesWorld {
    type Town: LanePlace + Clone;
    type Sailor: Clone;
    /// Every lane of the world, and the list's identity (a new number whenever the world's ports move).
    fn lanes(&self) -> (u64, Vec<WorldLane>);
    /// A lane's way's length (m), or None where its water joins its ports not.
    fn way_len(&self, lane: &WorldLane) -> Option<f64>;
    fn town_of_port(&self, id: f64) -> Option<Self::Town>;
    fn sailors_of(&self, port_id: f64) -> Vec<Self::Sailor>;
    /// The world's places' generation.
    fn generation(&self) -> u64;
}

/// `createLivingLanes`: the books.
pub struct LivingLanes<T, S> {
    net: Option<u64>,
    lanes: Vec<WorldLane>,
    gen: Option<u64>,
    counts: HashMap<String, f64>,
    from: HashMap<u64, Vec<LaneFrom<T>>>,
    berths: HashMap<u64, (Vec<Berth>, Vec<S>)>,
}

impl<T, S> Default for LivingLanes<T, S> {
    fn default() -> Self {
        LivingLanes {
            net: None,
            lanes: Vec::new(),
            gen: None,
            counts: HashMap::new(),
            from: HashMap::new(),
            berths: HashMap::new(),
        }
    }
}

impl<T: LanePlace + Clone, S: Clone> LivingLanes<T, S> {
    /// The world's lanes now: every book dropped when they or the places moved.
    fn fresh<W: LanesWorld<Town = T, Sailor = S>>(&mut self, w: &W) {
        let (id, lanes) = w.lanes();
        let g = w.generation();
        if self.net != Some(id) || self.gen != Some(g) {
            self.net = Some(id);
            self.gen = Some(g);
            self.lanes = lanes;
            self.counts.clear();
            self.from.clear();
            self.berths.clear();
        }
    }

    fn count_of<W: LanesWorld<Town = T, Sailor = S>>(&mut self, w: &W, lane: &WorldLane) -> f64 {
        if let Some(n) = self.counts.get(&lane.key) {
            return *n;
        }
        let n = w.way_len(lane).map_or(0.0, |len| packets_count(lane.a, lane.b, len));
        self.counts.insert(lane.key.clone(), n);
        n
    }

    /// `count(lane)`: how many packets ply it (none where it has no way).
    pub fn count<W: LanesWorld<Town = T, Sailor = S>>(&mut self, w: &W, lane: &WorldLane) -> f64 {
        self.fresh(w);
        self.count_of(w, lane)
    }

    /// `from(town)`: a port town's lanes, each far town on the town's own side of the Bay's edge, or across it on a
    /// lane that crosses it.
    pub fn from<W: LanesWorld<Town = T, Sailor = S>>(&mut self, w: &W, town: &T) -> &[LaneFrom<T>] {
        self.fresh(w);
        let k = dfo_sysb::js::to_uint32(town.map_id()) as u64;
        if !self.from.contains_key(&k) {
            let id = port_id_of(town);
            let side = living_side(town);
            let got = self
                .lanes
                .iter()
                .filter(|l| l.a == id || l.b == id)
                .filter_map(|l| {
                    let len = w.way_len(l)?;
                    let to = w.town_of_port(if l.a == id { l.b } else { l.a })?;
                    (living_side(&to) == side || l.cross).then(|| LaneFrom {
                        to,
                        len,
                        key: l.key.clone(),
                        far: l.cross || side == Side::Beyond,
                    })
                })
                .collect();
            self.from.insert(k, got);
        }
        &self.from[&k]
    }

    /// `berths(portId)`: the packets calling at a port and its sailors.
    pub fn berths<W: LanesWorld<Town = T, Sailor = S>>(&mut self, w: &W, port_id: f64) -> &(Vec<Berth>, Vec<S>) {
        self.fresh(w);
        let k = port_id.to_bits();
        if !self.berths.contains_key(&k) {
            let lanes: Vec<CrewLane> =
                self.lanes.iter().map(|l| CrewLane { key: l.key.clone(), a: l.a, b: l.b }).collect();
            let mut counts = HashMap::new();
            for l in self.lanes.clone() {
                let n = self.count_of(w, &l);
                counts.insert(l.key, n);
            }
            let packets = port_packets(&lanes, port_id, &|l| counts[&l.key]);
            self.berths.insert(k, (packets, w.sailors_of(port_id)));
        }
        &self.berths[&k]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Town(f64, i32, i32);
    impl LanePlace for Town {
        fn map_id(&self) -> f64 {
            self.0
        }
        fn px(&self) -> i32 {
            self.1
        }
        fn py(&self) -> i32 {
            self.2
        }
    }

    fn towns() -> [Town; 3] {
        [Town(f64::from(0x1234_5678), 100, 100), Town(5.0, 2000, -300), Town(77.0, 300, 200)]
    }

    #[test]
    fn port_ids_and_sides_match_js() {
        // node: [{mapId:0x12345678,px:100,py:100},{mapId:5,px:2000,py:-300},{mapId:9,px:-3000,py:-9000}]
        //   .map(t => [portIdOf(t), livingSide(t)])
        let got: Vec<_> = [towns()[0].clone(), towns()[1].clone(), Town(9.0, -3000, -9000)]
            .iter()
            .map(|t| (port_id_of(t), living_side(t)))
            .collect();
        assert_eq!(got, vec![(284280.0, Side::Bay), (130361296.0, Side::Beyond), (-12184504.0, Side::None)]);
    }

    struct W;
    impl LanesWorld for W {
        type Town = Town;
        type Sailor = &'static str;
        fn lanes(&self) -> (u64, Vec<WorldLane>) {
            let (a, b) = (284280.0, 130361296.0);
            let l = |k: &str, b, cross| WorldLane { key: k.into(), a, b, cross };
            (1, vec![l("k1", 77.0, false), l("k2", b, false), l("k3", b, true)])
        }
        fn way_len(&self, l: &WorldLane) -> Option<f64> {
            Some(if l.key == "k1" { 5000.0 } else { 12000.0 })
        }
        fn town_of_port(&self, id: f64) -> Option<Town> {
            towns().into_iter().find(|t| port_id_of(t) == id || t.0 == id)
        }
        fn sailors_of(&self, _p: f64) -> Vec<&'static str> {
            vec!["s"]
        }
        fn generation(&self) -> u64 {
            0
        }
    }

    #[test]
    fn a_towns_lanes_and_berths_match_js() {
        // node (scratchpad lanes.mjs): from(ts[0]), count(k1), count(k2), berths(77).packets
        let mut ll = LivingLanes::default();
        let from: Vec<_> = ll.from(&W, &towns()[0]).iter().map(|x| (x.to.0, x.len, x.key.clone(), x.far)).collect();
        assert_eq!(from, vec![(77.0, 5000.0, "k1".into(), false), (5.0, 12000.0, "k3".into(), true)]);
        let (l1, l2) = (W.lanes().1[0].clone(), W.lanes().1[1].clone());
        assert_eq!((ll.count(&W, &l1), ll.count(&W, &l2)), (2.0, 3.0));
        let b: Vec<_> = ll.berths(&W, 77.0).0.iter().map(|q| (q.lane.key.clone(), q.k, q.count)).collect();
        assert_eq!(b, vec![("k1".into(), 0, 2), ("k1".into(), 1, 2)]);
    }
}
