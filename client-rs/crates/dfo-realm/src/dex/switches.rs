//! Which enemy mods are loaded for the game (`src/systems/enemyExpansion/dexSwitches.js`). The settings store is the
//! parent's (`modSetting`, `modLatchedOn`): its answers come in as plain values.

/// `DEX_VENDOR`.
pub const DEX_VENDOR: &str = "daggerfall-enemy-expansion";
/// `MUDEX_VENDOR`.
pub const MUDEX_VENDOR: &str = "mudex";

/// `dexLoaded()`: the latch DEX's install set (`modLatchedOn(DEX_VENDOR)`), else its `Enabled` switch.
pub fn dex_loaded(dex_latch: Option<bool>, dex_enabled: bool) -> bool {
    dex_latch.unwrap_or(dex_enabled)
}

/// `mudexLoaded()`: MUDEX's latch, only.
pub fn mudex_loaded(mudex_latch: Option<bool>) -> bool {
    mudex_latch == Some(true)
}

/// `meanerMonstersAlone(on)`: Meaner Monsters' switch on, and DEX's install has not loaded DEX beside it.
pub fn meaner_monsters_alone(on: bool, dex_latch: Option<bool>) -> bool {
    on && dex_latch != Some(true)
}
