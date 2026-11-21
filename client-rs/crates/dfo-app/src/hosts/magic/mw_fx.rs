//! Morrowind's spell effects in the world (src/scenes/mwMagicFx.js `createMwMagicFx`): the live list of running
//! effects, each on its own clock (dfo-mw `vfx`), placed by dfo-hosts `events::mw_magic_fx` (a cast or a hit at an
//! actor's feet, an area's burst, a bolt along its flight and spinning), its streams synced each frame into the
//! particles pass's VFX list (crate::world::hosted `draws.vfx`). An effect whose clock ran out, whose handle ended or
//! whose bolt has no place yet is let go; switching the effects off clears them all.
//!
//! Seam: the Morrowind catalog (combat/fpArm.js mwMagicCatalog: the spell's plan, its meshes and textures) is not in
//! the app, so no door is called yet and the list stays empty; a caller hands the spawn doors a loaded `VfxDesc`.

// shortcut: the spawn doors wait for the Morrowind catalog's caller (the cast door, the flights, the hits); drop this
// allow when the magic hosts call them.
#![allow(dead_code)]

use dfo_hosts::events::mw_magic_fx::{actor_place, area_place, bolt_place, eye_of, Affine, Body, MW_TO_PASS};
use dfo_mw::affine::Affine as MwAffine;
use dfo_mw::vfx::{vfx_capacity, Eye, Vfx, VfxDesc, VfxFrame, VfxOpts};
use dfo_render::vfx_gpu::{VfxDraw, VfxGpu, VfxStreamIn};

/// Where a running effect stands: fixed (an actor's, an area's) or a bolt that moves with its missile.
#[derive(Clone, Copy, Debug)]
enum Place {
    Fixed(Affine),
    Bolt { pos: Option<[f64; 3]>, dir: [f64; 3] },
}

struct Live {
    id: u32,
    fx: Vfx<'static>,
    capacity: Vec<(String, usize)>,
    place: Place,
    alpha: f64,
    ended: bool,
}

pub struct MwMagicFx {
    /// The Morrowind spell effects switch (uiPrefs `mwSpellEffects`, on unless set off).
    pub enabled: bool,
    live: Vec<Live>,
    clock: f64,
    next: u32,
    seed: u32,
}

impl Default for MwMagicFx {
    fn default() -> Self {
        MwMagicFx { enabled: true, live: Vec::new(), clock: 0.0, next: 1, seed: 0x9e37_79b9 }
    }
}

fn mw(a: Affine) -> MwAffine {
    MwAffine { a: a.a, t: a.t }
}

impl MwMagicFx {
    /// `spawn`: one visual running from now; its handle.
    fn spawn(
        &mut self,
        desc: &'static VfxDesc,
        texture: Option<String>,
        place: Place,
        looping: bool,
        alpha: f64,
    ) -> u32 {
        let id = self.next;
        self.next += 1;
        let fx = Vfx::new(desc, VfxOpts { texture_override: texture, looping });
        self.live.push(Live { id, fx, capacity: vfx_capacity(desc), place, alpha, ended: false });
        id
    }

    /// `atActor`: a cast's or a hit's visual at `feet` (pass space), a creature's sized off its `body`.
    pub fn at_actor(
        &mut self,
        desc: &'static VfxDesc,
        texture: Option<String>,
        feet: [f64; 3],
        body: Option<Body>,
        alpha: f64,
    ) -> u32 {
        self.spawn(desc, texture, Place::Fixed(actor_place(feet, body)), false, alpha)
    }

    /// `area`: an area's visual at `at` (pass space), at twice Daggerfall's `radius` (m).
    pub fn area(&mut self, desc: &'static VfxDesc, texture: Option<String>, at: [f64; 3], radius: f64) -> u32 {
        self.spawn(desc, texture, Place::Fixed(area_place(at, radius)), false, 1.0)
    }

    /// `bolt`: a missile's looping visual, placed by [`MwMagicFx::bolt_at`] each frame.
    pub fn bolt(&mut self, desc: &'static VfxDesc, texture: Option<String>, alpha: f64) -> u32 {
        self.spawn(desc, texture, Place::Bolt { pos: None, dir: [0.0, 0.0, -1.0] }, true, alpha)
    }

    /// The bolt `id`'s missile at `pos` flying along `dir` (pass space).
    pub fn bolt_at(&mut self, id: u32, pos: [f64; 3], dir: Option<[f64; 3]>) {
        if let Some(Place::Bolt { pos: p, dir: d }) = self.live.iter_mut().find(|l| l.id == id).map(|l| &mut l.place) {
            *p = Some(pos);
            if let Some(dir) = dir {
                *d = dir;
            }
        }
    }

    /// A handle's `end()`: let go at the next update.
    pub fn end(&mut self, id: u32) {
        self.live.iter_mut().filter(|l| l.id == id).for_each(|l| l.ended = true);
    }

    /// A load, a teleport: every effect in the old place goes.
    pub fn clear(&mut self) {
        self.live.clear();
    }

    pub fn count(&self) -> usize {
        self.live.len()
    }

    /// `update(dt)`: every effect's clock, placement and streams under the camera's `view` (column-major) at `cam`.
    /// Answers each live effect's streams for the particles pass.
    // shortcut: a VfxGpu is made afresh each frame (it holds no GPU buffer, only the frame's vertices); keep one per
    // effect if the particles pass starts keeping buffers by effect.
    pub fn update(&mut self, dt: f64, view: &[f64; 16], cam: [f64; 3]) -> Vec<VfxGpu> {
        self.clock += dt;
        if !self.enabled {
            self.clear();
            return Vec::new();
        }
        let (position, look, up) = eye_of(view, cam);
        let eye = Some(Eye { position, look, up });
        let (clock, seed) = (self.clock, &mut self.seed);
        // the particles' dice, uniform on [0, 1) (the JS's Math.random)
        let mut rolls = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            f64::from(*seed) / 4_294_967_296.0
        };
        let mut out = Vec::new();
        self.live.retain_mut(|l| {
            let place = match l.place {
                Place::Fixed(a) => Some(a),
                Place::Bolt { pos, dir } => pos.map(|p| bolt_place(p, dir, clock)),
            };
            let Some(place) = place.filter(|_| !l.ended) else { return false };
            let f = VfxFrame { place: Some(mw(place)), view: Some(mw(MW_TO_PASS)), eye };
            let r = l.fx.update(dt, &f, &mut rolls);
            if r.done {
                return false;
            }
            let streams: Vec<VfxStreamIn> = r
                .streams
                .iter()
                .map(|s| VfxStreamIn {
                    key: &s.key,
                    packed: &s.packed,
                    count: s.count,
                    texture: s.texture.as_deref(),
                    draw: VfxDraw {
                        blend: s.draw_state.blend,
                        src_blend: i32::from(s.draw_state.src_blend),
                        dst_blend: i32::from(s.draw_state.dst_blend),
                        alpha_cut: s.draw_state.alpha_cut,
                        depth_test: s.draw_state.depth_test,
                        depth_write: s.draw_state.depth_write,
                        clamp_mode: s.draw_state.clamp_mode,
                    },
                })
                .collect();
            let mut gpu = VfxGpu::default();
            let cap = |k: &str| l.capacity.iter().find(|c| c.0 == k).map(|c| c.1);
            gpu.sync(&streams, l.alpha, &cap);
            out.push(gpu);
            true
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An effect with no nodes or systems, alive for `length` seconds.
    fn desc(length: f64) -> &'static VfxDesc {
        Box::leak(Box::new(VfxDesc {
            nodes: Vec::new(),
            node_index: Default::default(),
            shapes: Vec::new(),
            particles: Vec::new(),
            length,
        }))
    }

    const VIEW: [f64; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

    #[test]
    fn effects_run_their_clocks_and_go_when_done_ended_or_unplaced() {
        let mut h = MwMagicFx::default();
        h.at_actor(desc(1.0), None, [1.0, 0.0, 2.0], None, 1.0);
        h.area(desc(0.25), None, [0.0; 3], 4.0);
        let bolt = h.bolt(desc(0.5), None, 1.0);
        assert_eq!(h.update(0.1, &VIEW, [0.0; 3]).len(), 2, "a bolt with no missile yet is let go");
        assert_eq!(h.count(), 2);
        let bolt2 = h.bolt(desc(0.5), None, 1.0);
        assert_ne!(bolt, bolt2);
        h.bolt_at(bolt2, [0.0, 1.0, 0.0], Some([0.0, 0.0, -1.0]));
        assert_eq!(h.update(0.2, &VIEW, [0.0; 3]).len(), 2, "the area's clock ran out");
        h.update(0.2, &VIEW, [0.0; 3]);
        assert_eq!(h.update(0.2, &VIEW, [0.0; 3]).len(), 2, "the bolt loops past its length");
        h.end(bolt2);
        assert_eq!(h.update(0.1, &VIEW, [0.0; 3]).len(), 1);
        h.enabled = false;
        assert!(h.update(0.1, &VIEW, [0.0; 3]).is_empty());
        assert_eq!(h.count(), 0, "switched off: all cleared");
    }
}
