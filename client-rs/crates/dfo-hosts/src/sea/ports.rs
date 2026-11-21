//! Arena's ports past the Bay (src/scenes/tamrielPortsHost.js): within a pixel of the player, the nearest coastal city of
//! Arena on its shore, for the harbour book's town (the ships at its quays, its gulls and its port music).

/// The nearest port within a pixel either way (`arenaPortNear`): `port_at(x, y)` answers the port standing on a pixel
/// past the Bay (none on the Bay's own). Nearest by steps, the first found on a tie (rows north to south, then west to
/// east).
pub fn arena_port_near<T>(x: i32, y: i32, port_at: impl Fn(i32, i32) -> Option<T>) -> Option<T> {
    let mut best = None;
    let mut bd = i32::MAX;
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            let d = dx.abs() + dy.abs();
            if d < bd {
                if let Some(q) = port_at(x + dx, y + dy) {
                    bd = d;
                    best = Some(q);
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_port_wins() {
        let at = |x: i32, y: i32| ((x, y) == (11, 10) || (x, y) == (9, 9)).then_some((x, y));
        assert_eq!(arena_port_near(10, 10, at), Some((11, 10)));
        assert_eq!(arena_port_near(10, 8, at), Some((9, 9)));
        assert_eq!(arena_port_near(50, 50, at), None);
    }
}
