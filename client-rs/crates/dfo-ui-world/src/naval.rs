//! The naval screens, ported from `src/ui/naval`: the helm's readout and the ships' tags ([`hud`], navalHud.js), a
//! taken ship's window ([`plunder`], navalPlunderWindow.js), the shipwright's, harbourmaster's and exchange's window
//! ([`yard`], navalYardWindow.js) and the doors that open them one at a time ([`doors`], navalPlunderDoor.js).
//!
//! Every number shown (a price, a share, a count) comes in on the state; the screens only word and lay it out.

pub mod doors;
pub mod hud;
pub mod plunder;
pub mod yard;

use dfo_ui::text::{wrap_text, Font};

use crate::kit::{Cell, PageHit, PageView, Row, Tone};

/// A whole number with en-US thousands commas, as `Math.round(n).toLocaleString('en-US')`.
pub fn thousands(n: f64) -> String {
    let v = js_round(n) as i64;
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `"{n} gold"` with thousands commas.
pub fn gold(n: f64) -> String {
    format!("{} gold", thousands(n))
}

/// JS `Math.round`: halves go up.
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `n word` or `n words`.
pub fn plural(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The first letter raised.
pub fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A page-kit view with the request each row's cells answer, for the DOM windows drawn on the page kit.
#[derive(Debug, Clone, PartialEq)]
pub struct ActPage<R> {
    pub view: PageView,
    /// Per row, per cell: what a press on it asks.
    pub acts: Vec<Vec<Option<R>>>,
}

impl<R: Clone> Default for ActPage<R> {
    fn default() -> Self {
        ActPage { view: PageView::default(), acts: Vec::new() }
    }
}

impl<R: Clone> ActPage<R> {
    pub fn push(&mut self, mut row: Row, acts: Vec<Option<R>>) {
        // the classic faces have no middle dot: the JS's " · " separators read as dashes
        row.label = row.label.replace('\u{b7}', "-");
        self.view.rows.push(row);
        self.acts.push(acts);
    }

    /// A row that answers nothing.
    pub fn row(&mut self, row: Row) {
        self.push(row, Vec::new());
    }

    /// A long text as wrapped rows of `tone`, each no wider than `w` virtual px.
    pub fn text(&mut self, font: &Font, text: &str, tone: Tone, w: f64) {
        for line in wrap_text(&font.fnt, text, w) {
            self.row(Row { label: line, tone, ..Row::default() });
        }
    }

    /// A row with one button cell.
    pub fn button(&mut self, label: impl Into<String>, press: impl Into<String>, enabled: bool, req: R) {
        let row = Row::plain(label, vec![Cell::Button { label: press.into(), enabled }]);
        self.push(row, vec![enabled.then_some(req)]);
    }

    /// What a page hit on this view asks.
    pub fn request(&self, hit: PageHit) -> Option<R> {
        match hit {
            PageHit::Cell { row, cell, .. } => self.acts.get(row)?.get(cell)?.clone(),
            _ => None,
        }
    }
}

/// The page kit's label room on a page without tabs, and with them.
pub const WIDE_LABEL_W: f64 = 300.0;
pub const RAILED_LABEL_W: f64 = 228.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_match_en_us() {
        assert_eq!(thousands(0.0), "0");
        assert_eq!(thousands(999.5), "1,000");
        assert_eq!(thousands(1234567.0), "1,234,567");
        assert_eq!(gold(-2500.0), "-2,500 gold");
        assert_eq!(cap_first("the Veil"), "The Veil");
    }
}
