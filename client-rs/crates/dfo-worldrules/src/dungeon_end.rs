//! world/dungeon/dungeonEnd.js: a dungeon's far end, the mark farthest from the way in across the floor plan, and
//! the farthest a walk from the way in reaches. Marks are `(x, z)`; answers are indices into the list handed in.

use dfo_motor::jsmath::hypot2;

/// How long a revenant's lair waits on the dungeon's navmesh to know where a walk reaches (wall ms).
pub const LAIR_WALK_WAIT_MS: f64 = 20000.0;

fn finite_marks(marks: &[(f64, f64)]) -> Vec<usize> {
    (0..marks.len()).filter(|&i| marks[i].0.is_finite() && marks[i].1.is_finite()).collect()
}

/// The farthest of `marks` from `from` (the first kept on a tie); the first mark with no `from`; `None` with no
/// finite mark.
pub fn dungeon_end_of(from: Option<(f64, f64)>, marks: &[(f64, f64)]) -> Option<usize> {
    let list = finite_marks(marks);
    let first = *list.first()?;
    let Some((fx, fz)) = from else { return Some(first) };
    let d = |i: usize| hypot2(marks[i].0 - fx, marks[i].1 - fz);
    Some(list.into_iter().fold(first, |a, m| if d(m) > d(a) { m } else { a }))
}

/// The farthest of `marks` from `from` that `reaches` answers true for, the farthest asked first and a tie (or an
/// unmeasurable distance) kept in list order; `None` when none does. No test: `dungeon_end_of`.
pub fn reachable_end_of(
    from: Option<(f64, f64)>,
    marks: &[(f64, f64)],
    reaches: Option<&mut dyn FnMut(usize) -> bool>,
) -> Option<usize> {
    let Some(reaches) = reaches else { return dungeon_end_of(from, marks) };
    let mut list: Vec<(usize, f64)> = finite_marks(marks)
        .into_iter()
        .map(|i| (i, from.map_or(0.0, |(fx, fz)| hypot2(marks[i].0 - fx, marks[i].1 - fz))))
        .collect();
    // The JS comparator `b.d - a.d || a.i - b.i`: a NaN or zero difference falls to the list's order.
    list.sort_by(|a, b| {
        let c = b.1 - a.1;
        if c != 0.0 && !c.is_nan() {
            c.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        } else {
            a.0.cmp(&b.0)
        }
    });
    list.into_iter().map(|(i, _)| i).find(|&i| reaches(i))
}
