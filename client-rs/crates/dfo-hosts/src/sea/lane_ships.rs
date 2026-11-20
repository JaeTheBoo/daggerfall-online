//! Port of src/scenes/naval/laneShips.js: the lane packets near the player handed to the naval host every
//! LANE_LIST_MS, each in the scene's frame with her legs out and home. Where each packet is on the shared clock is
//! dfo-sysb's `sea_lanes::packet_at`; the naval host that stands the liners is the caller's.

use dfo_society::town_js::atan2;
use dfo_sysb::naval::sea_lanes::{packet_at, packets_count, Lane, LanePort, LaneWay};
use std::collections::HashMap;

/// How often the naval host is handed the list (ms).
pub const LANE_LIST_MS: f64 = 2000.0;

/// `sceneFrameOf(state)`: the map pixel the scene is laid about and the floating origin's x and z offsets. Two frames
/// with the same four numbers put every native point at the same place.
pub fn scene_frame_of(map_origin: [f64; 2], compensation: [f64; 3]) -> [f64; 4] {
    [map_origin[0], map_origin[1], compensation[0], compensation[2]]
}

/// `Object.is` on each of the four.
fn same_frame(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()))
}

/// A harbour as the naval host knows it (`navalHarbourNear`'s): `port:<id>` and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct PortName {
    pub key: String,
    pub name: String,
}

fn port_of(p: &LanePort) -> PortName {
    PortName { key: format!("port:{}", dfo_js::num_str(p.id)), name: p.name.clone() }
}

/// One liner of the list the naval host is handed (`naval.liners(list)`).
#[derive(Clone, Debug, PartialEq)]
pub struct LinerRow {
    pub id: String,
    pub seed: u32,
    pub seeds: Vec<u32>,
    pub class_id: Option<&'static str>,
    pub region: f64,
    pub area: f64,
    /// `sail` or `dwell`.
    pub phase: &'static str,
    pub pos: [f64; 3],
    pub yaw: f64,
    /// Her leg in the scene (its points as `localFromWorld` lays them).
    pub leg: Vec<[f64; 2]>,
    pub port: Option<PortName>,
    pub to: PortName,
    pub from: PortName,
}

/// A lane the host offers this step: the lane, its way (none: not drawn yet) and its harbour's area (-1 none).
pub struct LaneIn<'a> {
    pub lane: &'a Lane,
    pub way: Option<&'a LaneWay>,
    pub area: f64,
}

/// A way's legs in the scene, out and home, and the frame they were laid in.
type Legs = ([f64; 4], Vec<[f64; 2]>, Vec<[f64; 2]>);

/// `createLaneShips`'s state: when the list was last handed, and each lane's legs in the scene's frame.
pub struct LaneShips {
    listed_at: f64,
    legs: HashMap<String, Legs>,
}

impl Default for LaneShips {
    fn default() -> Self {
        LaneShips { listed_at: f64::NEG_INFINITY, legs: HashMap::new() }
    }
}

impl LaneShips {
    /// `step()`: the list, once LANE_LIST_MS has passed since the last and while the naval host is on and the map
    /// read; none between. `near` says whether a lane is near the player's map pixel; `local` is the streaming
    /// world's `localFromWorld`.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now_ms: f64,
        naval_on: bool,
        ready: bool,
        lanes: &[LaneIn],
        near: &dyn Fn(&Lane) -> bool,
        shared_ms: f64,
        frame: [f64; 4],
        local: &dyn Fn(f64, f64) -> [f64; 2],
    ) -> Option<Vec<LinerRow>> {
        if now_ms - self.listed_at < LANE_LIST_MS || !naval_on || !ready {
            return None;
        }
        self.listed_at = now_ms;
        let mut list = Vec::new();
        for l in lanes {
            if !near(l.lane) {
                continue;
            }
            let Some(way) = l.way else { continue };
            let fresh = self.legs.get(&l.lane.key).is_none_or(|k| !same_frame(&k.0, &frame));
            if fresh {
                let out: Vec<[f64; 2]> = way.pts.iter().map(|p| local(p[0], p[1])).collect();
                let home = out.iter().rev().copied().collect();
                self.legs.insert(l.lane.key.clone(), (frame, out, home));
            }
            let (_, out, home) = &self.legs[&l.lane.key];
            let count = packets_count(l.lane.a.id, l.lane.b.id, way.len);
            for k in 0..count as usize {
                let Some(p) = packet_at(l.lane, way, shared_ms, k as f64, count) else { continue };
                let [x, z] = local(p.at[0], p.at[1]);
                let [dx, dz] = local(p.at[0] + p.dir[0], p.at[1] + p.dir[1]);
                let (a, b) = (&l.lane.a, &l.lane.b);
                // which way she is bound, as packetAt's sailing and lying packets name it
                let (from, to, port, leg) = match (p.sailing, p.outward) {
                    (true, true) => (a, b, None, out),
                    (true, false) => (b, a, None, home),
                    (false, true) => (a, a, Some(b), out),
                    (false, false) => (b, b, Some(a), home),
                };
                list.push(LinerRow {
                    id: p.id,
                    seed: p.seeds[0],
                    seeds: p.seeds,
                    class_id: p.packet.cls.map(|c| c.id),
                    region: p.region,
                    area: l.area,
                    phase: if p.sailing { "sail" } else { "dwell" },
                    pos: [x, 0.0, z],
                    yaw: atan2(dx - x, dz - z),
                    leg: leg.clone(),
                    port: port.map(port_of),
                    to: port_of(to),
                    from: port_of(from),
                });
            }
        }
        Some(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(id: f64, name: &str) -> LanePort {
        LanePort { id, name: name.into(), px: 0, py: 0, region: Some(3.0), reach: None, neighbours: None, road: None }
    }

    #[test]
    fn the_list_comes_on_its_beat_and_only_while_on() {
        let lane = Lane { key: "1-2".into(), a: port(1.0, "Wayrest"), b: port(2.0, "Sentinel") };
        let way = LaneWay { pts: vec![[0.0, 0.0], [32768.0, 0.0]], len: 819.2 };
        let lanes = [LaneIn { lane: &lane, way: Some(&way), area: -1.0 }];
        let local = |x: f64, z: f64| [x / 40.0, z / 40.0];
        let mut ships = LaneShips::default();
        let frame = scene_frame_of([10.0, 20.0], [1.0, 0.0, 2.0]);
        assert!(ships.step(0.0, false, true, &lanes, &|_| true, 0.0, frame, &local).is_none());
        let list = ships.step(0.0, true, true, &lanes, &|_| true, 5.0e6, frame, &local).unwrap();
        assert!(!list.is_empty());
        for r in &list {
            assert_eq!(r.seed, r.seeds[0]);
            assert_eq!(r.leg.len(), 2);
            assert!(r.phase == "sail" || r.port.is_some());
        }
        assert!(ships.step(1999.0, true, true, &lanes, &|_| true, 5.0e6, frame, &local).is_none());
        assert!(ships.step(2000.0, true, true, &lanes, &|_| false, 5.0e6, frame, &local).unwrap().is_empty());
    }
}
