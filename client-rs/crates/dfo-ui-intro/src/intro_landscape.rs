//! The film's landscape (`src/ui/intro/introLandscape.js`), its CPU side: the grids and meshes it uploads, the canvas size it
//! renders at, which passes a camera height draws, the cloud deck's cover and order, and `project` for the map's words.
//! The GPU passes are not ported, save the sky (`intro_sky`); the city and continent builds (`src/ui/intro/introBuild.js`,
//! `src/ui/intro/introCity.js`, `src/ui/intro/introTamriel.js`) are not this crate's.

/// The most pixels the film renders (it scales a big window down, a small one up to 1.25).
pub const MAX_PIXELS: f64 = 900000.0;
/// The city's own ground reaches this far each way (metres); past it the continent.
pub const GROUND_REACH: f64 = 40000.0;
/// The flock about the Tower.
pub const BIRDS: usize = 70;
/// The shadow map's side, and the square of the city it covers (metres each way).
pub const SHADOW_SIZE: u32 = 2048;
pub const SHADOW_HALF: f64 = 3600.0;
/// The camera heights past which the city's passes stand down (metres).
pub const HOUSES_UNTIL: f64 = 60000.0;
pub const SHADOW_UNTIL: f64 = 40000.0;
pub const LANDMARKS_UNTIL: f64 = 400000.0;
pub const GROUND_UNTIL: f64 = 2500000.0;
/// The sea is drawn above this height; the cloud deck within this band; the shadow is drawn again past this sun step.
pub const SEA_FROM: f64 = 60000.0;
pub const DECK_BAND: [f64; 2] = [1400.0, 30000.0];
pub const SHADOW_STEP: f64 = 0.0018;
/// The deck's three sheets (metres up).
pub const DECK_SHEETS: [f64; 3] = [2750.0, 3150.0, 3550.0];

/// A grid: vertices (pairs) and triangle indices.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

/// One reusable grid over [0,1]^2 (`introTerrainGrid`).
pub fn intro_terrain_grid(columns: u32, rows: u32) -> Grid {
    let mut vertices = vec![0.0f32; ((columns + 1) * (rows + 1) * 2) as usize];
    for y in 0..=rows {
        for x in 0..=columns {
            let i = ((y * (columns + 1) + x) * 2) as usize;
            vertices[i] = (x as f64 / columns as f64) as f32;
            vertices[i + 1] = (y as f64 / rows as f64) as f32;
        }
    }
    let mut indices = Vec::with_capacity((columns * rows * 6) as usize);
    for y in 0..rows {
        for x in 0..columns {
            let a = y * (columns + 1) + x;
            let b = a + columns + 1;
            indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Grid { vertices, indices }
}

/// The city's ground grid: dense at the middle, wide at the rim, `x = reach * |u|^power` (`introGroundGrid`).
pub fn intro_ground_grid(n: u32, reach: f64, power: f64) -> Grid {
    let mut g = intro_terrain_grid(n, n);
    for v in g.vertices.iter_mut() {
        // the JS works in f64 and stores f32
        let u = *v as f64 * 2.0 - 1.0;
        *v = if u == 0.0 { 0.0 } else { (u.signum() * reach * u.abs().powf(power)) as f32 };
    }
    g
}

/// A house's box (no floor), unit-sized.
pub const BOX: [f32; 60] = [
    -0.5, 0., 0.5, 0.5, 0., 0.5, 0.5, 1., 0.5, -0.5, 1., 0.5, 0.5, 0., -0.5, -0.5, 0., -0.5, -0.5, 1., -0.5, 0.5, 1.,
    -0.5, 0.5, 0., 0.5, 0.5, 0., -0.5, 0.5, 1., -0.5, 0.5, 1., 0.5, -0.5, 0., -0.5, -0.5, 0., 0.5, -0.5, 1., 0.5, -0.5,
    1., -0.5, -0.5, 1., 0.5, 0.5, 1., 0.5, 0.5, 1., -0.5, -0.5, 1., -0.5,
];
/// The box's five faces, two triangles each.
pub fn box_index() -> Vec<u16> {
    (0..5u16).flat_map(|f| [0, 1, 2, 0, 2, 3].map(|k| k + f * 4)).collect()
}
/// A house's roof, unit-sized.
pub const ROOF: [f32; 18] = [-0.5, 0., -0.5, 0.5, 0., -0.5, 0.5, 0., 0.5, -0.5, 0., 0.5, -0.5, 1., 0., 0.5, 1., 0.];
pub const ROOF_INDEX: [u16; 18] = [0, 1, 5, 0, 5, 4, 2, 3, 4, 2, 4, 5, 3, 0, 4, 1, 2, 5];

/// A tree: a rounded crown of two five-sided rings on a three-sided trunk (vertices, indices).
pub fn tree_mesh() -> (Vec<f32>, Vec<u16>) {
    let rings = [(0.36, 0.72), (0.7, 0.92)];
    let mut v: Vec<f64> = vec![0.0, 1.0, 0.0, 0.0, 0.24, 0.0];
    let mut idx: Vec<u16> = Vec::new();
    for (y, r) in rings {
        for i in 0..5 {
            let a = (i as f64 / 5.0) * std::f64::consts::PI * 2.0 + y * 2.0;
            v.extend_from_slice(&[a.cos() * r, y, a.sin() * r]);
        }
    }
    let at = |ring: u16, i: u16| 2 + ring * 5 + (i % 5);
    for i in 0..5 {
        idx.extend_from_slice(&[1, at(0, i + 1), at(0, i)]);
        idx.extend_from_slice(&[at(0, i), at(0, i + 1), at(1, i + 1), at(0, i), at(1, i + 1), at(1, i)]);
        idx.extend_from_slice(&[0, at(1, i), at(1, i + 1)]);
    }
    let t0 = (v.len() / 3) as u16;
    for i in 0..3 {
        let a = (i as f64 / 3.0) * std::f64::consts::PI * 2.0;
        v.extend_from_slice(&[a.cos() * 0.07, 0.0, a.sin() * 0.07, a.cos() * 0.07, 0.38, a.sin() * 0.07]);
    }
    for i in 0..3u16 {
        let a = t0 + i * 2;
        let b = t0 + ((i + 1) % 3) * 2;
        idx.extend_from_slice(&[a, b, b + 1, a, b + 1, a + 1]);
    }
    (v.into_iter().map(|x| x as f32).collect(), idx)
}

/// The canvas size the film renders a `width` x `height` window at.
pub fn render_size(width: f64, height: f64) -> (u32, u32) {
    let scale = 1.25f64.min((MAX_PIXELS / (width * height).max(1.0)).sqrt());
    (((width * scale).round().max(1.0)) as u32, ((height * scale).round().max(1.0)) as u32)
}

fn sstep(a: f64, b: f64, v: f64) -> f64 {
    let k = ((v - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Which passes a frame draws at camera height `alt` (`max(1, eye.y)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passes {
    pub shadow: bool,
    pub sea: bool,
    pub ground: bool,
    pub landmarks: bool,
    pub houses: bool,
    pub deck: bool,
}

/// `city`: the city's build has landed; `shadow_ok`: the shadow map could be made; `sun_y`: the sun's height.
pub fn passes_at(alt: f64, city: bool, shadow_ok: bool, sun_y: f64) -> Passes {
    Passes {
        shadow: shadow_ok && city && alt < SHADOW_UNTIL && sun_y > 0.0,
        sea: alt > SEA_FROM,
        ground: city && alt < GROUND_UNTIL,
        landmarks: city && alt < GROUND_UNTIL && alt < LANDMARKS_UNTIL,
        houses: city && alt < GROUND_UNTIL && alt < HOUSES_UNTIL,
        deck: alt > DECK_BAND[0] && alt < DECK_BAND[1],
    }
}

/// Whether the sun moved far enough since the last shadow to draw it again.
pub fn sun_moved(last: Option<[f64; 3]>, sun: [f64; 3]) -> bool {
    last.is_none_or(|l| {
        let d = [sun[0] - l[0], sun[1] - l[1], sun[2] - l[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > SHADOW_STEP
    })
}

/// The deck's cover at height `alt` for the atmosphere's `deck`.
pub fn deck_cover(deck: f64, alt: f64) -> f64 {
    deck * sstep(DECK_BAND[0], DECK_BAND[0] * 1.5, alt) * (1.0 - sstep(9000.0, DECK_BAND[1], alt))
}

/// The deck's sheets, farthest from the eye first (the nearest drawn last).
pub fn deck_order(eye_y: f64) -> [f64; 3] {
    let mut s = DECK_SHEETS;
    dfo_js::sort_by(&mut s, |p, q| (q - eye_y).abs() - (p - eye_y).abs());
    s
}

/// A point of the film's world in the canvas's CSS pixels, through the last frame's camera-relative `vp`
/// (column-major): `(x, y, in front)`.
pub fn project(vp: &[f64; 16], eye: [f64; 3], point: [f64; 3], width: f64, height: f64) -> (f64, f64, bool) {
    let p = [point[0] - eye[0], point[1] - eye[1], point[2] - eye[2]];
    let m = vp;
    let x = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12];
    let y = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13];
    let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
    if w <= 0.0 {
        return (0.0, 0.0, false);
    }
    (((x / w) * 0.5 + 0.5) * width, (0.5 - (y / w) * 0.5) * height, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grids_count_and_wind() {
        let g = intro_terrain_grid(2, 1);
        assert_eq!(g.vertices, [0.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.0, 1.0, 0.5, 1.0, 1.0, 1.0]);
        assert_eq!(g.indices, [0, 3, 1, 1, 3, 4, 1, 4, 2, 2, 4, 5]);
        let big = intro_terrain_grid(256, 160);
        assert_eq!(big.vertices.len(), 257 * 161 * 2);
        assert_eq!(big.indices.len(), 256 * 160 * 6);
        let ground = intro_ground_grid(4, 100.0, 2.0);
        assert_eq!(&ground.vertices[0..6], &[-100.0, -100.0, -25.0, -100.0, 0.0, -100.0]);
    }

    #[test]
    fn meshes_are_the_js_sizes() {
        assert_eq!(box_index().len(), 30);
        let (v, i) = tree_mesh();
        assert_eq!(v.len(), (2 + 10 + 6) * 3);
        assert_eq!(i.len(), 26 * 3);
        assert!(i.iter().all(|&k| (k as usize) < v.len() / 3));
    }

    #[test]
    fn passes_stand_down_with_height() {
        let low = passes_at(500.0, true, true, 0.3);
        assert!(low.shadow && low.houses && low.landmarks && low.ground && !low.sea && !low.deck);
        let deck = passes_at(3000.0, true, true, -0.1);
        assert!(deck.deck && !deck.shadow);
        let high = passes_at(500000.0, true, true, 0.3);
        assert!(high.sea && high.ground && !high.landmarks && !high.houses);
        assert!(!passes_at(500.0, false, true, 0.3).ground);
        assert_eq!(deck_order(3600.0), [2750.0, 3150.0, 3550.0]);
        assert_eq!(deck_order(2700.0), [3550.0, 3150.0, 2750.0]);
        assert_eq!(deck_cover(1.0, 1000.0), 0.0);
        assert_eq!(deck_cover(1.0, 5000.0), 1.0);
        assert!(sun_moved(None, [0.0, 1.0, 0.0]));
        assert!(!sun_moved(Some([0.0, 1.0, 0.0]), [0.0, 1.0, 0.001]));
    }

    #[test]
    fn render_size_caps_pixels() {
        assert_eq!(render_size(1920.0, 1080.0), (1265, 712));
        assert_eq!(render_size(400.0, 300.0), (500, 375));
    }

    #[test]
    fn project_through_identity() {
        let mut id = [0.0; 16];
        for k in 0..4 {
            id[k * 5] = 1.0;
        }
        assert_eq!(project(&id, [0.0; 3], [0.5, 0.5, 0.0], 100.0, 100.0), (75.0, 25.0, true));
    }
}
