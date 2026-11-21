//! The ported windows the world opens at a door, with their openers: the tavern's panel (src/ui/tavernWindow.js,
//! opened by the tavern keeper's talk), the leveling question (src/ui/levelingChoice.js, the last step of making a
//! character), the virtue level-up (src/ui/virtueLevelUp.js, at a level-up under the virtue system) and the
//! chapter's roll (src/ui/chapterRoll.js `openChapterRoll`). Each answers its keys and presses as the door's
//! requests; the world decides.

use dfo_intent::{Intent, Player};
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_cards::page_window::{page_view, PageRequest, PageWindow};
use dfo_ui_frame::asks::CHAPTER_ROLL_AUTHOR;
use dfo_ui_intro::leveling::{leveling_options, LevelingChoice, LevelingRequest, LevelingSettings};
use dfo_ui_intro::virtue::{VirtueLevelUp, VirtueRequest, VirtueRules, VirtueSheet};
use dfo_ui_panes::tavern::{TavernRequest, TavernWindow};

use crate::panels::ask_named;

pub const TAVERN_DOOR: &str = "tavern";
pub const LEVELING_DOOR: &str = "leveling";
pub const VIRTUE_DOOR: &str = "virtue";
pub const CHAPTER_ROLL_DOOR: &str = "chapterroll";
pub const HALL_OF_RECORDS_DOOR: &str = "hallofrecords";

/// `levelingSettings()` as the online realm keeps it (DFU's defaults).
// shortcut: the settings are the defaults, not read from the world; upgrade when the realm sends them.
const LEVELING: LevelingSettings = LevelingSettings { attribute_points: 3, max_updatable_attribute: 100 };

/// The virtue window's preview rules: a point costs one from the purse and no stat passes the most it may reach.
/// CLIENT-DECIDES: a preview only; the world's `commitVirtueLevelUp` judges the deltas sent.
struct Preview<'a>(&'a VirtueSheet);

impl VirtueRules for Preview<'_> {
    fn can_raise(&self, key: usize, deltas: &[i32; 8], purse: i32) -> bool {
        purse > 0 && self.0.stats[key] + deltas[key] < self.0.max_updatable as i32
    }

    fn offset(&self, _key: usize) -> i32 {
        1
    }
}

pub enum DoorWindow {
    Tavern(TavernWindow),
    Leveling(LevelingChoice),
    Virtue(VirtueLevelUp),
    Roll(PageWindow),
}

/// The window for door `door`, from the player's rows; None for a door that is not one of these.
pub fn open(door: &str, p: Option<&Player>) -> Option<DoorWindow> {
    let rows: Vec<String> = match p {
        Some(p) if !p.door_rows.is_empty() => p.door_rows.clone(),
        _ => p.and_then(|p| p.prompt.as_ref()).map(|q| q.rows.clone()).unwrap_or_default(),
    };
    Some(match door {
        TAVERN_DOOR => DoorWindow::Tavern(TavernWindow::default()),
        LEVELING_DOOR => DoorWindow::Leveling(LevelingChoice::new(leveling_options(LEVELING, true), false, None)),
        VIRTUE_DOOR => {
            let p = p?;
            let sheet = VirtueSheet {
                level: p.level.max(0) as u32,
                stats: p.stats.map(|s| s.1),
                purse: p.level_up.as_ref().map_or(0, |l| l.pool),
                max_updatable: LEVELING.max_updatable_attribute,
                ..VirtueSheet::default()
            };
            DoorWindow::Virtue(VirtueLevelUp::new(sheet))
        }
        CHAPTER_ROLL_DOOR => {
            // shortcut: the JS shows the roll as a one-page book (chapterRollTokens through the book reader); here
            // it is the shown-page panel with the clerk as its head. Upgrade when the book reader takes tokens.
            let (title, lines) =
                rows.split_first().map_or((String::new(), Vec::new()), |(t, l)| (t.clone(), l.to_vec()));
            let v = page_view(Some(&title), Some(CHAPTER_ROLL_AUTHOR), lines, false, false);
            DoorWindow::Roll(PageWindow::new("", v))
        }
        // ui/hallOfRecords.js hallOfRecordsWindow: the seat's Chronicle under its title, by the Chronicle's hand.
        // shortcut: the shown-page panel, not the book reader (as the chapter's roll); upgrade with the reader.
        HALL_OF_RECORDS_DOOR => {
            let (title, lines) =
                rows.split_first().map_or((String::new(), Vec::new()), |(t, l)| (t.clone(), l.to_vec()));
            let author = dfo_ui_cards::hall_of_records::HALL_OF_RECORDS_AUTHOR;
            DoorWindow::Roll(PageWindow::new("", page_view(Some(&title), Some(author), lines, false, false)))
        }
        _ => return None,
    })
}

/// The virtue keys as the window's actions (`up`, `down`, `plus`, `minus`, `confirm`).
fn virtue_action(code: &str) -> &str {
    match code {
        "ArrowUp" => "up",
        "ArrowDown" => "down",
        "ArrowRight" | "Equal" | "NumpadAdd" => "plus",
        "ArrowLeft" | "Minus" | "NumpadSubtract" => "minus",
        "Enter" | "NumpadEnter" => "confirm",
        c => c,
    }
}

impl DoorWindow {
    /// A key's down edge: the door's requests it makes.
    pub fn key(&mut self, door: &str, code: &str) -> Vec<Intent> {
        match self {
            DoorWindow::Tavern(t) => t.key_down(code).map(|r| tavern(door, r)).into_iter().collect(),
            DoorWindow::Leveling(l) => l.input(code).into_iter().filter_map(|r| leveling(door, r)).collect(),
            DoorWindow::Virtue(v) => {
                let s = v.sheet.clone();
                v.input(&Preview(&s), virtue_action(code)).into_iter().filter_map(|r| virtue(door, r)).collect()
            }
            DoorWindow::Roll(p) => p.key(code).map(|_| ask_named(door, "Close", Vec::new())).into_iter().collect(),
        }
    }

    /// A press at virtual `(vx, vy)`.
    pub fn click(&mut self, door: &str, vx: f64, vy: f64) -> Vec<Intent> {
        match self {
            DoorWindow::Tavern(t) => t.click(vx, vy).map(|r| tavern(door, r)).into_iter().collect(),
            DoorWindow::Leveling(l) => l.click(vx, vy).into_iter().filter_map(|r| leveling(door, r)).collect(),
            DoorWindow::Virtue(v) => {
                let s = v.sheet.clone();
                v.click(&Preview(&s), vx, vy).into_iter().filter_map(|r| virtue(door, r)).collect()
            }
            DoorWindow::Roll(p) => p
                .click(vx, vy)
                .map(|r: PageRequest| ask_named(door, &format!("{r:?}"), Vec::new()))
                .into_iter()
                .collect(),
        }
    }

    pub fn draw(&mut self, q: &mut Quads, font: &Font, w: f64, h: f64) {
        match self {
            DoorWindow::Tavern(t) => {
                t.draw(q, w, h, font);
            }
            DoorWindow::Leveling(l) => {
                l.draw(q, font, w, h);
            }
            DoorWindow::Virtue(v) => {
                let s = v.sheet.clone();
                v.draw(q, &Preview(&s), font, w, h);
            }
            DoorWindow::Roll(p) => p.draw(q, dfo_ui::native::native_metrics(w, h), font),
        }
    }
}

/// tavernWindow.js: the press as the tavern's ask (`room`, `talk`, `food`, `exit`).
fn tavern(_door: &str, r: TavernRequest) -> Intent {
    Intent::Ui(r.ask())
}

fn leveling(door: &str, r: LevelingRequest) -> Option<Intent> {
    match r {
        LevelingRequest::Answer(id) => Some(ask_named(door, "Answer", vec![id])),
        LevelingRequest::Click => None,
    }
}

fn virtue(door: &str, r: VirtueRequest) -> Option<Intent> {
    match r {
        VirtueRequest::Commit(d) => Some(ask_named(door, "Commit", d.iter().map(i32::to_string).collect())),
        VirtueRequest::Click => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tavern_keys_ask_the_tavern() {
        let mut w = open(TAVERN_DOOR, None).unwrap();
        let out = w.key(TAVERN_DOOR, "KeyR");
        assert!(matches!(&out[..], [Intent::Ui(a)] if a.screen == "tavern" && a.verb == "room"));
    }

    #[test]
    fn the_leveling_question_answers_once() {
        let mut w = open(LEVELING_DOOR, None).unwrap();
        let out = w.key(LEVELING_DOOR, "Enter");
        assert!(matches!(&out[..], [Intent::Ui(a)] if a.verb == "Answer"));
    }

    #[test]
    fn the_virtue_window_needs_a_player_and_raises_within_the_purse() {
        assert!(open(VIRTUE_DOOR, None).is_none());
        let lv = dfo_intent::LevelUp { pool: 1, ..Default::default() };
        let p = Player { level_up: Some(lv), stats: [(50, 50); 8], ..Player::default() };
        let mut w = open(VIRTUE_DOOR, Some(&p)).unwrap();
        w.key(VIRTUE_DOOR, "ArrowRight");
        w.key(VIRTUE_DOOR, "ArrowRight");
        let DoorWindow::Virtue(v) = &w else { panic!() };
        assert_eq!(v.deltas[0], 1, "one point in the purse");
    }

    #[test]
    fn the_chapter_roll_shows_its_title_and_closes() {
        let p = Player {
            prompt: Some(dfo_intent::Prompt { rows: vec!["Roll".into(), "A, master".into()], ..Default::default() }),
            ..Player::default()
        };
        let mut w = open(CHAPTER_ROLL_DOOR, Some(&p)).unwrap();
        let DoorWindow::Roll(r) = &w else { panic!() };
        assert_eq!(r.view.lines, vec!["A, master".to_string()]);
        assert_eq!(w.key(CHAPTER_ROLL_DOOR, "Escape").len(), 1);
    }
}
