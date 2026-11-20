//! `src/systems/effectBroker.js`: EntityEffectBroker.SyntheticTimeIncrease. Fast travel, the prison's end and
//! vampirism's fortnight move the clock by synthesised minutes; three enchantment arms sit that window out. The flag is
//! lowered one claim later, so the window that took it is shielded on every host and no host can forget to lower it.

/// The flag and whether a claimed window has taken it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyntheticTime {
    synthetic: bool,
    claimed: bool,
}

impl SyntheticTime {
    /// `setSyntheticTimeIncrease(v)`: a raise always re-arms. Answers the flag.
    pub fn set(&mut self, v: bool) -> bool {
        self.synthetic = v;
        self.claimed = false;
        v
    }

    /// `syntheticTimeIncrease()`: the flag as the enchantment arms read it.
    pub fn get(&self) -> bool {
        self.synthetic
    }

    /// `claimSyntheticTimeIncrease()`: retire a flag a previous window claimed, then claim it for this one.
    pub fn claim(&mut self) -> bool {
        if self.claimed {
            self.synthetic = false;
            self.claimed = false;
        }
        if self.synthetic {
            self.claimed = true;
        }
        self.synthetic
    }

    /// `resetSyntheticTimeIncrease()`: a load starts a fresh broker.
    pub fn reset(&mut self) {
        *self = SyntheticTime::default();
    }
}
