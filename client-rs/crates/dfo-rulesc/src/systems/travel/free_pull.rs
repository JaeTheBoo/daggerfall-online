//! src/systems/travel/freePull.js: an all-open route pulled taut - each kept pixel on to the farthest later one a straight
//! eight-connected line reaches over no water and no blocked step.
//!
//! Full paths of the JS this module ports: `src/systems/travel/freePull.js`.

/// A map pixel.
pub type Px = (i64, i64);

/// The 8-connected pixels a -> b (Bresenham), both ends.
pub fn line(a: Px, b: Px) -> Vec<Px> {
    let mut out = vec![a];
    let (mut x, mut y) = a;
    let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let mut err = dx - dy;
    while x != b.0 || y != b.1 {
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
        out.push((x, y));
    }
    out
}

/// The ground `freePull` reads.
pub trait PullGround {
    fn is_water(&self, x: i64, y: i64) -> bool;
    fn open_blocked(&self, ax: i64, ay: i64, bx: i64, by: i64, from_peak: bool) -> bool;
    fn peak_at(&self, x: i64, y: i64) -> bool;
}

/// `freePull(plan, ground)`: an all-open route of three pixels or more pulled taut; `None` keeps the plan as it was
/// (any other route, or nothing shorter).
pub fn free_pull(pixels: &[Px], kinds: &[&str], ground: &dyn PullGround) -> Option<Vec<Px>> {
    if pixels.len() < 3 || kinds.iter().any(|k| *k != "open") {
        return None;
    }
    let clear = |a: Px, b: Px| {
        let pts = line(a, b);
        for i in 1..pts.len() {
            if ground.is_water(pts[i].0, pts[i].1) {
                return false;
            }
            let peak = i == 1 && ground.peak_at(a.0, a.1);
            if ground.open_blocked(pts[i - 1].0, pts[i - 1].1, pts[i].0, pts[i].1, peak) {
                return false;
            }
        }
        true
    };
    let mut keep = vec![pixels[0]];
    let mut i = 0;
    while i < pixels.len() - 1 {
        let mut j = pixels.len() - 1;
        while j > i + 1 && !clear(pixels[i], pixels[j]) {
            j -= 1;
        }
        keep.push(pixels[j]);
        i = j;
    }
    (keep.len() < pixels.len()).then_some(keep)
}
