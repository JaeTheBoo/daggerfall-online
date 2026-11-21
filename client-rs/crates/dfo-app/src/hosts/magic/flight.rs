//! A cast's missile and its landing as the page draws them (src/scenes/hostMagic.js: `releaseFrame`'s missile, the
//! flight in `update`, and `showImpactFlash`'s classic flash). The flight is the page's picture of the cast: it flies
//! at DaggerfallMissile's speed from the eye along the aim, stops at the place's walls and ground through the one
//! flight law (dfo-sysa `flight_stop`), and plays the element's impact flat there. Whom it struck and what that did is
//! the server's (CLIENT-DECIDES in the JS), so a missile here never stops at a body.

use dfo_combat::technique::world::World;
use dfo_intent::Place;
use dfo_motor::collider::Collider;
use dfo_render::fp_weapon::Element;
use dfo_render::{spell_flat, BillboardBatch, Gpu, Renderer, SceneData, SpellFlat, TexKey};
use dfo_scene::build::Arena2Kit;
use dfo_sysa::flight_stop::flight_stop;

/// src/systems/spellcast.js: DaggerfallMissile's speed (m/s), its sphere's radius (m) and its life (s).
pub const MISSILE_SPEED: f64 = 25.0;
pub const MISSILE_COLLIDER_RADIUS: f64 = 0.45;
pub const MISSILE_LIFESPAN_S: f64 = 8.0;
/// The most frames a spell record is probed for when its pictures go up.
const FRAMES_PROBED: u16 = 32;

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
    pub pos: [f64; 3],
    pub dir: [f64; 3],
    pub age: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Impact {
    pub element: u8,
    pub at: [f64; 3],
    pub age: f64,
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
}

impl Flights {
    /// `releaseFrame`'s missile arm: a spell at range flies from the eye along the aim; any other leaves nothing to draw.
    pub fn release(&mut self, range_type: u8, element: u8, eye: [f64; 3], dir: [f64; 3]) {
        let n = dir[0].hypot(dir[1]).hypot(dir[2]);
        if flies(range_type) && n > 1e-9 {
            let dir = dir.map(|v| v / n);
            self.missiles.push(Missile { element: element.min(4), pos: eye, dir, age: 0.0 });
        }
    }

    /// The collider of the place drawn, baked again when the place changes.
    pub fn bake(&mut self, place: &Option<Place>, scene: &SceneData) {
        if self.baked.as_ref() != Some(place) {
            self.baked = Some(place.clone());
            self.collider = Some(crate::hosts::dungeon::collider_of(scene));
            self.missiles.clear();
            self.impacts.clear();
        }
    }

    /// One frame: each missile flown `dt` s (an impact where the flight law stops it, gone past its life), each
    /// impact aged and dropped once its flat has played.
    pub fn step(&mut self, dt: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let here = Here { col: self.collider.as_ref(), ground };
        let step_len = MISSILE_SPEED * dt;
        let mut landed = Vec::new();
        self.missiles.retain_mut(|m| {
            m.age += dt;
            let s =
                flight_stop(&here, m.pos, m.dir, step_len + MISSILE_COLLIDER_RADIUS, step_len, false, f64::INFINITY);
            if s.stop.is_finite() {
                let at = [0, 1, 2].map(|k| m.pos[k] + m.dir[k] * s.stop);
                landed.push(Impact { element: m.element, at, age: 0.0 });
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
            i.age * (dfo_render::fx::IMPACT_FPS as f64) < frames as f64
        });
        self.impacts.extend(landed);
    }

    /// This frame's spell flats, their pictures put up from ARENA2 the first time an element shows. None when there
    /// is nothing to say (no flats now nor last frame).
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        renderer: &mut Renderer,
        arena2: Option<&std::path::Path>,
    ) -> Option<Vec<BillboardBatch>> {
        let wanted: Vec<u8> =
            self.missiles.iter().map(|m| m.element).chain(self.impacts.iter().map(|i| i.element)).collect();
        for e in wanted {
            if self.looks[e as usize].is_none() {
                self.looks[e as usize] = Some(arena2.map_or_else(Look::default, |a| put_up(gpu, renderer, a, e)));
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
        let impacts = self.impacts.iter().filter_map(|i| {
            let l = look(i.element);
            spell_flat(element_of(i.element), SpellFlat::Impact, at(i.at), l.size[1], i.age as f32, l.frames[1])
        });
        missiles.chain(impacts).collect()
    }
}

/// An element's two records put up (every frame each holds) and their sizes; a record ARENA2 lacks keeps 0 frames.
fn put_up(gpu: &Gpu, renderer: &mut Renderer, arena2: &std::path::Path, e: u8) -> Look {
    let Ok(mut kit) = Arena2Kit::new(arena2) else { return Look::default() };
    let archive = element_of(e).missile_archive();
    let mut look = Look::default();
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
    look
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_GROUND: &dyn Fn(f64, f64) -> Option<f64> = &|_, _| None;

    #[test]
    fn only_a_spell_at_range_flies() {
        let mut f = Flights::default();
        for r in [0, 1, 3] {
            f.release(r, 0, [0.0; 3], [0.0, 0.0, 1.0]);
        }
        assert!(f.missiles.is_empty());
        f.release(2, 3, [0.0; 3], [0.0, 0.0, 2.0]);
        f.release(4, 9, [0.0; 3], [0.0, 0.0, 1.0]);
        assert_eq!(f.missiles.len(), 2);
        assert_eq!(f.missiles[0].dir, [0.0, 0.0, 1.0], "the aim is a unit");
        assert_eq!(f.missiles[1].element, 4, "an unknown element draws as magic");
    }

    #[test]
    fn a_missile_flies_at_speed_and_is_gone_past_its_life() {
        let mut f = Flights::default();
        f.release(2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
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
        f.release(4, 1, [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
        f.step(0.05, ground);
        f.step(0.05, ground);
        assert!(f.missiles.is_empty());
        assert_eq!(f.impacts.len(), 1);
        assert!(f.impacts[0].at[1].abs() < 0.05, "it lands on the ground: {:?}", f.impacts[0].at);
        assert_eq!(f.flats().len(), 1);
        assert_eq!(f.flats()[0].texture, TexKey::new(376, 1, 0), "cold's impact record");
        f.step(0.1, ground);
        assert!(f.impacts.is_empty(), "a one-frame flash is done after 1/15 s");
    }

    #[test]
    fn a_fire_missile_puts_its_pictures_up_and_draws_at_its_record_size() {
        let (Ok(gpu), Some(arena2)) = (Gpu::headless(), std::env::var_os("ARENA2_PATH")) else { return };
        let mut r = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
        let mut f = Flights::default();
        f.release(2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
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
        f.release(2, 0, [0.0; 3], [1.0, 0.0, 0.0]);
        f.bake(&None, &SceneData::default());
        assert_eq!(f.missiles.len(), 1, "the same place keeps it");
        f.bake(
            &Some(Place::Exterior { px: 1, py: 2, region: String::new(), location: String::new() }),
            &SceneData::default(),
        );
        assert!(f.missiles.is_empty());
    }
}
