//! The card table's strip (src/ui/card/cardTableHud.js createCardTableHud): dfo-ui-panes' [`CardTableHud`] over the
//! seat's model (the feed's `card_hud`), drawn at the screen's foot over the world while seated - never a window, the
//! world stays up - its presses said as `cardTable` asks the client hands the card table host.

use super::PCtx;
use dfo_intent::Intent;
use dfo_ui::Quads;
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_panes::cards::card_table_hud::{CardTableHud, TableHit};

#[derive(Default)]
pub struct CardStrip {
    hud: CardTableHud,
    /// The last strip drawn, for its presses; None while not seated.
    last: Option<Sheet<TableHit>>,
}

impl CardStrip {
    /// The strip over the HUD while the feed holds a seat's model.
    pub fn draw(&mut self, q: &mut Quads, c: &PCtx) {
        let (Some(art), Some(m)) = (c.enh, c.feed.card_hud.as_ref()) else {
            (self.last, self.hud) = (None, CardTableHud::default());
            return;
        };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        let s = self.hud.sheet(&v, m);
        art.paint(q, c.dress, &s);
        self.last = Some(s);
    }

    /// A press at window pixels: None when the strip is not under it; else the host's ask for an act, or None
    /// inside for the strip's own (its fold, its slider).
    pub fn press(&mut self, x: f64, y: f64, m: Option<&dfo_arena::card::hud::HudModel>) -> Option<Option<Intent>> {
        let m = m?;
        let hit = self.last.as_ref()?.hit_at(x, y)?;
        let p = self.hud.press(&hit, m).map(|p| {
            if matches!(p.id.as_str(), "fold" | "check" | "call" | "raise") {
                self.hud.slider = None; // resetSlider
            }
            Intent::Ui(p.ask())
        });
        Some(p)
    }
}
