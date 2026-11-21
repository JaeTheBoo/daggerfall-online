//! The Card Binder's part of the Collections page (`src/ui/card/cardBinderPage.js`): the collection of every deck
//! card (one held at its count, one not held dim), the kinds' switch, the pressed card large with its rules and
//! flavor, the binder's decks (Edit, Delete on a second press, New deck) and the deck builder (a card pressed goes
//! in, a chip pressed comes out, Keep when the rules and the pack allow it).
//!
//! The binder is the pack's: Keep and Delete go out as [`BinderRequest`]s (`setBinderDeck`, `dropBinderDeck` are
//! the world's). The rules' word on a deck here is the preview the JS shows (`deckRefusal`).
//! Departure: a card's face is its name on a plate (dfo-ui-hud's iliac.rs does the same), not the painted face.

use dfo_intent::UiAsk;
use dfo_realm::iliac::cards::{card_by_id, card_flavor, card_rules, iliac_cards, iliac_tiers, Card};
use dfo_realm::iliac::hand::{deck_valid, ILIAC_COPIES_MAX, ILIAC_DECK_SIZE, ILIAC_LEGENDARY_COPIES_MAX};
use dfo_realm::iliac::items::{
    binder_decks, binder_of, collection_of, deck_held_refusal, BINDER_DECKS_MAX, DECK_NAME_MAX,
};
use dfo_ui_enhanced::kit::{Ink, Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;
use serde_json::{json, Value};

/// `CARD_KIND_FILTERS`.
pub const CARD_KIND_FILTERS: [(&str, &str); 4] =
    [("all", "All"), ("unit", "Units"), ("spell", "Spells"), ("prince", "Princes")];
/// `TILE_H`, `LARGE_H`; the cards' aspect (render/iliacCardFaces.js `ILIAC_CARD_ASPECT`).
pub const TILE_H: f64 = 112.0;
pub const LARGE_H: f64 = 371.0;
pub const CARD_ASPECT: f64 = 0.7;

/// `DECK_REFUSAL_WORDS`.
pub fn deck_refusal_words(why: &str) -> &'static str {
    match why {
        "size" => "A deck holds exactly 30 cards.",
        "copies" => "At most two of one card.",
        "legendary" => "At most one of a Legendary or rarer card.",
        "unknown card" => "The deck holds an unknown card.",
        "not held" => "Your binder does not hold every card this deck names.",
        _ => "This deck cannot be played.",
    }
}

/// `copiesAllowed`.
pub fn copies_allowed(card: &Card) -> usize {
    let t = |x: &str| iliac_tiers().iter().position(|s| s == x);
    if t(&card.tier) >= t("legendary") && t("legendary").is_some() {
        ILIAC_LEGENDARY_COPIES_MAX
    } else {
        ILIAC_COPIES_MAX
    }
}

/// `deckRefusal`: the rules' word, then the pack's.
pub fn deck_refusal(cards: &[String], items: &Value) -> Option<&'static str> {
    let v: Vec<Value> = cards.iter().map(|s| Value::String(s.clone())).collect();
    deck_valid(&Value::Array(v.clone())).or_else(|| deck_held_refusal(&v, items))
}

/// "2 copies of Rat".
fn copies(n: usize, name: &str) -> String {
    format!("{n} {} of {name}", if n == 1 { "copy" } else { "copies" })
}

/// The deck open for building.
#[derive(Debug, Clone, PartialEq)]
pub struct Editing {
    pub i: usize,
    pub name: String,
    pub cards: Vec<String>,
}

/// What a press asks of the world.
#[derive(Debug, Clone, PartialEq)]
pub enum BinderRequest {
    /// `setBinderDeck(binder, i, { name, cards })`.
    Keep { i: usize, name: String, cards: Vec<String> },
    /// `dropBinderDeck(binder, i)`.
    Drop(usize),
}

impl BinderRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            BinderRequest::Keep { i, name, cards } => {
                ("keepDeck", [vec![i.to_string(), name.clone()], cards.clone()].concat())
            }
            BinderRequest::Drop(i) => ("dropDeck", vec![i.to_string()]),
        };
        UiAsk { screen: "cardBinder".into(), verb: verb.into(), args }
    }
}

/// A press on the part.
#[derive(Debug, Clone, PartialEq)]
pub enum BinderHit {
    Filter(usize),
    Card(String),
    Edit(usize),
    Drop(usize),
    New,
    Chip(String),
    Keep,
    Cancel,
    Name,
}

/// The part's state (`_filter`, `_picked`, `_editing`, `_dropArmed`, `_said`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardBinder {
    pub filter: usize,
    pub picked: Option<String>,
    pub editing: Option<Editing>,
    pub drop_armed: Option<usize>,
    pub said: Option<String>,
    /// The name field has the keys.
    pub name_focus: bool,
}

fn held(have: &[(String, f64)], id: &str) -> usize {
    have.iter().find(|x| x.0 == id).map_or(0, |x| x.1.max(0.0) as usize)
}

impl CardBinder {
    /// `resetCardsPart`.
    pub fn reset(&mut self) {
        *self = CardBinder::default();
    }

    /// `disarmCardsPart`.
    pub fn disarm(&mut self) {
        self.drop_armed = None;
    }

    /// `pressCard`: building, the card goes in the deck (or is said why not); else it is shown.
    pub fn press_card(&mut self, id: &str, held: usize) {
        self.picked = Some(id.into());
        self.drop_armed = None;
        let Some(c) = card_by_id(id) else { return };
        if let Some(e) = self.editing.as_mut() {
            let in_deck = e.cards.iter().filter(|x| *x == id).count();
            let cap = copies_allowed(c);
            self.said = Some(if held == 0 {
                format!("Your binder holds no {}.", c.name)
            } else if e.cards.len() >= ILIAC_DECK_SIZE {
                format!("The deck is full ({ILIAC_DECK_SIZE} cards). Take one out first.")
            } else if in_deck >= cap {
                if cap == 1 {
                    format!("A deck can hold only one {} because it is Legendary or rarer.", c.name)
                } else {
                    format!("A deck holds at most {cap} of one card.")
                }
            } else if in_deck >= held {
                format!(
                    "Your binder's {} {} in this deck.",
                    copies(held, &c.name),
                    if held == 1 { "is" } else { "are all" }
                )
            } else {
                e.cards.push(id.into());
                format!("{} added to the deck ({} of {ILIAC_DECK_SIZE}).", c.name, e.cards.len())
            });
        } else {
            self.said = Some(if held > 0 {
                format!("You hold {}.", copies(held, &c.name))
            } else {
                format!("You hold no {} yet.", c.name)
            });
        }
    }

    /// A typed character into the deck's name.
    pub fn type_char(&mut self, ch: char) {
        if let Some(e) = self.editing.as_mut().filter(|_| self.name_focus) {
            if e.name.encode_utf16().count() < DECK_NAME_MAX {
                e.name.push(ch);
            }
        }
    }

    pub fn backspace(&mut self) {
        if let Some(e) = self.editing.as_mut().filter(|_| self.name_focus) {
            e.name.pop();
        }
    }

    /// A press; `items` the pack's records (the JS's item objects).
    pub fn press(&mut self, h: &BinderHit, items: &Value) -> Option<BinderRequest> {
        let have = collection_of(items);
        let decks = binder_of(items).map(binder_decks).unwrap_or_default();
        self.name_focus = matches!(h, BinderHit::Name);
        match h {
            BinderHit::Filter(i) => {
                self.filter = *i;
                self.drop_armed = None;
            }
            BinderHit::Card(id) => self.press_card(id, held(&have, id)),
            BinderHit::Edit(i) => {
                let d = decks.get(*i)?;
                let cards = d["cards"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
                self.editing = Some(Editing { i: *i, name: d["name"].as_str().unwrap_or("").into(), cards });
                self.said = None;
                self.drop_armed = None;
                self.picked = None;
            }
            BinderHit::Drop(i) => {
                if self.drop_armed != Some(*i) {
                    self.drop_armed = Some(*i);
                    return None;
                }
                self.drop_armed = None;
                let name = decks.get(*i).and_then(|d| d["name"].as_str()).unwrap_or("").to_string();
                self.said = Some(format!("{name} deleted. Its cards stay in your binder."));
                return Some(BinderRequest::Drop(*i));
            }
            BinderHit::New if decks.len() < BINDER_DECKS_MAX => {
                self.editing =
                    Some(Editing { i: decks.len(), name: format!("Deck {}", decks.len() + 1), cards: Vec::new() });
                self.said = Some("Press a card below to add it to the deck.".into());
                self.drop_armed = None;
                self.picked = None;
                self.name_focus = true;
            }
            BinderHit::New => {}
            BinderHit::Chip(id) => {
                let e = self.editing.as_mut()?;
                if let Some(k) = e.cards.iter().rposition(|x| x == id) {
                    e.cards.remove(k);
                }
                let nm = card_by_id(id).map_or(id.as_str(), |c| c.name.as_str());
                self.said = Some(format!("{nm} removed from the deck ({} of {ILIAC_DECK_SIZE}).", e.cards.len()));
            }
            BinderHit::Keep => {
                let e = self.editing.as_ref()?;
                if deck_refusal(&e.cards, items).is_some() {
                    return None;
                }
                let kept =
                    if e.name.trim().is_empty() { format!("Deck {}", e.i + 1) } else { e.name.trim().to_string() };
                let r = BinderRequest::Keep { i: e.i, name: kept.clone(), cards: e.cards.clone() };
                self.said = Some(format!("{kept} saved to your binder."));
                self.editing = None;
                return Some(r);
            }
            BinderHit::Cancel => {
                self.editing = None;
                self.said = None;
            }
            BinderHit::Name => {}
        }
        None
    }

    /// `drawCardsPart` into `r` on `s`; answers the part's foot.
    pub fn sheet(&self, v: &View, s: &mut Sheet<BinderHit>, r: Rect, items: &Value) -> f64 {
        let ink = |css: &str| Ink { color: c(css), shadow: None, outline: false };
        let (bone, dim, gold, red, green) = ("#e9e4d9", "#b8b0a0", "#f3cf86", "#d0604f", "#9fc28a");
        let mut y = r.y;
        let Some(binder) = binder_of(items) else {
            s.text(r.x, y + 14.0, "You are not carrying a Card Binder.", Face::Body, ink(dim), Align::Left);
            return y + 24.0;
        };
        let have = collection_of(items);
        let all = iliac_cards();
        let row_h = 26.0;
        let btn = |s: &mut Sheet<BinderHit>, x: f64, y: f64, w: f64, t: &str, role: Role, look: Look, h: BinderHit| {
            s.button(v, Rect::new(x, y, w, row_h - 4.0), t, role, look, h);
        };
        if let Some(e) = &self.editing {
            s.text(
                r.x,
                y + 14.0,
                format!("Building - {} of {ILIAC_DECK_SIZE}", e.cards.len()),
                Face::Body,
                ink(gold),
                Align::Left,
            );
            y += row_h;
            let field = Rect::new(r.x, y, 220.0_f64.min(r.w), row_h - 4.0);
            s.boxed(field, Role::Panel, Look { focus: self.name_focus, ..Look::REST });
            s.text(field.x + 6.0, field.y + 15.0, e.name.as_str(), Face::Body, ink(bone), Align::Left);
            s.hit(field, BinderHit::Name);
            y += row_h;
            let mut counts: Vec<(String, usize)> = Vec::new();
            for id in &e.cards {
                match counts.iter_mut().find(|x| &x.0 == id) {
                    Some(x) => x.1 += 1,
                    None => counts.push((id.clone(), 1)),
                }
            }
            counts.sort_by_key(|(id, _)| card_by_id(id).map_or(0, |c| c.cost));
            let mut x = r.x;
            for (id, n) in counts {
                let h = held(&have, &id);
                let nm = card_by_id(&id).map_or(id.clone(), |c| c.name.clone());
                let t = if n > h { format!("{nm} x{n} ({h} held)") } else { format!("{nm} x{n}") };
                let w = v.measure.width(Face::Small, &t) + 14.0;
                if x + w > r.x + r.w {
                    x = r.x;
                    y += row_h;
                }
                btn(s, x, y, w, &t, if n > h { Role::Warn } else { Role::Tile }, Look::REST, BinderHit::Chip(id));
                x += w + 4.0;
            }
            y += row_h;
            let why = deck_refusal(&e.cards, items);
            let (t, col) = match why {
                Some(w) => (deck_refusal_words(w), red),
                None => ("This deck can be played.", green),
            };
            s.text(r.x, y + 14.0, t, Face::Small, ink(col), Align::Left);
            y += row_h;
            btn(
                s,
                r.x,
                y,
                96.0,
                "Keep deck",
                Role::Primary,
                Look { disabled: why.is_some(), ..Look::REST },
                BinderHit::Keep,
            );
            btn(s, r.x + 102.0, y, 80.0, "Cancel", Role::Button, Look::REST, BinderHit::Cancel);
            y += row_h + 6.0;
        } else {
            let decks = binder_decks(binder);
            s.text(
                r.x,
                y + 14.0,
                format!("Decks - {} of {BINDER_DECKS_MAX}", decks.len()),
                Face::Body,
                ink(gold),
                Align::Left,
            );
            y += row_h;
            for (i, d) in decks.iter().enumerate() {
                let cards: Vec<String> =
                    d["cards"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect();
                let why = deck_refusal(&cards, items);
                let row = Rect::new(r.x, y, r.w, row_h);
                s.boxed(row, Role::Panel, Look::REST);
                s.text(r.x + 8.0, y + 16.0, d["name"].as_str().unwrap_or(""), Face::Body, ink(gold), Align::Left);
                let (t, col) = match why {
                    Some(w) => (deck_refusal_words(w).to_string(), red),
                    None => (format!("{} cards - ready", cards.len()), green),
                };
                s.text(r.x + r.w * 0.35, y + 16.0, t, Face::Small, ink(col), Align::Left);
                let armed = self.drop_armed == Some(i);
                btn(s, r.x + r.w - 160.0, y + 2.0, 64.0, "Edit", Role::Button, Look::REST, BinderHit::Edit(i));
                let dt = if armed { "Delete it" } else { "Delete" };
                btn(s, r.x + r.w - 92.0, y + 2.0, 84.0, dt, Role::Warn, Look::on(armed), BinderHit::Drop(i));
                y += row_h + 4.0;
            }
            if decks.len() < BINDER_DECKS_MAX {
                btn(s, r.x, y, 96.0, "New deck", Role::Button, Look::REST, BinderHit::New);
                y += row_h + 4.0;
            }
        }
        let known: Vec<&Card> = all.iter().filter(|c| held(&have, &c.id) > 0).collect();
        let total: usize = known.iter().map(|c| held(&have, &c.id)).sum();
        let head = format!("Collection - {} of {} cards ({total} held)", known.len(), all.len());
        s.text(r.x, y + 14.0, head, Face::Body, ink(gold), Align::Left);
        y += row_h;
        let mut x = r.x;
        for (i, (_, label)) in CARD_KIND_FILTERS.iter().enumerate() {
            let w = v.measure.width(Face::Small, label) + 22.0;
            btn(s, x, y, w, label, Role::Tile, Look::on(i == self.filter), BinderHit::Filter(i));
            x += w + 6.0;
        }
        y += row_h + 4.0;
        if let Some(said) = &self.said {
            y = s.para(v, Rect::new(r.x, y, r.w, 16.0), said, Face::Small, ink(bone)) + 6.0;
        }
        if let (Some(look), None) = (self.picked.as_deref().and_then(card_by_id), &self.editing) {
            let (lw, lh) = ((LARGE_H * 0.5 * CARD_ASPECT).round(), (LARGE_H * 0.5).round());
            let plate = Rect::new(r.x, y, lw, lh);
            s.boxed(plate, Role::Panel, Look::REST);
            s.text(plate.x + lw / 2.0, plate.y + lh / 2.0, look.name.as_str(), Face::Body, ink(gold), Align::Centre);
            let tx = Rect::new(r.x + lw + 12.0, y, (r.w - lw - 12.0).max(80.0), 16.0);
            let cv = json!({ "id": look.id });
            let mut ty = s.para(v, tx, &look.name, Face::Body, ink(bone));
            ty = s.para(v, Rect { y: ty + 4.0, ..tx }, &card_rules(&cv), Face::Small, ink(bone));
            let flavor = card_flavor(&cv);
            if !flavor.is_empty() {
                ty = s.para(v, Rect { y: ty + 6.0, ..tx }, &flavor, Face::Small, ink(dim));
            }
            y = (y + lh).max(ty) + 10.0;
        }
        let kind = CARD_KIND_FILTERS[self.filter.min(3)].0;
        let (tw, th) = ((TILE_H * CARD_ASPECT).round(), TILE_H);
        let mut x = r.x;
        for card in all.iter().filter(|c| kind == "all" || c.kind == kind) {
            if x + tw > r.x + r.w {
                x = r.x;
                y += th + 22.0;
            }
            let n = held(&have, &card.id);
            let tile = Rect::new(x, y, tw, th);
            s.boxed(
                tile,
                Role::Tile,
                Look { on: self.picked.as_deref() == Some(card.id.as_str()), disabled: n == 0, ..Look::REST },
            );
            s.text(
                x + tw / 2.0,
                y + th / 2.0,
                card.name.as_str(),
                Face::Small,
                ink(if n > 0 { bone } else { dim }),
                Align::Centre,
            );
            if n > 0 {
                s.text(x + tw - 4.0, y + 14.0, format!("x{n}"), Face::Small, ink(gold), Align::Right);
            }
            s.text(x + tw / 2.0, y + th + 14.0, card.name.as_str(), Face::Small, ink(dim), Align::Centre);
            s.hit(tile, BinderHit::Card(card.id.clone()));
            x += tw + 8.0;
        }
        y + th + 22.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(cards: &[(&str, u32)]) -> Value {
        let mut v = vec![json!({ "templateIndex": 0, "iliac": "binder", "decks": [] })];
        for (id, n) in cards {
            v.push(json!({ "iliac": "card", "card": id, "stackCount": n }));
        }
        Value::Array(v)
    }

    #[test]
    fn building_a_deck_says_each_refusal() {
        let id = iliac_cards()[0].id.clone();
        let mut b = CardBinder {
            editing: Some(Editing { i: 0, name: "Deck 1".into(), cards: vec![] }),
            ..CardBinder::default()
        };
        b.press_card(&id, 0);
        assert!(b.said.as_deref().unwrap().starts_with("Your binder holds no"));
        b.press_card(&id, 1);
        assert_eq!(b.editing.as_ref().unwrap().cards.len(), 1);
        b.press_card(&id, 1);
        assert!(b.said.as_deref().unwrap().contains("in this deck"));
        let r = b.press(&BinderHit::Chip(id.clone()), &pack(&[]));
        assert!(r.is_none() && b.editing.as_ref().unwrap().cards.is_empty());
        assert!(b.press(&BinderHit::Keep, &pack(&[])).is_none(), "a short deck is not kept");
    }

    #[test]
    fn delete_takes_a_second_press() {
        let mut b = CardBinder::default();
        let items = pack(&[]);
        assert_eq!(b.press(&BinderHit::Drop(0), &items), None);
        assert_eq!(b.press(&BinderHit::Drop(0), &items), Some(BinderRequest::Drop(0)));
        assert_eq!(BinderRequest::Drop(0).ask().verb, "dropDeck");
    }
}
