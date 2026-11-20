//! The shots a bout loosed, counted as they leave the bow (src/systems/shotTally.js), so the healers refund the
//! fewer of what is missing and what was loosed. A pack is named by the host's own id for it (the JS compares the
//! list object itself).

use std::collections::BTreeMap;

/// The tally: the pack watched and the shots spent from it, by ammunition template.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotTally {
    watching: Option<(u64, BTreeMap<i64, f64>)>,
}

impl ShotTally {
    /// `startShotTally(list)`: count the shots spent from pack `list` from zero; None watches nothing.
    pub fn start(&mut self, list: Option<u64>) {
        self.watching = list.map(|l| (l, BTreeMap::new()));
    }
    /// `stopShotTally()`: stop; the shots counted, or None when nothing was watched.
    pub fn stop(&mut self) -> Option<BTreeMap<i64, f64>> {
        self.watching.take().map(|(_, s)| s)
    }
    /// `shotTallyOpen()`: a bout is counting.
    pub fn open(&self) -> bool {
        self.watching.is_some()
    }
    /// `noteShot(list, template)`: a real round spent from `list`, counted when it is the pack watched.
    pub fn note_shot(&mut self, list: u64, template: i64) {
        if let Some((l, shots)) = &mut self.watching {
            if *l == list {
                *shots.entry(template).or_insert(0.0) += 1.0;
            }
        }
    }
    /// `noteShotRecoverable(template)`: a shaft lodged where it can be got back is no longer the bout's to pay.
    pub fn note_shot_recoverable(&mut self, template: i64) {
        if let Some((_, shots)) = &mut self.watching {
            let n = shots.get(&template).copied().unwrap_or(0.0);
            shots.insert(template, crate::js::max(0.0, n - 1.0));
        }
    }
}
