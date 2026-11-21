//! The open package's windows built on dfo-ui's shared widgets ([`dfo_ui::widgets`]): the Use Magic Item picker
//! (src/ui/useMagicItemWindow.js, DaggerfallUseMagicItemWindow) on the UseMagicItem key.

use dfo_intent::{Intent, Player};
use dfo_ui::widgets::{ListPick, PickAct};
use dfo_ui::Quads;

use super::{Feed, Out, PCtx, PEv, Panel, PanelId, TexId, UiImage};

/// The window's rows shown at once (DaggerfallListPickerWindow's ten).
const ROWS: usize = 10;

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
            // shortcut: that word is not said on the HUD yet
            if items.is_empty() {
                return None;
            }
            let pick = ListPick::new(items.iter().map(|(_, n)| n.clone()).collect(), ROWS, true);
            Some(Box::new(MagicItem { ids: items.into_iter().map(|(i, _)| i).collect(), pick }))
        }
        PanelId::SpellMaker => Some(Box::new(super::spellmaker_open::make())),
        _ => None,
    }
}

struct MagicItem {
    ids: Vec<u64>,
    pick: ListPick,
}

impl MagicItem {
    fn rect(c: &PCtx) -> [f64; 4] {
        let s = (c.h / 200.0).max(1.0);
        let (w, h) = (180.0 * s, (ROWS as f64 * (c.font.fnt.fixed_height as f64 + 2.0) + 4.0) * s);
        [(c.w - w) / 2.0, (c.h - h) / 2.0, w, h]
    }

    fn act(&self, a: Option<PickAct>) -> Out {
        match a {
            Some(PickAct::Pick(i)) => Out::SendClose(Intent::UseItem { item: self.ids[i] }),
            Some(PickAct::Cancel) => Out::Close,
            None => Out::None,
        }
    }
}

impl Panel for MagicItem {
    fn id(&self) -> PanelId {
        PanelId::MagicItem
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let s = (c.h / 200.0).max(1.0);
        match ev {
            // the key that opened it closes it (useMagicItemWindow.js: the binding's own key)
            PEv::Key { own: true, .. } => Out::Close,
            PEv::Key { code, .. } => {
                let a = self.pick.key(code);
                self.act(a)
            }
            PEv::Wheel { dy, .. } => {
                self.pick.wheel(dy);
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => {
                let a = self.pick.click(c.font, Self::rect(c), s, x, y, c.now);
                self.act(a)
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let s = (c.h / 200.0).max(1.0);
        self.pick.draw(q, c.font, Self::rect(c), s);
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
        let w = MagicItem { ids: vec![7], pick: ListPick::new(vec!["Ring of Fire".into()], ROWS, true) };
        assert!(matches!(w.act(Some(PickAct::Pick(0))), Out::SendClose(Intent::UseItem { item: 7 })));
    }
}
