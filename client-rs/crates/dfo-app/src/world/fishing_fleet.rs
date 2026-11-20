//! Port of src/scenes/naval/fishingFleet.js: a port's fishing boats, stood. The player who rolls the port stands its
//! day's boats where the day finds them; every other player meets them on the wire. Past the leave reach they fade,
//! stood again the same on return; one sunk or taken today is not.
//!
//! The law (the day's fleet, her waters, her errand, her catch, her place by seed) is dfo-sysb's
//! `naval::fishing_boats`; the sea's entries, launches and fades are the naval host's ([`FleetWorld`]).

use std::collections::{HashMap, HashSet};

use dfo_sea::captain::class_by_id;
use dfo_sysb::js::jsmath::hypot2;
use dfo_sysb::naval::fishing_boats::{
    fisher_catch, fisher_place, fishers_of, fishing_errand, fishing_waters, FishGrid, FishHarbour,
};

use super::passage::Uid;

/// A sea entry as the fleet reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct FleetEntry {
    pub id: Uid,
    /// The harbour key of the fleet she is of (`e.fisher`).
    pub fisher: Option<String>,
    /// Another player stands her (`e.owner`).
    pub owner: bool,
    pub retiring: bool,
    pub seed: u32,
    /// Her damage state is the sea's afloat / sunk.
    pub afloat: bool,
    pub sunk: bool,
}

/// A harbour the naval host knows: its key, its sounding (None: not sounded) and that sounding's identity (a
/// harbour found again is a new sounding, rolled anew).
#[derive(Clone, Debug, PartialEq)]
pub struct FleetHarbour {
    pub key: String,
    pub sounding: u64,
    pub harbour: Option<FishHarbour>,
}

/// Her errand where the day finds her (fishingBoats.js fishingErrand's `errand`).
#[derive(Clone, Debug, PartialEq)]
pub struct FleetErrand {
    pub kind: &'static str,
    pub harbour: String,
    pub to: [f64; 2],
    pub at: [f64; 2],
    pub yaw: f64,
}

/// What the fleet launches (navalHost.js launch's spec; variant 0).
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchSpec {
    pub seed: u32,
    pub class_id: &'static str,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub errand: FleetErrand,
    /// Her bob's phase off her seed: no draw on the sea's own stream.
    pub phase: f64,
}

/// The naval host's doors (the JS `h`).
pub trait FleetWorld {
    fn entries(&self) -> Vec<FleetEntry>;
    fn harbours(&self) -> Vec<FleetHarbour>;
    fn launch(&mut self, spec: LaunchSpec) -> Option<Uid>;
    /// `e.fisher = key`.
    fn set_fisher(&mut self, e: Uid, key: &str);
    fn set_retiring(&mut self, e: Uid, retiring: bool);
    /// At anchor, her canvas stowed (`sails = sailsWant = 0`).
    fn stow_sails(&mut self, e: Uid);
    /// SHIP-FADE.
    fn retire(&mut self, e: Uid);
    fn adopt(&mut self, e: Uid);
    fn is_water(&self, x: f64, z: f64, hull: i64) -> bool;
    /// The harbour's grid for a hull: open water between two points, and a way between them.
    fn grid_clear(&self, hull: i64, a: [f64; 2], b: [f64; 2]) -> bool;
    fn grid_path(&self, hull: i64, a: [f64; 2], b: [f64; 2]) -> bool;
    /// `where()`: the day, and whether the city's lights are lit.
    fn day(&self) -> f64;
    fn city_lights(&self) -> bool;
    /// I roll the port whose mouth this is.
    fn rolls(&self, mouth: [f64; 2]) -> bool;
    fn feet(&self) -> [f64; 3];
    /// `reach.stand`, `reach.leave`.
    fn reach(&self) -> (f64, f64);
}

/// `createFishingFleet`.
#[derive(Debug, Default)]
pub struct FishingFleet {
    rolled: HashSet<u64>,
    lost_by_port: HashMap<String, (f64, HashSet<u32>)>,
}

/// Her water and her errand where the day finds her in harbour `hb`, as `(pos, yaw, errand)`, or None where it keeps
/// no room for her.
fn placed(
    w: &dyn FleetWorld,
    hb: &FleetHarbour,
    i: usize,
    seed: u32,
    class_id: &str,
    lights: bool,
) -> Option<([f64; 2], f64, FleetErrand)> {
    let hull = class_by_id(class_id)?.hull;
    let harbour = hb.harbour.as_ref()?;
    let clear = |a, b| w.grid_clear(hull, a, b);
    let path = |a, b| w.grid_path(hull, a, b);
    let water = |x, z, h| w.is_water(x, z, h);
    let waters = fishing_waters(harbour, i, f64::from(seed), hull, &water, &FishGrid { clear: &clear, path: &path })?;
    let (kind, pos, yaw) = fishing_errand(&waters, lights);
    let errand = FleetErrand { kind, harbour: hb.key.clone(), to: waters.anchor, at: waters.ground, yaw: waters.yaw };
    Some((pos, yaw, errand))
}

impl FishingFleet {
    fn lost_of(&mut self, key: &str, day: f64) -> &mut HashSet<u32> {
        let d = self.lost_by_port.entry(key.to_string()).or_insert((day, HashSet::new()));
        if d.0 != day {
            *d = (day, HashSet::new());
        }
        &mut d.1
    }

    /// `frame(seaY)`: the boats of the harbours near the player, each frame.
    pub fn frame(&mut self, w: &mut dyn FleetWorld, sea_y: f64) {
        let feet = w.feet();
        let day = w.day();
        let lights = w.city_lights();
        let (stand, leave) = w.reach();
        for e in w.entries() {
            if let (Some(k), false, false) = (&e.fisher, e.owner, e.afloat) {
                self.lost_of(k, day).insert(e.seed); // sunk or struck: not stood again today
            }
        }
        for hb in w.harbours() {
            let Some(mouth) = hb.harbour.as_ref().and_then(|h| h.mouth) else { continue };
            let d = hypot2(mouth[0] - feet[0], mouth[1] - feet[2]);
            if d > leave {
                if self.rolled.contains(&hb.sounding) {
                    for e in w.entries() {
                        if !e.owner && e.fisher.as_deref() == Some(&hb.key) && e.afloat {
                            w.retire(e.id); // SHIP-FADE
                        }
                    }
                }
                self.rolled.remove(&hb.sounding);
                continue;
            }
            if d > stand || !w.rolls(mouth) {
                continue;
            }
            let fleet = fishers_of(&hb.key, day);
            if self.rolled.contains(&hb.sounding) {
                // the port's own a player sailing off lets go of: taken over where they lie by the one who rolls it now
                let own: HashSet<u32> = fleet.iter().map(|f| f.seed).collect();
                for e in w.entries() {
                    if e.owner && e.retiring && own.contains(&e.seed) && e.afloat {
                        w.adopt(e.id);
                        w.set_retiring(e.id, false);
                    }
                }
                continue;
            }
            self.rolled.insert(hb.sounding);
            for f in fleet {
                let entries = w.entries();
                let back = entries
                    .iter()
                    .find(|x| !x.owner && x.retiring && x.seed == f.seed && x.fisher.as_deref() == Some(&hb.key));
                if let Some(b) = back {
                    w.set_retiring(b.id, false); // SHIP-FADE: still fading, she stays
                    continue;
                }
                if self.lost_of(&hb.key, day).contains(&f.seed) || entries.iter().any(|x| x.seed == f.seed && !x.sunk) {
                    continue; // anyone's copy of her already
                }
                let Some((pos, yaw, errand)) = placed(w, &hb, f.i, f.seed, f.class_id, lights) else { continue };
                let spec = LaunchSpec {
                    seed: f.seed,
                    class_id: f.class_id,
                    pos: [pos[0], sea_y, pos[1]],
                    yaw,
                    errand,
                    phase: f64::from(f.seed % 628) / 100.0,
                };
                let Some(id) = w.launch(spec) else { continue };
                w.set_fisher(id, &hb.key);
                if lights {
                    w.stow_sails(id); // at anchor, her canvas stowed
                }
            }
        }
    }

    /// `errandOf(ship)`: her errand drawn again where she lies (a boat of the fleet taken over from another player):
    /// her harbour and slot found off her seed, today's or yesterday's.
    pub fn errand_of(&self, w: &dyn FleetWorld, seed: u32, class_id: &str, pos: [f64; 3]) -> Option<FleetErrand> {
        let day = w.day();
        let lights = w.city_lights();
        let hs: Vec<FleetHarbour> = w.harbours().into_iter().filter(|x| x.harbour.is_some()).collect();
        let keys: Vec<&str> = hs.iter().map(|h| h.key.as_str()).collect();
        let (key, i, _, _) = fisher_place(f64::from(seed), &keys, &[day, day - 1.0])?;
        let hb = hs.iter().find(|x| x.key == key)?;
        let (_, _, mut errand) = placed(w, hb, i, seed, class_id, lights)?;
        errand.kind = if !lights {
            "fish" // working: to her ground from wherever she lies
        } else if hypot2(pos[0] - errand.to[0], pos[2] - errand.to[1]) <= 20.0 {
            "anchor"
        } else {
            "home"
        };
        Some(errand)
    }

    /// `catchOf(cls, seed)`: her catch, `food:fish` minted by `mint` and stacked by `add` as a pack stacks them.
    pub fn catch_of<T>(
        class_id: &str,
        seed: u32,
        mut mint: impl FnMut() -> Option<T>,
        mut add: impl FnMut(&mut Vec<T>, T),
    ) -> Vec<T> {
        let mut out = Vec::new();
        for _ in 0..fisher_catch(class_id, f64::from(seed)) as usize {
            if let Some(it) = mint() {
                add(&mut out, it);
            }
        }
        out
    }

    /// `clear()`: the sea cleared, every harbour rolled anew where it is found next.
    pub fn clear(&mut self) {
        self.rolled.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_sysb::naval::fishing_boats::FishBerth;

    #[derive(Default)]
    struct W {
        day: f64,
        lights: bool,
        launched: Vec<LaunchSpec>,
        entries: Vec<FleetEntry>,
    }

    impl FleetWorld for W {
        fn entries(&self) -> Vec<FleetEntry> {
            self.entries.clone()
        }
        fn harbours(&self) -> Vec<FleetHarbour> {
            let b = |x: f64| FishBerth { pos: [x, -30.0], yaw: 0.0, normal: [0.0, 1.0], approach: [x, 0.0] };
            let harbour = FishHarbour { mouth: Some([0.0, 0.0]), berths: vec![b(-50.0), b(50.0)], hull: None };
            vec![FleetHarbour { key: "port:7".into(), sounding: 1, harbour: Some(harbour) }]
        }
        fn launch(&mut self, spec: LaunchSpec) -> Option<Uid> {
            let id = self.launched.len() as Uid;
            self.entries.push(FleetEntry {
                id,
                fisher: None,
                owner: false,
                retiring: false,
                seed: spec.seed,
                afloat: true,
                sunk: false,
            });
            self.launched.push(spec);
            Some(id)
        }
        fn set_fisher(&mut self, e: Uid, key: &str) {
            self.entries[e as usize].fisher = Some(key.into());
        }
        fn set_retiring(&mut self, e: Uid, r: bool) {
            self.entries[e as usize].retiring = r;
        }
        fn stow_sails(&mut self, _e: Uid) {}
        fn retire(&mut self, e: Uid) {
            self.entries[e as usize].retiring = true;
        }
        fn adopt(&mut self, _e: Uid) {}
        fn is_water(&self, _x: f64, _z: f64, _h: i64) -> bool {
            true
        }
        fn grid_clear(&self, _h: i64, _a: [f64; 2], _b: [f64; 2]) -> bool {
            true
        }
        fn grid_path(&self, _h: i64, _a: [f64; 2], _b: [f64; 2]) -> bool {
            true
        }
        fn day(&self) -> f64 {
            self.day
        }
        fn city_lights(&self) -> bool {
            self.lights
        }
        fn rolls(&self, _m: [f64; 2]) -> bool {
            true
        }
        fn feet(&self) -> [f64; 3] {
            [10.0, 0.0, 10.0]
        }
        fn reach(&self) -> (f64, f64) {
            (600.0, 900.0)
        }
    }

    // node (scratchpad fleet.mjs): createFishingFleet over this harbour, all water, day 12, frame(-1.5).
    #[test]
    fn the_days_boats_stand_as_the_js_stands_them() {
        let mut w = W { day: 12.0, ..W::default() };
        let mut f = FishingFleet::default();
        f.frame(&mut w, -1.5);
        let got: Vec<_> = w.launched.iter().map(|s| (s.seed, s.class_id, s.pos, s.yaw, s.errand.to, s.phase)).collect();
        let yaw = 4.71238898038469;
        assert_eq!(
            got,
            vec![
                (1948824470, "fishingSkiff", [-502.7548648966903, -1.5, 578.5489608559622], yaw, [75.0, -22.5], 4.26),
                (2103855411, "fishingSkiff", [173.24992780727192, -1.5, 527.7731726224611], yaw, [-75.0, -22.5], 1.47),
                (1557712146, "fishingSmack", [427.205165914651, -1.5, 333.10315626243175], yaw, [105.0, -22.5], 2.22),
                (
                    1847316343,
                    "fishingSkiff",
                    [-470.22098350561157, -1.5, 478.95112906315666],
                    yaw,
                    [-105.0, -22.5],
                    3.35
                ),
            ]
        );
        assert_eq!(w.launched[0].errand.at, [-502.7548648966903, 578.5489608559622]);
        // rolled: a second frame stands none again
        f.frame(&mut w, -1.5);
        assert_eq!(w.launched.len(), 4);
        let e = f.errand_of(&w, 1948824470, "fishingSkiff", w.launched[0].pos).unwrap();
        assert_eq!((e.kind, e.to, e.yaw), ("fish", [75.0, -22.5], std::f64::consts::FRAC_PI_2));
    }

    #[test]
    fn at_night_they_lie_at_anchor() {
        let mut w = W { day: 12.0, lights: true, ..W::default() };
        FishingFleet::default().frame(&mut w, -1.5);
        assert_eq!(w.launched[0].pos, [75.0, -1.5, -22.5]);
        assert_eq!(w.launched[0].yaw, std::f64::consts::FRAC_PI_2);
        assert_eq!(w.launched[0].errand.kind, "anchor");
    }

    #[test]
    fn catch_matches_js() {
        // node: fisherCatch('fishingSkiff', 1948824470).count, fisherCatch('fishingSmack', 1557712146).count
        let n = |c, s| FishingFleet::catch_of(c, s, || Some(1), |v: &mut Vec<i32>, x| v.push(x)).len();
        assert_eq!((n("fishingSkiff", 1948824470), n("fishingSmack", 1557712146)), (2, 10));
    }
}
