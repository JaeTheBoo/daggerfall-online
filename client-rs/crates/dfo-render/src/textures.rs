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
    assert_eq!(
        rgba.len(),
        (w * h * 4) as usize,
        "RGBA8 is width * height * 4 bytes"
    );
    let size = wgpu::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * 4),
            rows_per_image: Some(h),
        },
        size,
    );
    tex.create_view(&Default::default())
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
        // Point sampling, repeat: the numeric archives' FilterMode.Point (MaterialReader.cs:104).
        // shortcut: no mip chain yet, so far textures shimmer; add mips when the world draws at distance.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("texture"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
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
        let tex = upload_rgba(&gpu.device, &gpu.queue, w, h, rgba);
        let em = emission.map(|e| upload_rgba(&gpu.device, &gpu.queue, w, h, e));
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
