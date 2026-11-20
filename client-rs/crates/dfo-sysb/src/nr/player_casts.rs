//! The player's own casts, told (src/systems/playerCasts.js): each spell the player releases is told to every
//! listener with what it cost (0 for a free ready).

/// A listener: the caster, the spell, the magicka spent.
pub type CastListener<E, S> = Box<dyn FnMut(&E, &S, f64)>;

/// The listeners, by name.
pub struct PlayerCasts<E, S> {
    listeners: Vec<(String, CastListener<E, S>)>,
}

impl<E, S> Default for PlayerCasts<E, S> {
    fn default() -> Self {
        PlayerCasts { listeners: Vec::new() }
    }
}

/// The cost a cast is told with: a finite positive cost, else 0.
pub fn spent(cost: f64) -> f64 {
    if cost.is_finite() && cost > 0.0 {
        cost
    } else {
        0.0
    }
}

impl<E, S> PlayerCasts<E, S> {
    /// `registerPlayerCastListener(name, fn)`: a name re-registered replaces (in its place); None removes.
    pub fn register(&mut self, name: &str, f: Option<CastListener<E, S>>) {
        match (self.listeners.iter().position(|(n, _)| n == name), f) {
            (Some(i), Some(f)) => self.listeners[i].1 = f,
            (None, Some(f)) => self.listeners.push((name.to_string(), f)),
            (Some(i), None) => {
                drop(self.listeners.remove(i));
            }
            (None, None) => {}
        }
    }
    /// `tellPlayerCast(entity, spell, cost)`: every listener told, in the order registered.
    pub fn tell(&mut self, entity: &E, spell: &S, cost: f64) {
        let c = spent(cost);
        for (_, f) in &mut self.listeners {
            f(entity, spell, c);
        }
    }
}
