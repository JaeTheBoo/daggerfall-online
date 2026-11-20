//! The ground about an event's gate (`src/systems/eventGround.js`): no portal stands and no other player's parked wagon
//! is drawn within it.

use dfo_motor::jsmath::hypot2;

/// `EVENT_GROUND_M`: how far about an event's gate, in metres on the ground.
pub const EVENT_GROUND_M: f64 = 40.0;

/// `groundNear(feet, p, r)`: the first of `feet` (scene `[x, y, z]`) within `r` of `p` on the ground (x and z).
pub fn ground_near<'a>(feet: &'a [[f64; 3]], p: [f64; 3], r: f64) -> Option<&'a [f64; 3]> {
    feet.iter().find(|f| hypot2(f[0] - p[0], f[2] - p[2]) <= r)
}

/// The pools of gates standing on this screen (`setEventGround` / `eventGroundAt`), each by name, in the order set.
#[derive(Debug, Default, Clone)]
pub struct EventGround {
    pools: Vec<(String, Vec<[f64; 3]>)>,
}

impl EventGround {
    /// `setEventGround(name, feet)`: a pool's gates' feet now; `None` lets the name go. A pool set again keeps its place.
    pub fn set(&mut self, name: &str, feet: Option<Vec<[f64; 3]>>) {
        match feet {
            Some(f) => match self.pools.iter_mut().find(|(n, _)| n == name) {
                Some(slot) => slot.1 = f,
                None => self.pools.push((name.into(), f)),
            },
            None => self.pools.retain(|(n, _)| n != name),
        }
    }

    /// `eventGroundAt(p, r)`: the name of the first pool with a gate within `r` of `p`, or none.
    pub fn at(&self, p: [f64; 3], r: f64) -> Option<&str> {
        self.pools.iter().find(|(_, f)| ground_near(f, p, r).is_some()).map(|(n, _)| n.as_str())
    }
}
