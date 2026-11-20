//! Port of src/render/windowLight.js: window light (WL1). A lit room's lamp shines out through its window's glass onto
//! the street by night; the sun or the moon shines in through a building's glass onto its floor. A fragment follows its
//! ray back to the window's plane and reads the glass's mask there, so the lead and the frame fall as shadow. Past the
//! nearest WL_MAX_LIGHTS, a street's light is gathered out to WL_FAR_GATHER as rows of one wall's tiles (the far tier).
//! The lights are counted in their own bands of LC1's grid ([`crate::light_clusters`]) and read by
//! `shaders/window_light.wgsl`. Not a DFU member: DFU's windows light nothing.
//!
//! This module holds the law and the frame's packing: the constants, the masks, a light's record and box, the far rows,
//! the shader's walk (for the pins) and [`WindowLightFrame`], which turns a frame's gathered windows into the two
//! blocks and the two grid bands the shader reads. [`WindowLightGpu`] holds the GPU side.
// shortcut: the gather of a mesh's windows (WindowLightPass note/_gather/_cellsOf/_buildPending/_rowsIn, which walk
// windowApertures.js's per-mesh records) is not ported; the caller hands [`WindowLightFrame::frame`] its candidates.
// Port it with src/render/windowApertures.js when meshes carry their aperture records.

// JS's `!(a > b)` is kept as written: it is true for NaN, which a flipped comparison is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use dfo_js::jsmath::{exp, hypot3};

use crate::light_clusters::{
    build_light_cluster_boxes, ClusterSpace, CLUSTER_LIST_CAP, CLUSTER_LIST_ROWS, CLUSTER_LIST_W, CLUSTER_Z, LC_BOX,
};

/// The lights a frame carries, each WL_VEC4 vec4s in one uniform block.
pub const WL_MAX_LIGHTS: usize = 128;
pub const WL_VEC4: usize = 7;
/// A light's floats in the block.
pub const WL_FLOATS: usize = WL_VEC4 * 4;
/// The glass masks' array: one layer a window picture.
pub const WL_MASK_SIZE: usize = 128;
pub const WL_MASK_LAYERS: usize = 64;
/// The window lights' band in LC1's two textures: its grid below the lanterns' rows, its lists past theirs.
pub const WL_GRID_ROW: usize = CLUSTER_Z;
pub const WL_LIST_BASE: usize = CLUSTER_LIST_W * CLUSTER_LIST_ROWS;
/// The far rows' band, past the window lights'.
pub const WL_FAR_GRID_ROW: usize = 2 * CLUSTER_Z;
pub const WL_FAR_LIST_BASE: usize = 2 * CLUSTER_LIST_W * CLUSTER_LIST_ROWS;

/// WL_KIND: a lamp behind the glass, a sun or moon read through the shadow map, one without, a far row.
pub mod kind {
    pub const LAMP: u32 = 0;
    pub const SUN: u32 = 1;
    pub const SUN_BARE: u32 = 2;
    pub const ROW: u32 = 3;
}

/// The lamp behind a lit window: depth behind the glass, lift over its middle, reach, footprint radius, and the gains
/// through the glass's shape and of the glass's own glow.
pub const WL_LAMP_DEPTH: f64 = 1.8;
pub const WL_LAMP_LIFT: f64 = 0.45;
pub const WL_LAMP_RANGE: f64 = 12.0;
pub const WL_LAMP_RADIUS: f64 = 0.1;
pub const WL_LAMP_GOBO: f64 = 1.1;
pub const WL_LAMP_SPILL: f64 = 0.26;
/// Curtains pass this share of the light they cover (the glow, never the shape).
pub const WL_CURTAIN_PASS: f64 = 0.3;
/// The sun through a building's glass: its reach into the room and its angular diameter (radians).
pub const WL_SUN_REACH: f64 = 24.0;
pub const WL_SUN_ANGLE: f64 = 0.0093;
/// The glass's own glow reaches this far; with no sun map a receiver a storey under the glass is under a floor.
pub const WL_SPILL_REACH: f64 = 6.0;
pub const WL_STOREY: f64 = 2.5;
pub const WL_SUN_GAIN: f64 = 0.9;
/// The night's gains: the moon's well under the sun's, the panes' glow a fifth of the day's.
pub const WL_MOON_GAIN: f64 = 0.3;
pub const WL_SKY_GAIN: f64 = 0.5;
pub const WL_SKY_NIGHT_GAIN: f64 = 0.1;
/// The day's share of the glass's light eases in over the sun's first WL_DUSK_RISE of height.
pub const WL_DUSK_RISE: f64 = 0.15;
/// How far from the eye a lit window is gathered, where its light starts to fade, and how fast the cut follows.
pub const WL_GATHER: f64 = 72.0;
pub const WL_FADE_FROM: f64 = 0.8;
pub const WL_CUT_EASE: f64 = 3.0;
/// After a band's list overflowed, its cut eases out no farther than where it was cut for this long (ms).
pub const WL_FIT_HOLD_MS: f64 = 1000.0;
/// A window drawn no longer than this ago still lights; a mesh drawn again this near an undrawn placement has moved.
pub const WL_HOLD_MS: f64 = 20000.0;
pub const WL_MOVE_REACH: f64 = 2.0;
pub const WL_PLACEMENTS_MAX: usize = 4096;
pub const WL_BUILD_TILES: usize = 384;
pub const WL_OUTSIDE_EVERY_MS: f64 = 250.0;
/// The far tier: rows out to WL_FAR_GATHER, at most WL_FAR_MAX a frame, each up to WL_ROW_TILES tiles.
pub const WL_FAR_GATHER: f64 = 160.0;
pub const WL_FAR_MAX: usize = 127;
pub const WL_ROW_TILES: usize = 10;
/// A row's tiles in one float: a base-3 digit a tile (0 dark, 1 lit, 2 lit behind curtains), the count above them.
pub const WL_ROW_BASE: f64 = 59049.0;
/// A curtained tile of a row lets the lamp through between the curtains' mean inner edges (ROOM_CURTAIN_EDGE
/// [0.18, 0.14, 0.82, 0.14] in src/world/windowRoomArt.js).
pub const WL_ROW_CURTAIN: [f64; 2] = [0.18 + 0.14 / 2.0, 0.82 - 0.14 / 2.0];
/// The far rows' sort key: nearest tile in WL_FAR_KEY ths of a metre, then the candidate's index.
const WL_FAR_KEY: f64 = 16384.0;
const WL_FAR_KEY_N: usize = 65536;
/// The far block's floats: the rows, then the frame's two words.
pub const WL_FAR_FLOATS: usize = (WL_FAR_MAX * WL_VEC4 + 2) * 4;
/// The puddles' window glint: how soft a window is in wet ground (wetGlsl's WIN_GLINT_*).
pub const WIN_GLINT_LOD0: f64 = 0.5;
pub const WIN_GLINT_LOD1: f64 = 3.0;
pub const WIN_GLINT_NEAR_M: f64 = 4.0;
pub const WIN_GLINT_FAR_M: f64 = 16.0;
pub const WIN_GLINT_FADE_M: f64 = 22.0;

/// The outside's light as a building's frame sees it through its glass (setOutside): display colours.
#[derive(Clone, Debug, PartialEq)]
pub struct Outside {
    pub sun_dir: [f64; 3],
    pub sun_color: [f64; 3],
    pub sun_scale: f64,
    pub moon_dir: [f64; 3],
    pub moon_color: [f64; 3],
    pub moon_scale: f64,
    pub sky: [f64; 3],
}

/// `wlDayShare`: the day's share of the glass's light, eased in over the sun's first WL_DUSK_RISE of height.
pub fn wl_day_share(o: Option<&Outside>) -> f64 {
    let t = o.map_or(0.0, |o| (o.sun_dir[1] / WL_DUSK_RISE).min(1.0));
    if t > 1e-3 {
        t * t * (3.0 - 2.0 * t)
    } else {
        0.0
    }
}

/// `wlGlowGain`: the panes' glow gain at the day's share `k`.
pub fn wl_glow_gain(k: f64) -> f64 {
    WL_SKY_NIGHT_GAIN + (WL_SKY_GAIN - WL_SKY_NIGHT_GAIN) * k
}

/// `wlFade`: a light's share at distance `d` from the eye, its band's cut `cut`.
pub fn wl_fade(d: f64, cut: f64) -> f64 {
    if d <= cut * WL_FADE_FROM {
        1.0
    } else {
        ((cut - d) / (cut * (1.0 - WL_FADE_FROM))).max(0.0)
    }
}

/// `windowLightOn`: the `?windowlight=off` door; the native client reads it from its own settings.
pub fn window_light_on(param: Option<&str>) -> bool {
    param != Some("off")
}

/// `wlSunUp`: is the sun up for a building's glass?
pub fn wl_sun_up(o: Option<&Outside>) -> bool {
    o.is_some_and(|o| o.sun_scale > 0.0 && o.sun_dir[1] > 0.05)
}

/// A frame's kind: a lit room's lamp onto the street, or the outside's light into a building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Street,
    Inside,
}

/// The Window light part (realWindows.js windowLightMode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightMode {
    Off,
    Day,
    On,
}

/// `wlKindFor`: a frame's kind under the Window light part: Off lights none, Day only none while the sun is down and
/// no street (a street's light is a lit room's by night).
pub fn wl_kind_for(kind: Option<Kind>, light: LightMode, sun_up: bool) -> Option<Kind> {
    let kind = kind?;
    if light == LightMode::Off || (light == LightMode::Day && (kind == Kind::Street || !sun_up)) {
        return None;
    }
    Some(kind)
}

// ------------------------------------------------------------------------------------------- the masks

/// A window picture's glass: rgba rows as uploaded.
#[derive(Clone, Debug, PartialEq)]
pub struct Mask<'a> {
    pub width: usize,
    pub height: usize,
    pub colors: &'a [u8],
}

/// `maskBoxOf`: the box the glass of a mask (white where glass) spans in the tile's uv, [u0, v0, u1, v1], or `None`.
pub fn mask_box_of(mask: &Mask) -> Option<[f64; 4]> {
    let (w, h, c) = (mask.width, mask.height, mask.colors);
    let (mut x0, mut y0, mut x1, mut y1) = (w as i64, h as i64, -1i64, -1i64);
    for y in 0..h {
        for x in 0..w {
            if c[(y * w + x) * 4] < 128 {
                continue;
            }
            let (x, y) = (x as i64, y as i64);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    if x1 < 0 {
        return None;
    }
    let (w, h) = (w as f64, h as f64);
    Some([x0 as f64 / w, y0 as f64 / h, (x1 + 1) as f64 / w, (y1 + 1) as f64 / h])
}

/// `maskLayerOf`: a mask resampled (nearest) to one WL_MASK_SIZE layer, a byte a texel. `alpha`: the glass is where
/// alpha is under a half.
pub fn mask_layer_of(mask: &Mask, alpha: bool) -> Vec<u8> {
    let (w, h, c, s) = (mask.width, mask.height, mask.colors, WL_MASK_SIZE);
    let mut out = vec![0u8; s * s];
    for y in 0..s {
        let sy = (h - 1).min((((y as f64 + 0.5) * h as f64) / s as f64).floor() as usize);
        for x in 0..s {
            let sx = (w - 1).min((((x as f64 + 0.5) * w as f64) / s as f64).floor() as usize);
            let i = (sy * w + sx) * 4;
            out[y * s + x] = if (alpha && c[i + 3] < 128) || (!alpha && c[i] > 127) { 255 } else { 0 };
        }
    }
    out
}

/// `holesOf`: a cutout picture's holes as a mask (white where alpha is under a half).
pub fn holes_of(colors: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; colors.len()];
    for (o, p) in out.chunks_exact_mut(4).zip(colors.chunks_exact(4)) {
        if p[3] < 128 {
            o.fill(255);
        }
    }
    out
}

/// The masks' layers (`addMask`/`dropMask`/`_resident`): a mask's box and layer bytes are kept under its key; it goes
/// up onto a layer when a frame's light first reads it, taking a free layer or that of the mask read least lately of
/// those this frame has not read.
#[derive(Default)]
pub struct MaskLayers {
    masks: std::collections::HashMap<String, MaskEntry>,
    layers: usize,
    free: Vec<usize>,
    holder: Vec<Option<String>>,
    /// Layers put up since the last [`MaskLayers::take_uploads`]: the GPU side uploads them and their mips.
    uploads: Vec<usize>,
}

struct MaskEntry {
    box_: [f64; 4],
    bytes: Vec<u8>,
    layer: Option<usize>,
    used: f64,
}

impl MaskLayers {
    /// `addMask`: a window picture's glass (`alpha`: its holes instead) under its key, once.
    pub fn add(&mut self, key: &str, mask: &Mask, alpha: bool) {
        if self.masks.contains_key(key) {
            return;
        }
        let holes;
        let m = if alpha {
            holes = holes_of(mask.colors);
            Mask { width: mask.width, height: mask.height, colors: &holes }
        } else {
            mask.clone()
        };
        if let Some(box_) = mask_box_of(&m) {
            let bytes = mask_layer_of(&m, false);
            self.masks.insert(key.to_string(), MaskEntry { box_, bytes, layer: None, used: f64::NEG_INFINITY });
        }
    }

    /// `dropMask`: a mask let go with its picture; its layer is free.
    pub fn drop_mask(&mut self, key: &str) {
        if let Some(k) = self.masks.remove(key) {
            if let Some(l) = k.layer {
                self.holder[l] = None;
                self.free.push(l);
            }
        }
    }

    /// A mask's glass box, if the key has glass.
    pub fn box_of(&self, key: &str) -> Option<[f64; 4]> {
        self.masks.get(key).map(|k| k.box_)
    }

    /// `_resident`: the mask's layer for this frame's light (`now` the frame's time), or `None` when every layer is
    /// this frame's.
    pub fn resident(&mut self, key: &str, now: f64) -> Option<usize> {
        let k = self.masks.get_mut(key)?;
        if let Some(l) = k.layer {
            k.used = now;
            return Some(l);
        }
        let layer = if let Some(l) = self.free.pop() {
            l
        } else if self.layers < WL_MASK_LAYERS {
            self.layers += 1;
            self.layers - 1
        } else {
            let old = self
                .holder
                .iter()
                .flatten()
                .filter_map(|h| self.masks.get(h).map(|m| (h.clone(), m.used)))
                .filter(|(_, used)| *used < now)
                .fold(None::<(String, f64)>, |b, x| match b {
                    Some(b) if b.1 <= x.1 => Some(b),
                    _ => Some(x),
                })?;
            self.masks.get_mut(&old.0).and_then(|m| m.layer.take())?
        };
        if self.holder.len() <= layer {
            self.holder.resize(layer + 1, None);
        }
        self.holder[layer] = Some(key.to_string());
        let k = self.masks.get_mut(key).expect("mask");
        k.layer = Some(layer);
        k.used = now;
        self.uploads.push(layer);
        Some(layer)
    }

    /// The layers to upload this frame, each with its bytes.
    pub fn take_uploads(&mut self) -> Vec<(usize, &[u8])> {
        let ups = std::mem::take(&mut self.uploads);
        ups.into_iter()
            .filter_map(|l| {
                let key = self.holder.get(l)?.as_ref()?;
                self.masks.get(key).map(|m| (l, m.bytes.as_slice()))
            })
            .collect()
    }
}

// ------------------------------------------------------------------------------------------- the lights

/// One window's light as it is written (`lightRec`): the aperture's centre `c`, world spans `u`/`v`, the side its
/// light goes to `nf`, the mask's uv over the aperture (centre u, centre v, span u, span v), the source (the lamp's
/// place, or the direction toward the sun), the colour through the glass's shape (`gobo`) and the glass's glow
/// (`spill`, over `area`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Light {
    pub c: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub nf: [f64; 3],
    pub uv: [f64; 4],
    pub src: [f64; 3],
    pub gobo: [f64; 3],
    pub spill: [f64; 3],
    pub kind: u32,
    pub layer: usize,
    pub reach: f64,
    pub area: f64,
    pub half_diag: f64,
    pub beam: bool,
}

/// `writeWindowLight`: one window's light into `out` at light `at` (WL_VEC4 vec4s, the block's f32s). The layout:
/// 0 c, reach | 1 u* (the dual of U), uv centre u | 2 v*, uv centre v | 3 nf, span u | 4 src, span v |
/// 5 gobo, layer + 256 kind | 6 spill, area.
pub fn write_window_light(out: &mut [f32], at: usize, l: &Light) {
    let (u, v) = (l.u, l.v);
    let (nx, ny, nz) = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]);
    let (vx, vy, vz) = (v[1] * nz - v[2] * ny, v[2] * nx - v[0] * nz, v[0] * ny - v[1] * nx);
    let (ux, uy, uz) = (ny * u[2] - nz * u[1], nz * u[0] - nx * u[2], nx * u[1] - ny * u[0]);
    let ku = u[0] * vx + u[1] * vy + u[2] * vz;
    let kv = v[0] * ux + v[1] * uy + v[2] * uz;
    let vals = [
        l.c[0],
        l.c[1],
        l.c[2],
        l.reach,
        vx / ku,
        vy / ku,
        vz / ku,
        l.uv[0],
        ux / kv,
        uy / kv,
        uz / kv,
        l.uv[1],
        l.nf[0],
        l.nf[1],
        l.nf[2],
        l.uv[2],
        l.src[0],
        l.src[1],
        l.src[2],
        l.uv[3],
        l.gobo[0],
        l.gobo[1],
        l.gobo[2],
        l.layer as f64 + 256.0 * f64::from(l.kind),
        l.spill[0],
        l.spill[1],
        l.spill[2],
        l.area,
    ];
    let o = at * WL_FLOATS;
    for (d, s) in out[o..o + WL_FLOATS].iter_mut().zip(vals) {
        *d = s as f32;
    }
}

/// `scaleWindowLight`: light `at`'s gobo and glow scaled by `k` (its fade taken in to a nearer cut).
pub fn scale_window_light(out: &mut [f32], at: usize, k: f64) {
    let o = at * WL_FLOATS;
    for i in [20, 21, 22, 24, 25, 26] {
        out[o + i] = (f64::from(out[o + i]) * k) as f32;
    }
}

/// `lampOf`: the lamp of a lit room behind an aperture (centre `c`, normal `nf` to the street, world span `v`
/// upward): over the glass's middle by half the pane and WL_LAMP_LIFT, WL_LAMP_DEPTH behind it.
pub fn lamp_of(c: [f64; 3], nf: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    let lift = 0.5 * v[1].abs() + WL_LAMP_LIFT;
    [c[0] - nf[0] * WL_LAMP_DEPTH, c[1] + lift - nf[1] * WL_LAMP_DEPTH, c[2] - nf[2] * WL_LAMP_DEPTH]
}

fn len3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

/// `windowLightBox`: the volume a window's light can reach, a box in the glass's own frame (LC_BOX floats: centre,
/// then three half-axes): the glass's glow out to WL_SPILL_REACH on its side and the beam - from the lamp through
/// the glass to its reach, or along the sun's rays into the room. `beam` false: the glow alone; `spill` false: the
/// beam alone (a far row).
pub fn window_light_box(l: &Light, beam: bool, spill: bool) -> [f64; LC_BOX] {
    let (c, u, v, nf) = (l.c, l.u, l.v, l.nf);
    let [f0, f1, f2] = nf;
    let un = u[0] * f0 + u[1] * f1 + u[2] * f2;
    let (mut u0, mut u1, mut u2) = (u[0] - f0 * un, u[1] - f1 * un, u[2] - f2 * un);
    let ul = len3(u0, u1, u2);
    let ul = if ul == 0.0 || ul.is_nan() { 1.0 } else { ul };
    u0 /= ul;
    u1 /= ul;
    u2 /= ul;
    let (v0, v1, v2) = (f1 * u2 - f2 * u1, f2 * u0 - f0 * u2, f0 * u1 - f1 * u0);
    let lamp = l.kind == kind::LAMP;
    let edge = if lamp { 2.0 * WL_LAMP_RADIUS } else { WL_SUN_ANGLE * (l.reach + l.half_diag) };
    let (mut a_lo, mut a_hi, mut b_lo, mut b_hi) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for k in 0..4 {
        let su = if k & 1 != 0 { 0.5 } else { -0.5 };
        let sv = if k & 2 != 0 { 0.5 } else { -0.5 };
        let (x, y, z) = (u[0] * su + v[0] * sv, u[1] * su + v[1] * sv, u[2] * su + v[2] * sv);
        let a = x * u0 + y * u1 + z * u2;
        let b = x * v0 + y * v1 + z * v2;
        a_lo = a_lo.min(a);
        a_hi = a_hi.max(a);
        b_lo = b_lo.min(b);
        b_hi = b_hi.max(b);
    }
    a_lo -= edge;
    a_hi += edge;
    b_lo -= edge;
    b_hi += edge;
    let s = if spill { WL_SPILL_REACH } else { 0.0 };
    let (mut x_lo, mut x_hi, mut y_lo, mut y_hi, mut n_hi) =
        (a_lo.min(-s), a_hi.max(s), b_lo.min(-s), b_hi.max(s), s.max(0.0));
    if beam && lamp {
        let (sx, sy, sz) = (l.src[0] - c[0], l.src[1] - c[1], l.src[2] - c[2]);
        let pa = sx * u0 + sy * u1 + sz * u2;
        let pb = sx * v0 + sy * v1 + sz * v2;
        let pn = sx * f0 + sy * f1 + sz * f2;
        let r = l.reach;
        let n1 = r.min(r + pn);
        if pn < 0.0 && n1 > 0.0 {
            let k = (n1 - pn) / -pn;
            x_lo = x_lo.min((pa - r).max(a_lo.min(pa + k * (a_lo - pa))));
            x_hi = x_hi.max((pa + r).min(a_hi.max(pa + k * (a_hi - pa))));
            y_lo = y_lo.min((pb - r).max(b_lo.min(pb + k * (b_lo - pb))));
            y_hi = y_hi.max((pb + r).min(b_hi.max(pb + k * (b_hi - pb))));
            n_hi = n_hi.max(n1);
        }
    } else if beam {
        let t = l.reach + l.half_diag;
        let [s0, s1, s2] = l.src;
        let ea = -(s0 * u0 + s1 * u1 + s2 * u2) * t;
        let eb = -(s0 * v0 + s1 * v1 + s2 * v2) * t;
        let en = -(s0 * f0 + s1 * f1 + s2 * f2) * t;
        if en > 0.0 {
            x_lo = x_lo.min(a_lo).min(a_lo + ea);
            x_hi = x_hi.max(a_hi).max(a_hi + ea);
            y_lo = y_lo.min(b_lo).min(b_lo + eb);
            y_hi = y_hi.max(b_hi).max(b_hi + eb);
            n_hi = n_hi.max(en);
        }
    }
    let (ma, mb, mn) = (0.5 * (x_lo + x_hi), 0.5 * (y_lo + y_hi), 0.5 * n_hi);
    let (ha, hb, hn) = (0.5 * (x_hi - x_lo), 0.5 * (y_hi - y_lo), 0.5 * n_hi);
    [
        c[0] + u0 * ma + v0 * mb + nf[0] * mn,
        c[1] + u1 * ma + v1 * mb + nf[1] * mn,
        c[2] + u2 * ma + v2 * mb + nf[2] * mn,
        u0 * ha,
        u1 * ha,
        u2 * ha,
        v0 * hb,
        v1 * hb,
        v2 * hb,
        f0 * hn,
        f1 * hn,
        f2 * hn,
    ]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn vec4s(rec: &[f32]) -> [[f64; 4]; WL_VEC4] {
    std::array::from_fn(|k| std::array::from_fn(|i| f64::from(rec[k * 4 + i])))
}

fn xyz(v: [f64; 4]) -> [f64; 3] {
    [v[0], v[1], v[2]]
}

/// `windowLightAt`: the shader's walk of one light for one point (the WGSL's twin): what reaches `wp` (normal `n`)
/// through the glass, by the mask `mask_at(u, v)` (0..1) and the lamp's falloff `atten(d, r)`.
pub fn window_light_at(
    rec: &[f32],
    wp: [f64; 3],
    n: [f64; 3],
    mask_at: impl Fn(f64, f64) -> f64,
    atten: impl Fn(f64, f64) -> f64,
) -> [f64; 3] {
    let [c0, c1, c2, c3, c4, c5, c6] = vec4s(rec);
    let rel = sub3(wp, xyz(c0));
    let d2 = dot(rel, rel);
    if d2 >= c0[3] * c0[3] {
        return [0.0; 3];
    }
    let s = dot(rel, xyz(c3));
    if s <= 0.0 {
        return [0.0; 3];
    }
    let d = d2.sqrt();
    let x2 = d2 / WL_SPILL_REACH.powi(2);
    let win = if d2 < WL_SPILL_REACH.powi(2) { (1.0 - x2 * x2).powi(2) } else { 0.0 };
    let cr = (-dot(n, rel)).max(0.0) / d.max(1e-4);
    let sp = ((c6[3] * (s / d.max(1e-4)) * cr) / (std::f64::consts::PI * d2 + c6[3])) * win;
    let acc = [c6[0] * sp, c6[1] * sp, c6[2] * sp];
    let k_ind = ((c5[3] + 0.5) / 256.0).floor() as u32;
    let (ray, tt) = if k_ind == kind::LAMP {
        let ray = sub3(xyz(c4), wp);
        let sl = dot(sub3(xyz(c4), xyz(c0)), xyz(c3));
        (ray, s / (s - sl))
    } else {
        let ray = xyz(c4);
        let dn = dot(ray, xyz(c3));
        if dn > -1e-3 {
            return acc;
        }
        (ray, -s / dn)
    };
    let w = [wp[0] + ray[0] * tt - c0[0], wp[1] + ray[1] * tt - c0[1], wp[2] + ray[2] * tt - c0[2]];
    let (a, b) = (dot(w, xyz(c1)), dot(w, xyz(c2)));
    let pw = if k_ind == kind::LAMP { 2.0 * WL_LAMP_RADIUS * tt } else { WL_SUN_ANGLE * tt };
    let len1 = hypot3(c1[0], c1[1], c1[2]);
    let len2 = hypot3(c2[0], c2[1], c2[2]);
    let (pa, pb) = (pw * len1, pw * len2);
    if a.abs() > 0.5 + pa || b.abs() > 0.5 + pb {
        return acc;
    }
    if k_ind == kind::SUN_BARE && wp[1] < c0[1] - 0.5 / len2.max(1e-4) - WL_STOREY {
        return acc;
    }
    let rl = hypot3(ray[0], ray[1], ray[2]);
    let ndl = dot(n, ray).max(0.0) / rl.max(1e-4);
    let m = mask_at(c1[3] + a * c3[3], c2[3] + b * c4[3]);
    let k = m * ndl * if k_ind == kind::LAMP { atten(rl, c0[3]) } else { 1.0 };
    [acc[0] + c5[0] * k, acc[1] + c5[1] * k, acc[2] + c5[2] * k]
}

/// `windowRowAt`: the shader's walk of a far row for one point - `rec` the row's WL_VEC4 vec4s, `frame` the far
/// block's two words (eye and near cut, lamp colour and far cut).
pub fn window_row_at(
    rec: &[f32],
    frame: [f64; 8],
    wp: [f64; 3],
    n: [f64; 3],
    mask_at: impl Fn(f64, f64) -> f64,
    atten: impl Fn(f64, f64) -> f64,
) -> [f64; 3] {
    let [r0, r1, r2, r3, r4, r5, r6] = vec4s(rec);
    let mut out = [0.0; 3];
    let rel = sub3(wp, xyz(r0));
    let lr = sub3(xyz(r4), xyz(r0));
    let (s, sl) = (dot(rel, xyz(r3)), dot(lr, xyz(r3)));
    if s <= 0.0 || sl >= 0.0 {
        return out;
    }
    let tt = s / (s - sl);
    let w0: [f64; 3] = std::array::from_fn(|i| rel[i] * (1.0 - tt) + lr[i] * tt);
    let pw = 2.0 * WL_LAMP_RADIUS * tt;
    let (pa, pb) = (pw * hypot3(r1[0], r1[1], r1[2]), pw * hypot3(r2[0], r2[1], r2[2]));
    let b = dot(w0, xyz(r2));
    if b.abs() > 0.5 + pb {
        return out;
    }
    let a0 = dot(w0, xyz(r1));
    let stp = (1.0 - tt) / r3[3];
    let code = r6[3].round();
    let cnt = (code / WL_ROW_BASE).floor();
    let j0 = cnt.min(((a0 - 0.5 - pa) / stp).ceil()).max(0.0) as i64;
    let j1 = (cnt - 1.0).min(((a0 + 0.5 + pa) / stp).floor()).max(-1.0) as i64;
    let fade = |cut: f64, d: f64| ((cut - d) / (cut * (1.0 - WL_FADE_FROM))).clamp(0.0, 1.0);
    for j in j0..=j1 {
        let st = ((code / 3f64.powi(j as i32)).floor() % 3.0) as u32;
        if st == 0 {
            continue;
        }
        let jf = j as f64;
        let dq = hypot3(
            r0[0] + r6[0] + r5[0] * jf - frame[0],
            r0[1] + r6[1] + r5[1] * jf - frame[1],
            r0[2] + r6[2] + r5[2] * jf - frame[2],
        );
        let wt = (1.0 - fade(frame[3], dq)) * fade(frame[7], dq);
        if !(wt > 0.0) {
            continue;
        }
        let u = r1[3] + (a0 - jf * stp) * r3[3];
        if st == 2 && (u < WL_ROW_CURTAIN[0] - pa * r3[3] || u > WL_ROW_CURTAIN[1] + pa * r3[3]) {
            continue;
        }
        let ray = [r4[0] + r5[0] * jf - wp[0], r4[1] + r5[1] * jf - wp[1], r4[2] + r5[2] * jf - wp[2]];
        let rl = hypot3(ray[0], ray[1], ray[2]);
        if rl >= r0[3] {
            continue;
        }
        let ndl = dot(n, ray).max(0.0) / rl.max(1e-4);
        if !(ndl > 0.0) {
            continue;
        }
        let k = mask_at(u, r2[3] + b * r4[3]) * ndl * atten(rl, r0[3]) * wt;
        out[0] += frame[4] * k;
        out[1] += frame[5] * k;
        out[2] += frame[6] * k;
    }
    out
}

// ------------------------------------------------------------------------------------------- apertures and rows

/// windowApertures.js WL_REC: an aperture's record - tile x, tile y, the tile's origin in the mesh's frame (3), the
/// metres a whole tile of u spans (3) and of v (3), the surface's normal (3) and the share the mesh covers
/// (u0, v0, u1, v1).
pub const WL_REC: usize = 18;

/// An instance matrix on a point (`w` 1) or a direction (`w` 0).
fn xf(m: &[f64; 16], x: f64, y: f64, z: f64, w: f64) -> [f64; 3] {
    [
        m[0] * x + m[4] * y + m[8] * z + m[12] * w,
        m[1] * x + m[5] * y + m[9] * z + m[13] * w,
        m[2] * x + m[6] * y + m[10] * z + m[14] * w,
    ]
}

/// `_aperture`: a tile's glass in the world - its aperture record `ap` (WL_REC floats), its placement `m`, the mask's
/// glass box, the tile's world normal `nrm`, and `clip` the curtains' edges in u: the light's centre, spans, normal,
/// area and mask uv. `None` when nothing is left.
pub fn aperture(ap: &[f64], m: &[f64; 16], mask_box: [f64; 4], nrm: [f64; 3], clip: Option<[f64; 2]>) -> Option<Light> {
    let (mut u0, mut u1) = (ap[14].max(mask_box[0]), ap[16].min(mask_box[2]));
    let (v0, v1) = (ap[15].max(mask_box[1]), ap[17].min(mask_box[3]));
    if let Some(c) = clip {
        u0 = u0.max(c[0]);
        u1 = u1.min(c[1]);
    }
    if !(u1 - u0 > 1e-3 && v1 - v0 > 1e-3) {
        return None;
    }
    let (du, dv, um, vm) = (u1 - u0, v1 - v0, 0.5 * (u0 + u1), 0.5 * (v0 + v1));
    let u = xf(m, ap[5] * du, ap[6] * du, ap[7] * du, 0.0);
    let v = xf(m, ap[8] * dv, ap[9] * dv, ap[10] * dv, 0.0);
    let c =
        xf(m, ap[2] + ap[5] * um + ap[8] * vm, ap[3] + ap[6] * um + ap[9] * vm, ap[4] + ap[7] * um + ap[10] * vm, 1.0);
    let area = hypot3(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]);
    if !(area > 1e-6 && area < 400.0) {
        return None;
    }
    Some(Light {
        c,
        u,
        v,
        nf: nrm,
        uv: [um, vm, du, dv],
        area,
        half_diag: 0.5 * hypot3(u[0] + v[0], u[1] + v[1], u[2] + v[2]),
        ..Light::default()
    })
}

/// A gathered window of a frame (the gather's candidate): its distance from the eye, its tile's aperture record,
/// placement, world normal and (by night) its room's curtains' edges, and its mask's key.
#[derive(Clone, Debug)]
pub struct Cand {
    pub d: f64,
    pub ap: [f64; WL_REC],
    pub m: [f64; 16],
    pub nrm: [f64; 3],
    pub curtains: Option<[f64; 2]>,
    pub mask: String,
}

/// `_lampLight`: a lit room's light through its window, the lamp `lamp` (display colour) at `fade`.
pub fn lamp_light(c: &Cand, mask_box: [f64; 4], layer: usize, lamp: [f64; 3], fade: f64) -> Option<Light> {
    let mut l = aperture(&c.ap, &c.m, mask_box, c.nrm, c.curtains)?;
    let whole = c.curtains.and_then(|_| aperture(&c.ap, &c.m, mask_box, c.nrm, None));
    if let Some(w) = &whole {
        l.area += (w.area - l.area) * WL_CURTAIN_PASS;
    }
    // the room's lamp behind the whole glass: a curtain hides it, it does not move it
    l.src = lamp_of(whole.as_ref().map_or(l.c, |w| w.c), l.nf, l.v);
    let (kg, ks) = (WL_LAMP_GOBO * fade, WL_LAMP_SPILL * fade);
    l.gobo = lamp.map(|x| x * kg);
    l.spill = lamp.map(|x| x * ks);
    l.kind = kind::LAMP;
    l.layer = layer;
    l.reach = WL_LAMP_RANGE;
    l.beam = true;
    Some(l)
}

/// `_sunLight`: the sun's or the moon's light through a building's glass (toward `dir`, colour `key` at `key_gain`)
/// and the sky's glow off it (`sky` at `glow_gain`); `None` when neither reaches.
#[allow(clippy::too_many_arguments)]
pub fn sun_light(
    c: &Cand,
    mask_box: [f64; 4],
    layer: usize,
    dir: Option<[f64; 3]>,
    key_gain: f64,
    glow_gain: f64,
    key: Option<[f64; 3]>,
    sky: [f64; 3],
    shadows: bool,
    fade: f64,
) -> Option<Light> {
    let mut l = aperture(&c.ap, &c.m, mask_box, c.nrm, None)?;
    let faces = match (dir, key) {
        (Some(d), Some(_)) => dot(d, l.nf) < -0.02,
        _ => false,
    };
    let kg = if faces { key_gain * fade } else { 0.0 };
    let ks = glow_gain * fade;
    l.gobo = if faces { key.unwrap_or_default().map(|x| x * kg) } else { [0.0; 3] };
    l.spill = sky.map(|x| x * ks);
    if !(l.gobo[0] + l.gobo[1] + l.gobo[2] + l.spill[0] + l.spill[1] + l.spill[2] > 1e-4) {
        return None;
    }
    l.src = if faces { dir.unwrap_or_default() } else { [0.0, 1.0, 0.0] };
    l.kind = if shadows { kind::SUN } else { kind::SUN_BARE };
    l.layer = layer;
    l.reach = if faces { WL_SUN_REACH } else { WL_SPILL_REACH };
    l.beam = faces;
    Some(l)
}

/// A cell's tiles, as the gather keeps them: each tile's lit (`street`) and curtained flags, its world normal and its
/// coverage centre.
#[derive(Clone, Debug, Default)]
pub struct Tiles {
    pub street: Vec<bool>,
    pub curtains: Vec<bool>,
    pub nrm: Vec<f64>,
    pub cent: Vec<f64>,
}

/// A row of a cell's tiles (`rowOf`): its tiles by u (the cell's indices), their states (a base-3 digit a tile, the
/// count above) and whether any is lit.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub js: Vec<usize>,
    pub states: f64,
    pub lit: bool,
}

fn row_of(js: Vec<usize>, t: &Tiles) -> Row {
    let mut states = js.len() as f64 * WL_ROW_BASE;
    let mut lit = false;
    for (i, &j) in js.iter().enumerate() {
        if t.street[j] {
            states += if t.curtains[j] { 2.0 } else { 1.0 } * 3f64.powi(i as i32);
            lit = true;
        }
    }
    Row { js, states, lit }
}

/// `cellRows`: a cell's rows (the far tier's lights) - its wall tiles grouped by the picture's mapping on one plane,
/// each group's neighbours along u in runs of up to WL_ROW_TILES. A tile the mesh covers only in part along u is a
/// row alone. `ap` the mesh's aperture records, `first` the cell's first.
pub fn cell_rows(ap: &[f64], first: usize, t: &Tiles) -> Vec<Row> {
    // Math.round: half up
    let q = |x: f64| (x * 256.0 + 0.5).floor() as i64;
    let mut keys: Vec<Vec<i64>> = vec![];
    let mut groups: Vec<Vec<usize>> = vec![];
    let mut rows = vec![];
    for j in 0..t.street.len() {
        if t.nrm[3 * j + 1].abs() > 0.5 {
            continue; // glass in a roof shows no room
        }
        let k = (first + j) * WL_REC;
        let tx = ap[k];
        if ap[k + 14] > 1e-4 || ap[k + 16] < 1.0 - 1e-4 {
            rows.push(row_of(vec![j], t));
            continue;
        }
        let mut key = vec![(ap[k + 1] + 0.0).to_bits() as i64];
        key.extend(
            [ap[k + 2] - ap[k + 5] * tx, ap[k + 3] - ap[k + 6] * tx, ap[k + 4] - ap[k + 7] * tx]
                .into_iter()
                .chain([5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 17].map(|i| ap[k + i]))
                .map(q),
        );
        match keys.iter().position(|x| *x == key) {
            Some(g) => groups[g].push(j),
            None => {
                keys.push(key);
                groups.push(vec![j]);
            }
        }
    }
    let tx_of = |j: usize| ap[(first + j) * WL_REC];
    for mut g in groups {
        g.sort_by(|&a, &b| tx_of(a).total_cmp(&tx_of(b)));
        let mut run = vec![g[0]];
        for &j in &g[1..] {
            if tx_of(j) == tx_of(*run.last().expect("run")) + 1.0 && run.len() < WL_ROW_TILES {
                run.push(j);
                continue;
            }
            rows.push(row_of(std::mem::replace(&mut run, vec![j]), t));
        }
        rows.push(row_of(run, t));
    }
    rows
}

/// A far row made for the frame (`_rowRecord`): its record (WL_VEC4 vec4s; tile j's glass centre and lamp are tile
/// 0's plus PU j), its box along the whole run, its first tile's beam half-axis and the step PU's length.
#[derive(Clone, Debug, PartialEq)]
pub struct RowRecord {
    pub rec: [f32; WL_FLOATS],
    pub box_: [f32; LC_BOX],
    pub ha: f64,
    pub pu: f64,
}

/// `_rowRecord`: a far row's record and box from its first tile (`ap` its aperture record, `cent0` its coverage
/// centre, `nrm0` its normal) and the mask's glass; `None` when no glass is on its share.
pub fn row_record(
    row: &Row,
    ap: &[f64],
    m: &[f64; 16],
    mask_box: [f64; 4],
    nrm0: [f64; 3],
    cent0: [f64; 3],
) -> Option<RowRecord> {
    let mut l = aperture(ap, m, mask_box, nrm0, None)?;
    l.src = lamp_of(l.c, l.nf, l.v);
    l.kind = kind::LAMP;
    l.reach = WL_LAMP_RANGE;
    l.layer = 0;
    let mut rec = [0f32; WL_FLOATS];
    write_window_light(&mut rec, 0, &l);
    let pu = xf(m, ap[5], ap[6], ap[7], 0.0);
    rec[20] = pu[0] as f32;
    rec[21] = pu[1] as f32;
    rec[22] = pu[2] as f32;
    rec[24] = (cent0[0] - l.c[0]) as f32;
    rec[25] = (cent0[1] - l.c[1]) as f32;
    rec[26] = (cent0[2] - l.c[2]) as f32;
    rec[27] = row.states as f32;
    let mut b = window_light_box(&l, true, false).map(|x| x as f32);
    let n1 = (row.js.len() - 1) as f64;
    // the box of tile 0's beam, carried along the row: its centre by half the run, its u half-axis grown by as much
    let ha = hypot3(f64::from(b[3]), f64::from(b[4]), f64::from(b[5]));
    let pul = hypot3(pu[0], pu[1], pu[2]);
    let grow = 0.5 * n1 * pul;
    for i in 0..3 {
        b[i] = (f64::from(b[i]) + pu[i] * 0.5 * n1) as f32;
    }
    if ha > 0.0 {
        let g = (ha + grow) / ha;
        for x in &mut b[3..6] {
            *x = (f64::from(*x) * g) as f32;
        }
    }
    Some(RowRecord { rec, box_: b, ha, pu: pul })
}

/// `rowBox`: a row's box this frame, over its lit tiles the far tier weighs (past the near fade's start `from`,
/// inside the far cut `to`, by their coverage centres): its whole box shrunk along u; `None` when no lit tile weighs.
pub fn row_box(row: &Row, r: &RowRecord, eye: [f64; 3], from: f64, to: f64) -> Option<[f64; LC_BOX]> {
    let (rec, b) = (&r.rec, &r.box_);
    let n1 = row.js.len() - 1;
    let g = |i: usize| f64::from(rec[i]);
    let (px, py, pz) = (g(20), g(21), g(22));
    let (cx, cy, cz) = (g(0) + g(24) - eye[0], g(1) + g(25) - eye[1], g(2) + g(26) - eye[2]);
    let (mut ja, mut jb) = (None, 0usize);
    let mut p3 = 1.0;
    for j in 0..=n1 {
        if (row.states / p3).floor() % 3.0 != 0.0 {
            let jf = j as f64;
            let d = len3(cx + px * jf, cy + py * jf, cz + pz * jf);
            if d > from && d < to {
                ja.get_or_insert(j);
                jb = j;
            }
        }
        p3 *= 3.0;
    }
    let mut ja = ja?;
    if !(r.ha > 0.0) {
        ja = 0;
        jb = n1;
    }
    let (ja, jb, n1) = (ja as f64, jb as f64, n1 as f64);
    let k = 0.5 * (ja + jb) - 0.5 * n1;
    let gr = if r.ha > 0.0 { (r.ha + 0.5 * (jb - ja) * r.pu) / (r.ha + 0.5 * n1 * r.pu) } else { 1.0 };
    let bf = |i: usize| f64::from(b[i]);
    let mut out = [0.0; LC_BOX];
    out[0] = bf(0) + px * k;
    out[1] = bf(1) + py * k;
    out[2] = bf(2) + pz * k;
    for (i, o) in out.iter_mut().enumerate().skip(3) {
        *o = if i < 6 { bf(i) * gr } else { bf(i) };
    }
    Some(out)
}

// ------------------------------------------------------------------------------------------- the frame

/// A far row the gather found this frame: its nearest and farthest possible tile, the row, its record (made once
/// with [`row_record`]) and its mask's key.
#[derive(Clone, Debug)]
pub struct FarCand {
    pub d_min: f64,
    pub d_max: f64,
    pub row: Row,
    pub rec: Option<RowRecord>,
    pub mask: String,
}

/// What a frame hands [`WindowLightFrame::frame`] (WindowLightPass.frame's options, its gathered windows given).
pub struct FrameIn<'a> {
    pub kind: Kind,
    pub eye: [f64; 3],
    pub view: &'a [f64; 16],
    pub proj: &'a [f64; 16],
    pub now: f64,
    /// The rooms' lamp, display colour already decoded, or `None`.
    pub lamp: Option<[f64; 3]>,
    pub shadows: bool,
    /// The Window light part's Day only: no moon, the rest faded by the day's share.
    pub day_only: bool,
    pub cands: Vec<Cand>,
    pub far: Vec<FarCand>,
}

/// The frame's lights, as the shader's two blocks and the two grid bands (WindowLightPass's frame state).
pub struct WindowLightFrame {
    pub masks: MaskLayers,
    /// The outside's light, colours decoded (setOutside).
    pub outside: Option<Outside>,
    /// The near block: WL_MAX_LIGHTS lights.
    pub data: Vec<f32>,
    /// Each light's reach as a box, for the grid.
    pub boxes: Vec<f64>,
    pub space: ClusterSpace,
    /// The far block: the rows, then the frame's two words.
    pub far_data: Vec<f32>,
    pub far_boxes: Vec<f64>,
    pub far_space: ClusterSpace,
    pub count: usize,
    pub far_count: usize,
    pub dropped: usize,
    cut_far: f64,
    cuts: [f64; 2],
    at: [f64; 2],
    fit_cut: [f64; 3],
    fit_at: [f64; 3],
}

impl Default for WindowLightFrame {
    fn default() -> Self {
        WindowLightFrame {
            masks: MaskLayers::default(),
            outside: None,
            data: vec![0.0; WL_MAX_LIGHTS * WL_FLOATS],
            boxes: vec![0.0; WL_MAX_LIGHTS * LC_BOX],
            space: ClusterSpace::new(WL_MAX_LIGHTS),
            far_data: vec![0.0; WL_FAR_FLOATS],
            far_boxes: vec![0.0; WL_FAR_MAX * LC_BOX],
            far_space: ClusterSpace::new(WL_FAR_MAX),
            count: 0,
            far_count: 0,
            dropped: 0,
            cut_far: WL_FAR_GATHER,
            cuts: [WL_GATHER; 2],
            at: [0.0; 2],
            fit_cut: [f64::INFINITY; 3],
            fit_at: [f64::NEG_INFINITY; 3],
        }
    }
}

const FAR: usize = 2;

fn fround(x: f64) -> f64 {
    f64::from(x as f32)
}

impl WindowLightFrame {
    fn held(&self, band: usize, now: f64) -> f64 {
        if now - self.fit_at[band] < WL_FIT_HOLD_MS {
            self.fit_cut[band]
        } else {
            f64::INFINITY
        }
    }

    /// `_fitBand`: a band's lights into its grid - the nearest `n` that fit its list; answers how many stand.
    fn fit_band(boxes: &[f64], n: usize, view: &[f64; 16], proj: &[f64; 16], space: &mut ClusterSpace) -> usize {
        let mut fit = n;
        while fit > 0 && !build_light_cluster_boxes(boxes, fit, view, proj, space) {
            fit = (fit - 1).min((((fit * CLUSTER_LIST_CAP) as f64 / space.need as f64) * 0.9).floor() as usize);
        }
        if fit == 0 {
            build_light_cluster_boxes(boxes, 0, view, proj, space);
        }
        fit
    }

    /// THE FRAME'S LIGHTS: fills the blocks, the boxes and both grid bands from the frame's gathered windows and rows;
    /// answers the count written.
    pub fn frame(&mut self, f: FrameIn) -> usize {
        let ki = f.kind as usize;
        let o = self.outside.clone();
        let o = o.as_ref();
        let sun_dir = if wl_sun_up(o) { o.map(|o| o.sun_dir) } else { None };
        let moon_dir = match o {
            Some(o) if sun_dir.is_none() && !f.day_only && o.moon_scale > 0.0 && o.moon_dir[1] > 0.05 => {
                Some(o.moon_dir)
            }
            _ => None,
        };
        let share = wl_day_share(o);
        let dim = if f.day_only { share } else { 1.0 };
        let key_gain = if sun_dir.is_some() { WL_SUN_GAIN } else { WL_MOON_GAIN } * dim;
        let glow_gain = wl_glow_gain(share) * dim;
        let key_c = o.and_then(|o| {
            if sun_dir.is_some() {
                Some(o.sun_color.map(|v| v * o.sun_scale))
            } else if moon_dir.is_some() {
                Some(o.moon_color.map(|v| v * o.moon_scale))
            } else {
                None
            }
        });
        let sky_c = o.map(|o| o.sky);
        // the caller's gather hands only windows of the frame's kind that can light (a lamp by night, an outside)
        let mut cand = f.cands;
        cand.sort_by(|a, b| a.d.total_cmp(&b.d));
        let n = cand.len().min(WL_MAX_LIGHTS);
        let want = (if n < cand.len() { cand[n - 1].d } else { WL_GATHER }).min(self.held(ki, f.now));
        let dt = if self.at[ki] != 0.0 { ((f.now - self.at[ki]) / 1000.0).clamp(0.0, 0.25) } else { 0.0 };
        self.at[ki] = f.now;
        self.cuts[ki] =
            if dt > 0.0 { self.cuts[ki] + (want - self.cuts[ki]) * (1.0 - exp(-WL_CUT_EASE * dt)) } else { want };
        // never past the first tile the block leaves out
        if n < cand.len() {
            self.cuts[ki] = self.cuts[ki].min(cand[n].d);
        }
        let mut cut = self.cuts[ki].min(WL_GATHER);
        let mut w = 0;
        let (mut ld, mut lf) = (vec![], vec![]);
        self.dropped = 0;
        for c in &cand[..n] {
            if c.d >= cut {
                break;
            }
            let fade = wl_fade(c.d, cut);
            let Some(mask_box) = self.masks.box_of(&c.mask) else { continue };
            let Some(layer) = self.masks.resident(&c.mask, f.now) else { continue };
            let l = match f.kind {
                Kind::Street => lamp_light(c, mask_box, layer, f.lamp.unwrap_or_default(), fade),
                Kind::Inside => sun_light(
                    c,
                    mask_box,
                    layer,
                    sun_dir.or(moon_dir),
                    key_gain,
                    glow_gain,
                    key_c,
                    sky_c.unwrap_or_default(),
                    f.shadows,
                    fade,
                ),
            };
            let Some(l) = l else { continue };
            write_window_light(&mut self.data, w, &l);
            let b = window_light_box(&l, l.beam, true);
            for (d, s) in self.boxes[w * LC_BOX..(w + 1) * LC_BOX].iter_mut().zip(b) {
                *d = fround(s);
            }
            ld.push(c.d);
            lf.push(fade);
            w += 1;
        }
        let fit = Self::fit_band(&self.boxes, w, f.view, f.proj, &mut self.space);
        if fit < w {
            self.dropped += w - fit;
            self.cuts[ki] = self.cuts[ki].min(ld[fit]);
            cut = ld[fit];
            for i in 0..fit {
                scale_window_light(&mut self.data, i, wl_fade(ld[i], cut) / lf[i]);
            }
            self.fit_cut[ki] = cut;
            self.fit_at[ki] = f.now;
        }
        let w = fit;
        let asked = match (f.kind, f.lamp) {
            (Kind::Street, Some(lamp)) => self.far_frame(f.eye, cut, lamp, f.now, dt, f.far),
            _ => (0, vec![]),
        };
        let wf = Self::fit_band(&self.far_boxes, asked.0, f.view, f.proj, &mut self.far_space);
        if wf < asked.0 {
            self.dropped += asked.0 - wf;
            self.cut_far = self.cut_far.min(asked.1[wf]);
            self.far_data[WL_FAR_MAX * WL_FLOATS + 7] = self.cut_far as f32;
            self.fit_cut[FAR] = self.cut_far;
            self.fit_at[FAR] = f.now;
        }
        self.count = w;
        self.far_count = wf;
        w + wf
    }

    /// `_farFrame`: the far tier's rows past the near fade's start, the nearest WL_FAR_MAX by their nearest tile,
    /// their cut easing as the near one's does, into the far block and boxes, the frame's two words last. Answers the
    /// rows written and each one's nearest tile.
    fn far_frame(
        &mut self,
        eye: [f64; 3],
        cut: f64,
        lamp: [f64; 3],
        now: f64,
        dt: f64,
        mut pool: Vec<FarCand>,
    ) -> (usize, Vec<f64>) {
        let from = cut * WL_FADE_FROM;
        let mut fc: Vec<usize> = (0..pool.len().min(WL_FAR_KEY_N)).filter(|&i| pool[i].d_max > from).collect();
        fc.sort_by_key(|&i| ((pool[i].d_min * WL_FAR_KEY).floor() as i64, i));
        let n = fc.len();
        let keep = n.min(WL_FAR_MAX);
        let want = (if keep < n { pool[fc[keep - 1]].d_min } else { WL_FAR_GATHER }).min(self.held(FAR, now));
        self.cut_far =
            if dt > 0.0 { self.cut_far + (want - self.cut_far) * (1.0 - exp(-WL_CUT_EASE * dt)) } else { want };
        if keep < n {
            self.cut_far = self.cut_far.min(pool[fc[keep]].d_min);
        }
        let cut_f = self.cut_far.min(WL_FAR_GATHER);
        let mut w = 0;
        let mut fd = vec![];
        for &i in &fc[..keep] {
            let c = &mut pool[i];
            if c.d_min >= cut_f {
                break;
            }
            let Some(layer) = self.masks.resident(&c.mask, now) else { continue };
            let Some(r) = &c.rec else { continue };
            let Some(b) = row_box(&c.row, r, eye, from, cut_f) else { continue };
            let mut rec = r.rec;
            rec[23] = (layer as f64 + 256.0 * f64::from(kind::ROW)) as f32;
            self.far_data[w * WL_FLOATS..(w + 1) * WL_FLOATS].copy_from_slice(&rec);
            for (d, s) in self.far_boxes[w * LC_BOX..(w + 1) * LC_BOX].iter_mut().zip(b) {
                *d = fround(s);
            }
            fd.push(c.d_min);
            w += 1;
        }
        let h = WL_FAR_MAX * WL_FLOATS;
        let words = [
            eye[0],
            eye[1],
            eye[2],
            cut,
            lamp[0] * WL_LAMP_GOBO,
            lamp[1] * WL_LAMP_GOBO,
            lamp[2] * WL_LAMP_GOBO,
            cut_f,
        ];
        for (d, s) in self.far_data[h..h + 8].iter_mut().zip(words) {
            *d = s as f32;
        }
        (w, fd)
    }
}

// ------------------------------------------------------------------------------------------- the GPU side

/// `windowLightGlsl`'s options: `group` the bind group the block is on, `atten` the lane's lamp falloff (a WGSL
/// expression of `rl`, the lamp's distance, and `r`), and whether a kind 1 light reads the flat's sun word.
pub fn window_light_wgsl(group: u32, atten: &str, flat_sun: bool) -> String {
    include_str!("shaders/window_light.wgsl")
        .replace("{{GROUP}}", &group.to_string())
        .replace("{{ATTEN}}", atten)
        .replace("{{SUN}}", if flat_sun { "flat_sun" } else { "1.0" })
}

/// The classic lane's falloff, the default `atten`.
pub const WL_CLASSIC_ATTEN: &str = "wl_classic_atten(rl, r)";

/// The grid texture: the three bands of LC1's grid, one under the other.
pub const WL_GRID_SIZE: (u32, u32) = (crate::light_clusters::CLUSTER_GRID_W as u32, (3 * CLUSTER_Z) as u32);
/// The list texture: the three bands' lists, one under the other.
pub const WL_LIST_SIZE: (u32, u32) = (CLUSTER_LIST_W as u32, (3 * CLUSTER_LIST_ROWS) as u32);

/// The window light's GPU side (WindowLightPass's block, far block, mask array and LC1's two textures): one bind group
/// the lit programs read through [`window_light_wgsl`].
pub struct WindowLightGpu {
    pub layout: wgpu::BindGroupLayout,
    pub group: wgpu::BindGroup,
    near: wgpu::Buffer,
    far: wgpu::Buffer,
    ctl: wgpu::Buffer,
    mask: wgpu::Texture,
    grid: wgpu::Texture,
    list: wgpu::Texture,
}

/// The block's control word: on, the grid's rect (origin, tiles a pixel), the slices' depth parameters, the camera's
/// forward and offset (a point's view depth is dot(fwd, wp) + w).
pub fn win_ctl(on: u32, viewport: [f32; 4], fwd: [f32; 4]) -> [f32; 16] {
    let zs = crate::light_clusters::cluster_z_scale() as f32;
    let (x, y) = (crate::light_clusters::CLUSTER_X as f32, crate::light_clusters::CLUSTER_Y as f32);
    [
        on as f32,
        0.0,
        0.0,
        0.0,
        viewport[0],
        viewport[1],
        x / viewport[2],
        y / viewport[3],
        (1.0 / crate::light_clusters::CLUSTER_NEAR) as f32,
        zs,
        0.0,
        0.0,
        fwd[0],
        fwd[1],
        fwd[2],
        fwd[3],
    ]
}

fn mip_chain(base: &[u8]) -> Vec<Vec<u8>> {
    let mut out = vec![base.to_vec()];
    let mut s = WL_MASK_SIZE;
    while s > 1 {
        let prev = out.last().expect("level");
        let h = s / 2;
        let lv = (0..h * h)
            .map(|i| {
                let (x, y) = (2 * (i % h), 2 * (i / h));
                let sum: u32 = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
                    .iter()
                    .map(|&(a, b)| u32::from(prev[b * s + a]))
                    .sum();
                ((sum + 2) / 4) as u8
            })
            .collect();
        out.push(lv);
        s = h;
    }
    out
}

impl WindowLightGpu {
    pub fn new(device: &wgpu::Device) -> Self {
        let uni = |binding, size: u64| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(size),
            },
            count: None,
        };
        let tex = |binding, sample_type, view_dimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false },
            count: None,
        };
        let near_size = (WL_MAX_LIGHTS * WL_FLOATS * 4) as u64;
        let far_size = (WL_FAR_FLOATS * 4) as u64;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("window light"),
            entries: &[
                uni(0, near_size),
                uni(1, far_size),
                uni(2, 64),
                tex(3, wgpu::TextureSampleType::Float { filterable: true }, wgpu::TextureViewDimension::D2Array),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                tex(5, wgpu::TextureSampleType::Uint, wgpu::TextureViewDimension::D2),
                tex(6, wgpu::TextureSampleType::Uint, wgpu::TextureViewDimension::D2),
            ],
        });
        let buf = |size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("window light"),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let (near, far, ctl) = (buf(near_size), buf(far_size), buf(64));
        let texture = |w, h, layers, mips, format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("window light"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: layers },
                mip_level_count: mips,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let s = WL_MASK_SIZE as u32;
        let mask = texture(s, s, WL_MASK_LAYERS as u32, s.ilog2() + 1, wgpu::TextureFormat::R8Unorm);
        let grid = texture(WL_GRID_SIZE.0, WL_GRID_SIZE.1, 1, 1, wgpu::TextureFormat::Rg32Uint);
        let list = texture(WL_LIST_SIZE.0, WL_LIST_SIZE.1, 1, 1, wgpu::TextureFormat::R8Uint);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("window mask"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let mask_view = mask.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let (grid_view, list_view) = (grid.create_view(&Default::default()), list.create_view(&Default::default()));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window light"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: near.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: far.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: ctl.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&mask_view) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&sampler) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&grid_view) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&list_view) },
            ],
        });
        WindowLightGpu { layout, group, near, far, ctl, mask, grid, list }
    }

    fn band(&self, queue: &wgpu::Queue, band: u32, space: &ClusterSpace) {
        let grid: Vec<u32> = space.grid.iter().map(|&v| u32::from(v)).collect();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.grid,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: band * CLUSTER_Z as u32, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&grid),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(WL_GRID_SIZE.0 * 8), rows_per_image: None },
            wgpu::Extent3d { width: WL_GRID_SIZE.0, height: CLUSTER_Z as u32, depth_or_array_layers: 1 },
        );
        if space.rows > 0 {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.list,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: 0, y: band * CLUSTER_LIST_ROWS as u32, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &space.list[..space.rows * CLUSTER_LIST_W],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(CLUSTER_LIST_W as u32),
                    rows_per_image: None,
                },
                wgpu::Extent3d { width: CLUSTER_LIST_W as u32, height: space.rows as u32, depth_or_array_layers: 1 },
            );
        }
    }

    /// The frame's lights up: the blocks (the lights written), the two bands of the grid, the masks put up this frame
    /// with their mips, and the control word (`ctl`, from [`win_ctl`]).
    pub fn upload(&self, queue: &wgpu::Queue, frame: &mut WindowLightFrame, ctl: [f32; 16]) {
        for (layer, bytes) in frame.masks.take_uploads() {
            let mut s = WL_MASK_SIZE as u32;
            for (level, data) in mip_chain(bytes).iter().enumerate() {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &self.mask,
                        mip_level: level as u32,
                        origin: wgpu::Origin3d { x: 0, y: 0, z: layer as u32 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    data,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(s), rows_per_image: Some(s) },
                    wgpu::Extent3d { width: s, height: s, depth_or_array_layers: 1 },
                );
                s = (s / 2).max(1);
            }
        }
        if frame.count > 0 {
            queue.write_buffer(&self.near, 0, bytemuck::cast_slice(&frame.data[..frame.count * WL_FLOATS]));
        }
        queue.write_buffer(&self.far, 0, bytemuck::cast_slice(&frame.far_data));
        queue.write_buffer(&self.ctl, 0, bytemuck::cast_slice(&ctl));
        self.band(queue, 1, &frame.space);
        self.band(queue, 2, &frame.far_space);
    }
}
