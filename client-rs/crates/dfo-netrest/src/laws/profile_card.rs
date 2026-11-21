//! `src/net/profileCard.js`: when a player answers an asker with their card. The card itself is drawn from the character
//! sheet's producers (`liveStat`, `maxFatigue`, `composeLook`), the sheet crate's; this ports the answering law.
//!
//! Full paths of the JS this module ports: `src/net/profileCard.js`.

/// `src/net/profileCard.js` CARD_WAIT_MS.
pub const CARD_WAIT_MS: f64 = 3000.0;
/// `src/net/profileCard.js` CARD_ANSWER_MS.
pub const CARD_ANSWER_MS: f64 = 2000.0;
/// `src/net/profileCard.js` CARD_ANSWER_ASKERS_MAX.
pub const CARD_ANSWER_ASKERS_MAX: usize = 64;

/// `src/net/profileCard.js` `createCardAnswerGate`: one asker answered once a while, the stalest forgotten first.
#[derive(Clone, Debug)]
pub struct CardAnswerGate {
    interval_ms: f64,
    max: usize,
    last: Vec<(String, f64)>,
}

impl Default for CardAnswerGate {
    fn default() -> Self {
        Self::new(CARD_ANSWER_MS, CARD_ANSWER_ASKERS_MAX)
    }
}

impl CardAnswerGate {
    /// A gate with its interval and how many askers it remembers.
    pub fn new(interval_ms: f64, max: usize) -> Self {
        Self { interval_ms, max, last: Vec::new() }
    }

    /// `pass(askerId, now)`: whether this asker may be answered now (and it counts as answered).
    pub fn pass(&mut self, asker: Option<&str>, now: f64) -> bool {
        let Some(asker) = asker.filter(|a| !a.is_empty()) else { return false };
        if !now.is_finite() {
            return false;
        }
        let i = self.last.iter().position(|(a, _)| a == asker);
        if let Some(i) = i {
            if now - self.last[i].1 < self.interval_ms {
                return false;
            }
            self.last.remove(i);
        }
        if self.last.len() >= self.max && !self.last.is_empty() {
            self.last.remove(0);
        }
        self.last.push((asker.into(), now));
        true
    }

    /// How many askers are remembered.
    pub fn size(&self) -> usize {
        self.last.len()
    }
}
