//! The quest pack loader (`src/scenes/quest/questData.js` `loadQuestPack`): the vendored DFU quest pack, the mods'
//! quests and lists, and the port's own quests, read once.
//!
//! The JS reads its folders through Vite's glob; native reads the same folders off disk from a root the caller passes
//! (the repo's root), each folder's `*.txt` files in sorted name order (Vite's glob order). As in the JS: a leading BOM
//! is stripped; a file goes by its base name; `QuestList-*` files of the mods' folders go with the tables; a mod's quest
//! of a name overrides DFU's and is read unpatched; Foraging's files get their FORAGE-FIX patches; DFU's patched
//! quests get theirs as they are read, and a patch that no longer finds its text warns once and the text loads as
//! shipped; the questlines' branch is patched in while their switch is on.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use dfo_quest::questlines::sheets::questline_lines;
use dfo_quest::{QResult, QuestTables};
use dfo_rulesc::systems::quest::patches::{apply_quest_patches, quest_patches};

use crate::forage_fix::apply_forage_fix;

/// DFU's tables (`vendor/dfu-quests/Tables`).
pub const TABLE_DIR: &str = "vendor/dfu-quests/Tables";
/// DFU's quests (`vendor/dfu-quests/Quests`).
pub const QUEST_DIR: &str = "vendor/dfu-quests/Quests";
/// The mods' and the port's own quest folders, in the order a later one overrides an earlier one.
pub const MOD_QUEST_DIRS: [&str; 5] = [
    "vendor/roleplay-realism/Quests",
    "vendor/warm-ashes-ships/Quests",
    "vendor/foraging/Quests",
    "src/systems/questlines/quests",
    "src/systems/starts/quests",
];
/// The folder whose files get Foraging's patches.
const FORAGING_DIR: &str = "vendor/foraging/Quests";

/// A folder's `*.txt` files as (base name, text), sorted by file name. A missing folder is empty, as a glob that
/// matches nothing; hidden files are skipped, as the glob skips them.
fn read_folder(root: &Path, dir: &str) -> Vec<(String, String)> {
    let Ok(rd) = std::fs::read_dir(root.join(dir)) else { return Vec::new() };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".txt") && !n.starts_with('.'))
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|n| {
            let bytes = std::fs::read(root.join(dir).join(&n)).ok()?;
            let text = String::from_utf8_lossy(&bytes);
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
            Some((n.strip_suffix(".txt").unwrap_or(&n).to_string(), text))
        })
        .collect()
}

/// `text.split(/\r?\n/)`.
fn split_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let last = lines.len() - 1;
    for l in &mut lines[..last] {
        if l.ends_with('\r') {
            l.pop();
        }
    }
    lines
}

/// The loaded pack.
#[derive(Debug, Default)]
pub struct QuestPack {
    /// Every table and list by base name, in load order.
    tables: Vec<(String, String)>,
    /// Quest source lines by name.
    quests: HashMap<String, Vec<String>>,
    /// DFU's patched quests as shipped, patched as they are read.
    patchable: HashMap<String, String>,
    /// The patched quests that already warned.
    warned: Mutex<HashSet<String>>,
}

impl QuestPack {
    /// `loadQuestPack()`: every table and quest source under `root` (the repo's root).
    pub fn load(root: &Path) -> QuestPack {
        let mut pack = QuestPack::default();
        for (name, text) in read_folder(root, TABLE_DIR) {
            pack.set_table(name, text);
        }
        for (name, text) in read_folder(root, QUEST_DIR) {
            if quest_patches(&name, "").is_some() {
                pack.patchable.insert(name.clone(), text.clone());
            }
            pack.quests.insert(name, split_lines(&text));
        }
        for dir in MOD_QUEST_DIRS {
            for (name, text) in read_folder(root, dir) {
                let mut patched = text;
                if dir == FORAGING_DIR {
                    match apply_forage_fix(&name, &patched) {
                        Ok(t) => patched = t,
                        Err(e) => eprintln!("[questData] {e} - loaded as shipped"),
                    }
                }
                if name.starts_with("QuestList-") {
                    pack.set_table(name, patched);
                } else {
                    pack.patchable.remove(&name);
                    pack.quests.insert(name, split_lines(&patched));
                }
            }
        }
        pack
    }

    /// `tables.set(name, text)`: a name keeps its first place, its text is the last.
    fn set_table(&mut self, name: String, text: String) {
        match self.tables.iter_mut().find(|(n, _)| *n == name) {
            Some(slot) => slot.1 = text,
            None => self.tables.push((name, text)),
        }
    }

    /// Every table and list as (base name, text), in load order.
    pub fn tables(&self) -> &[(String, String)] {
        &self.tables
    }

    /// The quest system's tables (`loadQuestTables`).
    pub fn quest_tables(&self) -> QResult<QuestTables> {
        QuestTables::from_sources(self.tables.iter().map(|(n, t)| (n.as_str(), t.as_str())))
    }

    /// `readListTable(name)`: `QuestList-<name>.txt`.
    pub fn read_list_table(&self, name: &str) -> Option<&str> {
        let want = format!("QuestList-{name}");
        self.tables.iter().find(|(n, _)| *n == want).map(|(_, t)| t.as_str())
    }

    /// Every quest name, sorted.
    pub fn quest_names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.quests.keys().map(String::as_str).collect();
        v.sort_unstable();
        v
    }

    /// `questCount`.
    pub fn quest_count(&self) -> usize {
        self.quests.len()
    }

    /// `patchedLines(name, text)`: DFU's text with the port's patches (`sham_trail` the possessed child's entry in the
    /// player's language), or None where a patch no longer finds its text (it warns once).
    fn patched_lines(&self, name: &str, text: &str, sham_trail: &str) -> Option<Vec<String>> {
        match apply_quest_patches(name, text, sham_trail) {
            Ok(t) => Some(split_lines(&t)),
            Err(e) => {
                let mut warned = self.warned.lock().unwrap_or_else(|p| p.into_inner());
                if warned.insert(name.to_string()) {
                    eprintln!("[questData] {e} - loaded as shipped");
                }
                None
            }
        }
    }

    /// `getQuestSourceLines(name, questlines)`: a quest's source lines, with a flagship quest's branch patched in
    /// while `questlines` is on; None for no such quest. `sham_trail`: as [`apply_quest_patches`] reads it.
    pub fn get_quest_source_lines(&self, name: &str, questlines: bool, sham_trail: &str) -> Option<Vec<String>> {
        let lines = self
            .patchable
            .get(name)
            .and_then(|t| self.patched_lines(name, t, sham_trail))
            .or_else(|| self.quests.get(name).cloned())?;
        Some(questline_lines(name, lines, questlines))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_as_the_js() {
        assert_eq!(split_lines("a\r\nb\n\nc\r"), vec!["a", "b", "", "c\r"]);
        assert_eq!(split_lines(""), vec![""]);
    }

    #[test]
    fn a_missing_root_is_an_empty_pack() {
        let pack = QuestPack::load(Path::new("/nonexistent-dfo-root"));
        assert_eq!(pack.quest_count(), 0);
        assert!(pack.get_quest_source_lines("_BRISIEN", true, "").is_none());
        assert!(pack.read_list_table("DFU").is_none());
    }

    #[test]
    fn a_mod_quest_overrides_and_lists_join_the_tables() {
        let root = std::env::temp_dir().join(format!("dfo-quest-pack-{}", std::process::id()));
        let put = |dir: &str, name: &str, text: &str| {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join(name), text).unwrap();
        };
        put(QUEST_DIR, "A0C00Y10.txt", "\u{feff}x _inn_ in ___giver_ in six hours.\r\ny");
        put(QUEST_DIR, "M0B11Y18.txt", "no patch text here");
        put(QUEST_DIR, ".hidden.txt", "skipped");
        put(QUEST_DIR, "notes.md", "skipped");
        put(MOD_QUEST_DIRS[0], "M0B11Y18.txt", "the mod's own");
        put(MOD_QUEST_DIRS[0], "QuestList-Mine.txt", "list");
        put(FORAGING_DIR, "QuestList-ForagingQuests.txt", "a, Commoner, b, Commoner, c, Noble, d, Noble, e");
        put(FORAGING_DIR, "FetchWood01.txt", "unpatchable");
        let pack = QuestPack::load(&root);
        assert_eq!(pack.quest_count(), 3);
        assert_eq!(
            pack.get_quest_source_lines("A0C00Y10", false, "").unwrap(),
            vec!["x _inn_ in ___inn_ in six hours.", "y"]
        );
        assert_eq!(pack.get_quest_source_lines("M0B11Y18", false, "").unwrap(), vec!["the mod's own"]);
        assert_eq!(pack.get_quest_source_lines("FetchWood01", false, "").unwrap(), vec!["unpatchable"]);
        assert_eq!(pack.read_list_table("Mine"), Some("list"));
        assert_eq!(
            pack.read_list_table("ForagingQuests"),
            Some("a, Commoners, b, Commoners, c, Nobility, d, Nobility, e")
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
