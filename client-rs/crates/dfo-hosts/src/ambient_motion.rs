//! The creatures' motion (src/systems/ambientLife/ambientLife.js, src/systems/ambientLife/ambientFlight.js and src/systems/ambientLife/ambientGround.js): the birds that
//! cross the sky, perch on the roofs and flock, the bats and soarers, and what lives on the ground (runners,
//! butterflies, fireflies), stepped a frame at a time toward the counts [`ambient_cast`](crate::ambient::ambient_cast)
//! asks, and written as the instances [`write_body`] lays out.
//!
//! The world is read only through [`AmbientWorld`] (the drawn ground, the water, the roofs, the buildings' boxes) and
//! every roll comes from the caller's random source, so the same rolls replay the same flight.
//!
//! Full paths of the JS this module ports: `src/systems/ambientLife/ambientBody.js`,
//! `src/systems/ambientLife/ambientFlight.js`, `src/systems/ambientLife/ambientGround.js`.

// `!(a > b)` is the JS's own test: a NaN height (no ground, no roof) must take the same branch it takes there.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::ambient::{
    reach_share, write_body, Body, Cast, Kind, Shape, AL_INSTANCE_FLOATS, AL_MAX_INSTANCES, AL_REACH,
};
use dfo_js::jsmath::hypot as hyp;

const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;

/// src/systems/ambientLife/ambientLife.js AL_JUMP_M: a jump further than this between two outdoor frames starts the creatures afresh.
pub const AL_JUMP_M: f64 = 150.0;
/// src/systems/ambientLife/ambientLife.js AL_FAST: the player runs from this speed (m/s); the creatures go sooner.
pub const AL_FAST: f64 = 6.6;
/// src/systems/ambientLife/ambientLife.js AL_RUN_MAX: faster than this (m/s) the player was set down somewhere, not run there.
pub const AL_RUN_MAX: f64 = 30.0;
/// src/systems/ambientLife/ambientLife.js AL_COAST_RINGS: rings round the player looked at for water (the gulls), eight points a ring.
pub const AL_COAST_RINGS: [f64; 4] = [15.0, 30.0, 45.0, 60.0];
/// src/systems/ambientLife/ambientLife.js AL_COAST_EVERY: seconds between two looks for water.
pub const AL_COAST_EVERY: f64 = 2.0;

/// src/systems/ambientLife/ambientFlight.js AL_FLIGHT, distances in metres and times in seconds.
mod f {
    pub const WANDER_RING: [f64; 2] = [35.0, 60.0];
    pub const WANDER_ALT: [f64; 2] = [8.0, 28.0];
    pub const TOWN_LIFT: f64 = 6.0;
    pub const WANDER_LEAVE: f64 = 95.0;
    pub const FLEE_LEAVE: f64 = 85.0;
    pub const FLEE_ON: f64 = 60.0;
    pub const PERCH_RING: [f64; 2] = [6.0, 75.0];
    pub const PERCH_KEEP: f64 = 100.0;
    pub const SITES_MAX: usize = 28;
    pub const SITE_GAP: f64 = 1.0;
    pub const SITE_TALL: f64 = 2.5;
    pub const SITE_REST: [f64; 2] = [20.0, 45.0];
    pub const PERCH_SPAWN_FROM: f64 = 30.0;
    pub const PERCH_MISSES: u32 = 12;
    pub const PERCH_LOOK_EVERY: f64 = 0.5;
    pub const FLUSH_NEIGHBOUR: f64 = 6.0;
    pub const FLUSH_DELAY: [f64; 2] = [0.08, 0.6];
    pub const ROOST_FLUSH: f64 = 0.6;
    pub const FAST_FLUSH: f64 = 1.6;
    pub const SOAR_ALT: [f64; 2] = [45.0, 95.0];
    pub const SOAR_RADIUS: [f64; 2] = [25.0, 65.0];
    pub const SOAR_DRIFT: f64 = 120.0;
    pub const SOAR_LEAVE: f64 = 180.0;
    pub const SOAR_FOLLOW: f64 = 6.0;
    pub const BAT_RING: f64 = 26.0;
    pub const BAT_ALT: [f64; 2] = [3.0, 16.0];
    pub const BAT_LEAVE: f64 = 78.0;
    pub const FLOCK_RING: [f64; 2] = [70.0, 110.0];
    pub const FLOCK_ALT: [f64; 2] = [25.0, 48.0];
    pub const FLOCK_SCATTER: f64 = 35.0;
    pub const FLOCK_LIFE: [f64; 2] = [70.0, 140.0];
    pub const FLOCK_FORM: f64 = 10.0;
    pub const FLOCK_LAND_RING: [f64; 2] = [28.0, 60.0];
    pub const FLOCK_GROUND_FOR: [f64; 2] = [15.0, 35.0];
    pub const FLOCK_STARTLE: f64 = 16.0;
    pub const FLOCK_LEAVE: f64 = 220.0;
    pub const FADE_IN: f64 = 0.8;
    pub const BOXES_EVERY: f64 = 2.0;
    pub const AVOID_EVERY: f64 = 0.5;
    pub const PERCH_CHECK: f64 = 1.0;
}

/// src/systems/ambientLife/ambientGround.js AL_GROUND, distances in metres and times in seconds.
mod g {
    pub const RUNNER_RING: [f64; 2] = [9.0, 30.0];
    pub const RUNNER_LEAVE: f64 = 42.0;
    pub const IDLE: [f64; 2] = [0.4, 2.5];
    pub const DART: [f64; 2] = [0.8, 4.0];
    pub const FLEE_RUN: [f64; 2] = [6.0, 9.0];
    pub const BURROW: f64 = 0.5;
    pub const SLOPE: f64 = 0.35;
    pub const FADE_IN: f64 = 0.35;
    pub const BUTTERFLY_RING: [f64; 2] = [3.0, 18.0];
    pub const BUTTERFLY_LEAVE: f64 = 30.0;
    pub const BUTTERFLY_HOME: f64 = 4.0;
    pub const BUTTERFLY_ALT: [f64; 2] = [0.4, 1.8];
    pub const FIREFLY_RING: [f64; 2] = [2.0, 22.0];
    pub const FIREFLY_LEAVE: f64 = 30.0;
    pub const FIREFLY_ALT: [f64; 2] = [0.3, 2.8];
}

/// The climb to a ridge: coarse steps first, then finer (metres).
const CLIMB: [f64; 7] = [1.0, 1.0, 1.0, 0.5, 0.5, 0.25, 0.25];

/// src/systems/ambientLife/ambientFlight.js BIRD: a bird's state. `Pending` is still on its roof, about to go.
pub mod bird {
    pub const WANDER: u8 = 0;
    pub const APPROACH: u8 = 1;
    pub const PERCH: u8 = 2;
    pub const FLEE: u8 = 3;
    pub const SOAR: u8 = 4;
    pub const BAT: u8 = 5;
    pub const PENDING: u8 = 6;
}

/// src/systems/ambientLife/ambientGround.js RUNNER: a runner's state.
pub mod runner {
    pub const IDLE: u8 = 0;
    pub const DART: u8 = 1;
    pub const FLEE: u8 = 2;
    pub const BURROW: u8 = 3;
}

/// src/systems/ambientLife/ambientFlight.js FLOCK: a flock's mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlockMode {
    Sky,
    Land,
    Ground,
    Leave,
}

/// A building's box (src/systems/ambientLife/ambientLife.js AmbientWorld `boxes`), where perches are looked for first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// What the host lends the creatures (src/systems/ambientLife/ambientLife.js AmbientWorld), scene metres, y up.
pub trait AmbientWorld {
    /// The drawn ground's height, `-inf` off the built world.
    fn ground(&self, x: f64, z: f64) -> f64;
    /// Water there.
    fn wet(&self, x: f64, z: f64) -> bool;
    /// The first solid surface a ray down from `top` meets (the collider's meshes, not the terrain), `-inf` none.
    fn roof(&self, x: f64, z: f64, top: f64) -> f64;
    /// The buildings' boxes.
    fn boxes(&self) -> Vec<Aabb> {
        Vec::new()
    }
}

/// The frame's world and random source (0..1, as Math.random).
pub struct Env<'a> {
    pub world: &'a dyn AmbientWorld,
    pub random: &'a mut dyn FnMut() -> f64,
}

impl Env<'_> {
    fn r(&mut self) -> f64 {
        (self.random)()
    }
    fn between(&mut self, r: [f64; 2]) -> f64 {
        r[0] + (r[1] - r[0]) * self.r()
    }
    /// src/systems/ambientLife/ambientBody.js ringPoint: a point in the ring `r0..r1` metres round `c`, as [x, z].
    fn ring_point(&mut self, c: [f64; 3], r0: f64, r1: f64) -> [f64; 2] {
        let a = self.r() * TAU;
        let r = r0 + (r1 - r0) * self.r().sqrt();
        [c[0] + a.sin() * r, c[2] + a.cos() * r]
    }
    /// src/systems/ambientLife/ambientFlight.js groundAt: the ground's height, the player's feet where the world has none built.
    fn ground_at(&self, x: f64, z: f64, feet: [f64; 3]) -> f64 {
        let g = self.world.ground(x, z);
        if g.is_finite() {
            g
        } else {
            feet[1]
        }
    }
    /// src/systems/ambientLife/ambientGround.js open and Flock openGround: built, dry ground under no roof (looked for from `over` above
    /// it); its height, or NaN.
    fn open(&self, x: f64, z: f64, over: f64) -> f64 {
        let g = self.world.ground(x, z);
        if !g.is_finite() || self.world.wet(x, z) {
            return f64::NAN;
        }
        let h = self.world.roof(x, z, g + over);
        if h.is_finite() && h > g + 0.3 {
            f64::NAN
        } else {
            g
        }
    }
}

/// An f32 table value as the JS literal it was written from (0.12f32 reads back as 0.12).
fn wide(x: f32) -> f64 {
    x.to_string().parse().unwrap_or(f64::from(x))
}

/// A creature (src/systems/ambientLife/ambientBody.js makeCreature's record); `state` and the timers are its group's.
#[derive(Clone, Debug, PartialEq)]
pub struct Creature {
    pub kind: Kind,
    id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub bank: f64,
    pub phase: f64,
    pub flap_hz: f64,
    pub spread: f64,
    pub amp: f64,
    pub scale: f64,
    pub rgb: [f64; 3],
    pub lift: f64,
    pub glow: f64,
    pub fade: f64,
    pub state: u8,
    pub t: f64,
    pub t2: f64,
    pub tx: f64,
    pub ty: f64,
    pub tz: f64,
    pub delay: f64,
    pub gone: bool,
    site: Option<u32>,
    pub cx: f64,
    pub cz: f64,
    pub ang: f64,
    pub rad: f64,
    pub held: bool,
    pub look: f64,
    pub alt: f64,
    pub reach: f64,
    speed: f64,
    flush: f64,
}

/// src/systems/ambientLife/ambientFlight.js SMALL: the birds that bound (a burst of wingbeats, then wings shut).
fn small(k: Kind) -> bool {
    matches!(k, Kind::Sparrow | Kind::Starling | Kind::Parrot | Kind::Butterfly)
}

impl Creature {
    /// src/systems/ambientLife/ambientBody.js makeCreature: the rolls in its order (colour, shade, yaw, phase, beat, size).
    fn new(kind: Kind, id: u32, e: &mut Env) -> Self {
        let l = kind.look();
        let n = l.colors.len();
        let c = l.colors[((e.r() * n as f64).floor() as usize) % n];
        let shade = 0.9 + e.r() * 0.2;
        let yaw = e.r() * TAU;
        let phase = e.r() * TAU;
        let flap_hz = wide(l.flap_hz) * (0.85 + e.r() * 0.3);
        let scale = 0.9 + e.r() * 0.25;
        Creature {
            kind,
            id,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            yaw,
            pitch: 0.0,
            bank: 0.0,
            phase,
            flap_hz,
            spread: 1.0,
            amp: 0.9,
            scale,
            rgb: c.map(|v| wide(v) * shade),
            lift: wide(l.lift),
            glow: 0.0,
            fade: 0.0,
            state: 0,
            t: 0.0,
            t2: 0.0,
            tx: 0.0,
            ty: 0.0,
            tz: 0.0,
            delay: 0.0,
            gone: false,
            site: None,
            cx: 0.0,
            cz: 0.0,
            ang: 0.0,
            rad: 0.0,
            held: false,
            look: 0.0,
            alt: 0.0,
            reach: AL_REACH,
            speed: wide(l.speed),
            flush: wide(l.flush),
        }
    }

    /// What src/systems/ambientLife/ambientBody.js writeBody reads.
    pub fn body(&self) -> Body {
        Body {
            kind: self.kind,
            pos: [self.x, self.y, self.z],
            scale: self.scale,
            fade: self.fade,
            yaw: self.yaw,
            pitch: self.pitch,
            bank: self.bank,
            phase: self.phase,
            spread: self.spread,
            amp: self.amp,
            glow: self.glow,
            rgb: self.rgb,
            lift: self.lift,
            reach: self.reach,
        }
    }

    /// src/systems/ambientLife/ambientBody.js offsetBody: moved with the floating origin.
    fn offset(&mut self, o: [f64; 3]) {
        self.x += o[0];
        self.y += o[1];
        self.z += o[2];
        self.tx += o[0];
        self.ty += o[1];
        self.tz += o[2];
        self.cx += o[0];
        self.cz += o[2];
    }

    /// src/systems/ambientLife/ambientBody.js faceVelocity: the yaw turned toward the velocity, the nose to the climb, a bank into the turn.
    fn face_velocity(&mut self, dt: f64, rate: f64) {
        let h = hyp(&[self.vx, self.vz]);
        if h < 0.05 {
            return;
        }
        let was = self.yaw;
        self.yaw = heading_toward(self.yaw, self.vx.atan2(self.vz), rate * dt);
        let turn = if dt > 0.0 { (self.yaw - was) / dt } else { 0.0 };
        self.pitch += (self.vy.atan2(h) * 0.8 - self.pitch) * (dt * 4.0).min(1.0);
        self.bank += ((-turn * 0.35).clamp(-0.9, 0.9) - self.bank) * (dt * 5.0).min(1.0);
    }

    /// src/systems/ambientLife/ambientBody.js steerBody: the velocity eased toward the point at `speed` by `agility` a second, and moved.
    fn steer(&mut self, dt: f64, t: [f64; 3], speed: f64, agility: f64) -> f64 {
        let (dx, dy, dz) = (t[0] - self.x, t[1] - self.y, t[2] - self.z);
        let d = hyp(&[dx, dy, dz]);
        let d = if d == 0.0 { 1.0 } else { d };
        let k = (dt * agility).min(1.0);
        self.vx += ((dx / d) * speed - self.vx) * k;
        self.vy += ((dy / d) * speed - self.vy) * k;
        self.vz += ((dz / d) * speed - self.vz) * k;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.z += self.vz * dt;
        d
    }

    fn flat_to(&self, p: [f64; 3]) -> f64 {
        hyp(&[self.x - p[0], self.z - p[2]])
    }
}

/// src/systems/ambientLife/ambientBody.js headingToward: the angle `a` turned toward `b` by at most `step`, the short way.
pub fn heading_toward(a: f64, b: f64, step: f64) -> f64 {
    let mut d = (b - a) % TAU;
    if d > PI {
        d -= TAU;
    } else if d < -PI {
        d += TAU;
    }
    a + d.clamp(-step, step)
}

/// The frame's word to the groups: the player runs, buildings stand round them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ctx {
    pub fast: bool,
    pub town: bool,
}

/// src/systems/ambientLife/ambientFlight.js flushRadius: how near the player comes before a bird goes; nearer at night, further from a runner.
pub fn flush_radius(b: &Creature, cast: &Cast, ctx: Ctx) -> f64 {
    b.flush * if cast.roost { f::ROOST_FLUSH } else { 1.0 } * if ctx.fast { f::FAST_FLUSH } else { 1.0 }
}

#[derive(Clone, Debug, PartialEq)]
struct Site {
    id: u32,
    x: f64,
    y: f64,
    z: f64,
    yaw: f64,
    bird: Option<u32>,
    rest: f64,
}

/// src/systems/ambientLife/ambientFlight.js Flight: the lone birds, the perches on the roofs, the soarers, the bats and the flocks.
#[derive(Clone, Debug)]
pub struct Flight {
    pub birds: Vec<Creature>,
    pub flocks: Vec<Flock>,
    sites: Vec<Site>,
    boxes: Vec<Aabb>,
    boxes_at: f64,
    clock: f64,
    flock_wait: f64,
    perch_wait: f64,
    leave_wait: f64,
    /// Buildings stand round the player (three boxes 3 m tall or more): held across an origin move.
    pub town: bool,
    misses: u32,
    look_wait: f64,
    next_id: u32,
}

impl Default for Flight {
    fn default() -> Self {
        Flight {
            birds: Vec::new(),
            flocks: Vec::new(),
            sites: Vec::new(),
            boxes: Vec::new(),
            boxes_at: f64::NEG_INFINITY,
            clock: 0.0,
            flock_wait: 3.0,
            perch_wait: 0.0,
            leave_wait: 0.0,
            town: false,
            misses: 0,
            look_wait: 0.0,
            next_id: 0,
        }
    }
}

impl Flight {
    fn make(&mut self, kind: Kind, e: &mut Env) -> Creature {
        self.next_id += 1;
        Creature::new(kind, self.next_id, e)
    }

    fn site(&mut self, id: Option<u32>) -> Option<&mut Site> {
        id.and_then(|id| self.sites.iter_mut().find(|s| s.id == id))
    }

    fn bird_by_id(&mut self, id: u32) -> Option<&mut Creature> {
        self.birds.iter_mut().find(|b| b.id == id)
    }

    /// A frame: `ctx.fast` the player is running, `ctx.town` buildings stand round them.
    pub fn step(&mut self, dt: f64, feet: [f64; 3], cast: &Cast, ctx: Ctx, e: &mut Env) {
        self.clock += dt;
        self.survey(feet, e);
        self.find_site(feet, dt, e);
        self.keep(dt, feet, cast, ctx, e);
        for i in 0..self.birds.len() {
            if self.birds[i].gone {
                continue; // pruned with its perch this frame
            }
            let b = &mut self.birds[i];
            b.fade = (b.fade + dt / f::FADE_IN).min(1.0);
            match b.state {
                bird::WANDER => self.wander(i, dt, feet, ctx, e),
                bird::APPROACH => self.approach(i, dt, feet, cast, ctx, e),
                bird::PERCH => self.perch(i, dt, feet, cast, ctx, e),
                bird::PENDING => {
                    self.birds[i].delay -= dt;
                    if self.birds[i].delay <= 0.0 {
                        self.take_off(i, feet, e);
                    }
                }
                bird::FLEE => self.flee(i, dt, feet, e),
                bird::SOAR => self.soar(i, dt, feet, e),
                bird::BAT => self.bat(i, dt, feet, e),
                _ => {}
            }
        }
        for fl in &mut self.flocks {
            fl.step(dt, feet, ctx, e);
        }
        self.birds.retain(|b| !b.gone);
        self.flocks.retain(|f| !f.gone);
    }

    /// The buildings round the player, read again every `BOXES_EVERY` seconds.
    pub fn survey(&mut self, feet: [f64; 3], e: &Env) {
        if self.clock - self.boxes_at >= f::BOXES_EVERY {
            self.refresh_boxes(feet, e);
        }
    }

    fn refresh_boxes(&mut self, feet: [f64; 3], e: &Env) {
        self.boxes_at = self.clock;
        let had = self.boxes.len();
        self.boxes = e
            .world
            .boxes()
            .into_iter()
            .filter(|b| {
                let (cx, cz) = ((b.min[0] + b.max[0]) / 2.0, (b.min[2] + b.max[2]) / 2.0);
                b.max[1] - b.min[1] >= 3.0 && hyp(&[cx - feet[0], cz - feet[2]]) < f::PERCH_KEEP - 15.0
            })
            .collect();
        self.town = self.boxes.len() >= 3;
        if self.boxes.len() != had {
            self.misses = 0; // new roofs round the player: look for perches at once again
        }
    }

    /// One look a frame for a perch: down onto a building's top (or anywhere in the ring), kept where the surface
    /// stands `SITE_TALL` over the ground, then walked up to the ridge or peak. Past `PERCH_MISSES` looks in a row
    /// that found nothing new, one look in `PERCH_LOOK_EVERY` seconds, so a hamlet's few roofs do not cost a probe a
    /// frame.
    fn find_site(&mut self, feet: [f64; 3], dt: f64, e: &mut Env) {
        for i in (0..self.sites.len()).rev() {
            let s = &self.sites[i];
            if hyp(&[s.x - feet[0], s.z - feet[2]]) <= f::PERCH_KEEP {
                continue;
            }
            if let Some(id) = s.bird {
                if let Some(b) = self.bird_by_id(id) {
                    if b.state == bird::PERCH || b.state == bird::PENDING {
                        b.gone = true;
                    } else {
                        b.site = None;
                    }
                }
            }
            self.sites.remove(i);
        }
        if self.sites.len() >= f::SITES_MAX {
            return;
        }
        if self.misses >= f::PERCH_MISSES {
            self.look_wait -= dt;
            if self.look_wait > 0.0 {
                return;
            }
        }
        self.look_wait = f::PERCH_LOOK_EVERY;
        self.misses += 1;
        let w = e.world;
        let (mut x, mut z, top);
        if !self.boxes.is_empty() && e.r() < 0.8 {
            let n = self.boxes.len();
            let b = self.boxes[((e.r() * n as f64).floor() as usize) % n];
            x = b.min[0] + (0.15 + 0.7 * e.r()) * (b.max[0] - b.min[0]);
            z = b.min[2] + (0.15 + 0.7 * e.r()) * (b.max[2] - b.min[2]);
            top = b.max[1] + 1.0;
        } else {
            [x, z] = e.ring_point(feet, f::PERCH_RING[0], f::PERCH_RING[1]);
            top = feet[1] + 60.0;
        }
        let mut h = w.roof(x, z, top);
        let gr = w.ground(x, z);
        if !h.is_finite() || !gr.is_finite() || h - gr < f::SITE_TALL {
            return;
        }
        let mut yaw = e.r() * TAU;
        for step in CLIMB {
            let (east, west) = (w.roof(x + step, z, top), w.roof(x - step, z, top));
            let (north, south) = (w.roof(x, z + step, top), w.roof(x, z - step, top));
            let best = east.max(west).max(north).max(south);
            if !(best > h + 0.01) {
                // Astride the ridge: a roof that falls away east and west runs north to south, faced across.
                if (east + west + north + south).is_finite() {
                    let across = if (east - west).abs() > (north - south).abs() { PI / 2.0 } else { 0.0 };
                    yaw = across + if e.r() < 0.5 { 0.0 } else { PI };
                }
                continue;
            }
            if best == east {
                x += step;
            } else if best == west {
                x -= step;
            } else if best == north {
                z += step;
            } else {
                z -= step;
            }
            h = best;
        }
        if self.sites.iter().any(|s| hyp(&[s.x - x, s.y - h, s.z - z]) < f::SITE_GAP) {
            return;
        }
        self.next_id += 1;
        self.sites.push(Site { id: self.next_id, x, y: h, z, yaw, bird: None, rest: 0.0 });
        self.misses = 0;
    }

    /// A free perch at least `from` metres from the player, the nearest to `near` (a random one without).
    fn free_site(&self, feet: [f64; 3], from: f64, near: Option<[f64; 2]>, e: &mut Env) -> Option<u32> {
        let (mut best, mut bd) = (None, f64::INFINITY);
        for s in &self.sites {
            if s.bird.is_some() || s.rest > self.clock || hyp(&[s.x - feet[0], s.z - feet[2]]) < from {
                continue;
            }
            let d = match near {
                Some(p) => hyp(&[s.x - p[0], s.z - p[1]]),
                None => e.r(),
            };
            if d < bd {
                bd = d;
                best = Some(s.id);
            }
        }
        best
    }

    /// One arrival or departure a group a frame, toward the cast.
    fn keep(&mut self, dt: f64, feet: [f64; 3], cast: &Cast, ctx: Ctx, e: &mut Env) {
        let (mut wander, mut perched, mut soar, mut bats) = (0u32, 0u32, 0u32, 0u32);
        for b in &self.birds {
            match b.state {
                bird::WANDER => wander += 1,
                bird::PERCH | bird::APPROACH | bird::PENDING => perched += 1,
                bird::SOAR => soar += 1,
                bird::BAT => bats += 1,
                _ => {}
            }
        }
        if wander < cast.wanderers {
            self.spawn_wanderer(feet, cast.wander_kind, ctx, e);
        } else if wander > cast.wanderers {
            if let Some(i) = self.birds.iter().position(|q| q.state == bird::WANDER) {
                let b = &self.birds[i];
                let s = if perched < cast.perched {
                    self.free_site(feet, flush_radius(b, cast, ctx) * 1.5, Some([b.x, b.z]), e)
                } else {
                    None
                };
                match s {
                    Some(s) => self.land(i, s),
                    None => self.leave(i, feet, e),
                }
            }
        }
        self.perch_wait -= dt;
        if perched < cast.perched && self.perch_wait <= 0.0 {
            self.perch_wait = 0.3 + e.r() * 1.2;
            let lone = self.birds.iter().position(|q| q.state == bird::WANDER && e.r() < 0.5);
            let near = lone.map(|i| [self.birds[i].x, self.birds[i].z]);
            let s = self.free_site(feet, if lone.is_some() { 10.0 } else { f::PERCH_SPAWN_FROM }, near, e);
            match (s, lone) {
                (Some(s), Some(i)) => self.land(i, s),
                (Some(s), None) => self.spawn_perched(s, cast.perch_kind, e),
                _ => {}
            }
        }
        self.leave_wait -= dt;
        if perched > cast.perched + 1 && self.leave_wait <= 0.0 {
            self.leave_wait = 5.0;
            if let Some(i) = self.birds.iter().position(|q| q.state == bird::PERCH && q.flat_to(feet) > 25.0) {
                self.flush(i, false, e);
            }
        }
        match cast.soar_kind {
            Some(k) if soar < cast.soarers => self.spawn_soarer(feet, k, e),
            _ if soar > cast.soarers => {
                if let Some(i) = self.birds.iter().position(|q| q.state == bird::SOAR) {
                    self.leave(i, feet, e);
                }
            }
            _ => {}
        }
        if bats < cast.bats {
            self.spawn_bat(feet, e);
        } else if bats > cast.bats {
            if let Some(i) = self.birds.iter().position(|q| q.state == bird::BAT) {
                self.leave(i, feet, e);
            }
        }
        self.flock_wait -= dt;
        let flying = self.flocks.iter().filter(|f| f.mode != FlockMode::Leave).count() as u32;
        match cast.flock_kind {
            Some(k) if flying < cast.flocks && self.flock_wait <= 0.0 => {
                self.flock_wait = 20.0 + e.r() * 40.0;
                let id = self.next_id;
                let fl = Flock::new(k, feet, id, e);
                self.next_id += fl.members.len() as u32;
                self.flocks.push(fl);
            }
            _ if flying > cast.flocks => {
                if let Some(fl) = self.flocks.iter_mut().find(|q| q.mode != FlockMode::Leave) {
                    fl.leave(feet, e);
                }
            }
            _ => {}
        }
    }

    fn spawn_wanderer(&mut self, feet: [f64; 3], kind: Kind, ctx: Ctx, e: &mut Env) {
        let mut b = self.make(kind, e);
        [b.x, b.z] = e.ring_point(feet, f::WANDER_RING[0], f::WANDER_RING[1]);
        b.y = e.ground_at(b.x, b.z, feet) + e.between(f::WANDER_ALT) + if ctx.town { f::TOWN_LIFT } else { 0.0 };
        b.state = bird::WANDER;
        waypoint(&mut b, feet, ctx, e);
        b.vx = (b.tx - b.x) * 0.1;
        b.vz = (b.tz - b.z) * 0.1;
        self.birds.push(b);
    }

    fn spawn_perched(&mut self, site: u32, kind: Kind, e: &mut Env) {
        let mut b = self.make(kind, e);
        let s = self.site(Some(site)).expect("a free site");
        (b.x, b.y, b.z, b.yaw) = (s.x, s.y, s.z, s.yaw);
        (b.ang, b.spread, b.amp) = (0.0, 0.0, 0.0);
        b.state = bird::PERCH;
        b.site = Some(site);
        s.bird = Some(b.id);
        b.t = 1.0 + e.r() * 3.0;
        self.birds.push(b);
    }

    fn spawn_soarer(&mut self, feet: [f64; 3], kind: Kind, e: &mut Env) {
        let mut b = self.make(kind, e);
        [b.cx, b.cz] = e.ring_point(feet, 0.0, 40.0);
        b.rad = e.between(f::SOAR_RADIUS) * if e.r() < 0.5 { -1.0 } else { 1.0 };
        b.ang = e.r() * TAU;
        b.alt = e.between(f::SOAR_ALT) * if kind == Kind::Gull { 0.6 } else { 1.0 };
        b.ty = e.ground_at(b.cx, b.cz, feet) + b.alt;
        b.x = b.cx + b.ang.sin() * b.rad.abs();
        b.z = b.cz + b.ang.cos() * b.rad.abs();
        b.y = b.ty;
        b.state = bird::SOAR;
        b.fade = 0.0;
        b.reach = f64::INFINITY;
        self.birds.push(b);
    }

    fn spawn_bat(&mut self, feet: [f64; 3], e: &mut Env) {
        let mut b = self.make(Kind::Bat, e);
        [b.x, b.z] = e.ring_point(feet, 15.0, f::BAT_RING + 6.0);
        b.y = e.ground_at(b.x, b.z, feet) + e.between(f::BAT_ALT);
        b.state = bird::BAT;
        b.amp = 1.1;
        b.reach = f::BAT_LEAVE;
        self.birds.push(b);
    }

    /// A body heading into a wall, a tower or a hillside 1.5 s ahead climbs over it, or turns back where the rise is
    /// too steep to climb in time; it never stands under the ground, whatever streamed in under it.
    fn clear_ahead(b: &mut Creature, dt: f64, e: &Env) {
        let here = e.world.ground(b.x, b.z);
        if here.is_finite() && b.y < here + 1.0 {
            b.y = here + 1.0;
            b.vy = b.vy.max(0.0);
        }
        b.look -= dt;
        if b.look > 0.0 {
            return;
        }
        b.look = f::AVOID_EVERY;
        let (x, z) = (b.x + b.vx * 1.5, b.z + b.vz * 1.5);
        let gr = e.world.ground(x, z);
        let h = e.world.roof(x, z, b.y + 60.0).max(if gr.is_finite() { gr + 1.5 } else { f64::NEG_INFINITY });
        if !(h > b.y - 1.5) {
            return;
        }
        if h + 4.0 - b.y > hyp(&[b.vx, b.vz]) * 1.5 * 0.8 {
            // back the way it came
            b.vx = -b.vx;
            b.vz = -b.vz;
            b.tx = 2.0 * b.x - b.tx;
            b.tz = 2.0 * b.z - b.tz;
        } else {
            b.vy = b.vy.max(4.0);
            b.ty = b.ty.max(h + 4.0);
        }
    }

    fn wander(&mut self, i: usize, dt: f64, feet: [f64; 3], ctx: Ctx, e: &mut Env) {
        let b = &mut self.birds[i];
        b.t -= dt;
        if b.t <= 0.0 || hyp(&[b.tx - b.x, b.tz - b.z]) < 4.0 {
            waypoint(b, feet, ctx, e);
        }
        let big = !small(b.kind);
        beat(b, dt, if big { 1.6 } else { 0.5 }, if big { 2.0 } else { 0.3 }, e);
        Self::clear_ahead(b, dt, e);
        let speed = b.speed;
        b.steer(dt, [b.tx, b.ty, b.tz], speed, 1.4);
        b.face_velocity(dt, 3.0);
        if b.flat_to(feet) > f::WANDER_LEAVE {
            b.gone = true;
        }
    }

    /// A lone bird sent to a perch.
    fn land(&mut self, i: usize, site: u32) {
        let id = self.birds[i].id;
        let b = &mut self.birds[i];
        b.state = bird::APPROACH;
        b.site = Some(site);
        b.t = 25.0;
        if let Some(s) = self.site(Some(site)) {
            s.bird = Some(id);
        }
    }

    fn approach(&mut self, i: usize, dt: f64, feet: [f64; 3], cast: &Cast, ctx: Ctx, e: &mut Env) {
        let (id, site) = (self.birds[i].id, self.birds[i].site);
        let s = self.sites.iter().find(|s| Some(s.id) == site).cloned();
        let fr = flush_radius(&self.birds[i], cast, ctx);
        let keep = match &s {
            Some(s) if s.bird == Some(id) => {
                let b = &mut self.birds[i];
                b.t -= dt;
                b.t > 0.0 && hyp(&[s.x - feet[0], s.y - feet[1] - 1.0, s.z - feet[2]]) >= fr
            }
            _ => false,
        };
        let Some(s) = s.filter(|_| keep) else {
            if let Some(st) = self.site(site) {
                if st.bird == Some(id) {
                    st.bird = None;
                }
            }
            let b = &mut self.birds[i];
            b.site = None;
            b.state = bird::WANDER;
            waypoint(b, feet, ctx, e);
            return;
        };
        let b = &mut self.birds[i];
        let h = hyp(&[s.x - b.x, s.z - b.z]);
        if h > 5.0 {
            // the run-in: above and short of the perch, then down onto it
            let k = 3.0 / h;
            beat(b, dt, 0.8, 0.6, e);
            let speed = b.speed;
            b.steer(dt, [s.x - (s.x - b.x) * k, s.y + 2.5, s.z - (s.z - b.z) * k], speed, 2.0);
            b.face_velocity(dt, 4.0);
            return;
        }
        let d = hyp(&[h, s.y - b.y]);
        b.spread += (1.0 - b.spread) * (dt * 8.0).min(1.0);
        b.amp = 0.6;
        b.phase += dt * b.flap_hz * 1.3 * TAU;
        b.steer(dt, [s.x, s.y, s.z], (d * 1.4).clamp(1.2, 6.0), 4.0);
        b.face_velocity(dt, 5.0);
        b.pitch += (0.55 - b.pitch) * (dt * 6.0).min(1.0); // the flare
        if d < 0.3 {
            (b.x, b.y, b.z) = (s.x, s.y, s.z);
            (b.vx, b.vy, b.vz, b.bank) = (0.0, 0.0, 0.0, 0.0);
            (b.yaw, b.ang, b.state) = (s.yaw, 0.0, bird::PERCH);
            b.t = 1.0 + e.r() * 3.0;
            b.t2 = 0.0;
        }
    }

    fn perch(&mut self, i: usize, dt: f64, feet: [f64; 3], cast: &Cast, ctx: Ctx, e: &mut Env) {
        let fr = flush_radius(&self.birds[i], cast, ctx);
        let (p, site) = ([self.birds[i].x, self.birds[i].y, self.birds[i].z], self.birds[i].site);
        if hyp(&[p[0] - feet[0], p[1] - feet[1] - 1.0, p[2] - feet[2]]) < fr {
            self.flush(i, true, e);
            return;
        }
        let s = self.sites.iter().find(|s| Some(s.id) == site).cloned();
        // What it sits on is looked at once a second: a ship that sails, a town rebuilt, and the perch goes with it.
        if let Some(s) = &s {
            let b = &mut self.birds[i];
            b.look -= dt;
            if b.look <= 0.0 {
                b.look = f::PERCH_CHECK;
                if !((e.world.roof(s.x, s.z, s.y + 1.5) - s.y).abs() < 0.3) {
                    self.sites.retain(|q| q.id != s.id);
                    self.birds[i].site = None;
                    self.flush(i, false, e);
                    return;
                }
            }
        }
        let b = &mut self.birds[i];
        let (mut spread, mut y) = (0.0, s.as_ref().map_or(b.y, |s| s.y));
        if b.t2 > 0.0 {
            // a hop or a shake of the wings
            b.t2 -= dt;
            if b.held {
                y += (PI * b.t2.max(0.0) / 0.25).sin() * 0.12;
            } else {
                spread = 0.6;
            }
        } else {
            b.t -= dt;
            if b.t <= 0.0 {
                let r = e.r();
                b.t = 1.5 + e.r() * 4.0;
                // a look about stays near the way the perch faces (`ang` which of its two sides); an about-turn hops
                let face = s.as_ref().map_or(b.yaw, |s| s.yaw) + b.ang;
                if r < 0.5 {
                    b.yaw = face + (e.r() - 0.5) * 1.2;
                } else if r < 0.65 {
                    b.ang = PI - b.ang;
                    b.yaw = face + PI;
                    b.held = true;
                    b.t2 = 0.25;
                } else if r < 0.85 {
                    b.held = false;
                    b.t2 = 0.3;
                }
            }
        }
        b.y = y;
        b.spread += (spread - b.spread) * (dt * 14.0).min(1.0);
        b.amp = 0.5;
        b.phase += dt * 20.0;
        // level: tilted, its shut wingtips would dip into the roof
        b.pitch += (0.0 - b.pitch) * (dt * 6.0).min(1.0);
        b.bank = 0.0;
    }

    /// The bird on its roof leaves, and with `spread` its neighbours on the roofs go a moment after it.
    fn flush(&mut self, i: usize, spread: bool, e: &mut Env) {
        self.birds[i].state = bird::PENDING;
        self.birds[i].delay = e.r() * 0.12;
        if !spread {
            return;
        }
        let p = [self.birds[i].x, self.birds[i].y, self.birds[i].z];
        for (j, q) in self.birds.iter_mut().enumerate() {
            if j == i || q.state != bird::PERCH || hyp(&[q.x - p[0], q.y - p[1], q.z - p[2]]) > f::FLUSH_NEIGHBOUR {
                continue;
            }
            q.state = bird::PENDING;
            q.delay = e.between(f::FLUSH_DELAY);
        }
    }

    fn take_off(&mut self, i: usize, feet: [f64; 3], e: &mut Env) {
        let (id, site) = (self.birds[i].id, self.birds[i].site);
        if site.is_some() {
            let clock = self.clock;
            if let Some(s) = self.site(site) {
                if s.bird == Some(id) {
                    s.bird = None;
                    s.rest = clock + e.between(f::SITE_REST);
                }
            }
            self.birds[i].site = None;
        }
        let b = &mut self.birds[i];
        let (mut ax, mut az) = (b.x - feet[0], b.z - feet[2]);
        let l = hyp(&[ax, az]);
        if l < 0.01 {
            let a = e.r() * TAU;
            (ax, az) = (a.sin(), a.cos());
        } else {
            (ax, az) = (ax / l, az / l);
        }
        let j = (e.r() - 0.5) * 1.6;
        let (c, s) = (j.cos(), j.sin());
        (ax, az) = (ax * c - az * s, ax * s + az * c);
        b.vx = ax * 3.5;
        b.vz = az * 3.5;
        b.vy = 4.5 + e.r() * 2.0;
        b.tx = b.x + ax * 120.0;
        b.ty = b.y + 20.0 + e.r() * 15.0;
        b.tz = b.z + az * 120.0;
        (b.state, b.spread, b.amp, b.held) = (bird::FLEE, 1.0, 1.1, false);
        b.t2 = 2.0 + e.r();
        b.flap_hz *= 1.2;
    }

    /// Off and away: past `FLEE_LEAVE` it is gone.
    fn leave(&mut self, i: usize, feet: [f64; 3], e: &mut Env) {
        let (id, site) = (self.birds[i].id, self.birds[i].site);
        if let Some(s) = self.site(site) {
            if s.bird == Some(id) {
                s.bird = None;
            }
        }
        let b = &mut self.birds[i];
        b.site = None;
        let a = (b.x - feet[0]).atan2(b.z - feet[2]) + (e.r() - 0.5);
        b.tx = feet[0] + a.sin() * 160.0;
        b.tz = feet[2] + a.cos() * 160.0;
        b.ty = b.y + 25.0;
        b.state = bird::FLEE;
        b.t2 = 0.0;
    }

    fn flee(&mut self, i: usize, dt: f64, feet: [f64; 3], e: &mut Env) {
        let b = &mut self.birds[i];
        beat(b, dt, 2.0, if small(b.kind) { 0.25 } else { 1.0 }, e);
        Self::clear_ahead(b, dt, e);
        // a bird the player follows never arrives: its way goes on ahead of it
        if hyp(&[b.tx - b.x, b.tz - b.z]) < 6.0 {
            let h = hyp(&[b.vx, b.vz]);
            let h = if h == 0.0 { 1.0 } else { h };
            b.tx = b.x + (b.vx / h) * f::FLEE_ON;
            b.tz = b.z + (b.vz / h) * f::FLEE_ON;
        }
        let speed = b.speed * 1.25;
        b.steer(dt, [b.tx, b.ty, b.tz], speed, 1.1);
        b.face_velocity(dt, 3.5);
        if b.flat_to(feet) > f::FLEE_LEAVE {
            b.gone = true;
        }
    }

    fn soar(&mut self, i: usize, dt: f64, feet: [f64; 3], e: &mut Env) {
        let b = &self.birds[i];
        let away = hyp(&[b.cx - feet[0], b.cz - feet[2]]);
        if away > f::SOAR_LEAVE {
            self.leave(i, feet, e); // left behind: another rises near the player
            return;
        }
        let clock = self.clock;
        let b = &mut self.birds[i];
        let (r, v) = (b.rad.abs(), b.speed);
        let dir = if b.rad > 0.0 {
            1.0
        } else if b.rad < 0.0 {
            -1.0
        } else {
            1.0
        };
        if away > f::SOAR_DRIFT {
            let a = (feet[0] - b.cx).atan2(feet[2] - b.cz);
            b.cx += a.sin() * f::SOAR_FOLLOW * dt;
            b.cz += a.cos() * f::SOAR_FOLLOW * dt;
        }
        // its height kept over the land below
        b.ty += (e.ground_at(b.cx, b.cz, feet) + b.alt - b.ty) * (dt * 0.3).min(1.0);
        b.ang += (v / r) * dt * dir;
        let (nx, nz) = (b.cx + b.ang.sin() * r, b.cz + b.ang.cos() * r);
        let ny = b.ty + (clock * 0.15 + b.phase).sin() * 5.0;
        let step = dt.max(1e-3);
        b.vx = (nx - b.x) / step;
        b.vy = (ny - b.y) / step;
        b.vz = (nz - b.z) / step;
        (b.x, b.y, b.z) = (nx, ny, nz);
        b.face_velocity(dt, 6.0);
        b.bank = -dir * 0.35;
        // a few wingbeats now and then, the rest held out on the air
        b.t2 -= dt;
        if b.t2 <= 0.0 {
            b.held = !b.held;
            b.t2 = if b.held { 6.0 + e.r() * 8.0 } else { 1.0 + e.r() };
        }
        b.amp += (if b.held { 0.03 } else { 0.6 } - b.amp) * (dt * 4.0).min(1.0);
        b.spread = 1.0;
        if !b.held {
            b.phase += dt * b.flap_hz * TAU;
        }
    }

    fn bat(&mut self, i: usize, dt: f64, feet: [f64; 3], e: &mut Env) {
        let b = &mut self.birds[i];
        if b.flat_to(feet) > f::BAT_LEAVE {
            b.gone = true; // outrun: another comes
            return;
        }
        b.t -= dt;
        if b.t <= 0.0 {
            [b.tx, b.tz] = e.ring_point(feet, 3.0, f::BAT_RING);
            b.ty = e.ground_at(b.tx, b.tz, feet) + e.between(f::BAT_ALT);
            b.t = 0.25 + e.r() * 0.7;
        }
        Self::clear_ahead(b, dt, e);
        let speed = b.speed;
        b.steer(dt, [b.tx, b.ty, b.tz], speed, 5.0);
        b.face_velocity(dt, 9.0);
        b.phase += dt * b.flap_hz * TAU;
        b.spread = 1.0;
    }

    /// Startled where the player struck or cast: the roofs within `radius` empty, the flocks there take off.
    pub fn scare(&mut self, at: [f64; 3], radius: f64, e: &mut Env) {
        for i in 0..self.birds.len() {
            let b = &self.birds[i];
            if b.state == bird::PERCH && hyp(&[b.x - at[0], b.y - at[1], b.z - at[2]]) < radius {
                self.flush(i, false, e);
            }
        }
        for fl in &mut self.flocks {
            if fl.mode == FlockMode::Ground && fl.near(at, radius) {
                fl.take_off(at, e);
            }
        }
    }

    /// The floating origin moved the scene by `o`.
    pub fn offset(&mut self, o: [f64; 3]) {
        self.birds.iter_mut().for_each(|b| b.offset(o));
        self.flocks.iter_mut().for_each(|f| f.offset(o));
        for s in &mut self.sites {
            s.x += o[0];
            s.y += o[1];
            s.z += o[2];
        }
        // the host's boxes are read again in the new frame; `town` holds till then
        self.boxes.clear();
        self.boxes_at = f64::NEG_INFINITY;
    }

    pub fn clear(&mut self) {
        let next_id = self.next_id;
        *self = Flight { next_id, ..Flight::default() };
    }
}

/// A lone bird's next point: on ahead of it while it is near the player, back toward them once it strays.
fn waypoint(b: &mut Creature, feet: [f64; 3], ctx: Ctx, e: &mut Env) {
    let away = b.flat_to(feet);
    if away > 50.0 || e.r() < 0.3 {
        [b.tx, b.tz] = e.ring_point(feet, 10.0, 55.0);
    } else {
        let a = b.yaw + (e.r() - 0.5) * 2.0;
        let r = 15.0 + e.r() * 20.0;
        b.tx = b.x + a.sin() * r;
        b.tz = b.z + a.cos() * r;
    }
    b.ty = e.ground_at(b.tx, b.tz, feet) + e.between(f::WANDER_ALT) + if ctx.town { f::TOWN_LIFT } else { 0.0 };
    b.t = 4.0 + e.r() * 6.0;
}

/// The beat: small birds bound (a burst of wingbeats, then wings shut); big ones flap and hold their wings to glide.
fn beat(b: &mut Creature, dt: f64, flap_for: f64, glide_for: f64, e: &mut Env) {
    b.t2 -= dt;
    if b.t2 <= 0.0 {
        b.held = !b.held;
        b.t2 = if b.held { glide_for } else { flap_for } * (0.6 + e.r() * 0.8);
    }
    let sm = small(b.kind);
    let spread = if b.held && sm { 0.15 } else { 1.0 };
    let amp = if b.held {
        if sm {
            0.4
        } else {
            0.04
        }
    } else {
        0.95
    };
    b.spread += (spread - b.spread) * (dt * 12.0).min(1.0);
    b.amp += (amp - b.amp) * (dt * 6.0).min(1.0);
    if !b.held || sm {
        b.phase += dt * b.flap_hz * TAU;
    } else {
        // the wings eased level (JS Math.round: halves up)
        b.phase += (((b.phase / TAU) + 0.5).floor() * TAU + 0.3 - b.phase) * (dt * 3.0).min(1.0);
    }
}

/// src/systems/ambientLife/ambientFlight.js Flock: scattered birds that gather on an anchor that wanders the sky, come down to feed, and
/// burst up when startled. A member's `state` is 0 flying, 2 on the ground, 3 about to take off.
#[derive(Clone, Debug)]
pub struct Flock {
    pub kind: Kind,
    pub gone: bool,
    pub mode: FlockMode,
    age: f64,
    life: f64,
    formed: f64,
    t: f64,
    ground_for: f64,
    landed: f64,
    /// The anchor, and where it heads.
    pub anchor: [f64; 3],
    goal: [f64; 3],
    pub members: Vec<Creature>,
}

impl Flock {
    fn new(kind: Kind, feet: [f64; 3], first_id: u32, e: &mut Env) -> Self {
        let size = kind.flock_size().map_or([10.0, 20.0], |s| s.map(f64::from));
        let n = (size[0] + (size[1] - size[0]) * e.r() + 0.5).floor() as u32;
        let life = e.between(f::FLOCK_LIFE);
        let p = e.ring_point(feet, f::FLOCK_RING[0], f::FLOCK_RING[1]);
        let ay = e.ground_at(p[0], p[1], feet) + e.between(f::FLOCK_ALT);
        let anchor = [p[0], ay, p[1]];
        let speed = wide(kind.look().speed);
        let mut members = Vec::with_capacity(n as usize);
        for i in 0..n {
            let mut b = Creature::new(kind, first_id + 1 + i, e);
            let a = e.r() * TAU;
            let r = f::FLOCK_SCATTER * e.r().sqrt();
            b.x = anchor[0] + a.sin() * r;
            b.z = anchor[2] + a.cos() * r;
            b.y = anchor[1] + (e.r() - 0.5) * 16.0;
            let h = e.r() * TAU;
            b.vx = h.sin() * speed;
            b.vz = h.cos() * speed;
            (b.state, b.fade, b.reach) = (0, 0.0, f::FLOCK_LEAVE);
            members.push(b);
        }
        let mut fl = Flock {
            kind,
            gone: false,
            mode: FlockMode::Sky,
            age: 0.0,
            life,
            formed: 0.0,
            t: 0.0,
            ground_for: 0.0,
            landed: f64::NEG_INFINITY,
            anchor,
            goal: anchor,
            members,
        };
        fl.retarget(feet, e);
        fl
    }

    fn retarget(&mut self, feet: [f64; 3], e: &mut Env) {
        self.t = 5.0 + e.r() * 5.0;
        let xz = if e.r() < 0.25 {
            // a wheel: across to the far side of the player
            let a = (feet[0] - self.anchor[0]).atan2(feet[2] - self.anchor[2]);
            let r = 40.0 + e.r() * 40.0;
            [feet[0] + a.sin() * r, feet[2] + a.cos() * r]
        } else {
            e.ring_point(feet, 30.0, 90.0)
        };
        self.goal = [xz[0], e.ground_at(xz[0], xz[1], feet) + e.between(f::FLOCK_ALT), xz[1]];
    }

    /// Open ground to feed on, not too near the player (four tries).
    fn feeding_ground(feet: [f64; 3], e: &mut Env) -> Option<[f64; 3]> {
        for _ in 0..4 {
            let xz = e.ring_point(feet, f::FLOCK_LAND_RING[0], f::FLOCK_LAND_RING[1]);
            let gr = e.open(xz[0], xz[1], 40.0);
            if gr.is_finite() {
                return Some([xz[0], gr, xz[1]]);
            }
        }
        None
    }

    fn near(&self, at: [f64; 3], r: f64) -> bool {
        self.members.iter().any(|b| hyp(&[b.x - at[0], b.y - at[1], b.z - at[2]]) < r)
    }

    fn leave(&mut self, feet: [f64; 3], e: &mut Env) {
        let a = (self.anchor[0] - feet[0]).atan2(self.anchor[2] - feet[2]);
        if matches!(self.mode, FlockMode::Ground | FlockMode::Land) {
            self.take_off(feet, e);
        }
        self.mode = FlockMode::Leave;
        self.goal = [feet[0] + a.sin() * 400.0, self.anchor[1] + 40.0, feet[2] + a.cos() * 400.0];
    }

    /// Up all at once, the nearest to the player first, away from them.
    fn take_off(&mut self, feet: [f64; 3], e: &mut Env) {
        let near = self.members.iter().fold(f64::INFINITY, |m, b| m.min(b.flat_to(feet)));
        for b in &mut self.members {
            if b.state == 0 {
                continue;
            }
            b.state = 3;
            b.delay = e.r() * 0.35 + (b.flat_to(feet) - near) * 0.03;
        }
        let a = (self.anchor[0] - feet[0]).atan2(self.anchor[2] - feet[2]);
        self.goal = [self.anchor[0] + a.sin() * 40.0, self.anchor[1] + 25.0, self.anchor[2] + a.cos() * 40.0];
        self.mode = FlockMode::Sky;
        self.t = 6.0;
        self.formed = self.formed.min(0.3 * f::FLOCK_FORM);
        self.landed = self.age;
    }

    fn step(&mut self, dt: f64, feet: [f64; 3], ctx: Ctx, e: &mut Env) {
        let n = self.members.len();
        self.age += dt;
        self.formed += dt;
        if self.mode != FlockMode::Leave && self.age > self.life {
            self.leave(feet, e);
        }
        if self.mode == FlockMode::Sky {
            self.t -= dt;
            if self.t <= 0.0 {
                let spot = if self.formed > f::FLOCK_FORM && self.age - self.landed > 30.0 && e.r() < 0.3 {
                    Self::feeding_ground(feet, e)
                } else {
                    None
                };
                if let Some(spot) = spot {
                    self.mode = FlockMode::Land;
                    self.anchor = spot;
                    self.t = 25.0;
                    for b in &mut self.members {
                        // each its own patch of open ground, or the spot itself
                        let a = e.r() * TAU;
                        let r = 1.0 + e.r() * 5.0;
                        let (x, z) = (spot[0] + a.sin() * r, spot[2] + a.cos() * r);
                        let gr = e.open(x, z, 40.0);
                        (b.tx, b.ty, b.tz) = if gr.is_finite() { (x, gr, z) } else { (spot[0], spot[1], spot[2]) };
                    }
                } else {
                    self.retarget(feet, e);
                }
            }
        }
        if matches!(self.mode, FlockMode::Sky | FlockMode::Leave) {
            let dv = [0, 1, 2].map(|k| self.goal[k] - self.anchor[k]);
            let d = hyp(&dv);
            if d > 0.5 {
                let k = d.min(if self.mode == FlockMode::Leave { 12.0 } else { 9.0 } * dt) / d;
                (0..3).for_each(|j| self.anchor[j] += dv[j] * k);
            }
        }
        // the flying members' centre
        let (mut c, mut cn) = ([0.0f64; 3], 0usize);
        for b in self.members.iter().filter(|b| b.state == 0) {
            c[0] += b.x;
            c[1] += b.y;
            c[2] += b.z;
            cn += 1;
        }
        if cn > 0 {
            c = c.map(|v| v / cn as f64);
        }
        let floor =
            if cn > 0 { e.ground_at(c[0], c[2], feet) } else { e.ground_at(self.anchor[0], self.anchor[2], feet) }
                + 8.0;
        let coh = (0.1 + self.formed / f::FLOCK_FORM).min(1.0);
        let (mut grounded, mut startled) = (0usize, false);
        let startle = f::FLOCK_STARTLE * if ctx.fast { f::FAST_FLUSH } else { 1.0 };
        for i in 0..n {
            let b = &mut self.members[i];
            b.fade = (b.fade + dt / 1.5).min(1.0);
            if b.state == 0 {
                self.fly(i, dt, c, coh, floor, e);
            } else if b.state == 2 {
                grounded += 1;
                let age = self.age;
                feed(b, dt, age, e);
            } else if b.state == 3 {
                b.delay -= dt;
                if b.delay <= 0.0 {
                    let a = (b.x - feet[0]).atan2(b.z - feet[2]) + (e.r() - 0.5);
                    b.vx = a.sin() * 3.0;
                    b.vz = a.cos() * 3.0;
                    b.vy = 5.0 + e.r() * 2.0;
                    b.state = 0;
                    b.spread = 1.0;
                }
            }
            let b = &self.members[i];
            if b.state == 2 && b.flat_to(feet) < startle {
                startled = true;
            }
        }
        if self.mode == FlockMode::Land {
            self.t -= dt;
            if grounded == n || self.t <= 0.0 {
                self.mode = FlockMode::Ground;
                self.ground_for = e.between(f::FLOCK_GROUND_FOR);
            }
        } else if self.mode == FlockMode::Ground {
            self.ground_for -= dt;
            if self.ground_for <= 0.0 || grounded == 0 {
                self.take_off(feet, e);
            }
        }
        if startled && matches!(self.mode, FlockMode::Ground | FlockMode::Land) {
            self.take_off(feet, e);
        }
        if self.mode == FlockMode::Leave
            && hyp(&[self.anchor[0] - feet[0], self.anchor[2] - feet[2]]) > f::FLOCK_LEAVE
            && (cn == 0 || hyp(&[c[0] - feet[0], c[2] - feet[2]]) > f::FLOCK_LEAVE)
        {
            self.gone = true;
        }
    }

    /// Separation, alignment, cohesion and the anchor's pull (Reynolds' boids), held over the ground.
    fn fly(&mut self, i: usize, dt: f64, c: [f64; 3], coh: f64, floor: f64, e: &mut Env) {
        let (mut s, mut al, mut an) = ([0.0f64; 3], [0.0f64; 3], 0u32);
        {
            let b = &self.members[i];
            for (j, q) in self.members.iter().enumerate() {
                if j == i || q.state != 0 {
                    continue;
                }
                let d = [b.x - q.x, b.y - q.y, b.z - q.z];
                let d2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                if d2 < 3.2 {
                    let w = 1.0 / (d2 + 0.05);
                    (0..3).for_each(|k| s[k] += d[k] * w);
                }
                if d2 < 64.0 {
                    al[0] += q.vx;
                    al[1] += q.vy;
                    al[2] += q.vz;
                    an += 1;
                }
            }
        }
        let landing = matches!(self.mode, FlockMode::Land | FlockMode::Ground);
        let anchor = self.anchor;
        let b = &mut self.members[i];
        let speed = b.speed;
        // the anchor: the sky's wandering point, or each bird's own patch of the ground on the way down
        let to = if landing { [b.tx, b.ty, b.tz] } else { anchor };
        let gv = [to[0] - b.x, to[1] - b.y, to[2] - b.z];
        let gl = hyp(&gv);
        let gl = if gl == 0.0 { 1.0 } else { gl };
        b.spread = 1.0;
        b.amp = 0.9;
        b.phase += dt * b.flap_hz * TAU;
        if landing {
            // the way down is each bird's own: straight at its patch, slowing as it nears, kept off its neighbours
            let want = (gl * 1.1).min(speed).max(1.2);
            let ease = (dt * 3.0).min(1.0);
            b.vx += ((gv[0] / gl) * want + s[0] * 0.4 - b.vx) * ease;
            b.vy += ((gv[1] / gl) * want - b.vy) * ease;
            b.vz += ((gv[2] / gl) * want + s[2] * 0.4 - b.vz) * ease;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.z += b.vz * dt;
            b.face_velocity(dt, 6.0);
            b.pitch += (0.4 - b.pitch) * (dt * 4.0).min(1.0);
            if gl < 0.6 {
                (b.x, b.y, b.z) = (b.tx, b.ty, b.tz);
                (b.vx, b.vy, b.vz) = (0.0, 0.0, 0.0);
                b.state = 2;
                b.t = e.r() * 2.0;
                b.bank = 0.0;
            }
            return;
        }
        let pull = 4.0 * (gl / 15.0).min(1.0);
        let mut u = [0.0f64; 3];
        let v = [b.vx, b.vy, b.vz];
        if an > 0 {
            (0..3).for_each(|k| u[k] += (al[k] / an as f64 - v[k]) * 0.9);
        }
        let tv = [c[0] - b.x, c[1] - b.y, c[2] - b.z];
        let tl = hyp(&tv);
        let tl = if tl == 0.0 { 1.0 } else { tl };
        (0..3).for_each(|k| u[k] += (tv[k] / tl) * coh * 3.0);
        (0..3).for_each(|k| u[k] += (gv[k] / gl) * pull);
        (0..3).for_each(|k| u[k] += s[k] * 1.4);
        if b.y < floor {
            u[1] += (floor - b.y) * 0.8;
        }
        let ease = (dt * 2.2).min(1.0);
        b.vx += u[0] * ease;
        b.vy += u[1] * ease;
        b.vz += u[2] * ease;
        let sp = hyp(&[b.vx, b.vy, b.vz]);
        let sp = if sp == 0.0 { 1.0 } else { sp };
        let want = sp.min(speed * 1.35).max(speed * 0.65);
        b.vx *= want / sp;
        b.vy *= want / sp;
        b.vz *= want / sp;
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.z += b.vz * dt;
        b.face_velocity(dt, 5.0);
    }

    fn offset(&mut self, o: [f64; 3]) {
        self.members.iter_mut().for_each(|b| b.offset(o));
        (0..3).for_each(|k| {
            self.anchor[k] += o[k];
            self.goal[k] += o[k];
        });
    }
}

/// A flock's bird on the ground: a hop now and then, and pecks.
fn feed(b: &mut Creature, dt: f64, age: f64, e: &mut Env) {
    b.spread += (0.0 - b.spread) * (dt * 10.0).min(1.0);
    b.amp = 0.4;
    b.phase += dt * 12.0;
    b.t -= dt;
    if b.t <= 0.0 {
        b.t = 0.6 + e.r() * 2.0;
        b.t2 = 0.25;
        b.yaw += (e.r() - 0.5) * 2.4;
        let (x, z) = (b.x + b.yaw.sin() * 0.4, b.z + b.yaw.cos() * 0.4);
        let gr = e.open(x, z, 40.0);
        if gr.is_finite() {
            (b.tx, b.tz, b.ty) = (x, z, gr);
        } else {
            (b.tx, b.tz) = (b.x, b.z);
        }
    }
    if b.t2 > 0.0 {
        let k = (dt / b.t2).min(1.0);
        b.t2 -= dt;
        b.x += (b.tx - b.x) * k;
        b.z += (b.tz - b.z) * k;
        b.y = b.ty + (PI * b.t2.max(0.0) / 0.25).sin() * 0.1;
        b.pitch = 0.1;
    } else {
        b.pitch = if (age * 7.0 + b.phase).sin() > 0.6 { -0.6 } else { 0.05 }; // a peck
    }
}

/// src/systems/ambientLife/ambientGround.js Ground: runners that sit still, dart and bolt; butterflies by day, fireflies at night. Nothing
/// stands on water, under a roof or on a slope too steep to keep to.
#[derive(Clone, Debug, Default)]
pub struct Ground {
    pub runners: Vec<Creature>,
    pub butterflies: Vec<Creature>,
    pub fireflies: Vec<Creature>,
    clock: f64,
    next_id: u32,
}

impl Ground {
    /// Ground a runner may stand on: open, and not too steep. Its height, or NaN.
    fn standable(x: f64, z: f64, e: &Env) -> f64 {
        let gr = e.open(x, z, 25.0);
        if !gr.is_finite() {
            return f64::NAN;
        }
        let w = e.world;
        if (w.ground(x + 0.4, z) - gr).abs() > g::SLOPE || (w.ground(x, z + 0.4) - gr).abs() > g::SLOPE {
            f64::NAN
        } else {
            gr
        }
    }

    /// A frame. `ctx.fast` the player is running.
    pub fn step(&mut self, dt: f64, feet: [f64; 3], cast: &Cast, ctx: Ctx, e: &mut Env) {
        self.clock += dt;
        self.keep(feet, cast, e);
        for b in &mut self.runners {
            Self::run(b, dt, feet, ctx, e);
        }
        let clock = self.clock;
        for b in &mut self.butterflies {
            Self::flutter(b, dt, feet, clock, e);
        }
        for b in &mut self.fireflies {
            Self::drift(b, dt, feet, e);
        }
        for list in [&mut self.runners, &mut self.butterflies, &mut self.fireflies] {
            list.retain(|b| !b.gone);
        }
    }

    /// One arrival a group a frame toward the cast; past it, the furthest goes.
    fn keep(&mut self, feet: [f64; 3], cast: &Cast, e: &mut Env) {
        let live = self.runners.iter().filter(|b| b.state != runner::BURROW).count() as u32;
        if live < cast.runners {
            let xz = e.ring_point(feet, g::RUNNER_RING[0], g::RUNNER_RING[1]);
            let gr = Self::standable(xz[0], xz[1], e);
            if gr.is_finite() {
                self.next_id += 1;
                let mut b = Creature::new(cast.runner_kind, self.next_id, e);
                (b.x, b.z, b.y) = (xz[0], xz[1], gr);
                b.state = runner::IDLE;
                b.t = e.between(g::IDLE);
                b.fade = 0.0;
                b.reach = g::RUNNER_LEAVE;
                self.runners.push(b);
            }
        } else if live > cast.runners {
            if let Some(b) = farthest(&mut self.runners, feet) {
                b.state = runner::BURROW;
            }
        }
        if (self.butterflies.len() as u32) < cast.butterflies {
            self.spawn_flier(Kind::Butterfly, feet, g::BUTTERFLY_RING, g::BUTTERFLY_ALT, g::BUTTERFLY_LEAVE, e);
        } else if self.butterflies.len() as u32 > cast.butterflies {
            if let Some(b) = farthest(&mut self.butterflies, feet) {
                b.gone = true;
            }
        }
        if (self.fireflies.len() as u32) < cast.fireflies {
            self.spawn_flier(Kind::Firefly, feet, g::FIREFLY_RING, g::FIREFLY_ALT, g::FIREFLY_LEAVE, e);
        } else if self.fireflies.len() as u32 > cast.fireflies {
            if let Some(b) = farthest(&mut self.fireflies, feet) {
                b.gone = true;
            }
        }
    }

    fn spawn_flier(&mut self, kind: Kind, feet: [f64; 3], ring: [f64; 2], alt: [f64; 2], reach: f64, e: &mut Env) {
        let xz = e.ring_point(feet, ring[0], ring[1]);
        let gr = e.open(xz[0], xz[1], 25.0);
        if !gr.is_finite() {
            return;
        }
        self.next_id += 1;
        let mut b = Creature::new(kind, self.next_id, e);
        (b.x, b.cx, b.z, b.cz) = (xz[0], xz[0], xz[1], xz[1]);
        b.y = gr + e.between(alt);
        b.fade = 0.0;
        b.reach = reach;
        // a firefly's blink: its period, and where in it
        b.rad = 2.0 + e.r() * 4.0;
        b.t2 = e.r() * 5.0;
        if kind == Kind::Butterfly {
            self.butterflies.push(b);
        } else {
            self.fireflies.push(b);
        }
    }

    /// A point `r` metres from the runner along `a` it may run to, turning up to two eighths either way.
    fn run_to(b: &mut Creature, a: f64, r: f64, e: &Env) -> bool {
        for turn in [0.0, 0.8, -0.8, 1.6, -1.6] {
            let (x, z) = (b.x + (a + turn).sin() * r, b.z + (a + turn).cos() * r);
            let gr = Self::standable(x, z, e);
            if !gr.is_finite() || !Self::standable((x + b.x) / 2.0, (z + b.z) / 2.0, e).is_finite() {
                continue;
            }
            (b.tx, b.tz, b.ty) = (x, z, gr);
            return true;
        }
        false
    }

    fn run(b: &mut Creature, dt: f64, feet: [f64; 3], ctx: Ctx, e: &mut Env) {
        let d = b.flat_to(feet);
        b.fade = if b.state == runner::BURROW {
            (b.fade - dt / g::BURROW).max(0.0)
        } else {
            (b.fade + dt / g::FADE_IN).min(1.0)
        };
        if b.state == runner::BURROW {
            if b.fade <= 0.0 {
                b.gone = true;
            }
            return;
        }
        if d > g::RUNNER_LEAVE {
            b.gone = true;
            return;
        }
        let away = (b.x - feet[0]).atan2(b.z - feet[2]);
        if b.state != runner::FLEE && d < b.flush * if ctx.fast { 1.6 } else { 1.0 } && feet[1] - b.y < 3.0 {
            let a = away + (e.r() - 0.5) * 0.6;
            let r = e.between(g::FLEE_RUN);
            if Self::run_to(b, a, r, e) {
                b.state = runner::FLEE;
                b.t = 4.0;
            } else {
                b.state = runner::BURROW; // cornered: it slips into a crack
                return;
            }
        }
        if b.state == runner::IDLE {
            b.amp = 0.0;
            b.t -= dt;
            if b.t <= 0.0 {
                // near the player a dart leads away from them
                let a = if d < 10.0 { away + (e.r() - 0.5) * 2.0 } else { e.r() * TAU };
                let r = e.between(g::DART);
                if Self::run_to(b, a, r, e) {
                    b.state = runner::DART;
                    b.t = 3.0;
                } else {
                    b.t = e.between(g::IDLE);
                }
            } else if e.r() < dt * 0.8 {
                b.yaw += (e.r() - 0.5) * 0.8; // a sniff about
            }
            return;
        }
        let speed = b.speed * if b.state == runner::FLEE { 1.6 } else { 1.0 };
        let (dx, dz) = (b.tx - b.x, b.tz - b.z);
        let l = hyp(&[dx, dz]);
        let ended = l < 0.15 || {
            b.t -= dt;
            b.t <= 0.0
        };
        if ended {
            b.state = runner::IDLE;
            b.t = e.between(g::IDLE);
            b.amp = 0.0;
            if d < b.flush * 1.4 && e.r() < 0.5 {
                b.state = runner::BURROW;
            }
            return;
        }
        let s = l.min(speed * dt);
        b.x += (dx / l) * s;
        b.z += (dz / l) * s;
        let gr = e.world.ground(b.x, b.z);
        if gr.is_finite() {
            b.y = gr;
        }
        // a crab goes sideways
        let side = if b.kind.look().b[3] != 0.0 { PI / 2.0 } else { 0.0 };
        b.yaw = heading_toward(b.yaw, dx.atan2(dz) + side, 14.0 * dt);
        b.phase += dt * speed * 14.0;
        b.amp = 1.0;
    }

    /// A flier's way for the next `for_s` seconds, looked at where it ends (and a metre on): over no roof and no
    /// water, or it turns back to the patch it came from; there it holds still.
    fn keep_open(b: &mut Creature, for_s: f64, e: &Env) {
        let s = for_s + 1.0 / hyp(&[b.vx, b.vz]).max(0.2);
        if e.open(b.x + b.vx * s, b.z + b.vz * s, 25.0).is_finite() {
            return;
        }
        let (dx, dz) = (b.cx - b.x, b.cz - b.z);
        let (l, v) = (hyp(&[dx, dz]), hyp(&[b.vx, b.vz]));
        if l > 0.05 {
            b.vx = (dx / l) * v;
            b.vz = (dz / l) * v;
        } else {
            b.vx = 0.0;
            b.vz = 0.0;
        }
    }

    fn flutter(b: &mut Creature, dt: f64, feet: [f64; 3], clock: f64, e: &mut Env) {
        b.fade = (b.fade + dt).min(1.0);
        if b.flat_to(feet) > g::BUTTERFLY_LEAVE {
            b.gone = true;
            return;
        }
        b.t -= dt;
        if b.t <= 0.0 {
            b.t = 0.25 + e.r() * 0.55;
            let mut a = e.r() * TAU;
            if hyp(&[b.x - b.cx, b.z - b.cz]) > g::BUTTERFLY_HOME {
                a = (b.cx - b.x).atan2(b.cz - b.z) + (e.r() - 0.5);
            }
            if b.flat_to(feet) < 1.2 {
                a = (b.x - feet[0]).atan2(b.z - feet[2]);
            }
            let v = 0.6 + e.r();
            b.vx = a.sin() * v;
            b.vz = a.cos() * v;
            b.vy = (e.r() - 0.45) * 1.2;
            let t = b.t;
            Self::keep_open(b, t, e);
        }
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.z += b.vz * dt;
        let gr = e.world.ground(b.x, b.z);
        if gr.is_finite() {
            if b.y < gr + 0.25 {
                b.y = gr + 0.25;
                b.vy = b.vy.abs();
            } else if b.y > gr + 2.6 {
                b.vy = -b.vy.abs();
            }
        }
        b.yaw = heading_toward(b.yaw, b.vx.atan2(b.vz), 8.0 * dt);
        b.pitch = 0.2;
        b.bank = 0.0;
        b.phase += dt * b.flap_hz * TAU * (0.6 + 0.8 * (clock * 3.0 + b.cx).sin().abs());
        b.spread = 1.0;
        b.amp = 1.2;
    }

    fn drift(b: &mut Creature, dt: f64, feet: [f64; 3], e: &mut Env) {
        b.fade = (b.fade + dt).min(1.0);
        if b.flat_to(feet) > g::FIREFLY_LEAVE {
            b.gone = true;
            return;
        }
        b.t -= dt;
        if b.t <= 0.0 {
            b.t = 1.0 + e.r() * 2.0;
            let a = e.r() * TAU;
            let v = 0.2 + e.r() * 0.3;
            b.vx = a.sin() * v;
            b.vz = a.cos() * v;
            b.vy = (e.r() - 0.5) * 0.3;
            let t = b.t;
            Self::keep_open(b, t, e);
        }
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.z += b.vz * dt;
        let gr = e.world.ground(b.x, b.z);
        if gr.is_finite() {
            b.y = (gr + 0.25).max((gr + 3.0).min(b.y));
        }
        // a blink: dark most of its period, then a swell and a fade
        b.t2 = (b.t2 + dt) % b.rad;
        let u = b.t2 / (b.rad * 0.3).min(1.2);
        b.glow = if u < 1.0 { (PI * u).sin() * b.fade } else { 0.0 };
    }

    /// Startled where the player struck or cast: the runners within `radius` bolt.
    pub fn scare(&mut self, at: [f64; 3], radius: f64, e: &mut Env) {
        for b in &mut self.runners {
            if b.state == runner::BURROW || hyp(&[b.x - at[0], b.z - at[2]]) > radius {
                continue;
            }
            let a = (b.x - at[0]).atan2(b.z - at[2]);
            let r = e.between(g::FLEE_RUN);
            if Self::run_to(b, a, r, e) {
                b.state = runner::FLEE;
                b.t = 4.0;
            }
        }
    }

    pub fn offset(&mut self, o: [f64; 3]) {
        for list in [&mut self.runners, &mut self.butterflies, &mut self.fireflies] {
            list.iter_mut().for_each(|b| b.offset(o));
        }
    }

    pub fn clear(&mut self) {
        self.runners.clear();
        self.butterflies.clear();
        self.fireflies.clear();
    }
}

/// The farthest of `list` from the player that is neither gone nor already slipping away.
fn farthest(list: &mut [Creature], feet: [f64; 3]) -> Option<&mut Creature> {
    let (mut best, mut bd) = (None, -1.0);
    for (i, b) in list.iter().enumerate() {
        if b.gone || b.state == runner::BURROW {
            continue; // insects never burrow: their state stays 0
        }
        let d = b.flat_to(feet);
        if d > bd {
            bd = d;
            best = Some(i);
        }
    }
    best.map(move |i| &mut list[i])
}

/// src/systems/ambientLife/ambientLife.js AmbientLife: the creatures round the player, run a frame at a time.
#[derive(Clone, Debug)]
pub struct AmbientLife {
    pub flight: Flight,
    pub ground: Ground,
    last: Option<[f64; 3]>,
    speed: f64,
    coast_at: f64,
    /// Water near the player (looked for on built ground only).
    pub coast: bool,
    clock: f64,
}

impl Default for AmbientLife {
    fn default() -> Self {
        AmbientLife {
            flight: Flight::default(),
            ground: Ground::default(),
            last: None,
            speed: 0.0,
            coast_at: f64::NEG_INFINITY,
            coast: false,
            clock: 0.0,
        }
    }
}

impl AmbientLife {
    /// Buildings stand round the player.
    pub fn town(&self) -> bool {
        self.flight.town
    }

    /// The buildings and the water round the player, each read when due: the host calls it before the cast, so a
    /// town and a coast are known on the frame that needs them.
    pub fn survey(&mut self, feet: [f64; 3], e: &Env) {
        self.flight.survey(feet, e);
        self.look_for_coast(feet, e);
    }

    /// Water near the player: a point counts only on built ground, so a pixel still streaming is no coast.
    fn look_for_coast(&mut self, feet: [f64; 3], e: &Env) {
        if self.clock - self.coast_at < AL_COAST_EVERY {
            return;
        }
        self.coast_at = self.clock;
        self.coast = false;
        for r in AL_COAST_RINGS {
            for k in 0..8 {
                if self.coast {
                    break;
                }
                let a = (k as f64 / 8.0) * TAU;
                let (x, z) = (feet[0] + a.sin() * r, feet[2] + a.cos() * r);
                self.coast = e.world.ground(x, z).is_finite() && e.world.wet(x, z);
            }
        }
    }

    /// A frame: `dt` the game's seconds, `feet` the player's, `cast` who stands.
    pub fn step(&mut self, dt: f64, feet: [f64; 3], cast: &Cast, e: &mut Env) {
        let raw = if dt.is_nan() { 0.0 } else { dt.max(0.0) };
        let d = raw.min(0.1);
        if let Some(last) = self.last {
            let moved = hyp(&[feet[0] - last[0], feet[1] - last[1], feet[2] - last[2]]);
            // the speed on the frame's own time: a long frame is not a sprint, past a gallop it was set down
            if moved > AL_JUMP_M {
                self.clear();
            } else if raw > 0.0 && moved / raw < AL_RUN_MAX {
                self.speed += (moved / raw - self.speed) * (raw * 4.0).min(1.0);
            }
        }
        self.last = Some(feet);
        if d <= 0.0 {
            return;
        }
        self.clock += d;
        self.survey(feet, e);
        let ctx = Ctx { fast: self.speed > AL_FAST, town: self.town() };
        self.flight.step(d, feet, cast, ctx, e);
        self.ground.step(d, feet, cast, ctx, e);
    }

    /// Every creature's instance: the bodies first, then the fireflies' lights; each faded toward its reach. Answers
    /// the instances and how many of them are solid (the rest glow).
    pub fn write(&self) -> (Vec<[f32; AL_INSTANCE_FLOATS]>, usize) {
        let feet = self.last.unwrap_or([0.0; 3]);
        let mut out = Vec::new();
        put(&self.flight.birds, &mut out, feet, false);
        for fl in &self.flight.flocks {
            put(&fl.members, &mut out, feet, false);
        }
        put(&self.ground.runners, &mut out, feet, false);
        put(&self.ground.butterflies, &mut out, feet, false);
        let solid = out.len();
        put(&self.ground.fireflies, &mut out, feet, true);
        (out, solid)
    }

    /// The player struck, shot or cast at `at`: what is near enough takes fright.
    pub fn scare(&mut self, at: [f64; 3], radius: f64, e: &mut Env) {
        self.flight.scare(at, radius, e);
        self.ground.scare(at, radius * 0.6, e);
    }

    /// The floating origin moved the scene by `o`: every creature stands where it was on the land.
    pub fn offset(&mut self, o: [f64; 3]) {
        self.flight.offset(o);
        self.ground.offset(o);
        if let Some(l) = &mut self.last {
            (0..3).for_each(|k| l[k] += o[k]);
        }
    }

    pub fn clear(&mut self) {
        self.flight.clear();
        self.ground.clear();
        self.last = None;
        self.speed = 0.0;
        self.coast_at = f64::NEG_INFINITY;
        self.coast = false;
    }

    /// How many stand.
    pub fn live(&self) -> usize {
        self.flight.birds.len()
            + self.ground.runners.len()
            + self.ground.butterflies.len()
            + self.ground.fireflies.len()
            + self.flight.flocks.iter().map(|f| f.members.len()).sum::<usize>()
    }
}

/// `list`'s showing bodies into `out` (a light only while it glows), up to the pass's cap.
fn put(list: &[Creature], out: &mut Vec<[f32; AL_INSTANCE_FLOATS]>, feet: [f64; 3], lights: bool) {
    for b in list {
        if out.len() >= AL_MAX_INSTANCES {
            return;
        }
        if b.gone || !(b.fade > 0.0) || (lights && !(b.glow > 0.01 && b.kind.look().shape == Shape::Glow)) {
            continue;
        }
        let share = reach_share(b.reach, b.flat_to(feet));
        if share > 0.0 {
            out.push(write_body(&b.body(), share));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ambient::NO_CAST;

    /// The test world: a gentle slope, the sea east of x = 120, three gabled buildings.
    struct World;
    const BOXES: [Aabb; 3] = [
        Aabb { min: [10.0, 0.0, 10.0], max: [30.0, 11.0, 30.0] },
        Aabb { min: [-40.0, 0.0, 5.0], max: [-20.0, 9.0, 25.0] },
        Aabb { min: [5.0, 0.0, -40.0], max: [25.0, 10.0, -20.0] },
    ];
    impl AmbientWorld for World {
        fn ground(&self, x: f64, z: f64) -> f64 {
            if x.abs() < 300.0 && z.abs() < 300.0 {
                0.05 * x + 0.03 * z
            } else {
                f64::NEG_INFINITY
            }
        }
        fn wet(&self, x: f64, _z: f64) -> bool {
            x > 120.0
        }
        fn roof(&self, x: f64, z: f64, top: f64) -> f64 {
            let mut h = f64::NEG_INFINITY;
            for b in BOXES {
                if x < b.min[0] || x > b.max[0] || z < b.min[2] || z > b.max[2] {
                    continue;
                }
                let y = b.max[1] - 0.3 * (z - (b.min[2] + b.max[2]) / 2.0).abs();
                if y <= top && y > h {
                    h = y;
                }
            }
            h
        }
        fn boxes(&self) -> Vec<Aabb> {
            BOXES.to_vec()
        }
    }

    /// Runs the JS's own run (a Park-Miller source from 12345, the player walking east at 1.2 m/s) for `n` frames.
    fn run(n: usize) -> AmbientLife {
        let mut s = 12345.0f64;
        let mut random = move || {
            s = (s * 16807.0) % 2147483647.0;
            s / 2147483647.0
        };
        let cast = Cast {
            flocks: 1,
            flock_kind: Some(Kind::Starling),
            wanderers: 3,
            wander_kind: Kind::Sparrow,
            perched: 4,
            perch_kind: Kind::Pigeon,
            soarers: 1,
            soar_kind: Some(Kind::Hawk),
            bats: 2,
            runners: 3,
            runner_kind: Kind::Squirrel,
            butterflies: 3,
            fireflies: 3,
            roost: false,
        };
        let mut life = AmbientLife::default();
        let mut e = Env { world: &World, random: &mut random };
        for i in 0..n {
            let x = i as f64 * 0.02;
            life.step(1.0 / 60.0, [x, World.ground(x, 0.0), 0.0], &cast, &mut e);
        }
        life
    }

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6)
    }

    fn pos(b: &Creature) -> [f64; 3] {
        [b.x, b.y, b.z]
    }

    // Expected values from node: src/systems/ambientLife/ambientLife.js AmbientLife with the same world, source and walk.
    #[test]
    fn two_seconds_in_a_town_match_the_js() {
        let life = run(120);
        assert_eq!((life.live(), life.town(), life.coast), (18, true, false));
        let (inst, solid) = life.write();
        assert_eq!((solid, inst.len() - solid), (15, 1));
        let birds: Vec<(u32, u8)> = life.flight.birds.iter().map(|b| (b.kind.id(), b.state)).collect();
        assert_eq!(birds, [(0, 1), (3, 2), (6, 4), (8, 5), (0, 1), (8, 5), (0, 0), (0, 0), (0, 0)]);
        assert!(close(pos(&life.flight.birds[0]), [41.077586778864024, 25.779928651232854, 14.530138539844147]));
        assert!(close(pos(&life.flight.birds[1]), [21.267834967592655, 9.400690098922091, -31.9976996702597]));
        assert!(close(pos(&life.flight.birds[2]), [32.09979462733562, 82.39191192515567, 93.57559672833688]));
        let r = &life.ground.runners;
        assert_eq!(r.iter().map(|b| b.state).collect::<Vec<_>>(), [0, 0, 1]);
        assert!(close(pos(&r[2]), [-19.803623118610396, -0.7693964505251137, 7.359490180180203]));
        let fly = &life.ground.fireflies[0];
        assert!(close(pos(fly), [7.812802430713479, 1.6841935402259776, -10.431797849023992]));
        assert!((fly.glow - 0.9999404031432211).abs() < 1e-6);
        let first = [
            41.07758712768555,
            25.77992820739746,
            14.530138969421387,
            0.9832866787910461,
            5.065145015716553,
            -0.6705302596092224,
            -0.06797926127910614,
            0.8028219938278198,
        ];
        assert!(first.iter().zip(inst[0]).all(|(a, b)| (a - f64::from(b)).abs() < 1e-5), "{:?}", inst[0]);
    }

    #[test]
    fn ten_seconds_bring_a_flock_and_roof_birds_down() {
        let life = run(600);
        assert_eq!((life.live(), life.town()), (38, true));
        let fl = &life.flight.flocks[0];
        assert_eq!((fl.mode, fl.members.len()), (FlockMode::Sky, 19));
        assert!(close(fl.anchor, [-16.008343036445687, 37.747841379271, -5.274845027652035]));
        let b = &life.flight.birds[0];
        assert_eq!(b.state, bird::PERCH, "the sparrow landed on a ridge");
        assert!(close(pos(b), [26.841616908014572, 10.833388099718555, 20.555373000938154]));
        assert!(close(pos(&life.flight.birds[9]), [-28.21897364092012, 8.988005116681105, 14.960017055603682]));
        let fly = &life.ground.fireflies[1];
        assert!(close(pos(fly), [2.1815843104041703, -0.08386596529237952, -18.764748500610576]));
    }

    #[test]
    fn no_cast_empties_the_world_and_a_jump_starts_afresh() {
        let mut life = run(120);
        let mut random = || 0.5;
        let mut e = Env { world: &World, random: &mut random };
        life.step(1.0 / 60.0, [200.0, 0.0, 0.0], &NO_CAST, &mut e);
        assert_eq!(life.live(), 0, "a jump past AL_JUMP_M clears them");
        assert_eq!(heading_toward(0.0, 3.0 * PI / 2.0, 0.1), -0.1, "the short way round");
    }
}
