//! A merchant's menu (`src/ui/enhanced/enhancedMerchantPanel.js`, `mountEnhancedMerchantPanel`): the tavern panel's
//! frame at 320px - a title and a column of presses, each with its picture (`MERCHANT_ICONS`, or the press's own).
//! The presses are the host's (the repair and service doors pass them): this draws them and answers which one.
//!
//! Departure: a press's picture is the app's (`icon`, a TexId for the DF icon the JS names by `data-dficon`); without
//! one the word stands alone.

use dfo_ui::TexId;

use super::common::{finish, fit, window, Key};
use crate::kit::{Look, Rect, Role};
use crate::sheet::{Face, Sheet, View};

/// `MERCHANT_ICONS`: each stock press's picture's name.
pub const MERCHANT_ICONS: [(&str, &str); 5] =
    [("Talk", "talk"), ("Sell", "treasure"), ("Banking", "treasure"), ("Repair item", "anvil"), ("Exit", "back")];

/// The icon name a press shows: its own, else `MERCHANT_ICONS`'.
pub fn icon_of<'a>(label: &str, own: Option<&'a str>) -> Option<&'a str> {
    own.or_else(|| MERCHANT_ICONS.iter().find(|(l, _)| *l == label).map(|(_, i)| *i))
}

/// One press.
#[derive(Debug, Clone, PartialEq)]
pub struct MerchantButton {
    pub label: String,
    pub icon: Option<TexId>,
}

/// menuGlyphs.js `DFICON_ROWS` for the panel's presses: 12 rows of 12, `#` lit.
const GLYPHS: [(&str, [&str; 12]); 4] = [
    (
        "talk",
        [
            "............",
            ".##########.",
            "############",
            "##........##",
            "##.######.##",
            "##........##",
            "##.####...##",
            "############",
            ".##########.",
            "..###.......",
            ".##.........",
            "............",
        ],
    ),
    (
        "treasure",
        [
            "............",
            "...######...",
            "..########..",
            "...######...",
            "..########..",
            "...######...",
            "..########..",
            "...######...",
            "..########..",
            "...######...",
            "............",
            "............",
        ],
    ),
    (
        "anvil",
        [
            "............",
            "............",
            "############",
            ".##########.",
            "..########..",
            "....####....",
            "....####....",
            "....####....",
            "...######...",
            "..########..",
            ".##########.",
            "............",
        ],
    ),
    (
        "back",
        [
            "............",
            "....#.......",
            "...##.......",
            "..##########",
            ".###########",
            "..##########",
            "...##.......",
            "....#.......",
            "............",
            "............",
            "............",
            "............",
        ],
    ),
];

/// A glyph's picture, its lit pixels in `ink` (the JS masks the text's colour), the rest clear; None for no glyph.
pub fn glyph_image(name: &str, ink: [u8; 3]) -> Option<dfo_ui::image::UiImage> {
    let rows = GLYPHS.iter().find(|g| g.0 == name)?.1;
    let mut rgba = Vec::with_capacity(12 * 12 * 4);
    for row in rows {
        for b in row.bytes() {
            let a = if b == b'#' { 255 } else { 0 };
            rgba.extend_from_slice(&[ink[0], ink[1], ink[2], a]);
        }
    }
    Some(dfo_ui::image::UiImage { width: 12, height: 12, rgba })
}

/// The panel, one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct MerchantData {
    pub title: String,
    pub buttons: Vec<MerchantButton>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MerchantRequest {
    Press(usize),
    Exit,
    Inside,
}

/// `.tavern-act`'s height (12px padding round a 14px word).
const ROW_H: f64 = 46.0;

/// The panel, built: `.merchant-shell .px-win` (320px), `.sb-top`, then `.tavern-menu-acts` (10px apart).
pub fn sheet(v: &View, d: &MerchantData) -> Sheet<MerchantRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    s.hit(v.screen(), MerchantRequest::Exit);
    let n = d.buttons.len() as f64;
    let h = 52.0 + 18.0 + n * ROW_H + (n - 1.0).max(0.0) * 10.0 + 22.0;
    let win = window(&mut s, v, 320.0_f64.min(v.w * 0.88), h.min(v.h * 0.82));
    s.hit(win, MerchantRequest::Inside);
    let (top, body) = win.cut_top(52.0);
    s.boxed(top, Role::Header, Look::REST);
    s.label(v, top, &fit(v, Face::Body, &d.title.to_uppercase(), top.w - 24.0), Face::Body, k.brass());
    let col = Rect::new(body.x + 22.0, body.y + 18.0, body.w - 44.0, body.h - 40.0);
    for (i, b) in d.buttons.iter().enumerate() {
        let r = Rect::new(col.x, col.y + i as f64 * (ROW_H + 10.0), col.w, ROW_H);
        if r.bottom() > col.bottom() + 0.5 {
            break;
        }
        let look = v.look_at(r);
        s.boxed(r, Role::Button, look);
        let room = match b.icon {
            Some(t) => {
                s.image(Rect::new(r.x + 12.0, r.y + (ROW_H - 24.0) / 2.0, 24.0, 24.0), t);
                r.w - 60.0
            }
            None => r.w - 16.0,
        };
        s.label(v, r, &fit(v, Face::Small, &b.label.to_uppercase(), room), Face::Small, k.ink(Role::Button, look));
        s.hit(r, MerchantRequest::Press(i));
    }
    finish(v, s)
}

/// Back leaves (`onKey`).
pub fn key(k: Key) -> Option<MerchantRequest> {
    (k == Key::Back).then_some(MerchantRequest::Exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goods::common::{boxes_inside, hits_inside};
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn presses_land_and_stay_inside() {
        let m = MonoMeasure { glyph: 7.0 };
        let d = MerchantData {
            title: "The Iron Anvil".into(),
            buttons: ["Repair item", "Talk", "Sell", "Exit"]
                .iter()
                .map(|l| MerchantButton { label: l.to_string(), icon: None })
                .collect(),
        };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::Enhanced, None), &m);
            let s = sheet(&v, &d);
            assert!(hits_inside(&s, v.screen()) && boxes_inside(&s, v.screen()));
            let (r, _) = s.hits().into_iter().find(|(_, q)| *q == MerchantRequest::Press(2)).expect("press");
            assert_eq!(s.hit_at(r.x + 2.0, r.y + 2.0), Some(MerchantRequest::Press(2)));
            assert_eq!(s.hit_at(2.0, 2.0), Some(MerchantRequest::Exit));
        }
        assert_eq!(icon_of("Repair item", None), Some("anvil"));
        assert_eq!(icon_of("Wardrobe", Some("mirror")), Some("mirror"));
        assert_eq!(icon_of("Wardrobe", None), None);
        let img = glyph_image("anvil", [1, 2, 3]).unwrap();
        assert_eq!((img.width, img.rgba[2 * 48 + 3]), (12, 255), "the anvil's face is lit");
        assert!(glyph_image("misc", [0; 3]).is_none());
    }
}
