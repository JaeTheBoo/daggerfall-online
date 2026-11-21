//! Port of src/world/horseModel.js: the 3D Courser, everything about it that is not GL. Its bake (courser.json, read
//! from bytes the host loads), the skin stream the character pass's GPU skin draws, the gait a speed plays and its
//! clocks, the pose written as the skin's palette, the body picture's texel map the 3D dye lays a coat by, and an
//! alpha-weighted mip chain for its pictures.
//!
//! Left to the host: fetching the bake and its two pictures (HORSE_MODEL_URL, HORSE_PICTURE_URLS are browser URLs;
//! here they are the asset paths), and the GL upload of the stream, palette and pictures.
use crate::gpuskin::{skin_stream_floats, SKIN_PAL_ROW, SKIN_STATIC_FLOATS};
use dfo_js::jsmath::hypot;
use serde::Deserialize;
use std::collections::HashMap;

/// The bake and its two pictures, as paths under src/assets (the JS's module URLs).
pub const HORSE_MODEL_PATH: &str = "src/assets/horse/courser.json";
pub const HORSE_BODY_PICTURE_PATH: &str = "src/assets/horse/body.png";
pub const HORSE_HAIR_PICTURE_PATH: &str = "src/assets/horse/hair.png";

/// The gaits, slowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gait {
    Idle,
    Walk,
    Trot,
    Gallop,
}

pub const HORSE_GAITS: [Gait; 4] = [Gait::Idle, Gait::Walk, Gait::Trot, Gait::Gallop];

impl Gait {
    pub fn name(self) -> &'static str {
        ["idle", "walk", "trot", "gallop"][self as usize]
    }
    pub fn from_name(s: &str) -> Option<Gait> {
        HORSE_GAITS.into_iter().find(|g| g.name() == s)
    }
    /// The speed (m/s) the gait starts at (HORSE_GAIT_FROM).
    pub fn from_speed(self) -> f64 {
        [0.0, 0.2, 1.3, 5.0][self as usize]
    }
    /// The rates the gait plays at, at least and at most (GAIT_RATES).
    pub fn rates(self) -> [f64; 2] {
        [[1.0, 1.0], [0.5, 1.9], [0.6, 2.2], [0.5, 1.8]][self as usize]
    }
}

/// A gait is held this share past its edges either way, so a horse at an edge's speed does not flicker.
pub const GAIT_HOLD: f64 = 0.15;
/// Seconds one gait fades into the next.
pub const GAIT_FADE: f64 = 0.25;
/// Texels of gutter a texel map reaches past its islands' edges.
pub const TEXEL_GUTTER: usize = 2;
/// Steps a texel map's build takes: four of triangles, one a gutter ring, four of placing.
pub const TEXEL_MAP_STEPS: usize = 4 + TEXEL_GUTTER + 4;
/// src/systems/horse/horseCoats.js PLANE_SHARPNESS: how sharply a texel's three planes split by its normal.
pub const PLANE_SHARPNESS: f64 = 4.0;

#[derive(Clone, Debug, Deserialize)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub bind: Vec<f64>,
    #[serde(rename = "inverseBind")]
    pub inverse_bind: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HorseMesh {
    pub part: String,
    pub texture: String,
    #[serde(default)]
    pub alpha: bool,
    pub positions: Vec<f64>,
    pub normals: Vec<f64>,
    pub uvs: Vec<f64>,
    pub indices: Vec<usize>,
    pub joints: Vec<f64>,
    pub weights: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GaitClip {
    pub duration: f64,
    pub frames: usize,
    #[serde(default)]
    pub speed: f64,
    pub rest: Vec<f64>,
    pub moves: Vec<usize>,
    pub t: Vec<f64>,
    pub q: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HorseBake {
    pub bones: Vec<Bone>,
    pub meshes: Vec<HorseMesh>,
    pub gaits: HashMap<String, GaitClip>,
}

impl HorseBake {
    /// The bake from courser.json's bytes.
    pub fn from_json(bytes: &[u8]) -> Result<HorseBake, String> {
        serde_json::from_slice(bytes).map_err(|e| format!("horse bake: {e}"))
    }
    fn gait(&self, g: Gait) -> Option<&GaitClip> {
        self.gaits.get(g.name())
    }
}

/// The gait a horse going `speed` plays from `current`: the highest whose start it has reached, but a gait already
/// playing is kept until the speed is GAIT_HOLD past its edge. `gallops` false puts the gallop out of reach.
pub fn gait_for(speed: f64, current: Gait, gallops: bool) -> Gait {
    let v = if speed.is_finite() { speed.max(0.0) } else { 0.0 };
    let top = if gallops { 3 } else { 2 };
    let k = (1..=top).rev().find(|&i| v >= HORSE_GAITS[i].from_speed()).unwrap_or(0);
    let c = current as usize;
    if c > top || k == c {
        return HORSE_GAITS[k];
    }
    if k > c && v < HORSE_GAITS[c + 1].from_speed() * (1.0 + GAIT_HOLD) {
        return current;
    }
    if k < c && v > HORSE_GAITS[c].from_speed() * (1.0 - GAIT_HOLD) {
        return current;
    }
    HORSE_GAITS[k]
}

/// The rate `gait` plays at for a horse going `speed`: its stride covering the ground, within its rates.
pub fn gait_rate(bake: &HorseBake, gait: Gait, speed: f64) -> f64 {
    let Some(g) = bake.gait(gait) else { return 1.0 };
    if g.speed <= 0.0 || g.speed.is_nan() {
        return 1.0;
    }
    let [lo, hi] = gait.rates();
    let s = if speed.is_finite() { speed } else { 0.0 };
    hi.min(lo.max(s / g.speed))
}

/// A horse's gait: the one it plays, each gait's clock (seconds into its cycle, by Gait index), the one it fades from.
#[derive(Clone, Debug, PartialEq)]
pub struct HorseGait {
    pub gait: Gait,
    pub clock: [f64; 4],
    pub from: Option<Gait>,
    pub fade: f64,
}

impl Default for HorseGait {
    fn default() -> Self {
        HorseGait { gait: Gait::Idle, clock: [0.0; 4], from: None, fade: 1.0 }
    }
}

/// One step of a horse's gait: going `speed` m/s for `dt` seconds. A new gait comes in at the old one's phase and
/// fades in over GAIT_FADE; `seed` starts a horse's idle at its own place.
pub fn step_horse_gait(g: &mut HorseGait, bake: &HorseBake, speed: f64, dt: f64, seed: f64, gallops: bool) {
    let step = if dt.is_finite() && dt > 0.0 { dt.min(0.25) } else { 0.0 };
    let want = gait_for(speed, g.gait, gallops);
    if want != g.gait {
        g.clock[want as usize] = match (bake.gait(g.gait), bake.gait(want)) {
            (Some(was), Some(now)) => (g.clock[g.gait as usize] / was.duration) * now.duration,
            _ => 0.0,
        };
        if want == Gait::Idle && seed != 0.0 && !seed.is_nan() {
            let d = bake.gait(Gait::Idle).map_or(f64::NAN, |c| c.duration);
            g.clock[0] = ((seed * 0.6180339887) % 1.0) * d;
        }
        g.from = Some(g.gait);
        g.gait = want;
        g.fade = 0.0;
    }
    g.fade = (g.fade + step / GAIT_FADE).min(1.0);
    if g.fade >= 1.0 {
        g.from = None;
    }
    for name in [Some(g.gait), g.from].into_iter().flatten() {
        if let Some(d) = bake.gait(name).map(|c| c.duration).filter(|d| *d > 0.0) {
            let i = name as usize;
            g.clock[i] = (g.clock[i] + step * gait_rate(bake, name, speed)) % d;
        }
    }
}

/// How much of gait `name` the pose is this frame, 0..1.
pub fn gait_share(g: &HorseGait, name: Gait) -> f64 {
    if g.gait == name {
        return if g.from.is_some() { g.fade } else { 1.0 };
    }
    if g.from == Some(name) {
        1.0 - g.fade
    } else {
        0.0
    }
}

/// Gait `name`'s bones at `time`: each bone's local translation into `t` (3 a bone) and rotation into `q`
/// (x, y, z, w; 4 a bone), between the bake's two frames either side. Float32 storage, as the JS's scratch.
pub fn gait_locals(bake: &HorseBake, name: Gait, time: f64, t: &mut [f32], q: &mut [f32]) {
    let g = bake.gait(name).expect("the bake has every gait");
    let nb = bake.bones.len();
    let span = (time / g.duration) % 1.0;
    let at = (if span < 0.0 { span + 1.0 } else { span }) * (g.frames - 1) as f64;
    let f0 = (g.frames - 1).min(at.floor() as usize);
    let f1 = (g.frames - 1).min(f0 + 1);
    let k = at - f0 as f64;
    for b in 0..nb {
        for j in 0..3 {
            t[b * 3 + j] = g.rest[b * 3 + j] as f32;
        }
        let (a, c) = ((f0 * nb + b) * 4, (f1 * nb + b) * 4);
        let mut dot = 0.0;
        for j in 0..4 {
            dot += g.q[a + j] * g.q[c + j];
        }
        let sg = if dot < 0.0 { -1.0 } else { 1.0 };
        for j in 0..4 {
            q[b * 4 + j] = (g.q[a + j] + (sg * g.q[c + j] - g.q[a + j]) * k) as f32;
        }
    }
    let m = g.moves.len();
    for (i, &b) in g.moves.iter().enumerate() {
        let (a, c) = ((f0 * m + i) * 3, (f1 * m + i) * 3);
        for j in 0..3 {
            t[b * 3 + j] = (g.t[a + j] + (g.t[c + j] - g.t[a + j]) * k) as f32;
        }
    }
}

/// The palette's shape for this bake: entry 0 the identity, entry 1 + b bone b.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaletteShape {
    pub entries: usize,
    pub width: usize,
    pub height: usize,
}

pub fn horse_palette_shape(bake: &HorseBake) -> PaletteShape {
    let entries = 1 + bake.bones.len();
    PaletteShape { entries, width: 3 * entries.min(SKIN_PAL_ROW), height: entries.div_ceil(SKIN_PAL_ROW) }
}

/// A pose's working buffers, made once a horse.
pub struct HorsePoseScratch {
    t: Vec<f32>,
    q: Vec<f32>,
    t2: Vec<f32>,
    q2: Vec<f32>,
    world: Vec<f64>,
    inv: Vec<[f64; 12]>,
}

pub fn horse_pose_scratch(bake: &HorseBake) -> HorsePoseScratch {
    let nb = bake.bones.len();
    HorsePoseScratch {
        t: vec![0.0; nb * 3],
        q: vec![0.0; nb * 4],
        t2: vec![0.0; nb * 3],
        q2: vec![0.0; nb * 4],
        world: vec![0.0; nb * 12],
        inv: bake.bones.iter().map(|b| rows_of(&b.inverse_bind)).collect(),
    }
}

/// A column-major 4x4 as the affine's twelve, row by row.
fn rows_of(m: &[f64]) -> [f64; 12] {
    [m[0], m[4], m[8], m[12], m[1], m[5], m[9], m[13], m[2], m[6], m[10], m[14]]
}

/// a o b, both affines as rows of four.
fn affine(a: &[f64], b: &[f64]) -> [f64; 12] {
    let mut out = [0.0; 12];
    for r in 0..3 {
        let (a0, a1, a2, a3) = (a[r * 4], a[r * 4 + 1], a[r * 4 + 2], a[r * 4 + 3]);
        out[r * 4] = a0 * b[0] + a1 * b[4] + a2 * b[8];
        out[r * 4 + 1] = a0 * b[1] + a1 * b[5] + a2 * b[9];
        out[r * 4 + 2] = a0 * b[2] + a1 * b[6] + a2 * b[10];
        out[r * 4 + 3] = a0 * b[3] + a1 * b[7] + a2 * b[11] + a3;
    }
    out
}

/// The pose: `g`'s bones written into `pal` as the GPU skin's palette (three RGBA texels an entry, rows
/// [a0 a1 a2 t0] [a3 a4 a5 t1] [a6 a7 a8 t2]). Fading, the two gaits' locals blend before they compose.
pub fn write_horse_palette(bake: &HorseBake, g: &HorseGait, pal: &mut [f32], s: &mut HorsePoseScratch) {
    let nb = bake.bones.len();
    gait_locals(bake, g.gait, g.clock[g.gait as usize], &mut s.t, &mut s.q);
    if let Some(from) = g.from.filter(|_| g.fade < 1.0) {
        gait_locals(bake, from, g.clock[from as usize], &mut s.t2, &mut s.q2);
        let k = g.fade;
        for i in 0..nb * 3 {
            s.t[i] = (s.t2[i] as f64 + (s.t[i] as f64 - s.t2[i] as f64) * k) as f32;
        }
        for b in 0..nb {
            let o = b * 4;
            let dot: f64 = (0..4).map(|j| s.q[o + j] as f64 * s.q2[o + j] as f64).fold(0.0, |a, x| a + x);
            let sg = if dot < 0.0 { -1.0 } else { 1.0 };
            for j in 0..4 {
                let (a, c) = (s.q2[o + j] as f64, s.q[o + j] as f64);
                s.q[o + j] = (a + (sg * c - a) * k) as f32;
            }
        }
    }
    pal[..12].fill(0.0);
    pal[0] = 1.0;
    pal[5] = 1.0;
    pal[10] = 1.0;
    let width = 3 * (nb + 1).min(SKIN_PAL_ROW);
    for b in 0..nb {
        let o = b * 4;
        let (mut x, mut y, mut z, mut w) = (s.q[o] as f64, s.q[o + 1] as f64, s.q[o + 2] as f64, s.q[o + 3] as f64);
        let l = hypot(&[x, y, z, w]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        x /= l;
        y /= l;
        z /= l;
        w /= l;
        let t = |j: usize| s.t[b * 3 + j] as f64;
        #[rustfmt::skip]
        let local = [
            1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), t(0),
            2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), t(1),
            2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), t(2),
        ];
        let p = bake.bones[b].parent;
        let wm = if p < 0 { local } else { affine(&s.world[p as usize * 12..p as usize * 12 + 12], &local) };
        s.world[b * 12..b * 12 + 12].copy_from_slice(&wm);
        let e = 1 + b;
        let row = e / SKIN_PAL_ROW;
        let col = (e - row * SKIN_PAL_ROW) * 3;
        let at = (row * width + col) * 4;
        for (d, v) in pal[at..at + 12].iter_mut().zip(affine(&wm, &s.inv[b])) {
            *d = v as f32;
        }
    }
}

/// One draw range of the stream: the body's, then the cards'.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamRange {
    pub part: String,
    pub texture: String,
    pub alpha: bool,
    pub first: usize,
    pub count: usize,
}

pub struct HorseSkinStream {
    pub stream: Vec<f32>,
    pub floats: usize,
    pub pairs: usize,
    pub ranges: Vec<StreamRange>,
}

/// The stream: the bake's meshes de-indexed as the GPU skin reads a corner (white diffuse, no emission, v turned over,
/// four influences on entries 1 + joint, the post entry 0), the hide first and the alpha cards over it.
pub fn horse_skin_stream(bake: &HorseBake) -> HorseSkinStream {
    let floats = skin_stream_floats(1);
    let corners: usize = bake.meshes.iter().map(|m| m.indices.len()).sum();
    let mut stream = vec![0f32; corners * floats];
    let mut order: Vec<&HorseMesh> = bake.meshes.iter().collect();
    order.sort_by_key(|m| m.alpha);
    let mut ranges = Vec::new();
    let mut c = 0;
    for m in order {
        let first = c;
        for &v in &m.indices {
            let o = c * floats;
            let s = &mut stream[o..o + floats];
            for j in 0..3 {
                s[j] = m.positions[v * 3 + j] as f32;
                s[3 + j] = 1.0;
                s[6 + j] = m.normals[v * 3 + j] as f32;
            }
            s[9] = m.uvs[v * 2] as f32;
            s[10] = (1.0 - m.uvs[v * 2 + 1]) as f32;
            for j in 0..4 {
                s[SKIN_STATIC_FLOATS + j] = (1.0 + m.joints[v * 4 + j]) as f32;
                s[SKIN_STATIC_FLOATS + 4 + j] = m.weights[v * 4 + j] as f32;
            }
            s[floats - 1] = 0.0;
            c += 1;
        }
        ranges.push(StreamRange {
            part: m.part.clone(),
            texture: m.texture.clone(),
            alpha: m.alpha,
            first,
            count: c - first,
        });
    }
    HorseSkinStream { stream, floats, pairs: 1, ranges }
}

/// The hide's measure off the body mesh: nose to rump, the nose's y, the top's z, the hooves' crown and the hide's
/// height over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseHide {
    pub length: f64,
    pub front: f64,
    pub top: f64,
    pub crown: f64,
    pub height: f64,
}

fn body(bake: &HorseBake) -> &HorseMesh {
    bake.meshes.iter().find(|m| m.part == "body").expect("the bake has a body")
}

pub fn horse_hide(bake: &HorseBake) -> HorseHide {
    let b = body(bake);
    let joints: Vec<f64> = bake.bones.iter().map(|b| b.bind[14]).collect();
    let legs: Vec<f64> = bake
        .bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.name.to_lowercase().contains("hoof") && b.parent >= 0)
        .map(|(i, b)| (joints[i] + joints[b.parent as usize]) / 2.0)
        .collect();
    let crown = if legs.is_empty() { 0.0 } else { legs.iter().fold(0.0, |a, z| a + z) / legs.len() as f64 };
    let (mut y0, mut y1, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in b.positions.chunks_exact(3) {
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
        z1 = z1.max(p[2]);
    }
    HorseHide { length: y1 - y0, front: y1, top: z1, crown, height: z1 - crown }
}

/// src/systems/horse/horseCoats.js texelPlanes: a texel's three pattern frames off its place `p` and normal `n`.
pub fn texel_planes(p: [f64; 3], n: [f64; 3], hide: &HorseHide, out: &mut [f32]) {
    let l = if hide.length == 0.0 || hide.length.is_nan() { 1.0 } else { hide.length };
    let along = (hide.front - p[1]) / l;
    let down = (hide.top - p[2]) / l;
    let across = p[0] / l;
    let [wx, wy, wz] = n.map(|c| c.abs().powf(PLANE_SHARPNESS));
    let sum = wx + wy + wz;
    let sum = if sum == 0.0 || sum.is_nan() { 1.0 } else { sum };
    let fx = if n[0] < 0.0 { 37.3 } else { 0.0 };
    let fy = if n[1] < 0.0 { 53.9 } else { 71.1 };
    let fz = if n[2] < 0.0 { 89.7 } else { 17.9 };
    let v = [along + fx, down, wx / sum, across + fy, down, wy / sum, along + fz, across, wz / sum];
    for (d, x) in out[..9].iter_mut().zip(v) {
        *d = x as f32;
    }
}

/// Where each texel of the body's picture lies on the horse: `hide` 1 where the hide draws, `planes` nine a texel,
/// `up` its height over the crown as a share of the hide's.
#[derive(Clone, Debug, PartialEq)]
pub struct TexelMap {
    pub width: usize,
    pub height: usize,
    pub hide: Vec<u8>,
    pub planes: Vec<f32>,
    pub up: Vec<f32>,
}

const NEIGHBOURS: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)];

/// horseTexelMap a step at a time (startTexelMap): `step()` does the next slice and answers whether the map is done.
pub struct TexelMapJob<'a> {
    bake: &'a HorseBake,
    hide: HorseHide,
    width: usize,
    height: usize,
    own: Vec<i64>,
    bary: Vec<f32>,
    map: TexelMap,
    stage: usize,
    pub done: bool,
}

pub fn start_texel_map(bake: &HorseBake, width: usize, height: usize) -> TexelMapJob<'_> {
    let n = width * height;
    TexelMapJob {
        bake,
        hide: horse_hide(bake),
        width,
        height,
        own: vec![-1; n],
        bary: vec![0.0; n * 3],
        map: TexelMap { width, height, hide: vec![0; n], planes: vec![0.0; n * 9], up: vec![0.0; n] },
        stage: 0,
        done: false,
    }
}

impl TexelMapJob<'_> {
    /// The map once done.
    pub fn map(&self) -> Option<&TexelMap> {
        self.done.then_some(&self.map)
    }
    pub fn into_map(self) -> Option<TexelMap> {
        self.done.then_some(self.map)
    }

    fn raster(&mut self, t0: usize, t1: usize) {
        let b = body(self.bake);
        let (i, uv) = (&b.indices, &b.uvs);
        let (w, h) = (self.width as f64, self.height as f64);
        let corner = |k: usize| (uv[i[k] * 2] * w, (1.0 - uv[i[k] * 2 + 1]) * h);
        for t in (t0 * 3..t1 * 3).step_by(3) {
            let ((ax, ay), (bx, by), (cx, cy)) = (corner(t), corner(t + 1), corner(t + 2));
            let den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
            if den.abs() < 1e-12 {
                continue;
            }
            let x0 = ax.min(bx).min(cx).floor().max(0.0) as i64;
            let x1 = ((self.width - 1) as f64).min(ax.max(bx).max(cx).ceil()) as i64;
            let y0 = ay.min(by).min(cy).floor().max(0.0) as i64;
            let y1 = ((self.height - 1) as f64).min(ay.max(by).max(cy).ceil()) as i64;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let w0 = ((by - cy) * (px - cx) + (cx - bx) * (py - cy)) / den;
                    let w1 = ((cy - ay) * (px - cx) + (ax - cx) * (py - cy)) / den;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6 {
                        continue;
                    }
                    let k = y as usize * self.width + x as usize;
                    self.own[k] = t as i64;
                    self.bary[k * 3] = w0 as f32;
                    self.bary[k * 3 + 1] = w1 as f32;
                    self.bary[k * 3 + 2] = w2 as f32;
                }
            }
        }
    }

    fn ring(&mut self) {
        let (was, was_b) = (self.own.clone(), self.bary.clone());
        let (w, h) = (self.width as i64, self.height as i64);
        for i in 0..was.len() {
            if was[i] >= 0 {
                continue;
            }
            let (x, y) = (i as i64 % w, i as i64 / w);
            for (dx, dy) in NEIGHBOURS {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let j = (ny * w + nx) as usize;
                if was[j] < 0 {
                    continue;
                }
                self.own[i] = was[j];
                self.bary[i * 3..i * 3 + 3].copy_from_slice(&was_b[j * 3..j * 3 + 3]);
                break;
            }
        }
    }

    fn place(&mut self, r0: usize, r1: usize) {
        let b = body(self.bake);
        let hide = self.hide;
        for i in r0 * self.width..r1 * self.width {
            let t = self.own[i];
            if t < 0 {
                continue;
            }
            let (mut p, mut nr) = ([0.0f64; 3], [0.0f64; 3]);
            for k in 0..3 {
                let v = b.indices[t as usize + k];
                let w = self.bary[i * 3 + k] as f64;
                for j in 0..3 {
                    p[j] += w * b.positions[v * 3 + j];
                    nr[j] += w * b.normals[v * 3 + j];
                }
            }
            let l = hypot(&nr);
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            nr = nr.map(|c| c / l);
            self.map.hide[i] = (p[2] >= hide.crown) as u8;
            texel_planes(p, nr, &hide, &mut self.map.planes[i * 9..]);
            self.map.up[i] = (if hide.height > 0.0 { (p[2] - hide.crown) / hide.height } else { 1.0 }) as f32;
        }
    }

    /// The next slice; answers whether the map is done.
    pub fn step(&mut self) -> bool {
        if self.done {
            return true;
        }
        let tris = body(self.bake).indices.len() / 3;
        let rows = self.height;
        let s = self.stage;
        if s < 4 {
            self.raster(tris * s / 4, tris * (s + 1) / 4);
        } else if s < 4 + TEXEL_GUTTER {
            self.ring();
        } else {
            let k = s - 4 - TEXEL_GUTTER;
            self.place(rows * k / 4, rows * (k + 1) / 4);
        }
        self.stage += 1;
        self.done = self.stage >= TEXEL_MAP_STEPS;
        self.done
    }
}

/// The whole texel map at once.
pub fn horse_texel_map(bake: &HorseBake, width: usize, height: usize) -> TexelMap {
    let mut job = start_texel_map(bake, width, height);
    while !job.step() {}
    job.into_map().expect("done")
}

/// One level of a mip chain: RGBA bytes top row first.
#[derive(Clone, Debug, PartialEq)]
pub struct RgbaMip {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// A picture's mip chain, each level the 2x2 mean of the one above, its colour weighted by its alpha.
pub fn rgba_mips(width: usize, height: usize, rgba: &[u8]) -> Vec<RgbaMip> {
    let mut mips = vec![RgbaMip { width, height, rgba: rgba.to_vec() }];
    let (mut w, mut h) = (width, height);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w >> 1).max(1), (h >> 1).max(1));
        let src = &mips.last().expect("level 0").rgba;
        let mut out = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let (mut r, mut g, mut b, mut a, mut k) = (0.0, 0.0, 0.0, 0.0, 0.0);
                for dy in 0..2 {
                    for dx in 0..2 {
                        let (sx, sy) = ((w - 1).min(x * 2 + dx), (h - 1).min(y * 2 + dy));
                        let o = (sy * w + sx) * 4;
                        let al = src[o + 3] as f64;
                        r += src[o] as f64 * al;
                        g += src[o + 1] as f64 * al;
                        b += src[o + 2] as f64 * al;
                        a += al;
                        k += 1.0;
                    }
                }
                let o = (y * nw + x) * 4;
                if a > 0.0 {
                    out[o] = dfo_js::round(r / a) as u8;
                    out[o + 1] = dfo_js::round(g / a) as u8;
                    out[o + 2] = dfo_js::round(b / a) as u8;
                }
                out[o + 3] = dfo_js::round(a / k) as u8;
            }
        }
        mips.push(RgbaMip { width: nw, height: nh, rgba: out });
        w = nw;
        h = nh;
    }
    mips
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gait_holds_past_its_edge() {
        assert_eq!(gait_for(1.35, Gait::Walk, true), Gait::Walk);
        assert_eq!(gait_for(1.6, Gait::Walk, true), Gait::Trot);
        assert_eq!(gait_for(4.5, Gait::Gallop, true), Gait::Gallop);
        assert_eq!(gait_for(4.0, Gait::Gallop, true), Gait::Trot);
        assert_eq!(gait_for(17.0, Gait::Gallop, false), Gait::Trot);
        assert_eq!(gait_for(f64::NAN, Gait::Walk, true), Gait::Idle);
    }

    #[test]
    fn mips_weigh_by_alpha() {
        let px = [10, 20, 30, 255, 200, 200, 200, 0, 10, 20, 30, 255, 10, 20, 30, 255];
        let m = rgba_mips(2, 2, &px);
        assert_eq!(m.len(), 2);
        assert_eq!(m[1].rgba, vec![10, 20, 30, 191]);
    }
}
