//! A cast's missile and its landing as the page draws them (src/scenes/hostMagic.js: `releaseFrame`'s missile, the
//! flight in `update`, and `showImpactFlash`'s classic flash). The flight is the page's picture of the cast: it flies
//! at DaggerfallMissile's speed from the eye along the aim, stops at the place's walls and ground through the one
//! flight law (dfo-sysa `flight_stop`), and plays the element's impact flat there. Whom it struck and what that did is
//! the server's (CLIENT-DECIDES in the JS), so a missile here never stops at a body.
//!
//! Each landing is also seen in light (`landFx`, dfo-render `spell_impact_fx`): a missile's burst where it lands, with a
//! larger slower bloom of the flash behind it and a few chunks of the element's art thrown under gravity; a touch's
//! small spray on the body it met; an area's nova about the caster; a heal's rising lines. Left out: the camera's
//! kick (no camera shaker stands in the client) and the landing's sound (spellImpactSound.js).

use dfo_combat::technique::world::World;
use dfo_intent::Place;
use dfo_motor::collider::Collider;
use dfo_render::fp_weapon::Element;
use dfo_render::spell_impact_fx::{Burst, ImpactKind, SpellImpactFx};
use dfo_render::{spell_flat, BillboardBatch, Gpu, Renderer, SceneData, SpellFlat, TexKey};
use dfo_scene::build::Arena2Kit;
use dfo_sysa::flight_stop::flight_stop;

/// src/systems/spellcast.js: DaggerfallMissile's speed (m/s), its sphere's radius (m) and its life (s).
pub const MISSILE_SPEED: f64 = 25.0;
pub const MISSILE_COLLIDER_RADIUS: f64 = 0.45;
pub const MISSILE_LIFESPAN_S: f64 = 8.0;
/// The most frames a spell record is probed for when its pictures go up.
const FRAMES_PROBED: u16 = 32;
/// src/systems/spellcast.js: an area's sweep radius, a touch's reach and its sphere's radius (m).
pub const EXPLOSION_RADIUS: f64 = 4.0;
const TOUCH_RANGE: f64 = 3.0;
const TOUCH_SPHERE_CAST_RADIUS: f64 = 0.25;
/// A body's height when the view states none (bodyMid's person).
const BODY_H: f64 = 1.8;
/// hostMagic.js showImpactFlash: the bloom behind the flash, its record-1 replay at 12 fps and 1.8 times the size.
const BLOOM_FPS: f64 = 12.0;
const BLOOM_SCALE: f32 = 1.8;

/// hostMagic.js SPARK_KINDS, by element: count, outward speed, extra rise, gravity, bounce, life (s), size, fps.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChunkKind {
    n: u8,
    v: f64,
    up: f64,
    g: f64,
    bounce: f64,
    life: f64,
    s: f32,
    fps: f64,
}
#[rustfmt::skip]
const CHUNK_KINDS: [ChunkKind; 5] = [
    ChunkKind { n: 4, v: 4.5, up: 4.5, g: 12.0, bounce: 0.35, life: 1.1, s: 0.30, fps: 14.0 }, // fire: hot, climbing, then drop
    ChunkKind { n: 3, v: 3.5, up: 3.0, g: 20.0, bounce: 0.15, life: 1.0, s: 0.34, fps: 8.0 }, // frost: shards, heavy
    ChunkKind { n: 3, v: 2.0, up: 2.0, g: 9.0, bounce: 0.05, life: 1.4, s: 0.32, fps: 7.0 }, // poison: slow lobs that splat
    ChunkKind { n: 4, v: 8.0, up: 2.5, g: 8.0, bounce: 0.5, life: 0.7, s: 0.24, fps: 24.0 }, // shock: fast, skittering
    ChunkKind { n: 4, v: 4.0, up: 3.5, g: 11.0, bounce: 0.3, life: 1.1, s: 0.28, fps: 12.0 }, // magic
];

/// A chunk of the element's own art (record 0) thrown out of a landing, bouncing once on the floor under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    pub element: u8,
    pub pos: [f64; 3],
    v: [f64; 3],
    ground: f64,
    pub age: f64,
    life: f64,
    fps: f64,
    size: f32,
    bounced: bool,
}

/// hostMagic.js fxKindOf: a heal's look when every effect is a gift and one of them a Heal (10) or a Regenerate (18);
/// the element's otherwise.
pub fn fx_kind(record: Option<&serde_json::Value>, element: u8) -> ImpactKind {
    let heal = record.is_some_and(|r| {
        dfo_rulesf::systems::ally_cast::ally_castable(r)
            && r["effects"].as_array().is_some_and(|l| l.iter().any(|e| matches!(e["type"].as_i64(), Some(10 | 18))))
    });
    if heal {
        ImpactKind::Heal
    } else {
        ImpactKind::of_element(element)
    }
}

/// thunderlockIds.js orbColourFrom: an RGBA picture's colour, chroma-weighted and peak-normalised (plain alpha-weighted
/// when nothing in it has colour). None for nothing drawn.
fn orb_colour(rgba: &[u8]) -> Option<[f32; 3]> {
    let (mut c, mut p) = ([0.0f64; 4], [0.0f64; 4]);
    for px in rgba.chunks_exact(4) {
        let a = f64::from(px[3]);
        if a == 0.0 {
            continue;
        }
        let [r, g, b] = [px[0], px[1], px[2]].map(f64::from);
        p = [p[0] + r * a, p[1] + g * a, p[2] + b * a, p[3] + a];
        let chroma = r.max(g).max(b) - r.min(g).min(b);
        let k = a * chroma;
        c = [c[0] + r * k, c[1] + g * k, c[2] + b * k, c[3] + k];
    }
    let w = if c[3] > 0.0 { c } else { p };
    let peak = w[0].max(w[1]).max(w[2]);
    (w[3] > 0.0 && peak > 0.0).then(|| [w[0], w[1], w[2]].map(|v| (v / peak) as f32))
}

/// A spell's range types that fly (DFU TargetTypes): SingleTargetAtRange and AreaAtRange.
pub fn flies(range_type: u8) -> bool {
    range_type == 2 || range_type == 4
}

fn element_of(e: u8) -> Element {
    match e {
        0 => Element::Fire,
        1 => Element::Cold,
        2 => Element::Poison,
        3 => Element::Shock,
        _ => Element::Magic,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Missile {
    pub element: u8,
    /// Its landing's look, and whether it bursts as an area (Area at Range).
    pub kind: ImpactKind,
    pub blast: bool,
    pub pos: [f64; 3],
    pub dir: [f64; 3],
    pub age: f64,
    /// pkg-dungeon: the spell's record and the caster's level, for a body it strikes (DEX5b `send`).
    pub spell: Option<serde_json::Value>,
    pub level: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Impact {
    pub element: u8,
    pub at: [f64; 3],
    pub age: f64,
    /// The bloom plays behind the flash (all but a heal's).
    pub bloom: bool,
}

/// An element's two records as drawn: each one's billboard size (m) and frame count (0 until its pictures are up).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Look {
    size: [[f32; 2]; 2],
    frames: [u16; 2],
}

/// The place as a flight reads it: the motor's collider over its meshes, and its drawn ground.
struct Here<'a> {
    col: Option<&'a Collider>,
    ground: &'a dyn Fn(f64, f64) -> Option<f64>,
}

impl World for Here<'_> {
    fn raycast(&self, origin: [f64; 3], dir: [f64; 3], max: f64) -> f64 {
        self.col.map_or(f64::INFINITY, |c| c.raycast(origin, dir, max, false))
    }
    fn ground_at(&self, x: f64, z: f64) -> f64 {
        (self.ground)(x, z).unwrap_or(f64::NAN)
    }
}

#[derive(Default)]
pub struct Flights {
    pub missiles: Vec<Missile>,
    pub impacts: Vec<Impact>,
    /// The place the collider was baked for, and the collider.
    baked: Option<Option<Place>>,
    collider: Option<Collider>,
    /// Each element's look, once its pictures were asked for (None: not yet).
    looks: [Option<Look>; 5],
    /// Flats were drawn last frame (the next frame clears them when none are left).
    drew: bool,
    /// The landings in light, and the chunks of art they threw.
    pub fx: SpellImpactFx,
    pub chunks: Vec<Chunk>,
    /// Each element's art colour was sampled into `fx`.
    coloured: [bool; 5],
    rolls: u32,
}

impl Flights {
    /// `releaseFrame`'s pictures: a spell at range flies from the eye along the aim; a heal on the caster rises about
    /// me; a touch sprays on the body nearest along the aim within reach (`bodies` the feet of the bodies in view, a
    /// wall between hides it); an area around the caster goes off about me. `kind` is the landing's look ([`fx_kind`]),
    /// `ground` the drawn ground's height.
    #[allow(clippy::too_many_arguments)]
    pub fn release(
        &mut self,
        range_type: u8,
        element: u8,
        kind: ImpactKind,
        eye: [f64; 3],
        dir: [f64; 3],
        bodies: &[[f64; 3]],
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let n = dir[0].hypot(dir[1]).hypot(dir[2]);
        let f = |v: [f64; 3]| v.map(|x| x as f32);
        let heal = kind == ImpactKind::Heal;
        let floor = |me: &Flights, at: [f64; 3]| Some(me.ground_under(at, ground) as f32);
        match range_type {
            0 if heal => {
                let b = Burst { ground: floor(self, eye), radius: Some(1.0), min_r: 0.45, ..Burst::default() };
                self.fx.burst(kind, f(eye), b);
            }
            1 if n > 1e-9 => {
                let dir = dir.map(|v| v / n);
                if let Some(mid) = self.touch(eye, dir, bodies) {
                    let b = if heal {
                        Burst { ground: floor(self, mid), radius: Some(0.75), ..Burst::default() }
                    } else {
                        Burst { ground: floor(self, mid), scale: 0.75, power: 0.6, ..Burst::default() }
                    };
                    self.fx.burst(kind, f(mid), b);
                }
            }
            3 => {
                let at = [eye[0], eye[1] - 1.0, eye[2]];
                let area = Burst {
                    ground: floor(self, at),
                    area: EXPLOSION_RADIUS as f32,
                    area_from: Some(f(eye)),
                    ..Burst::default()
                };
                let b = if heal { Burst { min_r: 0.5, ..area } } else { Burst { power: 1.2, ..area } };
                self.fx.burst(kind, f(at), b);
            }
            r if flies(r) && n > 1e-9 => {
                let dir = dir.map(|v| v / n);
                let blast = r == 4;
                self.missiles.push(Missile {
                    element: element.min(4),
                    kind,
                    blast,
                    pos: eye,
                    dir,
                    age: 0.0,
                    spell: None,
                    level: 1.0,
                });
            }
            _ => {}
        }
    }

    /// spellcast.js pickTouchTarget's point-centre law over the bodies in view: the middle of the one nearest along the
    /// aim within the touch's reach, a wall between hiding it (bodyMid: 0.55 of a person's height over its feet).
    fn touch(&self, eye: [f64; 3], dir: [f64; 3], bodies: &[[f64; 3]]) -> Option<[f64; 3]> {
        let mut best: Option<(f64, [f64; 3])> = None;
        for feet in bodies {
            let c = [feet[0], feet[1] + BODY_H / 2.0, feet[2]];
            let r = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]];
            let t = (r[0] * dir[0] + r[1] * dir[1] + r[2] * dir[2]).clamp(0.0, TOUCH_RANGE);
            let d = (r[0] - dir[0] * t).hypot(r[1] - dir[1] * t).hypot(r[2] - dir[2] * t);
            if d > TOUCH_SPHERE_CAST_RADIUS + 0.45 || best.is_some_and(|(bt, _)| t >= bt) {
                continue;
            }
            let l = r[0].hypot(r[1]).hypot(r[2]);
            let clear = l < 1e-9
                || self.collider.as_ref().is_none_or(|col| col.raycast(eye, r.map(|v| v / l), l, false) >= l - 1e-3);
            if clear {
                best = Some((t, [feet[0], feet[1] + BODY_H * 0.55, feet[2]]));
            }
        }
        best.map(|(_, mid)| mid)
    }

    /// hostMagic.js impactGround: the floor under `pos` - the meshes straight down, the drawn ground if higher - and
    /// never above the impact.
    fn ground_under(&self, pos: [f64; 3], ground: &dyn Fn(f64, f64) -> Option<f64>) -> f64 {
        let mut g = pos[1] - 1.2;
        if let Some(c) = &self.collider {
            let d = c.raycast(pos, [0.0, -1.0, 0.0], 30.0, false);
            if d.is_finite() {
                g = pos[1] - d + 0.05;
            }
        }
        if let Some(t) = ground(pos[0], pos[2]).filter(|t| t.is_finite() && *t < pos[1] + 0.05 && t + 0.05 > g) {
            g = t + 0.05;
        }
        if g > pos[1] {
            pos[1] - 0.05
        } else {
            g
        }
    }

    /// hostMagic.js struckSurface: the mesh face along the line of flight `u` just through the impact, its normal
    /// turned to face the shot, and where it lies.
    // shortcut: the terrain is not marched for a slope (groundHit); a burst on open ground lies level. March it when a
    // hillside impact looks wrong.
    fn struck(&self, pos: [f64; 3], u: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
        let from = [pos[0] - u[0] * 0.6, pos[1] - u[1] * 0.6, pos[2] - u[2] * 0.6];
        let (hit, n) = self.collider.as_ref()?.raycast_normal(from, u, 1.3, false);
        let n = n.filter(|_| hit.dist.is_finite())?;
        Some((n, [from[0] + u[0] * hit.dist, from[1] + u[1] * hit.dist, from[2] + u[2] * hit.dist]))
    }

    /// showImpactFlash's feel beyond the classic flash: the chunks of art and the burst in light, thrown back off what
    /// it struck and lying on it.
    fn land(&mut self, m: &Missile, at: [f64; 3], ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let gy = self.ground_under(at, ground);
        let heal = m.kind == ImpactKind::Heal;
        if !heal {
            let k = CHUNK_KINDS[m.element.min(4) as usize];
            let size = self.looks[m.element as usize].map_or(0.0, |l| l.size[0][0].max(l.size[0][1])) * k.s;
            for _ in 0..k.n {
                let a = self.roll() * std::f64::consts::TAU;
                let sp = k.v * (0.4 + self.roll() * 0.6);
                let v = [a.cos() * sp, k.up * (0.3 + self.roll() * 0.7), a.sin() * sp];
                let (fps, life) = (k.fps * (0.8 + self.roll() * 0.4), k.life * (0.7 + self.roll() * 0.5));
                self.chunks.push(Chunk {
                    element: m.element,
                    pos: at,
                    v,
                    ground: gy,
                    age: 0.0,
                    life,
                    fps,
                    size,
                    bounced: false,
                });
            }
        }
        let back = m.dir.map(|v| -v);
        let (normal, surface_at) = match self.struck(at, m.dir) {
            Some((n, s)) if !heal => (Some(n.map(|v| v as f32)), Some(s.map(|v| v as f32))),
            Some((_, s)) => (None, Some(s.map(|v| v as f32))),
            None => (None, None),
        };
        let f = |v: [f64; 3]| v.map(|x| x as f32);
        let b = Burst {
            ground: Some(gy as f32),
            back: Some(f(back)),
            power: if m.blast { 1.25 } else { 1.0 },
            radius: Some(0.8),
            area: if m.blast { EXPLOSION_RADIUS as f32 } else { 0.0 },
            area_from: m.blast.then(|| f(at)),
            normal,
            surface_at,
            ..Burst::default()
        };
        let pos = if heal { [at[0], gy, at[2]] } else { at };
        self.fx.burst(m.kind, f(pos), b);
    }

    fn roll(&mut self) -> f64 {
        self.rolls = self.rolls.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.rolls >> 8) / f64::from(1u32 << 24)
    }

    /// The collider of the place drawn, baked again when the place changes.
    pub fn bake(&mut self, place: &Option<Place>, scene: &SceneData) {
        if self.baked.as_ref() != Some(place) {
            self.baked = Some(place.clone());
            self.collider = Some(crate::hosts::dungeon::collider_of(scene));
            self.missiles.clear();
            self.impacts.clear();
            self.chunks.clear();
            self.fx.clear();
        }
    }

    /// One frame: each missile flown `dt` s (an impact where the flight law stops it, gone past its life), each
    /// impact aged and dropped once its flat has played.
    pub fn step(&mut self, dt: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let here = Here { col: self.collider.as_ref(), ground };
        let step_len = MISSILE_SPEED * dt;
        let mut landed = Vec::new();
        let mut struck = Vec::new();
        self.missiles.retain_mut(|m| {
            m.age += dt;
            let s =
                flight_stop(&here, m.pos, m.dir, step_len + MISSILE_COLLIDER_RADIUS, step_len, false, f64::INFINITY);
            if s.stop.is_finite() {
                let at = [0, 1, 2].map(|k| m.pos[k] + m.dir[k] * s.stop);
                landed.push(Impact { element: m.element, at, age: 0.0, bloom: m.kind != ImpactKind::Heal });
                struck.push((m.clone(), at));
                return false;
            }
            for k in 0..3 {
                m.pos[k] += m.dir[k] * step_len * s.advance;
            }
            m.age <= MISSILE_LIFESPAN_S
        });
        let looks = self.looks;
        self.impacts.retain_mut(|i| {
            i.age += dt;
            let frames = looks[i.element as usize].map_or(1, |l| l.frames[1].max(1));
            let fps = if i.bloom { BLOOM_FPS } else { dfo_render::fx::IMPACT_FPS as f64 };
            i.age * fps < frames as f64
        });
        self.impacts.extend(landed);
        for (m, at) in struck {
            self.land(&m, at, ground);
        }
        // the chunks' flight (stepSparks): under gravity, a bounce on the floor, then lying there till they go out
        let d = dt.min(0.05);
        self.chunks.retain_mut(|c| {
            c.age += d;
            if c.age >= c.life {
                return false;
            }
            let k = CHUNK_KINDS[c.element.min(4) as usize];
            c.v[1] -= k.g * d;
            for i in 0..3 {
                c.pos[i] += c.v[i] * d;
            }
            if c.pos[1] <= c.ground {
                c.pos[1] = c.ground;
                if !c.bounced && k.bounce > 0.1 {
                    c.v = [c.v[0] * 0.5, c.v[1].abs() * k.bounce, c.v[2] * 0.5];
                    c.bounced = true;
                } else {
                    c.v = [0.0; 3];
                }
            }
            true
        });
        self.fx.step(dt as f32);
    }

    /// This frame's spell flats, their pictures put up from ARENA2 the first time an element shows. None when there
    /// is nothing to say (no flats now nor last frame).
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        arena2: Option<&std::path::Path>,
    ) -> Option<Vec<BillboardBatch>> {
        let wanted: Vec<u8> = self
            .missiles
            .iter()
            .map(|m| m.element)
            .chain(self.impacts.iter().map(|i| i.element))
            .chain(self.chunks.iter().map(|c| c.element))
            .collect();
        for e in wanted {
            if self.looks[e as usize].is_none() {
                let (look, rgba) = arena2.map_or_else(|| (Look::default(), None), |a| put_up(gpu, renderer, a, e));
                self.looks[e as usize] = Some(look);
                // ART-COLOUR: the burst wears the colour of the element's flash (record 1), its flight's if none
                if let (false, Some(c)) = (self.coloured[e as usize], rgba.as_deref().and_then(orb_colour)) {
                    self.coloured[e as usize] = true;
                    self.fx.set_art_colour(ImpactKind::of_element(e), c);
                }
            }
        }
        let flats = self.flats();
        let say = !flats.is_empty() || self.drew;
        self.drew = !flats.is_empty();
        say.then_some(flats)
    }

    /// The flats of the missiles in flight and the impacts playing, at their records' sizes.
    pub fn flats(&self) -> Vec<BillboardBatch> {
        let look = |e: u8| self.looks[e as usize].unwrap_or_default();
        let at = |p: [f64; 3]| p.map(|v| v as f32);
        let missiles = self.missiles.iter().filter_map(|m| {
            let l = look(m.element);
            spell_flat(element_of(m.element), SpellFlat::Missile, at(m.pos), l.size[0], m.age as f32, l.frames[0])
        });
        let impacts = self.impacts.iter().flat_map(|i| {
            let l = look(i.element);
            let e = element_of(i.element);
            let flash = spell_flat(e, SpellFlat::Impact, at(i.at), l.size[1], i.age as f32, l.frames[1]);
            // the bloom: the same record at 12 fps, 1.8 times the size, behind the flash
            let age = (i.age * BLOOM_FPS / dfo_render::fx::IMPACT_FPS as f64) as f32;
            let size = l.size[1].map(|v| v * BLOOM_SCALE);
            let bloom = i.bloom.then(|| spell_flat(e, SpellFlat::Impact, at(i.at), size, age, l.frames[1])).flatten();
            bloom.into_iter().chain(flash)
        });
        // a chunk loops its element's flight record at its own pace, square at its own size
        let chunks = self.chunks.iter().filter_map(|c| {
            let l = look(c.element);
            let t = (c.age * c.fps / f64::from(dfo_render::fx::MISSILE_FPS)) as f32;
            spell_flat(element_of(c.element), SpellFlat::Missile, at(c.pos), [c.size; 2], t, l.frames[0])
        });
        missiles.chain(impacts).chain(chunks).collect()
    }
}

/// An element's two records put up (every frame each holds) and their sizes; a record ARENA2 lacks keeps 0 frames.
/// Also the picture its colour is sampled from: the flash's first frame, the flight's when the flash has none.
fn put_up(gpu: &Gpu, renderer: &mut Renderer, arena2: &std::path::Path, e: u8) -> (Look, Option<Vec<u8>>) {
    let Ok(mut kit) = Arena2Kit::new(arena2) else { return (Look::default(), None) };
    let archive = element_of(e).missile_archive();
    let mut look = Look::default();
    let sample = [1u16, 0].into_iter().find_map(|r| {
        let t = kit.texture(TexKey::new(archive, r, 0), true)?;
        orb_colour(&t.rgba).map(|_| t.rgba)
    });
    for record in 0..2u16 {
        if let Some(s) = kit.billboard_size(archive, record) {
            look.size[record as usize] = s.map(|v| v as f32);
        }
        for frame in 0..FRAMES_PROBED {
            let key = TexKey::new(archive, record, frame);
            if !renderer.has_texture(key) {
                let Some(t) = kit.texture(key, true) else { break };
                renderer.add_texture(gpu, key, t.width, t.height, &t.rgba, None);
            }
            look.frames[record as usize] = frame + 1;
        }
    }
    (look, sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_GROUND: &dyn Fn(f64, f64) -> Option<f64> = &|_, _| None;

    fn rel(f: &mut Flights, range: u8, element: u8, eye: [f64; 3], dir: [f64; 3]) {
        f.release(range, element, ImpactKind::of_element(element), eye, dir, &[], NO_GROUND);
    }

    #[test]
    fn a_touch_sprays_on_the_body_it_meets_and_nothing_on_none() {
        let mut f = Flights::default();
        let eye = [0.0, 1.6, 0.0];
        let fwd = [0.0, 0.0, 1.0];
        f.release(1, 0, ImpactKind::Fire, eye, fwd, &[[0.0, 0.0, 5.0], [3.0, 0.0, 1.0]], NO_GROUND);
        assert!(!f.fx.live(), "out of reach, off the aim: nothing met");
        f.release(1, 0, ImpactKind::Fire, eye, fwd, &[[0.0, 0.7, 2.5], [0.0, 0.7, 2.0]], NO_GROUND);
        assert!(f.fx.live() && f.missiles.is_empty());
        f.fx.step(0.01);
        let b = f.fx.build();
        // the flare at the nearer body's middle, 0.55 of its height up
        let flare =
            |z: f32| b.chunks(15).any(|c| c[11] == 3.0 && (c[2] - z).abs() < 1e-5 && (c[1] - 1.69).abs() < 1e-5);
        assert!(flare(2.0) && !flare(2.5));
    }

    #[test]
    fn an_area_goes_off_about_me_and_a_heal_on_me_rises_but_a_harm_on_me_draws_nothing() {
        let ground: &dyn Fn(f64, f64) -> Option<f64> = &|_, _| Some(0.0);
        let mut f = Flights::default();
        f.release(0, 0, ImpactKind::Fire, [0.0, 1.6, 0.0], [0.0, 0.0, 1.0], &[], ground);
        assert!(!f.fx.live());
        f.release(0, 0, ImpactKind::Heal, [0.0, 1.6, 0.0], [0.0, 0.0, 1.0], &[], ground);
        assert!(f.fx.live());
        f.fx.clear();
        f.release(3, 3, ImpactKind::Shock, [0.0, 1.6, 0.0], [0.0, 0.0, 1.0], &[], ground);
        assert!(f.fx.live() && f.missiles.is_empty());
        for _ in 0..8 {
            f.fx.step(0.05);
        }
        // the rim lies on the floor, out where a person stops being caught (4 m about the eye, 1.6 m up)
        let rim = dfo_render::spell_impact_fx::area_footprint(4.0, 1.6, 0.45, 1.8);
        let b = f.fx.build();
        assert!(b.chunks(15).any(|c| c[11] == 4.0 && (c[1] - 0.09).abs() < 1e-4 && c[6] >= rim), "a ring that wide");
    }

    #[test]
    fn a_heal_record_draws_as_a_heal() {
        use serde_json::json;
        let heal = json!({"effects": [{"type": 10, "subType": 0}]});
        assert_eq!(fx_kind(Some(&heal), 0), ImpactKind::Heal);
        assert_eq!(fx_kind(Some(&json!({"effects": [{"type": 8}]})), 3), ImpactKind::Shock);
        assert_eq!(fx_kind(None, 9), ImpactKind::Magic);
    }

    #[test]
    fn the_art_colour_is_its_coloured_pixels() {
        let red_on_grey = [255, 0, 0, 255, 128, 128, 128, 255, 0, 0, 0, 0];
        assert_eq!(orb_colour(&red_on_grey), Some([1.0, 0.0, 0.0]));
        assert_eq!(orb_colour(&[100, 100, 100, 255]), Some([1.0; 3]), "grey: the plain answer");
        assert_eq!(orb_colour(&[0, 0, 0, 0]), None);
    }

    #[test]
    fn only_a_spell_at_range_flies() {
        let mut f = Flights::default();
        for r in [0, 1, 3] {
            rel(&mut f, r, 0, [0.0; 3], [0.0, 0.0, 1.0]);
        }
        assert!(f.missiles.is_empty());
        rel(&mut f, 2, 3, [0.0; 3], [0.0, 0.0, 2.0]);
        rel(&mut f, 4, 9, [0.0; 3], [0.0, 0.0, 1.0]);
        assert_eq!(f.missiles.len(), 2);
        assert_eq!(f.missiles[0].dir, [0.0, 0.0, 1.0], "the aim is a unit");
        assert_eq!(f.missiles[1].element, 4, "an unknown element draws as magic");
    }

    #[test]
    fn a_missile_flies_at_speed_and_is_gone_past_its_life() {
        let mut f = Flights::default();
        rel(&mut f, 2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
        f.step(0.1, NO_GROUND);
        assert!((f.missiles[0].pos[0] - 2.5).abs() < 1e-9, "{:?}", f.missiles[0].pos);
        for _ in 0..80 {
            f.step(0.1, NO_GROUND);
        }
        assert!(f.missiles.is_empty() && f.impacts.is_empty(), "nothing struck: no flash");
    }

    #[test]
    fn a_missile_lands_on_the_ground_and_its_flash_plays_once() {
        let mut f = Flights::default();
        let ground: &dyn Fn(f64, f64) -> Option<f64> = &|_, _| Some(0.0);
        rel(&mut f, 4, 1, [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
        f.step(0.05, ground);
        f.step(0.05, ground);
        assert!(f.missiles.is_empty());
        assert_eq!(f.impacts.len(), 1);
        assert!(f.impacts[0].at[1].abs() < 0.05, "it lands on the ground: {:?}", f.impacts[0].at);
        let flats = f.flats();
        assert_eq!(flats.len(), 2 + 3, "the bloom, the flash and frost's three chunks");
        assert!(flats[..2].iter().all(|b| b.texture == TexKey::new(376, 1, 0)), "cold's impact record");
        assert!(flats[2..].iter().all(|b| b.texture == TexKey::new(376, 0, 0)), "the chunks: its flight record");
        assert!(f.fx.live(), "and the burst in light");
        f.step(0.1, ground);
        assert!(f.impacts.is_empty(), "a one-frame flash is done after 1/15 s");
    }

    #[test]
    fn a_fire_missile_puts_its_pictures_up_and_draws_at_its_record_size() {
        let (Ok(gpu), Some(arena2)) = (Gpu::headless(), std::env::var_os("ARENA2_PATH")) else { return };
        let mut r = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut f = Flights::default();
        rel(&mut f, 2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
        let flats = f.draw(&gpu, &mut r, Some(std::path::Path::new(&arena2))).unwrap();
        assert_eq!(flats.len(), 1);
        assert!(r.has_texture(TexKey::new(375, 0, 0)) && r.has_texture(TexKey::new(375, 1, 0)));
        assert!(flats[0].size[0] > 0.0, "{:?}", flats[0].size);
        let look = f.looks[0].unwrap();
        assert!(look.frames[0] > 0 && look.frames[1] > 1, "{look:?}");
        f.missiles.clear();
        assert_eq!(f.draw(&gpu, &mut r, None), Some(vec![]), "the last frame's flats are cleared once");
        assert_eq!(f.draw(&gpu, &mut r, None), None);
    }

    #[test]
    fn a_new_place_drops_what_flew_in_the_last() {
        let mut f = Flights::default();
        f.bake(&None, &SceneData::default());
        rel(&mut f, 2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
        f.bake(&None, &SceneData::default());
        assert_eq!(f.missiles.len(), 1, "the same place keeps it");
        f.bake(
            &Some(Place::Exterior { px: 1, py: 2, region: String::new(), location: String::new() }),
            &SceneData::default(),
        );
        assert!(f.missiles.is_empty());
    }
}
