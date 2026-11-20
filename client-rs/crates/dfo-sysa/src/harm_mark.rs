//! `src/systems/harmMark.js`: who last harmed the player when no blow says it (a spell's burn, an effect's round, a
//! poison's tick), and each foe's fight with the player: opened by its harm, carried on by a harm within
//! [`HARM_FIGHT_MS`] of its last. Foes are keyed by an id where the JS keys a WeakMap by the entity.

use std::collections::HashMap;

/// How long each kind of mark stands (ms of the wall clock).
pub const HARM_MARK_SPELL_MS: f64 = 30000.0;
pub const HARM_MARK_STRUCK_MS: f64 = 120000.0;
/// How near each harm must follow its foe's last to carry its fight on (ms).
pub const HARM_FIGHT_MS: f64 = 30000.0;

/// The marks and the fights.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HarmMark {
    mark: Option<(u64, f64)>,
    harm_at: Option<f64>,
    fights: HashMap<u64, (f64, f64)>,
    low_at: Option<f64>,
}

impl HarmMark {
    /// `markPlayerHarm(entity, { ms, now })`: `foe` `None` for no entity or the player itself.
    pub fn mark(&mut self, foe: Option<u64>, ms: f64, now: f64) {
        let Some(id) = foe else { return };
        self.mark = Some((id, now + ms));
        self.harm_at = Some(now);
        let since = match self.fights.get(&id) {
            Some(&(since, at)) if now - at <= HARM_FIGHT_MS => since,
            _ => now,
        };
        self.fights.insert(id, (since, now));
    }

    /// `harmFightSince(entity, now)`: when the foe's fight began, while its last harm is near enough.
    pub fn fight_since(&self, foe: Option<u64>, now: f64) -> Option<f64> {
        let &(since, at) = self.fights.get(&foe?)?;
        (now - at <= HARM_FIGHT_MS).then_some(since)
    }

    /// `playerHarmedWithin(ms, now)`.
    pub fn harmed_within(&self, ms: f64, now: f64) -> bool {
        self.harm_at.is_some_and(|h| now - h <= ms)
    }

    /// `markPlayerLow(now)`: a hurt left the player under half its health.
    pub fn mark_low(&mut self, now: f64) {
        self.low_at = Some(now);
    }

    /// `playerLowSince(since)`.
    pub fn low_since(&self, since: Option<f64>) -> bool {
        matches!((self.low_at, since), (Some(l), Some(s)) if l >= s)
    }

    /// `endPlayerFights()`: every fight ended.
    pub fn end_fights(&mut self) {
        self.fights.clear();
        self.low_at = None;
        self.harm_at = None;
    }

    /// `playerHarmMark(now)`: the foe whose harm last reached the player, while its mark stands.
    pub fn harm_mark(&self, now: f64) -> Option<u64> {
        self.mark.filter(|&(_, until)| now <= until).map(|(id, _)| id)
    }

    /// `clearPlayerHarm(entity)`: every mark (`None`), or that foe's mark and fight.
    pub fn clear(&mut self, foe: Option<u64>) {
        if foe.is_none() || self.mark.map(|m| m.0) == foe {
            self.mark = None;
        }
        if let Some(id) = foe {
            self.fights.remove(&id);
        }
    }

    /// `_resetHarmMarkForTests()`.
    pub fn reset(&mut self) {
        *self = HarmMark::default();
    }
}
