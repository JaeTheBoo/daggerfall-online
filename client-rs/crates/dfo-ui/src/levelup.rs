//! The level-up window (`src/ui/levelUp/levelUpView.js`'s model of the enhanced Ascension window), drawn with the
//! classic [`page`](crate::page) kit: the crown, the eight attributes with their live value, raise and lower, the
//! bonus pool, the vitals the level brings, the skill ribbon and Ascend.
//!
//! The rollout's rules (`statUp`/`statDown`, the virtue lane's purse, what the level adds) are the character
//! rules': [`LevelUpState`] hands the rows and the window answers [`LevelUpIntent`]s. `canAscend` and
//! `corneredHint` are the view's own laws and live here. The constellation art is the enhanced skin's and is not
//! drawn; the PvP level-30 question is a Yes/No [`ServiceBoxes`](crate::servicebox::ServiceBoxes) the caller asks.

use crate::page::{Cell, Page, PageHit, PageView, Row, Tone};
use crate::text::Font;
use crate::Quads;

/// One attribute as `rolloutRows` reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AttrRow {
    pub label: String,
    pub value: i32,
    /// The value with its active effects (`liveAttribute`).
    pub live: i32,
    pub delta: i32,
    pub can_raise: bool,
    pub can_lower: bool,
    /// A point here would not show while an effect caps it.
    pub capped: bool,
}

/// The rollout and the level's figures.
pub trait LevelUpState {
    /// `levelUpCrown`'s line ("Level 12", "You have risen to level 13").
    fn crown(&self) -> String;
    /// The eight in STAT_KEYS_ORDER.
    fn rows(&self) -> Vec<AttrRow>;
    /// `rolloutPool`: the bonus points (or the virtue purse) left.
    fn pool(&self) -> i32;
    /// `poolLabel`.
    fn pool_label(&self) -> String {
        "Bonus points left".into()
    }
    /// `allMaxed`: every attribute at its maximum.
    fn all_maxed(&self) -> bool;
    /// The sheet opened to look, with nothing to spend.
    fn view_only(&self) -> bool {
        false
    }
    /// `levelUpVitals`: label and figure rows (health, magicka, fatigue gained).
    fn vitals(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// `riseRibbon`: the skills that carried the level, one line each.
    fn ribbon(&self) -> Vec<String> {
        Vec::new()
    }
    /// `ATTRIBUTE_BLURB` of row `i`.
    fn blurb(&self, _i: usize) -> String {
        String::new()
    }
    /// `refusalText`: the line Ascend says while points are left.
    fn refusal(&self) -> String {
        "You must distribute all bonus points.".into()
    }
}

/// `canAscend`.
pub fn can_ascend(pool: i32, all_maxed: bool) -> bool {
    pool == 0 || all_maxed
}

pub const ALL_MAX_LINE: &str = "Every attribute is at its maximum. Leftover points can't be spent.";
pub const TAKE_ONE_BACK_HINT: &str = "Take a point back with - and place it elsewhere.";

/// `corneredHint`: points left and nowhere to put them.
pub fn cornered_hint(pool: i32, rows: &[AttrRow], all_maxed: bool) -> Option<&'static str> {
    if pool <= 0 || rows.iter().any(|r| r.can_raise) {
        return None;
    }
    Some(if all_maxed { ALL_MAX_LINE } else { TAKE_ONE_BACK_HINT })
}

/// `liveNote`.
pub fn live_note(r: &AttrRow) -> String {
    if r.live == r.value {
        return String::new();
    }
    let said =
        if r.live > r.value { format!("{} with its bonus", r.live) } else { format!("Lowered to {} for now", r.live) };
    if r.capped {
        format!("{said} - a point here won't show")
    } else {
        said
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelUpIntent {
    None,
    /// Raise or lower attribute `i` (`raiseAt`/`lowerAt`); the caller plays its sound when the pool moved.
    Raise(usize),
    Lower(usize),
    Focus(usize),
    /// Ascend with the pool spent.
    Ascend,
    /// Ascend pressed with points left: the window shows the refusal.
    Refused,
    Close,
}

#[derive(Debug, Default)]
pub struct LevelUpWindow {
    pub cursor: usize,
    refused: bool,
    page: Page,
}

/// The page row of attribute 0, and of Ascend after the eight.
const FIRST_ATTR_ROW: usize = 1;

impl LevelUpWindow {
    fn view(&self, s: &dyn LevelUpState) -> PageView {
        let attrs = s.rows();
        let (pool, maxed, look) = (s.pool(), s.all_maxed(), s.view_only());
        let mut rows = vec![Row::title("Attributes")];
        for (i, a) in attrs.iter().enumerate() {
            let tone = match a.live.cmp(&a.value) {
                std::cmp::Ordering::Greater => Tone::Good,
                std::cmp::Ordering::Less => Tone::Bad,
                _ if a.delta > 0 => Tone::Good,
                _ => Tone::Plain,
            };
            let delta = if a.delta > 0 { format!(" (+{})", a.delta) } else { String::new() };
            let cells = if look {
                vec![]
            } else {
                vec![
                    Cell::Button { label: "-".into(), enabled: a.can_lower },
                    Cell::Button { label: "+".into(), enabled: a.can_raise },
                ]
            };
            rows.push(Row { label: format!("{} {}{delta}", a.label, a.live), tone, cells, selected: i == self.cursor });
        }
        if !look {
            rows.push(Row::plain(format!("{}: {pool}", s.pool_label()), vec![]));
            let ready = can_ascend(pool, maxed);
            rows.push(Row::plain("", vec![Cell::Button { label: "Ascend".into(), enabled: true }]));
            rows.last_mut().unwrap().tone = if ready { Tone::Good } else { Tone::Dim };
        }
        let vitals = s.vitals();
        if !vitals.is_empty() {
            rows.push(Row::title("This level"));
            rows.extend(vitals.into_iter().map(|(l, v)| Row::plain(l, vec![Cell::Text(v)])));
        }
        let ribbon = s.ribbon();
        if !ribbon.is_empty() {
            rows.push(Row::title("Skills"));
            rows.extend(ribbon.into_iter().map(Row::note));
        }
        let foot = if self.refused && !can_ascend(pool, maxed) {
            s.refusal()
        } else if let Some(h) = cornered_hint(pool, &attrs, maxed) {
            h.to_string()
        } else {
            let note = attrs.get(self.cursor).map(live_note).unwrap_or_default();
            if note.is_empty() {
                s.blurb(self.cursor)
            } else {
                note
            }
        };
        PageView { title: s.crown(), tabs: vec![], tab: 0, rows, foot }
    }

    fn ascend(&mut self, s: &dyn LevelUpState) -> LevelUpIntent {
        if can_ascend(s.pool(), s.all_maxed()) {
            LevelUpIntent::Ascend
        } else {
            self.refused = true;
            LevelUpIntent::Refused
        }
    }

    pub fn click(&mut self, s: &dyn LevelUpState, vx: f64, vy: f64) -> LevelUpIntent {
        let v = self.view(s);
        let n = s.rows().len();
        let attr = |r: usize| (FIRST_ATTR_ROW..FIRST_ATTR_ROW + n).contains(&r).then(|| r - FIRST_ATTR_ROW);
        let ascend_row = FIRST_ATTR_ROW + n + 1;
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) if s.view_only() => LevelUpIntent::Close,
            Some(PageHit::Row(r)) => match attr(r) {
                Some(i) => {
                    self.cursor = i;
                    LevelUpIntent::Focus(i)
                }
                None => LevelUpIntent::None,
            },
            Some(PageHit::Cell { row, cell, .. }) if !s.view_only() => match attr(row) {
                Some(i) => {
                    self.cursor = i;
                    if cell == 0 {
                        LevelUpIntent::Lower(i)
                    } else {
                        LevelUpIntent::Raise(i)
                    }
                }
                None if row == ascend_row => self.ascend(s),
                None => LevelUpIntent::None,
            },
            _ => LevelUpIntent::None,
        }
    }

    /// Up and Down move the cursor, Right or + raise, Left or - lower, Enter ascends; Escape leaves a look.
    pub fn key_down(&mut self, s: &dyn LevelUpState, code: &str) -> LevelUpIntent {
        let n = s.rows().len().max(1);
        let look = s.view_only();
        match code {
            "ArrowUp" => {
                self.cursor = (self.cursor + n - 1) % n;
                LevelUpIntent::Focus(self.cursor)
            }
            "ArrowDown" => {
                self.cursor = (self.cursor + 1) % n;
                LevelUpIntent::Focus(self.cursor)
            }
            "ArrowRight" | "Equal" | "NumpadAdd" if !look => LevelUpIntent::Raise(self.cursor),
            "ArrowLeft" | "Minus" | "NumpadSubtract" if !look => LevelUpIntent::Lower(self.cursor),
            "Enter" | "NumpadEnter" if !look => self.ascend(s),
            "Escape" if look => LevelUpIntent::Close,
            _ => LevelUpIntent::None,
        }
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn LevelUpState, width: f64, height: f64, font: &Font) {
        let v = self.view(s);
        self.page.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{CONTENT, ROW_H};

    struct Roll {
        pool: i32,
    }
    impl LevelUpState for Roll {
        fn crown(&self) -> String {
            "Level 2".into()
        }
        fn rows(&self) -> Vec<AttrRow> {
            (0..8)
                .map(|i| AttrRow {
                    label: format!("A{i}"),
                    value: 50,
                    live: 50,
                    can_raise: i != 3,
                    can_lower: false,
                    ..AttrRow::default()
                })
                .collect()
        }
        fn pool(&self) -> i32 {
            self.pool
        }
        fn all_maxed(&self) -> bool {
            false
        }
    }

    #[test]
    fn ascend_waits_for_the_pool() {
        let mut w = LevelUpWindow::default();
        assert_eq!(w.key_down(&Roll { pool: 3 }, "Enter"), LevelUpIntent::Refused);
        assert!(w.view(&Roll { pool: 3 }).foot.starts_with("You must"));
        assert_eq!(w.key_down(&Roll { pool: 0 }, "Enter"), LevelUpIntent::Ascend);
        assert_eq!(w.key_down(&Roll { pool: 3 }, "ArrowUp"), LevelUpIntent::Focus(7));
        assert_eq!(w.key_down(&Roll { pool: 3 }, "Escape"), LevelUpIntent::None);
        // the "+" of the fourth attribute is disabled; its row still takes the focus
        let y = CONTENT[1] + 4.0 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        assert_eq!(w.click(&Roll { pool: 3 }, right, y), LevelUpIntent::None);
        assert_eq!(w.click(&Roll { pool: 3 }, CONTENT[0] + 10.0, y), LevelUpIntent::Focus(3));
        let y = CONTENT[1] + 5.0 * ROW_H + 2.0;
        assert_eq!(w.click(&Roll { pool: 3 }, right, y), LevelUpIntent::Raise(4));
        let y = CONTENT[1] + 10.0 * ROW_H + 2.0; // title, eight, pool, Ascend
        assert_eq!(w.click(&Roll { pool: 0 }, right, y), LevelUpIntent::Ascend);
    }

    #[test]
    fn the_hint_when_points_have_nowhere_to_go() {
        let stuck = vec![AttrRow::default(); 8];
        assert_eq!(cornered_hint(2, &stuck, false), Some(TAKE_ONE_BACK_HINT));
        assert_eq!(cornered_hint(2, &stuck, true), Some(ALL_MAX_LINE));
        assert_eq!(cornered_hint(0, &stuck, true), None);
        let r = AttrRow { value: 50, live: 55, capped: true, ..AttrRow::default() };
        assert_eq!(live_note(&r), "55 with its bonus - a point here won't show");
    }
}
