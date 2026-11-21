//! dfo-ui-cards' classic windows the world opens (uia-cards): the transport window (MOVE00I0), a Yes/No or OK box
//! the world asks (a staff message among them) and the wait window of a timed act. Presses go out as asks under the
//! window's name; every transport press plays ButtonClick.

use dfo_audio::cues::Cue;
use dfo_ui::image::UiImage;
use dfo_ui::native::native_metrics;
use dfo_ui::{Quads, TexId};
use dfo_ui_cards::boxes::{Reply, WaitWindow, YesNoBox};
use dfo_ui_cards::transport::{
    Owned, TransportArt, TransportPick, TransportWindow, TRANSPORT_BASE_IMG, TRANSPORT_DISABLED_IMG,
};

use dfo_intent::Player;

use super::{arena2_palette, arena2_read, ask, Feed, Out, PCtx, PEv, Panel, PanelId};

/// A box the world asks: its rows and whether it has OK only (else Yes and No).
#[derive(Debug, Clone, PartialEq)]
pub struct AskBox {
    pub rows: Vec<String>,
    pub ok_only: bool,
}

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::Transport => {
            let owned: Owned = f.transport?;
            Box::new(Transport(TransportWindow::new(owned), None, false, Vec::new()))
        }
        PanelId::AskBox => {
            let b = f.ask_box.as_ref()?;
            Box::new(Asked(YesNoBox::new(b.rows.clone(), b.ok_only), b.ok_only))
        }
        PanelId::Wait => {
            let (busy, seconds) = f.wait.clone()?;
            Box::new(Wait(WaitWindow::new(&busy, seconds), false))
        }
        _ => return None,
    })
}

struct Transport(TransportWindow, Option<TransportArt>, bool, Vec<Cue>);

impl Panel for Transport {
    fn id(&self) -> PanelId {
        PanelId::Transport
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let pick = match (ev, &self.1) {
            (PEv::Key { code, .. }, _) => self.0.key(code),
            (PEv::Down { v: Some((x, y)), right: false, .. }, Some(art)) => self.0.click(art.base, x, y),
            _ => None,
        };
        if pick.is_some() {
            self.3.push(crate::sound::click());
        }
        match pick {
            Some(TransportPick::Mode(m)) => Out::SendClose(ask(PanelId::Transport, "Mode", vec![format!("{m:?}")])),
            Some(TransportPick::Close) => Out::Close,
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !std::mem::replace(&mut self.2, true) {
            let pal = arena2_palette();
            let mut img =
                |n: &str| pal.as_ref().and_then(|p| dfo_ui::image::load_img_art(&arena2_read, p, n, &mut *up).ok());
            if let (Some(base), Some(disabled)) = (img(TRANSPORT_BASE_IMG), img(TRANSPORT_DISABLED_IMG)) {
                self.1 = Some(TransportArt { base, disabled });
            }
        }
        if let Some(art) = &self.1 {
            self.0.draw(q, art, native_metrics(c.w, c.h), c.font);
        }
    }
    fn sounds(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.3)
    }
}

/// The box and whether it is OK-only (its press is `OK`, never another asker's `Yes`).
struct Asked(YesNoBox, bool);

impl Panel for Asked {
    fn id(&self) -> PanelId {
        PanelId::AskBox
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(x, y),
            _ => None,
        };
        let word = match r {
            Some(Reply::Yes) if self.1 => "OK",
            Some(Reply::Yes) => "Yes",
            Some(Reply::No | Reply::Cancel) => "No",
            Some(Reply::Submit(_)) | None => return Out::None,
        };
        Out::SendClose(ask(PanelId::AskBox, word, Vec::new()))
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        self.0.draw(q, Some(c.boxes), native_metrics(c.w, c.h), c.font);
    }
}

/// The wait window: its bar fills on the frame's clock; a key or press asks to stop, and the world ends it.
struct Wait(WaitWindow, bool);

impl Panel for Wait {
    fn id(&self) -> PanelId {
        PanelId::Wait
    }
    fn frame(&mut self, dt: f64, _c: &PCtx) -> Out {
        self.0.tick(dt, std::mem::take(&mut self.1));
        match self.0.ended {
            Some(done) => Out::SendClose(ask(PanelId::Wait, if done { "Done" } else { "Stopped" }, Vec::new())),
            None => Out::None,
        }
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        self.1 |= matches!(ev, PEv::Key { .. } | PEv::Down { .. });
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        self.0.draw(q, Some(c.boxes), native_metrics(c.w, c.h), c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_answers_once_and_a_wait_ends_on_its_clock() {
        let f = Feed {
            ask_box: Some(AskBox { rows: vec!["Leave?".into()], ok_only: false }),
            wait: Some(("Resting".into(), 1.0)),
            ..Feed::default()
        };
        let p = Player::default();
        let icons = super::super::enh::Icons::default();
        let c = PCtx::bare(&f, &p, &icons, dfo_ui_enhanced::skin::Dress::new(super::super::Skin::Classic, None));
        let mut b = make(PanelId::AskBox, &f, &p).unwrap();
        assert!(matches!(b.input(PEv::Key { code: "KeyY", ch: None, own: false }, &c), Out::SendClose(_)));
        let mut w = make(PanelId::Wait, &f, &p).unwrap();
        assert_eq!(w.frame(0.5, &c), Out::None);
        assert!(matches!(w.frame(0.6, &c), Out::SendClose(_)), "the second ran out");
    }
}
