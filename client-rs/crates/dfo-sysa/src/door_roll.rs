//! `src/systems/doorRoll.js`: the rolls the game server gave a foe's blow at this player. A power that rolls at the blow
//! reads the server's number here, so the server can check what the report claims; with no served blow it rolls its own.

/// A served blow's rolls by a power's name.
pub type Rolls = Box<dyn Fn(&str) -> f64>;

/// The served blow's rolls by a power's name, while the damage door runs on it.
#[derive(Default)]
pub struct DoorRolls {
    rolls: Option<Rolls>,
}

impl DoorRolls {
    /// `setDoorRolls`: the blow's rolls, or `None` to take them away.
    pub fn set(&mut self, next: Option<Rolls>) {
        self.rolls = next;
    }

    /// `doorRoll(name, own)`: the server's roll in [0, 1) for power `name`, else `own()`.
    pub fn roll(&self, name: &str, own: impl FnOnce() -> f64) -> f64 {
        match &self.rolls {
            Some(r) => r(name),
            None => own(),
        }
    }
}
