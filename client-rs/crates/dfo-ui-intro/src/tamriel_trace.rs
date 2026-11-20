//! The trace of Daggerfall's own map of Tamriel, ported from `src/ui/tamrielTrace.js`: TAMRIEL2.IMG (the race
//! picker: a pixel's palette index is the race, the race names the province) and TMAP00I0.IMG on MAP.PAL (the
//! painting, its coast one blue line). A province's land is its mask's pieces off the picture's edge; the Imperial
//! Province is the one region the masks and the coastline enclose; border lines are land, dabs are not lakes, and the
//! Niben is opened to the sea. The trace is made from the player's files and never ships.
//!
//! Not ported: `preloadTamrielTrace`'s IndexedDB cache and the relief it hangs on the trace (the world's).

/// A land piece smaller than this is a painted word over the sea.
pub const SPECK_PX: usize = 12;
/// A hole in the land smaller than this is a dab of blue, not a lake.
pub const HOLE_PX: usize = 6;
/// `IMPERIAL_ID` (src/world/tamriel/tamrielLand.js): the remainder's province.
pub const IMPERIAL_ID: u8 = 9;
/// `RACE_TEMPLATES`' ids: the eight homelands.
pub const RACE_IDS: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// `NIBEN_COURSE`: the runs, corner to corner, of picture pixels.
pub const NIBEN_COURSE: [&[(i32, i32)]; 4] = [
    &[(171, 101), (171, 103)],
    &[(172, 105), (176, 105)],
    &[(177, 102), (177, 107), (178, 107), (178, 108)],
    &[(189, 133), (188, 133), (188, 137), (187, 137), (187, 146), (188, 146), (188, 148), (189, 148), (189, 149)],
];
/// `NIBEN_JOINS`: the waters the course joins; a picture without every one is left as traced.
pub const NIBEN_JOINS: [(usize, usize); 5] = [(171, 104), (177, 101), (178, 109), (189, 132), (189, 150)];

fn n4(i: usize, w: usize, h: usize) -> [Option<usize>; 4] {
    let (x, y) = (i % w, i / w);
    [(x > 0).then(|| i - 1), (x < w - 1).then(|| i + 1), (y > 0).then(|| i - w), (y < h - 1).then(|| i + w)]
}

/// One 4-connected piece: its cells (in the JS's visiting order) and whether it touches the picture's edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub cells: Vec<usize>,
    pub edge: bool,
}

/// `pieces(mask, w, h)`.
pub fn pieces(mask: &[u8], w: usize, h: usize) -> Vec<Piece> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for s in 0..w * h {
        if mask[s] == 0 || seen[s] {
            continue;
        }
        let mut stack = vec![s];
        let mut cells = Vec::new();
        let mut edge = false;
        seen[s] = true;
        while let Some(i) = stack.pop() {
            cells.push(i);
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                edge = true;
            }
            for k in n4(i, w, h).into_iter().flatten() {
                if mask[k] != 0 && !seen[k] {
                    seen[k] = true;
                    stack.push(k);
                }
            }
        }
        out.push(Piece { cells, edge });
    }
    out
}

/// `enclosedRemainder(claimed, coast, w, h)`: the largest unclaimed region the edge's flood never reached that touches
/// a claimed pixel, or None.
pub fn enclosed_remainder(claimed: &[u8], coast: &[u8], w: usize, h: usize) -> Option<Vec<u8>> {
    let n = w * h;
    let seed: Vec<bool> = (0..n).map(|i| claimed[i] != 0 || coast[i] != 0).collect();
    let mut barrier = seed.clone();
    for (i, _) in seed.iter().enumerate().filter(|(_, s)| **s) {
        {
            for k in n4(i, w, h).into_iter().flatten() {
                barrier[k] = true;
            }
        }
    }
    let mut outside = vec![false; n];
    let mut stack = Vec::new();
    for i in 0..n {
        let (x, y) = (i % w, i / w);
        if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && !barrier[i] {
            outside[i] = true;
            stack.push(i);
        }
    }
    while let Some(i) = stack.pop() {
        for k in n4(i, w, h).into_iter().flatten() {
            if !outside[k] && !barrier[k] {
                outside[k] = true;
                stack.push(k);
            }
        }
    }
    let cand: Vec<u8> = (0..n).map(|i| u8::from(claimed[i] == 0 && !outside[i] && coast[i] == 0)).collect();
    let mut best: Option<Piece> = None;
    for p in pieces(&cand, w, h) {
        if best.as_ref().is_some_and(|b| p.cells.len() <= b.cells.len()) {
            continue;
        }
        if !p.cells.iter().any(|&i| n4(i, w, h).into_iter().flatten().any(|k| claimed[k] != 0)) {
            continue;
        }
        best = Some(p);
    }
    let best = best?;
    let mut mask = vec![0u8; n];
    for i in best.cells {
        mask[i] = 1;
    }
    Some(mask)
}

/// The province most of a pixel's eight land neighbours hold (the lower id on a tie), or 0.
fn neighbour_province(i: usize, w: usize, land: &[u8], province: &[u8]) -> u8 {
    let mut count = [0u32; 256];
    let mut order: Vec<u8> = Vec::new();
    let i = i as isize;
    let w = w as isize;
    for k in [i - 1, i + 1, i - w, i + w, i - w - 1, i - w + 1, i + w - 1, i + w + 1] {
        let Some(k) = usize::try_from(k).ok().filter(|k| *k < land.len()) else { continue };
        if land[k] != 0 {
            if count[province[k] as usize] == 0 {
                order.push(province[k]);
            }
            count[province[k] as usize] += 1;
        }
    }
    let (mut best, mut bn) = (0u8, 0u32);
    for p in order {
        let n = count[p as usize];
        if n > bn || (n == bn && p < best) {
            best = p;
            bn = n;
        }
    }
    best
}

/// `closeBorderLines`: a non-land pixel between two different provinces' land (west-east or north-south) is land.
pub fn close_border_lines(land: &mut [u8], province: &mut [u8], w: usize, h: usize) -> usize {
    let mut filled = 0;
    for _ in 0..4 {
        let mut add = Vec::new();
        for y in 1..h.saturating_sub(1) {
            for x in 1..w - 1 {
                let i = y * w + x;
                if land[i] != 0 {
                    continue;
                }
                let we = land[i - 1] != 0 && land[i + 1] != 0 && province[i - 1] != province[i + 1];
                let ns = land[i - w] != 0 && land[i + w] != 0 && province[i - w] != province[i + w];
                if we || ns {
                    add.push((i, neighbour_province(i, w, land, province)));
                }
            }
        }
        if add.is_empty() {
            break;
        }
        for &(i, p) in &add {
            land[i] = 1;
            province[i] = p;
        }
        filled += add.len();
    }
    filled
}

/// `fillSpecks`: a hole in the land under `max_px` pixels is land of the province most of its rim holds.
pub fn fill_specks(land: &mut [u8], province: &mut [u8], w: usize, h: usize, max_px: usize) -> usize {
    let water: Vec<u8> = land.iter().map(|&l| u8::from(l == 0)).collect();
    let mut filled = 0;
    for p in pieces(&water, w, h) {
        if p.edge || p.cells.len() >= max_px {
            continue;
        }
        let mut count = [0u32; 256];
        let mut order = Vec::new();
        for &i in &p.cells {
            let q = neighbour_province(i, w, land, province);
            if q != 0 {
                if count[q as usize] == 0 {
                    order.push(q);
                }
                count[q as usize] += 1;
            }
        }
        let (mut best, mut bn) = (0u8, 0u32);
        for q in order {
            let n = count[q as usize];
            if n > bn || (n == bn && q < best) {
                best = q;
                bn = n;
            }
        }
        if best == 0 {
            continue;
        }
        for &i in &p.cells {
            land[i] = 1;
            province[i] = best;
        }
        filled += p.cells.len();
    }
    filled
}

/// `nibenCells`: the course's pixels, each once, in first-visit order.
pub fn niben_cells() -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::new();
    for run in NIBEN_COURSE {
        for k in 0..run.len() {
            let (ax, ay) = run[k.saturating_sub(1)];
            let (bx, by) = run[k];
            let (mut x, mut y) = (ax, ay);
            loop {
                if !out.contains(&(x, y)) {
                    out.push((x, y));
                }
                if x == bx && y == by {
                    break;
                }
                x += (bx - ax).signum();
                y += (by - ay).signum();
            }
        }
    }
    out
}

/// `openNiben`: on Daggerfall's own 320x200 picture whose every join is water, the course is sea.
pub fn open_niben(land: &mut [u8], province: &mut [u8], w: usize, h: usize) -> usize {
    if w != 320 || h != 200 || NIBEN_JOINS.iter().any(|&(x, y)| land[y * w + x] != 0) {
        return 0;
    }
    let mut opened = 0;
    for (x, y) in niben_cells() {
        let i = y as usize * w + x as usize;
        if land[i] != 0 {
            land[i] = 0;
            province[i] = 0;
            opened += 1;
        }
    }
    opened
}

/// `seaIndices(palette)` (src/ui/provinceMap.js): an index is blue where b beats r and g by more than 8.
pub fn sea_indices(palette: &dyn Fn(u8) -> [u8; 3]) -> [bool; 256] {
    let mut sea = [false; 256];
    for (i, s) in sea.iter_mut().enumerate() {
        let [r, g, b] = palette(i as u8);
        *s = b as i32 > r as i32 + 8 && b as i32 > g as i32 + 8;
    }
    sea
}

/// The trace: per pixel, land (0/1) and province (1..8 the race ids, [`IMPERIAL_ID`], 0 at sea).
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub w: usize,
    pub h: usize,
    pub land: Vec<u8>,
    pub province: Vec<u8>,
}

/// `traceTamrielPicture(picker, picture, palette, { niben })`: None when the two pictures do not share a grid.
pub fn trace_tamriel_picture(
    picker: &[u8],
    picture: &[u8],
    w: usize,
    h: usize,
    blue: &[bool; 256],
    niben: bool,
) -> Option<Trace> {
    if picker.is_empty() || picture.is_empty() || picker.len() != picture.len() || picker.len() != w * h {
        return None;
    }
    let mut land = vec![0u8; w * h];
    let mut province = vec![0u8; w * h];
    for id in RACE_IDS {
        let mask: Vec<u8> = picker.iter().map(|&d| u8::from(d == id)).collect();
        if !mask.contains(&1) {
            continue;
        }
        let ps = pieces(&mask, w, h);
        let inland: Vec<&Piece> = ps.iter().filter(|p| !p.edge).collect();
        let pool: Vec<&Piece> = if inland.is_empty() { ps.iter().collect() } else { inland };
        for p in pool.into_iter().filter(|p| p.cells.len() >= SPECK_PX) {
            for &i in &p.cells {
                land[i] = 1;
                province[i] = id;
            }
        }
    }
    let coast: Vec<u8> = picture.iter().map(|&d| u8::from(blue[d as usize])).collect();
    if let Some(rem) = enclosed_remainder(picker, &coast, w, h) {
        for i in 0..rem.len() {
            if rem[i] != 0 && land[i] == 0 {
                land[i] = 1;
                province[i] = IMPERIAL_ID;
            }
        }
    }
    close_border_lines(&mut land, &mut province, w, h);
    fill_specks(&mut land, &mut province, w, h, HOLE_PX);
    if niben {
        open_niben(&mut land, &mut province, w, h);
    }
    Some(Trace { w, h, land, province })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn niben_course_walks_corners() {
        let c = niben_cells();
        assert_eq!(&c[..3], &[(171, 101), (171, 102), (171, 103)]);
        assert!(c.contains(&(187, 140)));
        let mut u = c.clone();
        u.dedup();
        assert_eq!(u.len(), c.len());
    }

    #[test]
    fn a_ring_encloses_the_remainder() {
        // a 7x7 picture: a ring of race 1 round an empty middle
        let (w, h) = (7, 7);
        let mut claimed = vec![0u8; 49];
        for (i, c) in claimed.iter_mut().enumerate() {
            let (x, y) = (i % 7, i / 7);
            if (1..=5).contains(&x) && (1..=5).contains(&y) && !((2..=4).contains(&x) && (2..=4).contains(&y)) {
                *c = 1;
            }
        }
        // the 3x3 middle beats each 5-cell strip of the grown barrier along the edge
        let rem = enclosed_remainder(&claimed, &[0; 49], w, h).unwrap();
        assert_eq!(rem.iter().filter(|&&v| v == 1).count(), 9);
        assert_eq!(rem[3 * 7 + 3], 1);
    }
}
