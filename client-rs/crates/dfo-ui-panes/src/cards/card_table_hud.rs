//! The card table's panel (`src/ui/card/cardTableHud.js` `createCardTableHud`): the header with its fold, the note,
//! the seats (name, stack, bet, cards), the board and its pot, the line, the buy-in's or the raise's slider with its
//! quick picks, the presses and the log. It paints dfo-arena's [`HudModel`] (`cardHudModel`) and answers presses as
//! [`CardPress`]; the table decides (CLIENT-DECIDES nothing).
//!
//! Departures: a card is its words (`cardFace`'s `text`, the JS's own fallback without a canvas) on a plate in its
//! crown's colour, not its painted face; the slider steps by the arrow keys and the - / + presses, not a range input.

use dfo_arena::card::hud::{HudAction, HudModel};
use dfo_arena::card::law::is_card;
use dfo_intent::UiAsk;
use dfo_ui_enhanced::kit::{Ink, Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// `PANEL_CARD_W`, `PANEL_CARD_H`.
pub const PANEL_CARD_W: f64 = 32.0;
pub const PANEL_CARD_H: f64 = 45.0;
/// src/render/cardFaces.js SUIT_CROWNS: the crowns and their colours, in suit order.
pub const SUIT_CROWNS: [(&str, &str); 4] =
    [("Orsinium", "#2f5a2a"), ("Sentinel", "#9a5c08"), ("Wayrest", "#a3141e"), ("Daggerfall", "#1d3f8a")];
const RANKS: &[u8; 13] = b"23456789TJQKA";
/// `PRIMARY_ACTS`, `QUIET_ACTS`.
const PRIMARY_ACTS: [&str; 3] = ["deal", "check", "call"];

/// `cardFace`'s words: "K Daggerfall", or none for a card face down.
pub fn card_text(c: i64) -> Option<(String, &'static str)> {
    if !is_card(c) {
        return None;
    }
    let r = RANKS[(c % 13) as usize];
    let rank = if r == b'T' { "10".to_string() } else { (r as char).to_string() };
    let (crown, colour) = SUIT_CROWNS[(c / 13) as usize];
    Some((format!("{rank} {crown}"), colour))
}

/// `onPress(id, value)`: 'deal' with the buy-in, 'raise' with its total, the rest bare.
#[derive(Debug, Clone, PartialEq)]
pub struct CardPress {
    pub id: String,
    pub value: Option<i64>,
}

impl CardPress {
    pub fn ask(&self) -> UiAsk {
        UiAsk {
            screen: "cardTable".into(),
            verb: self.id.clone(),
            args: self.value.map(|v| vec![v.to_string()]).unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TableHit {
    Fold,
    Act(String),
    /// A quick pick: the slider to this amount.
    Pick(i64),
    /// The slider stepped down or up.
    Step(i32),
}

/// The panel's own state: the slider (`sliderValue`) and the fold (`collapsed`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardTableHud {
    pub slider: Option<i64>,
    pub collapsed: bool,
}

/// The slider the model offers: (min, max, step, start).
fn slider_of(m: &HudModel) -> Option<(i64, i64, i64, i64)> {
    if let Some(b) = &m.buy_in {
        return Some((b.min, b.max, 1, b.value));
    }
    m.actions.iter().find(|a| a.id == "raise").map(|a| {
        let (min, max) = (a.min.unwrap_or(0.0) as i64, a.max.unwrap_or(0.0) as i64);
        (min, max, a.step.unwrap_or(1.0).max(1.0) as i64, min)
    })
}

fn pick_of(p: &serde_json::Value) -> Option<(String, i64)> {
    let label = p.get("label")?.as_str()?.to_string();
    let v = p.get("value").or_else(|| p.get("to"))?.as_f64()? as i64;
    Some((label, v))
}

impl CardTableHud {
    /// The slider's amount now, kept inside the model's range.
    pub fn amount(&self, m: &HudModel) -> Option<i64> {
        let (min, max, _, start) = slider_of(m)?;
        Some(self.slider.unwrap_or(start).clamp(min, max.max(min)))
    }

    /// A press: the fold flips, a pick or a step moves the slider, an act answers (deal with the buy-in, raise with
    /// its total).
    pub fn press(&mut self, h: &TableHit, m: &HudModel) -> Option<CardPress> {
        match h {
            TableHit::Fold => self.collapsed = !self.collapsed,
            TableHit::Pick(v) => self.slider = Some(*v),
            TableHit::Step(d) => {
                let (min, max, step, _) = slider_of(m)?;
                let now = self.amount(m)?;
                self.slider = Some((now + i64::from(*d) * step).clamp(min, max.max(min)));
            }
            TableHit::Act(id) => {
                let a = m.actions.iter().find(|a| &a.id == id && a.enabled)?;
                let value = match a.id.as_str() {
                    "deal" | "raise" => self.amount(m),
                    _ => None,
                };
                return Some(CardPress { id: a.id.clone(), value });
            }
        }
        None
    }

    /// The range input's keys: the arrows step the slider.
    pub fn key(&mut self, code: &str, m: &HudModel) -> bool {
        let d = match code {
            "ArrowLeft" | "ArrowDown" => -1,
            "ArrowRight" | "ArrowUp" => 1,
            _ => return false,
        };
        self.press(&TableHit::Step(d), m);
        true
    }

    /// The panel at the screen's foot (`.dfcards`: centred 18px above the bottom; past 1000px wide, 430px at the right).
    pub fn sheet(&self, v: &View, m: &HudModel) -> Sheet<TableHit> {
        let ink = |css: &str| Ink { color: c(css), shadow: None, outline: false };
        let (bone, gold, word) = ("#efe8d6", "#f3cf86", "#c9bfa8");
        let w = if v.w >= 1000.0 { 430.0 } else { (v.w - 32.0).min(760.0).max((v.w - 32.0).min(520.0)) };
        let pad = 12.0;
        let iw = w - 2.0 * pad;
        // a dry layout to know the height, then the real one
        let mut body = Sheet::new();
        let foot = self.body(v, m, &mut body, pad, pad, iw, ink, (bone, gold, word));
        let h = foot + pad;
        let (x, y) = if v.w >= 1000.0 { (v.w - 16.0 - w, v.h - 18.0 - h) } else { ((v.w - w) / 2.0, v.h - 18.0 - h) };
        let mut s = Sheet::new();
        let r = Rect::new(x.round(), y.max(8.0).round(), w, h);
        s.boxed(r, Role::Window, Look::REST);
        self.body(v, m, &mut s, r.x + pad, r.y + pad, iw, ink, (bone, gold, word));
        s
    }

    #[allow(clippy::too_many_arguments)]
    fn body(
        &self,
        v: &View,
        m: &HudModel,
        s: &mut Sheet<TableHit>,
        x0: f64,
        y0: f64,
        w: f64,
        ink: impl Fn(&str) -> Ink,
        (bone, gold, word): (&str, &str, &str),
    ) -> f64 {
        let mut y = y0;
        let line = 18.0;
        s.text(x0, y + 14.0, m.title.as_str(), Face::Body, ink(gold), Align::Left);
        let fold = Rect::new(x0 + w - 22.0, y, 22.0, 20.0);
        s.button(v, fold, if self.collapsed { "+" } else { "-" }, Role::Tile, Look::REST, TableHit::Fold);
        y += 24.0;
        if let (Some(note), false) = (&m.note, self.collapsed) {
            y = s.para(v, Rect::new(x0, y, w, line), note, Face::Small, ink(word)) + 4.0;
        }
        let cards = |s: &mut Sheet<TableHit>, x: f64, y: f64, list: &[i64]| {
            let mut cx = x;
            for &card in list {
                let r = Rect::new(cx, y, PANEL_CARD_W, PANEL_CARD_H);
                match card_text(card) {
                    Some((t, colour)) => {
                        s.fill(r, c("#f4ecd8"));
                        let rank = t.split(' ').next().unwrap_or("").to_string();
                        s.text(cx + PANEL_CARD_W / 2.0, y + 18.0, rank, Face::Body, ink(colour), Align::Centre);
                        let crown =
                            t.split(' ').nth(1).map(|w| w.chars().take(3).collect::<String>()).unwrap_or_default();
                        s.text(cx + PANEL_CARD_W / 2.0, y + 36.0, crown, Face::Small, ink(colour), Align::Centre);
                    }
                    None => s.fill(r, c("#5a1e1e")),
                }
                cx += PANEL_CARD_W + 4.0;
            }
        };
        if let (Some(seats), false) = (&m.seats, self.collapsed) {
            let n = seats.len().max(1) as f64;
            let per_row = ((w + 6.0) / 96.0).floor().max(1.0).min(n);
            let sw = (w - 6.0 * (per_row - 1.0)) / per_row;
            let sh = 18.0 + 16.0 + PANEL_CARD_H + 10.0;
            for (i, seat) in seats.iter().enumerate() {
                let (col, row) = ((i as f64) % per_row, ((i as f64) / per_row).floor());
                let r = Rect::new(x0 + col * (sw + 6.0), y + row * (sh + 6.0), sw, sh);
                let look = Look { on: seat.you || seat.state == "won", focus: seat.state == "to act", ..Look::REST };
                let faded = matches!(seat.state.as_str(), "folded" | "gone" | "out");
                s.boxed(r, Role::Panel, Look { disabled: faded, ..look });
                let name = seat.name.as_str().map(String::from).unwrap_or_else(|| seat.name.to_string());
                let state = if !seat.state.is_empty() && seat.state != "to act" {
                    format!(" ({})", seat.state)
                } else {
                    String::new()
                };
                let nm = format!("{}{name}{state}", if seat.button { "* " } else { "" });
                let nc = if seat.you || seat.state == "won" { gold } else { bone };
                s.text(r.x + 6.0, r.y + 15.0, nm, Face::Small, ink(nc), Align::Left);
                let bet = seat.bet.as_f64().filter(|b| *b != 0.0).map(|b| format!(" - in {b}")).unwrap_or_default();
                s.text(r.x + 6.0, r.y + 31.0, format!("{}{bet}", seat.stack), Face::Small, ink(word), Align::Left);
                cards(s, r.x + 6.0, r.y + 36.0, &seat.cards);
            }
            let rows = (n / per_row).ceil();
            y += rows * (sh + 6.0);
            let board = Rect::new(x0, y, w, PANEL_CARD_H + 10.0);
            s.boxed(board, Role::Panel, Look::REST);
            cards(s, x0 + 6.0, y + 5.0, m.board.as_deref().unwrap_or(&[]));
            let street = m
                .street
                .as_deref()
                .filter(|s| *s != "preflop")
                .map(|st| format!("{}{} - ", st[..1].to_uppercase(), &st[1..]))
                .unwrap_or_default();
            let pot = format!("{street}Pot {}", m.pot.unwrap_or(0.0));
            s.text(x0 + w - 8.0, y + 30.0, pot, Face::Body, ink(gold), Align::Right);
            y += PANEL_CARD_H + 16.0;
        }
        let tone = match m.tone.as_deref() {
            Some("warn") => "#d0604f",
            Some("turn") => gold,
            _ => bone,
        };
        y = s.para(v, Rect::new(x0, y, w, line), &m.message, Face::Body, ink(tone)) + 6.0;
        let amount = self.amount(m);
        let unit = |a: i64| if m.unit.is_empty() { a.to_string() } else { format!("{a} {}", m.unit) };
        let slider_row =
            |s: &mut Sheet<TableHit>, y: f64, lead: Option<(String, String)>, picks: Vec<(String, i64)>| {
                let mut x = x0;
                s.button(v, Rect::new(x, y, 26.0, 22.0), "-", Role::Tile, Look::REST, TableHit::Step(-1));
                x += 30.0;
                if let Some((label, id)) = lead {
                    let bw = v.measure.width(Face::Small, &label) + 20.0;
                    s.button(v, Rect::new(x, y, bw, 22.0), &label, Role::Button, Look::REST, TableHit::Act(id));
                    x += bw + 4.0;
                } else if let Some(a) = amount {
                    let t = unit(a);
                    s.text(x, y + 15.0, t.as_str(), Face::Body, ink(gold), Align::Left);
                    x += v.measure.width(Face::Body, &t) + 8.0;
                }
                s.button(v, Rect::new(x, y, 26.0, 22.0), "+", Role::Tile, Look::REST, TableHit::Step(1));
                x += 30.0;
                for (label, to) in picks {
                    let bw = v.measure.width(Face::Small, &label) + 16.0;
                    s.button(v, Rect::new(x, y, bw, 22.0), &label, Role::Tile, Look::REST, TableHit::Pick(to));
                    x += bw + 4.0;
                }
            };
        if let Some(b) = &m.buy_in {
            slider_row(s, y, None, b.picks.iter().filter_map(pick_of).collect());
            y += 28.0;
        }
        let mut x = x0;
        for a in &m.actions {
            if a.id == "raise" {
                if x > x0 {
                    y += 28.0;
                    x = x0;
                }
                let picks = a.picks.iter().flatten().filter_map(pick_of).collect();
                slider_row(s, y, Some((format!("{} {}", a.label, amount.unwrap_or(0)), a.id.clone())), picks);
                y += 28.0;
                continue;
            }
            let bw = v.measure.width(Face::Small, &a.label) + 24.0;
            if x + bw > x0 + w {
                y += 28.0;
                x = x0;
            }
            let role = if PRIMARY_ACTS.contains(&a.id.as_str()) { Role::Primary } else { Role::Button };
            let look = Look { disabled: !a.enabled, ..Look::REST };
            s.button(v, Rect::new(x, y, bw, 24.0), &a.label, role, look, TableHit::Act(a.id.clone()));
            x += bw + 6.0;
        }
        y += 30.0;
        if let (Some(log), false) = (&m.log, self.collapsed) {
            for l in log {
                y = s.para(v, Rect::new(x0, y, w, 14.0), l, Face::Small, ink(word));
            }
        }
        y
    }
}

/// The action the model names, for a host that maps keys to presses.
pub fn action<'a>(m: &'a HudModel, id: &str) -> Option<&'a HudAction> {
    m.actions.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_arena::card::hud::HudBuyIn;

    fn model() -> HudModel {
        HudModel {
            phase: "buyin".into(),
            title: "Card table - 1/2 gold".into(),
            note: None,
            unit: "gold".into(),
            tone: None,
            buy_in: Some(HudBuyIn { min: 40, max: 200, value: 80, picks: vec![] }),
            message: "Buy in for 40-200 gold.".into(),
            actions: vec![HudAction {
                id: "deal".into(),
                label: "Deal me in".into(),
                enabled: true,
                min: None,
                max: None,
                step: None,
                picks: None,
                to: None,
            }],
            seats: None,
            pot: None,
            board: None,
            street: None,
            log: None,
        }
    }

    #[test]
    fn the_buy_in_slider_deals_its_amount() {
        let m = model();
        let mut h = CardTableHud::default();
        assert_eq!(h.amount(&m), Some(80));
        h.key("ArrowRight", &m);
        h.press(&TableHit::Pick(500), &m);
        assert_eq!(h.amount(&m), Some(200));
        let p = h.press(&TableHit::Act("deal".into()), &m).unwrap();
        assert_eq!(p, CardPress { id: "deal".into(), value: Some(200) });
        assert_eq!(p.ask().args, vec!["200".to_string()]);
        assert_eq!(card_text(12 + 39).unwrap().0, "A Daggerfall");
        assert_eq!(card_text(8).unwrap().0, "10 Orsinium");
    }
}
