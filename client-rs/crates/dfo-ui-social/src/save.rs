//! The save and load window, ported from `src/ui/saveWindow.js` (DFU's DaggerfallUnitySaveGameWindow): coloured
//! panels, not classic art, at the C#'s own rects. Save mode types a name (a matching row selects itself) and asks
//! before an overwrite; load mode is read-only, autoselects the newest save, defers the load two frames behind
//! "Please wait..." and offers the Classic window and Switch Char. Rename and Delete want a selection.
//!
//! The slots are the store's ([`SaveState`]); every act is a [`SaveRequest`] for the caller to carry out, and the
//! caller hands fresh rows on the next frame. Departures: the rename box is drawn as one parchment row with the
//! typed text in place of DFU's input box; the worn UI pack's panel pictures are not drawn; no click sound.

use dfo_ui::hud::Art;
use dfo_ui::msgbox::{layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use dfo_ui::native::{draw_img_crop, draw_rect, native_metrics, Metrics};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::{clip_quad, Quads};

use crate::chargen_art::{draw_box_records, BUTTON_DELETE, SELECTED_TEXT};

/// The main panel, centred on the 320x200 screen; every other rect is panel-relative.
pub const MAIN_PANEL: [f64; 4] = [20.0, 15.0, 280.0, 170.0];
pub const NAME_PANEL: [f64; 4] = [4.0, 12.0, 272.0, 9.0];
pub const SAVES_PANEL: [f64; 4] = [4.0, 25.0, 100.0, 141.0];
pub const SAVES_LIST: [f64; 4] = [6.0, 27.0, 91.0, 129.0];
pub const SCROLLER: [f64; 4] = [98.0, 27.0, 5.0, 129.0];
pub const GO: [f64; 4] = [108.0, 150.0, 40.0, 16.0];
pub const SWITCH_CLASSIC: [f64; 4] = [172.0, 150.0, 40.0, 16.0];
pub const CANCEL: [f64; 4] = [236.0, 150.0, 40.0, 16.0];
pub const SCREENSHOT: [f64; 4] = [108.0, 25.0, 168.0, 95.0];
pub const INFO_PANEL: [f64; 4] = [108.0, 122.0, 168.0, 26.0];
pub const RENAME: [f64; 4] = [6.0, 157.0, 48.0, 8.0];
pub const DELETE: [f64; 4] = [55.0, 157.0, 48.0, 8.0];
pub const SWITCH_CHAR: [f64; 4] = [216.0, 2.0, 60.0, 8.0];
pub const LIST_ROWS: usize = 16;
pub const NAME_MAX_CHARS: usize = 26;
pub const RENAME_MAX_CHARS: usize = 31;
pub const LOADING_FRAMES: u32 = 2;
const ROW_H: f64 = 8.0;
const DOUBLE_CLICK_MS: f64 = 400.0;

pub const MAIN: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
pub const NAME_BG: [f64; 4] = [0.2, 0.2, 0.2, 1.0];
pub const SAVE_BG: [f64; 4] = [0.0, 0.5, 0.0, 0.4];
pub const CANCEL_BG: [f64; 4] = [0.7, 0.0, 0.0, 0.4];
pub const LIST_BG: [f64; 4] = [0.1, 0.1, 0.1, 0.4];
pub const LIST_TEXT: [f64; 4] = [0.8, 0.8, 0.8, 1.0];
pub const FOLDER: [f64; 4] = [0.7, 0.7, 0.7, 0.5];
pub const CLASSIC_BG: [f64; 4] = [0.2, 0.2, 0.0, 1.0];
const OUTLINE: [f64; 4] = [1.0, 1.0, 1.0, 0.35];

/// The window's words (DFU's Internal_Strings).
pub mod text {
    pub const SAVE_PROMPT: &str = "Save Game";
    pub const LOAD_PROMPT: &str = "Load Game";
    pub const NO_SAVES_FOUND: &str = "No saves found. Load a Classic save?";
    pub const ENTER_SAVE_NAME: &str = "Enter save name";
    pub const SELECT_SAVE_NAME: &str = "Select a save";
    pub const SAVE_BUTTON: &str = "Save";
    pub const LOAD_BUTTON: &str = "Load";
    pub const CLASSIC_SAVE: &str = "Classic";
    pub const CANCEL: &str = "Cancel";
    pub const RENAME_SAVE: &str = "Rename";
    pub const DELETE_SAVE: &str = "Delete";
    pub const SWITCH_CHAR: &str = "Switch Char";
    pub const LOADING: &str = "Please wait...";
    pub const CONFIRM_OVERWRITE: &str = "Overwrite this save?";
    pub const CONFIRM_DELETE: &str = "Are you sure you want to delete save?";
    pub const MUST_ENTER_NAME: &str = "You must enter a save name.";
    pub const MUST_SELECT_NAME: &str = "You must select a save name.";
}

/// `saveLoadPromptFormat`: "{0} for '{1}'".
pub fn save_load_prompt(prompt: &str, character: &str) -> String {
    format!("{prompt} for '{character}'")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveMode {
    Save,
    Load,
}

/// One slot of a character: its store key, its name and when it was saved (unix ms; the list is newest first).
#[derive(Debug, Clone, PartialEq)]
pub struct SaveRow {
    pub key: i64,
    pub name: String,
    pub real_time: f64,
}

/// The selected slot's info panel: the save version, and the real and game times already in words.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaveInfo {
    pub version: i32,
    pub real_time: String,
    pub game_time: String,
}

/// The slot store's reads.
pub trait SaveState {
    /// The live character, whose saves the window opens on.
    fn player_name(&self) -> String;
    /// The newest save's character (load from the start window shows that one).
    fn most_recent_character(&self) -> Option<String>;
    fn saves(&self, character: &str) -> Vec<SaveRow>;
    /// Every character that has a save (Switch Char lists them alphabetically).
    fn characters(&self) -> Vec<String>;
    fn info(&self, key: i64) -> Option<SaveInfo>;
    fn screenshot(&self, key: i64) -> Option<Art>;
    /// Whether the classic save window can be opened from here.
    fn has_classic(&self) -> bool;
}

/// What the window asks the store or the host to do.
#[derive(Debug, Clone, PartialEq)]
pub enum SaveRequest {
    None,
    /// Cancel: back to where the window came from.
    Close,
    /// Save as this name, then back to the HUD (an existing name was already confirmed).
    Save(String),
    /// Load this slot, then back to the HUD.
    Load(i64),
    Delete(i64),
    Rename {
        key: i64,
        to: String,
    },
    SwitchClassic,
}

#[derive(Debug, Clone, PartialEq)]
enum Top {
    Overwrite,
    Delete,
    Note(&'static str),
    Rename(String),
    CharPicker(Vec<String>),
}

pub struct SaveWindow {
    pub mode: SaveMode,
    pub character: String,
    pub name: String,
    pub selected: Option<usize>,
    pub scroll: usize,
    loading: Option<(u32, i64)>,
    top: Option<Top>,
    box_layout: Option<BoxLayout>,
    last_click: (f64, usize),
}

impl SaveWindow {
    /// `new SaveWindow(mode, hooks, { displayMostRecentChar })`: load mode autoselects the newest save.
    pub fn new(mode: SaveMode, s: &dyn SaveState, most_recent_character: bool) -> SaveWindow {
        let mut character = s.player_name();
        if mode == SaveMode::Load && most_recent_character {
            character = s.most_recent_character().unwrap_or(character);
        }
        let mut w = SaveWindow {
            mode,
            character,
            name: String::new(),
            selected: None,
            scroll: 0,
            loading: None,
            top: None,
            box_layout: None,
            last_click: (f64::NEG_INFINITY, usize::MAX),
        };
        if mode == SaveMode::Load && !w.rows(s).is_empty() {
            w.select(s, 0);
        }
        w
    }

    /// The character's saves, newest first.
    pub fn rows(&self, s: &dyn SaveState) -> Vec<SaveRow> {
        let mut rows = s.saves(&self.character);
        dfo_js::sort_by(&mut rows, |a, b| b.real_time - a.real_time);
        rows
    }

    fn select(&mut self, s: &dyn SaveState, i: usize) {
        self.selected = Some(i);
        if let Some(r) = self.rows(s).get(i) {
            self.name = r.name.clone();
        }
    }

    /// The selected slot by the (character, name) identity, never the row index alone.
    fn selected_key(&self, s: &dyn SaveState) -> Option<i64> {
        self.rows(s).into_iter().find(|r| r.name == self.name).map(|r| r.key)
    }

    fn info_shown(&self) -> bool {
        !self.name.is_empty() && self.selected.is_some()
    }

    /// `_go`: save (asking before an overwrite) or start the deferred load.
    fn go(&mut self, s: &dyn SaveState) -> SaveRequest {
        if self.loading.is_some() {
            return SaveRequest::None;
        }
        if self.name.is_empty() {
            let note = if self.mode == SaveMode::Save { text::MUST_ENTER_NAME } else { text::MUST_SELECT_NAME };
            self.top = Some(Top::Note(note));
            return SaveRequest::None;
        }
        match (self.mode, self.selected_key(s)) {
            (SaveMode::Save, Some(_)) => {
                self.top = Some(Top::Overwrite);
                SaveRequest::None
            }
            (SaveMode::Save, None) => SaveRequest::Save(self.name.clone()),
            (SaveMode::Load, Some(key)) => {
                self.loading = Some((LOADING_FRAMES, key));
                SaveRequest::None
            }
            (SaveMode::Load, None) => SaveRequest::None,
        }
    }

    /// `update`: called once a frame; answers the load when the defer runs out.
    pub fn tick(&mut self) -> SaveRequest {
        match self.loading {
            Some((1, key)) => {
                self.loading = None;
                SaveRequest::Load(key)
            }
            Some((n, key)) => {
                self.loading = Some((n - 1, key));
                SaveRequest::None
            }
            None => SaveRequest::None,
        }
    }

    /// `_onType`: a typed name that matches a row (ignoring case) selects it; a miss deselects.
    fn on_type(&mut self, s: &dyn SaveState, text: String) {
        self.name = text;
        let lower = self.name.to_lowercase();
        match self.rows(s).iter().position(|r| r.name.to_lowercase() == lower) {
            Some(i) => self.select(s, i),
            None => self.selected = None,
        }
    }

    /// The window's keys; `ch` is the typed character, if any.
    pub fn key_down(&mut self, s: &dyn SaveState, code: &str, ch: Option<char>) -> SaveRequest {
        if let Some(Top::Rename(buf)) = &mut self.top {
            match code {
                "Escape" => self.top = None,
                "Enter" | "NumpadEnter" => return self.commit_rename(s),
                "Backspace" => {
                    buf.pop();
                }
                _ => {
                    if let Some(c) = ch.filter(|c| !c.is_control()) {
                        if buf.chars().count() < RENAME_MAX_CHARS {
                            buf.push(c);
                        }
                    }
                }
            }
            return SaveRequest::None;
        }
        if self.top.is_some() {
            if code == "Escape" {
                self.top = None;
            }
            return SaveRequest::None;
        }
        match code {
            "Enter" | "NumpadEnter" => return self.go(s),
            "Escape" => return SaveRequest::Close,
            _ => {}
        }
        if self.mode == SaveMode::Save {
            if code == "Backspace" {
                let mut t = self.name.clone();
                t.pop();
                self.on_type(s, t);
            } else if let Some(c) = ch.filter(|c| !c.is_control()) {
                if self.name.chars().count() < NAME_MAX_CHARS {
                    self.on_type(s, format!("{}{c}", self.name));
                }
            }
        }
        SaveRequest::None
    }

    fn commit_rename(&mut self, s: &dyn SaveState) -> SaveRequest {
        let Some(Top::Rename(to)) = self.top.take() else { return SaveRequest::None };
        match self.selected_key(s) {
            Some(key) if !to.is_empty() && to != self.name => {
                self.name = to.clone();
                SaveRequest::Rename { key, to }
            }
            _ => SaveRequest::None,
        }
    }

    /// The wheel: one row a notch, clamped.
    pub fn wheel(&mut self, s: &dyn SaveState, dir: i32) {
        if self.top.is_some() {
            return;
        }
        let max = self.rows(s).len().saturating_sub(LIST_ROWS);
        self.scroll = (self.scroll as i64 + dir.signum() as i64).clamp(0, max as i64) as usize;
    }

    /// A press at virtual `(vx, vy)`; `now_ms` times the double click that loads or saves a row.
    pub fn click(&mut self, s: &dyn SaveState, vx: f64, vy: f64, now_ms: f64) -> SaveRequest {
        match self.top.take() {
            Some(Top::Overwrite) => {
                match self.box_layout.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                    Some(MbButton::Yes) => return SaveRequest::Save(self.name.clone()),
                    Some(_) => {}
                    None => self.top = Some(Top::Overwrite),
                }
                return SaveRequest::None;
            }
            Some(Top::Delete) => {
                match self.box_layout.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                    // laid out as Yes/No, drawn as Delete/Cancel
                    Some(MbButton::Yes) => {
                        let key = self.selected_key(s);
                        (self.name, self.selected) = (String::new(), None);
                        return key.map_or(SaveRequest::None, SaveRequest::Delete);
                    }
                    Some(_) => {}
                    None => self.top = Some(Top::Delete),
                }
                return SaveRequest::None;
            }
            Some(Top::Rename(buf)) => {
                self.top = Some(Top::Rename(buf));
                return SaveRequest::None;
            }
            Some(Top::CharPicker(names)) => {
                let row = ((vy - 40.0) / 10.0).floor();
                if row >= 0.0 && (row as usize) < names.len() && (90.0..230.0).contains(&vx) {
                    self.character = names[row as usize].clone();
                    (self.name, self.selected, self.scroll) = (String::new(), None, 0);
                }
                return SaveRequest::None;
            }
            Some(Top::Note(_)) => return SaveRequest::None,
            None => {}
        }
        let (px, py) = (vx - MAIN_PANEL[0], vy - MAIN_PANEL[1]);
        let inr = |r: [f64; 4]| px >= r[0] && py >= r[1] && px < r[0] + r[2] && py < r[1] + r[3];
        let rows = self.rows(s);
        if inr(SAVES_LIST) {
            let i = self.scroll + ((py - SAVES_LIST[1]) / ROW_H).floor() as usize;
            if i < rows.len() {
                let double = self.last_click.1 == i && now_ms - self.last_click.0 < DOUBLE_CLICK_MS;
                self.last_click = (now_ms, i);
                self.select(s, i);
                if double {
                    return self.go(s);
                }
            }
            return SaveRequest::None;
        }
        if inr(SCROLLER) && rows.len() > LIST_ROWS {
            // the trough pages by the rows shown
            let frac = (py - SCROLLER[1]) / SCROLLER[3];
            let max = rows.len() - LIST_ROWS;
            let thumb_at = self.scroll as f64 / max as f64;
            let next = self.scroll as i64 + if frac < thumb_at { -(LIST_ROWS as i64) } else { LIST_ROWS as i64 };
            self.scroll = next.clamp(0, max as i64) as usize;
            return SaveRequest::None;
        }
        if inr(GO) {
            return self.go(s);
        }
        if inr(CANCEL) {
            return SaveRequest::Close;
        }
        if inr(SWITCH_CLASSIC) && self.mode == SaveMode::Load && s.has_classic() {
            return SaveRequest::SwitchClassic;
        }
        if inr(RENAME) && self.selected.is_some() {
            self.top = Some(Top::Rename(self.name.clone()));
        } else if inr(DELETE) && self.selected.is_some() {
            self.top = Some(Top::Delete);
        } else if inr(SWITCH_CHAR) && self.mode == SaveMode::Load {
            let mut names = s.characters();
            names.sort();
            if !names.is_empty() {
                self.top = Some(Top::CharPicker(names));
            }
        }
        SaveRequest::None
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn SaveState,
        boxes: &MsgBoxArt,
        width: f64,
        height: f64,
        font: &Font,
    ) {
        let m = native_metrics(width, height);
        let [mx, my, mw, mh] = MAIN_PANEL;
        let at = |r: [f64; 4]| [mx + r[0], my + r[1], r[2], r[3]];
        panel(out, m, [mx, my, mw, mh], MAIN, true);
        let rows = self.rows(s);
        let no_saves = self.mode == SaveMode::Load && s.most_recent_character().is_none();
        let prompt = if no_saves {
            text::NO_SAVES_FOUND.to_string()
        } else {
            let p = if self.mode == SaveMode::Save { text::SAVE_PROMPT } else { text::LOAD_PROMPT };
            save_load_prompt(p, &self.character)
        };
        let flat = |color| Label { color, shadow_offset: 0.0, ..Label::default() };
        shadow_text(out, font, &prompt, m, mx + 4.0, my + 4.0, Label { shadow_offset: 0.0, ..Label::default() });

        panel(out, m, at(NAME_PANEL), NAME_BG, true);
        let (nx, ny) = (mx + NAME_PANEL[0] + 2.0, my + NAME_PANEL[1] + 1.0);
        if self.name.is_empty() {
            let hint = if self.mode == SaveMode::Save { text::ENTER_SAVE_NAME } else { text::SELECT_SAVE_NAME };
            shadow_text(out, font, hint, m, nx, ny, Label { color: FOLDER, ..Label::default() });
        } else {
            shadow_text(out, font, &self.name, m, nx, ny, Label::default());
        }
        if self.mode == SaveMode::Save {
            shadow_text(out, font, "_", m, nx + measure_text(&font.fnt, &self.name), ny, Label::default());
        }

        panel(out, m, at(SAVES_PANEL), MAIN, true);
        panel(out, m, at(SAVES_LIST), LIST_BG, false);
        // the ListBox clips its labels to its own rect, so a long name stops at the scroller
        let mut names = Quads::new();
        for (i, r) in rows.iter().enumerate().skip(self.scroll).take(LIST_ROWS) {
            let y = my + SAVES_LIST[1] + (i - self.scroll) as f64 * ROW_H;
            let color = if self.selected == Some(i) { SELECTED_TEXT } else { LIST_TEXT };
            shadow_text(&mut names, font, &r.name, m, mx + SAVES_LIST[0] + 1.0, y + 1.0, flat(color));
        }
        let [lx, ly, lw, lh] = at(SAVES_LIST);
        let clip = [m.ox + lx * m.s, m.oy + ly * m.s, lw * m.s, lh * m.s];
        out.extend(names.into_iter().filter_map(|q| clip_quad(q, clip)));
        if rows.len() > LIST_ROWS {
            panel(out, m, at(SCROLLER), NAME_BG, false);
            let max = (rows.len() - LIST_ROWS) as f64;
            let h = (SCROLLER[3] * LIST_ROWS as f64 / rows.len() as f64).floor().max(6.0);
            let y = ((SCROLLER[3] - h) * self.scroll as f64 / max).floor();
            draw_rect(out, m, mx + SCROLLER[0], my + SCROLLER[1] + y, SCROLLER[2], h, [0.6, 0.6, 0.6, 1.0]);
        }

        let shot = at(SCREENSHOT);
        panel(out, m, shot, LIST_BG, true);
        let key = if self.info_shown() { self.selected_key(s) } else { None };
        if let Some(key) = key {
            if let Some(a) = s.screenshot(key) {
                draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], shot);
            }
            if let Some(info) = s.info(key) {
                let l = Label { color: FOLDER, ..Label::default() };
                shadow_text(out, font, &format!("V{}", info.version), m, shot[0] + 1.0, shot[1] + 1.0, l);
                let folder = format!("SAVE{key}");
                let fx = shot[0] + shot[2] - 1.0 - measure_text(&font.fnt, &folder);
                shadow_text(out, font, &folder, m, fx, shot[1] + 1.0, l);
                let c = Label { center_in: Some(INFO_PANEL[2]), shadow_offset: 0.0, ..Label::default() };
                let [ix, iy, ..] = at(INFO_PANEL);
                shadow_text(out, font, &info.real_time, m, ix, iy, c);
                shadow_text(out, font, &info.game_time, m, ix, iy + 9.0, c);
            }
        }

        let has = self.info_shown();
        let button = |out: &mut Quads, r: [f64; 4], label: &str, color, dim: bool, outline: bool| {
            let r = at(r);
            panel(out, m, r, color, outline);
            let l = Label {
                center_in: Some(r[2]),
                color: if dim { FOLDER } else { Label::default().color },
                ..Label::default()
            };
            shadow_text(out, font, label, m, r[0], r[1] + ((r[3] - 7.0) / 2.0).floor(), l);
        };
        let go = if self.mode == SaveMode::Save { text::SAVE_BUTTON } else { text::LOAD_BUTTON };
        button(out, GO, go, SAVE_BG, false, true);
        if self.mode == SaveMode::Load {
            button(out, SWITCH_CLASSIC, text::CLASSIC_SAVE, CLASSIC_BG, !s.has_classic(), true);
        }
        button(out, CANCEL, text::CANCEL, CANCEL_BG, false, true);
        button(out, RENAME, text::RENAME_SAVE, if has { SAVE_BG } else { NAME_BG }, !has, false);
        button(out, DELETE, text::DELETE_SAVE, if has { CANCEL_BG } else { NAME_BG }, !has, false);
        if self.mode == SaveMode::Load && !s.characters().is_empty() {
            button(out, SWITCH_CHAR, text::SWITCH_CHAR, SAVE_BG, false, false);
        }

        if self.loading.is_some() {
            let lw = measure_text(&font.fnt, text::LOADING);
            let (lx, ly) = (mx + ((mw - lw) / 2.0).floor(), my + ((mh - 9.0) / 2.0).floor());
            draw_rect(out, m, lx - 1.0, ly - 1.0, lw + 2.0, 11.0, [0.5, 0.5, 0.5, 1.0]);
            shadow_text(out, font, text::LOADING, m, lx, ly, Label { color: [1.0; 4], ..Label::default() });
        }

        self.box_layout = None;
        let plain_box = |rows: Vec<&str>, buttons: &[MbButton]| {
            layout_message_box(
                font,
                rows.into_iter().map(|t| BoxRow { text: t.into(), ..BoxRow::default() }).collect(),
                buttons,
            )
        };
        match &self.top {
            Some(Top::Overwrite) => {
                let b = plain_box(vec![text::CONFIRM_OVERWRITE, ""], &[MbButton::Yes, MbButton::No]);
                draw_box_records(out, boxes, m, font, &b, &[MbButton::Yes as usize, MbButton::No as usize]);
                self.box_layout = Some(b);
            }
            Some(Top::Delete) => {
                let b = plain_box(vec![text::CONFIRM_DELETE, ""], &[MbButton::Yes, MbButton::No]);
                draw_box_records(out, boxes, m, font, &b, &[BUTTON_DELETE, MbButton::Cancel as usize]);
                self.box_layout = Some(b);
            }
            Some(Top::Note(note)) => draw_box_records(out, boxes, m, font, &plain_box(vec![note], &[]), &[]),
            Some(Top::Rename(buf)) => {
                let row = format!("{}: {buf}_", text::ENTER_SAVE_NAME);
                draw_box_records(out, boxes, m, font, &plain_box(vec![&row], &[]), &[]);
            }
            Some(Top::CharPicker(names)) => {
                draw_rect(out, m, 90.0, 36.0, 140.0, names.len() as f64 * 10.0 + 8.0, MAIN);
                for (i, n) in names.iter().enumerate() {
                    let color = if *n == self.character { Label::default().color } else { LIST_TEXT };
                    let l = Label { center_in: Some(140.0), color, ..Label::default() };
                    shadow_text(out, font, n, m, 90.0, 40.0 + i as f64 * 10.0, l);
                }
            }
            None => {}
        }
    }
}

/// A coloured panel, with the one-pixel white outline DFU's go, classic and cancel buttons and the panels carry.
fn panel(out: &mut Quads, m: Metrics, [x, y, w, h]: [f64; 4], color: [f64; 4], outline: bool) {
    draw_rect(out, m, x, y, w, h, color);
    if outline {
        draw_rect(out, m, x - 1.0, y - 1.0, w + 2.0, 1.0, OUTLINE);
        draw_rect(out, m, x - 1.0, y + h, w + 2.0, 1.0, OUTLINE);
        draw_rect(out, m, x - 1.0, y, 1.0, h, OUTLINE);
        draw_rect(out, m, x + w, y, 1.0, h, OUTLINE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Store(Vec<SaveRow>);
    impl SaveState for Store {
        fn player_name(&self) -> String {
            "Ysolde".into()
        }
        fn most_recent_character(&self) -> Option<String> {
            (!self.0.is_empty()).then(|| "Ysolde".into())
        }
        fn saves(&self, c: &str) -> Vec<SaveRow> {
            if c == "Ysolde" {
                self.0.clone()
            } else {
                vec![]
            }
        }
        fn characters(&self) -> Vec<String> {
            vec!["Zed".into(), "Ysolde".into()]
        }
        fn info(&self, _: i64) -> Option<SaveInfo> {
            None
        }
        fn screenshot(&self, _: i64) -> Option<Art> {
            None
        }
        fn has_classic(&self) -> bool {
            true
        }
    }

    fn store() -> Store {
        let row = |key, name: &str, t| SaveRow { key, name: name.into(), real_time: t };
        Store(vec![row(1, "Old", 10.0), row(2, "New", 20.0)])
    }

    fn v(r: [f64; 4]) -> (f64, f64) {
        (MAIN_PANEL[0] + r[0] + 1.0, MAIN_PANEL[1] + r[1] + 1.0)
    }

    #[test]
    fn load_selects_newest_and_defers() {
        let s = store();
        let mut w = SaveWindow::new(SaveMode::Load, &s, false);
        assert_eq!((w.selected, w.name.as_str()), (Some(0), "New"));
        let (x, y) = v(GO);
        assert_eq!(w.click(&s, x, y, 0.0), SaveRequest::None);
        assert_eq!(w.tick(), SaveRequest::None);
        assert_eq!(w.tick(), SaveRequest::Load(2));
        let (x, y) = v(SWITCH_CHAR);
        w.click(&s, x, y, 0.0);
        assert_eq!(w.top, Some(Top::CharPicker(vec!["Ysolde".into(), "Zed".into()])));
        w.click(&s, 100.0, 51.0, 0.0);
        assert_eq!(w.character, "Zed");
    }

    #[test]
    fn save_types_overwrites_and_renames() {
        let s = store();
        let mut w = SaveWindow::new(SaveMode::Save, &s, false);
        assert_eq!(w.key_down(&s, "Enter", None), SaveRequest::None);
        assert_eq!(w.top, Some(Top::Note(text::MUST_ENTER_NAME)));
        w.key_down(&s, "Escape", None);
        for c in "old".chars() {
            w.key_down(&s, "KeyX", Some(c));
        }
        // a typed match selects the row and takes its own casing
        assert_eq!((w.selected, w.name.as_str()), (Some(1), "Old"));
        w.key_down(&s, "Enter", None);
        assert_eq!(w.top, Some(Top::Overwrite));
        w.key_down(&s, "Escape", None);
        w.key_down(&s, "Backspace", None);
        assert_eq!(w.selected, None);
        w.key_down(&s, "KeyD", Some('d'));
        let (x, y) = v(RENAME);
        w.click(&s, x, y, 0.0);
        assert!(w.top.is_some());
        w.key_down(&s, "KeyA", Some('!'));
        assert_eq!(w.key_down(&s, "Enter", None), SaveRequest::Rename { key: 1, to: "Old!".into() });
        // a double click on a row is go
        let (x, y) = v(SAVES_LIST);
        w.click(&s, x, y, 1000.0);
        w.click(&s, x, y, 1200.0);
        assert_eq!(w.top, Some(Top::Overwrite));
    }
}
