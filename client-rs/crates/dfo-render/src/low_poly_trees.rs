//! Port of src/render/lowPolyTreesRender.js (the low-poly trees' buffers: every mesh in one vertex buffer and one index
//! buffer, the frame's instances in a third) and src/render/lowPolyTreesGlsl.js (the billboard program's fragment half
//! of a tree, [`LPT_WGSL`]). The layout is the billboard program's mesh mode: location 0 the vertex, 1 its uv, 2 its
//! normal (f32 x 8 a vertex as trees.bin packs them: position, normal, uv), 3 and 4 the instance ([x, y, z, yaw] and
//! its scale, LPT_INSTANCE_FLOATS a tree).
// shortcut: the billboard program's mesh mode (renderer.js BB_VS, _drawLowPolyTrees) is not ported, so no pipeline
// reads these buffers yet; build it with [`LPT_VERTEX_ATTRS`] and [`LPT_INSTANCE_ATTRS`] and include [`LPT_WGSL`].

/// world/lowPolyTrees.js LPT_INSTANCE_FLOATS: [x, y, z, yaw, scale] a tree.
pub const LPT_INSTANCE_FLOATS: usize = 5;
/// The floats a vertex (position, normal, uv).
pub const LPT_VERTEX_FLOATS: usize = 8;
/// The fragment chunk (lptTexel, the crossfade and the canopy veil).
pub const LPT_WGSL: &str = include_str!("shaders/lpt.wgsl");

/// The vertex buffer's attributes: position at 0, uv at 1 (byte 24), normal at 2 (byte 12).
pub const LPT_VERTEX_ATTRS: [wgpu::VertexAttribute; 3] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 24, shader_location: 1 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 2 },
];
/// The instance buffer's attributes, one step a tree: [x, y, z, yaw] at 3, the scale at 4.
pub const LPT_INSTANCE_ATTRS: [wgpu::VertexAttribute; 2] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 3 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32, offset: 16, shader_location: 4 },
];

/// One mesh of trees.json: its first vertex, its first index and its submeshes ([index offset, count]).
#[derive(Clone, Debug, PartialEq)]
pub struct LptMesh {
    pub vertex: usize,
    pub index: usize,
    pub subs: Vec<[usize; 2]>,
}

/// The indices made whole-buffer: each mesh's u16 run plus its first vertex, as u32, and each mesh's submeshes as
/// [byte offset into the index buffer, count]. `u16s` the bin's index run (after its `vertex_bytes`).
pub fn lpt_indices(meshes: &[LptMesh], u16s: &[u16]) -> (Vec<u32>, Vec<Vec<[usize; 2]>>) {
    let total: usize = meshes.iter().flat_map(|m| m.subs.iter().map(|s| s[1])).sum();
    let mut idx = vec![0u32; total];
    let subs = meshes
        .iter()
        .map(|m| {
            m.subs
                .iter()
                .map(|&[at, n]| {
                    let start = m.index + at;
                    for k in 0..n {
                        idx[start + k] = u32::from(u16s[start + k]) + m.vertex as u32;
                    }
                    [start * 4, n]
                })
                .collect()
        })
        .collect();
    (idx, subs)
}

/// The instance buffer's capacity (floats) for `need` floats: grown by doubling, never under 1024 trees.
pub fn lpt_instance_capacity(need: usize, capacity: usize) -> usize {
    if need > capacity {
        need.max(capacity * 2).max(1024 * LPT_INSTANCE_FLOATS)
    } else {
        capacity
    }
}

/// The trees' buffers on the GPU (LowPolyTreesGpu).
pub struct LowPolyTreesGpu {
    pub vb: wgpu::Buffer,
    pub ib: wgpu::Buffer,
    pub instances: wgpu::Buffer,
    pub capacity: usize,
    /// Each mesh's submeshes, [byte offset into `ib`, count].
    pub subs: Vec<Vec<[usize; 2]>>,
}

impl LowPolyTreesGpu {
    /// From trees.json's `vertexBytes` and meshes and trees.bin (every vertex, then every index).
    pub fn new(device: &wgpu::Device, vertex_bytes: usize, meshes: &[LptMesh], bin: &[u8]) -> Self {
        let u16s: Vec<u16> = bin[vertex_bytes..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let (idx, subs) = lpt_indices(meshes, &u16s);
        let make = |data: &[u8], usage| crate::renderer::buffer(device, data, usage);
        LowPolyTreesGpu {
            vb: make(&bin[..vertex_bytes], wgpu::BufferUsages::VERTEX),
            ib: make(bytemuck::cast_slice(&idx), wgpu::BufferUsages::INDEX),
            instances: Self::instance_buffer(device, 0),
            capacity: 0,
            subs,
        }
    }

    fn instance_buffer(device: &wgpu::Device, floats: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lpt instances"),
            size: (floats.max(LPT_INSTANCE_FLOATS) * 4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// The frame's instances, `count` of them packed LPT_INSTANCE_FLOATS a tree; the buffer grows by doubling.
    pub fn set_instances(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[f32], count: usize) {
        let need = count * LPT_INSTANCE_FLOATS;
        let cap = lpt_instance_capacity(need, self.capacity);
        if cap != self.capacity {
            self.capacity = cap;
            self.instances = Self::instance_buffer(device, cap);
        }
        if need > 0 {
            queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&data[..need]));
        }
    }

    /// The instance slice from instance `first` (a run's start), for vertex buffer slot `slot`.
    pub fn point_instances<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, slot: u32, first: usize) {
        pass.set_vertex_buffer(slot, self.instances.slice((first * LPT_INSTANCE_FLOATS * 4) as u64..));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_and_capacity_match_js() {
        // node: two meshes, the second's first vertex 3 and its submeshes [0, 2] and [2, 1] (lowPolyTreesRender.js)
        let meshes = [
            LptMesh { vertex: 0, index: 0, subs: vec![[0, 3]] },
            LptMesh { vertex: 3, index: 3, subs: vec![[0, 2], [2, 1]] },
        ];
        let (idx, subs) = lpt_indices(&meshes, &[0, 1, 2, 2, 1, 0]);
        assert_eq!(idx, vec![0, 1, 2, 5, 4, 3]);
        assert_eq!(subs, vec![vec![[0, 3]], vec![[12, 2], [20, 1]]]);
        assert_eq!(lpt_instance_capacity(0, 0), 0);
        assert_eq!(lpt_instance_capacity(10, 0), 5120);
        assert_eq!(lpt_instance_capacity(6000, 5120), 10240);
        assert_eq!(lpt_instance_capacity(30000, 10240), 30000);
        assert_eq!(lpt_instance_capacity(50, 5120), 5120);
    }
}
