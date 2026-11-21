//! The card table's panel (src/ui/card/cardTableHud.js createCardTableHud): dfo-ui-panes' [`CardTableHud`] over the
//! seat's model (the feed's `card_hud`), its presses said as `cardTable` asks the client hands the card table host.

use super::{Feed, Out, PCtx, PEv, Panel, PanelId};
use dfo_intent::{Intent, Player};
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::sheet::View;
use dfo_ui_panes::cards::card_table_hud::{CardTableHud, TableHit};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    (id == PanelId::CardTable && f.card_hud.is_some()).then(|| Box::new(CardPanel::default()) as Box<dyn Panel>)
}

#[derive(Default)]
struct CardPanel {
    hud: CardTableHud,
    last: Option<dfo_ui_enhanced::sheet::Sheet<TableHit>>,
}

impl Panel for CardPanel {
    fn id(&self) -> PanelId {
        PanelId::CardTable
    }

    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(m) = c.feed.card_hud.as_ref() else { return Out::Close };
        let hit = match ev {
            PEv::Down { x, y, right: false, .. } => self.last.as_ref().and_then(|s| s.hit_at(x, y)),
            PEv::Key { code, .. } => {
                if code == "Escape" {
                    Some(TableHit::Act("stand".into()))
                } else {
                    self.hud.key(code, m);
                    None
                }
            }
            _ => None,
        };
        match hit.and_then(|h| self.hud.press(&h, m)) {
            Some(p) => {
                if matches!(p.id.as_str(), "fold" | "check" | "call" | "raise") {
                    self.hud.slider = None; // resetSlider
                }
                Out::Send(Intent::Ui(p.ask()))
            }
            None => Out::None,
        }
    }

    fn frame(&mut self, _dt: f64, c: &PCtx) -> Out {
        if c.feed.card_hud.is_none() {
            Out::Close
        } else {
            Out::None
        }
    }

    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let (Some(art), Some(m)) = (c.enh, c.feed.card_hud.as_ref()) else { return };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        let s = self.hud.sheet(&v, m);
        art.paint(q, c.dress, &s);
        self.last = Some(s);
    }
}
