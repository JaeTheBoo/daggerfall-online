//! The flags flown (src/scenes/shipFlagHost.js): which boats fly a flag of cloth this frame and where, for the flag pass
//! (src/render/shipFlagPass.js), and the boats whose pennant it replaces. Mine fly the colours of the Fleet's ledger (my
//! guild's arms when the flag says so), a peer's boat what its owner's word says, a sea ship her own.

use dfo_scene::naval::flag::{flag_key, flag_size_of, Flag, RawFlag};

/// The flag pass's cap (src/render/shipFlagPass.js FLAGS_MAX): one past it flies her pennant.
pub const FLAGS_MAX: usize = 24;

/// A boat's wave phase from her number (radians): `(uid >>> 0) * 2654435761 >>> 0` over 2^32 - 1, a turn.
pub fn flag_phase_of(uid: f64) -> f64 {
    let u = (uid as i64 as u32).wrapping_mul(2654435761);
    (u as f64 / 4294967295.0) * std::f64::consts::PI * 2.0
}

/// The way a flag flies off its staff (src/render/shipFlagPass.js `flyOf`): the flag node's forward, flat and unit.
pub fn fly_of(forward: [f64; 3]) -> [f64; 3] {
    let (x, z) =
        (if forward[0].is_finite() { forward[0] } else { 0.0 }, if forward[2].is_finite() { forward[2] } else { 0.0 });
    let l = x.hypot(z);
    if l > 1e-4 {
        [x / l, 0.0, z / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// A boat offered to the frame: her hull, her flag node's place and forward, whether she stands, her fade, and the
/// phase key (her number, or the sea's own).
#[derive(Clone, Debug)]
pub struct FlagBoat {
    pub hull: usize,
    pub top: Option<[f64; 3]>,
    pub forward: [f64; 3],
    pub active: bool,
    pub fade: f64,
    pub phase: f64,
    pub flag: Option<Flag>,
}

/// One flag to draw (the pass's `draws`).
#[derive(Clone, Debug, PartialEq)]
pub struct FlagDraw {
    pub key: String,
    pub flag: Flag,
    pub top: [f64; 3],
    pub fly: [f64; 3],
    pub size: [f64; 2],
    pub phase: f64,
    pub fade: f64,
}

/// This frame's flags (`frame`): mine first, then the peers', then the sea's, to the pass's cap. Answers the draws and,
/// for each boat in the order given, whether she flies cloth (her pennant's cubes are not drawn). `shown` false (a boat on
/// a dungeon's water): none.
pub fn flags_frame(boats: &[FlagBoat], shown: bool) -> (Vec<FlagDraw>, Vec<bool>) {
    let mut list = Vec::new();
    let mut flies = vec![false; boats.len()];
    if !shown {
        return (list, flies);
    }
    for (i, b) in boats.iter().enumerate() {
        if list.len() >= FLAGS_MAX {
            break;
        }
        let Some(flag) = b.flag.clone() else { continue };
        let Some(size) = flag_size_of(b.hull) else { continue };
        let Some(top) = b.top.filter(|t| t.iter().all(|v| v.is_finite())) else { continue };
        if !b.active || b.fade <= 0.0 {
            continue;
        }
        flies[i] = true;
        list.push(FlagDraw {
            key: flag_key(&RawFlag::from(&flag)),
            flag,
            top,
            fly: fly_of(b.forward),
            size,
            phase: flag_phase_of(b.phase),
            fade: b.fade,
        });
    }
    (list, flies)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::naval::flag::flag_default;

    #[test]
    fn phases_match_the_js() {
        // flagPhaseOf(7) and flagPhaseOf(123456), from Node
        assert!((flag_phase_of(7.0) - 2.0498132269001825).abs() < 1e-15);
        assert!((flag_phase_of(123456.0) - 0.0243213290637844).abs() < 1e-15);
        assert_eq!(fly_of([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        assert_eq!(fly_of([3.0, 9.0, 4.0]), [0.6, 0.0, 0.8]);
    }

    #[test]
    fn rowboats_and_faded_hulls_fly_none() {
        let b = |hull, fade| FlagBoat {
            hull,
            top: Some([0.0, 10.0, 0.0]),
            forward: [1.0, 0.0, 0.0],
            active: true,
            fade,
            phase: 1.0,
            flag: Some(flag_default()),
        };
        let (draws, flies) = flags_frame(&[b(0, 1.0), b(2, 1.0), b(3, 0.0)], true);
        assert_eq!(flies, vec![false, true, false]);
        assert_eq!(draws.len(), 1);
        assert_eq!(draws[0].size, [2.4, 1.6]);
        assert!(flags_frame(&[b(2, 1.0)], false).0.is_empty());
        let many: Vec<FlagBoat> = (0..30).map(|_| b(2, 1.0)).collect();
        assert_eq!(flags_frame(&many, true).0.len(), FLAGS_MAX);
    }
}
