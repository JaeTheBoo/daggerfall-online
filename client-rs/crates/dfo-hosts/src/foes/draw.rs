//! How an outdoor foe's body is drawn (src/scenes/exteriorFoes.js batches, drawBodies, moveCorpse and the companion portal's
//! steps; src/scenes/hideouts.js's camp fire). Each answer is a quad for dfo-render's billboard pass or a flag on it. The size
//! factors (an elite's, a last stand's, a wild giant's), the glow, glint and dissolve values are other crates' answers
//! (dfo-events elite, dfo-tail revenant, dfo-arena wild, dfo-actors tactics); this module composes them.

use dfo_mobiles::{
    size::{sprite_origin_y, GLOBAL_SCALE},
    Behaviour, Pick, RecordSizes, SpriteFrame,
};

/// A wagon seat a companion is drawn on (src/scenes/crewAshore.js ai.seatDraw): the wagon's grow under the Overworld and where
/// the seat is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub grow: f64,
    pub feet: [f64; 3],
}

/// One foe's drawing inputs.
#[derive(Clone, Copy, Debug)]
pub struct FoeBody<'a> {
    pub archive: u16,
    pub pick: Pick,
    pub sizes: &'a RecordSizes,
    /// The unit's live behaviour (a flyer or swimmer keeps its centre across records).
    pub behaviour: Behaviour,
    /// The idle record's height, once the unit has read it.
    pub idle_h: Option<f64>,
    pub feet: [f64; 3],
    /// eliteSize x lastStandSize x wildGiantSize.
    pub scale: f64,
    pub seat: Option<Seat>,
}

/// The quad, and whether it is drawn grown on a wagon (then it casts no shadow and keeps its sprite).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoeBillboard {
    pub sprite: SpriteFrame,
    pub grown: bool,
}

/// The foe's billboard as the exterior pool sizes and stands it: the record's size times the foe's scale and a seat's
/// grow, mirrored by the pick; a flyer or swimmer centred on its idle record (at the size before the seat's grow), any
/// other on its feet, or on the drawn seat when grown.
pub fn foe_billboard(b: &FoeBody) -> FoeBillboard {
    let (w0, h0) = b.sizes.size(b.pick.record);
    let (w, h) = if b.scale == 1.0 { (w0, h0) } else { (w0 * b.scale, h0 * b.scale) };
    let seat = b.seat.filter(|s| s.grow > 1.0);
    let g = seat.map_or(1.0, |s| s.grow);
    let centred = matches!(b.behaviour, Behaviour::Flying | Behaviour::Aquatic);
    let base = match (centred, b.idle_h, seat) {
        (true, Some(idle), _) => [b.feet[0], sprite_origin_y(b.feet[1], idle, h, b.behaviour), b.feet[2]],
        (_, _, Some(s)) => s.feet,
        _ => b.feet,
    };
    let sprite = SpriteFrame {
        archive: b.archive,
        record: b.pick.record,
        frame: b.pick.frame.max(0) as u16,
        size: [w * g, h * g],
        mirror: b.pick.flip,
        base,
    };
    FoeBillboard { sprite, grown: seat.is_some() }
}

/// Whether a foe stands in the Morrowind body lane this frame (its billboard then only casts the shadow, once the lane
/// says the body stands): the lane is on, the foe is not drawn grown, and it is a foe with a body (src/characters/foeBodies.js
/// isBodyFoe).
pub fn stands_as_body(lane_on: bool, grown: bool, body_foe: bool) -> bool {
    lane_on && !grown && body_foe
}

/// Which dissolve a foe's body wears: its own fate or portal step, its owner's execution or oath (a puppet's,
/// from the record that said so), or none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DissolveFrom {
    Own,
    PeerExecution { at_ms: f64 },
    PeerSpare { at_ms: f64 },
    None,
}

/// The pick, in the pool's order: its own fate or portal first, then its owner's execution, then its owner's oath.
pub fn dissolve_from(own: bool, peer_execution_at: Option<f64>, peer_spare_at: Option<f64>) -> DissolveFrom {
    match (own, peer_execution_at, peer_spare_at) {
        (true, _, _) => DissolveFrom::Own,
        (_, Some(at_ms), _) => DissolveFrom::PeerExecution { at_ms },
        (_, _, Some(at_ms)) => DissolveFrom::PeerSpare { at_ms },
        _ => DissolveFrom::None,
    }
}

/// A companion's portal step (COMPANION-PORTAL): in or out, after `delay_ms`, over `ms`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortalStep {
    pub out: bool,
    pub delay_ms: f64,
    pub ms: f64,
}

/// A companion arriving, or a revenant's kin stepping out of a portal.
pub const PORTAL_ARRIVE: PortalStep = PortalStep { out: false, delay_ms: 220.0, ms: 640.0 };
/// A companion leaving through its portal.
pub const PORTAL_LEAVE: PortalStep = PortalStep { out: true, delay_ms: 180.0, ms: 600.0 };
/// A companion jumping to a new place (both ends' portals are short).
pub const PORTAL_JUMP: PortalStep = PortalStep { out: false, delay_ms: 140.0, ms: 480.0 };
/// How long a leaving companion stands held, idle, before the portal has it.
pub const LEAVE_HOLD_MS: f64 = 900.0;

/// Whether an arriving body's portal step ends this frame: the dissolve has nothing left to show for an "in" step.
pub fn portal_step_ends(step: Option<PortalStep>, dissolving: bool) -> bool {
    step.is_some_and(|s| !s.out) && !dissolving
}

/// A corpse carried on a moving deck: the batch's origin offset, from where it was minted to where it lies now.
pub fn carried_corpse_origin(minted: [f64; 3], now: [f64; 3]) -> [f64; 3] {
    [now[0] - minted[0], now[1] - minted[1], now[2] - minted[2]]
}

/// An outlaw hideout's camp fire (src/scenes/hideouts.js batches, src/systems/survival/camp.js FIRE_FLAT): TEXTURE.210 record 1, its file
/// size at the global scale, on the camp's centre. Only a camp with a band that has not been routed burns.
pub const FIRE_FLAT: (u16, u16) = (210, 1);

/// The fire's quad at its first frame (the frame clock is the caller's), or none for a cold camp. `pixels` is the
/// record's width and height in texels.
pub fn hideout_fire(band: bool, routed: bool, pixels: (u32, u32), centre: [f64; 3]) -> Option<SpriteFrame> {
    (band && !routed).then_some(SpriteFrame {
        archive: FIRE_FLAT.0,
        record: FIRE_FLAT.1,
        frame: 0,
        size: [pixels.0 as f64 * GLOBAL_SCALE, pixels.1 as f64 * GLOBAL_SCALE],
        mirror: false,
        base: centre,
    })
}

/// A hideout's tents stand this far from its fire (m).
pub const TENT_RING_M: f64 = 6.0;
/// src/systems/livingWorld/trips.js NATIVE_PER_M: native map units a metre.
const NATIVE_PER_M: f64 = 40.0;

/// A tent's place (native units) and its yaw (facing the fire).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tent {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// src/scenes/hideouts.js stand's tents (src/systems/survival/camp.js TENT_MODEL each): one each three of the band's people, at least two,
/// evenly round the fire from the camp's `turn` (its seed's, lwSeed of the hideout key). A band not heard yet counts
/// four.
pub fn hideout_tents(x: f64, z: f64, people: Option<usize>, turn: f64) -> Vec<Tent> {
    let n = people.unwrap_or(4).div_ceil(3).max(2);
    let r = TENT_RING_M * NATIVE_PER_M;
    (0..n)
        .map(|i| {
            let a = turn + (i as f64 / n as f64) * std::f64::consts::PI * 2.0;
            Tent { x: x + a.sin() * r, z: z + a.cos() * r, yaw: a + std::f64::consts::PI }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_mobiles::size::RecordSize;

    #[test]
    fn tents() {
        assert_eq!(hideout_tents(0.0, 0.0, Some(1), 0.0).len(), 2);
        assert_eq!(hideout_tents(0.0, 0.0, Some(7), 0.0).len(), 3);
        let t = hideout_tents(100.0, 50.0, None, 0.0);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].x, t[0].z, t[0].yaw), (100.0, 290.0, std::f64::consts::PI));
        assert!((t[1].z - (50.0 - 240.0)).abs() < 1e-9);
    }

    fn sizes() -> RecordSizes {
        // two records: idle 1 x 2 m, a taller 1 x 3 m
        RecordSizes(vec![RecordSize { frames: 1, w: 1.0, h: 2.0 }, RecordSize { frames: 1, w: 1.0, h: 3.0 }])
    }

    #[test]
    fn walker_flyer_and_seat() {
        let s = sizes();
        let pick = Pick { record: 1, frame: 2, flip: true };
        let mut b = FoeBody {
            archive: 255,
            pick,
            sizes: &s,
            behaviour: Behaviour::General,
            idle_h: Some(2.0),
            feet: [1.0, 5.0, 2.0],
            scale: 1.25,
            seat: None,
        };
        let w = foe_billboard(&b);
        assert_eq!(w.sprite.size, [1.25, 3.75]);
        assert_eq!(w.sprite.signed_size(), [-1.25, 3.75]);
        assert_eq!(w.sprite.base, [1.0, 5.0, 2.0]);
        assert!(!w.grown);
        b.behaviour = Behaviour::Flying;
        // centre kept: 5 + (2 - 3.75) / 2
        assert_eq!(foe_billboard(&b).sprite.base, [1.0, 4.125, 2.0]);
        b.behaviour = Behaviour::General;
        b.seat = Some(Seat { grow: 4.0, feet: [9.0, 9.0, 9.0] });
        let g = foe_billboard(&b);
        assert_eq!((g.sprite.size, g.sprite.base, g.grown), ([5.0, 15.0], [9.0, 9.0, 9.0], true));
        // a seat not grown is no seat
        b.seat = Some(Seat { grow: 1.0, feet: [9.0, 9.0, 9.0] });
        assert_eq!(foe_billboard(&b).sprite.base, [1.0, 5.0, 2.0]);
        assert!(stands_as_body(true, false, true) && !stands_as_body(true, true, true));
    }

    #[test]
    fn dissolves_portals_fire() {
        assert_eq!(dissolve_from(true, Some(1.0), None), DissolveFrom::Own);
        assert_eq!(dissolve_from(false, Some(1.0), Some(2.0)), DissolveFrom::PeerExecution { at_ms: 1.0 });
        assert_eq!(dissolve_from(false, None, Some(2.0)), DissolveFrom::PeerSpare { at_ms: 2.0 });
        assert!(portal_step_ends(Some(PORTAL_ARRIVE), false));
        assert!(!portal_step_ends(Some(PORTAL_LEAVE), false));
        assert!(!portal_step_ends(Some(PORTAL_JUMP), true));
        assert_eq!(carried_corpse_origin([1.0, 1.0, 1.0], [3.0, 1.0, 0.0]), [2.0, 0.0, -1.0]);
        let f = hideout_fire(true, false, (40, 64), [0.0; 3]).unwrap();
        assert_eq!(f.size, [1.0, 1.6]);
        assert_eq!(hideout_fire(true, true, (40, 64), [0.0; 3]), None);
    }
}
