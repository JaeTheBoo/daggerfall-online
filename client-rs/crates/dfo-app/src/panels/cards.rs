//! dfo-ui-panes' Plus cards (uib-panesc) as windows of their own: the guild's Ranks page, the Skins card, the
//! Tutorials book and the house door's hand-over. Each draws in a framed window at the frame's centre (the JS hosts
//! sit them inside the guild, account and pause windows, which this client draws as their own windows); every
//! press goes out as the card's own `UiAsk`.

use dfo_ui::image::UiImage;
use dfo_ui::native::native_metrics;
use dfo_ui::talk::{ChoiceIntent, ChoiceWindow};
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_panes::cards::guild_ranks::{self, GuildRanksPage};
use dfo_ui_panes::cards::home_transfer::{HomeTransfer, Offer, Shown};
use dfo_ui_panes::cards::skin::{self, SkinCard};
use dfo_ui_panes::cards::tutorials::{self, TutorialsPane};
use dfo_ui_panes::flow::Flow;

use dfo_intent::{Intent, Player};

use super::{Feed, Out, PCtx, PEv, Panel, PanelId};

/// The house door the world opened: the map, the building, and either the offer being made (`giving`: the name the
/// world already holds, if any) or an offer to answer.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeDoor {
    pub map_id: i64,
    pub building: i64,
    pub giving: Option<String>,
    pub answer: Option<(Offer, bool)>,
}

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::GuildRanks if f.ranks.is_some() => Box::new(Ranks(GuildRanksPage::default(), Sheet::new())),
        PanelId::SkinCard if f.skin_card.is_some() => Box::new(Skins(SkinCard::default(), Sheet::new())),
        PanelId::Tutorials if f.tutorials.is_some() => Box::new(Tutorials(TutorialsPane::default(), Sheet::new())),
        PanelId::HomeTransfer => {
            let d = f.home_door.as_ref()?;
            let h = match &d.answer {
                Some((offer, accept)) => HomeTransfer::answer(d.map_id, d.building, offer.clone(), *accept),
                None => HomeTransfer::open(d.map_id, d.building, d.giving.clone()),
            };
            Box::new(Home { h, choice: None, asked: false })
        }
        _ => return None,
    })
}

/// The window the card sits in: 720 x 520 at most, centred, and its body inside the padding.
fn frame(w: f64, h: f64) -> (Rect, Rect) {
    let (fw, fh) = (720f64.min(w - 32.0), 520f64.min(h - 32.0));
    let r = Rect::new(((w - fw) / 2.0).round(), ((h - fh) / 2.0).round(), fw, fh);
    (r, Rect::new(r.x + 18.0, r.y + 14.0, r.w - 36.0, r.h - 28.0))
}

/// The card drawn into its window: `body` builds the sheet's content in the body rect.
fn paint<R: Clone>(q: &mut Quads, c: &PCtx, last: &mut Sheet<R>, body: impl FnOnce(&mut Sheet<R>, &View, Rect)) {
    let Some(art) = c.enh else { return };
    let fonts = art.fonts(c.dress);
    let v = View::new(c.w, c.h, c.dress, fonts);
    let (win, inner) = frame(c.w, c.h);
    let mut s = Sheet::new();
    // The JS windows stand on an opaque ground; the kit's window role alone lets the world through.
    s.fill(win, [0.055, 0.06, 0.075, 1.0]);
    s.boxed(win, Role::Window, Look::REST);
    // shortcut: a card taller than the window is cut at its foot (no scroll yet); add a scroll when a card needs it.
    s.clip(inner);
    body(&mut s, &v, inner);
    s.unclip();
    art.paint(q, c.dress, &s);
    *last = s;
}

fn send(a: dfo_intent::UiAsk) -> Out {
    Out::Send(Intent::Ui(a))
}

struct Ranks(GuildRanksPage, Sheet<guild_ranks::Hit>);

/// A rank name the guild law takes: every rank named.
fn names_ok(n: &[String]) -> bool {
    n.iter().all(|x| !x.trim().is_empty())
}

impl Panel for Ranks {
    fn id(&self) -> PanelId {
        PanelId::GuildRanks
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(v) = c.feed.ranks.as_ref() else { return Out::Close };
        match ev {
            PEv::Key { code: "Escape", .. } if self.0.focus.is_none() => Out::Close,
            PEv::Key { code, ch, .. } if self.0.focus.is_some() => {
                match ch.filter(|c| !c.is_control()) {
                    Some(ch) => self.0.typed(ch),
                    None => self.0.key(code),
                }
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => {
                let Some(hit) = self.1.hit_at(x, y) else { return Out::None };
                self.0.press(hit, v, names_ok(self.0.draft_names(v))).map_or(Out::None, |r| send(r.ask()))
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(v) = c.feed.ranks.as_ref() else { return };
        let page = &mut self.0;
        paint(q, c, &mut self.1, |s, view, r| {
            page.draw(&mut Flow::new(s, view, r.x, r.w, r.y), v, &names_ok);
        });
    }
}

struct Skins(SkinCard, Sheet<skin::Hit>);

impl Panel for Skins {
    fn id(&self) -> PanelId {
        PanelId::SkinCard
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some((_, worn)) = c.feed.skin_card.as_ref() else { return Out::Close };
        match ev {
            PEv::Key { code: "Escape", .. } => Out::Close,
            PEv::Down { x, y, right: false, .. } => {
                let Some(hit) = self.1.hit_at(x, y) else { return Out::None };
                self.0.press(hit, worn).map_or(Out::None, |r| send(r.ask()))
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some((sets, worn)) = c.feed.skin_card.as_ref() else { return };
        let card = &mut self.0;
        paint(q, c, &mut self.1, |s, view, r| {
            card.draw(&mut Flow::new(s, view, r.x, r.w, r.y), sets, worn);
        });
    }
}

struct Tutorials(TutorialsPane, Sheet<tutorials::Hit>);

impl Panel for Tutorials {
    fn id(&self) -> PanelId {
        PanelId::Tutorials
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(v) = c.feed.tutorials.as_ref() else { return Out::Close };
        match ev {
            PEv::Key { code: "Escape", .. } if !self.0.typing => Out::Close,
            PEv::Key { code, ch, .. } if self.0.typing => {
                match ch.filter(|c| !c.is_control()) {
                    Some(ch) => self.0.typed(ch),
                    None => self.0.key(code),
                }
                Out::None
            }
            PEv::Wheel { dy, .. } => {
                self.0.wheel(dy);
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => {
                let Some(hit) = self.1.hit_at(x, y) else { return Out::None };
                self.0.press(hit, v).map_or(Out::None, |r| send(r.ask()))
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(v) = c.feed.tutorials.as_ref() else { return };
        let pane = &mut self.0;
        paint(q, c, &mut self.1, |s, view, r| pane.draw(s, view, r, v));
    }
}

/// The hand-over walk: each step a choice (drawn here) or a field (the host's box).
struct Home {
    h: HomeTransfer,
    choice: Option<ChoiceWindow>,
    /// The field of the step shown is out with the host.
    asked: bool,
}

impl Home {
    /// The next step's look, or Close when the walk ended.
    fn step(&mut self) -> Out {
        self.choice = None;
        match self.h.shown() {
            None => Out::Close,
            Some(Shown::Choice { lines, options }) => {
                self.choice = Some(ChoiceWindow::new(lines, options));
                Out::None
            }
            Some(Shown::Field { label, .. }) if !self.asked => {
                self.asked = true;
                Out::Field { tag: "home", label, value: String::new() }
            }
            Some(Shown::Field { .. }) => Out::None,
        }
    }

    fn picked(&mut self, code: &str) -> Out {
        let req = self.h.choose(code);
        let next = self.step();
        match (req, next) {
            (Some(r), Out::Close) => Out::SendClose(Intent::Ui(r.ask())),
            (Some(r), _) => Out::Send(Intent::Ui(r.ask())),
            (None, next) => next,
        }
    }
}

impl Panel for Home {
    fn id(&self) -> PanelId {
        PanelId::HomeTransfer
    }
    fn frame(&mut self, _dt: f64, _c: &PCtx) -> Out {
        if self.choice.is_none() {
            return self.step();
        }
        Out::None
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let Some(w) = &self.choice else { return Out::None };
        let a = match ev {
            PEv::Key { code, .. } => w.key(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => w.click(x, y),
            _ => return Out::None,
        };
        match a {
            ChoiceIntent::Pick(code) => self.picked(&code),
            ChoiceIntent::Close => {
                self.h.cancel();
                Out::Close
            }
            _ => Out::None,
        }
    }
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        self.asked = false;
        self.h.submit(&text);
        self.step()
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(w) = &mut self.choice {
            w.draw(q, c.font, c.w, c.h, native_metrics(c.w, c.h).s, Some(c.boxes));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hand_over_asks_a_name_then_a_price_then_offers_a_choice() {
        let home_door = Some(HomeDoor { map_id: 7, building: 42, giving: None, answer: None });
        let f = Feed { home_door, ..Feed::default() };
        let p = Player::default();
        let icons = super::super::enh::Icons::default();
        let c = PCtx::bare(&f, &p, &icons, dfo_ui_enhanced::skin::Dress::new(super::super::Skin::Classic, None));
        let mut w = make(PanelId::HomeTransfer, &f, &p).expect("the door opens");
        assert!(matches!(w.frame(0.0, &c), Out::Field { tag: "home", .. }));
        assert!(matches!(w.answered("home", "Aldric".into(), &c), Out::Field { .. }));
        assert_eq!(w.answered("home", "500".into(), &c), Out::None, "the furnishings choice is drawn here");
    }
}
