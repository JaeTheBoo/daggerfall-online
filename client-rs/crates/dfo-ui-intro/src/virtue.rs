//! The virtue level-up window, ported from `src/ui/virtueLevelUp.js`: the Oblivion Remastered mod's level-up on the
//! classic text idiom (a dim, eight attribute rows, three presses). The window stages the deltas and the cursor; the
//! rules that may refuse a press (`canRaiseAttribute`, `canLowerAttribute`, `attributeOffset`) come in through
//! [`VirtueRules`], and the finished deltas leave as [`VirtueRequest::Commit`] for the rules to apply.

use dfo_ui::native::{draw_backdrop, native_metrics, Metrics, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

/// `STAT_KEYS_ORDER`.
pub const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `REMAINING_POINTS_ERROR`.
pub const REMAINING_POINTS_ERROR: &str = "You must distribute all your points to continue.";
/// `TAKE_ONE_BACK_HINT`.
pub const TAKE_ONE_BACK_HINT: &str = "Take a point back with - and place it elsewhere.";
/// `REMAINING_POINTS_LABEL`.
pub const REMAINING_POINTS_LABEL: &str = "Virtues left";

pub const ROW_TOP: f64 = 56.0;
pub const ROW_PITCH: f64 = 12.0;
pub const ROW_X: f64 = 40.0;
pub const STAT_ROW_W: f64 = 230.0;
pub const PRESS_Y: f64 = ROW_TOP + 8.0 * ROW_PITCH + 4.0;
pub const PRESS_H: f64 = 10.0;
pub const MINUS_X: f64 = 40.0;
pub const PLUS_X: f64 = 80.0;
pub const OK_X: f64 = 120.0;
pub const PRESS_W: f64 = 32.0;
pub const OK_PRESS_W: f64 = 44.0;

/// `chooseAttributesLabel`.
pub fn choose_attributes_label(count: u32) -> String {
    format!("Choose {count} Attributes to increase")
}

/// A press under the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Minus,
    Plus,
    Ok,
}

/// What a native point falls on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtueHit {
    Row(usize),
    Press(Press),
}

/// `levelUpHitNative`.
pub fn level_up_hit_native(vx: f64, vy: f64) -> Option<VirtueHit> {
    if (PRESS_Y..PRESS_Y + PRESS_H).contains(&vy) {
        return [(MINUS_X, PRESS_W, Press::Minus), (PLUS_X, PRESS_W, Press::Plus), (OK_X, OK_PRESS_W, Press::Ok)]
            .into_iter()
            .find(|(x, w, _)| (*x..x + w).contains(&vx))
            .map(|(_, _, p)| VirtueHit::Press(p));
    }
    if !(ROW_TOP..ROW_TOP + 8.0 * ROW_PITCH).contains(&vy) || !(ROW_X..ROW_X + STAT_ROW_W).contains(&vx) {
        return None;
    }
    Some(VirtueHit::Row(((vy - ROW_TOP) / ROW_PITCH) as usize))
}

/// The mod's rules, from the rules crate (`src/systems/oblivionLeveling.js`).
pub trait VirtueRules {
    /// `canRaiseAttribute(key, stats, deltas, purse, settings)`.
    fn can_raise(&self, key: usize, deltas: &[i32; 8], purse: i32) -> bool;
    /// `canLowerAttribute(key, deltas)`.
    fn can_lower(&self, key: usize, deltas: &[i32; 8]) -> bool {
        deltas[key] > 0
    }
    /// `attributeOffset(key, settings)`: what one point of `key` costs from the purse.
    fn offset(&self, key: usize) -> i32;
}

/// The character the window reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VirtueSheet {
    pub level: u32,
    pub stats: [i32; 8],
    /// `levelBarProgress(entity)` and `levelRollUp`.
    pub bar: u32,
    pub roll_up: u32,
    /// `virtuePurse(stats, settings)`: the purse, clamped by the rules.
    pub purse: i32,
    pub max_updatable: u32,
}

/// What a press asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum VirtueRequest {
    Click,
    /// OK with the purse spent: the rules' `commitVirtueLevelUp` with these deltas.
    Commit([i32; 8]),
}

/// `VirtueLevelUpScreen`.
#[derive(Debug, Clone)]
pub struct VirtueLevelUp {
    pub sheet: VirtueSheet,
    pub purse: i32,
    pub deltas: [i32; 8],
    pub cursor: usize,
    pub refused: bool,
    pub done: bool,
}

const GOLD: [f64; 4] = [0.85, 0.72, 0.35, 1.0];
const WHITE: [f64; 4] = [0.9, 0.9, 0.85, 1.0];
const HOT: [f64; 4] = [1.0, 0.95, 0.6, 1.0];
const DIM: [f64; 4] = [0.5, 0.5, 0.45, 1.0];
const RED: [f64; 4] = [0.85, 0.35, 0.25, 1.0];
const SHADE: [f64; 4] = [0.04, 0.03, 0.02, 0.92];

impl VirtueLevelUp {
    pub fn new(sheet: VirtueSheet) -> VirtueLevelUp {
        VirtueLevelUp { purse: sheet.purse, sheet, deltas: [0; 8], cursor: 0, refused: false, done: false }
    }

    pub fn raise(&mut self, r: &dyn VirtueRules, key: usize) -> bool {
        if !r.can_raise(key, &self.deltas, self.purse) {
            return false;
        }
        self.deltas[key] += 1;
        self.purse -= r.offset(key);
        self.refused = false;
        true
    }

    pub fn lower(&mut self, r: &dyn VirtueRules, key: usize) -> bool {
        if !r.can_lower(key, &self.deltas) {
            return false;
        }
        self.deltas[key] -= 1;
        self.purse += r.offset(key);
        self.refused = false;
        true
    }

    /// OK: refused while points are left, else the commit (the window closes; the rules may still refuse it).
    pub fn confirm(&mut self) -> Option<VirtueRequest> {
        if self.purse != 0 {
            self.refused = true;
            return None;
        }
        self.done = true;
        Some(VirtueRequest::Commit(self.deltas))
    }

    /// `input(action)`: up, down, plus, minus (`char:-`), confirm.
    pub fn input(&mut self, r: &dyn VirtueRules, action: &str) -> Vec<VirtueRequest> {
        let k = self.cursor;
        let mut out = Vec::new();
        match action {
            "up" => self.cursor = (self.cursor + 7) % 8,
            "down" => self.cursor = (self.cursor + 1) % 8,
            "plus" if self.raise(r, k) => out.push(VirtueRequest::Click),
            "minus" | "char:-" if self.lower(r, k) => out.push(VirtueRequest::Click),
            "confirm" => out.extend(self.confirm()),
            _ => {}
        }
        out
    }

    /// `click(vx, vy)`: a row selects; the presses act on the selection. No hover (it dragged the selection).
    pub fn click(&mut self, r: &dyn VirtueRules, vx: f64, vy: f64) -> Vec<VirtueRequest> {
        let mut out = Vec::new();
        if self.done {
            return out;
        }
        let k = self.cursor;
        match level_up_hit_native(vx, vy) {
            Some(VirtueHit::Row(i)) => self.cursor = i,
            Some(VirtueHit::Press(Press::Ok)) => out.extend(self.confirm()),
            Some(VirtueHit::Press(Press::Plus)) if self.raise(r, k) => out.push(VirtueRequest::Click),
            Some(VirtueHit::Press(Press::Minus)) if self.lower(r, k) => out.push(VirtueRequest::Click),
            _ => {}
        }
        out
    }

    /// `rowMarkers`: (minus, plus) - a refused press is hidden, not greyed.
    pub fn row_markers(&self, r: &dyn VirtueRules, key: usize) -> (bool, bool) {
        (r.can_lower(key, &self.deltas), r.can_raise(key, &self.deltas, self.purse))
    }

    /// `cornered`: points left and no row takes another.
    pub fn cornered(&self, r: &dyn VirtueRules) -> bool {
        self.purse > 0 && !(0..8).any(|k| self.row_markers(r, k).1)
    }

    /// `rowText`.
    pub fn row_text(&self, r: &dyn VirtueRules, key: usize, selected: bool) -> String {
        let d = self.deltas[key];
        let (minus, plus) = self.row_markers(r, key);
        let cost = r.offset(key);
        let name = STAT_KEYS[key];
        let label = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
        format!(
            "{} {label:<13}{:>3}   {} {} {}{}",
            if selected { '>' } else { ' ' },
            self.sheet.stats[key] + d,
            if minus { '-' } else { ' ' },
            if d > 0 { format!("+{d}") } else { " 0".into() },
            if plus { '+' } else { ' ' },
            if cost > 1 { format!("   ({cost} per point)") } else { String::new() },
        )
    }

    pub fn draw(&self, out: &mut Quads, r: &dyn VirtueRules, font: &Font, width: f64, height: f64) -> Metrics {
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SHADE);
        let at = |out: &mut Quads, t: &str, x: f64, y: f64, c| {
            draw_text(out, font, t, m.ox + x * m.s, m.oy + y * m.s, m.s, c);
        };
        let centre = |out: &mut Quads, t: &str, y: f64, c| {
            at(out, t, (NATIVE_W - measure_text(&font.fnt, t)) / 2.0, y, c);
        };
        centre(out, &format!("LEVEL {}!", self.sheet.level), 16.0, GOLD);
        centre(out, &choose_attributes_label(self.sheet.max_updatable), 28.0, WHITE);
        centre(out, &format!("{REMAINING_POINTS_LABEL}: {}", self.purse), 40.0, GOLD);
        for k in 0..8 {
            let on = k == self.cursor;
            at(out, &self.row_text(r, k, on), ROW_X, ROW_TOP + k as f64 * ROW_PITCH, if on { HOT } else { WHITE });
        }
        let (minus, plus) = self.row_markers(r, self.cursor);
        at(out, "[ - ]", MINUS_X, PRESS_Y, if minus { WHITE } else { DIM });
        at(out, "[ + ]", PLUS_X, PRESS_Y, if plus { WHITE } else { DIM });
        at(out, "[ OK ]", OK_X, PRESS_Y, if self.purse == 0 { HOT } else { DIM });
        let carried =
            if self.sheet.roll_up > 0 { format!("  (+{} carried)", self.sheet.roll_up) } else { String::new() };
        at(
            out,
            &format!("bar {}/{}{carried}", self.sheet.bar, crate::leveling::LEVELUP_TOTAL),
            ROW_X,
            PRESS_Y + 12.0,
            DIM,
        );
        if self.refused {
            centre(out, REMAINING_POINTS_ERROR, PRESS_Y + 24.0, RED);
            if self.cornered(r) {
                centre(out, TAKE_ONE_BACK_HINT, PRESS_Y + 34.0, WHITE);
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five a row at most, luck costs 2.
    struct Rules;
    impl VirtueRules for Rules {
        fn can_raise(&self, key: usize, d: &[i32; 8], purse: i32) -> bool {
            d[key] < 5 && purse >= self.offset(key)
        }
        fn offset(&self, key: usize) -> i32 {
            if key == 7 {
                2
            } else {
                1
            }
        }
    }

    fn screen(purse: i32) -> VirtueLevelUp {
        VirtueLevelUp::new(VirtueSheet { level: 4, stats: [50; 8], purse, max_updatable: 3, ..Default::default() })
    }

    #[test]
    fn hit_table() {
        assert_eq!(level_up_hit_native(41.0, 57.0), Some(VirtueHit::Row(0)));
        assert_eq!(level_up_hit_native(41.0, 56.0 + 95.0), Some(VirtueHit::Row(7)));
        assert_eq!(level_up_hit_native(121.0, PRESS_Y + 1.0), Some(VirtueHit::Press(Press::Ok)));
        assert_eq!(level_up_hit_native(113.0, PRESS_Y + 1.0), None);
    }

    #[test]
    fn spend_refuse_commit() {
        let mut s = screen(2);
        assert!(s.input(&Rules, "confirm").is_empty());
        assert!(s.refused);
        assert_eq!(s.input(&Rules, "plus"), vec![VirtueRequest::Click]);
        s.input(&Rules, "up"); // luck
        assert!(s.input(&Rules, "plus").is_empty(), "1 left, luck costs 2");
        assert!(!s.cornered(&Rules));
        s.input(&Rules, "down");
        s.input(&Rules, "plus");
        let mut d = [0; 8];
        d[0] = 2;
        assert_eq!(s.input(&Rules, "confirm"), vec![VirtueRequest::Commit(d)]);
    }

    #[test]
    fn row_text_pads_thirteen() {
        let s = screen(3);
        assert_eq!(s.row_text(&Rules, 1, true), "> Intelligence  50      0 +");
        assert_eq!(s.row_text(&Rules, 7, false), "  Luck          50      0 +   (2 per point)");
    }
}
