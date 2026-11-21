//! The start's question (src/ui/startChoice.js `StartChoiceScreen`), stood when the starts host asks it
//! (hosts/windows/starts.rs `ask`, `feed.start_choice`). Its one answer goes to the host as `startChoice Answer <key>`
//! (`_onAnswer(id)` -> src/scenes/startsHost.js `choose`).

use dfo_intent::Player;
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_frame::start_choice::{StartChoiceScreen, StartOut};

use super::feed::Feed;
use super::{ask_named, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    match id {
        PanelId::StartChoice => {
            f.start_choice.clone().map(|o| Box::new(StartChoice(StartChoiceScreen::new(o))) as Box<dyn Panel>)
        }
        _ => None,
    }
}

struct StartChoice(StartChoiceScreen);

fn out_of(o: Vec<StartOut>) -> Out {
    o.into_iter()
        .find_map(|o| match o {
            StartOut::Answer(k) => Some(Out::SendClose(ask_named("startChoice", "Answer", vec![k]))),
            StartOut::Click => None,
        })
        .unwrap_or(Out::None)
}

impl Panel for StartChoice {
    fn id(&self) -> PanelId {
        PanelId::StartChoice
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        match ev {
            PEv::Key { code, .. } => out_of(self.0.input(code)),
            PEv::Down { v: Some((x, y)), right: false, .. } => out_of(self.0.click(x, y)),
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        self.0.draw(q, c.font, c.w, c.h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_frame::start_choice::StartOption;

    #[test]
    fn the_answer_goes_to_the_starts_host() {
        let o = vec![StartOption { key: "IliacBay".into(), homeland: false, lock_note: None }];
        let mut s = StartChoice(StartChoiceScreen::new(o));
        assert_eq!(
            out_of(s.0.input("Digit1")),
            Out::SendClose(ask_named("startChoice", "Answer", vec!["IliacBay".into()]))
        );
    }
}
