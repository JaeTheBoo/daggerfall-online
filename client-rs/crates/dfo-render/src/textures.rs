//! The texture store: one GPU texture per (archive, record, frame), each with its emission map, as the JS binds one
//! texture a draw. The caller hands RGBA8 in the JS's layout: rows bottom-up (row 0 is the image's bottom, v = 0),
//! as the JS's readers flip them for the mesh path's negated-V convention.

use std::collections::HashMap;

/// A texture's key: the TEXTURE.nnn archive, its record, the record's frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TexKey {
    pub archive: u16,
    pub record: u16,
    pub frame: u16,
}

impl TexKey {
    pub const fn new(archive: u16, record: u16, frame: u16) -> Self {
        TexKey {
            archive,
            record,
            frame,
        }
    }
}

pub(crate) struct TextureStore {
    pub(crate) layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    black: wgpu::TextureView,
    white: wgpu::BindGroup,
    entries: HashMap<TexKey, wgpu::BindGroup>,
}

pub(crate) fn upload_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    w: u32,
    h: u32,
    rgba: &[u8],
) -> wgpu::TextureView {
    upload_levels(device, queue, &[(w, h, rgba.to_vec())])
}

/// A world texture with its whole mip chain (renderer.js uploadTexture/uploadEmissionTexture: generateMipmap on every
/// numeric archive's picture, DFU's TextureReader `mipMaps = true`).
pub(crate) fn upload_mipped(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    w: u32,
    h: u32,
    rgba: &[u8],
) -> wgpu::TextureView {
    upload_levels(device, queue, &mip_chain(w, h, rgba))
}

fn upload_levels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    levels: &[(u32, u32, Vec<u8>)],
) -> wgpu::TextureView {
    let (w, h, rgba) = &levels[0];
    assert_eq!(
        rgba.len(),
        (w * h * 4) as usize,
        "RGBA8 is width * height * 4 bytes"
    );
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: *w,
            height: *h,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (level, (lw, lh, data)) in levels.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(lw * 4),
                rows_per_image: Some(*lh),
            },
            wgpu::Extent3d {
                width: *lw,
                height: *lh,
                depth_or_array_layers: 1,
            },
        );
    }
    tex.create_view(&Default::default())
}

/// The mip chain GL's generateMipmap makes: each level half the last (floored, at least 1), each texel the mean of
/// the 2x2 block under it (a block past an odd edge takes the edge texel again), every channel alpha included.
/// Level 0 is `rgba` itself.
pub fn mip_chain(w: u32, h: u32, rgba: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let mut levels = vec![(w, h, rgba.to_vec())];
    while let Some((pw, ph, prev)) = levels.last().filter(|(pw, ph, _)| *pw > 1 || *ph > 1) {
        let (pw, ph) = (*pw, *ph);
        let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
        let mut next = Vec::with_capacity((nw * nh * 4) as usize);
        for y in 0..nh {
            for x in 0..nw {
                let (x0, y0) = ((x * 2).min(pw - 1), (y * 2).min(ph - 1));
                let (x1, y1) = ((x * 2 + 1).min(pw - 1), (y * 2 + 1).min(ph - 1));
                for c in 0..4 {
                    let at = |xx: u32, yy: u32| prev[((yy * pw + xx) * 4 + c) as usize] as u32;
                    next.push(((at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1) + 2) / 4) as u8);
                }
            }
        }
        levels.push((nw, nh, next));
    }
    levels
}

impl TextureStore {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture"),
            entries: &[
                tex_entry(0),
                tex_entry(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        // Point sampling over the mip chain, repeat: the numeric archives' FilterMode.Point (MaterialReader.cs:104),
        // renderer.js's NEAREST_MIPMAP_NEAREST min and NEAREST mag. A one-texel line dissolves with distance
        // instead of shimmering.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("texture"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let black = upload_rgba(device, queue, 1, 1, &[0, 0, 0, 255]);
        let white_view = upload_rgba(device, queue, 1, 1, &[255; 4]);
        let white = bind(device, &layout, &sampler, &white_view, &black);
        TextureStore {
            layout,
            sampler,
            black,
            white,
            entries: HashMap::new(),
        }
    }

    pub(crate) fn insert(
        &mut self,
        gpu: &crate::Gpu,
        key: TexKey,
        w: u32,
        h: u32,
        rgba: &[u8],
        emission: Option<&[u8]>,
    ) {
        // The emission map carries the same chain: the shader subtracts one from the other at one level.
        let tex = upload_mipped(&gpu.device, &gpu.queue, w, h, rgba);
        let em = emission.map(|e| upload_mipped(&gpu.device, &gpu.queue, w, h, e));
        let bg = bind(
            &gpu.device,
            &self.layout,
            &self.sampler,
            &tex,
            em.as_ref().unwrap_or(&self.black),
        );
        self.entries.insert(key, bg);
    }

    pub(crate) fn contains(&self, key: TexKey) -> bool {
        self.entries.contains_key(&key)
    }

    /// Plain white: a screen fill's texture.
    pub(crate) fn white(&self) -> &wgpu::BindGroup {
        &self.white
    }

    /// The key's bind group, or plain white when the caller never uploaded it (a missing texture shows lit white).
    pub(crate) fn get(&self, key: TexKey) -> &wgpu::BindGroup {
        self.entries.get(&key).unwrap_or(&self.white)
    }
}

fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    tex: &wgpu::TextureView,
    emission: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(tex),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(emission),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}
