//! src/world/interior/interiorGlass.js: which texels of a building interior's window wall are glass, the data side of the real windows.
//! A building set's window record is read against its twin (the same wall without the window): the glass index
//! anywhere, and the glass ramp's colours where the art is new and dense; then only the panes and their edges.

use dfo_assets::baseimage::DfBitmap;

/// The palette index that marks glass (getWindowColors32's default).
pub const GLASS_INDEX: u8 = 0xff;
/// The palette indices a window wall's glass is painted in.
pub const GLASS_RAMP: [u8; 18] = [96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 86, 216, 222, 223];
/// A window wall's record and its twin's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteriorWindow {
    pub record: u32,
    pub twin: u32,
}
pub const INTERIOR_WINDOW: InteriorWindow = InteriorWindow { record: 2, twin: 1 };
/// src/world/climateSwaps.js BUILDING_INTERIOR_SETS: the Interior_* sets a building is laid out from.
const BUILDING_INTERIOR_SETS: [i64; 9] = [11, 16, 28, 37, 40, 44, 60, 63, 66];
const INTERIOR_BASES: [i64; 4] = [0, 1, 3, 4];
pub const GLASS_DENSE_RADIUS: i64 = 2;
pub const GLASS_DENSE_SHARE: f64 = 0.8;
pub const GLASS_CORE_NEIGHBOURS: u32 = 3;
pub const GLASS_BRIDGE: i64 = 3;
pub const GLASS_MIN_TEXELS: u32 = 24;

/// isInteriorGlassArchive: a building interior's texture archive, in a climate an interior is laid out in.
pub fn is_interior_glass_archive(archive: i64) -> bool {
    (0..500).contains(&archive)
        && INTERIOR_BASES.contains(&(archive / 100))
        && BUILDING_INTERIOR_SETS.contains(&(archive % 100))
}

/// interiorWindowOf: the archive's window wall and its twin, or None.
pub fn interior_window_of(archive: i64) -> Option<InteriorWindow> {
    if !is_interior_glass_archive(archive) {
        return None;
    }
    match archive {
        11 => None,
        111 => Some(InteriorWindow { record: 1, twin: 0 }),
        _ => Some(INTERIOR_WINDOW),
    }
}

/// glassTexelCount: the white texels of an RGBA mask.
pub fn glass_texel_count(colors: &[u8]) -> usize {
    colors.chunks_exact(4).filter(|c| c[0] > 127).count()
}

/// windowGlassTexels: the glass of a window wall, texel by texel in the bitmap's own rows (1 = glass).
pub fn window_glass_texels(win: &DfBitmap, twin: Option<&DfBitmap>) -> Vec<u8> {
    let (w, h) = (win.width as i64, win.height as i64);
    let d = &win.data;
    let n = (w * h) as usize;
    let mut fresh = vec![0u8; n];
    if let Some(t) = twin.filter(|t| t.width == win.width && t.height == win.height) {
        for i in 0..n {
            fresh[i] = u8::from(d[i] != t.data[i]);
        }
    }
    let r = GLASS_DENSE_RADIUS;
    let dense = |x: i64, y: i64| {
        let (mut k, mut f) = (0u32, 0u32);
        for yy in 0.max(y - r)..=(h - 1).min(y + r) {
            for xx in 0.max(x - r)..=(w - 1).min(x + r) {
                k += 1;
                f += fresh[(yy * w + xx) as usize] as u32;
            }
        }
        f as f64 >= GLASS_DENSE_SHARE * k as f64
    };
    let mut cand = vec![0u8; n];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let glass = d[i] == GLASS_INDEX || (fresh[i] != 0 && GLASS_RAMP.contains(&d[i]) && dense(x, y));
            cand[i] = u8::from(glass);
        }
    }
    pane_texels(&cand, w as usize, h as usize)
}

/// paneTexels: of the candidates, only the panes (a texel with GLASS_CORE_NEIGHBOURS candidate neighbours, joined
/// across GLASS_BRIDGE, GLASS_MIN_TEXELS of them) and their edges.
pub fn pane_texels(cand: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (w, h) = (w as i64, h as i64);
    let n = (w * h) as usize;
    let at = |x: i64, y: i64| (y * w + x) as usize;
    let mut core = vec![0u8; n];
    for y in 0..h {
        for x in 0..w {
            if cand[at(x, y)] == 0 {
                continue;
            }
            let mut k = 0;
            for yy in 0.max(y - 1)..=(h - 1).min(y + 1) {
                for xx in 0.max(x - 1)..=(w - 1).min(x + 1) {
                    if (xx != x || yy != y) && cand[at(xx, yy)] != 0 {
                        k += 1;
                    }
                }
            }
            core[at(x, y)] = u8::from(k >= GLASS_CORE_NEIGHBOURS);
        }
    }
    let mut comp = vec![-1i32; n];
    let mut kept: Vec<bool> = Vec::new();
    for i0 in 0..n {
        if core[i0] == 0 || comp[i0] >= 0 {
            continue;
        }
        let id = kept.len() as i32;
        let mut stack = vec![i0 as i64];
        let mut size = 0u32;
        comp[i0] = id;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            size += 1;
            for yy in 0.max(y - GLASS_BRIDGE)..=(h - 1).min(y + GLASS_BRIDGE) {
                for xx in 0.max(x - GLASS_BRIDGE)..=(w - 1).min(x + GLASS_BRIDGE) {
                    let j = at(xx, yy);
                    if core[j] != 0 && comp[j] < 0 {
                        comp[j] = id;
                        stack.push(j as i64);
                    }
                }
            }
        }
        kept.push(size >= GLASS_MIN_TEXELS);
    }
    let mut out = vec![0u8; n];
    for y in 0..h {
        for x in 0..w {
            if cand[at(x, y)] == 0 {
                continue;
            }
            'rows: for yy in 0.max(y - 1)..=(h - 1).min(y + 1) {
                for xx in 0.max(x - 1)..=(w - 1).min(x + 1) {
                    let j = at(xx, yy);
                    if core[j] != 0 && kept[comp[j] as usize] {
                        out[at(x, y)] = 1;
                        break 'rows;
                    }
                }
            }
        }
    }
    out
}

/// A glass mask: RGBA, white where glass, rows bottom-up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlassMask {
    pub width: usize,
    pub height: usize,
    pub colors: Vec<u8>,
}

/// interiorGlassMask: a building set's window wall's mask, else None. `bitmap_of` reads the archive's twin record.
pub fn interior_glass_mask(
    archive: i64,
    record: u32,
    bitmap: &DfBitmap,
    bitmap_of: impl FnOnce(u32) -> Option<DfBitmap>,
) -> Option<GlassMask> {
    let win = interior_window_of(archive)?;
    if record != win.record {
        return None;
    }
    let twin = bitmap_of(win.twin);
    let glass = window_glass_texels(bitmap, twin.as_ref());
    let (w, h) = (bitmap.width as usize, bitmap.height as usize);
    let mut colors = vec![0u8; w * h * 4];
    let mut n = 0;
    for y in 0..h {
        for x in 0..w {
            if glass[y * w + x] == 0 {
                continue;
            }
            n += 1;
            let o = ((h - 1 - y) * w + x) * 4;
            colors[o..o + 4].copy_from_slice(&[255; 4]);
        }
    }
    (n > 0).then_some(GlassMask { width: w, height: h, colors })
}

/// glassMaskFromAlpha: a cutout picture's holes (alpha under a half) as a glass mask.
pub fn glass_mask_from_alpha(width: usize, height: usize, colors: &[u8]) -> GlassMask {
    let mut out = vec![0u8; colors.len()];
    for (o, s) in out.chunks_exact_mut(4).zip(colors.chunks_exact(4)) {
        if s[3] < 128 {
            o.copy_from_slice(&[255; 4]);
        }
    }
    GlassMask { width, height, colors: out }
}
