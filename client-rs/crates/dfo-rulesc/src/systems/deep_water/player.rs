//! `systems/deepWater/deepWaterPlayer.js`: Deep Waters' player state as its seam publishes it. Whether the player is
//! in water, swimming, head under, underwater; a change waits until the frame's flush tells the listeners. The
//! suppressors' votes (whether outdoor swimming is held off) fold to one flag. Listeners and suppressors are the
//! host's; this keeps the state and says when to tell them.

/// The four flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwimState {
    pub in_water: bool,
    pub swimming: bool,
    pub head_submerged: bool,
    pub underwater: bool,
}

/// The published state and whether a change waits for the flush.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeepWaterPlayer {
    pub state: SwimState,
    pub pending: bool,
}

impl DeepWaterPlayer {
    /// Publishes the flags (`publishState`); a change waits for the flush.
    pub fn publish(&mut self, s: SwimState) {
        if self.state != s {
            self.state = s;
            self.pending = true;
        }
    }

    /// Clears every flag (`clearState`).
    pub fn clear(&mut self) {
        self.publish(SwimState::default());
    }

    /// The flush (`flushStateChange`): true when the listeners are told now.
    pub fn flush(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

/// The suppressors' votes folded (`evaluateSwimmingSuppression`): any yes; a throwing one (None) is no vote.
pub fn swimming_suppressed(votes: &[Option<bool>]) -> bool {
    votes.iter().any(|v| *v == Some(true))
}
