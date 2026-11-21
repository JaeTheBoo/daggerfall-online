//! Link the pieces of a region's road network that stand near each other (`src/world/road/roadGaps.js`): every pixel
//! of the region's core looks out to LINK_GAP pixels, nearest first, for a piece it is not joined to, and lays the
//! straight compass way between them when nothing blocks it and no other path lies on it.

use crate::arena_roads::DIR_DELTA;

/// How far apart (pixels, the longest axis) two pieces may stand and be linked.
pub const LINK_GAP: i32 = 3;

fn bit_of(dx: i32, dy: i32) -> u8 {
    DIR_DELTA.iter().find(|d| d.1 == dx && d.2 == dy).map_or(0, |d| d.0)
}
fn back(bit: u8) -> u8 {
    DIR_DELTA.iter().find(|d| d.0 == bit).map_or(0, |d| bit_of(-d.1, -d.2))
}

/// The offsets within LINK_GAP, nearest first, then reading order.
fn offsets() -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for dy in -LINK_GAP..=LINK_GAP {
        for dx in -LINK_GAP..=LINK_GAP {
            if dx != 0 || dy != 0 {
                out.push((dx, dy, dx.abs().max(dy.abs())));
            }
        }
    }
    out.sort_by_key(|&(dx, dy, r)| (r, dy, dx));
    out.into_iter().map(|(dx, dy, _)| (dx, dy)).collect()
}

/// The compass steps from (ax, ay) to (bx, by): diagonal first, then straight, every pixel, both ends.
fn straight_way(ax: i32, ay: i32, bx: i32, by: i32) -> Vec<(i32, i32)> {
    let mut out = vec![(ax, ay)];
    let (mut x, mut y) = (ax, ay);
    while x != bx || y != by {
        x += (bx - x).signum();
        y += (by - y).signum();
        out.push((x, y));
    }
    out
}

fn find(root: &mut [i32], mut i: usize) -> usize {
    while root[i] as usize != i {
        root[i] = root[root[i] as usize];
        i = root[i] as usize;
    }
    i
}
fn join(root: &mut [i32], a: usize, b: usize) {
    let (ra, rb) = (find(root, a), find(root, b));
    if ra != rb {
        root[ra] = rb as i32;
    }
}

/// linkGaps: link the region's pieces in place (`roads`, `tracks`: its W x H grid). `blocked` a pixel no link crosses;
/// `owns` a pixel of the region's core. Answers the links laid.
pub fn link_gaps(
    roads: &mut [u8],
    tracks: &mut [u8],
    w: i32,
    h: i32,
    blocked: impl Fn(i32, i32) -> bool,
    owns: impl Fn(i32, i32) -> bool,
) -> u32 {
    let n = (w * h) as usize;
    let mut root = vec![-1i32; n];
    let path = |r: &[u8], t: &[u8], i: usize| r[i] | t[i];
    for (i, r) in root.iter_mut().enumerate() {
        if path(roads, tracks, i) != 0 {
            *r = i as i32;
        }
    }
    for v in 0..h {
        for u in 0..w {
            let i = (v * w + u) as usize;
            let b = path(roads, tracks, i);
            if b == 0 {
                continue;
            }
            for (bit, dx, dy) in DIR_DELTA {
                let (x, y) = (u + dx, v + dy);
                if b & bit == 0 || x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let j = (y * w + x) as usize;
                if path(roads, tracks, j) & back(bit) != 0 {
                    join(&mut root, i, j);
                }
            }
        }
    }
    let offs = offsets();
    let mut links = 0;
    for v in 0..h {
        for u in 0..w {
            let i = (v * w + u) as usize;
            if root[i] < 0 || !owns(u, v) {
                continue;
            }
            for &(dx, dy) in &offs {
                let (x, y) = (u + dx, v + dy);
                if x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let j = (y * w + x) as usize;
                if root[j] < 0 || find(&mut root, i) == find(&mut root, j) {
                    continue;
                }
                let way = straight_way(u, v, x, y);
                let inner = &way[1..way.len() - 1];
                if inner.iter().any(|&(a, b)| blocked(a, b) || root[(b * w + a) as usize] >= 0)
                    || way.iter().any(|&(a, b)| blocked(a, b))
                {
                    continue;
                }
                let kind: &mut [u8] = if roads[i] != 0 && roads[j] != 0 { roads } else { tracks };
                for k in 1..way.len() {
                    let ((ax, ay), (bx, by)) = (way[k - 1], way[k]);
                    let bit = bit_of(bx - ax, by - ay);
                    kind[(ay * w + ax) as usize] |= bit;
                    kind[(by * w + bx) as usize] |= back(bit);
                }
                for &(a, b) in &way {
                    let k = (b * w + a) as usize;
                    if root[k] < 0 {
                        root[k] = k as i32;
                    }
                    join(&mut root, i, k);
                }
                links += 1;
                break;
            }
        }
    }
    links
}
