//! What the spawner stands on a pixel past the Bay that no place takes (src/scenes/spawnStandHost.js spawnPastBayAt):
//! the spawn the index holds, unless its clocks have run out or a road now crosses it with nobody in it. The rest of
//! the host (_locationToBuild's order of places, spawnedDungeonAt's roll) is wiring over other ports.

/// The verdict on a pixel past the Bay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnPastBay {
    /// no spawn of the index's: what spawnedDungeonAt stands
    Roll,
    /// the index's spawn stands
    Keep,
    /// the spawn leaves the index (its index generation moves) and the pixel is built empty; `forget`: its ledger row
    /// goes too (a road took it back)
    Drop { forget: bool },
}

/// spawnPastBayAt: `spawned`/`wild_hall` the index's place there, `inside` the player stands in it, `roaded` a road
/// crosses the pixel (asked only for a spawn no one is in), `expired` its clocks have run out (asked only when unroaded).
pub fn spawn_past_bay(
    spawned: bool,
    wild_hall: bool,
    inside: bool,
    roaded: impl FnOnce() -> bool,
    expired: impl FnOnce() -> bool,
) -> SpawnPastBay {
    if !spawned || wild_hall {
        return SpawnPastBay::Roll;
    }
    if inside {
        return SpawnPastBay::Keep;
    }
    let roaded = roaded();
    if !roaded && !expired() {
        return SpawnPastBay::Keep;
    }
    SpawnPastBay::Drop { forget: roaded }
}
