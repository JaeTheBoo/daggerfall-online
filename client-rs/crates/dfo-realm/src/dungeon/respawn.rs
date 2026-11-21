//! The dungeon respawn clock (`src/systems/dungeon/dungeonRespawn.js`).

/// `RESPAWN_MS` (src/net/wire.js): the wilds' and an Abyss dungeon's respawn.
// shortcut: private copy of src/net/wire.js:RESPAWN_MS, dedupe at merge.
pub const RESPAWN_MS: f64 = 1_800_000.0;
/// `DUNGEON_RESPAWN_MS`.
pub const DUNGEON_RESPAWN_MS: f64 = 20.0 * 60_000.0;
/// `ELITE_DUNGEON_RESPAWN_MS`.
pub const ELITE_DUNGEON_RESPAWN_MS: f64 = 40.0 * 60_000.0;
/// `RESPAWN_SWEEP_S`.
pub const RESPAWN_SWEEP_S: f64 = 1.0;
/// `RESPAWN_BURST`: the most rebuilds one sweep starts.
pub const RESPAWN_BURST: usize = 4;

/// `dungeonRespawnMs({ elite, wild, superTier })`.
pub fn dungeon_respawn_ms(elite: bool, wild: bool, super_tier: bool) -> f64 {
    if wild || super_tier {
        RESPAWN_MS
    } else if elite {
        ELITE_DUNGEON_RESPAWN_MS
    } else {
        DUNGEON_RESPAWN_MS
    }
}

/// `dungeonRespawnMsAt(loc, { wild })`: by the location's own tier (loose JSON).
pub fn dungeon_respawn_ms_at(loc: Option<&serde_json::Value>, wild: bool) -> f64 {
    let t = |k: &str| loc.and_then(|l| l.get(k));
    let tier = super::tier::dungeon_tier(
        crate::js::truthy(t("hasDungeon")),
        t("superTier") == Some(&true.into()),
        t("elite") == Some(&true.into()),
    );
    dungeon_respawn_ms(crate::js::truthy(t("elite")), wild, tier == Some("super"))
}

/// `dungeonRespawnDue(stampMs, nowMs, ms)`: a stamp past the respawn time on the same clock; false without one.
pub fn dungeon_respawn_due(stamp_ms: Option<f64>, now_ms: Option<f64>, ms: f64) -> bool {
    match (stamp_ms.filter(|x| x.is_finite()), now_ms.filter(|x| x.is_finite())) {
        (Some(s), Some(n)) => n - s >= ms,
        _ => false,
    }
}

/// `sweepRespawns(foes, layout, isDue, standAgain)`: each dead foe of the first `layout` that is due goes to
/// `stand_again(i)` until RESPAWN_BURST have started; answers how many started. `dead[i]` is `foes[i]?.dead`.
pub fn sweep_respawns(
    dead: &[bool],
    layout: f64,
    is_due: &mut dyn FnMut(usize) -> bool,
    stand_again: &mut dyn FnMut(usize) -> bool,
) -> usize {
    let mut n = 0;
    let mut i = 0usize;
    while (i as f64) < layout.min(dead.len() as f64) && n < RESPAWN_BURST {
        if dead[i] && is_due(i) && stand_again(i) {
            n += 1;
        }
        i += 1;
    }
    n
}
