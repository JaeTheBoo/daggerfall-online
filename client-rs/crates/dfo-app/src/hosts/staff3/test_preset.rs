//! The dev test rooms' boot (src/scenes/testPresetHost.js `createTestPreset`, src/systems/testRoom.js `testEntryById`):
//! a `test=` id names a preset character and what waits for its first stand (a horse and the ride out, the sea battle,
//! the loot ladder). The character, its pack and the mount are the game's: here each is a request (`test preset`,
//! with the entry's extras), made once, before the character is made.
//!
//! Seams: the other boots this host chooses between (an heir born, `?class=` headless, the creation wizard) are the
//! character windows' and the account service's, not stood here.

use dfo_intent::Intent;

use crate::hosts::combat::ask;

/// TEST_PRESETS' ids, in their order.
pub const TEST_PRESETS: [&str; 6] =
    ["nord-warrior", "breton-sorceress", "redguard-archer", "darkelf-nightblade", "khajiit-monk", "argonian-barbarian"];

/// A `test=` entry: its preset and what waits for the first stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestEntry {
    pub preset: &'static str,
    pub ride: bool,
    pub sea: bool,
    pub loot: bool,
}

/// `testEntryById`: TEST_RIDE, TEST_SEA and TEST_LOOT on the Nord warrior, else a preset alone; None for no entry.
pub fn test_entry_by_id(id: &str) -> Option<TestEntry> {
    let on = |preset, ride, sea, loot| Some(TestEntry { preset, ride, sea, loot });
    match id {
        "ride" => on("nord-warrior", true, false, false),
        "sea" => on("nord-warrior", false, true, false),
        "loot" => on("nord-warrior", false, false, true),
        _ => on(TEST_PRESETS.iter().find(|p| **p == id)?, false, false, false),
    }
}

#[derive(Default)]
pub struct TestPresetHost {
    asked: bool,
}

impl TestPresetHost {
    /// The boot's ask: `id` the `test=` entry (the JS reads it only before the character is made).
    pub fn boot(&mut self, id: Option<&str>, chargen_done: bool, out: &mut Vec<Intent>) -> Option<TestEntry> {
        if self.asked || chargen_done {
            return None;
        }
        let e = test_entry_by_id(id?)?;
        self.asked = true;
        let extras = [("ride", e.ride), ("sea", e.sea), ("loot", e.loot)];
        let mut args = vec![e.preset.to_owned()];
        args.extend(extras.iter().filter(|x| x.1).map(|x| x.0.to_owned()));
        out.push(ask("test", "preset", args));
        Some(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_asks_once_and_only_before_the_character() {
        assert_eq!(test_entry_by_id("nope"), None);
        let mut h = TestPresetHost::default();
        let mut out = Vec::new();
        assert_eq!(h.boot(Some("ride"), true, &mut out), None, "a made character boots as itself");
        let e = h.boot(Some("ride"), false, &mut out).expect("the ride");
        assert!(e.ride && e.preset == "nord-warrior");
        assert_eq!(out, vec![ask("test", "preset", vec!["nord-warrior".into(), "ride".into()])]);
        assert_eq!(h.boot(Some("khajiit-monk"), false, &mut out), None, "once");
    }
}
