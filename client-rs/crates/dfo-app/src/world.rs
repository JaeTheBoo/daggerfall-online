//! The seam where the world comes in. Today a built-in demo scene; later the network thread's state (the relay's and
//! the game server's frames, read by dfo-wire) implements [`WorldSource`]. The app only displays what it is handed.

use dfo_render::{BillboardBatch, Fog, Lighting, MeshData, MeshDraw, SceneData, TexKey};

/// A texture to upload: RGBA8, rows bottom-up (the JS's layout), with its emission map if it has one.
pub struct TextureData {
    pub key: TexKey,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub emission: Option<Vec<u8>>,
}

/// A new scene to show, replacing the last one.
pub struct WorldUpdate {
    pub textures: Vec<TextureData>,
    pub scene: SceneData,
}

/// What the window draws from. Polled once a frame; never blocks.
pub trait WorldSource {
    /// A new scene, when there is one.
    fn poll(&mut self) -> Option<WorldUpdate>;
    /// This frame's lights and fog.
    fn lighting(&self) -> Lighting;
    /// Where the camera starts: eye, yaw, pitch.
    fn start_pose(&self) -> ([f32; 3], f32, f32);
}

/// A synthetic scene for checking the renderer without game data or a server: a chequered ground, pillars and a
/// row of cut-out flats.
pub struct DemoWorld {
    sent: bool,
}

impl DemoWorld {
    pub fn new() -> Self {
        DemoWorld { sent: false }
    }
}

const GROUND: TexKey = TexKey::new(9000, 0, 0);
const STONE: TexKey = TexKey::new(9001, 0, 0);
const TREE: TexKey = TexKey::new(9002, 0, 0);

fn texture(key: TexKey, size: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> TextureData {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            rgba.extend_from_slice(&f(x, y));
        }
    }
    TextureData {
        key,
        width: size,
        height: size,
        rgba,
        emission: None,
    }
}

/// An axis-aligned box from `min` to `max`, its faces wound clockwise from outside (the mirrored world's front).
fn block(min: [f32; 3], max: [f32; 3], tex: TexKey) -> MeshData {
    let mut m = MeshData {
        positions: vec![],
        normals: vec![],
        uvs: vec![],
        indices: vec![],
        draws: vec![],
        model: dfo_render::IDENTITY,
    };
    let p = |i: usize, hi: bool| if hi { max[i] } else { min[i] };
    // Each face's corners in (u, v) order wind clockwise seen from outside in a right-handed view on a low face,
    // so counter-clockwise on the mirrored screen (a high face is turned round to match); the indices below then
    // wind them clockwise on screen, the world's front.
    for (axis, hi) in [
        (0, true),
        (0, false),
        (1, true),
        (1, false),
        (2, true),
        (2, false),
    ] {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut quad = [[0.0f32; 3]; 4];
        for (k, (a, b)) in [(false, false), (true, false), (true, true), (false, true)]
            .into_iter()
            .enumerate()
        {
            quad[k][axis] = p(axis, hi);
            quad[k][u] = p(u, a);
            quad[k][v] = p(v, b);
        }
        if hi {
            quad.reverse();
        }
        let base = (m.positions.len() / 3) as u32;
        let mut n = [0.0; 3];
        n[axis] = if hi { 1.0 } else { -1.0 };
        for c in &quad {
            m.positions.extend_from_slice(c);
            m.normals.extend_from_slice(&n);
            // One texture repeat every 2 m, so a texel is the same size on every face.
            // A side face (x) takes y as its v, so its courses run level.
            let (tu, tv) = if axis == 0 { (v, u) } else { (u, v) };
            m.uvs
                .extend_from_slice(&[(c[tu] - min[tu]) / 2.0, (c[tv] - min[tv]) / 2.0]);
        }
        m.indices
            .extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    m.draws.push(MeshDraw {
        first_index: 0,
        index_count: m.indices.len() as u32,
        texture: tex,
    });
    m
}

impl WorldSource for DemoWorld {
    fn poll(&mut self) -> Option<WorldUpdate> {
        if std::mem::replace(&mut self.sent, true) {
            return None;
        }
        let textures = vec![
            texture(GROUND, 8, |x, y| {
                if (x + y) % 2 == 0 {
                    [92, 120, 64, 255]
                } else {
                    [78, 104, 52, 255]
                }
            }),
            texture(STONE, 16, |x, y| {
                let mortar = y % 8 == 0 || (x + if (y / 8) % 2 == 0 { 0 } else { 8 }) % 16 == 0;
                if mortar {
                    [70, 66, 60, 255]
                } else {
                    [150, 140, 120, 255]
                }
            }),
            // A fir: a green triangle on a brown trunk, cut out round it.
            texture(TREE, 32, |x, y| {
                let dx = (x as i32 - 16).unsigned_abs();
                if y < 6 && dx < 2 {
                    [90, 60, 30, 255]
                } else if y >= 6 && dx * 32 < (32 - y) * 16 {
                    [40, 110, 50, 255]
                } else {
                    [0, 0, 0, 0]
                }
            }),
        ];
        let mut meshes = vec![block([-40.0, -0.5, -40.0], [40.0, 0.0, 40.0], GROUND)];
        for i in 0..5 {
            let x = -8.0 + i as f32 * 4.0;
            meshes.push(block(
                [x - 0.6, 0.0, 12.0],
                [x + 0.6, 2.0 + i as f32, 13.2],
                STONE,
            ));
        }
        let bases = (0..12)
            .map(|i| [-22.0 + i as f32 * 4.0, 0.0, 22.0 + (i % 3) as f32 * 3.0])
            .collect();
        let billboards = vec![BillboardBatch {
            texture: TREE,
            size: [3.0, 5.0],
            bases,
        }];
        Some(WorldUpdate {
            textures,
            scene: SceneData { meshes, billboards },
        })
    }

    fn lighting(&self) -> Lighting {
        let d = [0.4f32, 0.8, -0.45];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        Lighting {
            light_dir: d.map(|v| v / l),
            sun_scale: 0.7,
            ambient: [0.45; 3],
            flat_tint: [0.45; 3],
            flat_sun: [0.6; 3],
            fog: Fog::Linear {
                start: 30.0,
                end: 120.0,
            },
            fog_color: [196.0 / 255.0, 205.0 / 255.0, 224.0 / 255.0],
            ..Lighting::default()
        }
    }

    fn start_pose(&self) -> ([f32; 3], f32, f32) {
        ([0.0, 1.7, -4.0], 0.0, 0.05)
    }
}
