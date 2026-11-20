//! A ship's name plaque on her bows (`src/scenes/comeSailAway/shipPlaque.js`): her name cut in gilt on a board of dark
//! wood, laid on each bow below her rail where her captain chooses to show it. The board is a grid of ray hits on her
//! planking stood just proud of it, so it follows a flaring bow. Its picture is painted here; the pool's renderer takes
//! the picture and the mesh. Nothing here is saved or sent.
// `!(x > 0.0)` keeps the JS's NaN arm: a NaN aspect or height is no board.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::mesh::js_hypot;
use dfo_assets::fnt::{FntFile, FNT_ASCII_START, FNT_GLYPH_DIM, FNT_GLYPH_SPACING};
use std::collections::HashMap;

/// The pseudo-archive the boards' pictures go up under (a session's own, never a file).
pub const PLAQUE_ARCHIVE: u32 = 38193;
/// How far the board stands off her planking (m).
pub const PLAQUE_STANDOFF: f64 = 0.03;
/// Her letters' height: this share of her length, between the least and the most (m).
pub const PLAQUE_LETTER: f64 = 0.012;
pub const PLAQUE_LETTER_MIN: f64 = 0.22;
pub const PLAQUE_LETTER_MAX: f64 = 0.6;
/// The board's run starts aft of where her bow is this share of her half-breadth wide.
pub const PLAQUE_BREADTH: f64 = 0.45;
/// Never aft of this share of her length from her stern.
pub const PLAQUE_AFT_SHARE: f64 = 0.55;
/// The picture: a font pixel's texels, the board's margin and frame (texels).
pub const PLAQUE_SCALE: usize = 3;
pub const PLAQUE_PAD: usize = 9;
pub const PLAQUE_FRAME: usize = 3;
/// A board's columns at most this far apart along her side (m), and its rows.
pub const PLAQUE_STEP: f64 = 0.25;
pub const PLAQUE_ROWS: usize = 3;
/// A board not drawn for this many of the pool's draws gives its mesh and picture back.
pub const PLAQUE_IDLE_DRAWS: u64 = 1800;
/// The planking's triangles are bucketed on a grid this many metres across over (y, z).
pub const PLAQUE_GRID_M: f64 = 0.25;

/// A lettering: its height and space, each glyph's width and whether a pixel is lit.
pub trait Letters {
    fn height(&self) -> usize;
    fn space(&self) -> usize;
    fn width_of(&self, code: u32) -> usize;
    fn lit(&self, code: u32, x: usize, y: usize) -> bool;
}

/// The block lettering used where Daggerfall's FONT0003 is not to be had: five by seven, capitals, figures and the
/// marks a name takes. A small letter is drawn as its capital.
pub struct BlockLetters;

const BLOCK: [(char, &str); 44] = [
    ('A', ".###.|#...#|#...#|#####|#...#|#...#|#...#"),
    ('B', "####.|#...#|#...#|####.|#...#|#...#|####."),
    ('C', ".###.|#...#|#....|#....|#....|#...#|.###."),
    ('D', "####.|#...#|#...#|#...#|#...#|#...#|####."),
    ('E', "#####|#....|#....|####.|#....|#....|#####"),
    ('F', "#####|#....|#....|####.|#....|#....|#...."),
    ('G', ".###.|#...#|#....|#.###|#...#|#...#|.####"),
    ('H', "#...#|#...#|#...#|#####|#...#|#...#|#...#"),
    ('I', ".###.|..#..|..#..|..#..|..#..|..#..|.###."),
    ('J', "..###|...#.|...#.|...#.|...#.|#..#.|.##.."),
    ('K', "#...#|#..#.|#.#..|##...|#.#..|#..#.|#...#"),
    ('L', "#....|#....|#....|#....|#....|#....|#####"),
    ('M', "#...#|##.##|#.#.#|#.#.#|#...#|#...#|#...#"),
    ('N', "#...#|##..#|#.#.#|#..##|#...#|#...#|#...#"),
    ('O', ".###.|#...#|#...#|#...#|#...#|#...#|.###."),
    ('P', "####.|#...#|#...#|####.|#....|#....|#...."),
    ('Q', ".###.|#...#|#...#|#...#|#.#.#|#..#.|.##.#"),
    ('R', "####.|#...#|#...#|####.|#.#..|#..#.|#...#"),
    ('S', ".####|#....|#....|.###.|....#|....#|####."),
    ('T', "#####|..#..|..#..|..#..|..#..|..#..|..#.."),
    ('U', "#...#|#...#|#...#|#...#|#...#|#...#|.###."),
    ('V', "#...#|#...#|#...#|#...#|#...#|.#.#.|..#.."),
    ('W', "#...#|#...#|#...#|#.#.#|#.#.#|#.#.#|.#.#."),
    ('X', "#...#|#...#|.#.#.|..#..|.#.#.|#...#|#...#"),
    ('Y', "#...#|#...#|.#.#.|..#..|..#..|..#..|..#.."),
    ('Z', "#####|....#|...#.|..#..|.#...|#....|#####"),
    ('0', ".###.|#...#|#..##|#.#.#|##..#|#...#|.###."),
    ('1', "..#..|.##..|..#..|..#..|..#..|..#..|.###."),
    ('2', ".###.|#...#|....#|...#.|..#..|.#...|#####"),
    ('3', "####.|....#|....#|.###.|....#|....#|####."),
    ('4', "...#.|..##.|.#.#.|#..#.|#####|...#.|...#."),
    ('5', "#####|#....|####.|....#|....#|#...#|.###."),
    ('6', ".###.|#....|#....|####.|#...#|#...#|.###."),
    ('7', "#####|....#|...#.|..#..|.#...|.#...|.#..."),
    ('8', ".###.|#...#|#...#|.###.|#...#|#...#|.###."),
    ('9', ".###.|#...#|#...#|.####|....#|....#|.###."),
    ('\'', "..#..|..#..|.#...|.....|.....|.....|....."),
    ('-', ".....|.....|.....|.###.|.....|.....|....."),
    ('.', ".....|.....|.....|.....|.....|.##..|.##.."),
    (',', ".....|.....|.....|.....|.##..|..#..|.#..."),
    ('!', "..#..|..#..|..#..|..#..|..#..|.....|..#.."),
    ('?', ".###.|#...#|....#|...#.|..#..|.....|..#.."),
    ('&', ".##..|#..#.|#.#..|.#...|#.#.#|#..#.|.##.#"),
    (':', ".....|.##..|.##..|.....|.##..|.##..|....."),
];

/// The glyph's rows for a UTF-16 code unit, as `String.fromCharCode(code).toUpperCase()` finds it.
fn block_rows(code: u32) -> Option<&'static str> {
    let c = char::from_u32(code)?;
    let mut up = c.to_uppercase();
    let u = up.next()?;
    if up.next().is_some() {
        return None;
    }
    BLOCK.iter().find(|(k, _)| *k == u).map(|(_, r)| *r)
}

impl Letters for BlockLetters {
    fn height(&self) -> usize {
        7
    }
    fn space(&self) -> usize {
        3
    }
    fn width_of(&self, code: u32) -> usize {
        if block_rows(code).is_some() {
            5
        } else {
            0
        }
    }
    fn lit(&self, code: u32, x: usize, y: usize) -> bool {
        block_rows(code).and_then(|r| r.split('|').nth(y)).and_then(|row| row.as_bytes().get(x)) == Some(&b'#')
    }
}

/// Daggerfall's own lettering (FONT0003) as a glyph source: its fixed height, its space (the fixed width less one),
/// each glyph's width and pixels.
pub struct FntLetters<'a> {
    fnt: &'a FntFile,
    glyphs: std::cell::RefCell<HashMap<i32, Option<Vec<u8>>>>,
}

impl<'a> FntLetters<'a> {
    pub fn new(fnt: &'a FntFile) -> Self {
        Self { fnt, glyphs: Default::default() }
    }
    fn index(code: u32) -> i32 {
        code as i32 - FNT_ASCII_START as i32
    }
    fn with_glyph<T>(&self, code: u32, f: impl FnOnce(Option<&Vec<u8>>) -> T) -> T {
        let i = Self::index(code);
        let mut g = self.glyphs.borrow_mut();
        let px = g.entry(i).or_insert_with(|| self.fnt.glyph_pixels(i, 1));
        f(px.as_ref())
    }
}

impl Letters for FntLetters<'_> {
    fn height(&self) -> usize {
        self.fnt.fixed_height as usize
    }
    fn space(&self) -> usize {
        (self.fnt.fixed_width as usize).saturating_sub(1).max(1)
    }
    fn width_of(&self, code: u32) -> usize {
        if self.with_glyph(code, |g| g.is_some()) {
            self.fnt.glyph_width(Self::index(code)) as usize
        } else {
            0
        }
    }
    fn lit(&self, code: u32, x: usize, y: usize) -> bool {
        self.with_glyph(code, |g| g.and_then(|p| p.get(y * FNT_GLYPH_DIM + x)).copied().unwrap_or(0) != 0)
    }
}

const SPACING: usize = FNT_GLYPH_SPACING as usize;

/// A name's run in a lettering's pixels: each glyph's width and one pixel between.
pub fn name_width(name: &str, letters: &dyn Letters) -> usize {
    let mut w = 0;
    for c in name.encode_utf16() {
        let c = u32::from(c);
        w += (if c == 32 { letters.space() } else { letters.width_of(c) }) + SPACING;
    }
    w.saturating_sub(SPACING)
}

/// A top-down RGBA picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

const WOOD: [u8; 3] = [58, 36, 20];
const WOOD_DARK: [u8; 3] = [40, 24, 13];
const FRAME: [u8; 3] = [96, 64, 32];
const FRAME_DARK: [u8; 3] = [28, 17, 9];
const GILT: [u8; 3] = [214, 168, 70];
const GILT_HI: [u8; 3] = [246, 214, 128];
const CUT: [u8; 3] = [22, 13, 6];

/// A texel's grain, the same on every machine.
fn grain(x: usize, y: usize) -> f64 {
    let a = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663);
    let mut h = a.wrapping_mul(0x9e3779b1);
    h ^= h >> 15;
    (h & 255) as f64 / 255.0
}

/// JS `String.prototype.trim` (its whitespace and line terminators).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// Her board's picture: her name cut in gilt on dark planed wood in a raised frame, PLAQUE_SCALE texels a font pixel.
/// None for a name with nothing to cut.
pub fn paint_plaque(name: &str, letters: &dyn Letters) -> Option<Picture> {
    let text = js_trim(name);
    let tw = if text.is_empty() { 0 } else { name_width(text, letters) };
    if tw == 0 {
        return None;
    }
    let (s, p) = (PLAQUE_SCALE, PLAQUE_PAD);
    let width = tw * s + 2 * p;
    let height = letters.height() * s + 2 * p;
    let mut data = vec![0u8; width * height * 4];
    let mut put = |x: usize, y: usize, c: [u8; 3]| {
        let i = (y * width + x) * 4;
        data[i..i + 3].copy_from_slice(&c);
        data[i + 3] = 255;
    };
    for y in 0..height {
        for x in 0..width {
            let edge = x.min(y).min(width - 1 - x).min(height - 1 - y);
            if edge < PLAQUE_FRAME {
                let dark = edge == 0 || x == width - 1 - edge || y == height - 1 - edge;
                put(x, y, if dark { FRAME_DARK } else { FRAME });
                continue;
            }
            let g = grain(x >> 1, y) * 0.5 + grain(x >> 3, y >> 1) * 0.5;
            let c = std::array::from_fn(|k| {
                let d = f64::from(WOOD_DARK[k]);
                crate::makers::js::round(d + (f64::from(WOOD[k]) - d) * (0.55 + 0.45 * g)) as u8
            });
            put(x, y, c);
        }
    }
    let mut pen = 0;
    for c in text.encode_utf16() {
        let c = u32::from(c);
        let w = if c == 32 { letters.space() } else { letters.width_of(c) };
        for gy in 0..letters.height() {
            for gx in 0..w {
                if c == 32 || !letters.lit(c, gx, gy) {
                    continue;
                }
                for sy in 0..s {
                    for sx in 0..s {
                        let x = p + (pen + gx) * s + sx;
                        let y = p + gy * s + sy;
                        if x + 1 < width && y + 1 < height {
                            put(x + 1, y + 1, CUT);
                        }
                        put(x, y, if sy == 0 || sx == 0 { GILT_HI } else { GILT });
                    }
                }
            }
        }
        pen += w + SPACING;
    }
    Some(Picture { width, height, data })
}

/// A hull's still mesh in her MeshObject's frame.
#[derive(Debug, Clone, Default)]
pub struct HullMesh {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
}

/// What the fit needs of her build (systems/naval/navalShips.js hullBuild).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HullBuild {
    pub deck: f64,
    pub bow_z: f64,
    pub aft_z: f64,
    pub half_width: f64,
}

fn grid_cell(v: f64) -> i64 {
    (v / PLAQUE_GRID_M).floor() as i64
}

/// The planking's triangles by the (y, z) grid cell their box crosses, so a ray cast in along x tests its cell's alone.
pub struct GriddedMesh<'a> {
    mesh: &'a HullMesh,
    grid: HashMap<(i64, i64), Vec<usize>>,
}

impl<'a> GriddedMesh<'a> {
    pub fn new(mesh: &'a HullMesh) -> Self {
        let (p, ix) = (&mesh.positions, &mesh.indices);
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for i in (0..ix.len().saturating_sub(2)).step_by(3) {
            let (a, b, c) = (ix[i] as usize * 3, ix[i + 1] as usize * 3, ix[i + 2] as usize * 3);
            let y0 = grid_cell(p[a + 1].min(p[b + 1]).min(p[c + 1]));
            let y1 = grid_cell(p[a + 1].max(p[b + 1]).max(p[c + 1]));
            let z0 = grid_cell(p[a + 2].min(p[b + 2]).min(p[c + 2]));
            let z1 = grid_cell(p[a + 2].max(p[b + 2]).max(p[c + 2]));
            for y in y0..=y1 {
                for z in z0..=z1 {
                    grid.entry((y, z)).or_default().push(i);
                }
            }
        }
        Self { mesh, grid }
    }

    /// A ray's first hit: its distance and the triangle's unit normal.
    fn ray_hit(&self, o: [f64; 3], d: [f64; 3]) -> Option<(f64, [f64; 3])> {
        let (p, ix) = (&self.mesh.positions, &self.mesh.indices);
        let along = d[1] == 0.0 && d[2] == 0.0;
        let all: Vec<usize>;
        let tris: &[usize] = if along {
            self.grid.get(&(grid_cell(o[1]), grid_cell(o[2]))).map_or(&[], |v| v.as_slice())
        } else {
            all = (0..ix.len() / 3).map(|q| q * 3).collect();
            &all
        };
        let mut best: Option<(f64, [f64; 3])> = None;
        for &i in tris {
            let (a, b, c) = (ix[i] as usize * 3, ix[i + 1] as usize * 3, ix[i + 2] as usize * 3);
            let (e1x, e1y, e1z) = (p[b] - p[a], p[b + 1] - p[a + 1], p[b + 2] - p[a + 2]);
            let (e2x, e2y, e2z) = (p[c] - p[a], p[c + 1] - p[a + 1], p[c + 2] - p[a + 2]);
            let (hx, hy, hz) = (d[1] * e2z - d[2] * e2y, d[2] * e2x - d[0] * e2z, d[0] * e2y - d[1] * e2x);
            let det = e1x * hx + e1y * hy + e1z * hz;
            if det.abs() < 1e-12 {
                continue;
            }
            let f = 1.0 / det;
            let (sx, sy, sz) = (o[0] - p[a], o[1] - p[a + 1], o[2] - p[a + 2]);
            let u = f * (sx * hx + sy * hy + sz * hz);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let (qx, qy, qz) = (sy * e1z - sz * e1y, sz * e1x - sx * e1z, sx * e1y - sy * e1x);
            let v = f * (d[0] * qx + d[1] * qy + d[2] * qz);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = f * (e2x * qx + e2y * qy + e2z * qz);
            if t > 1e-6 && best.is_none_or(|(bt, _)| t < bt) {
                let n = [e1y * e2z - e1z * e2y, e1z * e2x - e1x * e2z, e1x * e2y - e1y * e2x];
                let l = js_hypot(&n);
                let l = if l == 0.0 { 1.0 } else { l };
                best = Some((t, [n[0] / l, n[1] / l, n[2] / l]));
            }
        }
        best
    }

    /// Her side at (y, z) seen from `side` (1 starboard, -1 port): the point and its outward normal.
    fn side_at(&self, build: &HullBuild, side: f64, y: f64, z: f64) -> Option<([f64; 3], [f64; 3])> {
        let reach = build.half_width + 6.0;
        let (t, n) = self.ray_hit([side * reach, y, z], [-side, 0.0, 0.0])?;
        let n = if n[0] * side < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
        Some(([side * (reach - t), y, z], n))
    }
}

/// Her planking: the mesh of `surface` most rays into her lower bows meet - its index, or None.
pub fn planking_of(surface: &[GriddedMesh], build: &HullBuild, side: f64) -> Option<usize> {
    let l = build.bow_z - build.aft_z;
    let z0 = build.aft_z + PLAQUE_AFT_SHARE * l;
    let top = build.deck.max(0.6);
    let mut count: Vec<(usize, u32)> = Vec::new();
    let mut z = z0;
    while z <= build.bow_z {
        let mut y = 0.15;
        while y <= top {
            let mut best: Option<(f64, usize)> = None;
            for (i, m) in surface.iter().enumerate() {
                if let Some((t, _)) = m.ray_hit([side * (build.half_width + 6.0), y, z], [-side, 0.0, 0.0]) {
                    if best.is_none_or(|(bt, _)| t < bt) {
                        best = Some((t, i));
                    }
                }
            }
            if let Some((_, i)) = best {
                match count.iter_mut().find(|(k, _)| *k == i) {
                    Some(e) => e.1 += 1,
                    None => count.push((i, 1)),
                }
            }
            y += top / 10.0;
        }
        z += l / 24.0;
    }
    // the first mesh to reach the most, in the order they were first met (a Map's walk)
    let mut at = None;
    let mut most = 0;
    for (i, n) in count {
        if n > most {
            most = n;
            at = Some(i);
        }
    }
    at
}

/// Her rail at station `z`: the highest her planking stands there to `dy`, or -inf where she has no side there.
pub fn rail_of(m: &GriddedMesh, build: &HullBuild, side: f64, z: f64, dy: f64) -> f64 {
    let mut top = f64::NEG_INFINITY;
    let mut miss: Option<f64> = None;
    let mut y = 0.15;
    while y <= build.deck + 4.0 {
        if m.side_at(build, side, y, z).is_some() {
            top = y;
            miss = None;
        } else if top > f64::NEG_INFINITY && miss.is_none() {
            miss = Some(y);
        }
        y += 4.0 * dy;
    }
    if top == f64::NEG_INFINITY {
        return top;
    }
    let mut hi = miss.unwrap_or(top + 4.0 * dy);
    while hi - top > dy {
        let mid = (top + hi) / 2.0;
        if m.side_at(build, side, mid, z).is_some() {
            top = mid;
        } else {
            hi = mid;
        }
    }
    top
}

/// Her letters' height (m), off her length.
pub fn letter_of(build: &HullBuild) -> f64 {
    PLAQUE_LETTER_MAX.min(PLAQUE_LETTER_MIN.max(PLAQUE_LETTER * (build.bow_z - build.aft_z)))
}

/// Where a board's run may start on one bow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    pub z_fore: f64,
    pub letter: f64,
    pub dy: f64,
}

/// Her bow's station on `side`: aft of the stem's sharp turn, where her side a letter under her rail is
/// PLAQUE_BREADTH of her half-breadth out. None for a bow with none.
pub fn bow_station(m: &GriddedMesh, build: &HullBuild, side: f64) -> Option<Station> {
    let l = build.bow_z - build.aft_z;
    let z_aft_most = build.aft_z + PLAQUE_AFT_SHARE * l;
    let letter = letter_of(build);
    let dy = 0.04f64.max(letter / 4.0);
    let mut z = build.bow_z;
    while z >= z_aft_most {
        let rail = rail_of(m, build, side, z, dy);
        if rail.is_finite() {
            if let Some((p, _)) = m.side_at(build, side, rail - letter, z) {
                if p[0].abs() >= PLAQUE_BREADTH * build.half_width {
                    return Some(Station { z_fore: z, letter, dy });
                }
            }
        }
        z -= 0.1f64.max(l / 200.0);
    }
    None
}

/// A board's mesh in her MeshObject's frame, its picture read the right way from alongside.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaqueMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub length: f64,
    pub height: f64,
}

/// The board on one bow: laid on her planking `m` on `side` from `station`, its picture `aspect` wide to high, its
/// letters `letter_share` of its height. None where her bow has no room for it.
pub fn plaque_on_bow(
    m: &GriddedMesh,
    build: &HullBuild,
    side: f64,
    aspect: f64,
    letter_share: f64,
    station: Option<Station>,
) -> Option<PlaqueMesh> {
    let st = station?;
    if !(aspect > 0.0) || !(letter_share > 0.0 && letter_share <= 1.0) {
        return None;
    }
    let z_aft_most = build.aft_z + PLAQUE_AFT_SHARE * (build.bow_z - build.aft_z);
    let mut height = st.letter / letter_share;
    let mut length = height * aspect;
    let room = st.z_fore - z_aft_most;
    if length > room {
        length = room;
        height = length / aspect;
    }
    if !(height > 0.05) {
        return None;
    }
    let cols = 4usize.max((length / PLAQUE_STEP).ceil() as usize);
    let mut rail = f64::INFINITY;
    for k in 0..=cols {
        rail = rail.min(rail_of(m, build, side, st.z_fore - (k as f64 / cols as f64) * length, st.dy));
    }
    let y_top = rail - 0.1 * st.letter;
    let y_bottom = y_top - height;
    if !y_top.is_finite() || y_bottom < 0.15 {
        return None;
    }
    let (mut positions, mut normals, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for k in 0..=cols {
        let z = st.z_fore - (k as f64 / cols as f64) * length;
        for j in 0..PLAQUE_ROWS {
            let y = y_top - (j as f64 / (PLAQUE_ROWS - 1) as f64) * height;
            let (p, n) = m.side_at(build, side, y, z)?;
            positions.extend((0..3).map(|d| p[d] + n[d] * PLAQUE_STANDOFF));
            normals.extend(n);
            let u = k as f64 / cols as f64;
            uvs.push(if side > 0.0 { 1.0 - u } else { u });
            uvs.push(1.0 - j as f64 / (PLAQUE_ROWS - 1) as f64);
        }
    }
    let vtx = |k: usize, j: usize| (k * PLAQUE_ROWS + j) as u32;
    let mut tri = |a: u32, b: u32, c: u32| {
        let (pa, pb, pc) = (a as usize * 3, b as usize * 3, c as usize * 3);
        let u: [f64; 3] = std::array::from_fn(|d| positions[pb + d] - positions[pa + d]);
        let v: [f64; 3] = std::array::from_fn(|d| positions[pc + d] - positions[pa + d]);
        let nx = u[1] * v[2] - u[2] * v[1];
        // counter-clockwise about her outward side, the renderer's front
        if nx * side >= 0.0 {
            indices.extend([a, b, c]);
        } else {
            indices.extend([a, c, b]);
        }
    };
    for k in 0..cols {
        for j in 0..PLAQUE_ROWS - 1 {
            tri(vtx(k, j), vtx(k + 1, j), vtx(k + 1, j + 1));
            tri(vtx(k, j), vtx(k + 1, j + 1), vtx(k, j + 1));
        }
    }
    let f = |v: Vec<f64>| v.into_iter().map(|x| x as f32).collect();
    Some(PlaqueMesh { positions: f(positions), normals: f(normals), uvs: f(uvs), indices, length, height })
}

/// A name's picture as it went up: its record under PLAQUE_ARCHIVE, its aspect and its letters' share of its height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaqueRecord {
    pub rec: u32,
    pub aspect: f64,
    pub letter_share: f64,
}

/// The boards, a pool's: each name's picture painted once, each hull's planking and stations read once, each board's
/// meshes made once and let go after PLAQUE_IDLE_DRAWS draws unseen. The caller uploads what `picture_of` hands back
/// and makes the meshes `boards_for` returns.
#[derive(Default)]
pub struct ShipPlaques {
    records: Vec<(String, Option<PlaqueRecord>)>,
    seen: HashMap<String, u64>,
    next: u32,
    draws: u64,
}

impl ShipPlaques {
    /// A name's record, painting its picture the first time (returned beside it to upload).
    pub fn picture_of(&mut self, name: &str, letters: &dyn Letters) -> (Option<PlaqueRecord>, Option<Picture>) {
        if let Some((_, r)) = self.records.iter().find(|(n, _)| n == name) {
            return (*r, None);
        }
        let Some(pic) = paint_plaque(name, letters) else {
            self.records.push((name.to_string(), None));
            return (None, None);
        };
        let rec = self.next;
        self.next += 1;
        let r = PlaqueRecord {
            rec,
            aspect: pic.width as f64 / pic.height as f64,
            letter_share: (letters.height() * PLAQUE_SCALE) as f64 / pic.height as f64,
        };
        self.records.push((name.to_string(), Some(r)));
        (Some(r), Some(pic))
    }

    /// Notes a board of `hull` named `name` drawn this draw.
    pub fn drawn(&mut self, hull: i64, name: &str) {
        self.seen.insert(format!("{hull}|{name}"), self.draws);
    }

    /// One draw gone by: the boards unseen for PLAQUE_IDLE_DRAWS (their keys, to free), and every 120 draws the
    /// records no board shows (to release).
    pub fn sweep(&mut self) -> (Vec<String>, Vec<u32>) {
        self.draws += 1;
        let d = self.draws;
        let gone: Vec<String> =
            self.seen.iter().filter(|(_, &s)| d - s > PLAQUE_IDLE_DRAWS).map(|(k, _)| k.clone()).collect();
        for k in &gone {
            self.seen.remove(k);
        }
        let mut freed = Vec::new();
        if d.is_multiple_of(120) {
            let used: Vec<&str> = self.seen.keys().filter_map(|k| k.split_once('|').map(|(_, n)| n)).collect();
            self.records.retain(|(n, r)| {
                let keep = used.contains(&n.as_str());
                if !keep {
                    freed.extend(r.map(|r| r.rec));
                }
                keep
            });
        }
        (gone, freed)
    }
}

/// Both bows' boards for a hull: the planking found among `surface`, each side's station and board.
pub fn boards_for(surface: &[HullMesh], build: &HullBuild, rec: &PlaqueRecord) -> Vec<(f64, PlaqueMesh)> {
    let grids: Vec<GriddedMesh> = surface.iter().map(GriddedMesh::new).collect();
    let Some(i) = planking_of(&grids, build, 1.0) else { return Vec::new() };
    let m = &grids[i];
    [1.0, -1.0]
        .into_iter()
        .filter_map(|side| {
            let st = bow_station(m, build, side);
            plaque_on_bow(m, build, side, rec.aspect, rec.letter_share, st).map(|g| (side, g))
        })
        .collect()
}
