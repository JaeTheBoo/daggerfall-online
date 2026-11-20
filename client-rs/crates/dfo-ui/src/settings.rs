//! The full settings screen: the JS's one map over every option (`src/ui/settings/settingsMap.js`, the tabs Graphics
//! through Mods & files, each a list of sections), drawn with the classic [`page`](crate::page) kit in place of the
//! enhanced skin's DOM screen.
//!
//! The values, their words and their steps are the settings store's ([`SettingsState`]: `formatValue`, `widgetFor`,
//! `blockedReason`); a press answers a [`SettingsIntent`] and the caller writes the store (`stepValue`) and saves.
//! The help pane is the foot line for the selected row.

use crate::page::{Cell, Page, PageHit, PageView, Row, Tone};
use crate::settingsmap::{SettingsTab, CATEGORIES};
use crate::text::Font;
use crate::Quads;

/// How a row's value is shown and moved (`widgetFor`).
#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    /// A switch, on or off.
    Switch(bool),
    /// An enum or a ranged number: the word shown, stepped with `<` and `>`.
    Step(String),
    /// A colour or free text: the value, edited in a box.
    Edit(String),
    /// Not operable here: the readout.
    Blocked(String),
    /// A piece of the screen (a preset, the bindings, a card, a link): opened.
    Open(String),
}

/// The settings store and the registries, read per item.
pub trait SettingsState {
    /// The row's Title Case name (`settingsCopy`'s LABELS, a Features row's name, a card's title).
    fn label(&self, item: &str) -> String;
    fn widget(&self, item: &str) -> Widget;
    /// A row the screen does not show (a Features row owned elsewhere, a mod that is not installed).
    fn shown(&self, _item: &str) -> bool {
        true
    }
    /// The help pane's line for the selected row.
    fn help(&self, _item: &str) -> String {
        String::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SettingsIntent {
    None,
    Close,
    Tab(usize),
    Select(&'static str),
    Toggle(&'static str),
    /// Step a value; `coarse` is the Shift step.
    Step {
        item: &'static str,
        dir: i32,
        coarse: bool,
    },
    Edit(&'static str),
    Open(&'static str),
}

#[derive(Debug, Default)]
pub struct SettingsWindow {
    pub tab: usize,
    pub selected: Option<&'static str>,
    page: Page,
}

impl SettingsWindow {
    fn tab_of(&self) -> &'static SettingsTab {
        &CATEGORIES[self.tab.min(CATEGORIES.len() - 1)]
    }

    /// The rows of the tab and the item behind each (none for a section title).
    fn rows(&self, s: &dyn SettingsState) -> (PageView, Vec<Option<&'static str>>) {
        let tab = self.tab_of();
        let mut rows = Vec::new();
        let mut items = Vec::new();
        for sec in tab.sections {
            let shown: Vec<&'static str> = sec.items.iter().copied().filter(|i| s.shown(i)).collect();
            if shown.is_empty() {
                continue;
            }
            rows.push(Row::title(sec.title));
            items.push(None);
            for item in shown {
                let (tone, cell) = match s.widget(item) {
                    Widget::Switch(on) => (Tone::Plain, Cell::Toggle(on)),
                    Widget::Step(v) => (Tone::Plain, Cell::Step(v)),
                    Widget::Edit(v) => (Tone::Plain, Cell::Button { label: v, enabled: true }),
                    Widget::Blocked(v) => (Tone::Dim, Cell::Text(v)),
                    Widget::Open(v) => (Tone::Plain, Cell::Button { label: v, enabled: true }),
                };
                rows.push(Row { label: s.label(item), tone, cells: vec![cell], selected: self.selected == Some(item) });
                items.push(Some(item));
            }
        }
        let view = PageView {
            title: "Settings".into(),
            tabs: CATEGORIES.iter().map(|t| t.title.to_string()).collect(),
            tab: self.tab,
            rows,
            foot: self.selected.map(|i| s.help(i)).unwrap_or_default(),
        };
        (view, items)
    }

    fn act(&mut self, s: &dyn SettingsState, item: &'static str, dir: i32, coarse: bool) -> SettingsIntent {
        self.selected = Some(item);
        match s.widget(item) {
            Widget::Switch(_) => SettingsIntent::Toggle(item),
            Widget::Step(_) => SettingsIntent::Step { item, dir: if dir == 0 { 1 } else { dir }, coarse },
            Widget::Edit(_) => SettingsIntent::Edit(item),
            Widget::Open(_) => SettingsIntent::Open(item),
            Widget::Blocked(_) => SettingsIntent::Select(item),
        }
    }

    /// A press at virtual `(vx, vy)`; `shift` takes the coarse step.
    pub fn click(&mut self, s: &dyn SettingsState, vx: f64, vy: f64, shift: bool) -> SettingsIntent {
        let (view, items) = self.rows(s);
        match self.page.hit(&view, vx, vy) {
            Some(PageHit::Close) => SettingsIntent::Close,
            Some(PageHit::Tab(i)) => {
                (self.tab, self.selected, self.page) = (i, None, Page::default());
                SettingsIntent::Tab(i)
            }
            Some(PageHit::Row(r)) => match items[r] {
                Some(item) => {
                    self.selected = Some(item);
                    SettingsIntent::Select(item)
                }
                None => SettingsIntent::None,
            },
            Some(PageHit::Cell { row, dir, .. }) => match items[row] {
                Some(item) => self.act(s, item, dir, shift),
                None => SettingsIntent::None,
            },
            _ => SettingsIntent::None,
        }
    }

    /// A key: Escape closes, Tab and Shift+Tab move between tabs, Up and Down move the selection, Left and Right
    /// step it, Enter and Space act on it.
    pub fn key_down(&mut self, s: &dyn SettingsState, code: &str, shift: bool) -> SettingsIntent {
        let (view, items) = self.rows(s);
        let list: Vec<&'static str> = items.iter().flatten().copied().collect();
        let at = self.selected.and_then(|i| list.iter().position(|x| *x == i));
        match code {
            "Escape" => SettingsIntent::Close,
            "Tab" => {
                let n = CATEGORIES.len();
                let t = if shift { (self.tab + n - 1) % n } else { (self.tab + 1) % n };
                (self.tab, self.selected, self.page) = (t, None, Page::default());
                SettingsIntent::Tab(t)
            }
            "ArrowUp" | "ArrowDown" if !list.is_empty() => {
                let i = match (at, code) {
                    (None, _) => 0,
                    (Some(i), "ArrowUp") => i.saturating_sub(1),
                    (Some(i), _) => (i + 1).min(list.len() - 1),
                };
                self.selected = Some(list[i]);
                // keep the selection on screen
                let row = items.iter().position(|x| *x == Some(list[i])).unwrap_or(0);
                let vis = crate::page::VISIBLE_ROWS;
                if row < self.page.scroll {
                    self.page.scroll = row;
                } else if row >= self.page.scroll + vis {
                    self.page.scroll_by(&view, (row + 1 - vis - self.page.scroll) as i32);
                }
                SettingsIntent::Select(list[i])
            }
            "ArrowLeft" | "ArrowRight" => match self.selected {
                Some(item) if matches!(s.widget(item), Widget::Step(_)) => {
                    self.act(s, item, if code == "ArrowLeft" { -1 } else { 1 }, shift)
                }
                _ => SettingsIntent::None,
            },
            "Enter" | "Space" => match self.selected {
                Some(item) => self.act(s, item, 1, shift),
                None => SettingsIntent::None,
            },
            _ => {
                self.page.key(&view, code);
                SettingsIntent::None
            }
        }
    }

    pub fn wheel(&mut self, s: &dyn SettingsState, dir: i32) {
        let (view, _) = self.rows(s);
        self.page.scroll_by(&view, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn SettingsState, width: f64, height: f64, font: &Font) {
        let (view, _) = self.rows(s);
        self.page.draw(out, &view, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Store;
    impl SettingsState for Store {
        fn label(&self, item: &str) -> String {
            item.rsplit(['/', ':']).next().unwrap().into()
        }
        fn widget(&self, item: &str) -> Widget {
            match item {
                "Video/VSync" => Widget::Switch(true),
                "Video/FieldOfView" => Widget::Step("65".into()),
                i if i.starts_with("preset:") => Widget::Open("Pick".into()),
                _ => Widget::Blocked("not here".into()),
            }
        }
    }

    #[test]
    fn keys_walk_the_rows_and_step_them() {
        let mut w = SettingsWindow::default();
        assert_eq!(w.key_down(&Store, "ArrowDown", false), SettingsIntent::Select("preset:graphics"));
        assert_eq!(w.key_down(&Store, "Enter", false), SettingsIntent::Open("preset:graphics"));
        assert_eq!(w.key_down(&Store, "ArrowDown", false), SettingsIntent::Select("Video/FieldOfView"));
        assert_eq!(
            w.key_down(&Store, "ArrowLeft", true),
            SettingsIntent::Step { item: "Video/FieldOfView", dir: -1, coarse: true }
        );
        for _ in 0..3 {
            w.key_down(&Store, "ArrowDown", false); // render-scale, TargetFrameRate, VSync
        }
        assert_eq!(w.key_down(&Store, "Space", false), SettingsIntent::Toggle("Video/VSync"));
        assert_eq!(w.key_down(&Store, "Tab", true), SettingsIntent::Tab(CATEGORIES.len() - 1));
        assert_eq!(w.selected, None);
        assert_eq!(w.key_down(&Store, "Escape", false), SettingsIntent::Close);
    }

    #[test]
    fn a_press_on_a_stepper_steps_by_its_half() {
        let mut w = SettingsWindow::default();
        // row 0 is the Quality title, row 1 the preset, row 2 the Display title, row 3 Field Of View
        let y = crate::page::CONTENT[1] + 3.0 * crate::page::ROW_H + 2.0;
        let right = crate::page::CONTENT[0] + crate::page::CONTENT[2] - 3.0;
        assert_eq!(
            w.click(&Store, right, y, false),
            SettingsIntent::Step { item: "Video/FieldOfView", dir: 1, coarse: false }
        );
        assert_eq!(w.click(&Store, 10.0, crate::page::RAIL[1] + 1.0, false), SettingsIntent::Tab(0));
    }
}
