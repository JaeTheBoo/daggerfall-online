//! The profile's Skin card (`src/ui/skinCard.js`): the Look toggle (Skins or Layered Gearing), and either the on-foot
//! panel or the two layered bodies, then the mounted panel. A panel is closed to the skin worn (its picture and name)
//! and opens under itself to a grid of the skins it offers; one is open at a time, and a skin chosen closes it. With the
//! Eye of the Beholder mod off the card offers its switch instead.
//!
//! The offer (`skinSets`: each set's name and front-on picture) and what is worn (`wornSkin`) are the host's, read from
//! the mod's settings and the sprite tables; a press goes out as a [`SkinRequest`] that writes one setting.
use dfo_intent::UiAsk;
use dfo_ui::hud::Art;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::sheet::{Align, Face, View};
use dfo_ui_enhanced::tones::c;

use super::social::{frame, ink};
use crate::flow::Flow;

pub const FOOT: &str = "Graphics.OnFoot";
pub const HORSE: &str = "Graphics.OnHorse";
pub const LAYERED: &str = "Graphics.LayeredGear";
/// `LAYERED_OWN`: Layered Gearing in the character's own body.
pub const LAYERED_OWN: u8 = 3;
/// `EOTB_FOOT_SET_COUNT`: the mod's own on-foot sets; the classes follow them.
pub const EOTB_FOOT_SETS: usize = 16;

const BONE: &str = "#e9e4d9";
const DIM: &str = "#9a9486";
const BRASS: &str = "#c08a3e";
const IRON: &str = "#2b323b";

/// One skin offered: its setting's index, its name, its front-on picture (none outside a build that has the art).
#[derive(Debug, Clone, PartialEq)]
pub struct SkinSet {
    pub index: usize,
    pub name: String,
    pub art: Option<Art>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkinSets {
    pub foot: Vec<SkinSet>,
    pub horse: Vec<SkinSet>,
    /// The setting's four: off, female, male, own; the card offers 1 and 2.
    pub layered: Vec<SkinSet>,
}

/// What is worn (`wornSkin`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkinWorn {
    pub foot: usize,
    pub horse: usize,
    pub layered: u8,
    /// The on-foot set was ever chosen (the look sends only a chosen one).
    pub chosen: bool,
    /// The mod is on.
    pub on: bool,
    /// The character's own body is female (`layeredGenderOf(LAYERED_OWN, gender())`).
    pub own_female: bool,
}

/// A setting written: the mod's switch, or a key and the index it wears.
#[derive(Debug, Clone, PartialEq)]
pub enum SkinRequest {
    Enable,
    Wear(&'static str, usize),
}

impl SkinRequest {
    pub fn ask(&self) -> UiAsk {
        let args = match self {
            SkinRequest::Enable => vec!["Enabled".into(), "true".into()],
            SkinRequest::Wear(k, i) => vec![k.to_string(), i.to_string()],
        };
        UiAsk { screen: "skin".into(), verb: "setModSetting".into(), args }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Enable,
    Look(bool),
    Head(&'static str),
    Wear(&'static str, usize),
}

/// The card's own state: the panel open, and the body Layered Gearing last wore this session.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkinCard {
    pub open: Option<&'static str>,
    pub last_body: u8,
}

const PAD: f64 = 20.0;

impl SkinCard {
    pub fn press(&mut self, hit: Hit, w: &SkinWorn) -> Option<SkinRequest> {
        match hit {
            Hit::Enable => Some(SkinRequest::Enable),
            Hit::Look(on) => {
                if on == (w.layered > 0) {
                    return None;
                }
                self.open = None;
                let body = if self.last_body > 0 { self.last_body } else { LAYERED_OWN };
                Some(SkinRequest::Wear(LAYERED, if on { body as usize } else { 0 }))
            }
            Hit::Head(k) => {
                self.open = if self.open == Some(k) { None } else { Some(k) };
                None
            }
            Hit::Wear(k, i) => {
                self.open = None;
                Some(SkinRequest::Wear(k, i))
            }
        }
    }

    /// The card at `r.x, r.y`, `r.w` wide (`.card`: a 1px edge, 20px padding); answers its box.
    pub fn draw(&mut self, f: &mut Flow<'_, '_, Hit>, sets: &SkinSets, w: &SkinWorn) -> Rect {
        if w.layered == 1 || w.layered == 2 {
            self.last_body = w.layered;
        }
        let top = f.y;
        let at = f.sheet.items.len();
        let (x0, w0) = (f.x, f.w);
        f.x += 1.0 + PAD;
        f.w -= 2.0 + 2.0 * PAD;
        f.y += 1.0 + PAD;
        self.body(f, sets, w);
        let r = Rect::new(x0, top, w0, f.y + PAD + 1.0 - top);
        let mut back = dfo_ui_enhanced::sheet::Sheet::new();
        back.fill(r, c("#12161b"));
        frame(&mut back, r, IRON);
        let mut rest = f.sheet.items.split_off(at);
        f.sheet.items.append(&mut back.items);
        f.sheet.items.append(&mut rest);
        f.x = x0;
        f.w = w0;
        f.y = r.bottom();
        r
    }

    fn body(&self, f: &mut Flow<'_, '_, Hit>, sets: &SkinSets, w: &SkinWorn) {
        f.sheet.text(f.x, f.y, "Skin", Face::Title, ink(BONE), Align::Left);
        f.y += 27.0 + 4.0;
        if !w.on {
            meta(
                f,
                "Your third-person look comes from Eye of the Beholder, which is off. Turn it on to choose a skin.",
            );
            let label = "Turn it on";
            let bw = f.v.measure.width(Face::Body, label) + 42.0;
            let r = Rect::new((f.x + (f.w - bw) / 2.0).round(), f.y, bw, 46.0);
            frame(f.sheet, r, BRASS);
            f.sheet.label(f.v, r, label, Face::Body, ink(BRASS));
            f.sheet.hit(r, Hit::Enable);
            f.y = r.bottom();
            return;
        }
        meta(f, "How you look in third person, and to other players who don\u{2019}t see you in a Morrowind body.");
        let layered_on = w.layered > 0;
        self.look_toggle(f, layered_on);
        if layered_on {
            meta(
                f,
                "On foot you are drawn in the helmet, chest and leg armor you wear. On a horse you are drawn in your \
                 mounted skin.",
            );
            group(f, "Body");
            let own = w.layered == LAYERED_OWN;
            let worn = if own {
                if w.own_female {
                    1
                } else {
                    2
                }
            } else {
                w.layered as usize
            };
            let bodies: Vec<&SkinSet> = sets.layered.iter().filter(|s| s.index == 1 || s.index == 2).collect();
            grid(f, &bodies, LAYERED, worn);
            if own {
                hint(f, "Your character's own body, until you choose one.");
            }
        } else {
            if !w.chosen {
                hint(f, "Until you choose one, other players see you as your class.");
            }
            let groups = [("Eye of the Beholder", 0, EOTB_FOOT_SETS), ("Original classes", EOTB_FOOT_SETS, usize::MAX)];
            self.panel(f, "On foot", FOOT, &sets.foot, w.foot, &groups);
        }
        self.panel(f, "Mounted", HORSE, &sets.horse, w.horse, &[("", 0, usize::MAX)]);
    }

    /// `.skinmode`: "Look" and the two presses, centred.
    fn look_toggle(&self, f: &mut Flow<'_, '_, Hit>, layered_on: bool) {
        let v = f.v;
        let modes = [(false, "Skins"), (true, "Layered Gearing (WIP)")];
        let widths: Vec<f64> = modes.iter().map(|(_, n)| v.measure.width(Face::Small, n) + 26.0).collect();
        let look_w = v.measure.width(Face::Body, "Look");
        let total = look_w + 10.0 + dfo_js::sum(widths.iter().copied()) + 6.0;
        // its 10px top margin folds into the note's 16px above it
        let y = f.y;
        let mut x = (f.x + (f.w - total) / 2.0).round();
        f.sheet.text(x, y + 9.0, "Look", Face::Body, ink(BONE), Align::Left);
        x += look_w + 10.0;
        for ((on, name), bw) in modes.iter().zip(widths) {
            let r = Rect::new(x, y, bw, 36.0);
            let chosen = *on == layered_on;
            f.sheet.fill(r, c(if chosen { "rgba(192,138,62,0.12)" } else { "rgba(0,0,0,0.25)" }));
            frame(f.sheet, r, if chosen { BRASS } else { IRON });
            f.sheet.label(v, r, name, Face::Small, ink(if chosen { BONE } else { DIM }));
            f.sheet.hit(r, Hit::Look(*on));
            x += bw + 6.0;
        }
        f.y = y + 36.0;
    }

    fn panel(
        &self,
        f: &mut Flow<'_, '_, Hit>,
        label: &str,
        key: &'static str,
        sets: &[SkinSet],
        worn: usize,
        groups: &[(&str, usize, usize)],
    ) {
        let is_open = self.open == Some(key);
        let top = f.y + 10.0;
        let at = f.sheet.items.len();
        let head = Rect::new(f.x + 1.0, top + 1.0, f.w - 2.0, 64.0);
        let mut x = head.x + 12.0;
        if let Some(a) = sets.iter().find(|s| s.index == worn).and_then(|s| s.art) {
            let aw = (a.w * 56.0 / a.h).round();
            f.sheet.image(Rect::new(x, head.y + 4.0, aw, 56.0), a.tex);
            x += aw + 12.0;
        }
        let name = sets.iter().find(|s| s.index == worn).map_or("", |s| s.name.as_str());
        f.sheet.text(x, head.y + 13.0, label, Face::Body, ink(BONE), Align::Left);
        f.sheet.text(x, head.y + 33.0, name, Face::Body, ink(BONE), Align::Left);
        chevron(f, Rect::new(head.right() - 12.0 - 8.0, head.y + 28.0, 8.0, 5.0), is_open);
        f.sheet.hit(head, Hit::Head(key));
        f.y = head.bottom();
        if is_open {
            f.sheet.fill(Rect::new(head.x, f.y, head.w, 1.0), c(IRON));
            f.y += 1.0;
            let (x0, w0) = (f.x, f.w);
            f.x = head.x + 8.0;
            f.w = head.w - 16.0;
            let mut first = true;
            for (g, from, to) in groups {
                let mine: Vec<&SkinSet> = sets.iter().filter(|s| s.index >= *from && s.index < *to).collect();
                if mine.is_empty() {
                    continue;
                }
                if g.is_empty() {
                    if first {
                        f.y += 8.0;
                    }
                } else {
                    group(f, g);
                }
                grid(f, &mine, key, worn);
                first = false;
            }
            f.y += 8.0;
            f.x = x0;
            f.w = w0;
        }
        let r = Rect::new(f.x, top, f.w, f.y + 1.0 - top);
        let mut back = dfo_ui_enhanced::sheet::Sheet::new();
        back.fill(r, c("rgba(0,0,0,0.2)"));
        frame(&mut back, r, if is_open { BRASS } else { IRON });
        let mut rest = f.sheet.items.split_off(at);
        f.sheet.items.append(&mut back.items);
        f.sheet.items.append(&mut rest);
        f.y = r.bottom();
    }
}

/// `.card .meta`: 13px dim words, 16px under.
fn meta(f: &mut Flow<'_, '_, Hit>, text: &str) {
    f.para(text, Face::Small, ink(DIM), 16.0, 0.0);
    f.y += 16.0;
}

/// `.skinhint`: brass small print, 5px under what stands above.
fn hint(f: &mut Flow<'_, '_, Hit>, text: &str) {
    f.y += 5.0;
    f.para(text, Face::Small, ink(BRASS), 16.0, 0.0);
}

/// `.skingroup`: a shelf's name over its grid (margin 10 0 6).
fn group(f: &mut Flow<'_, '_, Hit>, text: &str) {
    f.y += 10.0;
    f.sheet.text(f.x, f.y, text.to_uppercase(), Face::Small, ink(DIM), Align::Left);
    f.y += 13.0 + 6.0;
}

/// A small down (or, open, up) triangle in brass.
fn chevron(f: &mut Flow<'_, '_, Hit>, r: Rect, up: bool) {
    for i in 0..5 {
        let row = if up { i } else { 4 - i };
        let half = row as f64;
        f.sheet.fill(Rect::new(r.x + 4.0 - half, r.y + i as f64, 2.0 * half + 1.0, 1.0), c(BRASS));
    }
}

/// `.skingrid`: tiles `repeat(auto-fill, minmax(86px, 1fr))`, 6px gaps; each its picture over its name, the worn one
/// in brass.
fn grid(f: &mut Flow<'_, '_, Hit>, sets: &[&SkinSet], key: &'static str, worn: usize) {
    let v: &View = f.v;
    let cols = ((f.w + 6.0) / 92.0).floor().max(1.0) as usize;
    let tw = (f.w - 6.0 * (cols - 1) as f64) / cols as f64;
    let lines: Vec<Vec<String>> = sets.iter().map(|s| v.measure.wrap(Face::Small, &s.name, tw - 10.0)).collect();
    for (row, chunk) in sets.chunks(cols).enumerate() {
        let tallest = (0..chunk.len()).map(|i| lines[row * cols + i].len()).max().unwrap_or(1) as f64;
        let th = 6.0 + 72.0 + 4.0 + 13.0 * tallest + 6.0 + 2.0;
        for (i, s) in chunk.iter().enumerate() {
            let r = Rect::new((f.x + i as f64 * (tw + 6.0)).round(), f.y, tw.round(), th);
            let on = s.index == worn;
            f.sheet.fill(r, c(if on { "rgba(192,138,62,0.12)" } else { "rgba(0,0,0,0.25)" }));
            frame(f.sheet, r, if on { BRASS } else { IRON });
            if on {
                frame(f.sheet, r.inset(1.0), BRASS);
            }
            if let Some(a) = s.art {
                let aw = (a.w * 72.0 / a.h).round();
                f.sheet.image(Rect::new((r.x + (r.w - aw) / 2.0).round(), r.y + 7.0, aw, 72.0), a.tex);
            }
            let mut y = r.y + 7.0 + 72.0 + 4.0;
            // a one-line name sits centred (the column's `align-items: center`); a wrapped one fills the tile, read left
            let name = &lines[row * cols + i];
            let (x, al) = if name.len() == 1 { (r.x + r.w / 2.0, Align::Centre) } else { (r.x + 5.0, Align::Left) };
            for l in name {
                f.sheet.text(x, y, l.clone(), Face::Small, ink(if on { BONE } else { DIM }), al);
                y += 13.0;
            }
            f.sheet.hit(r, Hit::Wear(key, s.index));
        }
        f.y += th + 6.0;
    }
    f.y -= 6.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::{MonoMeasure, Sheet};
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn sets() -> SkinSets {
        let s = |i: usize, n: &str| SkinSet { index: i, name: n.into(), art: None };
        SkinSets {
            foot: vec![s(0, "Light Fighter (female)"), s(16, "Mage")],
            horse: vec![s(0, "Light Fighter (female)"), s(1, "Medium Fighter (male)")],
            layered: vec![s(0, "Off"), s(1, "Female"), s(2, "Male"), s(3, "Own")],
        }
    }

    #[test]
    fn panels_open_one_at_a_time_and_the_look_toggle_wears_the_last_body() {
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let mut card = SkinCard::default();
        let worn = SkinWorn { on: true, layered: 0, ..SkinWorn::default() };
        assert_eq!(card.press(Hit::Head(HORSE), &worn), None);
        let mut s = Sheet::new();
        card.draw(&mut Flow::new(&mut s, &v, 0.0, 420.0, 0.0), &sets(), &worn);
        assert!(s.hits().iter().any(|(_, h)| *h == Hit::Wear(HORSE, 1)), "the open panel's grid");
        assert!(s.hits().iter().all(|(_, h)| *h != Hit::Wear(FOOT, 16)), "the closed one shows no grid");
        assert_eq!(card.press(Hit::Wear(HORSE, 1), &worn), Some(SkinRequest::Wear(HORSE, 1)));
        assert_eq!(card.open, None);
        assert_eq!(card.press(Hit::Look(true), &worn), Some(SkinRequest::Wear(LAYERED, 3)), "own body first");
        let male = SkinWorn { layered: 2, ..worn.clone() };
        card.draw(&mut Flow::new(&mut Sheet::new(), &v, 0.0, 420.0, 0.0), &sets(), &male);
        assert_eq!(card.press(Hit::Look(false), &male), Some(SkinRequest::Wear(LAYERED, 0)));
        assert_eq!(card.press(Hit::Look(true), &worn), Some(SkinRequest::Wear(LAYERED, 2)), "the body last worn");
        let off = SkinWorn::default();
        let mut s = Sheet::new();
        card.draw(&mut Flow::new(&mut s, &v, 0.0, 420.0, 0.0), &sets(), &off);
        assert_eq!(s.hits().len(), 1, "only the switch");
        assert_eq!(SkinRequest::Enable.ask().args, vec!["Enabled", "true"]);
    }
}
