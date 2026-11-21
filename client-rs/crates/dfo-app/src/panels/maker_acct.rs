//! The Item Maker in the app (src/ui/item/itemMakerWindow.js): the window, with its two boxes over it, the list
//! pickers (`_openPicker`, `_pickPrimary`) as dfo-ui's [`ListPick`] and the rename box (`_openRename`) as its
//! [`TextInput`]. A pick sends `Pick [kind, param, list]` and a name `Rename [text]`; the world keeps both.

use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::widgets::{FieldAct, ListPick, PickAct, TextInput};
use dfo_ui::{Quads, TexId};
use dfo_ui_desk::itemmaker::{ItemMakerArt, ItemMakerState, ItemMakerWindow, MakerRequest};

use super::{arena2_palette, arena2_read, ask, req, Out, PCtx, PEv, Panel, PanelId};

/// DFU's `SMALL_FONT_PICKER_ROWS`: twelve rows in each picker.
const PICKER_ROWS: usize = 12;

/// A box over the window.
enum Over {
    /// The primary picker: the list (`true` powers) and each row's effect.
    Primary(bool, Vec<String>, ListPick),
    /// The secondary picker: the list, the effect, and each row's param.
    Secondary(bool, String, Vec<f64>, ListPick),
    Rename(TextInput),
}

pub struct Maker {
    win: ItemMakerWindow,
    art: Option<ItemMakerArt>,
    tried: bool,
    over: Option<Over>,
}

impl Maker {
    pub fn new() -> Self {
        Maker { win: ItemMakerWindow::default(), art: None, tried: false, over: None }
    }

    fn pick_sent(powers: bool, kind: &str, param: f64) -> Out {
        let list = if powers { "0" } else { "1" };
        Out::Send(ask(PanelId::ItemMaker, "Pick", vec![kind.into(), param.to_string(), list.into()]))
    }

    /// `_pickPrimary`: one param adds straight, more open the secondary picker.
    fn primary(&mut self, s: &dyn ItemMakerState, powers: bool, kind: &str) -> Out {
        match s.secondary(powers, kind) {
            Some((true, rows)) => rows.first().map_or(Out::None, |r| Self::pick_sent(powers, kind, r.0)),
            Some((false, rows)) => {
                let pick = ListPick::new(rows.iter().map(|r| r.1.clone()).collect(), PICKER_ROWS, true);
                self.over = Some(Over::Secondary(powers, kind.into(), rows.iter().map(|r| r.0).collect(), pick));
                Out::None
            }
            None => Out::None,
        }
    }

    fn open(&mut self, s: &dyn ItemMakerState, r: MakerRequest) -> Out {
        match r {
            MakerRequest::Picker(powers) => match s.primary_list(powers) {
                Err(no) => self.win.say(no),
                Ok(rows) => {
                    let pick = ListPick::new(rows.iter().map(|r| r.1.clone()).collect(), PICKER_ROWS, true);
                    self.over = Some(Over::Primary(powers, rows.into_iter().map(|r| r.0).collect(), pick));
                }
            },
            MakerRequest::Rename => match s.rename_seed() {
                Err(no) => self.win.say(no),
                Ok(seed) => {
                    self.over = Some(Over::Rename(TextInput::new(&seed, dfo_net::ui::inbound_acct::MAX_ITEM_NAME)))
                }
            },
            _ => {}
        }
        Out::None
    }

    fn over_input(&mut self, ev: PEv, c: &PCtx, s: &dyn ItemMakerState) -> Out {
        let sc = (c.h / 200.0).max(1.0);
        let r = box_rect(c);
        let Some(over) = self.over.as_mut() else { return Out::None };
        if let Over::Rename(t) = over {
            let PEv::Key { code, ch, .. } = ev else { return Out::None };
            return match t.key(code, ch.filter(|c| !c.is_control())) {
                Some(FieldAct::Submit(text)) => {
                    self.over = None;
                    Out::Send(ask(PanelId::ItemMaker, "Rename", vec![text]))
                }
                Some(FieldAct::Cancel) => {
                    self.over = None;
                    Out::None
                }
                None => Out::None,
            };
        }
        let pick = match over {
            Over::Primary(_, _, p) | Over::Secondary(_, _, _, p) => p,
            Over::Rename(_) => return Out::None,
        };
        let a = match ev {
            PEv::Key { code, .. } => pick.key(code),
            PEv::Wheel { dy, .. } => {
                pick.wheel(dy);
                None
            }
            PEv::Down { x, y, right: false, .. } => pick.click(c.font, r, sc, x, y, c.now),
            _ => None,
        };
        match a {
            None => Out::None,
            Some(PickAct::Cancel) => {
                self.over = None;
                Out::None
            }
            Some(PickAct::Pick(i)) => match self.over.take() {
                Some(Over::Primary(powers, kinds, _)) => match kinds.get(i) {
                    Some(k) => self.primary(s, powers, k),
                    None => Out::None,
                },
                Some(Over::Secondary(powers, kind, params, _)) => {
                    params.get(i).map_or(Out::None, |&p| Self::pick_sent(powers, &kind, p))
                }
                _ => Out::None,
            },
        }
    }
}

impl Default for Maker {
    fn default() -> Self {
        Self::new()
    }
}

fn box_rect(c: &PCtx) -> [f64; 4] {
    let sc = (c.h / 200.0).max(1.0);
    let (w, h) = (120.0 * sc, PICKER_ROWS as f64 * (c.font.fnt.fixed_height as f64 + 2.0) * sc + 4.0);
    [((c.w - w) / 2.0).round(), ((c.h - h) / 2.0).round(), w, h]
}

impl Panel for Maker {
    fn id(&self) -> PanelId {
        PanelId::ItemMaker
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.item_maker.as_deref() else { return Out::Close };
        if self.over.is_some() {
            return self.over_input(ev, c, s);
        }
        let r = match ev {
            PEv::Key { code, .. } => self.win.key(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => Some(self.win.click(s, x, y)),
            PEv::Move { v: Some((x, y)), .. } => {
                self.win.hover(x, y);
                None
            }
            PEv::Wheel { dy, .. } => {
                self.win.wheel(s, PEv::dir(dy));
                None
            }
            _ => None,
        };
        match r {
            None | Some(MakerRequest::None) | Some(MakerRequest::Scrolled) => Out::None,
            Some(MakerRequest::Close) => Out::Close,
            Some(r @ (MakerRequest::Picker(_) | MakerRequest::Rename)) => self.open(s, r),
            Some(r) => Out::Send(req(PanelId::ItemMaker, &r)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(s) = c.feed.item_maker.as_deref() else { return };
        if !self.tried {
            self.tried = true;
            self.art = arena2_palette().and_then(|pal| {
                let mut img = |n: &str| load_img_art(&arena2_read, &pal, n, up).ok();
                Some(ItemMakerArt { base: img("ITEM00I0.IMG")?, tabs: img("ITEM01I0.IMG")?, boxes: None })
            });
        }
        if let Some(art) = &self.art {
            // shortcut: FONT0004's row words are drawn in the window's own font; upgrade when PCtx carries both.
            self.win.draw(q, art, s, c.w, c.h, c.font, c.font);
        }
        let sc = (c.h / 200.0).max(1.0);
        let r = box_rect(c);
        match &self.over {
            Some(Over::Primary(_, _, p) | Over::Secondary(_, _, _, p)) => p.draw(q, c.font, r, sc),
            Some(Over::Rename(t)) => t.draw(q, c.font, [r[0], r[1], r[2], 12.0 * sc], sc, true),
            None => {}
        }
    }
}
