//! The open package's windows built in the classic dress: the Use Magic Item picker (dfo-ui-cards' window)
//! (src/ui/useMagicItemWindow.js, DaggerfallUseMagicItemWindow) on the UseMagicItem key.

use dfo_intent::{Intent, Player};
use dfo_ui::hud::Art;
use dfo_ui::image::load_img_art;
use dfo_ui::native::native_metrics;
use dfo_ui::Quads;
use dfo_ui_cards::magic_item::{MagicItemRequest, UseMagicItemWindow, PICKER_IMG};

use super::{arena2_palette, arena2_read, Feed, Out, PCtx, PEv, Panel, PanelId, TexId, UiImage};

/// useMagicItemWindow.js usableMagicItems: the pack's magic items, (id, name).
// shortcut: the classic inventory's Magic Items tab (`tab == 1`) stands for `isEnchanted`; upgrade when the item
// row carries its enchantments.
pub fn usable(p: &Player) -> Vec<(u64, String)> {
    p.items.iter().filter(|i| i.tab == 1).map(|i| (i.id, i.name.clone())).collect()
}

/// The windows this file makes.
pub fn make(id: PanelId, _f: &Feed, p: &Player) -> Option<Box<dyn Panel>> {
    match id {
        PanelId::MagicItem => {
            let items = usable(p);
            // DaggerfallUI.cs: with nothing usable, no window (dfo_ui_cards::magic_item::NO_ITEM_TO_ACTIVATE_TEXT)
            // the HUD line is said where the key opens it (client.rs, pkg-panels-open)
            if items.is_empty() {
                return None;
            }
            let win = UseMagicItemWindow::new(items.iter().map(|(_, n)| n.clone()).collect())?;
            Some(Box::new(MagicItem { ids: items.into_iter().map(|(i, _)| i).collect(), win, art: None, tried: false }))
        }
        PanelId::SpellMaker => Some(Box::new(super::spellmaker_open::make())),
        _ => None,
    }
}

struct MagicItem {
    ids: Vec<u64>,
    win: UseMagicItemWindow,
    art: Option<Art>,
    tried: bool,
}

impl MagicItem {
    fn act(&self, a: Option<MagicItemRequest>) -> Out {
        match a {
            Some(MagicItemRequest::Use(i)) => Out::SendClose(Intent::UseItem { item: self.ids[i] }),
            Some(MagicItemRequest::Close) => Out::Close,
            None => Out::None,
        }
    }
}

impl Panel for MagicItem {
    fn id(&self) -> PanelId {
        PanelId::MagicItem
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let a = match ev {
            // Escape or the binding that opened it closes it on the key's release (useMagicItemWindow.js)
            PEv::Key { code, own, .. } => self.win.key_down(code, own || code == "Escape"),
            PEv::KeyUp(code) => self.win.key_up(code == "Escape" || code == "KeyU"),
            PEv::Wheel { dy, .. } => {
                self.win.picker.wheel(dy.signum());
                None
            }
            PEv::Move { v: Some((x, y)), .. } => {
                self.win.picker.hover(c.font, x, y, false);
                None
            }
            PEv::Down { v: Some((x, y)), right: false, .. } => self.win.click(c.font, x, y, c.now),
            _ => None,
        };
        self.act(a)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !self.tried {
            self.tried = true;
            self.art = arena2_palette().and_then(|pal| load_img_art(&arena2_read, &pal, PICKER_IMG, up).ok());
        }
        let m = native_metrics(c.w, c.h);
        self.win.picker.draw(q, self.art, m, c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Item;

    #[test]
    fn only_the_magic_items_are_offered_and_a_pick_uses_one() {
        let items = vec![
            Item { id: 1, name: "Sword".into(), tab: 0, ..Item::default() },
            Item { id: 7, name: "Ring of Fire".into(), tab: 1, ..Item::default() },
        ];
        let p = Player { items, ..Player::default() };
        assert_eq!(usable(&p), [(7, "Ring of Fire".to_string())]);
        assert!(make(PanelId::MagicItem, &Feed::default(), &Player::default()).is_none());
        let win = UseMagicItemWindow::new(vec!["Ring of Fire".into()]).unwrap();
        let w = MagicItem { ids: vec![7], win, art: None, tried: false };
        assert!(matches!(w.act(Some(MagicItemRequest::Use(0))), Out::SendClose(Intent::UseItem { item: 7 })));
    }
}
