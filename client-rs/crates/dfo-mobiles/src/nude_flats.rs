//! The clothed stand-ins (src/characters/nudeFlats.js): with Show Nudity off (ChildGuard/PlayerNudity, shipped
//! off) a billboard born as one of these FLATS.CFG figures draws its stand-in instead, and a decorator's catalogue
//! does not offer the figure.

/// (archive, record) of the figure, then of its stand-in.
pub const NUDE_FLAT_STAND_INS: [((i32, i32), (i32, i32)); 16] = [
    ((175, 0), (182, 56)),
    ((176, 2), (176, 6)),
    ((176, 3), (176, 6)),
    ((179, 0), (179, 2)),
    ((179, 1), (179, 4)),
    ((179, 3), (179, 2)),
    ((182, 32), (182, 11)),
    ((182, 34), (182, 47)),
    ((182, 41), (182, 27)),
    ((182, 48), (182, 26)),
    ((184, 6), (182, 11)),
    ((184, 11), (184, 29)),
    ((184, 12), (184, 23)),
    ((184, 13), (184, 5)),
    ((184, 14), (184, 26)),
    ((184, 31), (182, 57)),
];

fn stand_in(archive: i32, record: i32) -> Option<(i32, i32)> {
    NUDE_FLAT_STAND_INS.iter().find(|(f, _)| *f == (archive, record)).map(|&(_, s)| s)
}

/// Whether a flat is one of the table's figures.
pub fn is_nude_flat(archive: i32, record: i32) -> bool {
    stand_in(archive, record).is_some()
}

/// The flat a billboard draws for the flat it was born as.
pub fn drawn_flat(archive: i32, record: i32, show_nudity: bool) -> (i32, i32) {
    match stand_in(archive, record) {
        Some(s) if !show_nudity => s,
        _ => (archive, record),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stand_ins() {
        assert_eq!(drawn_flat(184, 31, false), (182, 57));
        assert_eq!(drawn_flat(184, 31, true), (184, 31));
        assert_eq!(drawn_flat(182, 11, false), (182, 11));
        assert!(is_nude_flat(176, 3) && !is_nude_flat(176, 6));
    }
}
