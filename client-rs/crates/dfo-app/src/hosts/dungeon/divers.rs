//! The living world's companies diving the dungeon the player is in (src/scenes/dungeonDivers.js
//! `createDungeonDivers`), its meeting half: each listed company with a route is met where the route has it (within
//! DEEP_NEAR_M on the player's floor, or DEEP_SEE_M with a clear line), else heard fighting within DEEP_HEAR_M (said
//! once, steel rung every DEEP_RING_S), and a company met is let go past DEEP_KEEP_M. The route's law is dfo-society's
//! (`point_at`, `stop_at`). Who dives (`divers_at`) needs the living world's towns and rosters, and a met company's
//! members stand through the dungeon's loose-foe chain: neither is in dfo-app yet, so the feed is the caller's.

use std::collections::{HashMap, HashSet};

use dfo_society::lw_deep_route::{point_at, stop_at, Route, Stop, StopAt};

type V3 = [f64; 3];

pub const DIVER_STAND_M: f64 = 5.0;
pub const DEEP_NEAR_M: f64 = 15.0;
pub const DEEP_SEE_M: f64 = 35.0;
pub const DEEP_HEAR_M: f64 = 60.0;
pub const DEEP_KEEP_M: f64 = 70.0;
pub const DEEP_FLOOR_DY: f64 = 3.0;
pub const DEEP_RING_S: f64 = 2.5;
/// The line a company heard fighting says, once.
pub const HEARD_LINE: &str = "You hear fighting ahead.";

/// A company the dive lists in this dungeon now.
pub struct Listed<'a> {
    pub id: &'a str,
    pub route: Option<&'a Route>,
    /// Any member has a class (a company of nobodies is never met).
    pub armed: bool,
}

/// What a frame did.
#[derive(Debug, Default, PartialEq)]
pub struct DiversOut {
    /// Companies met this frame, and where (None: behind the player, no route).
    pub met: Vec<(String, Option<V3>)>,
    pub lines: Vec<String>,
    /// Steel rung at these places.
    pub rings: Vec<V3>,
    /// Companies let go.
    pub gone: Vec<String>,
}

/// The companies met and heard in one dungeon visit.
#[derive(Default)]
pub struct Divers {
    /// Each company met, and where it stands.
    met: HashMap<String, Option<V3>>,
    heard: HashSet<String>,
    rings: HashMap<String, f64>,
}

impl Divers {
    /// `frame(divers, t)`'s meeting: `t` the living minute, `real` real seconds, `owner` this reader stands the
    /// divers here (the election), `floor(p)` a point's floor, `clear(a, b)` whether nothing stands between two feet.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        listed: &[Listed],
        t: f64,
        real: f64,
        feet: Option<V3>,
        owner: bool,
        floor: &dyn Fn(V3) -> V3,
        clear: &dyn Fn(V3, V3) -> bool,
    ) -> DiversOut {
        let mut out = DiversOut::default();
        if !owner {
            out.gone.extend(self.met.drain().map(|(id, _)| id));
        }
        for c in listed {
            if self.met.contains_key(c.id) || !owner || !c.armed {
                continue;
            }
            let Some(route) = c.route.filter(|r| !r.legs.is_empty()) else {
                out.met.push((c.id.to_owned(), None));
                self.met.insert(c.id.to_owned(), None);
                continue;
            };
            let (Some(p), Some(l)) = (point_at(Some(route), t), feet) else { continue };
            if (p.x - l[0]).hypot(p.z - l[2]) > DEEP_HEAR_M + DIVER_STAND_M {
                continue;
            }
            let at = floor([p.x, p.y.unwrap_or(l[1]), p.z]);
            let d = (at[0] - l[0]).hypot(at[2] - l[2]);
            let on_floor = (at[1] - l[1]).abs() <= DEEP_FLOOR_DY;
            if on_floor && (d <= DEEP_NEAR_M || (d <= DEEP_SEE_M && clear(l, at))) {
                out.met.push((c.id.to_owned(), Some(at)));
                self.met.insert(c.id.to_owned(), Some(at));
                continue;
            }
            if matches!(stop_at(Some(route), t), Some(StopAt::At { fighting: true, .. })) && d <= DEEP_HEAR_M {
                if self.heard.insert(c.id.to_owned()) {
                    out.lines.push(HEARD_LINE.to_owned());
                }
                if real >= self.rings.get(c.id).copied().unwrap_or(0.0) {
                    self.rings.insert(c.id.to_owned(), real + DEEP_RING_S);
                    out.rings.push(at);
                }
            }
        }
        // a company met and left behind past DEEP_KEEP_M goes, to be met again further on its way
        if let Some(l) = feet {
            let far: Vec<String> = (self.met.iter())
                .filter(|(_, at)| at.is_some_and(|a| (a[0] - l[0]).hypot(a[2] - l[2]) > DEEP_KEEP_M))
                .map(|(id, _)| id.clone())
                .collect();
            for id in far {
                self.met.remove(&id);
                out.gone.push(id);
            }
        }
        out
    }

    /// `clear()`: the dungeon left.
    pub fn clear(&mut self) {
        self.met.clear();
        self.heard.clear();
        self.rings.clear();
    }
}

/// POACHED_LINE: what a company's head says when another took the find it was making for.
#[allow(dead_code)] // shortcut: said once a met company's members stand in dfo-app (the server's loose foes).
pub fn poached_line(first_name: &str) -> String {
    format!("{first_name}: \"That was ours to find.\"")
}

/// nextStop: the stop a company on `route` makes for from minute `t` (the next one past where it stands, or the one it
/// walks to), none on its way out or not inside.
#[allow(dead_code)] // shortcut: read once a met company leads on in dfo-app (its walk is the server's).
pub fn next_stop(route: &Route, t: f64) -> Option<&Stop> {
    let index = |s: &Stop| route.legs.iter().position(|l| l.stop.key == s.key);
    let i = match stop_at(Some(route), t)? {
        StopAt::At { stop: Some(now), .. } => index(&now).map_or(0, |i| i + 1),
        StopAt::Between { to, .. } => index(&to).unwrap_or(0),
        _ => return None,
    };
    route.legs.get(i).map(|l| &l.stop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_company_with_no_route_is_met_once_and_a_reader_who_lost_the_election_lets_it_go() {
        let mut d = Divers::default();
        let listed = [Listed { id: "c1", route: None, armed: true }, Listed { id: "c2", route: None, armed: false }];
        let (floor, clear) = (|p: V3| p, |_: V3, _: V3| true);
        let out = d.frame(&listed, 0.0, 0.0, Some([0.0; 3]), true, &floor, &clear);
        assert_eq!(out.met, vec![("c1".to_string(), None)], "the unarmed company is never met");
        assert!(d.frame(&listed, 1.0, 1.0, Some([0.0; 3]), true, &floor, &clear).met.is_empty());
        assert_eq!(d.frame(&listed, 2.0, 2.0, Some([0.0; 3]), false, &floor, &clear).gone, vec!["c1".to_string()]);
    }

    #[test]
    fn the_next_stop_is_the_one_past_where_they_stand_or_the_one_they_walk_to() {
        use dfo_society::lw_deep_route::{DeepPoint, Leg};
        let stop = |key: &str| Stop { key: key.into(), kind: "room", x: 0.0, y: 0.0, z: 0.0, block: 0, load_id: 0.0 };
        let leg = |key: &str, t_in, t_out| Leg { stop: stop(key), t_in, t_out, fight: false };
        let entry = DeepPoint { x: 0.0, z: 0.0, y: None };
        let route = Route {
            legs: vec![leg("a", 10.0, 20.0), leg("b", 30.0, 40.0)],
            entry,
            out_t0: 50.0,
            out_t1: 60.0,
            path: vec![],
            t0: 0.0,
        };
        assert_eq!(next_stop(&route, 5.0).map(|s| s.key.as_str()), Some("a"), "walking in: the first");
        assert_eq!(next_stop(&route, 15.0).map(|s| s.key.as_str()), Some("b"), "at a: the next");
        assert_eq!(next_stop(&route, 35.0), None, "at the last: none past it");
        assert_eq!(next_stop(&route, 70.0), None, "gone: none");
        assert_eq!(poached_line("Ilse"), "Ilse: \"That was ours to find.\"");
    }
}
