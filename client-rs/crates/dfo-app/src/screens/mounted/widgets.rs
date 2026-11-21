//! The classic widgets the screens never mounted, opened where the JS opens them:
//!
//! - the use-magic-item window (src/ui/useMagicItemWindow.js `createUseMagicItemWindow`) on the UseMagicItem key
//!   (src/ui/input.js `case 'UseMagicItem'` -> `ctx.openUseMagicItem`, src/scenes/world.js `openUseMagicItem`);
//! - the spell maker (src/ui/spell/spellMakerWindow.js) at the `spellmaker` door (the mages' guild's Make Spell
//!   service, src/ui/guildServiceWindow.js).
//!
//! Each press goes to the world as a request; nothing here decides.

use std::path::Path;

use dfo_assets::palette::DfPalette;
use dfo_intent::{Intent, Player};
use dfo_render::Gpu;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::native_metrics;
use dfo_ui::text::Font;
use dfo_ui::Quads;
use dfo_ui_cards::magic_item::{MagicItemRequest, UseMagicItemWindow, NO_ITEM_TO_ACTIVATE_TEXT, PICKER_IMG};
use dfo_ui_panes::listpicker::PickerAnswer;
use dfo_ui_panes::spellmaker::{MakerArt, MakerRequest, MakerView, SpellMakerWindow, EDITOR_IMG, MAIN_IMG, SELECT_IMG};

use crate::panels::ask_named;

/// The door the world opens the spell maker at.
pub const SPELLMAKER_DOOR: &str = "spellmaker";

/// The widgets' pictures, read once from ARENA2.
#[derive(Default)]
pub struct WidgetArt {
    pub picker: Option<Art>,
    pub maker: Option<MakerArt>,
}

impl WidgetArt {
    pub fn load(gpu: &Gpu, ui: &mut UiRenderer, arena2: &Path) -> WidgetArt {
        let read = |name: &str| dfo_scene::build::read_arena2(arena2, name).ok();
        let Some(pal) = read("ART_PAL.COL").and_then(|b| DfPalette::from_file(&b, "ART_PAL.COL").ok()) else {
            return WidgetArt::default();
        };
        let mut up = |p: &dfo_ui::image::UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
        let mut img = |n: &str| load_img_art(&read, &pal, n, &mut up).ok();
        let picker = img(PICKER_IMG);
        let (main, select, editor) = (img(MAIN_IMG), img(SELECT_IMG), img(EDITOR_IMG));
        let icons = img(dfo_ui::spellbook::ICON_SHEET);
        let boxes = (|| {
            Some(MsgBoxArt {
                slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut up).ok()?,
                buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut up).ok()?,
            })
        })();
        let maker = match (main, select, editor, boxes) {
            (Some(main), Some(select), Some(editor), Some(boxes)) => {
                Some(MakerArt { main, select, editor, icons, picker, boxes })
            }
            _ => None,
        };
        WidgetArt { picker, maker }
    }
}

/// `usableMagicItems` over the online pack: the items the pack lists on its magic tab, worn ones left out.
// shortcut: the wire's Item carries no enchantments, so "has a CastWhenUsed enchantment or is a potion"
// (useMagicItemWindow.js:usableMagicItems) reads as "listed on the magic items tab"; upgrade when Item says its
// enchantment kinds. PARTLY.
pub fn usable_items(p: &Player) -> Vec<(u64, String)> {
    p.items.iter().filter(|i| i.worn.is_none() && i.tab == 1).map(|i| (i.id, i.name.clone())).collect()
}

pub enum Widget {
    Magic(UseMagicItemWindow, Vec<u64>),
    Maker(Box<SpellMakerWindow>, MakerView),
}

/// The open widget and what it asked.
#[derive(Default)]
pub struct Widgets {
    pub open: Option<Widget>,
    /// The HUD line a refused opening says (DaggerfallUI.cs:585 `noItemToActivate`).
    pub said: Option<String>,
}

fn maker_intent(r: &MakerRequest, v: &MakerView) -> Option<Intent> {
    if let Some(a) = r.ask(v) {
        return Some(ask_named(SPELLMAKER_DOOR, "Buy", a.args));
    }
    // CLIENT-DECIDES nothing: the maker's law (src/systems/spell/spellMaker.js) is the world's; each press goes as
    // the door's request.
    let (verb, args): (&str, Vec<String>) = match r {
        MakerRequest::AddEffect => ("AddEffect", vec![]),
        MakerRequest::Picked(PickerAnswer::Pick(i)) => ("Picked", vec![i.to_string()]),
        MakerRequest::Picked(PickerAnswer::Cancel) => ("PickCancel", vec![]),
        MakerRequest::AlterSlot(s) => ("AlterSlot", vec![s.to_string()]),
        MakerRequest::EditSlot(s) => ("EditSlot", vec![s.to_string()]),
        MakerRequest::DeleteSlot(s) => ("DeleteSlot", vec![s.to_string()]),
        MakerRequest::Target(i) => ("Target", vec![i.to_string()]),
        MakerRequest::Element(i) => ("Element", vec![i.to_string()]),
        MakerRequest::Icon(i) => ("Icon", vec![i.to_string()]),
        MakerRequest::SelectIcon => ("SelectIcon", vec![]),
        MakerRequest::Name(n) => ("Name", vec![n.clone()]),
        MakerRequest::Buy => return None,
        MakerRequest::New => ("New", vec![]),
        MakerRequest::Exit => ("Exit", vec![]),
        MakerRequest::Step(f, d) => ("Step", vec![(*f).to_string(), d.to_string()]),
        MakerRequest::CloseEditor => ("CloseEditor", vec![]),
        MakerRequest::Dismissed(id) => ("Dismissed", vec![id.to_string()]),
    };
    Some(ask_named(SPELLMAKER_DOOR, verb, args))
}

impl Widgets {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// `openUseMagicItem` (src/scenes/world.js): the window over the usable items, or the refusal line when none.
    pub fn open_magic(&mut self, p: &Player) {
        let usable = usable_items(p);
        let ids = usable.iter().map(|u| u.0).collect();
        match UseMagicItemWindow::new(usable.into_iter().map(|u| u.1).collect()) {
            Some(w) => self.open = Some(Widget::Magic(w, ids)),
            None => self.said = Some(NO_ITEM_TO_ACTIVATE_TEXT.into()),
        }
    }

    /// The world's door: the spell maker opens at its door and closes when the door shuts.
    pub fn door(&mut self, door: Option<&str>, p: Option<&Player>) {
        let at_maker = door == Some(SPELLMAKER_DOOR);
        match (&mut self.open, at_maker) {
            (Some(Widget::Maker(_, v)), true) => {
                if let Some(p) = p {
                    v.gold = p.gold;
                }
            }
            (Some(Widget::Maker(..)), false) => self.open = None,
            (None, true) => {
                // shortcut: the maker's slots, costs and spell points are not on the wire; the view holds the purse
                // and the name typed. Upgrade when the door carries the maker's view. PARTLY.
                let v = MakerView { gold: p.map_or(0, |p| p.gold), ..MakerView::default() };
                self.open = Some(Widget::Maker(Box::default(), v));
            }
            _ => {}
        }
    }

    /// A key (down or up). `closes`: Escape or the UseMagicItem binding. Returns the requests; `None` when not taken.
    pub fn key(&mut self, code: &str, ch: Option<char>, down: bool, closes: bool) -> Option<Vec<Intent>> {
        let mut out = Vec::new();
        match self.open.as_mut()? {
            Widget::Magic(w, ids) => {
                let r = if down { w.key_down(code, closes) } else { w.key_up(closes) };
                match r {
                    // MagicItemPicker_OnItemPicked: close first, then use.
                    Some(MagicItemRequest::Use(i)) => {
                        out.extend(ids.get(i).map(|&item| Intent::UseItem { item }));
                        self.open = None;
                    }
                    Some(MagicItemRequest::Close) => self.open = None,
                    None => {}
                }
            }
            Widget::Maker(w, v) => {
                if !down {
                    return Some(out);
                }
                if let Some(r) = w.key(v, code, 0, ch) {
                    if let MakerRequest::Name(n) = &r {
                        v.name = n.clone();
                    }
                    out.extend(maker_intent(&r, v));
                }
            }
        }
        Some(out)
    }

    /// A press at native `(vx, vy)`.
    pub fn click(&mut self, font: &Font, vx: f64, vy: f64, now: f64) -> Option<Vec<Intent>> {
        let mut out = Vec::new();
        match self.open.as_mut()? {
            Widget::Magic(w, ids) => match w.click(font, vx, vy, now) {
                Some(MagicItemRequest::Use(i)) => {
                    out.extend(ids.get(i).map(|&item| Intent::UseItem { item }));
                    self.open = None;
                }
                Some(MagicItemRequest::Close) => self.open = None,
                None => {}
            },
            Widget::Maker(w, v) => {
                if let Some(r) = w.click(v, None, vx, vy, now * 1000.0) {
                    out.extend(maker_intent(&r, v));
                }
            }
        }
        Some(out)
    }

    pub fn draw(&mut self, q: &mut Quads, font: &Font, art: &WidgetArt, w: f64, h: f64) {
        let m = native_metrics(w, h);
        match self.open.as_mut() {
            Some(Widget::Magic(win, _)) => win.picker.draw(q, art.picker, m, font),
            Some(Widget::Maker(win, v)) => {
                if let Some(a) = &art.maker {
                    win.draw(q, w, h, v, None, a, font, None);
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Item;

    fn pack() -> Player {
        let it = |id, tab, worn| Item { id, name: format!("i{id}"), tab, worn, ..Item::default() };
        Player { items: vec![it(1, 0, None), it(2, 1, None), it(3, 1, Some(4))], ..Player::default() }
    }

    #[test]
    fn the_magic_window_lists_and_uses() {
        let mut w = Widgets::default();
        w.open_magic(&Player::default());
        assert!(!w.is_open() && w.said.is_some());
        w.open_magic(&pack());
        assert!(w.is_open());
        let out = w.key("Digit1", None, true, false).unwrap();
        assert_eq!(out, vec![Intent::UseItem { item: 2 }]);
        assert!(!w.is_open());
    }

    #[test]
    fn the_magic_window_closes_on_the_release() {
        let mut w = Widgets::default();
        w.open_magic(&pack());
        w.key("KeyU", None, false, true); // the opening press's release closes nothing
        assert!(w.is_open());
        w.key("KeyU", None, true, true);
        w.key("KeyU", None, false, true);
        assert!(!w.is_open());
    }

    #[test]
    fn the_maker_follows_its_door() {
        let mut w = Widgets::default();
        w.door(Some(SPELLMAKER_DOOR), None);
        assert!(w.is_open());
        let out = w.key("Escape", None, true, true).unwrap_or_default();
        let _ = out;
        w.door(None, None);
        assert!(!w.is_open());
    }
}
