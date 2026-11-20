//! What the quest tests share: the vendored tables and quests, parsed headless with dfo-quest (the JS parts parse the
//! same lines with the real machine, `conformance/rulesd/quest_kit.mjs`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use dfo_quest::{Dice, Quest, QuestTables, World};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The vendored quest tables, read once.
pub fn tables() -> &'static QuestTables {
    static T: OnceLock<QuestTables> = OnceLock::new();
    T.get_or_init(|| QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables")).expect("quest tables"))
}

/// A vendored quest's lines (BOM dropped, split on `\r?\n`).
pub fn lines(name: &str) -> Vec<String> {
    let bytes = std::fs::read(root().join(format!("vendor/dfu-quests/Quests/{name}.txt"))).expect("quest text");
    let text = String::from_utf8_lossy(&bytes);
    text.strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect()
}

/// A world with every answer the headless one.
pub struct Headless;
impl World for Headless {}

struct Zero;
impl Dice for Zero {
    fn draw(&mut self, _: &str) -> f64 {
        0.0
    }
}

/// A vendored quest parsed with no world bound; `None` where the parse fails.
pub fn parse(name: &str) -> Option<Quest> {
    let mut uid = 0;
    dfo_quest::parser::parse(&lines(name), 0, tables(), &mut Headless, Box::new(Zero), &mut uid).ok()
}
