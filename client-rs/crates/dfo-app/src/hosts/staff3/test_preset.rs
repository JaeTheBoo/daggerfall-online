//! The dev test rooms' boot (src/scenes/testPresetHost.js `createTestPreset`, src/systems/testRoom.js `testEntryById`):
//! a `test=` id names a preset character and what waits for its first stand (a horse and the ride out, the sea battle,
//! the loot ladder). The character, its pack and the mount are the game's: here each is a request (`test preset`,
//! with the entry's extras), made once, before the character is made.
//!
//! Without a test entry it chooses the other boots in the JS's order (`createTestPreset`'s else-ifs): an heir born
//! (`?legacyborn`, not with `?load`), the `?class=N` headless skip, else the creation wizard (not while a save or a
//! pending classic import is about to load). The page's query is the environment here, as `DFO_TEST` is `?test=`:
//! `DFO_LEGACYBORN`, `DFO_CLASS`, `DFO_LOAD`, `DFO_CLASSICLOAD`. Each boot is a request the session answers: the heir
//! and the headless character are built by the game (chargenSession.js finishChargen, applyHeadlessChargen), the
//! wizard's steps by the chargen session the Chargen window reads.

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

/// The page's boot words (`params`): `?test=`, `?legacyborn`, `?class=`, `?load`, `?classicload` with a pending
/// classic save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootParams {
    pub test: Option<String>,
    pub legacy_born: bool,
    pub class: Option<String>,
    pub load: bool,
    pub classic_load_pending: bool,
}

impl BootParams {
    /// The offline page's words from the environment (`DFO_TEST`, `DFO_LEGACYBORN`, `DFO_CLASS`, `DFO_LOAD`,
    /// `DFO_CLASSICLOAD`).
    // shortcut: `DFO_CLASSICLOAD` stands for peekPendingClassicSave() being true; read the pending SaveGames when the
    // classic import is ported.
    pub fn from_env() -> BootParams {
        let var = |k: &str| std::env::var(k).ok();
        BootParams {
            test: var("DFO_TEST"),
            legacy_born: var("DFO_LEGACYBORN").is_some(),
            class: var("DFO_CLASS"),
            load: var("DFO_LOAD").is_some(),
            classic_load_pending: var("DFO_CLASSICLOAD").is_some(),
        }
    }
}

/// Which boot `createTestPreset` stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Boot {
    Preset(TestEntry),
    /// LEGACY1: a member of the family born (legacyHost.bornResult through finishChargen).
    Heir,
    /// AUDIT 17f: `?class=N`, the headless skip (applyHeadlessChargen); N as the JS's `Number(...)` reads it.
    Headless(String),
    /// The creation wizard (createChargenFlow, createChargenWindow).
    Wizard,
}

/// `createTestPreset`'s choice, in its order; None when the character is made or a load stands in.
/// A `test=` id that names no entry boots nothing, as the JS's `testPreset` null falls to the other arms.
pub fn choose_boot(p: &BootParams, chargen_done: bool) -> Option<Boot> {
    if let Some(e) = p.test.as_deref().and_then(test_entry_by_id) {
        return (!chargen_done).then_some(Boot::Preset(e));
    }
    if chargen_done {
        return None;
    }
    if p.legacy_born && !p.load {
        return Some(Boot::Heir);
    }
    if let Some(n) = &p.class {
        return Some(Boot::Headless(n.clone()));
    }
    (!p.load && !p.classic_load_pending).then_some(Boot::Wizard)
}

#[derive(Default)]
pub struct TestPresetHost {
    asked: bool,
}

impl TestPresetHost {
    /// The boot's ask, once, before the character is made: the preset (`test preset <id> [ride] [sea] [loot]`), the
    /// heir (`legacy born`), the headless character (`chargen headless <n>`) or the wizard (`chargen open`).
    pub fn boot(&mut self, p: &BootParams, chargen_done: bool, out: &mut Vec<Intent>) -> Option<Boot> {
        if self.asked {
            return None;
        }
        let b = choose_boot(p, chargen_done)?;
        self.asked = true;
        out.push(match &b {
            Boot::Preset(e) => {
                let extras = [("ride", e.ride), ("sea", e.sea), ("loot", e.loot)];
                let mut args = vec![e.preset.to_owned()];
                args.extend(extras.iter().filter(|x| x.1).map(|x| x.0.to_owned()));
                ask("test", "preset", args)
            }
            Boot::Heir => ask("legacy", "born", vec![]),
            Boot::Headless(n) => ask("chargen", "headless", vec![n.clone()]),
            Boot::Wizard => ask("chargen", "open", vec![]),
        });
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test(id: &str) -> BootParams {
        BootParams { test: Some(id.into()), ..Default::default() }
    }

    #[test]
    fn an_entry_asks_once_and_only_before_the_character() {
        assert_eq!(test_entry_by_id("nope"), None);
        let mut h = TestPresetHost::default();
        let mut out = Vec::new();
        assert_eq!(h.boot(&test("ride"), true, &mut out), None, "a made character boots as itself");
        let Some(Boot::Preset(e)) = h.boot(&test("ride"), false, &mut out) else { panic!("the ride") };
        assert!(e.ride && e.preset == "nord-warrior");
        assert_eq!(out, vec![ask("test", "preset", vec!["nord-warrior".into(), "ride".into()])]);
        assert_eq!(h.boot(&test("khajiit-monk"), false, &mut out), None, "once");
    }

    #[test]
    fn the_other_boots_stand_in_the_js_order() {
        let p = |f: fn(&mut BootParams)| {
            let mut b = BootParams::default();
            f(&mut b);
            b
        };
        assert_eq!(choose_boot(&p(|_| {}), false), Some(Boot::Wizard));
        assert_eq!(choose_boot(&p(|_| {}), true), None);
        assert_eq!(choose_boot(&p(|b| b.legacy_born = true), false), Some(Boot::Heir));
        let heir_loading = p(|b| {
            b.legacy_born = true;
            b.load = true;
        });
        assert_eq!(choose_boot(&heir_loading, false), None, "a load stands in for the heir and the wizard");
        let both = p(|b| {
            b.legacy_born = true;
            b.class = Some("3".into());
        });
        assert_eq!(choose_boot(&both, false), Some(Boot::Heir), "the heir before ?class=");
        assert_eq!(choose_boot(&p(|b| b.class = Some("3".into())), false), Some(Boot::Headless("3".into())));
        assert_eq!(choose_boot(&p(|b| b.classic_load_pending = true), false), None);
        assert_eq!(choose_boot(&test("nope"), false), Some(Boot::Wizard), "an unknown test= falls through");
        let mut h = TestPresetHost::default();
        let mut out = Vec::new();
        h.boot(&p(|b| b.class = Some("3".into())), false, &mut out);
        assert_eq!(out, vec![ask("chargen", "headless", vec!["3".into()])]);
    }
}
