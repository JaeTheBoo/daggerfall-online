//! The tavern (`src/ui/enhanced/enhancedTavern.js`, `mountEnhancedTavern`): the 460px panel - the building's name,
//! then one of three screens: the main presses under the innkeeper's greeting (Rent a room, Talk, Food & drink, Card
//! pack, Leave), the room's how-many-days field, or the food menu (its headers and its rows with their prices); and
//! the box over it (a Yes/No question or a line with OK).
//!
//! The menu's rows, the card pack's price and every box's words are the tavern law's (the app hands them in); the
//! pure words are ported: the greeting, the press words, the price word.
//!
//! Departure: a box with no buttons (the enhanced notice panel's) is drawn as the box with OK; the app may route
//! it to the notice panel instead.

use super::common::{ask, finish, fit, window, Key, ACT_H};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// `greeting`: named after the building, and the room the player already holds.
pub fn greeting(name: Option<&str>, has_room: bool) -> String {
    let name = name.filter(|n| !n.is_empty()).unwrap_or("the tavern");
    if has_room {
        format!("Welcome back to {name}. Your room is still yours.")
    } else {
        format!("Welcome to {name}. What can I get you?")
    }
}

/// The card pack's press (`mainButtons`).
pub fn card_pack_label(price: u64) -> String {
    format!("Card pack ({price} gold)")
}

/// A menu row's price (`foodMenu`).
pub fn price_text(price: u64) -> String {
    format!("{price} gp")
}

/// A menu header as drawn: the dashes round it trimmed.
pub fn header_text(raw: &str) -> String {
    raw.trim_matches(|ch: char| ch.is_whitespace() || ch == '-').to_string()
}

/// The menu's name for a classic line: its price in brackets cut off (`openFood`).
pub fn menu_name(line: &str) -> String {
    let t = line.trim_end();
    match t.rfind('(') {
        Some(i) if t.ends_with(')') => t[..i].trim_end().to_string(),
        _ => t.to_string(),
    }
}

pub const MAIN_PRESSES: [&str; 3] = ["Rent a room", "Talk", "Food & drink"];
pub const DAYS_FALLBACK: &str = "How many days?";

/// A row of the food menu.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuRow {
    Header(String),
    Item { name: String, price: u64 },
}

/// Which screen stands.
#[derive(Debug, Clone, PartialEq)]
pub enum TavernScreen {
    Main {
        has_room: bool,
        pack_price: u64,
    },
    /// The room's question (the law's words) and the field's text.
    Room {
        ask: String,
        days: String,
    },
    Menu(Vec<MenuRow>),
}

/// The tavern, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct TavernData {
    pub name: Option<String>,
    pub screen: TavernScreen,
    /// A box: its lines and whether it asks Yes/No.
    pub boxed: Option<(Vec<String>, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TavernRequest {
    Room,
    Talk,
    Food,
    CardPack,
    Leave,
    Rent,
    Back,
    /// A menu row, by its index in the rows (headers counted).
    Pick(usize),
    Yes,
    No,
    /// OK on a line, or a press outside while a box stands.
    Dismiss,
    Inside,
}

/// The tavern, built: `.tavern-shell .px-win` (460px, as tall as it needs up to 560).
pub fn sheet(v: &View, d: &TavernData) -> Sheet<TavernRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    s.hit(v.screen(), if d.boxed.is_some() { TavernRequest::Inside } else { TavernRequest::Leave });
    let lh = v.measure.line_h(Face::Small);
    let content_h = match &d.screen {
        TavernScreen::Main { .. } => 2.0 * lh + 16.0 + 5.0 * ACT_H + 4.0 * 10.0,
        TavernScreen::Room { .. } => 2.0 * lh + 14.0 + ACT_H + 14.0 + ACT_H,
        TavernScreen::Menu(rows) => rows.len() as f64 * 36.0 + 12.0 + ACT_H,
    };
    let win =
        window(&mut s, v, 460.0_f64.min(v.w * 0.92), (52.0 + 18.0 + content_h + 22.0).min(560.0_f64.min(v.h * 0.82)));
    s.hit(win, TavernRequest::Inside);
    let (top, body) = win.cut_top(52.0);
    s.boxed(top, Role::Header, Look::REST);
    s.label(
        v,
        top,
        &fit(v, Face::Body, &d.name.clone().unwrap_or("The Tavern".into()).to_uppercase(), top.w - 24.0),
        Face::Body,
        k.brass(),
    );
    let col = Rect::new(body.x + 22.0, body.y + 18.0, body.w - 44.0, body.h - 40.0);
    let mut y = col.y;
    let press = |s: &mut Sheet<TavernRequest>, r: Rect, word: &str, role: Role, req: TavernRequest| {
        let look = v.look_at(r);
        s.boxed(r, role, look);
        s.label(v, r, &fit(v, Face::Small, &word.to_uppercase(), r.w - 12.0), Face::Small, k.ink(role, look));
        s.hit(r, req);
    };
    match &d.screen {
        TavernScreen::Main { has_room, pack_price } => {
            let g = greeting(d.name.as_deref(), *has_room);
            y += s.para(v, Rect::new(col.x, y, col.w, 0.0), &g, Face::Small, k.tinted(c("#c9bfa0"))) + 16.0;
            let words = [
                (MAIN_PRESSES[0].to_string(), TavernRequest::Room),
                (MAIN_PRESSES[1].to_string(), TavernRequest::Talk),
                (MAIN_PRESSES[2].to_string(), TavernRequest::Food),
                (card_pack_label(*pack_price), TavernRequest::CardPack),
                ("Leave".to_string(), TavernRequest::Leave),
            ];
            for (word, req) in words {
                let r = Rect::new(col.x, y, col.w, ACT_H);
                if r.bottom() > col.bottom() + 0.5 {
                    break;
                }
                press(&mut s, r, &word, Role::Button, req);
                y += ACT_H + 10.0;
            }
        }
        TavernScreen::Room { ask: question, days } => {
            y += s.para(v, Rect::new(col.x, y, col.w, 0.0), question, Face::Small, k.dim()) + 14.0;
            let go_w = (v.measure.width(Face::Small, "RENT") + 40.0).ceil();
            let field = Rect::new(col.x, y, col.w - go_w - 10.0, ACT_H);
            s.boxed(field, Role::Input, Look { focus: true, ..Look::REST });
            s.text(field.x + 10.0, field.y + (ACT_H - lh) / 2.0, days.clone(), Face::Small, k.body(), Align::Left);
            press(&mut s, Rect::new(field.right() + 10.0, y, go_w, ACT_H), "Rent", Role::Primary, TavernRequest::Rent);
            y += ACT_H + 14.0;
            let bw = (v.measure.width(Face::Small, "BACK") + 40.0).ceil();
            press(&mut s, Rect::new(col.x, y, bw, ACT_H), "Back", Role::Button, TavernRequest::Back);
        }
        TavernScreen::Menu(rows) => {
            let foot = col.bottom() - ACT_H;
            for (i, row) in rows.iter().enumerate() {
                if y + 32.0 > foot - 8.0 {
                    break;
                }
                match row {
                    MenuRow::Header(t) => {
                        s.text(col.x, y + 12.0, header_text(t).to_uppercase(), Face::Small, k.dim(), Align::Left);
                        y += 32.0;
                    }
                    MenuRow::Item { name, price } => {
                        let r = Rect::new(col.x, y, col.w, 32.0);
                        let look = v.look_at(r);
                        s.boxed(r, Role::ListRow, look);
                        let p = price_text(*price);
                        let pw = v.measure.width(Face::Small, &p);
                        s.text(
                            r.x + 8.0,
                            r.y + (32.0 - lh) / 2.0,
                            fit(v, Face::Small, name, r.w - pw - 28.0),
                            Face::Small,
                            k.ink(Role::ListRow, look),
                            Align::Left,
                        );
                        s.text(r.right() - 8.0, r.y + (32.0 - lh) / 2.0, p, Face::Small, k.brass(), Align::Right);
                        s.hit(r, TavernRequest::Pick(i));
                        y += 36.0;
                    }
                }
            }
            let bw = (v.measure.width(Face::Small, "BACK") + 40.0).ceil();
            press(&mut s, Rect::new(col.x, foot, bw, ACT_H), "Back", Role::Button, TavernRequest::Back);
        }
    }
    if let Some((lines, yes_no)) = &d.boxed {
        s.hit(v.screen(), TavernRequest::Inside);
        if *yes_no {
            ask(&mut s, v, win, lines, ("Yes", TavernRequest::Yes), Some(TavernRequest::No));
        } else {
            ask(&mut s, v, win, lines, ("OK", TavernRequest::Dismiss), None);
        }
    }
    finish(v, s)
}

/// The tavern's keys (`onKey`): Y / N / Back / Enter on a box; Back steps out of the menu or the room, then leaves.
pub fn key(d: &TavernData, k: Key) -> Option<TavernRequest> {
    if let Some((_, yes_no)) = &d.boxed {
        return match k {
            Key::Yes if *yes_no => Some(TavernRequest::Yes),
            Key::No | Key::Back if *yes_no => Some(TavernRequest::No),
            Key::Back | Key::Enter if !yes_no => Some(TavernRequest::Dismiss),
            _ => None,
        };
    }
    match (k, &d.screen) {
        (Key::Back, TavernScreen::Main { .. }) => Some(TavernRequest::Leave),
        (Key::Back, _) => Some(TavernRequest::Back),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn every_screen_keeps_inside_and_presses_land() {
        let m = MonoMeasure { glyph: 7.0 };
        let screens = [
            TavernScreen::Main { has_room: false, pack_price: 25 },
            TavernScreen::Room { ask: "How many days?".into(), days: "3".into() },
            TavernScreen::Menu(vec![
                MenuRow::Header("- Food -".into()),
                MenuRow::Item { name: "Roast fowl".into(), price: 6 },
            ]),
        ];
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            for sc in &screens {
                let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
                let d = TavernData { name: Some("The Bawdy Dragon".into()), screen: sc.clone(), boxed: None };
                let s = sheet(&v, &d);
                assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
                let want = match sc {
                    TavernScreen::Main { .. } => TavernRequest::Leave,
                    TavernScreen::Room { .. } => TavernRequest::Rent,
                    TavernScreen::Menu(_) => TavernRequest::Pick(1),
                };
                let (r, _) = s.hits().into_iter().rev().find(|(_, q)| *q == want).expect("press");
                assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(want));
            }
        }
    }

    #[test]
    fn words_and_keys() {
        assert_eq!(greeting(None, false), "Welcome to the tavern. What can I get you?");
        assert_eq!(greeting(Some("The Rusty Mug"), true), "Welcome back to The Rusty Mug. Your room is still yours.");
        assert_eq!(header_text("  - Drinks -  "), "Drinks");
        assert_eq!(menu_name("Ale (1 gold)"), "Ale");
        let d = TavernData { name: None, screen: TavernScreen::Menu(vec![]), boxed: None };
        assert_eq!(key(&d, Key::Back), Some(TavernRequest::Back));
        let d = TavernData { boxed: Some((vec!["Rent?".into()], true)), ..d };
        assert_eq!(key(&d, Key::Yes), Some(TavernRequest::Yes));
    }
}
