//! The pack picker (src/ui/packPicker.js packPickerNode) as a window: dfo-ui-intro's [`PackPicker`] lays out the
//! tiles and the sift's bar, dfo-ui's widgets take the search ([`TextInput`]) and the sift's menus ([`ListPick`]),
//! and a pressed tile sends the piece's id as an intent. It opens from the Market's List form.

use dfo_intent::{Item, Player};
use dfo_ui::widgets::{FieldAct, ListPick, PickAct, TextInput};
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::{Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_intro::pack_picker::{
    menus_shown, option_text, PackEntry, PackPicker, PackPress, PackSift, PackWords, SiftKey, SiftOption, SiftRules,
};

use super::{ask, Out, PCtx, PEv, Panel, PanelId, TexId, UiImage};

/// The search field's most chars (packPicker.js siftBar's `maxLength`).
const FIND_MAX: usize = 40;
const MENU_ROWS: usize = 8;

/// The store filter's law on the item rows (storeFilter.js storeFilterAccepts / storeRarityAccepts).
// shortcut: the page is the row's `page` (else its classic tab) and the metal sift is off (Item carries no
// material); upgrade when the item row carries its material.
struct Rules;

fn page_of(i: &Item) -> String {
    i.page.unwrap_or(i.tab).to_string()
}

impl SiftRules<Item> for Rules {
    fn page_accepts(&self, i: &Item, cat: &str) -> bool {
        cat == "all" || page_of(i) == cat
    }
    fn rarity_accepts(&self, i: &Item, r: &str) -> bool {
        r == "all" || i.rarity == r
    }
    fn material_accepts(&self, _i: &Item, m: &str) -> bool {
        m == "all"
    }
    fn rarity(&self, i: &Item) -> Option<String> {
        (!i.rarity.is_empty() && i.rarity != "common").then(|| i.rarity.clone())
    }
}

/// The Market List form's entries (marketTab.js listForm): every pack piece; a worn one may not go.
// CLIENT-DECIDES: a worn piece is refused here; the market's act refuses anything else it will not take.
pub fn entries(p: &Player) -> Vec<PackEntry<Item>> {
    p.items
        .iter()
        .map(|i| PackEntry {
            key: Some(i.id.to_string()),
            item: i.clone(),
            name: i.name.clone(),
            sub: (i.stack > 1).then(|| format!("x{}", i.stack)),
            why: i.worn.is_some().then(|| "Worn".to_string()),
        })
        .collect()
}

/// A menu's choices with their counts (storeFilterOptions / storeRarityOptions).
fn options(es: &[PackEntry<Item>], k: SiftKey) -> Vec<SiftOption> {
    let of = |e: &PackEntry<Item>| match k {
        SiftKey::Page => page_of(&e.item),
        SiftKey::Tier => e.item.rarity.clone(),
        SiftKey::Metal => String::new(),
    };
    let mut out = vec![SiftOption { id: "all".into(), label: "All".into(), count: es.len() }];
    for e in es.iter().filter(|e| e.why.is_none()) {
        let id = of(e);
        if id.is_empty() {
            continue;
        }
        match out.iter_mut().find(|o| o.id == id) {
            Some(o) => o.count += 1,
            None => out.push(SiftOption { label: id.clone(), id, count: 1 }),
        }
    }
    out
}

pub struct PackPick {
    sift: PackSift,
    find: TextInput,
    focused: bool,
    menu: Option<(SiftKey, Vec<SiftOption>, ListPick)>,
    last: Sheet<PackPress>,
    words: PackWords,
}

pub fn make() -> PackPick {
    PackPick {
        sift: PackSift::default(),
        find: TextInput::new("", FIND_MAX),
        focused: false,
        menu: None,
        last: Sheet::new(),
        words: PackWords::default(),
    }
}

fn frame(w: f64, h: f64) -> (Rect, Rect) {
    let (fw, fh) = (640f64.min(w - 32.0), 460f64.min(h - 32.0));
    let r = Rect::new(((w - fw) / 2.0).round(), ((h - fh) / 2.0).round(), fw, fh);
    (r, Rect::new(r.x + 14.0, r.y + 12.0, r.w - 28.0, r.h - 24.0))
}

fn menu_rect(c: &PCtx) -> [f64; 4] {
    let (w, h) = (200.0, MENU_ROWS as f64 * (c.font.fnt.fixed_height as f64 + 2.0) + 4.0);
    [(c.w - w) / 2.0, (c.h - h) / 2.0, w, h]
}

impl PackPick {
    fn set(&mut self, k: SiftKey, id: String) {
        match k {
            SiftKey::Page => self.sift.cat = id,
            SiftKey::Tier => self.sift.rarity = id,
            SiftKey::Metal => self.sift.material = id,
        }
        self.sift.top = 0.0;
    }

    fn press(&mut self, hit: PackPress, c: &PCtx) -> Out {
        match hit {
            PackPress::Pick(i) => {
                let Some(it) = c.player.items.get(i) else { return Out::None };
                return Out::SendClose(ask(PanelId::PackPick, "Pick", vec![it.id.to_string()]));
            }
            PackPress::Find => self.focused = true,
            PackPress::Menu(k) => {
                let opts = options(&entries(c.player), k);
                let pick = ListPick::new(opts.iter().map(option_text).collect(), MENU_ROWS, true);
                self.menu = Some((k, opts, pick));
            }
            PackPress::ShowAll => {
                self.sift.show_all();
                self.find = TextInput::new("", FIND_MAX);
            }
            PackPress::Refused => self.sift.refused_open = !self.sift.refused_open,
        }
        Out::None
    }

    fn menu_act(&mut self, a: Option<PickAct>) {
        match a {
            Some(PickAct::Pick(i)) => {
                if let Some((k, opts, _)) = self.menu.take() {
                    if let Some(o) = opts.get(i) {
                        self.set(k, o.id.clone());
                    }
                }
            }
            Some(PickAct::Cancel) => self.menu = None,
            None => {}
        }
    }
}

impl Panel for PackPick {
    fn id(&self) -> PanelId {
        PanelId::PackPick
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let s = (c.h / 200.0).max(1.0);
        if let Some((_, _, pick)) = self.menu.as_mut() {
            let a = match ev {
                PEv::Key { code, .. } => pick.key(code),
                PEv::Wheel { dy, .. } => {
                    pick.wheel(dy);
                    None
                }
                PEv::Down { x, y, right: false, .. } => pick.click(c.font, menu_rect(c), s, x, y, c.now),
                _ => None,
            };
            self.menu_act(a);
            return Out::None;
        }
        match ev {
            PEv::Key { code, ch, .. } if self.focused => {
                match self.find.key(code, ch.filter(|c| !c.is_control())) {
                    Some(FieldAct::Submit(_)) | Some(FieldAct::Cancel) => self.focused = false,
                    None => {}
                }
                // the tiles refill in place under the keys (workSift.js typedField)
                self.sift.query = self.find.text.clone();
                Out::None
            }
            PEv::Key { code: "Escape", .. } => Out::Close,
            PEv::Down { x, y, right: false, .. } => {
                self.focused = false;
                match self.last.hit_at(x, y) {
                    Some(h) => self.press(h, c),
                    None => Out::None,
                }
            }
            PEv::Wheel { dy, .. } => {
                self.sift.top = (self.sift.top + dy).max(0.0);
                Out::None
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(art) = c.enh else { return };
        let fonts = art.fonts(c.dress);
        let v = View::new(c.w, c.h, c.dress, fonts);
        let es = entries(c.player);
        let rules = Rules;
        let pages = options(&es, SiftKey::Page).len();
        let tiers = options(&es, SiftKey::Tier).len();
        let menus = menus_shown(pages, tiers, 0, &self.sift, true)
            .into_iter()
            .map(|k| {
                let cur = match k {
                    SiftKey::Page => &self.sift.cat,
                    SiftKey::Tier => &self.sift.rarity,
                    SiftKey::Metal => &self.sift.material,
                };
                let word = options(&es, k).iter().find(|o| &o.id == cur).map_or_else(|| cur.clone(), option_text);
                (k, word)
            })
            .collect();
        let picture = |_: &Item| None;
        let picker = PackPicker {
            entries: &es,
            chosen: None,
            sift: &self.sift,
            rules: &rules,
            words: &self.words,
            menus,
            picture: &picture,
        };
        let (win, inner) = frame(c.w, c.h);
        let mut s = Sheet::new();
        s.fill(win, [0.055, 0.06, 0.075, 1.0]);
        s.boxed(win, Role::Window, Look::REST);
        s.clip(inner);
        let (body, _) = picker.sheet(&v, Rect { y: inner.y - self.sift.top, ..inner });
        s.extend(body);
        s.unclip();
        art.paint(q, c.dress, &s);
        self.last = s;
        if self.focused {
            let r = [inner.x, inner.y - self.sift.top, inner.w.min(TILE_FIND_W), c.font.fnt.fixed_height as f64 + 6.0];
            self.find.draw(q, c.font, r, 1.0, true);
        }
        if let Some((_, _, pick)) = &self.menu {
            pick.draw(q, c.font, menu_rect(c), (c.h / 200.0).max(1.0));
        }
    }
}

/// The caret's field over the bar's search box while it is typed in.
const TILE_FIND_W: f64 = 220.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worn_pieces_are_refused_and_menus_count() {
        let items = vec![
            Item { id: 1, name: "Sword".into(), tab: 0, ..Item::default() },
            Item { id: 2, name: "Ring".into(), tab: 1, worn: Some(3), ..Item::default() },
            Item { id: 3, name: "Axe".into(), tab: 0, ..Item::default() },
        ];
        let p = Player { items, ..Player::default() };
        let es = entries(&p);
        assert_eq!(es[1].why.as_deref(), Some("Worn"));
        let o = options(&es, SiftKey::Page);
        assert_eq!((o[1].id.as_str(), o[1].count), ("0", 2));
        let mut w = make();
        w.set(SiftKey::Page, "0".into());
        assert_eq!(w.sift.cat, "0");
    }
}
