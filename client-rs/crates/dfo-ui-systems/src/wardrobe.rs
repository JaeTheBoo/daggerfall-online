//! The Wardrobe (`src/ui/wardrobe/wardrobeWindow.js`, opened by `src/ui/wardrobe/wardrobeDoor.js`, its figure by
//! `src/ui/wardrobe/wardrobePreview.js`): the worn pieces that can take a look, the one picked with its own look and every collected
//! look of its kind, each with its fee and a Wear press; a look's name tries it on in the preview first.
//!
//! Drawn with the [`page`](dfo_ui::page) kit: the pieces are the rail, the picked piece's looks the rows, the purse the
//! foot. The preview figure is the caller's picture (the game draws the character), drawn under the rail. What a look
//! costs and whether it may be worn are the rules' ([`WardrobeState`]); presses return [`WardrobeRequest`]s.

use dfo_ui::hud::Art;
use dfo_ui::native::draw_img_crop;
use dfo_ui::page::{fit, Cell, Page, PageHit, Row, Tone, RAIL, TAB_H};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::collections::{classic, num, press_cell, wrap_rows, Built};

/// `WARDROBE_WORDS`.
pub mod words {
    use super::num;
    pub const TITLE: &str = "Wardrobe";
    pub const SUB: &str = "Give a piece you wear any look of its kind you have collected. Only how it looks changes.";
    pub const CLOSE: &str = "Close";
    pub const OWN: &str = "Its own look";
    pub const OWN_NOW: &str = "Own look";
    pub const WEAR: &str = "Wear";
    pub const WORN: &str = "Worn";
    pub const FREE: &str = "Free";
    pub const NONE: &str = "You wear nothing that can take a look. Armour, shields and weapons can.";
    pub const NO_LOOKS: &str = "You have collected no other look of this kind yet. Every piece you hold adds its look.";
    pub const PREVIEW: &str = "Preview";
    pub fn purse(gold: i64) -> String {
        format!("{} gold", num(gold))
    }
    pub fn fee(gold: i64) -> String {
        format!("{} gold", num(gold))
    }
    pub fn need(n: i64) -> String {
        format!("Need {} more gold", num(n))
    }
    pub fn kind_count(kind: &str, held: i64, total: i64) -> String {
        format!("{kind}: {} of {} looks collected", num(held), num(total))
    }
    pub fn done(piece: &str, look: &str) -> String {
        format!("{piece} now looks like {look}.")
    }
    pub fn cleared(piece: &str) -> String {
        format!("{piece} has its own look again.")
    }
}

/// `wardrobeRefusal`: why a Wear is refused, by the law's word.
pub fn wardrobe_refusal(why: &str) -> &'static str {
    match why {
        "gold" => "Not enough gold",
        "worn" => "You no longer wear that piece",
        "same" => "It already wears that look",
        "uncollected" => "You have not collected that look",
        _ => "That look does not fit this piece",
    }
}

/// src/scenes/wardrobeCounter.js WARDROBE_ROW: the shop popup's row that opens the Wardrobe.
pub const WARDROBE_ROW: &str = "Wardrobe";

/// src/systems/shopStock.js isShop: the nine shop kinds (BUILDING_TYPES: Alchemist, Armorer, Bookseller, ClothingStore,
/// FurnitureStore, GemStore, GeneralStore, PawnShop, WeaponSmith).
pub fn is_shop(building_type: i64) -> bool {
    matches!(building_type, 0 | 2 | 5 | 6 | 7 | 8 | 9 | 12 | 13)
}

/// src/systems/appearances.js isWardrobeShop: a Clothing Store, an Armorer or a Weaponsmith.
pub fn is_wardrobe_shop(building_type: i64) -> bool {
    matches!(building_type, 6 | 2 | 13)
}

/// src/scenes/shopRows.js `of`: the extra rows a shop popup carries in a building of `building_type` (dfo-intent's `Shop.portal`
/// and `Shop.wardrobe`): the Portal Stone's at every shop (`portal_row` its label, priced by the server), the
/// Wardrobe's at the three. Elsewhere, neither.
pub fn shop_rows(building_type: i64, portal_row: &str) -> (Option<String>, Option<String>) {
    (
        is_shop(building_type).then(|| portal_row.to_string()),
        is_wardrobe_shop(building_type).then(|| WARDROBE_ROW.to_string()),
    )
}

/// A worn piece that can take a look (`wardrobePieces`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WardrobePiece {
    pub name: String,
    /// `slotName`.
    pub slot: String,
    /// `lookLine`: the look it wears now, None its own.
    pub look_now: Option<String>,
}

/// One collected look of the picked piece's kind.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookOffer {
    pub name: String,
    /// `wardrobeFee`, the rules' figure.
    pub fee: i64,
    /// The piece wears it now.
    pub on: bool,
    /// `wearRefusal`'s word, None when it may be worn.
    pub why: Option<String>,
}

/// The picked piece's card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WardrobeCard {
    /// `kindName`, held, total (`lookGroups`).
    pub kind_count: Option<(String, i64, i64)>,
    /// The piece wears another look (its own row offers Wear).
    pub wears_other: bool,
    pub looks: Vec<LookOffer>,
}

pub trait WardrobeState {
    /// `totalGoldAmount`.
    fn gold(&self) -> i64;
    fn pieces(&self) -> Vec<WardrobePiece>;
    fn card(&self, piece: usize) -> WardrobeCard;
    /// The character wearing the look tried on the piece (`Some(None)` its own, `None` nothing tried: the look it wears
    /// now), and that look's name; None while there is no figure to draw.
    fn preview(&self, piece: usize, tried: Option<Option<usize>>) -> Option<(Art, String)>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardrobeRequest {
    None,
    /// Try a look on in the preview (None: its own); the caller repaints the figure.
    Try {
        piece: usize,
        look: Option<usize>,
    },
    /// `deps.wear(item, look)`; answer with [`WardrobeWindow::said`].
    Wear {
        piece: usize,
        look: usize,
    },
    /// `deps.clear(item)`: its own look back.
    Clear {
        piece: usize,
    },
    Close,
}

#[derive(Debug, Clone, PartialEq)]
enum Target {
    /// The piece's own look: its row tries it, its press gives it back.
    Own,
    /// Look `i`: its row tries it on; its press wears it, says why not, or (worn) does nothing.
    Look(usize, Option<Result<(), String>>),
}

#[derive(Debug, Default)]
pub struct WardrobeWindow {
    pub picked: usize,
    /// The look tried on the picked piece (Some(None): its own).
    pub tried: Option<Option<usize>>,
    note: Option<(bool, String)>,
    page: Page,
}

impl WardrobeWindow {
    /// The last press's word (`done`/`cleared`, or a refusal).
    pub fn said(&mut self, ok: bool, text: impl Into<String>) {
        self.note = Some((ok, text.into()));
        if ok {
            self.tried = None;
        }
    }

    fn build(&mut self, s: &dyn WardrobeState) -> Built<Target> {
        let pieces = s.pieces();
        if self.picked >= pieces.len() {
            self.picked = 0;
        }
        let tabs = pieces.iter().map(|p| p.slot.clone()).collect();
        let mut b = Built::new(words::TITLE, tabs, self.picked);
        // the purse heads the rows and the last word stands in the foot, so a word never moves the rows under a press
        b.push(Row { label: words::purse(s.gold().max(0)), tone: Tone::Title, ..Row::default() }, None);
        b.extend(wrap_rows(words::SUB, Tone::Note));
        b.foot(self.note.as_ref().map_or("", |(_, t)| t.as_str()));
        let Some(p) = pieces.get(self.picked) else {
            b.extend(wrap_rows(words::NONE, Tone::Note));
            return b;
        };
        let card = s.card(self.picked);
        b.push(Row::title(p.name.clone()), None);
        b.push(Row::note(format!("{} · {}", p.slot, p.look_now.as_deref().unwrap_or(words::OWN_NOW))), None);
        if let Some((kind, held, total)) = &card.kind_count {
            b.push(Row::note(words::kind_count(kind, *held, *total)), None);
        }
        let own_press = Cell::Button {
            label: if card.wears_other { words::WEAR } else { words::WORN }.into(),
            enabled: card.wears_other,
        };
        b.push(
            Row {
                label: words::OWN.into(),
                selected: self.tried == Some(None),
                cells: vec![Cell::Text(words::FREE.into()), own_press],
                ..Row::default()
            },
            Some(Target::Own),
        );
        let gold = s.gold();
        for (i, l) in card.looks.iter().enumerate() {
            let label = if l.on {
                words::WORN.to_string()
            } else if l.why.as_deref() == Some("gold") {
                words::need(l.fee - gold)
            } else {
                words::WEAR.to_string()
            };
            let press = match &l.why {
                _ if l.on => None,
                Some(why) => Some(Err(wardrobe_refusal(why).to_string())),
                None => Some(Ok(())),
            };
            let (cell, whole) = press_cell(label, words::WEAR, !l.on);
            let row = Row {
                label: l.name.clone(),
                cells: vec![Cell::Text(words::fee(l.fee)), cell],
                selected: self.tried == Some(Some(i)),
                ..Row::default()
            };
            b.push(row, Some(Target::Look(i, press)));
            if let Some(whole) = whole {
                b.push(whole, Some(Target::Look(i, None)));
            }
        }
        if card.looks.is_empty() {
            b.extend(wrap_rows(words::NO_LOOKS, Tone::Note));
        }
        b
    }

    pub fn click(&mut self, s: &dyn WardrobeState, vx: f64, vy: f64) -> WardrobeRequest {
        let b = self.build(s);
        let piece = self.picked;
        match self.page.hit(&b.view, vx, vy) {
            Some(PageHit::Close) => WardrobeRequest::Close,
            Some(PageHit::Tab(i)) => {
                self.picked = i;
                self.note = None;
                self.tried = None;
                WardrobeRequest::None
            }
            Some(PageHit::Row(r)) => {
                let look = match b.target(r) {
                    Some(Target::Own) => None,
                    Some(Target::Look(i, _)) => Some(i),
                    None => return WardrobeRequest::None,
                };
                self.tried = Some(look);
                WardrobeRequest::Try { piece, look }
            }
            Some(PageHit::Cell { row, .. }) => match b.target(row) {
                Some(Target::Own) => WardrobeRequest::Clear { piece },
                Some(Target::Look(look, Some(Ok(())))) => WardrobeRequest::Wear { piece, look },
                Some(Target::Look(_, Some(Err(why)))) => {
                    self.note = Some((false, why));
                    WardrobeRequest::None
                }
                _ => WardrobeRequest::None,
            },
            _ => WardrobeRequest::None,
        }
    }

    /// Escape leaves (`overlayAction(e) === 'back'`); the arrows scroll.
    pub fn key_down(&mut self, s: &dyn WardrobeState, code: &str) -> WardrobeRequest {
        if code == "Escape" {
            return WardrobeRequest::Close;
        }
        let b = self.build(s);
        self.page.key(&b.view, code);
        WardrobeRequest::None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn WardrobeState, width: f64, height: f64, font: &Font) {
        let b = self.build(s);
        let m = self.page.draw(out, &b.view, width, height, font);
        if b.view.tabs.is_empty() {
            return;
        }
        let Some((art, name)) = s.preview(self.picked, self.tried) else { return };
        // under the rail's tabs: "Preview", the look's name, the figure fitted to what is left
        let top = RAIL[1] + b.view.tabs.len() as f64 * TAB_H + 4.0;
        let bottom = RAIL[1] + RAIL[3];
        if bottom - top < 30.0 {
            return;
        }
        let l = Label::default();
        shadow_text(out, font, words::PREVIEW, m, RAIL[0] + 2.0, top, l);
        shadow_text(out, font, &fit(font, &classic(&name), RAIL[2] - 4.0), m, RAIL[0] + 2.0, top + 9.0, l);
        let (bw, bh) = (RAIL[2], bottom - top - 20.0);
        let k = (bw / art.w).min(bh / art.h);
        let (w, h) = (art.w * k, art.h * k);
        draw_img_crop(out, art, m, [0.0, 0.0, art.w, art.h], [RAIL[0] + (bw - w) / 2.0, top + 20.0, w, h]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct S;
    impl WardrobeState for S {
        fn gold(&self) -> i64 {
            50
        }
        fn pieces(&self) -> Vec<WardrobePiece> {
            vec![WardrobePiece { name: "Iron Helm".into(), slot: "Head".into(), look_now: None }]
        }
        fn card(&self, _p: usize) -> WardrobeCard {
            WardrobeCard {
                kind_count: Some(("Helms".into(), 2, 9)),
                wears_other: false,
                looks: vec![
                    LookOffer { name: "Steel Helm".into(), fee: 80, on: false, why: Some("gold".into()) },
                    LookOffer { name: "Elven Helm".into(), fee: 20, on: false, why: None },
                ],
            }
        }
        fn preview(&self, _p: usize, _l: Option<Option<usize>>) -> Option<(Art, String)> {
            None
        }
    }

    #[test]
    fn wear_try_and_refuse() {
        let mut w = WardrobeWindow::default();
        let b = w.build(&S);
        // sub (2 rows), title, slot line, count, own, two looks
        let own = b.targets.iter().position(|t| matches!(t, Some(Target::Own))).unwrap();
        assert_eq!(b.view.rows[own + 1].cells[1], Cell::Button { label: words::WEAR.into(), enabled: true });
        assert_eq!(b.view.rows[own + 2].label, words::need(30)); // too long for the cell: on its own row
        let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        assert_eq!(w.click(&S, right, y(own + 3)), WardrobeRequest::Wear { piece: 0, look: 1 });
        assert_eq!(w.click(&S, CONTENT[0] + 4.0, y(own + 2)), WardrobeRequest::Try { piece: 0, look: Some(0) });
        assert_eq!(w.click(&S, right, y(own + 1)), WardrobeRequest::None);
        assert_eq!(w.note, Some((false, "Not enough gold".into())));
        assert_eq!(w.click(&S, CONTENT[0] + 4.0, y(own + 1)), WardrobeRequest::Try { piece: 0, look: Some(0) });
        assert_eq!(w.click(&S, right, y(own)), WardrobeRequest::None); // its own look is already worn
        assert_eq!(words::kind_count("Helms", 1200, 9), "Helms: 1,200 of 9 looks collected");
    }
}
