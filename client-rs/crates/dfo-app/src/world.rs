//! Textures for the renderer, and the built-in demo scene shown when no place is given: it checks the renderer
//! without game data or a server.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use dfo_assets::baseimage::get_window_colors32;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_hosts::street::is_exterior_window;
use dfo_intent::Pose;
use dfo_render::{BillboardBatch, Fog, Lighting, MeshData, MeshDraw, SceneData, TexKey};
use dfo_scene::build::read_arena2;

use crate::places::{Kind, Loaded};

pub mod boats;
pub mod deep;
pub mod dragon_sky;
pub mod eg_lamps;
// shortcut: the naval host and the living world host that call these are not in dfo-app yet; drop the allow once
// client.rs wires them.
#[allow(dead_code)]
pub mod fishing_fleet;
pub mod frame;
// pkg-worldhosts-passes
#[allow(dead_code)]
pub mod held_deliveries;
pub mod hosted;
#[allow(dead_code)]
pub mod living_books;
#[allow(dead_code)]
pub mod living_index;
#[allow(dead_code)]
pub mod living_lanes;
#[allow(dead_code)]
pub mod living_trips;
#[allow(dead_code)]
pub mod naval_haul;
// shortcut: as above, the naval host that stands the sea's entries is not in dfo-app yet.
#[allow(dead_code)]
pub mod naval_rams;
pub mod online;
#[allow(dead_code)]
pub mod passage;
#[allow(dead_code)]
pub mod passage_quay;
pub mod scenes;
#[allow(dead_code)]
pub mod sea_decks;
pub mod seams;
pub mod season_sites;
pub mod sections;
// shortcut: the living world host that lays sites and runs quests is not in dfo-app yet.
pub mod poi_solids;
#[allow(dead_code)]
pub mod sites;
pub mod stream;
pub mod tamriel_places;
pub mod tamriel_trace;
// pkg-dungeon
pub mod cyrodiil_zone;
pub mod telegraph;
// pkg-winrows-poistars
pub mod theatre_stars;
pub mod theatres;
// shortcut: hosts/naval stands and steers the fleet; its flagship's end (`ended`) waits on the sea fight, which is not
// stood in dfo-app. Drop the allow once a sinking or a boarding calls it.
#[allow(dead_code)]
pub mod treasure_fleet;
#[allow(dead_code)]
pub mod veil_party;
// shortcut: dfo-app has no travel view frame yet to ask the list; drop the allow once the view calls it.
#[allow(dead_code)]
pub mod travel_dungeons;
pub mod view_shake;
pub mod wind;
// pkg-winrows-wtworld
pub mod rocket_voice;
pub mod yard_draw;
pub mod yards_host;

/// A texture to upload: RGBA8, rows bottom-up (the JS's layout), with its window mask if it is a window (its glass
/// wears the window style), or its own emission map (`glow`, drawn as it is).
pub struct TextureData {
    pub key: TexKey,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub window: Option<Vec<u8>>,
    pub glow: Option<Vec<u8>>,
}

impl TextureData {
    pub fn plain(key: TexKey, width: u32, height: u32, rgba: Vec<u8>) -> TextureData {
        TextureData { key, width, height, rgba, window: None, glow: None }
    }
}

/// Each texture a mesh of `scene` draws that DFU names a window (dfo-hosts `is_exterior_window`) gets its mask: white
/// where its bitmap holds palette index 0xff (GetWindowColors32). A flat never does (DFU's billboards wear no window
/// emission), and a record that will not read keeps none and draws as plain wall.
pub fn add_window_masks(arena2: &Path, textures: &mut [TextureData], scene: &SceneData) {
    let walls: HashSet<TexKey> = scene.meshes.iter().flat_map(|m| m.draws.iter().map(|d| d.texture)).collect();
    let mut files: HashMap<u16, Option<Vec<u8>>> = HashMap::new();
    let windows =
        textures.iter_mut().filter(|t| walls.contains(&t.key) && is_exterior_window(t.key.archive, t.key.record));
    for t in windows {
        let name = tex_name(t.key.archive as u32);
        let Some(bytes) = files.entry(t.key.archive).or_insert_with(|| read_arena2(arena2, &name).ok()) else {
            continue;
        };
        let mask = TextureFile::load(bytes, &name, None)
            .ok()
            .and_then(|f| f.bitmap(t.key.record as i32, t.key.frame as i32).ok().flatten())
            .and_then(|b| get_window_colors32(&b, 0xff).ok());
        t.window = mask.filter(|m| m.width as u32 == t.width && m.height as u32 == t.height).map(|m| m.colors);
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
    TextureData { key, width: size, height: size, rgba, window: None, glow: None }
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
    for (axis, hi) in [(0, true), (0, false), (1, true), (1, false), (2, true), (2, false)] {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut quad = [[0.0f32; 3]; 4];
        for (k, (a, b)) in [(false, false), (true, false), (true, true), (false, true)].into_iter().enumerate() {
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
            m.uvs.extend_from_slice(&[(c[tu] - min[tu]) / 2.0, (c[tv] - min[tv]) / 2.0]);
        }
        m.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    m.draws.push(MeshDraw { first_index: 0, index_count: m.indices.len() as u32, texture: tex });
    m
}

/// Where the demo's camera starts.
pub const DEMO_ENTRY: Pose = Pose { eye: [0.0, 1.7, -4.0], yaw: 0.0, pitch: 0.05 };

/// A synthetic scene: a chequered ground, pillars and a row of cut-out flats.
pub fn demo() -> Loaded {
    let textures = vec![
        texture(GROUND, 8, |x, y| if (x + y) % 2 == 0 { [92, 120, 64, 255] } else { [78, 104, 52, 255] }),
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
        meshes.push(block([x - 0.6, 0.0, 12.0], [x + 0.6, 2.0 + i as f32, 13.2], STONE));
    }
    let bases = (0..12).map(|i| [-22.0 + i as f32 * 4.0, 0.0, 22.0 + (i % 3) as f32 * 3.0]).collect();
    let billboards = vec![BillboardBatch { texture: TREE, size: [3.0, 5.0], bases }];
    Loaded {
        textures,
        scene: SceneData { meshes, billboards },
        entry: DEMO_ENTRY,
        kind: Kind::Exterior,
        ambient: [0.45; 3],
        lights: vec![],
        sky_base: None,
        ground: None,
        town: None,
        door_meshes: Vec::new(),
        graves: Vec::new(),
        model_meshes: Vec::new(),
        people: Vec::new(),
        people_flats: Vec::new(),
    }
}

pub fn demo_lighting() -> Lighting {
    let d = [0.4f32, 0.8, -0.45];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    Lighting {
        light_dir: d.map(|v| v / l),
        sun_scale: 0.7,
        ambient: [0.45; 3],
        flat_tint: [0.45; 3],
        flat_sun: [0.6; 3],
        fog: Fog::Linear { start: 30.0, end: 120.0 },
        fog_color: [196.0 / 255.0, 205.0 / 255.0, 224.0 / 255.0],
        ..Lighting::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_record_gets_its_glass_and_a_wall_none() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let blank = |archive, record, h| TextureData::plain(TexKey::new(archive, record, 0), 64, h, vec![]);
        // TEXTURE.009: record 3 is a window (64 x 128, with 0xff glass); record 0 is a plain wall.
        let mut t = vec![blank(9, 3, 128), blank(9, 0, 128), blank(9, 3, 64), blank(175, 7, 64)];
        let draw =
            |archive, record| MeshDraw { first_index: 0, index_count: 0, texture: TexKey::new(archive, record, 0) };
        let wall = MeshData { draws: vec![draw(9, 3), draw(9, 0), draw(9, 3)], ..block([0.0; 3], [1.0; 3], STONE) };
        add_window_masks(&a, &mut t, &SceneData { meshes: vec![wall], billboards: vec![] });
        let glass = t[0].window.as_ref().expect("the window's mask");
        assert!(glass.chunks(4).any(|p| p == [255; 4]) && glass.chunks(4).any(|p| p == [0; 4]));
        assert!(t[1].window.is_none(), "not a window of DFU's table");
        assert!(t[2].window.is_none(), "a mask that does not fit its texture is dropped");
        assert!(t[3].window.is_none(), "a flat (TEXTURE.175, a window by the table's archive % 100) gets none");
    }
}
