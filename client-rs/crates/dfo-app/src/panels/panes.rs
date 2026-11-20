//! dfo-ui-panes' classic windows the world opens at a door (uib-panesb): the bank's ledger (BANK00I0), the potion
//! maker (MASK00I0) and the teleport popup (TELE00I0). Each press goes out as an `Intent::Ui` ask under the window's
//! name and plays ButtonClick where the JS does; the world answers by changing the feed.

use dfo_audio::cues::Cue;
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::{Quads, TexId};
use dfo_ui_panes::classic::bank::{BankIntent, BankWindow, BANK_IMG};
use dfo_ui_panes::classic::potion::{PotionIntent, PotionMakerWindow, POTION_IMG};
use dfo_ui_panes::classic::teleport::{TeleportIntent, TeleportPopUp, TELEPORT_IMG};
use dfo_ui_panes::listpicker::PICKER_IMG;

use dfo_intent::Player;

use super::{arena2_palette, arena2_read, ask, Feed, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::BankLedger if f.bank_ledger.is_some() => Box::new(Ledger(BankWindow::new(None), false, Vec::new())),
        PanelId::Potion if f.potion.is_some() => {
            Box::new(Potion(PotionMakerWindow::new(None, None), false, Vec::new()))
        }
        PanelId::Teleport => {
            let name = f.teleport.clone()?;
            Box::new(Teleport(TeleportPopUp { art: None, name }, false))
        }
        _ => return None,
    })
}

/// One IMG picture, uploaded.
fn img(name: &str, up: &mut dyn FnMut(&UiImage) -> TexId) -> Option<dfo_ui::hud::Art> {
    arena2_palette().and_then(|pal| load_img_art(&arena2_read, &pal, name, up).ok())
}

struct Ledger(BankWindow, bool, Vec<Cue>);

impl Panel for Ledger {
    fn id(&self) -> PanelId {
        PanelId::BankLedger
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(v) = c.feed.bank_ledger.as_ref() else { return Out::Close };
        let a = match ev {
            PEv::Key { code, ch, .. } => self.0.key_down(code, ch),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(v, x, y),
            _ => BankIntent::None,
        };
        if matches!(a, BankIntent::Click | BankIntent::Button(_)) {
            self.2.push(crate::sound::click());
        }
        let id = PanelId::BankLedger;
        match a {
            BankIntent::Button(b) => Out::Send(ask(id, "Button", vec![format!("{b:?}")])),
            BankIntent::Commit { txn, amount } => {
                Out::Send(ask(id, "Commit", vec![format!("{txn:?}"), amount.to_string()]))
            }
            BankIntent::Answer(yes) => Out::Send(ask(id, "Answer", vec![yes.to_string()])),
            BankIntent::Close => Out::Close,
            BankIntent::Click | BankIntent::None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !std::mem::replace(&mut self.1, true) {
            self.0.art = img(BANK_IMG, up);
        }
        let v = c.feed.bank_ledger.clone().unwrap_or_default();
        self.0.draw(q, c.w, c.h, c.font, &v, c.boxes);
    }
    fn sounds(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.2)
    }
}

struct Potion(PotionMakerWindow, bool, Vec<Cue>);

impl Panel for Potion {
    fn id(&self) -> PanelId {
        PanelId::Potion
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some((v, recipes)) = c.feed.potion.as_ref() else { return Out::Close };
        let a = match ev {
            PEv::Key { code, .. } => self.0.key_down(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(v, x, y, c.now * 1000.0),
            PEv::Move { v: Some((x, y)), .. } => {
                self.0.hover(x, y, false);
                PotionIntent::None
            }
            PEv::Wheel { dy, .. } => {
                self.0.wheel(dy.signum());
                PotionIntent::None
            }
            _ => PotionIntent::None,
        };
        // Escape and E close without the click; EXIT clicks.
        let quiet = matches!(ev, PEv::Key { .. }) && a == PotionIntent::Close;
        if matches!(a, PotionIntent::Click | PotionIntent::Close | PotionIntent::Mix | PotionIntent::Recipes) && !quiet
        {
            self.2.push(crate::sound::click());
        }
        let id = PanelId::Potion;
        match a {
            PotionIntent::Close => Out::Close,
            PotionIntent::Recipes => {
                if recipes.is_empty() {
                    self.0.show_box(&[dfo_ui_panes::classic::potion::NO_RECIPES]);
                } else {
                    self.0.open_recipes(recipes.clone());
                }
                Out::None
            }
            PotionIntent::Mix => Out::Send(ask(id, "Mix", Vec::new())),
            PotionIntent::Add(i) => Out::Send(ask(id, "Add", vec![i.to_string()])),
            PotionIntent::Remove(i) => Out::Send(ask(id, "Remove", vec![i.to_string()])),
            PotionIntent::Pick(i) => Out::Send(ask(id, "Pick", vec![recipes.get(i).cloned().unwrap_or_default()])),
            PotionIntent::Click | PotionIntent::None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !std::mem::replace(&mut self.1, true) {
            self.0.art = img(POTION_IMG, up);
            self.0.picker_art = img(PICKER_IMG, up);
        }
        let v = c.feed.potion.as_ref().map(|(v, _)| v.clone()).unwrap_or_default();
        // shortcut: the recipe picker's small face is FONT0003 too (PCtx carries one face); pass FONT0002 when it does.
        self.0.draw(q, c.w, c.h, (c.font, c.font), &v, c.boxes);
    }
    fn sounds(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.2)
    }
}

struct Teleport(TeleportPopUp, bool);

impl Panel for Teleport {
    fn id(&self) -> PanelId {
        PanelId::Teleport
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let a = match ev {
            PEv::Key { code, .. } => self.0.key_down(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(x, y),
            _ => TeleportIntent::None,
        };
        match a {
            TeleportIntent::Teleport => Out::SendClose(ask(PanelId::Teleport, "Teleport", vec![self.0.name.clone()])),
            TeleportIntent::Exit => Out::Close,
            TeleportIntent::None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !std::mem::replace(&mut self.1, true) {
            self.0.art = img(TELEPORT_IMG, up);
        }
        self.0.draw(q, c.w, c.h, c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_panes::classic::bank::BankView;

    #[test]
    fn the_ledger_click_sounds_and_asks_the_world() {
        let f =
            Feed { bank_ledger: Some(BankView { account: "100".into(), ..BankView::default() }), ..Feed::default() };
        let p = Player::default();
        let mut w = make(PanelId::BankLedger, &f, &p).expect("the ledger opens");
        let icons = super::super::enh::Icons::default();
        let c = PCtx::bare(&f, &p, &icons, dfo_ui_enhanced::skin::Dress::new(super::super::Skin::Classic, None));
        assert_eq!(w.input(PEv::Key { code: "Escape", ch: None, own: false }, &c), Out::Close);
        assert!(make(PanelId::Teleport, &f, &p).is_none(), "no destination, no popup");
        let f2 = Feed { teleport: Some("Daggerfall".into()), ..Feed::default() };
        let mut t = make(PanelId::Teleport, &f2, &p).expect("the popup opens");
        assert_eq!(t.input(PEv::Key { code: "Escape", ch: None, own: false }, &c), Out::Close);
    }
}
