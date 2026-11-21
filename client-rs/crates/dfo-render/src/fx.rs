//! The effects drawn over the world each frame, after every world pass, in the JS's order: the spell missiles and
//! their impact flashes (classic flats, drawn with the world's flats), the rain or snow (`precip.rs`), a landing
//! spell's light (`spell_impact_fx.rs`), the kill effects' two layers (`kill_fx.rs`), then the screen: the first-person weapon and hands (`fp_weapon.rs`) and the
//! full-screen tints (`screen.rs`), in the order the caller lists them. The caller hands one [`FxFrame`] a frame to
//! `Renderer::set_fx`; it says what to show and decides nothing.

use std::ops::Range;

use crate::fp_weapon::{Element, ScreenSprite};
use crate::kill_fx::{KillLayers, KFX_FLOATS, KFX_MAX_INSTANCES};
use crate::precip::{seed_volume, PrecipClock, PrecipMode};
use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};
use crate::scene::BillboardBatch;
use crate::spell_impact_fx::{FX_FLOATS, FX_MAX_INSTANCES};
use crate::textures::{TexKey, TextureStore};
use crate::Gpu;

/// One frame's effects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FxFrame {
    /// What falls, and the host's clock in seconds (the fall keeps its own origin from it).
    pub precip: Option<(PrecipMode, f64)>,
    /// The kill effects' instances (`KillFx::build`).
    pub kill: KillLayers,
    /// A landing spell's instances (`SpellImpactFx::build`), added onto the frame.
    pub spell: Vec<f32>,
    /// World flats drawn as the scene's cut-out flats: the spell missiles and impacts ([`spell_flat`]).
    pub flats: Vec<BillboardBatch>,
    /// Screen pictures and fills, drawn last in this order: the weapon or hands, then the tints.
    pub sprites: Vec<ScreenSprite>,
}

/// Which of a missile archive's two records (DaggerfallMissile: record 0 flies, record 1 is the impact).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellFlat {
    Missile,
    Impact,
}

/// DaggerfallMissile.cs:44-45: the flying missile at 5 frames a second, the one-shot impact at 15
/// (src/render/flatAnimation.js MISSILE_FPS, IMPACT_FPS).
pub const MISSILE_FPS: f32 = 5.0;
pub const IMPACT_FPS: f32 = 15.0;

/// A classic spell flat (TEXTURE.375..379), `seconds` into its life: a missile loops its record, an impact plays
/// once and answers None after. A missile is centred on its position (no AlignToBase, DaggerfallMissile.cs:601),
/// so its base is half its height under `centre`. `size` is the record's billboard size, `frames` its frame count.
pub fn spell_flat(
    element: Element,
    kind: SpellFlat,
    centre: [f32; 3],
    size: [f32; 2],
    seconds: f32,
    frames: u16,
) -> Option<BillboardBatch> {
    let frames = frames.max(1) as u32;
    let (record, frame) = match kind {
        SpellFlat::Missile => (0, (seconds.max(0.0) * MISSILE_FPS) as u32 % frames),
        SpellFlat::Impact => (1, (seconds.max(0.0) * IMPACT_FPS) as u32),
    };
    if frame >= frames {
        return None;
    }
    Some(BillboardBatch {
        crack: None,
        texture: TexKey::new(element.missile_archive(), record, frame as u16),
        size,
        bases: vec![[centre[0], centre[1] - size[1] / 2.0, centre[2]]],
    })
}

const KILL_LAYER_BYTES: u64 = (KFX_MAX_INSTANCES * KFX_FLOATS * 4) as u64;
const SPELL_BYTES: u64 = (FX_MAX_INSTANCES * FX_FLOATS * 4) as u64;

pub(crate) struct FxPass {
    precip: wgpu::RenderPipeline,
    precip_vbuf: wgpu::Buffer,
    precip_ibuf: wgpu::Buffer,
    precip_ubuf: wgpu::Buffer,
    precip_bg: wgpu::BindGroup,
    /// The fall's uniform block; `prepare` writes it with the target's height.
    precip_block: [f32; 16],
    clock: PrecipClock,
    /// The particles this frame draws, 0 for none.
    precip_count: u32,
    /// The blended layer's pipeline and the added layer's.
    kill: [wgpu::RenderPipeline; 2],
    kill_quad: wgpu::Buffer,
    kill_inst: [wgpu::Buffer; 2],
    kill_count: [u32; 2],
    spell: wgpu::RenderPipeline,
    spell_inst: wgpu::Buffer,
    spell_count: u32,
    screen: wgpu::RenderPipeline,
    sprites: Vec<ScreenSprite>,
    screen_vbuf: Option<wgpu::Buffer>,
    screen_draws: Vec<(Range<u32>, Option<TexKey>)>,
}

impl FxPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        tex_layout: &wgpu::BindGroupLayout,
    ) -> FxPass {
        // blendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA): the same factors for the alpha channel too.
        let over = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let alpha = Some(wgpu::BlendState { color: over, alpha: over });
        // src/render/precipitation.js: blend src-alpha, depth-tested, no depth writes, both faces.
        let precip_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let (precip_ubuf, precip_bg) = uniform_group(device, &precip_layout, &[0u8; 64]);
        let precip_mod = shader(device, "precip", include_str!("shaders/precip.wgsl"));
        let precip = pipeline(
            device,
            format,
            PipeDesc {
                label: "precip",
                module: &precip_mod,
                layouts: &[frame_layout, &precip_layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: alpha,
            },
        );
        let (verts, idx) = seed_volume();
        let precip_vbuf = buffer(device, bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX);
        let precip_ibuf = buffer(device, bytemuck::cast_slice(&idx), wgpu::BufferUsages::INDEX);

        // src/render/killFx.js: both layers depth-tested, never written; premultiplied over, then added.
        let premul = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let src = include_str!("shaders/kill_fx.wgsl");
        let kill_pipe = |label: &str, body: &str, blend: wgpu::BlendState| {
            let module = shader(device, label, body);
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &[frame_layout],
                    buffers: &[
                        Some(wgpu::VertexBufferLayout {
                            array_stride: 8,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                        }),
                        Some(wgpu::VertexBufferLayout {
                            array_stride: (KFX_FLOATS * 4) as u64,
                            step_mode: wgpu::VertexStepMode::Instance,
                            attributes: &wgpu::vertex_attr_array![
                                1 => Float32x4, 2 => Float32x2, 3 => Float32x4, 4 => Float32x3, 5 => Float32x3
                            ],
                        }),
                    ],
                    cull: None,
                    depth_write: false,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend: Some(blend),
                },
            )
        };
        let kill = [
            kill_pipe("kill fx", src, premul),
            kill_pipe(
                "kill fx added",
                &src.replace("const ADD: bool = false;", "const ADD: bool = true;"),
                wgpu::BlendState { color: add, alpha: add },
            ),
        ];
        const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
        let kill_quad = buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX);
        let inst = || {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("kill fx instances"),
                size: KILL_LAYER_BYTES,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        // src/render/spellImpactFx.js SpellImpactPass: added (ONE, ONE), depth-tested, never written, both faces.
        let spell_mod = shader(device, "spell impact", include_str!("shaders/spell_impact.wgsl"));
        let spell = pipeline(
            device,
            format,
            PipeDesc {
                label: "spell impact",
                module: &spell_mod,
                layouts: &[frame_layout],
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: (FX_FLOATS * 4) as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            1 => Float32x3, 2 => Float32x3, 3 => Float32x4, 4 => Float32x2, 5 => Float32x3
                        ],
                    }),
                ],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(wgpu::BlendState { color: add, alpha: add }),
            },
        );
        let spell_inst = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spell impact instances"),
            size: SPELL_BYTES,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // The screen quads: no depth test, alpha blended (drawScreenQuad blends a solid under alpha 1).
        let screen_mod = shader(device, "screen", include_str!("shaders/screen.wgsl"));
        let screen = pipeline(
            device,
            format,
            PipeDesc {
                label: "screen",
                module: &screen_mod,
                layouts: &[frame_layout, tex_layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 32,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Always,
                blend: alpha,
            },
        );
        FxPass {
            precip,
            precip_vbuf,
            precip_ibuf,
            precip_ubuf,
            precip_bg,
            precip_block: [0.0; 16],
            clock: PrecipClock::default(),
            precip_count: 0,
            kill,
            kill_quad,
            kill_inst: [inst(), inst()],
            kill_count: [0, 0],
            spell,
            spell_inst,
            spell_count: 0,
            screen,
            sprites: Vec::new(),
            screen_vbuf: None,
            screen_draws: Vec::new(),
        }
    }

    /// Take this frame's effects (the flats go to the renderer's flats, not here).
    pub(crate) fn set(&mut self, gpu: &Gpu, f: &FxFrame) {
        self.precip_count = 0;
        if let Some((mode, now)) = f.precip {
            let p = mode.profile();
            let t = self.clock.seconds(now);
            #[rustfmt::skip]
            let block: [f32; 16] = [
                p.box_size[0], p.box_size[1], p.box_size[2], p.fall,
                p.slant[0], p.slant[1], p.size[0], p.size[1],
                p.color[0], p.color[1], p.color[2], p.color[3],
                t, p.drift, if mode == PrecipMode::Snow { 1.0 } else { 0.0 }, 0.0,
            ];
            self.precip_block = block;
            self.precip_count = p.count;
        }
        for (k, layer) in [&f.kill.alpha, &f.kill.add].into_iter().enumerate() {
            let n = (layer.len() / KFX_FLOATS).min(KFX_MAX_INSTANCES);
            if n > 0 {
                gpu.queue.write_buffer(&self.kill_inst[k], 0, bytemuck::cast_slice(&layer[..n * KFX_FLOATS]));
            }
            self.kill_count[k] = n as u32;
        }
        let n = (f.spell.len() / FX_FLOATS).min(FX_MAX_INSTANCES);
        if n > 0 {
            gpu.queue.write_buffer(&self.spell_inst, 0, bytemuck::cast_slice(&f.spell[..n * FX_FLOATS]));
        }
        self.spell_count = n as u32;
        self.sprites = f.sprites.clone();
    }

    /// Lay this frame's sprites out for a `width` x `height` target.
    pub(crate) fn prepare(&mut self, gpu: &Gpu, textures: &TextureStore, width: u32, height: u32) {
        if self.precip_count > 0 {
            self.precip_block[15] = height as f32;
            gpu.queue.write_buffer(&self.precip_ubuf, 0, bytemuck::cast_slice(&self.precip_block));
        }
        self.screen_draws.clear();
        self.screen_vbuf = None;
        if self.sprites.is_empty() {
            return;
        }
        let (w, h) = (width as f32, height as f32);
        let mut verts: Vec<f32> = Vec::with_capacity(self.sprites.len() * 48);
        for (i, s) in self.sprites.iter().enumerate() {
            let [x, y, sw, sh] = s.rect;
            let [u0, v0, u1, v1] = s.uv;
            // Pixel rect (top-left origin) to NDC; v flipped onto the store's bottom-up rows.
            let ndc = |px: f32, py: f32| [px / w * 2.0 - 1.0, 1.0 - py / h * 2.0];
            let corner = |cx: f32, cy: f32| {
                let p = ndc(x + cx * sw, y + cy * sh);
                let u = u0 + (u1 - u0) * cx;
                let v = 1.0 - (v0 + (v1 - v0) * cy);
                [p[0], p[1], u, v]
            };
            for (cx, cy) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                verts.extend_from_slice(&corner(cx, cy));
                verts.extend_from_slice(&s.color);
            }
            let at = i as u32 * 6;
            self.screen_draws.push((at..at + 6, s.texture));
        }
        // A frame still loading draws nothing, as the JS returns with no texture (the store's white would show).
        self.screen_draws.retain(|(_, k)| k.is_none_or(|key| textures.contains(key)));
        self.screen_vbuf = Some(buffer(&gpu.device, bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX));
    }

    /// The world-space effects: the fall, a landing spell's light, then the kill effects' layers. Group 0 (the frame) is bound by the caller.
    pub(crate) fn draw_world(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.precip_count > 0 {
            pass.set_pipeline(&self.precip);
            pass.set_bind_group(1, &self.precip_bg, &[]);
            pass.set_vertex_buffer(0, self.precip_vbuf.slice(..));
            pass.set_index_buffer(self.precip_ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.precip_count * 6, 0, 0..1);
        }
        if self.spell_count > 0 {
            pass.set_pipeline(&self.spell);
            pass.set_vertex_buffer(0, self.kill_quad.slice(..));
            pass.set_vertex_buffer(1, self.spell_inst.slice(..));
            pass.draw(0..6, 0..self.spell_count);
        }
        for k in 0..2 {
            if self.kill_count[k] > 0 {
                pass.set_pipeline(&self.kill[k]);
                pass.set_vertex_buffer(0, self.kill_quad.slice(..));
                pass.set_vertex_buffer(1, self.kill_inst[k].slice(..));
                pass.draw(0..6, 0..self.kill_count[k]);
            }
        }
    }

    /// The screen's pictures and fills, last of all.
    pub(crate) fn draw_screen(&self, pass: &mut wgpu::RenderPass<'_>, textures: &TextureStore) {
        let Some(vbuf) = &self.screen_vbuf else { return };
        pass.set_pipeline(&self.screen);
        pass.set_vertex_buffer(0, vbuf.slice(..));
        for (range, key) in &self.screen_draws {
            let bg = match key {
                Some(k) => textures.get(*k),
                None => textures.white(),
            };
            pass.set_bind_group(1, bg, &[]);
            pass.draw(range.clone(), 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missiles_loop_and_impacts_end() {
        let m = spell_flat(Element::Fire, SpellFlat::Missile, [1.0, 2.0, 3.0], [0.5, 0.4], 1.1, 5).unwrap();
        assert_eq!(m.texture, TexKey::new(375, 0, 0)); // 5.5 frames in, of 5
        assert_eq!(m.bases, vec![[1.0, 1.8, 3.0]]);
        let i = spell_flat(Element::Magic, SpellFlat::Impact, [0.0; 3], [1.0, 1.0], 0.2, 5).unwrap();
        assert_eq!(i.texture, TexKey::new(379, 1, 3));
        assert!(spell_flat(Element::Magic, SpellFlat::Impact, [0.0; 3], [1.0, 1.0], 0.34, 5).is_none());
    }
}
