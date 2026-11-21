//! The party ping's host half (`src/scenes/partyPingHost.js`): the look's point said to the party, the marks on
//! screen, the floor route to a mate's mark, and the labels over them. The geometry is dfo-society's
//! (`party_ping`, from src/systems/party/partyPing.js); the draw pass (src/render/partyPingDraw.js) is not ported yet, so
//! [`PartyPing::draw`] answers what it would draw.
//!
//! Departures: the JS bakes a nav mesh on a worker for an indoor place with none; here [`PingWorld::nav_route`]
//! answers `None` until the caller's mesh is in, and the caller bakes. The ping's sound is the caller's: `frame` and
//! `hear` answer whether one was made. The labels are rows, not DOM nodes.

use dfo_society::automap::Aabb;
use dfo_society::party_ping::{
    aim_point, building_stop, fade_alpha, mark_under_look, ping_ground, place_ok, settle_aim, Mark, PingPlace,
    RayCollider, RayHit, PING_ARRIVE_M, PING_COLOR_MATE, PING_COLOR_MINE, PING_COOLDOWN_MS, PING_GROUND_M, PING_IN_MS,
    PING_MARK_MS, PING_OUT_MS, PING_PATH_MS, PING_REACH_M, PING_WALL_BACK, PING_WALL_NY,
};

/// What a look names besides the ground: a foe or a thing, with its distance along the look.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PingSubject {
    pub name: String,
    pub elite: bool,
    pub dist: f64,
}

/// The world the ping reads, asked each frame.
pub trait PingWorld {
    /// `pingPlace(mode, identity, pixel)`: where the player is, or None.
    fn place(&self) -> Option<PingPlace>;
    fn feet(&self) -> Option<[f64; 3]>;
    /// The scene point as said on the wire (outdoors the world's metres, which a scene origin shift leaves alone).
    fn to_wire(&self, p: [f64; 3], space: &str) -> [f64; 3];
    fn scene_of(&self, w: [f64; 3], space: &str) -> Option<[f64; 3]>;
    /// The host's collider (the place's buildings, rocks, walls).
    fn collider(&mut self) -> Option<&mut dyn RayCollider>;
    /// An indoor look's surface hit (`surfaceHit`, else `raycastHit`).
    fn surface_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit>;
    /// The ground's height outdoors; None where the host gives no ground.
    fn ground(&self, x: f64, z: f64) -> Option<f64>;
    /// Whether a walker steps from `a` to `b` (the host's [`knee_clear`] over its collider by default).
    fn clear(&self, a: &[f64; 3], b: &[f64; 3]) -> bool;
    /// An indoor route over the place's nav mesh; None while the mesh is not in (the caller bakes it).
    fn nav_route(&mut self, place: &str, from: [f64; 3], to: [f64; 3]) -> Option<Option<Vec<[f64; 3]>>>;
    fn subject(&mut self, eye: [f64; 3], dir: [f64; 3], reach: f64) -> Option<PingSubject>;
    fn buildings(&self) -> Vec<Aabb>;
    /// A scene point on the screen: x, y and whether it is in front of the eye.
    fn project(&self, p: [f64; 3]) -> Option<(f64, f64, bool)>;
    fn author(&self) -> String;
    fn mate_name(&self, acct: &str) -> String;
}

/// `kneeClear`: a knee-height step hits a mesh before it arrives (a building, a rock, a wall). The ground is no mesh.
pub fn knee_clear(col: Option<&mut dyn RayCollider>, a: &[f64; 3], b: &[f64; 3]) -> bool {
    let Some(col) = col else { return true };
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len.is_nan() || len <= 0.05 {
        return true;
    }
    let hit = col.raycast_hit([a[0], a[1] + 0.85, a[2]], [d[0] / len, d[1] / len, d[2] / len], len);
    !hit.is_some_and(|h| h.dist.is_finite() && h.dist < len - 0.25)
}

/// `pingDistanceText`: "3.4 m" under ten metres, "12 m" past it.
pub fn ping_distance_text(metres: f64) -> String {
    if metres.is_nan() || metres < 0.0 {
        return String::new();
    }
    let n = if metres < 10.0 { (metres * 10.0 + 0.5).floor() / 10.0 } else { (metres + 0.5).floor() };
    format!("{n} m")
}

/// The pose's `pg`: a ping said to the party.
#[derive(Debug, Clone, PartialEq)]
pub struct Pg {
    pub k: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// The ping's stamp, ms.
    pub at: f64,
    pub n: Option<String>,
    pub e: bool,
}

#[derive(Debug, Clone)]
struct PingMark {
    id: u64,
    at: [f64; 3],
    wire: Option<[f64; 3]>,
    born: f64,
    life_until: f64,
    mark_until: f64,
    path_until: f64,
    color: [f64; 3],
    k: String,
    space: String,
    hold: bool,
    mine: bool,
    acct: Option<String>,
    name: String,
    elite: bool,
}

#[derive(Debug, Clone)]
struct Ribbon {
    pts: Vec<[f64; 3]>,
    color: [f64; 3],
    born: f64,
    until: f64,
    goal: Option<u64>,
}

/// A mark the pass draws.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveMark {
    pub at: [f64; 3],
    pub color: [f64; 3],
    pub alpha: f64,
}

/// A dotted route the pass draws (dfo-society `path_ribbon` builds its strip).
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonDraw {
    pub pts: Vec<[f64; 3]>,
    pub color: [f64; 3],
    pub alpha: f64,
}

/// A label over a mark on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct PingLabel {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub name: String,
    pub elite: bool,
    pub alpha: f64,
    pub author: String,
    pub color: [u8; 3],
    pub dist: String,
}

/// What one frame draws.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PingDraw {
    pub marks: Vec<LiveMark>,
    pub ribbons: Vec<RibbonDraw>,
    pub labels: Vec<PingLabel>,
}

/// `createPartyPingHost`'s state.
#[derive(Debug, Clone)]
pub struct PartyPing {
    marks: Vec<PingMark>,
    heard: Vec<(String, f64)>,
    last_cast: f64,
    pg: Option<Pg>,
    pg_until: f64,
    unsent: bool,
    path: Option<Vec<[f64; 3]>>,
    path_color: [f64; 3],
    path_at: f64,
    path_from: Option<[f64; 3]>,
    path_goal: Option<u64>,
    follow: Option<u64>,
    look_eye: Option<[f64; 3]>,
    lid: u64,
    ribbon: Option<Ribbon>,
    ribbon_out: Option<Ribbon>,
    place_key: String,
}

impl Default for PartyPing {
    fn default() -> Self {
        PartyPing {
            marks: Vec::new(),
            heard: Vec::new(),
            last_cast: -1e9,
            pg: None,
            pg_until: 0.0,
            unsent: false,
            path: None,
            path_color: PING_COLOR_MINE,
            path_at: -1e9,
            path_from: None,
            path_goal: None,
            follow: None,
            look_eye: None,
            lid: 1,
            ribbon: None,
            ribbon_out: None,
            place_key: String::new(),
        }
    }
}

fn dist2(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn shown(m: &PingMark, place: Option<&PingPlace>) -> bool {
    place.is_some_and(|p| m.k == p.k || (p.space == "world" && m.space == "world"))
}

impl PartyPing {
    fn expire(&mut self, now: f64) {
        let follow = self.follow;
        self.marks.retain(|m| Some(m.id) == follow || now < m.mark_until || now < m.path_until);
        if self.ribbon_out.as_ref().is_some_and(|r| now >= r.until) {
            self.ribbon_out = None;
        }
        if self.pg.is_some() && now > self.pg_until {
            self.pg = None;
            self.unsent = false;
        }
    }

    /// A mark fades out; the one being followed is let go with it.
    fn fade_mark(&mut self, i: usize, now: f64) {
        let dead = now + PING_OUT_MS;
        let m = &mut self.marks[i];
        m.hold = false;
        m.mark_until = m.mark_until.min(dead);
        m.path_until = m.path_until.min(dead);
        if self.follow == Some(m.id) {
            self.follow = None;
            if self.ribbon.is_some() {
                self.present(None, self.path_color, now, now, None);
            }
        }
    }

    fn present(&mut self, pts: Option<Vec<[f64; 3]>>, color: [f64; 3], now: f64, until: f64, goal: Option<u64>) {
        if let (Some(pts), Some(r)) = (&pts, self.ribbon.as_mut()) {
            if r.goal == goal {
                r.pts = pts.clone();
                r.color = color;
                r.until = until;
                return;
            }
        }
        if let Some(r) = &self.ribbon {
            self.ribbon_out = Some(Ribbon {
                pts: r.pts.clone(),
                color: r.color,
                born: now - PING_OUT_MS,
                until: r.until.min(now + PING_OUT_MS),
                goal: None,
            });
        }
        self.ribbon = pts.filter(|p| p.len() > 1).map(|pts| Ribbon { pts, color, born: now, until, goal });
    }

    fn alpha_of(&self, m: &PingMark, now: f64) -> f64 {
        let until = if Some(m.id) == self.follow { m.mark_until.max(now + PING_OUT_MS + 50.0) } else { m.mark_until };
        if now >= until || now < m.born {
            return 0.0;
        }
        fade_alpha(now, m.born, until, PING_IN_MS, PING_OUT_MS)
    }

    fn place_at(w: &dyn PingWorld, m: &mut PingMark) {
        if m.space != "world" {
            return;
        }
        if let Some(at) = m.wire.and_then(|wv| w.scene_of(wv, "world")).filter(|a| a.iter().all(|v| v.is_finite())) {
            m.at = at;
        }
    }

    fn drop_route(&mut self, now: f64) {
        self.path = None;
        self.path_goal = None;
        if self.ribbon.is_some() {
            self.present(None, self.path_color, now, now, None);
        }
    }

    fn retarget(&mut self, w: &mut dyn PingWorld, now: f64, feet: Option<[f64; 3]>, place: &PingPlace) {
        let goal = self.follow.and_then(|id| self.marks.iter().find(|m| m.id == id)).cloned();
        let (Some(feet), Some(goal)) = (feet, goal) else {
            return self.drop_route(now);
        };
        if !shown(&goal, Some(place)) || place.space == "interior" || dist2(&feet, &goal.at) <= PING_ARRIVE_M.powi(2) {
            return self.drop_route(now);
        }
        let moved = self.path_from.is_none_or(|f| dist2(&feet, &f) > 1.5 * 1.5);
        if self.path.is_some() && self.path_goal == Some(goal.id) && !moved && now - self.path_at < 400.0 {
            return;
        }
        self.path_at = now;
        self.path_from = Some(feet);
        self.path_goal = Some(goal.id);
        self.path_color = goal.color;
        let pts = if place.space == "world" {
            if w.ground(feet[0], feet[2]).is_none() {
                self.path = None;
                return self.present(None, self.path_color, now, now, Some(goal.id));
            }
            let wr: &dyn PingWorld = w;
            let mut g = |x: f64, z: f64| wr.ground(x, z).unwrap_or(f64::NAN);
            let mut c = |a: &[f64; 3], b: &[f64; 3]| wr.clear(a, b);
            dfo_society::party_ping::ground_route(feet, goal.at, Some(&mut g), Some(&mut c))
        } else {
            match w.nav_route(&place.k, feet, goal.at) {
                None => {
                    self.path = None;
                    return self.present(None, self.path_color, now, now, Some(goal.id));
                }
                Some(p) => p,
            }
        };
        self.path = pts.filter(|p| p.len() > 1);
        self.present(self.path.clone(), self.path_color, now, goal.path_until, Some(goal.id));
    }

    /// `cast`: a look follows a mate's mark under it, or names a point of my own. Answers whether the look did either;
    /// a point of my own also asks the caller for the ping's sound (the second value).
    pub fn cast(
        &mut self,
        w: &mut dyn PingWorld,
        now: f64,
        blocked: bool,
        eye: [f64; 3],
        dir: [f64; 3],
    ) -> (bool, bool) {
        let place = w.place();
        let Some(place) = place.filter(|_| !blocked && now - self.last_cast >= PING_COOLDOWN_MS) else {
            return (false, false);
        };
        let cap = if place.space == "world" { PING_GROUND_M } else { PING_REACH_M };
        let cands: Vec<&PingMark> = self
            .marks
            .iter()
            .filter(|m| shown(m, Some(&place)) && (Some(m.id) == self.follow || (m.hold && now < m.mark_until)))
            .collect();
        let looks: Vec<Mark> = cands.iter().map(|m| Mark { at: Some(m.at), mine: m.mine }).collect();
        if let Some(u) = mark_under_look(eye, dir, &looks) {
            let id = cands[u].id;
            let life_until = cands[u].life_until;
            self.last_cast = now;
            if self.follow == Some(id) {
                self.follow = None;
                if self.ribbon.is_some() {
                    self.present(None, self.path_color, now, now, None);
                }
                if now >= life_until {
                    let i = self.marks.iter().position(|m| m.id == id).expect("candidate");
                    self.fade_mark(i, now);
                }
            } else {
                self.follow = Some(id);
            }
            return (true, false);
        }
        let sub = w.subject(eye, dir, cap);
        let near = |limit: f64| sub.as_ref().filter(|s| s.dist.is_finite() && s.dist <= limit + 0.75);
        let (at, name, elite);
        if place.space == "world" && w.ground(eye[0], eye[2]).is_some() {
            let wr: &dyn PingWorld = w;
            let g = ping_ground(eye, dir, &mut |x, z| wr.ground(x, z).unwrap_or(f64::NAN), cap);
            let g_dist = g.map_or(f64::INFINITY, |g| dist2(&g, &eye).sqrt());
            let blds = w.buildings();
            let shell = w.collider().and_then(|c| building_stop(eye, dir, c, &blds, cap));
            let limit = g_dist.min(shell.unwrap_or(f64::INFINITY));
            if let Some(s) = near(limit) {
                (at, name, elite) = (aim_point(eye, dir, s.dist, cap), s.name.clone(), s.elite);
            } else if let Some(d) = shell.filter(|d| *d < g_dist) {
                (at, name, elite) = (aim_point(eye, dir, 0.2f64.max(d - 0.35), cap), String::new(), false);
            } else {
                (at, name, elite) = (g, String::new(), false);
            }
        } else {
            let hit = w.surface_hit(eye, dir, cap);
            let mut down = None;
            if let Some(h) =
                hit.as_ref().filter(|h| h.normal.is_some_and(|n| n[1] < PING_WALL_NY) && h.dist.is_finite())
            {
                if let Some(pulled) = aim_point(eye, dir, 0.2f64.max(h.dist - PING_WALL_BACK), cap) {
                    down = w.surface_hit(pulled, [0.0, -1.0, 0.0], 8.0).map(|d| d.dist);
                }
            }
            let floor = settle_aim(eye, dir, hit.as_ref(), down);
            let hit_dist = hit.as_ref().map(|h| h.dist).filter(|d| d.is_finite()).unwrap_or(f64::INFINITY);
            if let Some(s) = near(hit_dist) {
                (at, name, elite) = (aim_point(eye, dir, s.dist, cap), s.name.clone(), s.elite);
            } else {
                (at, name, elite) = (floor, String::new(), false);
            }
        }
        let Some(at) = at.filter(|_| place_ok(&place.k)) else {
            return (false, false);
        };
        self.last_cast = now;
        for i in 0..self.marks.len() {
            if self.marks[i].mine && self.marks[i].hold {
                self.fade_mark(i, now);
            }
        }
        let wire = w.to_wire(at, place.space);
        self.pg = Some(Pg {
            k: place.k.clone(),
            x: wire[0],
            y: wire[1],
            z: wire[2],
            at: (now + 0.5).floor(),
            n: (!name.is_empty()).then(|| name.clone()),
            e: elite,
        });
        self.pg_until = now + PING_PATH_MS;
        self.unsent = true;
        let id = self.next_id();
        self.marks.push(PingMark {
            id,
            at,
            wire: Some(wire),
            born: now,
            life_until: now + PING_MARK_MS,
            mark_until: now + PING_MARK_MS,
            path_until: self.pg_until,
            color: PING_COLOR_MINE,
            k: place.k,
            space: place.space.to_string(),
            hold: true,
            mine: true,
            acct: None,
            name,
            elite,
        });
        (true, true)
    }

    fn next_id(&mut self) -> u64 {
        self.lid += 1;
        self.lid - 1
    }

    /// One frame along the look the picture is drawn with. `pressed`: the ping button this frame. Answers whether the
    /// ping's sound plays.
    pub fn frame(
        &mut self,
        w: &mut dyn PingWorld,
        now: f64,
        pressed: bool,
        blocked: bool,
        eye: [f64; 3],
        dir: [f64; 3],
    ) -> bool {
        let place = w.place();
        let key = place.as_ref().map_or(String::new(), |p| p.k.clone());
        if key != self.place_key {
            self.place_key = key;
            self.path = None;
            self.ribbon = None;
            self.ribbon_out = None;
        }
        for m in &mut self.marks {
            Self::place_at(w, m);
        }
        if let Some(f) = self.follow {
            if !self.marks.iter().any(|m| m.id == f && shown(m, place.as_ref())) {
                self.follow = None;
            }
        }
        self.look_eye = Some(eye);
        self.expire(now);
        let sound = pressed && self.cast(w, now, blocked, eye, dir).1;
        if let Some(place) = place {
            let feet = w.feet();
            self.retarget(w, now, feet, &place);
        }
        sound
    }

    /// `hear`: a party mate's pose. The same stamp twice is one ping. Answers whether the ping's sound plays.
    pub fn hear(&mut self, w: &dyn PingWorld, now: f64, acct: &str, g: &Pg) -> bool {
        if !place_ok(&g.k) || !g.at.is_finite() {
            return false;
        }
        let Some(place) = w.place().filter(|p| p.k == g.k) else {
            return false;
        };
        if self.heard.iter().any(|(a, at)| a == acct && *at == g.at) {
            return false;
        }
        if now - g.at > PING_PATH_MS || now - g.at < -2000.0 {
            return false;
        }
        match self.heard.iter_mut().find(|(a, _)| a == acct) {
            Some(h) => h.1 = g.at,
            None => self.heard.push((acct.to_string(), g.at)),
        }
        let Some(at) = w.scene_of([g.x, g.y, g.z], place.space).filter(|a| a.iter().all(|v| v.is_finite())) else {
            return false;
        };
        for i in 0..self.marks.len() {
            if self.marks[i].acct.as_deref() == Some(acct) && self.marks[i].hold {
                self.fade_mark(i, now);
            }
        }
        let left = g.at + PING_MARK_MS - now;
        let id = self.next_id();
        self.marks.push(PingMark {
            id,
            at,
            wire: Some([g.x, g.y, g.z]),
            born: now,
            life_until: g.at + PING_MARK_MS,
            mark_until: now + 0f64.max(PING_MARK_MS.min(left)),
            path_until: g.at + PING_PATH_MS,
            color: PING_COLOR_MATE,
            k: g.k.clone(),
            space: place.space.to_string(),
            hold: true,
            mine: false,
            acct: Some(acct.to_string()),
            name: g.n.clone().unwrap_or_default(),
            elite: g.e,
        });
        true
    }

    /// `poseField`: the pose's `pg`, while the route is still worth saying.
    pub fn pose_field(&mut self, now: f64) -> Option<&Pg> {
        self.expire(now);
        self.pg.as_ref()
    }

    pub fn unsent(&self) -> bool {
        self.unsent && self.pg.is_some()
    }

    pub fn sent(&mut self) {
        self.unsent = false;
    }

    /// Whether a route is showing, before its fade-out.
    pub fn line(&self) -> bool {
        self.ribbon.as_ref().is_some_and(|r| r.pts.len() > 1)
    }

    /// What the pass draws this frame, after the opaque world.
    pub fn draw(&mut self, w: &dyn PingWorld, now: f64) -> PingDraw {
        let place = w.place();
        for m in &mut self.marks {
            Self::place_at(w, m);
        }
        let mut out = PingDraw::default();
        for m in &self.marks {
            if !shown(m, place.as_ref()) {
                continue;
            }
            let alpha = self.alpha_of(m, now);
            if alpha <= 0.004 {
                continue;
            }
            out.marks.push(LiveMark { at: m.at, color: m.color, alpha });
            if let (Some(eye), Some((x, y, true))) = (self.look_eye, w.project(m.at)) {
                let c = m.color;
                out.labels.push(PingLabel {
                    id: m.id,
                    x,
                    y,
                    name: m.name.clone(),
                    elite: m.elite,
                    alpha,
                    author: if m.mine { w.author() } else { w.mate_name(m.acct.as_deref().unwrap_or("")) },
                    color: [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8],
                    dist: ping_distance_text(dist2(&eye, &m.at).sqrt()),
                });
            }
        }
        for r in [&self.ribbon_out, &self.ribbon].into_iter().flatten() {
            if r.pts.len() < 2 || now >= r.until || now < r.born {
                continue;
            }
            let alpha = fade_alpha(now, r.born, r.until, PING_IN_MS, PING_OUT_MS);
            if alpha > 0.004 {
                out.ribbons.push(RibbonDraw { pts: r.pts.clone(), color: r.color, alpha });
            }
        }
        out
    }

    /// `points`: the marks still on screen (at, alpha, hold), for tests.
    pub fn points(&self, now: f64) -> Vec<([f64; 3], f64, bool)> {
        self.marks
            .iter()
            .filter_map(|m| {
                let a = self.alpha_of(m, now);
                (a > 0.004).then_some((m.at, a, m.hold))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat ground at y 0, no buildings, a dungeon place when `inside`.
    struct Flat {
        inside: bool,
        route: Option<Vec<[f64; 3]>>,
    }

    impl PingWorld for Flat {
        fn place(&self) -> Option<PingPlace> {
            Some(if self.inside {
                PingPlace { k: "d:12".into(), space: "dungeon" }
            } else {
                PingPlace { k: "w:-200.900".into(), space: "world" }
            })
        }
        fn feet(&self) -> Option<[f64; 3]> {
            Some([0.0, 0.0, 0.0])
        }
        fn to_wire(&self, p: [f64; 3], _: &str) -> [f64; 3] {
            p
        }
        fn scene_of(&self, w: [f64; 3], _: &str) -> Option<[f64; 3]> {
            Some(w)
        }
        fn collider(&mut self) -> Option<&mut dyn RayCollider> {
            None
        }
        fn surface_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit> {
            // a floor at y 0
            (d[1] < 0.0)
                .then(|| RayHit { dist: -o[1] / d[1], key: None, normal: Some([0.0, 1.0, 0.0]) })
                .filter(|h| h.dist <= max)
        }
        fn ground(&self, _: f64, _: f64) -> Option<f64> {
            (!self.inside).then_some(0.0)
        }
        fn clear(&self, _: &[f64; 3], _: &[f64; 3]) -> bool {
            true
        }
        fn nav_route(&mut self, _: &str, _: [f64; 3], _: [f64; 3]) -> Option<Option<Vec<[f64; 3]>>> {
            self.route.clone().map(Some)
        }
        fn subject(&mut self, _: [f64; 3], _: [f64; 3], _: f64) -> Option<PingSubject> {
            None
        }
        fn buildings(&self) -> Vec<Aabb> {
            Vec::new()
        }
        fn project(&self, _: [f64; 3]) -> Option<(f64, f64, bool)> {
            Some((10.0, 20.0, true))
        }
        fn author(&self) -> String {
            "Me".into()
        }
        fn mate_name(&self, acct: &str) -> String {
            format!("mate {acct}")
        }
    }

    const EYE: [f64; 3] = [0.0, 1.6, 0.0];
    const DOWN_AHEAD: [f64; 3] = [0.0, -0.4, 1.0];

    #[test]
    fn a_cast_names_the_ground_and_says_it_once() {
        let mut w = Flat { inside: false, route: None };
        let mut p = PartyPing::default();
        assert!(p.frame(&mut w, 1000.0, true, false, EYE, DOWN_AHEAD));
        let pg = p.pose_field(1000.0).cloned().expect("pg");
        assert_eq!(pg.k, "w:-200.900");
        assert!((pg.z - 4.0).abs() < 0.05 && pg.y.abs() < 1e-6, "{pg:?}");
        assert!(p.unsent());
        p.sent();
        assert!(!p.unsent());
        // the cooldown swallows a second press
        assert!(!p.frame(&mut w, 1100.0, true, false, EYE, DOWN_AHEAD));
        let d = p.draw(&w, 1200.0);
        assert_eq!(d.marks.len(), 1);
        assert_eq!(d.labels[0].author, "Me");
        assert_eq!(d.labels[0].dist, "4.3 m");
        // the mark is gone after its life, the pg after the route's
        assert!(p.points(1000.0 + PING_MARK_MS + 1.0).is_empty());
        assert!(p.pose_field(1000.0 + PING_PATH_MS + 1.0).is_none());
    }

    #[test]
    fn a_mates_ping_heard_once_and_followed_with_a_route() {
        let mut w = Flat { inside: false, route: None };
        let mut p = PartyPing::default();
        let g = Pg { k: "w:-200.900".into(), x: 0.0, y: 0.0, z: 20.0, at: 5000.0, n: Some("Rat".into()), e: false };
        assert!(p.hear(&w, 5100.0, "acct7", &g));
        assert!(!p.hear(&w, 5150.0, "acct7", &g), "same stamp");
        let other = Pg { k: "w:1.1".into(), ..g.clone() };
        assert!(!p.hear(&w, 5150.0, "acct8", &other), "another place");
        // look at the mark: follow it, and the ground route shows
        let dir = [0.0, (0.0 - 1.6) / 20.0, 1.0];
        p.frame(&mut w, 5600.0, true, false, EYE, dir);
        assert!(p.line());
        let d = p.draw(&w, 5700.0);
        assert_eq!(d.labels[0].author, "mate acct7");
        assert_eq!(d.labels[0].name, "Rat");
        assert_eq!(d.ribbons.len(), 1);
        // look again: let go, the route fades out
        p.frame(&mut w, 6100.0, true, false, EYE, dir);
        assert!(!p.line());
    }

    #[test]
    fn indoors_waits_for_the_mesh() {
        let mut w = Flat { inside: true, route: None };
        let mut p = PartyPing::default();
        let g = Pg { k: "d:12".into(), x: 0.0, y: 0.0, z: 6.0, at: 0.0, n: None, e: true };
        assert!(p.hear(&w, 10.0, "a", &g));
        let dir = [0.0, -1.6 / 6.0, 1.0];
        p.frame(&mut w, 500.0, true, false, EYE, dir);
        assert!(!p.line(), "no mesh yet");
        w.route = Some(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 6.0]]);
        p.frame(&mut w, 1000.0, false, false, EYE, dir);
        assert!(p.line());
        assert_eq!(ping_distance_text(12.46), "12 m");
        assert_eq!(ping_distance_text(-1.0), "");
    }
}
