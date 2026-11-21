//! The zone's mask: a grid of cells over world map pixels, what the maps paint and hide by and the rings are read
//! from. Ported from `src/systems/wild/wildZone.js` (`buildWildMask` and the queries over its answer).
//!
//! Pixels are world map pixels, in the Bay or past it (negative or past 999 alike): a mask carries its own origin.

use std::collections::HashMap;

use dfo_motor::jsmath as m;
use serde::{Deserialize, Serialize};

use super::zone::{WILD_NEAR_PX, WILD_RINGS};

/// The most pixels a cell's side may be for the exact pixel law (`src/systems/wild/wildZone.js` `PIXEL_CELL_MAX`).
pub const PIXEL_CELL_MAX: i64 = 4;

/// A box of cells, both ends in (`src/systems/wild/wildZone.js` `box`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellBox {
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
}

/// A point on the world map, pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

/// The zone's mask (`src/systems/wild/wildZone.js` `buildWildMask`'s answer).
#[derive(Clone, Debug, Default)]
pub struct WildMask {
    pub width: usize,
    pub height: usize,
    /// The world pixel of cell (0, 0)'s corner.
    pub ox: i64,
    pub oy: i64,
    /// A cell's side, pixels.
    pub cell: i64,
    /// 1 where the cell is in the zone (an enclosed hole filled).
    pub inside: Vec<u8>,
    /// 1 where the cell is within the near band of the zone.
    pub near: Vec<u8>,
    /// Chamfer depth from the zone's edge, 3 a side step and 4 a diagonal.
    pub depth: Vec<u16>,
    pub max_depth: u32,
    /// Every cell the zone touches, or `None` for an empty zone.
    pub bbox: Option<CellBox>,
    /// The exact pixel law: a cell's pixels as bits (row-major in the cell), when built with one.
    pub bits: Option<Vec<u16>>,
}

impl WildMask {
    /// Are the mask's arrays the grid's size and its box on the grid (always so for `build_wild_mask`'s answer). The
    /// walks over the whole mask answer nothing for one that is not.
    pub fn is_sound(&self) -> bool {
        let n = self.width * self.height;
        let on = |b: &CellBox| {
            b.x0 >= 0
                && b.y0 >= 0
                && b.x0 <= b.x1
                && b.y0 <= b.y1
                && b.x1 < self.width as i64
                && b.y1 < self.height as i64
        };
        self.cell >= 1
            && self.inside.len() == n
            && self.near.len() == n
            && self.depth.len() == n
            && self.bits.as_ref().is_none_or(|b| b.len() == n && self.cell <= PIXEL_CELL_MAX)
            && self.bbox.as_ref().is_none_or(on)
    }
}

/// What `build_wild_mask` takes (`src/systems/wild/wildZone.js` `buildWildMask`'s options).
pub struct MaskSpec<'a> {
    pub width: usize,
    pub height: usize,
    pub ox: i64,
    pub oy: i64,
    pub cell: i64,
    /// The near band, pixels (`WILD_NEAR_PX` by default).
    pub near_px: f64,
    /// Is cell (cx, cy) in the zone (read when there is no exact law).
    pub in_zone: Option<&'a dyn Fn(i64, i64) -> bool>,
    /// Is world pixel (x, y) in the zone: the exact law, used for a cell of at most `PIXEL_CELL_MAX` pixels.
    pub pixel_in: Option<&'a dyn Fn(i64, i64) -> bool>,
}

impl<'a> MaskSpec<'a> {
    /// A spec with the JS's defaults: origin 0, cell 1, `WILD_NEAR_PX`, no laws.
    pub fn new(width: usize, height: usize) -> Self {
        MaskSpec { width, height, ox: 0, oy: 0, cell: 1, near_px: WILD_NEAR_PX, in_zone: None, pixel_in: None }
    }
}

/// `src/systems/wild/wildZone.js` `maskCellOf`: the cell (fractional pixels floored) a world pixel falls in.
pub fn mask_cell_of(mask: &WildMask, x: f64, y: f64) -> (f64, f64) {
    let c = mask.cell as f64;
    (m::floor((x - mask.ox as f64) / c), m::floor((y - mask.oy as f64) / c))
}

/// `src/systems/wild/wildZone.js` `maskWorld`: a (fractional) cell's corner on the world map.
pub fn mask_world(mask: &WildMask, cx: f64, cy: f64) -> (f64, f64) {
    let c = mask.cell as f64;
    (mask.ox as f64 + cx * c, mask.oy as f64 + cy * c)
}

fn on_grid(mask: &WildMask, cx: f64, cy: f64) -> Option<usize> {
    if cx >= 0.0 && cy >= 0.0 && cx < mask.width as f64 && cy < mask.height as f64 {
        Some(cy as usize * mask.width + cx as usize)
    } else {
        None
    }
}

/// `src/systems/wild/wildZone.js` `maskWorldBox`: the zone's box in world pixels, both ends in.
pub fn mask_world_box(mask: &WildMask) -> Option<CellBox> {
    let b = mask.bbox?;
    let c = mask.cell;
    let (x0, y0) = (mask.ox + b.x0 * c, mask.oy + b.y0 * c);
    Some(CellBox { x0, y0, x1: x0 + (b.x1 - b.x0 + 1) * c - 1, y1: y0 + (b.y1 - b.y0 + 1) * c - 1 })
}

/// `src/systems/wild/wildZone.js` `ringOfDepth`: the ring (1 the edge .. 4 the heart) of a depth, 0 for none.
pub fn ring_of_depth(mask: &WildMask, d: f64) -> u32 {
    if d == 0.0 || d.is_nan() || mask.max_depth == 0 {
        return 0;
    }
    let r = m::ceil((d / f64::from(mask.max_depth)) * f64::from(WILD_RINGS));
    m::max(1.0, m::min(f64::from(WILD_RINGS), r)) as u32
}

/// `src/systems/wild/wildZone.js` `ringOfCell`: a cell's ring, 0 off the grid or out of the zone.
pub fn ring_of_cell(mask: &WildMask, cx: f64, cy: f64) -> u32 {
    match on_grid(mask, cx, cy) {
        Some(i) => mask.depth.get(i).map_or(0, |d| ring_of_depth(mask, f64::from(*d))),
        None => 0,
    }
}

/// `src/systems/wild/wildZone.js` `fillEnclosed`: fill, in place, every out cell the grid's border cannot reach.
pub fn fill_enclosed(inside: &mut [u8], width: usize, height: usize) {
    let n = width * height;
    if n == 0 || inside.len() < n {
        return;
    }
    let mut reached = vec![0u8; n];
    let mut stack: Vec<usize> = Vec::new();
    let seed = |i: usize, stack: &mut Vec<usize>, reached: &mut [u8]| {
        if inside[i] == 0 && reached[i] == 0 {
            reached[i] = 1;
            stack.push(i);
        }
    };
    for x in 0..width {
        seed(x, &mut stack, &mut reached);
        seed((height - 1) * width + x, &mut stack, &mut reached);
    }
    for y in 0..height {
        seed(y * width, &mut stack, &mut reached);
        seed(y * width + width - 1, &mut stack, &mut reached);
    }
    while let Some(i) = stack.pop() {
        let x = i % width;
        if x > 0 {
            seed(i - 1, &mut stack, &mut reached);
        }
        if x < width - 1 {
            seed(i + 1, &mut stack, &mut reached);
        }
        if i >= width {
            seed(i - width, &mut stack, &mut reached);
        }
        if i < (height - 1) * width {
            seed(i + width, &mut stack, &mut reached);
        }
    }
    for i in 0..n {
        if inside[i] == 0 && reached[i] == 0 {
            inside[i] = 1;
        }
    }
}

/// `src/systems/wild/wildZone.js` `pixelBits`: each cell's pixels by the exact law, holes no border reaches filled.
fn pixel_bits(spec: &MaskSpec, pixel_in: &dyn Fn(i64, i64) -> bool) -> Vec<u16> {
    let (width, height, cell) = (spec.width, spec.height, spec.cell);
    let n = width * height;
    let cu = cell as usize;
    let full: u16 = ((1u32 << (cell * cell)) - 1) as u16;
    let mid = cell / 2;
    let s_n = cu * cu;
    let (ox, oy) = (spec.ox, spec.oy);
    let mut mids = vec![0u8; n];
    let mut bits = vec![0u16; n];
    let mut band = vec![0u8; n];
    for cy in 0..height {
        for cx in 0..width {
            mids[cy * width + cx] = u8::from(pixel_in(ox + cx as i64 * cell + mid, oy + cy as i64 * cell + mid));
        }
    }
    for cy in 0..height {
        for cx in 0..width {
            let i = cy * width + cx;
            let v = mids[i];
            if v != 0 && (cx == 0 || cy == 0 || cx == width - 1 || cy == height - 1) {
                band[i] = 1;
            }
            if cx + 1 < width && mids[i + 1] != v {
                band[i] = 1;
                band[i + 1] = 1;
            }
            if cy + 1 < height {
                let j = i + width;
                if mids[j] != v {
                    band[i] = 1;
                    band[j] = 1;
                }
                if cx + 1 < width && mids[j + 1] != v {
                    band[i] = 1;
                    band[j + 1] = 1;
                }
                if cx > 0 && mids[j - 1] != v {
                    band[i] = 1;
                    band[j - 1] = 1;
                }
            }
        }
    }
    for cy in 0..height {
        for cx in 0..width {
            let i = cy * width + cx;
            if band[i] == 0 {
                bits[i] = if mids[i] != 0 { full } else { 0 };
                continue;
            }
            let mut b = 0u16;
            for sy in 0..cu {
                for sx in 0..cu {
                    if pixel_in(ox + cx as i64 * cell + sx as i64, oy + cy as i64 * cell + sy as i64) {
                        b |= 1 << (sy * cu + sx);
                    }
                }
            }
            bits[i] = b;
        }
    }
    // the flood from the grid's border, a whole cell at a time where the band is not, a pixel at a time where it is
    let mut reached = vec![0u16; n];
    let mut units: Vec<usize> = Vec::new();
    let mut pix: Vec<usize> = Vec::new();
    struct Flood<'b> {
        width: usize,
        height: usize,
        cu: usize,
        full: u16,
        bits: &'b [u16],
        band: &'b [u8],
    }
    impl Flood<'_> {
        fn enter(&self, st: (&mut [u16], &mut Vec<usize>, &mut Vec<usize>), cx: i64, cy: i64, sx: usize, sy: usize) {
            let (reached, units, pix) = st;
            if cx < 0 || cy < 0 || cx >= self.width as i64 || cy >= self.height as i64 {
                return;
            }
            let i = cy as usize * self.width + cx as usize;
            let b: u16 = 1 << (sy * self.cu + sx);
            if (self.bits[i] | reached[i]) & b != 0 {
                return;
            }
            if self.band[i] == 0 {
                reached[i] = self.full;
                units.push(i);
                return;
            }
            reached[i] |= b;
            pix.push(i * self.cu * self.cu + sy * self.cu + sx);
        }
        /// A side of cell (cx, cy): `sx` or `sy` None runs along it.
        fn side(
            &self,
            st: (&mut [u16], &mut Vec<usize>, &mut Vec<usize>),
            cx: i64,
            cy: i64,
            sx: Option<usize>,
            sy: Option<usize>,
        ) {
            let (reached, units, pix) = st;
            if cx < 0 || cy < 0 || cx >= self.width as i64 || cy >= self.height as i64 {
                return;
            }
            let i = cy as usize * self.width + cx as usize;
            if self.band[i] == 0 {
                if self.bits[i] == 0 && reached[i] == 0 {
                    reached[i] = self.full;
                    units.push(i);
                }
                return;
            }
            for s in 0..self.cu {
                self.enter((&mut *reached, &mut *units, &mut *pix), cx, cy, sx.unwrap_or(s), sy.unwrap_or(s));
            }
        }
    }
    let fl = Flood { width, height, cu, full, bits: &bits, band: &band };
    let (w, h, last) = (width as i64, height as i64, cu - 1);
    for cx in 0..w {
        fl.side((&mut reached, &mut units, &mut pix), cx, 0, None, Some(0));
        fl.side((&mut reached, &mut units, &mut pix), cx, h - 1, None, Some(last));
    }
    for cy in 0..h {
        fl.side((&mut reached, &mut units, &mut pix), 0, cy, Some(0), None);
        fl.side((&mut reached, &mut units, &mut pix), w - 1, cy, Some(last), None);
    }
    loop {
        if let Some(i) = units.pop() {
            let cx = (i % width) as i64;
            let cy = (i / width) as i64;
            fl.side((&mut reached, &mut units, &mut pix), cx - 1, cy, Some(last), None);
            fl.side((&mut reached, &mut units, &mut pix), cx + 1, cy, Some(0), None);
            fl.side((&mut reached, &mut units, &mut pix), cx, cy - 1, None, Some(last));
            fl.side((&mut reached, &mut units, &mut pix), cx, cy + 1, None, Some(0));
            continue;
        }
        let Some(k) = pix.pop() else { break };
        let i = k / s_n;
        let j = k - i * s_n;
        let (sx, sy) = (j % cu, j / cu);
        let (cx, cy) = ((i % width) as i64, (i / width) as i64);
        if sx > 0 {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy, sx - 1, sy);
        } else {
            fl.enter((&mut reached, &mut units, &mut pix), cx - 1, cy, last, sy);
        }
        if sx < last {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy, sx + 1, sy);
        } else {
            fl.enter((&mut reached, &mut units, &mut pix), cx + 1, cy, 0, sy);
        }
        if sy > 0 {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy, sx, sy - 1);
        } else {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy - 1, sx, last);
        }
        if sy < last {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy, sx, sy + 1);
        } else {
            fl.enter((&mut reached, &mut units, &mut pix), cx, cy + 1, sx, 0);
        }
    }
    bits.iter().zip(&reached).map(|(&b, &r)| full & (b | !r)).collect()
}

/// `src/systems/wild/wildZone.js` `buildWildMask`: the mask of a zone over a grid of cells.
pub fn build_wild_mask(spec: &MaskSpec) -> WildMask {
    let (width, height, cell) = (spec.width, spec.height, spec.cell.max(1));
    let n = width * height;
    let exact = match spec.pixel_in {
        Some(p) if cell <= PIXEL_CELL_MAX && n > 0 => Some(pixel_bits(&MaskSpec { cell, ..*spec }, p)),
        _ => None,
    };
    let mid = cell / 2;
    let mid_bit = (mid * cell + mid) as u32;
    let at = |x: usize, y: usize| -> bool {
        match &exact {
            Some(b) => (b[y * width + x] >> mid_bit) & 1 == 1,
            None => spec.in_zone.is_some_and(|f| f(x as i64, y as i64)),
        }
    };
    let mut inside = vec![0u8; n];
    let (mut x0, mut y0, mut x1, mut y1) = (width as i64, height as i64, -1i64, -1i64);
    for y in 0..height {
        for x in 0..width {
            let touched = match &exact {
                Some(b) => b[y * width + x] != 0,
                None => at(x, y),
            };
            if !touched {
                continue;
            }
            if at(x, y) {
                inside[y * width + x] = 1;
            }
            let (xi, yi) = (x as i64, y as i64);
            x0 = x0.min(xi);
            x1 = x1.max(xi);
            y0 = y0.min(yi);
            y1 = y1.max(yi);
        }
    }
    if x1 >= 0 && exact.is_none() {
        fill_enclosed(&mut inside, width, height);
    }
    let band = m::max(1.0, m::ceil(spec.near_px / cell as f64)) as i64;
    let mut near = vec![0u8; n];
    let seed = |i: usize| match &exact {
        Some(b) => b[i] != 0,
        None => inside[i] != 0,
    };
    let (wi, hi) = (width as i64, height as i64);
    if x1 >= 0 {
        let (bx0, bx1) = ((x0 - band).max(0), (x1 + band).min(wi - 1));
        let (by0, by1) = ((y0 - band).max(0), (y1 + band).min(hi - 1));
        let mut row = vec![0u8; n];
        for y in y0..=y1 {
            for x in bx0..=bx1 {
                let mut hit = false;
                let mut k = (x - band).max(0);
                while k <= (x + band).min(wi - 1) && !hit {
                    hit = seed((y * wi + k) as usize);
                    k += 1;
                }
                row[(y * wi + x) as usize] = u8::from(hit);
            }
        }
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let mut hit = 0;
                let mut k = (y - band).max(0);
                while k <= (y + band).min(hi - 1) && hit == 0 {
                    hit = row[(k * wi + x) as usize];
                    k += 1;
                }
                near[(y * wi + x) as usize] = hit;
            }
        }
    }
    let mut depth = vec![0u16; n];
    let mut max_depth = 0u32;
    if x1 >= 0 {
        const BIG: u32 = 65000;
        let d = |depth: &[u16], x: i64, y: i64| -> u32 {
            if x < 0 || y < 0 || x >= wi || y >= hi {
                0
            } else {
                u32::from(depth[(y * wi + x) as usize])
            }
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = (y * wi + x) as usize;
                depth[i] = if inside[i] != 0 { BIG as u16 } else { 0 };
            }
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = (y * wi + x) as usize;
                if depth[i] == 0 {
                    continue;
                }
                let v = u32::from(depth[i])
                    .min(d(&depth, x - 1, y) + 3)
                    .min(d(&depth, x, y - 1) + 3)
                    .min(d(&depth, x - 1, y - 1) + 4)
                    .min(d(&depth, x + 1, y - 1) + 4);
                depth[i] = v as u16;
            }
        }
        for y in (y0..=y1).rev() {
            for x in (x0..=x1).rev() {
                let i = (y * wi + x) as usize;
                if depth[i] == 0 {
                    continue;
                }
                let v = u32::from(depth[i])
                    .min(d(&depth, x + 1, y) + 3)
                    .min(d(&depth, x, y + 1) + 3)
                    .min(d(&depth, x + 1, y + 1) + 4)
                    .min(d(&depth, x - 1, y + 1) + 4);
                depth[i] = v as u16;
                max_depth = max_depth.max(v);
            }
        }
    }
    WildMask {
        width,
        height,
        ox: spec.ox,
        oy: spec.oy,
        cell,
        inside,
        near,
        depth,
        max_depth,
        bbox: if x1 >= 0 { Some(CellBox { x0, y0, x1, y1 }) } else { None },
        bits: exact,
    }
}

fn pixel_bit(mask: &WildMask, bits: &[u16], x: f64, y: f64) -> bool {
    let (cx, cy) = mask_cell_of(mask, x, y);
    let Some(i) = on_grid(mask, cx, cy) else { return false };
    let c = mask.cell as f64;
    let sx = m::floor(x - mask.ox as f64) - cx * c;
    let sy = m::floor(y - mask.oy as f64) - cy * c;
    let shift = super::js::to_int32(sy * c + sx) & 31;
    bits.get(i).is_some_and(|b| (i32::from(*b) >> shift) & 1 == 1)
}

fn field_at(mask: &WildMask, field: &[u8], x: f64, y: f64) -> bool {
    let (cx, cy) = mask_cell_of(mask, x, y);
    on_grid(mask, cx, cy).is_some_and(|i| field.get(i) == Some(&1))
}

/// `src/systems/wild/wildZone.js` `wildInside`: is world pixel (x, y) in the zone (the exact law first, when the mask has one).
pub fn wild_inside(mask: Option<&WildMask>, x: f64, y: f64) -> bool {
    match mask {
        None => false,
        Some(mk) => match &mk.bits {
            Some(b) => pixel_bit(mk, b, x, y),
            None => field_at(mk, &mk.inside, x, y),
        },
    }
}

/// `src/systems/wild/wildZone.js` `wildNear`: is world pixel (x, y) within the zone's near band.
pub fn wild_near(mask: Option<&WildMask>, x: f64, y: f64) -> bool {
    mask.is_some_and(|mk| field_at(mk, &mk.near, x, y))
}

/// `src/systems/wild/wildZone.js` `wildRingAt`: the ring of world pixel (x, y), 0 out of the zone.
pub fn wild_ring_at(x: f64, y: f64, mask: Option<&WildMask>) -> u32 {
    let Some(mk) = mask else { return 0 };
    if mk.depth.is_empty() || mk.max_depth == 0 {
        return if wild_inside(mask, x, y) { WILD_RINGS } else { 0 };
    }
    if mk.bits.is_some() && !wild_inside(mask, x, y) {
        return 0;
    }
    let (cx, cy) = mask_cell_of(mk, x, y);
    let r = ring_of_cell(mk, cx, cy);
    if mk.bits.is_some() {
        r.max(1)
    } else {
        r
    }
}

/// `src/systems/wild/wildZone.js` `linkEdges`: directed unit edges linked into chains, straight runs merged, mapped to the world.
pub fn link_edges(
    each: impl FnOnce(&mut dyn FnMut(i64, i64, i64, i64)),
    to_world: impl Fn(i64, i64) -> (f64, f64),
) -> Vec<Vec<Pt>> {
    type K = (i64, i64);
    let mut order: Vec<K> = Vec::new();
    let mut from: HashMap<K, Vec<K>> = HashMap::new();
    let mut into: HashMap<K, u32> = HashMap::new();
    each(&mut |ax, ay, bx, by| {
        let k = (ax, ay);
        match from.get_mut(&k) {
            Some(list) => list.push((bx, by)),
            None => {
                order.push(k);
                from.insert(k, vec![(bx, by)]);
            }
        }
        *into.entry((bx, by)).or_insert(0) += 1;
    });
    let mut heads: std::collections::VecDeque<K> =
        order.iter().copied().filter(|k| into.get(k).copied().unwrap_or(0) == 0).collect();
    let mut cursor = 0usize;
    let mut chains = Vec::new();
    while !from.is_empty() {
        let mut start = heads.pop_front();
        while let Some(k) = start {
            if from.contains_key(&k) {
                break;
            }
            start = heads.pop_front();
        }
        let start = match start {
            Some(k) => k,
            None => {
                while cursor < order.len() && !from.contains_key(&order[cursor]) {
                    cursor += 1;
                }
                match order.get(cursor) {
                    Some(k) => *k,
                    None => break,
                }
            }
        };
        let mut chain: Vec<K> = vec![start];
        let mut k = start;
        loop {
            let next = match from.get_mut(&k) {
                Some(list) => {
                    let n = list.pop();
                    if list.is_empty() {
                        from.remove(&k);
                    }
                    n
                }
                None => None,
            };
            let Some(n) = next else { break };
            let len = chain.len();
            let last = chain[len - 1];
            let merge = len >= 2 && {
                let prev = chain[len - 2];
                (prev.0 == last.0 && last.0 == n.0) || (prev.1 == last.1 && last.1 == n.1)
            };
            if merge {
                chain[len - 1] = n;
            } else {
                chain.push(n);
            }
            k = n;
            if k == start {
                break;
            }
        }
        if chain.len() > 1 {
            chains.push(
                chain
                    .into_iter()
                    .map(|(x, y)| {
                        let (wx, wy) = to_world(x, y);
                        Pt { x: wx, y: wy }
                    })
                    .collect(),
            );
        }
    }
    chains
}

/// `src/systems/wild/wildZone.js` `wildEdgeChains`: the zone's outline (cells `within` alone, when given), as world chains.
pub fn wild_edge_chains(mask: Option<&WildMask>, within: Option<&dyn Fn(i64, i64) -> bool>) -> Vec<Vec<Pt>> {
    let Some(mk) = mask.filter(|m| m.is_sound()) else { return vec![] };
    let Some(b) = mk.bbox else { return vec![] };
    if mk.bits.is_some() && within.is_none() {
        return pixel_edge_chains(mk, b);
    }
    let is_in = |x: i64, y: i64| {
        on_grid(mk, x as f64, y as f64).is_some_and(|i| mk.inside.get(i) == Some(&1)) && within.is_none_or(|f| f(x, y))
    };
    link_edges(
        |add| {
            for y in b.y0..=b.y1 {
                for x in b.x0..=b.x1 {
                    if !is_in(x, y) {
                        continue;
                    }
                    if !is_in(x, y - 1) {
                        add(x, y, x + 1, y);
                    }
                    if !is_in(x + 1, y) {
                        add(x + 1, y, x + 1, y + 1);
                    }
                    if !is_in(x, y + 1) {
                        add(x + 1, y + 1, x, y + 1);
                    }
                    if !is_in(x - 1, y) {
                        add(x, y + 1, x, y);
                    }
                }
            }
        },
        |x, y| mask_world(mk, x as f64, y as f64),
    )
}

fn pixel_edge_chains(mk: &WildMask, b: CellBox) -> Vec<Vec<Pt>> {
    let Some(bits) = &mk.bits else { return vec![] };
    let c = mk.cell;
    let full: u16 = ((1u32 << (c * c)) - 1) as u16;
    let (w, h) = (mk.width as i64, mk.height as i64);
    let is_in = |gx: i64, gy: i64| {
        if gx < 0 || gy < 0 {
            return false;
        }
        let (cx, cy) = (gx.div_euclid(c), gy.div_euclid(c));
        cx < w && cy < h && (bits[(cy * w + cx) as usize] >> ((gy - cy * c) * c + (gx - cx * c))) & 1 == 1
    };
    let whole = |cx: i64, cy: i64| cx >= 0 && cy >= 0 && cx < w && cy < h && bits[(cy * w + cx) as usize] == full;
    link_edges(
        |add| {
            for cy in b.y0..=b.y1 {
                for cx in b.x0..=b.x1 {
                    let bb = bits[(cy * w + cx) as usize];
                    if bb == 0
                        || (bb == full
                            && whole(cx - 1, cy)
                            && whole(cx + 1, cy)
                            && whole(cx, cy - 1)
                            && whole(cx, cy + 1))
                    {
                        continue;
                    }
                    for sy in 0..c {
                        for sx in 0..c {
                            if (bb >> (sy * c + sx)) & 1 == 0 {
                                continue;
                            }
                            let (x, y) = (cx * c + sx, cy * c + sy);
                            if !is_in(x, y - 1) {
                                add(x, y, x + 1, y);
                            }
                            if !is_in(x + 1, y) {
                                add(x + 1, y, x + 1, y + 1);
                            }
                            if !is_in(x, y + 1) {
                                add(x + 1, y + 1, x, y + 1);
                            }
                            if !is_in(x - 1, y) {
                                add(x, y + 1, x, y);
                            }
                        }
                    }
                }
            }
        },
        |x, y| ((mk.ox + x) as f64, (mk.oy + y) as f64),
    )
}

/// `src/systems/wild/wildZone.js` `wildRingChains`: the outline of ring `ring` and every deeper one.
pub fn wild_ring_chains(mask: Option<&WildMask>, ring: u32) -> Vec<Vec<Pt>> {
    let Some(mk) = mask else { return vec![] };
    wild_edge_chains(mask, Some(&|cx, cy| ring_of_cell(mk, cx as f64, cy as f64) >= ring))
}

/// A ring's label place (`src/systems/wild/wildZone.js` `wildRingAnchors`' entries).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RingAnchor {
    pub ring: u32,
    pub x: f64,
    pub y: f64,
}

/// `src/systems/wild/wildZone.js` `wildRingAnchors`: where each ring's label goes - the heart's centre, and each outer ring on the line
/// north of it (or the ring's own centre).
pub fn wild_ring_anchors(mask: Option<&WildMask>) -> Vec<RingAnchor> {
    let Some(mk) = mask.filter(|m| m.is_sound()) else { return vec![] };
    let Some(b) = mk.bbox else { return vec![] };
    if mk.max_depth == 0 {
        return vec![];
    }
    let rings = WILD_RINGS as usize;
    let mut sum = vec![(0.0f64, 0.0f64, 0u32); rings + 1];
    for y in b.y0..=b.y1 {
        for x in b.x0..=b.x1 {
            let r = ring_of_cell(mk, x as f64, y as f64) as usize;
            if r != 0 {
                sum[r].0 += x as f64 + 0.5;
                sum[r].1 += y as f64 + 0.5;
                sum[r].2 += 1;
            }
        }
    }
    let avg = |r: usize| (sum[r].0 / f64::from(sum[r].2), sum[r].1 / f64::from(sum[r].2));
    let heart = if sum[rings].2 != 0 { Some(avg(rings)) } else { None };
    let mut out = Vec::new();
    if let Some((hx, hy)) = heart {
        out.push(RingAnchor { ring: WILD_RINGS, x: hx, y: hy });
    }
    for r in (1..rings).rev() {
        let mut at = None;
        if let Some((hx, hy)) = heart {
            let cx = m::floor(hx);
            let (mut a, mut bb) = (-1i64, -1i64);
            let mut y = m::floor(hy) as i64;
            while y >= b.y0 {
                if ring_of_cell(mk, cx, y as f64) as usize == r {
                    if bb < 0 {
                        bb = y;
                    }
                    a = y;
                } else if bb >= 0 {
                    break;
                }
                y -= 1;
            }
            if bb >= 0 {
                at = Some((cx + 0.5, (a + bb + 1) as f64 / 2.0));
            }
        }
        if at.is_none() && sum[r].2 != 0 {
            at = Some(avg(r));
        }
        if let Some((x, y)) = at {
            out.push(RingAnchor { ring: r as u32, x, y });
        }
    }
    out.into_iter()
        .map(|p| {
            let (x, y) = mask_world(mk, p.x, p.y);
            RingAnchor { ring: p.ring, x, y }
        })
        .collect()
}
