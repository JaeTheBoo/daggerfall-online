//! A ship's living crew, drawn (src/scenes/naval/navalCrew.js): each hand carried out of her deck's frame by her mesh node,
//! turned to his walk, his sprite sized and flipped by dfo-mobiles' unit, his line over his head. The crew's walk on her
//! deck (who stands where, the muster, the songs) is dfo-sea's `crew` (src/systems/naval/crewLife.js); how many stand is the server's.

/// A ship's crew stands within this of the eye (metres), and is kept to CREW_KEEP (a band, so it never flickers).
pub const CREW_RANGE: f64 = 110.0;
pub const CREW_KEEP: f64 = 130.0;
/// A hand's line stands this far over his sprite's top (metres).
pub const HEAD_LIFT: f64 = 0.25;
/// src/systems/naval/navalDeck.js DECK_STEP: a people flat below her main deck by more than this is a rower, never a hand.
pub const DECK_STEP: f64 = 0.4;

/// Whether a crew at `d` metres from the eye stands, given whether it stands now (the band).
pub fn crew_in_range(d: f64, standing: bool) -> bool {
    d <= if standing { CREW_KEEP } else { CREW_RANGE }
}

/// A world point into her deck's frame (src/systems/naval/navalDeck.js `intoDeck`): through the inverse of her mesh node's matrix `m`
/// (column-major, affine).
pub fn into_deck(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    let (a00, a10, a20, a01, a11, a21, a02, a12, a22) = (m[0], m[1], m[2], m[4], m[5], m[6], m[8], m[9], m[10]);
    let (c00, c01, c02) = (a11 * a22 - a12 * a21, a12 * a20 - a10 * a22, a10 * a21 - a11 * a20);
    let det = a00 * c00 + a01 * c01 + a02 * c02;
    let k = if det != 0.0 { 1.0 / det } else { 0.0 };
    let (x, y, z) = (p[0] - m[12], p[1] - m[13], p[2] - m[14]);
    [
        (c00 * x + (a02 * a21 - a01 * a22) * y + (a01 * a12 - a02 * a11) * z) * k,
        (c01 * x + (a00 * a22 - a02 * a20) * y + (a02 * a10 - a00 * a12) * z) * k,
        (c02 * x + (a01 * a20 - a00 * a21) * y + (a00 * a11 - a01 * a10) * z) * k,
    ]
}

/// A deck point out to the world (src/systems/naval/navalDeck.js `outOfDeck`).
pub fn out_of_deck(m: &[f64; 16], q: [f64; 3]) -> [f64; 3] {
    [
        m[0] * q[0] + m[4] * q[1] + m[8] * q[2] + m[12],
        m[1] * q[0] + m[5] * q[1] + m[9] * q[2] + m[13],
        m[2] * q[0] + m[6] * q[1] + m[10] * q[2] + m[14],
    ]
}

/// Where a people flat's feet stand in her deck's frame (`peopleFlatsOf`): its node's world matrix `w`, its height `h`.
pub fn flat_feet(deck: &[f64; 16], w: &[f64; 16], h: f64) -> [f64; 3] {
    into_deck(deck, [w[12], w[13] - h / 2.0, w[14]])
}

/// The flats a crew stands in (and hides): those on or over her main deck, never the rowers below it.
pub fn crew_flat(feet_y: f64, main_level: f64) -> bool {
    feet_y >= main_level - DECK_STEP
}

/// One hand this frame, as his sprite is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandPose {
    /// His feet in the world.
    pub origin: [f64; 3],
    /// His facing in the world (radians, atan2 of x over z): the sprite's view angle and his body's turn.
    pub yaw: f64,
}

/// A hand carried out of her deck by her mesh node now (`frame`): `pos` and `yaw` his place and facing on her deck.
pub fn hand_pose(m: &[f64; 16], pos: [f64; 3], yaw: f64) -> HandPose {
    let (fx, fz) = (yaw.sin(), yaw.cos());
    let dx = m[0] * fx + m[8] * fz;
    let dz = m[2] * fx + m[10] * fz;
    HandPose { origin: out_of_deck(m, pos), yaw: dx.atan2(dz) }
}

/// The quad a hand's sprite is drawn as: `w` and `h` its billboard size (dfo-mobiles), mirrored when the unit flips it.
pub fn hand_quad(w: f64, h: f64, flip: bool) -> (f64, f64) {
    (if flip { -w } else { w }, h)
}

/// Where his line stands over his head.
pub fn head_of(origin: [f64; 3], h: f64) -> [f64; 3] {
    [origin[0], origin[1] + h + HEAD_LIFT, origin[2]]
}

/// A hand's Morrowind-body seed (`drawBodies`): his ship's seed and his place in her roster, counted from 1.
pub fn body_seed(ship_seed: i32, place: u32) -> u32 {
    (ship_seed.wrapping_add(place as i32)).wrapping_mul(0x9e3779b1u32 as i32) as u32
}

/// The texture record key a hand's sprite frame is uploaded under (`recordKey`).
pub fn record_key(record: u32, frame: u32) -> String {
    format!("{record}#{frame}")
}

#[cfg(test)]
mod tests {
    use super::*;

    // A ship turned a quarter about Y and stood at (10, 2, -5).
    const M: [f64; 16] = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 2.0, -5.0, 1.0];

    #[test]
    fn hands_ride_her_deck() {
        let p = hand_pose(&M, [1.0, 0.5, 2.0], 0.0);
        assert_eq!(p.origin, [12.0, 2.5, -6.0]);
        // facing her bow (+z of her deck) is +x of the world
        assert!((p.yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(into_deck(&M, p.origin), [1.0, 0.5, 2.0]);
        assert_eq!(head_of([0.0, 1.0, 0.0], 1.8), [0.0, 3.05, 0.0]);
        assert_eq!(hand_quad(1.0, 2.0, true), (-1.0, 2.0));
    }

    #[test]
    fn the_band_and_the_rowers() {
        assert!(crew_in_range(120.0, true));
        assert!(!crew_in_range(120.0, false));
        assert!(crew_flat(1.7, 2.0));
        assert!(!crew_flat(1.5, 2.0));
    }

    #[test]
    fn body_seeds_match_the_js() {
        // Math.imul(7 + 1, 0x9e3779b1) >>> 0 and Math.imul(-3 + 2, 0x9e3779b1) >>> 0, from Node
        assert_eq!(body_seed(7, 1), 4055616904);
        assert_eq!(body_seed(-3, 2), 1640531535);
    }
}
