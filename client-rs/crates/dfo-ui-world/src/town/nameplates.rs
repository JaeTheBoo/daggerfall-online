//! The town map's name plates, ported from `src/ui/nameplateLayout.js` (DFU's ExteriorAutomap name plates): where a
//! building's plate stands on the layout, and the three passes that move overlapping plates apart or give one up for
//! a "*".

/// blockSizeWidth/Height: one RMB block is this many layout pixels a side.
pub const BLOCK_PX: f64 = 64.0;
/// RMB_DIMENSION: an RMB block's side in Daggerfall units.
pub const RMB_DIMENSION: f64 = 4096.0;
/// Metres one layout pixel spans.
pub const WORLD_PER_PX: f64 = (RMB_DIMENSION * 0.025) / BLOCK_PX;
/// The plate a surrendered name shows.
pub const STAR_PLATE: &str = "*";

/// `nameplateAnchor`: a building's layout pixel from its block and its position in the block (scaled units: a block
/// is `RMB_DIMENSION * 0.025` across).
pub fn nameplate_anchor(block_x: i32, block_y: i32, position: [f64; 3]) -> (f64, f64) {
    let div = RMB_DIMENSION * 0.025;
    (
        block_x as f64 * BLOCK_PX + ((position[0] / div) * BLOCK_PX).trunc(),
        block_y as f64 * BLOCK_PX + ((position[2] / div) * BLOCK_PX).trunc(),
    )
}

/// A plate's box: `x, y` its top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Where each plate ended: moved by `off_y`, or `replaced` by [`STAR_PLATE`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solved {
    pub off_y: f64,
    pub replaced: bool,
}

#[derive(Clone, Copy)]
struct P {
    b: PlateBox,
    off_y: f64,
    placed: bool,
    count: i32,
    replaced: bool,
}

/// `nameplatesIntersect`: vertical overlap within the half-heights and horizontal distance inside the leftmost width.
fn intersect(a: &PlateBox, a_off: f64, b: &PlateBox, b_off: f64) -> bool {
    let dy = (a.y + a_off - (b.y + b_off)).abs();
    let y_size = a.h / 2.0 + b.h / 2.0;
    let x_size = if a.x <= b.x { a.w } else { b.w };
    dy < y_size && (a.x - b.x).abs() < x_size
}

fn dirs(a: &P, b: &P) -> (f64, f64) {
    let (ya, yb) = (a.b.y + a.off_y, b.b.y + b.off_y);
    if ya == yb {
        return (1.0, -1.0);
    }
    let s = (ya - yb).signum();
    (s, -s)
}

fn clear_of_placed(ps: &[P], i: usize, try_off: f64, skip: Option<usize>) -> bool {
    let p = ps[i];
    ps.iter()
        .enumerate()
        .all(|(j, q)| j == i || Some(j) == skip || !q.placed || !intersect(&p.b, p.off_y + try_off, &q.b, q.off_y))
}

/// `resolveNameplates`.
pub fn resolve_nameplates(input: &[PlateBox]) -> Vec<Solved> {
    let mut ps: Vec<P> = input.iter().map(|&b| P { b, off_y: 0.0, placed: false, count: 0, replaced: false }).collect();
    let n = ps.len();
    for iter in 0..3 {
        if iter == 0 {
            for i in 0..n {
                for j in i + 1..n {
                    if intersect(&ps[i].b, ps[i].off_y, &ps[j].b, ps[j].off_y) {
                        ps[i].count += 1;
                        ps[j].count += 1;
                    }
                }
            }
        }
        for p in ps.iter_mut() {
            if !p.placed && p.count == 0 {
                p.placed = true;
            }
        }
        for i in 0..n {
            if ps[i].placed || ps[i].count != 1 {
                continue;
            }
            let q =
                (0..n).find(|&j| j != i && !ps[j].placed && intersect(&ps[i].b, ps[i].off_y, &ps[j].b, ps[j].off_y));
            let Some(q) = q else {
                ps[i].count = 0;
                ps[i].placed = true;
                continue;
            };
            let dy = (ps[i].b.y + ps[i].off_y - (ps[q].b.y + ps[q].off_y)).abs();
            let y_size = ps[i].b.h / 2.0 + ps[q].b.h / 2.0;
            let (dp, dq) = dirs(&ps[i], &ps[q]);
            if ps[q].count == 1 {
                let bias = (y_size - dy) * 0.5;
                if clear_of_placed(&ps, i, dp * bias, Some(q)) && clear_of_placed(&ps, q, dq * bias, Some(i)) {
                    ps[i].off_y += dp * bias;
                    ps[q].off_y += dq * bias;
                    ps[i].placed = true;
                    ps[q].placed = true;
                } else if clear_of_placed(&ps, i, dp * bias * 2.0, Some(q)) {
                    ps[i].off_y += dp * bias * 2.0;
                    ps[i].placed = true;
                    if clear_of_placed(&ps, q, 0.0, None) {
                        ps[q].placed = true;
                    }
                } else if clear_of_placed(&ps, q, dq * bias * 2.0, Some(i)) {
                    ps[q].off_y += dq * bias * 2.0;
                    ps[q].placed = true;
                    if clear_of_placed(&ps, i, 0.0, None) {
                        ps[i].placed = true;
                    }
                }
                if ps[i].placed {
                    ps[q].count -= 1;
                }
            } else if ps[q].count > 1 {
                if clear_of_placed(&ps, i, dp * y_size, Some(q)) {
                    ps[i].off_y += dp * y_size;
                    ps[i].placed = true;
                    ps[q].count -= 1;
                } else if clear_of_placed(&ps, i, -dp * y_size, Some(q)) {
                    ps[i].off_y -= dp * y_size;
                    ps[i].placed = true;
                    ps[q].count -= 1;
                }
            }
        }
        for p in ps.iter_mut() {
            if !p.placed && p.count == 0 {
                p.placed = true;
            }
        }
        for i in 0..n {
            if ps[i].placed {
                continue;
            }
            let h = ps[i].b.h;
            if clear_of_placed(&ps, i, h, None) {
                ps[i].off_y += h;
                ps[i].placed = true;
            } else if clear_of_placed(&ps, i, -h, None) {
                ps[i].off_y -= h;
                ps[i].placed = true;
            }
        }
    }
    for p in ps.iter_mut() {
        if !p.placed && p.count == 0 {
            p.placed = true;
        }
        if !p.placed {
            p.placed = true;
            p.replaced = true;
        }
    }
    ps.iter().map(|p| Solved { off_y: p.off_y, replaced: p.replaced }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_overlapping_plates_part_evenly() {
        let b = |y| PlateBox { x: 0.0, y, w: 40.0, h: 10.0 };
        let s = resolve_nameplates(&[b(0.0), b(4.0)]);
        assert_eq!(s[0], Solved { off_y: -3.0, replaced: false });
        assert_eq!(s[1], Solved { off_y: 3.0, replaced: false });
    }

    #[test]
    fn anchors_take_the_block_and_the_position() {
        assert_eq!(nameplate_anchor(1, 2, [51.2, 0.0, 102.4]), (96.0, 192.0));
    }
}
