//! Port of src/render/vfxGpu.js: one running Morrowind effect's streams on the GPU. dfo-mw's vfx.rs answers an
//! effect's frame as packed streams in the particle program's format; this keeps one particle effect a stream key,
//! sized once for the most the stream can need, its draw state and texture the stream's each frame, an ally's effect
//! faded to its share (vfx_fade), and the textures it asked for, so its release frees exactly those.
//!
//! Left to the host: the GPU buffers and textures themselves (renderer.js createParticleEffect,
//! updateParticleEffect, createCharacterTexture with dfo-mw texture.rs wrap_modes). An effect here is data the host
//! draws: its capacity in quads, its state, this frame's vertices, the (file, clamp) texture it samples.

/// A stream's floats a vertex, and where its colour starts in them.
pub const VFX_VERTEX_FLOATS: usize = 12;
pub const VFX_COLOR_AT: usize = 7;

/// A stream's quads at `alpha` of themselves into `out`: each vertex's alpha, and its colour too where the blend
/// adds the source as it is (`src_blend` 0, ONE).
pub fn vfx_fade(packed: &[f32], count: usize, alpha: f64, src_blend: i32, out: &mut [f32]) {
    let n = count * VFX_VERTEX_FLOATS;
    out[..n].copy_from_slice(&packed[..n]);
    let fade = |x: &mut f32| *x = (*x as f64 * alpha) as f32;
    for v in 0..count {
        let o = v * VFX_VERTEX_FLOATS + VFX_COLOR_AT;
        if src_blend == 0 {
            out[o..o + 3].iter_mut().for_each(fade);
        }
        fade(&mut out[o + 3]);
    }
}

/// A stream's draw state (dfo-mw particles.rs DrawState's fields the pass reads).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VfxDraw {
    pub blend: bool,
    pub src_blend: i32,
    pub dst_blend: i32,
    pub alpha_cut: f64,
    pub depth_test: bool,
    pub depth_write: bool,
    pub clamp_mode: u32,
}

impl Default for VfxDraw {
    /// The JS's defaults for a stream with no draw state.
    fn default() -> Self {
        VfxDraw {
            blend: false,
            src_blend: 6,
            dst_blend: 7,
            alpha_cut: 0.0,
            depth_test: true,
            depth_write: true,
            clamp_mode: 3,
        }
    }
}

/// One stream of this frame (dfo-mw vfx.rs Stream).
pub struct VfxStreamIn<'a> {
    pub key: &'a str,
    pub packed: &'a [f32],
    pub count: usize,
    pub texture: Option<&'a str>,
    pub draw: VfxDraw,
}

/// One particle effect: what the host's particle pass draws.
#[derive(Clone, Debug, PartialEq)]
pub struct VfxEffect {
    pub key: String,
    /// Quads the effect's buffer holds (made once).
    pub quads: usize,
    pub draw: VfxDraw,
    /// The (file, clamp mode) texture it samples, None for none.
    pub texture: Option<(String, u32)>,
    pub hidden: bool,
    /// This frame's vertices and their count.
    pub verts: Vec<f32>,
    pub count: usize,
}

/// One running effect's streams (createVfxGpu).
#[derive(Default)]
pub struct VfxGpu {
    pub effects: Vec<VfxEffect>,
    /// Every (file, clamp) texture asked for, first-asked first: the host makes each once.
    pub textures: Vec<(String, u32)>,
    pub released: bool,
}

impl VfxGpu {
    /// This frame's streams. `capacity` the most vertices a stream key can need (vfxCapacity); `alpha` the
    /// effect's share of itself. Answers the live effects' indices in stream order; a stream absent this frame
    /// is hidden, not freed.
    pub fn sync(
        &mut self,
        streams: &[VfxStreamIn],
        alpha: f64,
        capacity: &dyn Fn(&str) -> Option<usize>,
    ) -> Vec<usize> {
        if self.released {
            return Vec::new();
        }
        let mut live = Vec::new();
        for s in streams {
            let i = match self.effects.iter().position(|e| e.key == s.key) {
                Some(i) => i,
                None => {
                    let vertices = capacity(s.key).unwrap_or(s.count);
                    self.effects.push(VfxEffect {
                        key: s.key.to_string(),
                        quads: vertices.max(s.count).div_ceil(6),
                        draw: s.draw,
                        texture: None,
                        hidden: false,
                        verts: Vec::new(),
                        count: 0,
                    });
                    self.effects.len() - 1
                }
            };
            let texture = s.texture.map(|f| (f.to_string(), s.draw.clamp_mode));
            if let Some(t) = &texture {
                if !self.textures.contains(t) {
                    self.textures.push(t.clone());
                }
            }
            let e = &mut self.effects[i];
            e.texture = texture;
            e.draw = s.draw;
            e.hidden = false;
            let n = s.count * VFX_VERTEX_FLOATS;
            e.verts.resize(n, 0.0);
            if alpha < 1.0 && s.count > 0 {
                let src = if e.draw.blend { e.draw.src_blend } else { -1 };
                vfx_fade(s.packed, s.count, alpha, src, &mut e.verts);
            } else {
                e.verts.copy_from_slice(&s.packed[..n]);
            }
            e.count = s.count;
            live.push(i);
        }
        for (i, e) in self.effects.iter_mut().enumerate() {
            if !live.contains(&i) {
                e.hidden = true;
            }
        }
        live
    }

    /// Frees the effects; answers the textures this asked for, for the host to free.
    pub fn release(&mut self) -> Vec<(String, u32)> {
        if self.released {
            return Vec::new();
        }
        self.released = true;
        self.effects.clear();
        std::mem::take(&mut self.textures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_make_effects_once_and_hide_the_absent() {
        let packed = vec![1f32; 6 * VFX_VERTEX_FLOATS];
        let s = |key| VfxStreamIn { key, packed: &packed, count: 6, texture: Some("a.dds"), draw: VfxDraw::default() };
        let mut g = VfxGpu::default();
        let cap = |k: &str| (k == "x").then_some(20);
        assert_eq!(g.sync(&[s("x"), s("y")], 1.0, &cap), vec![0, 1]);
        assert_eq!((g.effects[0].quads, g.effects[1].quads), (4, 1));
        assert_eq!(g.sync(&[s("y")], 0.5, &cap), vec![1]);
        assert!(g.effects[0].hidden && !g.effects[1].hidden);
        assert_eq!(g.effects[1].verts[VFX_COLOR_AT + 3], 0.5);
        assert_eq!(g.effects[1].verts[VFX_COLOR_AT], 1.0);
        assert_eq!(g.release(), vec![("a.dds".to_string(), 3)]);
        assert!(g.sync(&[s("x")], 1.0, &cap).is_empty());
    }
}
