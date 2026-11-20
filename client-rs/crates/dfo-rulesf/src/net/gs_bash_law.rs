//! A door bashed (`src/net/gsBashLaw.js` bashRolled): whether the lock gives and whether anyone notices the crime.
//! `readGsBash`, `readGsBashAnswer` and `DEED_LOCK_MOST` are dfo-wire `gs::read`.
//!
//! The game server rolls this on its seat (game-server/src/seatBash.js); the JS page still rolls it where no seat holds
//! the door (src/scenes/doorBash.js).

/// `BASH_NOTICE_CHANCE`: the per cent chance a bash is noticed.
pub const BASH_NOTICE_CHANCE: f64 = 10.0;
/// `BASH_LOCK_BASE`: the per cent chance a level-0 lock gives (less its level).
pub const BASH_LOCK_BASE: f64 = 25.0;
/// src/systems/crimes.js `Attempted_Breaking_And_Entering`.
pub const CRIME_ATTEMPTED_BREAKING: u32 = 1;
/// src/systems/crimes.js `Breaking_And_Entering`.
pub const CRIME_BREAKING: u32 = 3;

/// src/combat/formulas.js `dice100(chance, roll01)`.
fn dice100(chance: f64, roll01: f64) -> bool {
    (roll01 * 100.0).floor() < chance
}

/// `bashRolled(lock, opened, deferred, rand)`: (the door opens, the crime noticed or 0).
pub fn bash_rolled(lock: f64, opened: bool, deferred: bool, rand: &mut dyn FnMut() -> f64) -> (bool, u32) {
    if !opened && !dice100(BASH_LOCK_BASE - lock, rand()) {
        return (false, if dice100(BASH_NOTICE_CHANCE, rand()) { CRIME_ATTEMPTED_BREAKING } else { 0 });
    }
    if deferred {
        return (true, 0);
    }
    (true, if dice100(BASH_NOTICE_CHANCE, rand()) { CRIME_BREAKING } else { 0 })
}
