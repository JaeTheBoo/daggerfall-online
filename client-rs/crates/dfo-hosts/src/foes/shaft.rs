//! Where a drawn arrow stops (src/scenes/foeShaft.js drawnShaftStops): a shaft another machine flies and rolls is drawn here
//! until it meets the player's body or a foe's, never the foe that loosed it. Whether it hit and what it did is the
//! server's; this only ends the drawing. The contact is src/systems/spellcast.js sphereOverlapsCapsule: the missile's sphere
//! against the body's capsule axis.

/// src/systems/spellcast.js MISSILE_COLLIDER_RADIUS (m).
pub const MISSILE_COLLIDER_RADIUS: f64 = 0.45;
/// src/systems/spellcast.js BODY_CAPSULE_RADIUS: a foe's body when it states none (m).
pub const BODY_CAPSULE_RADIUS: f64 = 0.45;
/// src/systems/spellcast.js PLAYER_BODY_RADIUS (src/player/motor.js CAPSULE_RADIUS, m).
pub const PLAYER_BODY_RADIUS: f64 = 0.35;

/// A standing body: its feet, its height (1.8 when unknown) and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub feet: [f64; 3],
    pub height: Option<f64>,
    pub radius: f64,
}

/// sphereOverlapsCapsule: the sphere at `pos` meets the body's capsule (its axis inset by the body's radius, or a
/// sphere when shorter than its diameter).
pub fn sphere_overlaps_capsule(pos: [f64; 3], radius: f64, b: &Body) -> bool {
    let h = b.height.unwrap_or(1.8);
    let half = b.radius.min(h / 2.0);
    let y = pos[1].max(b.feet[1] + half).min(b.feet[1] + h - half);
    let (dx, dy, dz) = (b.feet[0] - pos[0], y - pos[1], b.feet[2] - pos[2]);
    (dx * dx + dy * dy + dz * dz).sqrt() <= radius + b.radius
}

/// drawnShaftStops: the shaft at `pos` stops on the player (feet and height, if standing) or on any live foe but its
/// shooter (`foes` lists the others, dead ones left out by the caller).
pub fn drawn_shaft_stops(pos: [f64; 3], player: Option<([f64; 3], f64)>, foes: &[Body]) -> bool {
    if let Some((feet, h)) = player {
        if sphere_overlaps_capsule(
            pos,
            MISSILE_COLLIDER_RADIUS,
            &Body { feet, height: Some(h), radius: PLAYER_BODY_RADIUS },
        ) {
            return true;
        }
    }
    foes.iter().any(|b| sphere_overlaps_capsule(pos, MISSILE_COLLIDER_RADIUS, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops() {
        let foe = Body { feet: [0.0, 0.0, 0.0], height: Some(1.8), radius: BODY_CAPSULE_RADIUS };
        // beside the axis, within the two radii
        assert!(drawn_shaft_stops([0.85, 1.0, 0.0], None, &[foe]));
        assert!(!drawn_shaft_stops([0.95, 1.0, 0.0], None, &[foe]));
        // above the head: measured to the axis top (1.35)
        assert!(drawn_shaft_stops([0.0, 2.2, 0.0], None, &[foe]));
        assert!(!drawn_shaft_stops([0.0, 2.3, 0.0], None, &[foe]));
        // the player's own body
        assert!(drawn_shaft_stops([5.7, 1.0, 0.0], Some(([5.0, 0.0, 0.0], 1.8)), &[]));
        assert!(!drawn_shaft_stops([5.81, 1.0, 0.0], Some(([5.0, 0.0, 0.0], 1.8)), &[]));
    }
}
