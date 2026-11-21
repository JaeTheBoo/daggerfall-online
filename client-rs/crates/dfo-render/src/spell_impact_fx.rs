//! A landing spell, seen (src/render/spellImpactFx.js SpellImpactFx): drawn in light over the classic impact flash.
//! Fire throws embers and licks of flame with a scorch glow and a shock ring; frost a splash crown, ice glints, mist
//! and ripples; poison lobbed globs that splat into pools; shock jagged arcs to the floor and skittering sparks; magic
//! motes and rune rings; a heal no burst but a still green pool with mint lines rising out of it. An area spell is
//! drawn to the footprint its sweep catches. `burst` adds one, `step` flies them, `build` writes the frame's instances
//! (15 floats each), which `fx.rs` draws added onto the frame with `shaders/spell_impact.wgsl`. Cosmetic: the server
//! says what a spell did; this only draws where it landed.
//!
//! Left out (named): `technique`, the weapon techniques' bursts (TECH_FX_LOOK, TECH_FX_RECIPES), which no Rust host
//! asks for yet.

use std::f32::consts::{PI, TAU};

/// The looks, in DFU's ElementTypes order, then the heal (IMPACT_FX_KINDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactKind {
    Fire,
    Frost,
    Poison,
    Shock,
    Magic,
    Heal,
}

impl ImpactKind {
    /// elementFxKind: a spell element (0..4) as its look; anything else is magic's.
    pub fn of_element(el: u8) -> ImpactKind {
        [ImpactKind::Fire, ImpactKind::Frost, ImpactKind::Poison, ImpactKind::Shock, ImpactKind::Magic]
            [el.min(4) as usize]
    }
}

/// The shapes the pass draws (FX_SHAPE).
pub const SHAPE_SPARK: f32 = 0.0;
pub const SHAPE_BOLT: f32 = 1.0;
pub const SHAPE_STAR: f32 = 2.0;
pub const SHAPE_FLARE: f32 = 3.0;
pub const SHAPE_RING: f32 = 4.0;
pub const SHAPE_POOL: f32 = 5.0;
/// Floats per instance: a xyz, b xyz, width, rgb, intensity, shape, the plane's normal xyz.
pub const FX_FLOATS: usize = 15;
pub const FX_MAX_INSTANCES: usize = 2400;
pub const FX_MAX_PARTS: usize = 1500;
/// The narrowest a spark may stand on the screen, as an angle of the eye's view.
pub const FX_MIN_RAD: f32 = 0.0016;
const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// A look's colours: white-hot at birth, its own colour, what it cools to, the light it throws (colour x level),
/// that light's reach (m) and life (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactLook {
    pub hot: [f32; 3],
    pub main: [f32; 3],
    pub end: [f32; 3],
    pub light: [f32; 3],
    pub range: f32,
    pub light_s: f32,
    /// The colours came from the element's own art.
    pub art: bool,
}

const fn look(hot: [f32; 3], main: [f32; 3], end: [f32; 3], light: [f32; 3], range: f32, light_s: f32) -> ImpactLook {
    ImpactLook { hot, main, end, light, range, light_s, art: false }
}

/// FX_LOOK: the first guesses, until each element's art is sampled; the heal's green stays.
pub const FX_LOOK: [ImpactLook; 6] = [
    look([1.0, 0.9, 0.62], [1.0, 0.46, 0.08], [0.5, 0.07, 0.01], [1.7, 0.8, 0.28], 7.0, 0.45),
    look([0.9, 0.97, 1.0], [0.42, 0.74, 1.0], [0.1, 0.28, 0.72], [0.6, 0.95, 1.7], 6.0, 0.4),
    look([0.9, 1.0, 0.5], [0.5, 0.92, 0.1], [0.14, 0.32, 0.02], [0.7, 1.4, 0.3], 5.0, 0.45),
    look([1.0, 1.0, 1.0], [0.55, 0.72, 1.0], [0.38, 0.22, 0.95], [1.2, 1.35, 2.1], 8.0, 0.3),
    look([0.88, 1.0, 0.95], [0.35, 0.95, 0.72], [0.06, 0.4, 0.3], [0.7, 1.6, 1.25], 6.0, 0.4),
    look([0.85, 1.0, 0.88], [0.3, 1.0, 0.5], [0.04, 0.48, 0.2], [0.5, 1.5, 0.7], 5.0, 0.9),
];

/// artLook: a look out of the colour sampled off the element's art, `base`'s reach and timing kept. None for no
/// usable colour.
pub fn art_look(rgb: [f32; 3], base: ImpactLook) -> Option<ImpactLook> {
    if !rgb.iter().all(|v| v.is_finite()) {
        return None;
    }
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    if peak <= 0.05 {
        return None;
    }
    let c = rgb.map(|v| v.max(0.0) / peak);
    let grey = (c[0] + c[1] + c[2]) / 3.0;
    let mut main = c.map(|v| (grey + (v - grey) * 1.25).clamp(0.0, 1.0));
    let m = main[0].max(main[1]).max(main[2]);
    let m = if m > 0.0 { m } else { 1.0 };
    main = main.map(|v| v / m);
    Some(ImpactLook {
        hot: main.map(|v| v + (1.0 - v) * 0.72),
        main,
        end: main.map(|v| v.powf(1.6) * 0.4),
        light: main.map(|v| v * 1.7),
        art: true,
        ..base
    })
}

/// areaFootprint: the radius on the floor inside which a body (`body_r`, `body_h`) is caught by a blast of radius `a`
/// whose centre is `h` over the floor; the sweep's own capsule arithmetic.
pub fn area_footprint(a: f32, h: f32, body_r: f32, body_h: f32) -> f32 {
    if a <= 0.0 {
        return 0.0;
    }
    let half = body_r.min(body_h / 2.0);
    let dy = 0f32.max(half - h).max(h - (body_h - half));
    let r = a + body_r;
    if dy >= r {
        0.0
    } else {
        (r * r - dy * dy).sqrt()
    }
}

/// planeAxes: two unit axes across a plane of unit normal `n`, the shader's own basis.
pub fn plane_axes(n: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let rf = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let a = cross(n, rf);
    let l = len(a);
    let a = if l > 0.0 { a.map(|v| v / l) } else { a };
    (a, cross(n, a))
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: [f32; 3]) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn finite3(v: [f32; 3]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// rampColour: hot to the look's colour over a life's first quarter, to the cooled colour after.
pub fn ramp_colour(l: &ImpactLook, u: f32) -> [f32; 3] {
    if u < 0.25 {
        mix3(l.hot, l.main, u / 0.25)
    } else {
        mix3(l.main, l.end, ((u - 0.25) / 0.75).min(1.0))
    }
}

/// One landing's terms (burst's options). `ground` the floor's height under it (None: a body's height below), `back`
/// the unit direction out of what it struck, `scale` the missile's size, `power` 1 a bolt's, more for a blast, less
/// for a touch, `radius` a heal's reach, `min_r` the hole a heal leaves at its middle, `area` an area spell's blast
/// radius about `area_from`, `body` the body its reach is measured for (radius, height), `normal` and `surface_at`
/// the struck surface's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub ground: Option<f32>,
    pub back: Option<[f32; 3]>,
    pub scale: f32,
    pub power: f32,
    pub radius: Option<f32>,
    pub min_r: f32,
    pub area: f32,
    pub area_from: Option<[f32; 3]>,
    pub body: (f32, f32),
    pub normal: Option<[f32; 3]>,
    pub surface_at: Option<[f32; 3]>,
}

/// AREA_BODY: a person, the sweep's default.
pub const AREA_BODY: (f32, f32) = (0.45, 1.8);

impl Default for Burst {
    fn default() -> Burst {
        Burst {
            ground: None,
            back: None,
            scale: 1.0,
            power: 1.0,
            radius: None,
            min_r: 0.0,
            area: 0.0,
            area_from: None,
            body: AREA_BODY,
            normal: None,
            surface_at: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnLand {
    None,
    Ripple,
    Splat,
}

/// A spark's terms; the defaults are a plain falling ember (`_part`'s).
#[derive(Clone, Copy, Debug)]
struct Po {
    delay: f32,
    life: f32,
    w: f32,
    w1: f32,
    g: f32,
    drag: f32,
    streak: f32,
    max_len: f32,
    shape: f32,
    gy: f32,
    bounce: f32,
    bounces: u8,
    linger: f32,
    flick: f32,
    sway: f32,
    fade_in: f32,
    i: f32,
    on_land: OnLand,
}

impl Default for Po {
    fn default() -> Po {
        Po {
            delay: 0.0,
            life: 1.0,
            w: 0.03,
            w1: 1.0,
            g: 9.8,
            drag: 0.5,
            streak: 0.04,
            max_len: 0.6,
            shape: SHAPE_SPARK,
            gy: f32::NEG_INFINITY,
            bounce: 0.0,
            bounces: 0,
            linger: 0.0,
            flick: 0.0,
            sway: 0.0,
            fade_in: 0.0,
            i: 1.0,
            on_land: OnLand::None,
        }
    }
}

#[derive(Clone, Debug)]
struct Part {
    look: ImpactLook,
    p: [f32; 3],
    v: [f32; 3],
    age: f32,
    life: f32,
    life0: f32,
    o: Po,
    seed: f32,
    rest: bool,
}

/// A ring's or a pool's terms (`_decal`'s).
#[derive(Clone, Copy, Debug)]
struct Do {
    n: [f32; 3],
    delay: f32,
    life: f32,
    r0: f32,
    r1: f32,
    band: f32,
    shape: f32,
    i: f32,
    fade_in: f32,
    hot: bool,
}

impl Default for Do {
    fn default() -> Do {
        Do {
            n: UP,
            delay: 0.0,
            life: 1.0,
            r0: 0.0,
            r1: 1.0,
            band: 0.1,
            shape: SHAPE_RING,
            i: 1.0,
            fade_in: 0.0,
            hot: false,
        }
    }
}

#[derive(Clone, Debug)]
struct Decal {
    look: ImpactLook,
    at: [f32; 3],
    age: f32,
    o: Do,
}

#[derive(Clone, Debug)]
struct Light {
    at: [f32; 3],
    age: f32,
    life: f32,
    range: f32,
    color: [f32; 3],
    flick: f32,
    fade_in: f32,
}

#[derive(Clone, Debug)]
struct Bolt {
    look: ImpactLook,
    from: [f32; 3],
    to: [f32; 3],
    age: f32,
    life: f32,
    next: f32,
    flash: f32,
    w: f32,
    pts: Vec<[f32; 3]>,
    fork: Vec<[f32; 3]>,
}

/// The light the live bursts throw this frame (nearestLights' shape: colour x level), carried by the lights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactLight {
    pub pos: [f32; 3],
    pub range: f32,
    pub color: [f32; 3],
}

/// Every live spark, bolt, ring and light of every burst.
#[derive(Clone, Debug)]
pub struct SpellImpactFx {
    rng: u32,
    parts: Vec<Part>,
    decals: Vec<Decal>,
    bolts: Vec<Bolt>,
    lights: Vec<Light>,
    /// The looks drawn now: the first guesses, until each element's art is sampled.
    pub looks: [ImpactLook; 6],
}

impl Default for SpellImpactFx {
    fn default() -> SpellImpactFx {
        SpellImpactFx::new(0x2545_f491)
    }
}

impl SpellImpactFx {
    /// `seed` drives the scatter (the JS uses Math.random; any seed looks alike).
    pub fn new(seed: u32) -> SpellImpactFx {
        SpellImpactFx {
            rng: seed.max(1),
            parts: Vec::new(),
            decals: Vec::new(),
            bolts: Vec::new(),
            lights: Vec::new(),
            looks: FX_LOOK,
        }
    }

    fn rand(&mut self) -> f32 {
        // xorshift32: 0..1
        let mut s = self.rng;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rng = s;
        (s as f64 / 4294967296.0) as f32
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + self.rand() * (b - a)
    }

    /// setArtColour: the element `kind`'s look from its art's colour; the heal's is never replaced.
    pub fn set_art_colour(&mut self, kind: ImpactKind, rgb: [f32; 3]) -> bool {
        if kind == ImpactKind::Heal {
            return false;
        }
        match art_look(rgb, FX_LOOK[kind as usize]) {
            Some(l) => {
                self.looks[kind as usize] = l;
                true
            }
            None => false,
        }
    }

    pub fn live(&self) -> bool {
        !(self.parts.is_empty() && self.decals.is_empty() && self.bolts.is_empty() && self.lights.is_empty())
    }

    fn part(&mut self, look: ImpactLook, at: [f32; 3], v: [f32; 3], o: Po) {
        if self.parts.len() >= FX_MAX_PARTS {
            return;
        }
        let seed = self.rand() * 100.0;
        self.parts.push(Part { look, p: at, v, age: -o.delay, life: o.life, life0: o.life, o, seed, rest: false });
    }
    fn decal(&mut self, look: ImpactLook, at: [f32; 3], o: Do) {
        if self.decals.len() > 160 {
            return;
        }
        self.decals.push(Decal { look, at, age: -o.delay, o });
    }
    fn light_at(&mut self, look: ImpactLook, at: [f32; 3], s: f32, life: Option<f32>, flick: f32, fade_in: f32) {
        self.lights.push(Light {
            at: [at[0], at[1] + 0.5, at[2]],
            age: 0.0,
            life: life.unwrap_or(look.light_s),
            range: look.range * s,
            color: look.light,
            flick,
            fade_in,
        });
        if self.lights.len() > 8 {
            self.lights.remove(0);
        }
    }
    fn bolt(&mut self, look: ImpactLook, from: [f32; 3], to: [f32; 3], delay: f32, life: f32, w: f32) {
        if self.bolts.len() > 48 {
            return;
        }
        self.bolts.push(Bolt {
            look,
            from,
            to,
            age: -delay,
            life,
            next: 0.0,
            flash: 1.0,
            w,
            pts: Vec::new(),
            fork: Vec::new(),
        });
    }

    /// One landing of `kind` at `at` (scene frame); answers whether it took (a point not finite does not).
    pub fn burst(&mut self, kind: ImpactKind, at: [f32; 3], b: Burst) -> bool {
        if !finite3(at) {
            return false;
        }
        let look = self.looks[kind as usize];
        let s = if b.scale.is_finite() { b.scale } else { 1.0 }.clamp(0.3, 4.0);
        let p_ = if b.power.is_finite() { b.power } else { 1.0 }.clamp(0.3, 2.5);
        let mut gy = b.ground.filter(|g| g.is_finite()).unwrap_or(at[1] - 1.2);
        if gy > at[1] {
            gy = at[1] - 0.05;
        }
        let floor_at = [at[0], gy + 0.04, at[2]];
        // the plane the shockwave lies in: its centre, its normal, and whether it is the floor
        let normal = b.normal.filter(|n| finite3(*n) && len(*n) > 1e-6);
        let back = b.back.filter(|v| finite3(*v));
        let (mut pn, mut pc, mut on_floor) = (UP, floor_at, true);
        if let Some(n) = normal {
            let nl = len(n);
            pn = n.map(|v| v / nl);
            let sa = b.surface_at.filter(|v| finite3(*v)).unwrap_or(at);
            pc = [sa[0] + pn[0] * 0.04, sa[1] + pn[1] * 0.04, sa[2] + pn[2] * 0.04];
            on_floor = pn[1] > 0.7 && (sa[1] - gy).abs() < 0.3;
        } else if at[1] - gy > 1.7 {
            pn = match back.filter(|v| len(*v) > 1e-6) {
                Some(v) => v.map(|x| x / len(v)),
                None => UP,
            };
            pc = at;
            on_floor = false;
        }
        let (t1, t2) = plane_axes(pn);
        let in_plane = |a: f32, d: f32| [0, 1, 2].map(|k| pc[k] + (t1[k] * a.cos() + t2[k] * a.sin()) * d);
        let bk = back.unwrap_or([0.0; 3]);
        let pg = gy + 0.02;
        // an area's footprint on the floor, and whether the element's own rings and light give way to it
        let area = if b.area.is_finite() && b.area > 0.0 { b.area } else { 0.0 };
        let c = b.area_from.filter(|v| finite3(*v)).unwrap_or(at);
        let fr = if area > 0.0 {
            if on_floor {
                area_footprint(area, c[1] - gy, b.body.0, b.body.1)
            } else {
                area
            }
        } else {
            0.0
        };
        let own = area <= 0.0;
        let pn_ = if area > 0.0 { 2.5f32.min(p_ * (fr / 3.0).max(1.0)) } else { p_ };
        let n = |k: f32| ((k * pn_).round() as usize).max(1);

        if kind == ImpactKind::Heal {
            let rad = if area > 0.0 { (fr * 0.92).max(0.5) } else { b.radius.unwrap_or(0.9) * s.sqrt() };
            let edge = if area > 0.0 { fr.max(0.6) } else { rad * 1.5 };
            let hole = b.min_r.min(rad * 0.8);
            let many = (rad / 1.2).clamp(1.0, 3.0);
            let hf = [c[0], gy + 0.04, c[2]];
            // no ring and no spread: a still, soft pool of green light under the rising lines
            let pool_r = if area > 0.0 { edge } else { rad * 1.15 };
            self.decal(
                look,
                hf,
                Do { shape: SHAPE_POOL, r0: pool_r, r1: pool_r, life: 1.7, fade_in: 0.3, i: 0.55, ..Do::default() },
            );
            let place = |fx: &mut SpellImpactFx| {
                let a = fx.r(0.0, TAU);
                let d = hole + fx.rand().sqrt() * (rad - hole);
                ([c[0] + a.cos() * d, gy + fx.r(0.0, 0.5), c[2] + a.sin() * d], a)
            };
            for _ in 0..n(44.0 * many) {
                // the rising lines
                let (p, a) = place(self);
                let tw = self.r(0.1, 0.35);
                let v = [-a.sin() * tw, self.r(1.1, 2.4), a.cos() * tw];
                let o = Po {
                    delay: self.r(0.0, 0.95),
                    life: self.r(0.9, 1.5),
                    w: self.r(0.012, 0.022),
                    g: -2.2,
                    drag: 0.15,
                    streak: 0.16,
                    max_len: 0.6,
                    fade_in: 0.14,
                    sway: 0.5,
                    i: self.r(1.0, 1.6),
                    ..Po::default()
                };
                self.part(look, p, v, o);
            }
            for _ in 0..n(16.0 * many) {
                // the twinkles among them
                let (p, _) = place(self);
                let v = [0.0, self.r(0.5, 1.3), 0.0];
                let o = Po {
                    delay: self.r(0.0, 1.05),
                    life: self.r(0.7, 1.2),
                    w: self.r(0.05, 0.09),
                    g: -0.8,
                    drag: 0.5,
                    shape: SHAPE_STAR,
                    flick: 1.0,
                    fade_in: 0.15,
                    i: 1.4,
                    ..Po::default()
                };
                self.part(look, p, v, o);
            }
            let flare = Po {
                life: 1.1,
                w: rad * 0.8,
                w1: 1.3,
                g: 0.0,
                drag: 0.0,
                shape: SHAPE_FLARE,
                streak: 0.0,
                fade_in: 0.35,
                i: 0.22,
                ..Po::default()
            };
            self.part(look, [c[0], gy + 0.9, c[2]], [0.0, 0.4, 0.0], flare);
            let ls = if area > 0.0 { (rad * 1.6 / look.range).max(1.0) } else { s };
            self.light_at(look, [c[0], gy + 0.6, c[2]], ls, Some(1.1), 0.0, 0.2);
            return true;
        }

        // the flash at the burst's heart: life, width, growth, intensity
        let flare = |life: f32, w: f32, w1: f32, i: f32| Po {
            life,
            w,
            w1,
            g: 0.0,
            shape: SHAPE_FLARE,
            streak: 0.0,
            i,
            ..Po::default()
        };
        let ring = |r0: f32, r1: f32, life: f32, band: f32, i: f32, hot: bool, delay: f32| Do {
            n: pn,
            shape: SHAPE_RING,
            r0,
            r1,
            life,
            band,
            i,
            hot,
            delay,
            ..Do::default()
        };
        let pool =
            |r0: f32, r1: f32, life: f32, i: f32| Do { n: pn, shape: SHAPE_POOL, r0, r1, life, i, ..Do::default() };
        let sp = s * p_;
        match kind {
            ImpactKind::Fire => {
                self.part(look, at, [0.0; 3], flare(0.28, 1.0 * sp, 1.7, 2.0));
                self.part(look, at, [0.0, 0.5, 0.0], Po { g: -0.5, drag: 1.0, ..flare(0.6, 0.75 * sp, 2.1, 0.9) });
                for _ in 0..n(34.0) {
                    // embers: out, up, down - and they smoulder where they land
                    let v = {
                        let hu = (self.r(2.0, 7.5) * p_.sqrt(), self.r(1.5, 6.0), self.r(1.0, 4.0));
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.7, 1.5),
                        w: self.r(0.018, 0.04) * s,
                        g: 9.5,
                        drag: 0.9,
                        streak: 0.045,
                        max_len: 0.45,
                        gy: pg,
                        bounce: 0.3,
                        bounces: 1,
                        linger: self.r(0.4, 1.1),
                        flick: 0.5,
                        i: self.r(1.2, 2.0),
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                for _ in 0..n(10.0) {
                    // the flame licking up out of it
                    let j = [at[0] + self.r(-0.15, 0.15), at[1] + self.r(-0.1, 0.1), at[2] + self.r(-0.15, 0.15)];
                    let v = {
                        let hu = (self.r(0.3, 1.2), self.r(1.0, 2.6), 0.0);
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.4, 0.75),
                        w: self.r(0.12, 0.22) * s,
                        w1: 2.2,
                        g: -1.5,
                        drag: 2.5,
                        streak: 0.0,
                        shape: SHAPE_FLARE,
                        i: 0.7,
                        ..Po::default()
                    };
                    self.part(look, j, v, o);
                }
                if own {
                    self.decal(look, pc, pool(0.4 * s, 1.6 * sp, 1.1, 0.9));
                    self.decal(look, pc, ring(0.2, 2.2 * sp, 0.4, 0.12, 1.4, true, 0.0));
                    self.light_at(look, at, s * p_.sqrt(), None, 0.35, 0.0);
                }
            }
            ImpactKind::Frost => {
                self.part(look, at, [0.0; 3], flare(0.2, 0.8 * sp, 1.5, 1.8));
                for _ in 0..n(28.0) {
                    // the splash crown: up, over, down - a ripple where some land
                    let v = {
                        let hu = (self.r(1.2, 3.8), self.r(3.5, 7.5), self.r(0.5, 2.5));
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.8, 1.3),
                        w: self.r(0.016, 0.03) * s,
                        g: 17.0,
                        drag: 0.4,
                        streak: 0.06,
                        max_len: 0.35,
                        gy: pg,
                        on_land: if self.rand() < 0.45 { OnLand::Ripple } else { OnLand::None },
                        i: self.r(1.1, 1.7),
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                for _ in 0..n(10.0) {
                    // ice: glints that settle on the floor and wink out
                    let v = {
                        let hu = (self.r(1.0, 3.0), self.r(1.5, 4.0), self.r(0.5, 2.0));
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.9, 1.4),
                        w: 0.07 * s,
                        g: 14.0,
                        drag: 0.6,
                        streak: 0.0,
                        shape: SHAPE_STAR,
                        gy: pg + 0.03,
                        linger: 0.6,
                        flick: 0.9,
                        i: 1.3,
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                for _ in 0..n(8.0) {
                    // the cold mist
                    let v = {
                        let hu = (self.r(0.5, 1.5), self.r(0.2, 1.0), 0.0);
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po { drag: 2.2, ..flare(self.r(0.8, 1.4), self.r(0.25, 0.45) * s, 2.4, 0.35) };
                    self.part(look, at, v, o);
                }
                if own {
                    self.decal(look, pc, ring(0.1, 2.3 * sp, 0.75, 0.07, 1.2, true, 0.0));
                    self.decal(look, pc, ring(0.1, 1.6 * sp, 0.75, 0.06, 0.9, false, 0.14));
                    self.decal(look, pc, pool(0.4, 1.5 * sp, 1.4, 0.6));
                    self.light_at(look, at, s * p_.sqrt(), None, 0.0, 0.0);
                }
            }
            ImpactKind::Poison => {
                self.part(look, at, [0.0; 3], flare(0.3, 0.7 * sp, 1.6, 1.0));
                for _ in 0..n(16.0) {
                    // the globs, lobbed - each splats into a little pool
                    let v = {
                        let hu = (self.r(0.8, 3.0), self.r(2.0, 5.0), self.r(0.5, 2.0));
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(1.0, 1.6),
                        w: self.r(0.05, 0.09) * s,
                        g: 9.5,
                        drag: 0.3,
                        streak: 0.02,
                        max_len: 0.12,
                        gy: pg,
                        on_land: OnLand::Splat,
                        i: self.r(0.8, 1.2),
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                for _ in 0..n(10.0) {
                    // the vapour
                    let v = {
                        let hu = (self.r(0.2, 0.8), self.r(0.3, 0.9), 0.0);
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po { g: -0.3, drag: 1.5, ..flare(self.r(1.2, 2.0), self.r(0.3, 0.5) * s, 2.0, 0.28) };
                    self.part(look, at, v, o);
                }
                if own {
                    self.decal(look, pc, pool(0.3, 1.6 * sp, 1.8, 0.7));
                    self.decal(look, pc, ring(0.2, 2.0 * sp, 0.7, 0.1, 0.9, false, 0.0));
                    self.light_at(look, at, s * p_.sqrt(), None, 0.0, 0.0);
                }
            }
            ImpactKind::Shock => {
                self.part(look, at, [0.0; 3], flare(0.12, 0.9 * sp, 1.3, 3.0));
                self.part(look, at, [0.0; 3], flare(0.25, 1.4 * sp, 1.5, 0.9));
                // to the floor when there is one near, into the air about it when not
                let arc = |fx: &mut SpellImpactFx, delay: f32, life: f32| {
                    let a = fx.r(0.0, TAU);
                    let d = if area > 0.0 { fr.max(0.8) * fx.r(0.5, 1.0) } else { fx.r(0.8, 2.6) * s * p_.sqrt() };
                    let to =
                        if on_floor { [at[0] + a.cos() * d, gy + 0.02, at[2] + a.sin() * d] } else { in_plane(a, d) };
                    fx.bolt(look, at, to, delay, life, 0.08 * s);
                };
                for _ in 0..n(5.0) {
                    let life = self.r(0.18, 0.4);
                    arc(self, 0.0, life);
                }
                for _ in 0..n(4.0) {
                    // the after-crackle
                    let (delay, life) = (self.r(0.12, 0.65), self.r(0.1, 0.2));
                    arc(self, delay, life);
                }
                for _ in 0..n(32.0) {
                    // fast sparks, skittering over the floor
                    let v = {
                        let hu = (self.r(4.0, 11.0), self.r(1.0, 5.0), self.r(1.0, 4.0));
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.35, 0.8),
                        w: self.r(0.012, 0.022) * s,
                        g: 13.0,
                        drag: 0.5,
                        streak: 0.03,
                        max_len: 0.5,
                        gy: pg,
                        bounce: 0.55,
                        bounces: 2,
                        flick: 0.6,
                        i: self.r(1.4, 2.2),
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                if own {
                    self.decal(look, pc, ring(0.1, 2.3 * sp, 0.22, 0.08, 1.8, true, 0.0));
                    self.decal(look, pc, pool(0.3, 1.2 * sp, 0.5, 0.8));
                    self.light_at(look, at, s * p_.sqrt(), None, 0.9, 0.0);
                }
            }
            _ => {
                // magic
                self.part(look, at, [0.0; 3], flare(0.22, 0.9 * sp, 1.4, 2.0));
                self.part(look, at, [0.0; 3], flare(0.45, 1.2 * sp, 1.6, 0.7));
                for _ in 0..n(26.0) {
                    // the motes: out and round
                    let a = self.r(0.0, TAU);
                    let rad = self.r(1.5, 4.5);
                    let tan = self.r(1.5, 3.0) * if self.rand() < 0.5 { -1.0 } else { 1.0 };
                    let v = [
                        a.cos() * rad - a.sin() * tan + bk[0],
                        self.r(1.0, 4.0) + bk[1],
                        a.sin() * rad + a.cos() * tan + bk[2],
                    ];
                    let o = Po {
                        life: self.r(0.8, 1.4),
                        w: self.r(0.02, 0.035) * s,
                        g: 3.5,
                        drag: 1.6,
                        streak: 0.05,
                        max_len: 0.35,
                        gy: pg,
                        flick: 0.4,
                        i: 1.5,
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                for _ in 0..n(8.0) {
                    let v = {
                        let hu = (self.r(0.5, 2.0), self.r(0.5, 2.5), 0.0);
                        self.out(bk, hu.0, hu.1, hu.2)
                    };
                    let o = Po {
                        life: self.r(0.7, 1.2),
                        w: 0.09 * s,
                        g: 0.5,
                        drag: 1.5,
                        streak: 0.0,
                        shape: SHAPE_STAR,
                        flick: 0.8,
                        i: 1.3,
                        ..Po::default()
                    };
                    self.part(look, at, v, o);
                }
                if own {
                    self.decal(look, pc, ring(0.1, 2.4 * sp, 0.5, 0.06, 1.4, true, 0.0));
                    self.decal(look, pc, ring(0.1, 1.6 * sp, 0.5, 0.1, 0.8, false, 0.12));
                    self.decal(look, pc, pool(0.3, 1.3 * sp, 0.9, 0.6));
                    self.light_at(look, at, s * p_.sqrt(), None, 0.0, 0.0);
                }
            }
        }
        if area > 0.0 {
            let (lc, ln) = if on_floor { ([c[0], gy + 0.04, c[2]], UP) } else { (pc, pn) };
            self.area_layer(look, kind, at, lc, ln, area, fr, s);
        }
        true
    }

    /// `out`: a random bearing at `h` across, `up` upward, plus `bk` along what it struck's way out.
    fn out(&mut self, b: [f32; 3], h: f32, up: f32, bk: f32) -> [f32; 3] {
        let a = self.r(0.0, TAU);
        [a.cos() * h + b[0] * bk, up + b[1] * bk, a.sin() * h + b[2] * bk]
    }

    /// _areaLayer: the area drawn to its size - a front running out to the footprint's rim, sparks racing to it, the
    /// rim held, a pool under it, the element breaking out across it, and a glow swelling to the sphere's own size.
    #[allow(clippy::too_many_arguments)]
    fn area_layer(
        &mut self,
        look: ImpactLook,
        kind: ImpactKind,
        at: [f32; 3],
        pc: [f32; 3],
        pn: [f32; 3],
        a_: f32,
        fr: f32,
        s: f32,
    ) {
        let (t1, t2) = plane_axes(pn);
        let along = |a: f32, d: f32, lift: f32| {
            [0, 1, 2].map(|k| pc[k] + (t1[k] * a.cos() + t2[k] * a.sin()) * d + pn[k] * lift)
        };
        if fr > 0.3 {
            let ring = Do { n: pn, shape: SHAPE_RING, ..Do::default() };
            self.decal(look, pc, Do { r0: 0.3, r1: fr, life: 0.5, band: 0.12, i: 1.6, hot: true, ..ring });
            let rim = Do { r0: fr, r1: fr, life: 0.9, band: 0.05, delay: 0.35, fade_in: 0.12, i: 0.75, ..ring };
            self.decal(look, pc, rim);
            let life = if kind == ImpactKind::Poison { 1.8 } else { 1.1 };
            self.decal(look, pc, Do { shape: SHAPE_POOL, r0: 0.3 * fr, r1: 0.85 * fr, life, i: 0.55, ..ring });
            let n = (10.0 * fr).round().min(70.0) as usize;
            for i in 0..n {
                // racing along the surface to the rim, and out there
                let a = i as f32 / n as f32 * TAU + self.r(-0.1, 0.1);
                let t = self.r(0.32, 0.45);
                let v = fr * self.r(0.93, 1.0) / t;
                let (o, e) = (along(a, 0.0, 0.06), along(a, 1.0, 0.06));
                let po = Po {
                    life: t,
                    w: self.r(0.02, 0.035) * s,
                    g: 0.0,
                    drag: 0.0,
                    streak: 0.06,
                    max_len: 0.7,
                    i: self.r(1.1, 1.6),
                    ..Po::default()
                };
                self.part(look, o, [0, 1, 2].map(|k| (e[k] - o[k]) * v), po);
            }
            if kind == ImpactKind::Shock {
                for _ in 0..4 {
                    let to = along(self.r(0.0, TAU), fr * self.r(0.75, 1.0), 0.02);
                    let (delay, life) = (self.r(0.0, 0.15), self.r(0.2, 0.35));
                    self.bolt(look, at, to, delay, life, 0.09 * s);
                }
            }
            // the element breaks out across all of it, each outbreak as the front passes over it
            let k = (PI * fr * fr / 1.8).round().min(48.0) as usize;
            for _ in 0..k {
                let d = fr * self.r(0.04, 0.92).sqrt();
                let p = along(self.r(0.0, TAU), d, 0.0);
                let delay = 0.5 * (1.0 - (1.0 - d / fr).cbrt()) + self.r(0.0, 0.06);
                self.outbreak(look, kind, p, delay, s, pn);
            }
        }
        let swell = Po {
            life: 0.4,
            w: a_ * 0.3,
            w1: 1.0 / 0.3,
            g: 0.0,
            drag: 0.0,
            streak: 0.0,
            shape: SHAPE_FLARE,
            i: 0.3,
            ..Po::default()
        };
        self.part(look, at, [0.0; 3], swell);
        self.light_at(look, at, (a_.max(fr) * 2.0 / look.range).max(1.0), None, 0.0, 0.0);
    }

    /// _outbreak: one small outbreak of the element at `p`, `delay` s in.
    fn outbreak(&mut self, look: ImpactLook, kind: ImpactKind, p: [f32; 3], delay: f32, s: f32, pn: [f32; 3]) {
        let up = [p[0] + pn[0] * 0.06, p[1] + pn[1] * 0.06, p[2] + pn[2] * 0.06];
        match kind {
            ImpactKind::Fire => {
                let v = [self.r(-0.2, 0.2), self.r(0.8, 1.8), self.r(-0.2, 0.2)];
                let o = Po {
                    delay,
                    life: self.r(0.35, 0.6),
                    w: self.r(0.14, 0.26) * s,
                    w1: 1.8,
                    g: -1.0,
                    drag: 2.0,
                    streak: 0.0,
                    shape: SHAPE_FLARE,
                    i: 0.55,
                    ..Po::default()
                };
                self.part(look, up, v, o);
                let v = [self.r(-0.6, 0.6), self.r(1.5, 3.0), self.r(-0.6, 0.6)];
                let o = Po {
                    delay,
                    life: self.r(0.5, 0.9),
                    w: 0.02 * s,
                    g: 9.0,
                    drag: 0.8,
                    streak: 0.04,
                    max_len: 0.25,
                    gy: p[1] + 0.02,
                    linger: 0.4,
                    flick: 0.5,
                    i: 1.4,
                    ..Po::default()
                };
                self.part(look, up, v, o);
            }
            ImpactKind::Frost => {
                let o = Po {
                    delay,
                    life: self.r(0.6, 1.0),
                    w: self.r(0.06, 0.1) * s,
                    g: 0.0,
                    drag: 0.0,
                    streak: 0.0,
                    shape: SHAPE_STAR,
                    flick: 0.9,
                    i: 1.2,
                    ..Po::default()
                };
                self.part(look, up, [0.0; 3], o);
                let d = Do { n: pn, r0: 0.04, r1: 0.4, life: 0.5, band: 0.035, delay, i: 0.8, ..Do::default() };
                self.decal(look, up, d);
            }
            ImpactKind::Shock => {
                let a = self.r(0.0, TAU);
                let l = self.r(0.4, 0.9);
                let (u1, u2) = plane_axes(pn);
                let lift = self.r(0.3, 0.9);
                let from = [0, 1, 2].map(|k| p[k] + pn[k] * lift);
                let to = [0, 1, 2].map(|k| p[k] + (u1[k] * a.cos() + u2[k] * a.sin()) * l + pn[k] * 0.02);
                let life = self.r(0.08, 0.16);
                self.bolt(look, from, to, delay, life, 0.05 * s);
            }
            ImpactKind::Poison => {
                let r1 = self.r(0.25, 0.45);
                self.decal(
                    look,
                    up,
                    Do { n: pn, shape: SHAPE_POOL, r0: 0.05, r1, life: 1.2, delay, i: 0.7, ..Do::default() },
                );
                let v = [0.0, self.r(0.3, 0.7), 0.0];
                let o = Po {
                    delay: delay + self.r(0.05, 0.3),
                    life: self.r(0.4, 0.7),
                    w: 0.03 * s,
                    g: 0.0,
                    drag: 1.0,
                    streak: 0.0,
                    i: 0.9,
                    ..Po::default()
                };
                self.part(look, up, v, o);
            }
            // a heal's own lines already fill its area
            ImpactKind::Heal => {}
            ImpactKind::Magic => {
                let v = [0.0, self.r(0.8, 1.8), 0.0];
                let o = Po {
                    delay,
                    life: self.r(0.5, 0.9),
                    w: 0.025 * s,
                    g: -0.5,
                    drag: 0.6,
                    streak: 0.12,
                    max_len: 0.4,
                    flick: 0.4,
                    i: 1.3,
                    ..Po::default()
                };
                self.part(look, up, v, o);
            }
        }
    }

    /// _land: a droplet's ripple, a glob's splat and its bubble.
    fn land(&mut self, look: ImpactLook, at: [f32; 3], on: OnLand) {
        match on {
            OnLand::Ripple => {
                self.decal(look, at, Do { r0: 0.03, r1: 0.38, life: 0.45, band: 0.035, i: 0.9, ..Do::default() })
            }
            OnLand::Splat => {
                self.decal(look, at, Do { shape: SHAPE_POOL, r0: 0.05, r1: 0.32, life: 1.1, i: 0.8, ..Do::default() });
                if self.rand() < 0.7 {
                    let v = [0.0, self.r(0.3, 0.7), 0.0];
                    let o = Po {
                        delay: self.r(0.05, 0.4),
                        life: self.r(0.4, 0.7),
                        w: 0.03,
                        g: 0.0,
                        drag: 1.0,
                        streak: 0.0,
                        i: 0.9,
                        ..Po::default()
                    };
                    self.part(look, [at[0], at[1] + 0.02, at[2]], v, o);
                }
            }
            OnLand::None => {}
        }
    }

    /// One frame of `dt` s (at most 0.05).
    pub fn step(&mut self, dt: f32) {
        let d = if dt.is_finite() { dt.clamp(0.0, 0.05) } else { 0.0 };
        if d <= 0.0 {
            return;
        }
        let mut landed = Vec::new();
        self.parts.retain_mut(|p| {
            p.age += d;
            if p.age < 0.0 {
                return true;
            }
            if p.age >= p.life {
                return false;
            }
            if p.rest {
                return true;
            }
            let k = (-p.o.drag * d).exp();
            p.v = p.v.map(|v| v * k);
            p.v[1] -= p.o.g * d;
            for i in 0..3 {
                p.p[i] += p.v[i] * d;
            }
            if p.o.sway != 0.0 {
                let q = p.age * 6.0 + p.seed;
                p.p[0] += q.sin() * p.o.sway * d * 0.4;
                p.p[2] += (q * 1.3).cos() * p.o.sway * d * 0.4;
            }
            if p.p[1] <= p.o.gy && p.v[1] < 0.0 {
                p.p[1] = p.o.gy;
                if p.o.bounces > 0 && p.o.bounce > 0.0 {
                    p.o.bounces -= 1;
                    p.v[1] = -p.v[1] * p.o.bounce;
                    p.v[0] *= 0.6;
                    p.v[2] *= 0.6;
                } else {
                    p.rest = true;
                    p.v = [0.0; 3];
                    if p.o.on_land != OnLand::None {
                        landed.push((p.look, p.p, p.o.on_land));
                    }
                    p.life = if p.o.linger > 0.0 {
                        (p.age + 0.05).max((p.life + p.o.linger).min(p.age + p.o.linger))
                    } else {
                        p.age + 0.04
                    };
                }
            }
            true
        });
        for (look, at, on) in landed {
            self.land(look, at, on);
        }
        self.decals.retain_mut(|q| {
            q.age += d;
            q.age < q.o.life
        });
        self.lights.retain_mut(|l| {
            l.age += d;
            l.age < l.life
        });
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|b| {
            b.age += d;
            if b.age >= b.life {
                return false;
            }
            if b.age >= 0.0 && b.age >= b.next {
                self.jitter(b);
                b.next = b.age + self.r(0.035, 0.06);
            }
            true
        });
        self.bolts = bolts;
    }

    /// _jitter: a bolt struck again - a fresh jagged path from root to end, and a short fork off its middle.
    fn jitter(&mut self, b: &mut Bolt) {
        const N: usize = 7;
        let (f, t) = (b.from, b.to);
        let dd = [t[0] - f[0], t[1] - f[1], t[2] - f[2]];
        let l = len(dd);
        let l = if l > 0.0 { l } else { 1.0 };
        let amp = l * 0.13;
        b.pts.clear();
        for i in 0..=N {
            let u = i as f32 / N as f32;
            let e = if i == 0 || i == N { 0.0 } else { (PI * u).sin() };
            let p = [
                f[0] + dd[0] * u + self.r(-1.0, 1.0) * amp * e,
                f[1] + dd[1] * u + self.r(-1.0, 1.0) * amp * e * 0.6,
                f[2] + dd[2] * u + self.r(-1.0, 1.0) * amp * e,
            ];
            b.pts.push(p);
        }
        let root = b.pts[3 + (self.rand() * 2.0) as usize];
        let fl = l * self.r(0.25, 0.45);
        b.fork = vec![root];
        for i in 1..=3 {
            let prev = b.fork[i - 1];
            let p = [
                prev[0] + self.r(-1.0, 1.0) * fl / 3.0,
                prev[1] - self.r(0.0, 1.0) * fl / 3.0,
                prev[2] + self.r(-1.0, 1.0) * fl / 3.0,
            ];
            b.fork.push(p);
        }
        b.flash = self.r(0.45, 1.0);
    }

    /// The floating origin moved: everything moves with it.
    pub fn shift(&mut self, o: [f32; 3]) {
        let mv = |p: &mut [f32; 3]| {
            for k in 0..3 {
                p[k] += o[k];
            }
        };
        for p in &mut self.parts {
            mv(&mut p.p);
            if p.o.gy.is_finite() {
                p.o.gy += o[1];
            }
        }
        self.decals.iter_mut().for_each(|q| mv(&mut q.at));
        self.lights.iter_mut().for_each(|l| mv(&mut l.at));
        for b in &mut self.bolts {
            mv(&mut b.from);
            mv(&mut b.to);
            b.pts.iter_mut().chain(b.fork.iter_mut()).for_each(mv);
        }
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.decals.clear();
        self.bolts.clear();
        self.lights.clear();
    }

    /// The brightest light the live bursts throw this frame, or None.
    pub fn light(&mut self) -> Option<ImpactLight> {
        let mut best: Option<(usize, f32)> = None;
        let mut best_k = 0.0;
        for i in 0..self.lights.len() {
            let l = &self.lights[i];
            if l.age < 0.0 {
                continue;
            }
            let u = l.age / l.life;
            let mut k = (1.0 - u).powf(1.5) * if l.fade_in > 0.0 { (l.age / l.fade_in).min(1.0) } else { 1.0 };
            let (flick, range) = (l.flick, l.range);
            if flick != 0.0 {
                k *= 1.0 - flick * 0.5 * self.rand();
            }
            if k * range > best_k {
                best_k = k * range;
                best = Some((i, k));
            }
        }
        best.map(|(i, k)| {
            let l = &self.lights[i];
            ImpactLight { pos: l.at, range: l.range * (0.45 + 0.55 * k), color: l.color.map(|c| c * k) }
        })
    }

    /// This frame's instances, FX_FLOATS each (at most FX_MAX_INSTANCES).
    pub fn build(&self) -> Vec<f32> {
        let mut out: Vec<f32> = Vec::new();
        let mut put = |a: [f32; 3], b: [f32; 3], w: f32, c: [f32; 3], i: f32, shape: f32, n: [f32; 3]| {
            if out.len() >= FX_MAX_INSTANCES * FX_FLOATS || i <= 0.002 || w <= 0.0 || w.is_nan() || i.is_nan() {
                return;
            }
            out.extend_from_slice(&[
                a[0], a[1], a[2], b[0], b[1], b[2], w, c[0], c[1], c[2], i, shape, n[0], n[1], n[2],
            ]);
        };
        // the floor's first, so the sparks lie over their glow
        for q in &self.decals {
            if q.age < 0.0 {
                continue;
            }
            let u = q.age / q.o.life;
            let e = 1.0 - (1.0 - u).powi(3);
            let r = q.o.r0 + (q.o.r1 - q.o.r0) * e;
            let mut i = q.o.i * (1.0 - u).powf(1.4);
            if q.o.fade_in > 0.0 {
                i *= (q.age / q.o.fade_in).min(1.0);
            }
            let c = if q.o.hot { mix3(q.look.hot, q.look.main, (u * 2.5).min(1.0)) } else { q.look.main };
            if q.o.shape == SHAPE_RING {
                let th = q.o.band * (r * 0.5).max(0.5);
                let qq = (r + 2.5 * th).max(0.05);
                put(q.at, [r / qq, th / qq, 0.0], qq, c, i, SHAPE_RING, q.o.n);
            } else {
                put(q.at, [0.0; 3], r.max(0.05), c, i * 0.8, SHAPE_POOL, q.o.n);
            }
        }
        for p in &self.parts {
            if p.age < 0.0 {
                continue;
            }
            let u = (p.age / p.life).min(1.0);
            let uc = (p.age / p.life0).min(1.0);
            let mut i = p.o.i * (1.0 - u).powf(1.3);
            if p.o.fade_in > 0.0 {
                i *= (p.age / p.o.fade_in).min(1.0);
            }
            if p.o.flick != 0.0 {
                i *= 1.0 - p.o.flick * 0.55 * (0.5 + 0.5 * (p.age * 38.0 + p.seed * 7.0).sin());
            }
            let w = p.o.w * (1.0 + (p.o.w1 - 1.0) * u);
            let c = ramp_colour(&p.look, uc);
            let head = if p.rest { [p.p[0], p.p[1] + w * 0.6, p.p[2]] } else { p.p };
            if p.o.shape == SHAPE_SPARK && !p.rest && p.o.streak > 0.0 {
                let mut t = p.v.map(|v| v * p.o.streak);
                let l = len(t);
                if l > p.o.max_len {
                    t = t.map(|v| v * p.o.max_len / l);
                }
                put([head[0] - t[0], head[1] - t[1], head[2] - t[2]], head, w, c, i, SHAPE_SPARK, UP);
            } else {
                put(head, head, w, c, i, p.o.shape, UP);
            }
        }
        for b in &self.bolts {
            if b.age < 0.0 || b.pts.is_empty() {
                continue;
            }
            let u = b.age / b.life;
            let i = b.flash * (1.0 - u * u);
            for (pts, k) in [(&b.pts, 1.0), (&b.fork, 0.6)] {
                for s in pts.windows(2) {
                    put(s[0], s[1], b.w * 1.4 * k, b.look.main, i * 0.55, SHAPE_SPARK, UP); // the glow round it
                    put(s[0], s[1], b.w * 0.28 * k, b.look.hot, i * 1.6, SHAPE_BOLT, UP);
                    // the white core
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shapes(b: &[f32]) -> Vec<f32> {
        b.chunks(FX_FLOATS).map(|c| c[11]).collect()
    }

    #[test]
    fn footprint_is_the_sweeps_capsule_law() {
        // a person level with a 4 m blast is caught 4.45 m out
        assert!((area_footprint(4.0, 0.9, 0.45, 1.8) - 4.45).abs() < 1e-5);
        // a blast high over the head reaches less far along the floor
        assert!(area_footprint(4.0, 5.0, 0.45, 1.8) < 4.45);
        assert_eq!(area_footprint(0.0, 0.0, 0.45, 1.8), 0.0);
        assert_eq!(area_footprint(1.0, 30.0, 0.45, 1.8), 0.0);
    }

    #[test]
    fn plane_axes_are_unit_and_across_the_normal() {
        for n in [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]] {
            let (a, b) = plane_axes(n);
            let dot = |x: [f32; 3], y: [f32; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
            assert!((len(a) - 1.0).abs() < 1e-5 && (len(b) - 1.0).abs() < 1e-5);
            assert!(dot(a, n).abs() < 1e-5 && dot(b, n).abs() < 1e-5 && dot(a, b).abs() < 1e-5);
        }
    }

    #[test]
    fn art_look_takes_the_arts_colour_and_keeps_the_reach() {
        let l = art_look([0.2, 0.8, 0.6], FX_LOOK[4]).unwrap();
        assert!(l.art && l.main[1] == 1.0 && l.range == 6.0);
        assert!(art_look([0.01, 0.0, 0.0], FX_LOOK[0]).is_none());
        let mut fx = SpellImpactFx::new(1);
        assert!(!fx.set_art_colour(ImpactKind::Heal, [1.0, 0.0, 0.0]), "the heal's green stays");
        assert!(fx.set_art_colour(ImpactKind::Fire, [1.0, 0.2, 0.0]));
    }

    #[test]
    fn a_fire_bolt_throws_embers_rings_and_a_light_that_all_go_out() {
        let mut fx = SpellImpactFx::new(7);
        assert!(fx.burst(ImpactKind::Fire, [0.0, 1.0, 0.0], Burst { ground: Some(0.0), ..Burst::default() }));
        fx.step(0.016);
        let b = fx.build();
        assert_eq!(b.len() % FX_FLOATS, 0);
        let s = shapes(&b);
        assert!(
            s.contains(&SHAPE_RING) && s.contains(&SHAPE_POOL) && s.contains(&SHAPE_FLARE) && s.contains(&SHAPE_SPARK)
        );
        assert!(fx.light().is_some());
        // embers fall to the floor and smoulder there
        for _ in 0..40 {
            fx.step(0.05);
        }
        assert!(fx.parts.iter().all(|p| p.rest || p.p[1] > 0.0 || p.o.gy == f32::NEG_INFINITY));
        for _ in 0..80 {
            fx.step(0.05);
        }
        assert!(!fx.live(), "everything goes out");
    }

    #[test]
    fn a_heal_draws_a_pool_and_rising_lines_but_no_ring() {
        let mut fx = SpellImpactFx::new(3);
        fx.burst(
            ImpactKind::Heal,
            [0.0, 0.0, 0.0],
            Burst { ground: Some(0.0), radius: Some(0.75), ..Burst::default() },
        );
        for _ in 0..20 {
            fx.step(0.05);
        }
        let s = shapes(&fx.build());
        assert!(!s.contains(&SHAPE_RING) && s.contains(&SHAPE_POOL) && s.contains(&SHAPE_SPARK));
        assert!(fx.parts.iter().filter(|p| p.age > 0.2).any(|p| p.p[1] > 0.5), "the lines rise");
    }

    #[test]
    fn a_shock_strikes_jagged_bolts_to_the_floor() {
        let mut fx = SpellImpactFx::new(5);
        fx.burst(ImpactKind::Shock, [0.0, 1.0, 0.0], Burst { ground: Some(0.0), ..Burst::default() });
        fx.step(0.01);
        assert!(shapes(&fx.build()).contains(&SHAPE_BOLT));
        let b = &fx.bolts[0];
        assert_eq!(b.pts.len(), 8);
        assert!((b.pts[7][1] - 0.02).abs() < 1e-5, "it ends on the floor");
    }

    #[test]
    fn an_area_blast_is_drawn_out_to_its_footprint() {
        let mut fx = SpellImpactFx::new(9);
        let at = [0.0, 0.5, 0.0];
        fx.burst(
            ImpactKind::Frost,
            at,
            Burst { ground: Some(0.0), power: 1.2, area: 4.0, area_from: Some(at), ..Burst::default() },
        );
        let fr = area_footprint(4.0, 0.5, 0.45, 1.8);
        let rim = fx.decals.iter().find(|d| d.o.r0 == fr && d.o.r1 == fr).expect("the rim held at the footprint");
        assert_eq!(rim.o.n, UP);
        assert!(fx.parts.len() > 60, "a wide area throws more: {}", fx.parts.len());
    }

    #[test]
    fn a_wall_hit_lays_its_rings_on_the_wall() {
        let mut fx = SpellImpactFx::new(11);
        let b = Burst {
            ground: Some(0.0),
            back: Some([-1.0, 0.0, 0.0]),
            normal: Some([-1.0, 0.0, 0.0]),
            surface_at: Some([2.0, 1.5, 0.0]),
            ..Burst::default()
        };
        fx.burst(ImpactKind::Magic, [1.95, 1.5, 0.0], b);
        assert!(fx.decals.iter().all(|d| d.o.n == [-1.0, 0.0, 0.0]));
        assert!((fx.decals[0].at[0] - 1.96).abs() < 1e-5);
    }

    #[test]
    fn shift_moves_everything_and_clear_empties() {
        let mut fx = SpellImpactFx::new(2);
        fx.burst(ImpactKind::Poison, [0.0, 1.0, 0.0], Burst { ground: Some(0.0), ..Burst::default() });
        let before = fx.parts[0].p;
        fx.shift([10.0, 0.0, -5.0]);
        assert_eq!(fx.parts[0].p, [before[0] + 10.0, before[1], before[2] - 5.0]);
        assert!(!fx.burst(ImpactKind::Fire, [f32::NAN, 0.0, 0.0], Burst::default()));
        fx.clear();
        assert!(!fx.live() && fx.build().is_empty());
    }
}
