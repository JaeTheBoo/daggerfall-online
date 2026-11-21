//! The one aim rule the press hosts share (lock_meet.rs, home_decor.rs, hosts/living `take_press`): of the things a
//! hit test meets along the view, the nearest within reach (actionSystem.js activate: the nearest hit takes the press).

/// The nearest of `items` that `hit` meets along `dir` from `eye` (the distance, None for a miss) within `reach`.
/// `hit` reads the view's direction made unit.
pub fn nearest<T>(
    eye: [f64; 3],
    dir: [f64; 3],
    items: impl IntoIterator<Item = T>,
    reach: f64,
    hit: impl Fn(&T, [f64; 3], [f64; 3]) -> Option<f64>,
) -> Option<(usize, f64)> {
    let n = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-9);
    let d = dir.map(|v| v / n);
    let hits = items.into_iter().enumerate().filter_map(|(i, x)| Some((i, hit(&x, eye, d)?)));
    hits.filter(|&(_, t)| (0.0..=reach).contains(&t)).fold(None, |b: Option<(usize, f64)>, h| match b {
        Some(b) if b.1 <= h.1 => Some(b),
        _ => Some(h),
    })
}

/// The floor-spread hit of a point stood on the ground (a door's hinge base, a piece's base): its distance along
/// the unit line, when its floor offset from the line is within `slack`. The height is let go.
pub fn floor_point(p: [f64; 3], eye: [f64; 3], d: [f64; 3], slack: f64) -> Option<f64> {
    let v = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
    let along = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
    let off = [v[0] - along * d[0], v[2] - along * d[2]];
    ((off[0] * off[0] + off[1] * off[1]).sqrt() <= slack).then_some(along)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_within_reach_takes_the_aim() {
        let pts = [[0.0, 0.0, 2.0], [0.0, 0.0, 1.0], [0.0, 0.0, 5.0], [3.0, 0.0, 1.0]];
        let f = |p: &[f64; 3], e, d| floor_point(*p, e, d, 0.5);
        assert_eq!(nearest([0.0; 3], [0.0, 0.0, 2.0], pts, 2.3, f), Some((1, 1.0)));
        assert_eq!(nearest([0.0; 3], [0.0, 0.0, -1.0], pts, 2.3, f), None, "behind the eye");
        assert_eq!(nearest([0.0, 0.0, -4.0], [0.0, 0.0, 1.0], pts, 2.3, f), None, "out of reach");
    }
}
