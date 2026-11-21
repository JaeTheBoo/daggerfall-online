//! The start menu's hand-off: src/scenes/menu.js `runMenu` (what a press on src/ui/startWindow.js's buttons leads to:
//! the save window, the classic picker, a new game), `collectClassicSaveFiles` (the SAVE0-SAVE5 walk over picked
//! files), and src/main.js's boot-params law (the menu's action into the boot's URL, set on its own action and deleted
//! on any other). The window's rects and `hitNative` are ported in dfo-ui `menu` (`START_BUTTONS`,
//! `StartWindow::click`); the save window in dfo-ui-social `save`; the classic list in dfo-app `load_classic`.
//!
//! Departure (named): Exit quits the application here, as DaggerfallStartWindow.cs:60 does. The browser build cannot
//! close its tab, so it says "exit is not available in a browser" and stays on the menu.

use dfo_ui::menu::StartAction;

/// The status line the menu says when it comes up, and again after a load comes back with nothing.
pub const MAIN_MENU_STATUS: &str = "main menu";
/// Said as the save window opens.
pub const LOAD_GAME_STATUS: &str = "load game";
/// Said as the classic picker opens.
pub const CLASSIC_SAVES_STATUS: &str = "classic saves";
/// The browser's Exit line (see the module's departure).
pub const NO_EXIT_STATUS: &str = "exit is not available in a browser";

/// What the menu resolves to: the boot reads it (`boot_params`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuAction {
    NewGame,
    /// A Load: the slot the save window picked (None: the boot loads the most recent).
    Load(Option<String>),
    /// A classic save opened and handed to the world (setPendingClassicSave).
    ClassicLoad,
}

/// The menu's next step after a press or a window's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuStep {
    /// The press missed every button: consumed, nothing happens.
    Nothing,
    /// Back on the menu, saying this line.
    Stay(&'static str),
    /// Open the save window in Load mode, the most recent character shown (StartWindow.cs:89).
    SaveWindow,
    /// Open the classic picker (the save window's no-saves arm, StartWindow.cs:328-332, or its Classic button).
    Classic,
    /// The menu is done.
    Resolve(MenuAction),
    /// Quit the application (Exit).
    Quit,
}

impl MenuStep {
    /// The status line this step says, if any.
    pub fn status(&self) -> Option<&'static str> {
        match self {
            MenuStep::Stay(s) => Some(s),
            MenuStep::SaveWindow => Some(LOAD_GAME_STATUS),
            MenuStep::Classic => Some(CLASSIC_SAVES_STATUS),
            _ => None,
        }
    }
}

/// A press on the start window: `hit` the button under it (None: missed), `has_saved` whether a save this build can
/// restore stands (menu.js hasSavedGame, saveSlots.js mostRecentRestorable).
pub fn press(hit: Option<StartAction>, has_saved: bool) -> MenuStep {
    match hit {
        None => MenuStep::Nothing,
        Some(StartAction::Load) if has_saved => MenuStep::SaveWindow,
        Some(StartAction::Load) => MenuStep::Classic,
        Some(StartAction::NewGame) => MenuStep::Resolve(MenuAction::NewGame),
        Some(StartAction::Exit) => MenuStep::Quit,
    }
}

/// How the save window ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveWindowEnd {
    /// A slot's key was loaded.
    Key(String),
    /// The Classic button.
    Classic,
    /// Back, or no window could stand (no font): the menu again.
    Back,
}

/// `runSaveLoadWindow`'s answer, as the menu takes it.
pub fn save_window_done(end: SaveWindowEnd) -> MenuStep {
    match end {
        SaveWindowEnd::Key(k) => MenuStep::Resolve(MenuAction::Load(Some(k))),
        SaveWindowEnd::Classic => MenuStep::Classic,
        SaveWindowEnd::Back => MenuStep::Stay(MAIN_MENU_STATUS),
    }
}

/// `runClassicLoad`'s answer, as the menu takes it: a save opened, or the menu again (cancel, none readable, none
/// that would open).
pub fn classic_done(loaded: bool) -> MenuStep {
    if loaded {
        MenuStep::Resolve(MenuAction::ClassicLoad)
    } else {
        MenuStep::Stay(MAIN_MENU_STATUS)
    }
}

/// The seven files a classic save directory carries (SaveGames' own set).
pub const CLASSIC_SAVE_FILES: [&str; 7] =
    ["SAVETREE.DAT", "SAVEVARS.DAT", "IMAGE.RAW", "SAVENAME.TXT", "MAPSAVE.SAV", "RUMOR.DAT", "BIO.DAT"];

/// `classicSaveSlot`: a picked path's SAVE# slot and file (upper-cased), or None: a SAVE0-SAVE5 segment (at the start
/// or after a `/`), then one of the seven names, at the path's end.
pub fn classic_save_slot(path: &str) -> Option<(u8, String)> {
    let up = path.to_uppercase();
    let parts: Vec<&str> = up.split('/').collect();
    let [.., dir, name] = parts.as_slice() else { return None };
    let slot =
        dir.strip_prefix("SAVE").filter(|d| d.len() == 1).and_then(|d| d.parse::<u8>().ok()).filter(|&d| d <= 5)?;
    CLASSIC_SAVE_FILES.contains(name).then(|| (slot, name.to_string()))
}

/// `collectClassicSaveFiles`: the picked paths by slot, each slot's files by name (the index of the path picked; a
/// name picked again keeps its first place and takes the later path), the slots ascending.
pub fn collect_classic_save_files<'a>(paths: impl IntoIterator<Item = &'a str>) -> Vec<(u8, Vec<(String, usize)>)> {
    let mut out: Vec<(u8, Vec<(String, usize)>)> = Vec::new();
    for (i, p) in paths.into_iter().enumerate() {
        let Some((slot, name)) = classic_save_slot(p) else { continue };
        let at = match out.iter().position(|(s, _)| *s == slot) {
            Some(at) => at,
            None => {
                out.push((slot, Vec::new()));
                out.len() - 1
            }
        };
        let files = &mut out[at].1;
        match files.iter_mut().find(|(n, _)| *n == name) {
            Some(f) => f.1 = i,
            None => files.push((name, i)),
        }
    }
    out.sort_by_key(|(s, _)| *s);
    out
}

/// URLSearchParams `set`: the first entry of `k` takes `v`, the rest go; appended when there is none.
fn set(params: &mut Vec<(String, String)>, k: &str, v: &str) {
    match params.iter().position(|(n, _)| n == k) {
        Some(at) => {
            params[at].1 = v.into();
            let mut i = at + 1;
            while i < params.len() {
                if params[i].0 == k {
                    params.remove(i);
                } else {
                    i += 1;
                }
            }
        }
        None => params.push((k.into(), v.into())),
    }
}

/// URLSearchParams `delete`: every entry of `k`.
fn delete(params: &mut Vec<(String, String)>, k: &str) {
    params.retain(|(n, _)| n != k);
}

/// src/main.js's boot-params law: `load` (and the picked slot's `loadkey`) on a Load, `classicload` on a classic
/// load, each deleted on any other action; `online` and `start` never ride the menu's door; `classic` always set.
/// `action` None: the menu resolved something else (the boot reads it as a new game).
pub fn boot_params(action: Option<&MenuAction>, params: &mut Vec<(String, String)>) {
    let key = match action {
        Some(MenuAction::Load(k)) => k.as_deref(),
        _ => None,
    };
    match action {
        Some(MenuAction::Load(_)) => set(params, "load", "1"),
        _ => delete(params, "load"),
    }
    delete(params, "online");
    match key {
        Some(k) => set(params, "loadkey", k),
        None => delete(params, "loadkey"),
    }
    match action {
        Some(MenuAction::ClassicLoad) => set(params, "classicload", "1"),
        _ => delete(params, "classicload"),
    }
    delete(params, "start");
    set(params, "classic", "1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_save_window_hands_on() {
        assert_eq!(press(Some(StartAction::Load), true), MenuStep::SaveWindow);
        assert_eq!(
            save_window_done(SaveWindowEnd::Key("s1".into())),
            MenuStep::Resolve(MenuAction::Load(Some("s1".into())))
        );
        assert_eq!(save_window_done(SaveWindowEnd::Classic), MenuStep::Classic);
        assert_eq!(save_window_done(SaveWindowEnd::Back).status(), Some(MAIN_MENU_STATUS));
        assert_eq!(MenuStep::SaveWindow.status(), Some(LOAD_GAME_STATUS));
    }
}
