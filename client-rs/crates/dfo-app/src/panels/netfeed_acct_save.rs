//! The save window online (pkg-panels-acct): src/scenes/dungeonContext.js `quickSave` sends a realm character's save
//! to the service (realmSaves.js checkpoint), so the window lists the one save the realm keeps, saved when its last
//! checkpoint landed (`savedAt`). Save asks a checkpoint; the slots' Load, Delete and Rename are the page's own store.

use dfo_ui::hud::Art;
use dfo_ui_social::save::{SaveInfo, SaveRow, SaveState};

/// The realm's one save of the character.
pub struct RealmSave {
    pub name: String,
    /// When the last checkpoint landed (unix ms), 0 for none yet.
    pub saved_at: f64,
}

impl SaveState for RealmSave {
    fn player_name(&self) -> String {
        self.name.clone()
    }
    fn most_recent_character(&self) -> Option<String> {
        Some(self.name.clone())
    }
    fn saves(&self, character: &str) -> Vec<SaveRow> {
        if character != self.name || self.saved_at <= 0.0 {
            return Vec::new();
        }
        vec![SaveRow { key: 0, name: "Realm save".into(), real_time: self.saved_at }]
    }
    fn characters(&self) -> Vec<String> {
        vec![self.name.clone()]
    }
    fn info(&self, key: i64) -> Option<SaveInfo> {
        (key == 0 && self.saved_at > 0.0).then(SaveInfo::default)
    }
    fn screenshot(&self, _key: i64) -> Option<Art> {
        None
    }
    fn has_classic(&self) -> bool {
        false
    }
}

/// The words a save-window press says online, or None for Save (a checkpoint).
pub fn press_said(verb: &str) -> Option<&'static str> {
    match verb {
        "Save" => None,
        _ => Some("Online, the realm keeps one save for each character."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_realm_save_is_one_row_once_landed() {
        let mut s = RealmSave { name: "Ana".into(), saved_at: 0.0 };
        assert!(s.saves("Ana").is_empty());
        s.saved_at = 5.0;
        assert_eq!(s.saves("Ana").len(), 1);
        assert!(s.saves("Bo").is_empty());
        assert_eq!(press_said("Save"), None);
        assert!(press_said("Load").is_some());
    }
}
