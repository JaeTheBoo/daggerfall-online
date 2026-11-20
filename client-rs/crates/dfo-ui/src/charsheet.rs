//! The classic character sheet, ported from `src/ui/charsheet.js` (DFU's DaggerfallCharacterSheetWindow): INFO00I0
//! with the verbatim label places, the eight stats coloured drained/increased, the paper doll at (200, 8), the four
//! skill pages and the level-up rollout's spinner (CHAR02I1).
//!
//! The sheet decides nothing. [`CharSheetState`] hands it the values (already formatted where the JS formats them
//! from rules: the gold sum, the skill rows, the hand-to-hand line); a press answers a [`SheetIntent`] and the caller
//! opens the box or window it names. The sheet holds only which skill page is open. Departures: hotkeys other than
//! the JS's fixed codes (1-4, the arrows, +/-, M/S/W, Escape, Enter, KeyE) and the asked close online are the caller's;
//! a UI pack's doll backdrop is not drawn (the composite carries the classic one).

use crate::hud::Art;
use crate::menu::in_rect;
use crate::native::{draw_backdrop, draw_img, draw_rect, native_metrics, SCREEN_DIM};
use crate::text::{shadow_text, Font, Label};
use crate::{Quad, Quads, TexId, FULL_UV, WHITE};

pub const SHEET_IMG: &str = "INFO00I0.IMG";
pub const SPINNER_IMG: &str = "CHAR02I1.IMG";

/// DaggerfallCharacterSheetWindow's button rects, virtual `[x, y, w, h]`.
pub mod rects {
    pub const NAME: [f64; 4] = [4.0, 3.0, 132.0, 8.0];
    pub const LEVEL: [f64; 4] = [4.0, 33.0, 132.0, 8.0];
    pub const GOLD: [f64; 4] = [4.0, 43.0, 132.0, 8.0];
    pub const HEALTH: [f64; 4] = [4.0, 63.0, 128.0, 8.0];
    pub const AFFILIATIONS: [f64; 4] = [3.0, 84.0, 130.0, 8.0];
    /// Primary, major, minor, miscellaneous.
    pub const SKILLS: [[f64; 4]; 4] =
        [[11.0, 106.0, 115.0, 8.0], [11.0, 116.0, 115.0, 8.0], [11.0, 126.0, 115.0, 8.0], [11.0, 136.0, 115.0, 8.0]];
    pub const INVENTORY: [f64; 4] = [3.0, 151.0, 65.0, 12.0];
    pub const SPELLBOOK: [f64; 4] = [69.0, 151.0, 65.0, 12.0];
    pub const LOGBOOK: [f64; 4] = [3.0, 165.0, 65.0, 12.0];
    pub const HISTORY: [f64; 4] = [69.0, 165.0, 65.0, 12.0];
    pub const EXIT: [f64; 4] = [50.0, 179.0, 39.0, 19.0];
}

/// StatsRollout's select buttons `(x, y + step * i, w, h)` and its spinner beside the selected one.
pub const STATS_SELECT: [f64; 5] = [141.0, 6.0, 28.0, 20.0, 24.0];
pub const STATS_SPINNER: [f64; 5] = [176.0, 6.0, 15.0, 20.0, 24.0];
pub const STAT_MODIFIED_COLOR: [f64; 4] = [0.0, 1.0, 0.0, 1.0];
pub const STAT_DRAINED_COLOR: [f64; 4] = [190.0 / 255.0, 85.0 / 255.0, 24.0 / 255.0, 1.0];
pub const STAT_INCREASED_COLOR: [f64; 4] = [178.0 / 255.0, 207.0 / 255.0, 1.0, 1.0];
/// The skills dialog's highlight: a recently raised skill.
pub const SKILL_DIALOG_HIGHLIGHT_COLOR: [f64; 4] = STAT_INCREASED_COLOR;
pub const MASTERED_COLOR: [f64; 4] = [0.95, 0.84, 0.48, 1.0];
pub const SKILL_TEXT_COLOR: [f64; 4] = [0.9, 0.9, 0.85, 1.0];
pub const SKILL_FOOTER_COLOR: [f64; 4] = [0.86, 0.73, 0.35, 1.0];
pub const PAGE_PLATE: [f64; 4] = [0.05, 0.05, 0.09, 0.95];
/// paperDollOrigin and the doll panel's size.
pub const PAPERDOLL_ORIGIN: [f64; 2] = [200.0, 8.0];
pub const PAPERDOLL_W: f64 = 110.0;
pub const PAPERDOLL_H: f64 = 184.0;
pub const PAGE_NAMES: [&str; 4] = ["Primary", "Major", "Minor", "Miscellaneous"];

/// One row of a skill page.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillRow {
    pub name: String,
    /// The live value, drawn as "<name> <value>%".
    pub value: i32,
    pub recently_increased: bool,
    pub mastered: bool,
}

/// The level-up rollout mounted on the sheet: the working stats, the stats it started from, the bonus pool and the
/// selected stat.
#[derive(Debug, Clone, PartialEq)]
pub struct Rollout {
    pub working: [i32; 8],
    pub base: [i32; 8],
    pub pool: i32,
    pub cursor: usize,
}

/// What the sheet shows, in DFU's label order. Stats are in DFCareer order (Strength .. Luck).
pub trait CharSheetState {
    fn name(&self) -> String;
    fn race(&self) -> String;
    fn class_name(&self) -> String;
    fn level(&self) -> i32;
    /// GetGoldAmount: coins plus letters of credit.
    fn gold(&self) -> i64;
    /// Fatigue, health and encumbrance as drawn: "cur/max".
    fn fatigue(&self) -> (i32, i32);
    fn health(&self) -> (i32, i32);
    fn encumbrance(&self) -> (i32, i32);
    /// `(live, permanent)` per stat.
    fn stats(&self) -> [(i32, i32); 8];
    /// The composed paper doll (110x184), if one is ready.
    fn doll(&self) -> Option<TexId>;
    /// The skill page's rows (`page` 1..=4).
    fn skills(&self, page: usize) -> Vec<SkillRow>;
    /// "Hand-to-Hand dmg: 1-2" when the page's group holds Hand-to-Hand.
    fn hand_to_hand(&self, page: usize) -> Option<String>;
    /// The clickable rows under a page, each with its key letter: Master Skills ('M'), then the specialisation rows
    /// the caller offers ('S' arcane, 'W' martial).
    fn skill_footer(&self, page: usize) -> Vec<(char, String)>;
    /// The line at (8, 190) saying why a button did nothing, and whether it reports a change that went through
    /// (drawn white) rather than a refusal (red).
    fn notice(&self) -> Option<(String, bool)> {
        None
    }
    /// The level-up rollout while one is mounted.
    fn rollout(&self) -> Option<Rollout>;
}

/// A sheet press or key, for the caller. Every button press plays ButtonClick except where noted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetIntent {
    /// Close (the caller refuses while the rollout's pool is unspent: "You must distribute all bonus points.").
    Exit,
    /// The stat's TEXT.RSC description box (record = stat index).
    StatInfo(usize),
    Gold,
    Name,
    Level,
    Health,
    Affiliations,
    Inventory,
    Spellbook,
    Logbook,
    History,
    /// A footer row of the open skill page, by its key letter (M, S or W), pressed or clicked.
    SkillFooter(char),
    /// The rollout: select a stat, raise or lower the selected one.
    RolloutSelect(usize),
    RolloutPlus,
    RolloutMinus,
    /// A skill page opened or closed, or a press inside the sheet with no action; plays ButtonClick.
    Click,
    /// Nothing.
    None,
}

/// The sheet's own state: which skill page is open (0 none) and the footer rows' rects of the last draw.
#[derive(Default)]
pub struct CharSheet {
    pub page: usize,
    footer_rects: Vec<(char, [f64; 4])>,
}

pub struct CharSheetArt {
    pub sheet: Art,
    pub spinner: Option<Art>,
}

fn stat_select(i: usize) -> [f64; 4] {
    let [x, y, w, h, step] = STATS_SELECT;
    [x, y + step * i as f64, w, h]
}

impl CharSheet {
    /// A press at virtual `(vx, vy)`, in the JS's order.
    pub fn click(&mut self, s: &dyn CharSheetState, vx: f64, vy: f64) -> SheetIntent {
        if self.page != 0 {
            if let Some((k, _)) = self.footer_rects.iter().find(|(_, r)| in_rect(*r, vx, vy)) {
                return SheetIntent::SkillFooter(*k);
            }
            // the skills dialog is click-anywhere-to-close; its close plays nothing
            self.page = 0;
            return SheetIntent::None;
        }
        if let Some(r) = s.rollout() {
            let [x, y, w, _, step] = STATS_SPINNER;
            let sy = y + step * r.cursor as f64;
            if in_rect([x, sy, w, 7.0], vx, vy) {
                return SheetIntent::RolloutPlus;
            }
            if in_rect([x, sy + 13.0, w, 7.0], vx, vy) {
                return SheetIntent::RolloutMinus;
            }
            if let Some(i) = (0..8).find(|&i| in_rect(stat_select(i), vx, vy)) {
                return SheetIntent::RolloutSelect(i);
            }
        }
        if let Some(i) = (0..8).find(|&i| in_rect(stat_select(i), vx, vy)) {
            return SheetIntent::StatInfo(i);
        }
        use rects::*;
        // gold and exit come before the skill buttons, the rest after them, as the JS tests them
        for (r, i) in [(GOLD, SheetIntent::Gold), (EXIT, SheetIntent::Exit)] {
            if in_rect(r, vx, vy) {
                return i;
            }
        }
        if let Some(p) = SKILLS.iter().position(|r| in_rect(*r, vx, vy)) {
            self.page = p + 1;
            return SheetIntent::Click;
        }
        let rest = [
            (INVENTORY, SheetIntent::Inventory),
            (SPELLBOOK, SheetIntent::Spellbook),
            (LOGBOOK, SheetIntent::Logbook),
            (HISTORY, SheetIntent::History),
            (NAME, SheetIntent::Name),
            (LEVEL, SheetIntent::Level),
            (HEALTH, SheetIntent::Health),
            (AFFILIATIONS, SheetIntent::Affiliations),
        ];
        rest.into_iter().find(|(r, _)| in_rect(*r, vx, vy)).map_or(SheetIntent::None, |(_, i)| i)
    }

    /// A key (`e.code` or the overlay action names the JS takes).
    pub fn key(&mut self, s: &dyn CharSheetState, code: &str) -> SheetIntent {
        if let Some(r) = s.rollout() {
            match code {
                "up" | "ArrowUp" => return SheetIntent::RolloutSelect((r.cursor + 7) % 8),
                "down" | "ArrowDown" => return SheetIntent::RolloutSelect((r.cursor + 1) % 8),
                "plus" | "Equal" | "NumpadAdd" => return SheetIntent::RolloutPlus,
                "minus" | "Minus" | "NumpadSubtract" => return SheetIntent::RolloutMinus,
                _ => {}
            }
        }
        let page = match code {
            "1" | "Digit1" => 1,
            "2" | "Digit2" => 2,
            "3" | "Digit3" => 3,
            "4" | "Digit4" => 4,
            _ => 0,
        };
        if page != 0 {
            self.page = if self.page == page { 0 } else { page };
            return SheetIntent::None;
        }
        if self.page != 0 {
            let letter = match code {
                "KeyM" | "m" => Some('M'),
                "KeyS" | "s" => Some('S'),
                "KeyW" | "w" => Some('W'),
                _ => None,
            };
            if let Some(k) = letter.filter(|k| self.footer_rects.iter().any(|(r, _)| r == k)) {
                return SheetIntent::SkillFooter(k);
            }
            if matches!(code, "back" | "Escape") {
                self.page = 0;
                return SheetIntent::None;
            }
        }
        match code {
            "confirm" | "back" | "sheet" | "Enter" | "Escape" | "KeyE" => SheetIntent::Exit,
            _ => SheetIntent::None,
        }
    }

    pub fn draw(
        &mut self,
        out: &mut Quads,
        art: &CharSheetArt,
        s: &dyn CharSheetState,
        width: f64,
        height: f64,
        font: &Font,
    ) {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        draw_img(out, art.sheet, m, 0.0, 0.0);
        let label = |out: &mut Quads, text: &str, x: f64, y: f64, l: Label| {
            shadow_text(out, font, text, m, x, y, l);
        };
        let d = Label::default();
        if let Some((text, ok)) = s.notice() {
            let color = if ok { [0.9, 0.9, 0.85, 1.0] } else { [1.0, 0.5, 0.4, 1.0] };
            label(out, &text, 8.0, 190.0, Label { color, ..d });
        }
        label(out, &s.name(), 41.0, 4.0, d);
        label(out, &s.race(), 41.0, 14.0, d);
        label(out, &s.class_name(), 46.0, 24.0, d);
        label(out, &s.level().to_string(), 45.0, 34.0, d);
        label(out, &s.gold().to_string(), 39.0, 44.0, d);
        let pair = |(a, b): (i32, i32)| format!("{a}/{b}");
        label(out, &pair(s.fatigue()), 57.0, 54.0, d);
        label(out, &pair(s.health()), 52.0, 64.0, d);
        label(out, &pair(s.encumbrance()), 90.0, 74.0, d);
        let rollout = s.rollout();
        let centred = Label { center_in: Some(28.0), ..d };
        for (i, (live, permanent)) in s.stats().into_iter().enumerate() {
            let y = 17.0 + i as f64 * 24.0;
            match &rollout {
                Some(r) => {
                    let color = if r.working[i] != r.base[i] { STAT_MODIFIED_COLOR } else { d.color };
                    label(out, &r.working[i].to_string(), 141.0, y, Label { color, ..centred });
                }
                None => {
                    let color = if live < permanent {
                        STAT_DRAINED_COLOR
                    } else if live > permanent {
                        STAT_INCREASED_COLOR
                    } else {
                        d.color
                    };
                    label(out, &live.to_string(), 141.0, y, Label { color, ..centred });
                }
            }
        }
        if let Some(r) = &rollout {
            let [x, y, w, h, step] = STATS_SPINNER;
            let y = y + step * r.cursor as f64;
            match art.spinner {
                Some(sp) => draw_img(out, sp, m, x, y),
                None => draw_rect(out, m, x, y, w, h, [0.12, 0.10, 0.07, 0.9]),
            }
            label(out, &r.pool.to_string(), x, y + 7.0, Label { center_in: Some(w), ..d });
        }
        if let Some(tex) = s.doll() {
            let [x, y] = PAPERDOLL_ORIGIN;
            let (w, h) = (PAPERDOLL_W * m.s, PAPERDOLL_H * m.s);
            out.push(Quad { tex: Some(tex), x: m.ox + x * m.s, y: m.oy + y * m.s, w, h, uv: FULL_UV, color: WHITE });
        }
        self.footer_rects.clear();
        if (1..=4).contains(&self.page) {
            self.draw_page(out, s, m, font);
        }
    }

    /// ShowSkillsDialog as a plate: one column at (8, <=100) for a career group, two centred columns for the
    /// miscellaneous skills (row-major, the odd entry 136 to the right).
    fn draw_page(&mut self, out: &mut Quads, s: &dyn CharSheetState, m: crate::native::Metrics, font: &Font) {
        let page = self.page;
        let rows = s.skills(page);
        let hth = s.hand_to_hand(page);
        let footer = s.skill_footer(page);
        let two = page == 4;
        let lines = if two { rows.len().div_ceil(2) } else { rows.len() } + usize::from(hth.is_some());
        let h = (lines + footer.len().max(1)) as f64 * 9.0 + 14.0;
        let w = if two { 246.0 } else { 130.0 };
        let x = if two { ((320.0 - w) / 2.0f64).floor() } else { 8.0 };
        let y = if two { ((200.0 - h) / 2.0f64).floor() } else { 100.0f64.min(198.0 - h) };
        draw_rect(out, m, x, y, w, h, PAGE_PLATE);
        shadow_text(out, font, &format!("{} skills", PAGE_NAMES[page - 1]), m, x + 4.0, y + 3.0, Label::default());
        for (i, r) in rows.iter().enumerate() {
            let color = if r.recently_increased {
                SKILL_DIALOG_HIGHLIGHT_COLOR
            } else if r.mastered {
                MASTERED_COLOR
            } else {
                SKILL_TEXT_COLOR
            };
            let (col, row) = if two { ((i % 2) as f64 * 136.0, i / 2) } else { (0.0, i) };
            let l = Label { color, ..Label::default() };
            shadow_text(
                out,
                font,
                &format!("{} {}%", r.name, r.value),
                m,
                x + 4.0 + col,
                y + 13.0 + row as f64 * 9.0,
                l,
            );
        }
        if let Some(t) = hth {
            let l = Label { color: SKILL_TEXT_COLOR, ..Label::default() };
            shadow_text(out, font, &t, m, x + 4.0, y + 13.0 + (lines - 1) as f64 * 9.0, l);
        }
        let my = y + 13.0 + lines as f64 * 9.0;
        for (i, (k, t)) in footer.iter().enumerate() {
            let ry = my + i as f64 * 9.0;
            shadow_text(out, font, t, m, x + 4.0, ry, Label { color: SKILL_FOOTER_COLOR, ..Label::default() });
            self.footer_rects.push((*k, [x, ry - 1.0, w, 9.0]));
        }
    }
}
