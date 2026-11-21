//! The enhanced motor: src/ai/enhancedMotor.js's `EnhancedEnemyAI`, the classic motor walking a navmesh route.
//!
//! The JS subclasses EnemyAI and overrides `_getDestination`, `_followGoal` and `_step`. Here [`EnhancedEnemyAi`] holds
//! an [`EnemyAi`] and its route, and steps the motor through the [`Seam`] and [`StepTail`] hooks. The bake is the
//! host's, handed in every step as a [`NavRef`] (the JS `nav()` thunk); `None` is the classic answer that step.
//!
//! The JS catches a throw in the route code and turns the foe classic for good (`navBroken`). The Rust route code
//! cannot throw, so that latch is not kept.

use dfo_actors::nav::mesh::{find_path, Nav, OpenSpan};

use super::enemy_motor::{Brain, Cx, EnemyAi, Seam, Senses, StepTail};
use crate::js::jsmath as m;

/// `REPATH_INT`: seconds between route refreshes toward a moving goal.
pub const REPATH_INT: f64 = 0.4;
/// `REPATH_FAIL`: the back-off before a failed route is asked again.
pub const REPATH_FAIL: f64 = 0.5;
/// `STUCK_T`: seconds of no progress on a route before the nudge fires.
pub const STUCK_T: f64 = 0.6;
/// `STUCK_EPS2`: the squared step at or below which a step made no progress.
pub const STUCK_EPS2: f64 = 0.02 * 0.02;
/// `STUCK_NUDGE`: the side-step the unstick takes (m).
pub const STUCK_NUDGE: f64 = 0.35;
/// `WP_REACH`: a waypoint within this is reached (m).
pub const WP_REACH: f64 = 0.45;
/// `PATH_BUDGET_PER_FRAME`: route queries a host allows a frame.
pub const PATH_BUDGET_PER_FRAME: i64 = 3;
/// `PROJECT_MARGIN`: how far past the stop distance a corner's projected destination sits.
pub const PROJECT_MARGIN: f64 = 0.05;

/// The bake as the motor reads it: the queryable nav, and the fresh bake's spans when it has no walkmask.
#[derive(Clone, Copy)]
pub struct NavRef<'a> {
    pub nav: &'a Nav,
    pub spans: Option<&'a [Vec<OpenSpan>]>,
}

/// `navWalkable(chf, x, z)`: does the cell under (x, z) hold a walkable, regioned span?
pub fn nav_walkable(n: NavRef, x: f64, z: f64) -> bool {
    let nav = n.nav;
    let ix = m::floor((x - nav.xmin) / nav.cs);
    let iz = m::floor((z - nav.zmin) / nav.cs);
    if !(ix >= 0.0 && iz >= 0.0 && ix < nav.nx as f64 && iz < nav.nz as f64) {
        return false;
    }
    let i = ix as usize + iz as usize * nav.nx;
    if let Some(w) = nav.walkmask.as_ref() {
        return w.get(i >> 3).is_some_and(|b| b & (1 << (i & 7)) != 0);
    }
    n.spans.and_then(|s| s.get(i)).is_some_and(|c| c.iter().any(|s| s.walkable && s.reg != 0))
}

/// `makeNavWorld()`: the host's per-frame route budget and the nav epoch, shared by every foe it steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NavWorld {
    pub path_budget: i64,
    pub budget_per_frame: i64,
    /// Bumped when an obstacle changes; every held route from an older epoch is dropped.
    pub nav_epoch: Option<u64>,
}

impl Default for NavWorld {
    fn default() -> Self {
        Self { path_budget: PATH_BUDGET_PER_FRAME, budget_per_frame: PATH_BUDGET_PER_FRAME, nav_epoch: Some(0) }
    }
}

/// `navStats`: how often the route was asked, failed, unstuck and ran off the mesh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NavStats {
    pub repaths: u32,
    pub fails: u32,
    pub stuck_fires: u32,
    pub off_mesh: u32,
}

/// What one step reads besides the motor's own context: the bake, the world, and the `navGoal` hook (the mesh's point
/// a route to an off-mesh goal ends at).
pub struct NavCx<'a> {
    pub nav: Option<NavRef<'a>>,
    pub world: &'a mut NavWorld,
    pub goal: Option<&'a dyn Fn([f64; 3]) -> Option<[f64; 3]>>,
}

/// The route a foe holds (`path`, `pathI`, the timers and the stuck watch).
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub path: Option<Vec<[f64; 3]>>,
    pub path_i: usize,
    pub repath_t: f64,
    pub path_epoch: Option<u64>,
    pub stuck_t: f64,
    pub last_x: f64,
    pub last_z: f64,
    pub was_following: bool,
    pub nav_seed: u32,
    pub stats: NavStats,
}

/// `EnhancedEnemyAI`: the classic motor and its route.
pub struct EnhancedEnemyAi {
    pub ai: EnemyAi,
    pub route: Route,
}

impl EnhancedEnemyAi {
    /// `new EnhancedEnemyAI(collider, feet, yaw, { ...opts, navSeed })` around an already built motor.
    pub fn new(ai: EnemyAi, nav_seed: u32) -> Self {
        let route = Route {
            path: None,
            path_i: 1,
            repath_t: 0.0,
            path_epoch: None,
            stuck_t: 0.0,
            last_x: ai.feet[0],
            last_z: ai.feet[2],
            was_following: false,
            nav_seed,
            stats: NavStats::default(),
        };
        Self { ai, route }
    }

    /// `update(dt, playerFeet, senses, paralyzed, paused)` on the route.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        cx: &mut Cx,
        brain: &mut dyn Brain,
        ncx: &mut NavCx,
        dt: f64,
        player: [f64; 3],
        senses: Option<&mut Senses>,
        paralyzed: bool,
        paused: bool,
    ) {
        let mut leg = Leg { r: &mut self.route, n: ncx };
        self.ai.update_with(cx, brain, &mut leg, dt, player, senses, paralyzed, paused);
    }

    /// `standAt(feet)`: stood by the host where the route could not reach; the pursuit stands, the route goes.
    pub fn stand_at(&mut self, feet: [f64; 3]) {
        self.ai.feet = feet;
        self.ai.stand_afresh();
        let r = &mut self.route;
        r.path = None;
        r.path_i = 1;
        r.repath_t = 0.0;
        r.stuck_t = 0.0;
        r.last_x = feet[0];
        r.last_z = feet[2];
    }

    /// `resumeLive()`: the motor resumes, and its route is dropped.
    pub fn resume_live(&mut self) {
        self.ai.resume_live();
        let r = &mut self.route;
        r.path = None;
        r.path_i = 1;
        r.repath_t = 0.0;
        r.path_epoch = None;
    }

    /// `_repathToward(chf, goal, dt)`: true when a route was asked this frame.
    pub fn repath_toward(&mut self, n: &mut NavCx, nav: NavRef, goal: [f64; 3], dt: f64) -> bool {
        self.route.repath_toward(&self.ai, n, nav, goal, dt)
    }

    /// `_stuckWatch(chf, hx, hz, dt)`: true when the nudge fired.
    pub fn stuck_watch(&mut self, cx: &mut Cx, nav: NavRef, hx: f64, hz: f64, dt: f64) -> bool {
        self.route.stuck_watch(&mut self.ai, cx, nav, hx, hz, dt)
    }

    /// `_getDestination(targetFeet)`, the route's half: false when the classic answer stands.
    pub fn route_destination(&mut self, nav: Option<NavRef>) -> bool {
        self.route.destination(&mut self.ai, nav.is_some())
    }
}

impl Route {
    fn reset_watch(&mut self, ai: &EnemyAi) {
        self.stuck_t = 0.0;
        self.last_x = ai.feet[0];
        self.last_z = ai.feet[2];
    }

    fn repath_toward(&mut self, ai: &EnemyAi, n: &mut NavCx, nav: NavRef, goal: [f64; 3], dt: f64) -> bool {
        let world = &mut *n.world;
        if self.path.is_some() && world.nav_epoch.is_some() && self.path_epoch != world.nav_epoch {
            self.path = None;
            self.repath_t = 0.0;
        }
        self.repath_t -= dt;
        if self.repath_t > 0.0 {
            return false;
        }
        let budget = world.path_budget;
        world.path_budget -= 1;
        if budget <= 0 {
            return false;
        }
        let epoch = world.nav_epoch;
        let np = find_path(nav.nav, ai.feet, goal).or_else(|| self.route_off_mesh(ai, n, nav, goal));
        self.stats.repaths += 1;
        if let Some(p) = np {
            self.path = Some(p);
            self.path_i = 1;
            self.repath_t = REPATH_INT;
            self.path_epoch = epoch;
        } else {
            self.path = None;
            self.repath_t = REPATH_FAIL;
            self.stats.fails += 1;
        }
        true
    }

    /// `_routeOffMesh(chf, goal)`: to the mesh's point the host names, then the straight walk in.
    fn route_off_mesh(&mut self, ai: &EnemyAi, n: &NavCx, nav: NavRef, goal: [f64; 3]) -> Option<Vec<[f64; 3]>> {
        let on = n.goal.and_then(|g| g(goal))?;
        let mut p = find_path(nav.nav, ai.feet, on)?;
        self.stats.off_mesh += 1;
        p.push(goal);
        Some(p)
    }

    fn stuck_watch(&mut self, ai: &mut EnemyAi, cx: &mut Cx, nav: NavRef, hx: f64, hz: f64, dt: f64) -> bool {
        let (dx, dz) = (ai.feet[0] - self.last_x, ai.feet[2] - self.last_z);
        self.last_x = ai.feet[0];
        self.last_z = ai.feet[2];
        if dx * dx + dz * dz > STUCK_EPS2 {
            self.stuck_t = 0.0;
            return false;
        }
        self.stuck_t += dt;
        if self.stuck_t < STUCK_T {
            return false;
        }
        self.stuck_t = 0.0;
        let hl = nz(m::hypot2(hx, hz));
        let side = if (self.nav_seed >> 7) & 1 != 0 { 1.0 } else { -1.0 };
        for s in [side, -side] {
            let (ox, oz) = ((-hz / hl) * s, (hx / hl) * s);
            let (nx, nzz) = (ai.feet[0] + ox * STUCK_NUDGE, ai.feet[2] + oz * STUCK_NUDGE);
            if !nav_walkable(nav, nx, nzz) {
                continue;
            }
            // The fall check answers "no fall" while these flags stand, and a stuck foe has them: cleared for the
            // probe, put back after.
            let (od, us, fd) = (ai.obstacle_detected, ai.found_upward_slope, ai.found_door);
            ai.obstacle_detected = false;
            ai.found_upward_slope = false;
            ai.found_door = false;
            ai.fall_check(cx.collider, [ox, 0.0, oz]);
            let drop = ai.fall_detected;
            ai.obstacle_detected = od;
            ai.found_upward_slope = us;
            ai.found_door = fd;
            ai.fall_detected = false;
            if drop {
                continue;
            }
            let (h, mx, mz) = (ai.controller_height, nx - ai.feet[0], nzz - ai.feet[2]);
            let r = cx.collider.move_feet(&mut ai.feet, mx, 0.0, mz, h, true);
            ai.is_grounded = r.grounded;
            // shortcut: dfo-motor's MoveOut has no `sides`, so the nudge never starts the door crouch; read it once the collider carries it.
            ai.collided_sides = false;
            break;
        }
        self.path = None;
        self.repath_t = 0.0;
        self.stats.stuck_fires += 1;
        true
    }

    /// The next corner, past the ones within reach (`pathI` advanced).
    fn advance(&mut self, ai: &EnemyAi) -> [f64; 3] {
        let p = self.path.as_ref().unwrap();
        let mut wp = p[self.path_i];
        while self.path_i < p.len() - 1 && m::hypot2(wp[0] - ai.feet[0], wp[2] - ai.feet[2]) <= WP_REACH {
            self.path_i += 1;
            wp = p[self.path_i];
        }
        wp
    }

    fn destination(&mut self, ai: &mut EnemyAi, have_nav: bool) -> bool {
        let len = self.path.as_ref().map_or(0, Vec::len);
        if ai.avoid_obstacles_timer > 0.0 || self.path.is_none() || self.path_i >= len || !have_nav {
            return false;
        }
        let wp = self.advance(ai);
        let last = self.path_i == len - 1;
        let p = ai.predicted_target_pos;
        if let Some(p) = p.filter(|_| !last && ai.in_sight && ai.dist <= ai.stop_distance) {
            ai.destination = [p[0], ai.aim_y(p[1]), p[2]];
            return true;
        }
        let y = if last { ai.aim_y(p.map_or(f64::NAN, |p| p[1])) } else { ai.feet[1] };
        let (dx, dz) = (wp[0] - ai.feet[0], wp[2] - ai.feet[2]);
        let d = m::hypot2(dx, dz);
        let reach = ai.stop_distance + PROJECT_MARGIN;
        if last || d <= 1e-6 || d >= reach {
            ai.destination = [wp[0], y, wp[2]];
            return true;
        }
        let k = reach / d;
        ai.destination = [ai.feet[0] + dx * k, y, ai.feet[2] + dz * k];
        true
    }
}

/// One step's seam: the route, and what the host handed in.
struct Leg<'r, 'n, 'a> {
    r: &'r mut Route,
    n: &'n mut NavCx<'a>,
}

impl Seam for Leg<'_, '_, '_> {
    fn destination(&mut self, ai: &mut EnemyAi, _cx: &mut Cx, _target: [f64; 3]) -> bool {
        self.r.destination(ai, self.n.nav.is_some())
    }

    fn follow_goal(&mut self, ai: &mut EnemyAi, cx: &mut Cx, leader: [f64; 3], dt: f64) -> Option<[f64; 3]> {
        if let Some(t) = ai.trail_goal(cx, leader, dt) {
            return Some(t);
        }
        if ai.avoid_obstacles_timer > 0.0 {
            return Some(leader);
        }
        let Some(nav) = self.n.nav else {
            self.r.path = None;
            return Some(ai.nearest_crumb(cx).unwrap_or(leader));
        };
        self.r.repath_toward(ai, self.n, nav, leader, dt);
        let Some(len) = self.r.path.as_ref().map(Vec::len) else {
            return Some(ai.nearest_crumb(cx).unwrap_or(leader));
        };
        if self.r.path_i + 1 >= len {
            return Some(leader);
        }
        let wp = self.r.advance(ai);
        Some(if self.r.path_i == len - 1 { leader } else { wp })
    }
}

impl StepTail for Leg<'_, '_, '_> {
    fn after_step(&mut self, ai: &mut EnemyAi, cx: &mut Cx, _brain: &mut dyn Brain, dt: f64) {
        let r = &mut *self.r;
        let Some(nav) = self.n.nav else {
            r.path = None;
            return;
        };
        // A route is to one goal, the leader's or the foe's: turning from one to the other, it goes.
        if ai.following != r.was_following {
            r.was_following = ai.following;
            r.path = None;
            r.repath_t = 0.0;
        }
        if !ai.following {
            let pursuing = ai.can_act && ai.give_up_timer > 0.0 && ai.predicted_target_pos.is_some();
            if !pursuing {
                r.path = None;
                r.reset_watch(ai);
                return;
            }
            r.repath_toward(ai, self.n, nav, ai.predicted_target_pos.unwrap(), dt);
        }
        if r.path.is_some() && ai.moving {
            r.stuck_watch(ai, cx, nav, m::sin(ai.yaw), m::cos(ai.yaw), dt);
        } else {
            r.reset_watch(ai);
        }
    }
}

fn nz(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}
