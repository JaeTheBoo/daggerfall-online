//! The pack picker in the Plus dress, the same pack as `conformance/shots/uia/intro-packpick.js`: writes
//! `<dir>/uia-rs-intro-packpick-<v>.png`. Run: `cargo run -p dfo-ui-intro --example packpick -- <dir> <v>`.
mod common;

use common::{read_arena2, Shots};
use dfo_assets::fnt::FntFile;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::{frame_rgba, Kit, KitArt, Rect, FRAME_N};
use dfo_ui_enhanced::sheet::{Fonts, View};
use dfo_ui_enhanced::skin::{Dress, Skin};
use dfo_ui_intro::pack_picker::{PackEntry, PackPicker, PackSift, PackWords, SiftKey, SiftRules};

type It = (&'static str, Option<&'static str>);

struct Law;
impl SiftRules<It> for Law {
    fn page_accepts(&self, _: &It, _: &str) -> bool {
        true
    }
    fn rarity_accepts(&self, i: &It, r: &str) -> bool {
        r == "all" || i.1.unwrap_or("common") == r
    }
    fn material_accepts(&self, _: &It, _: &str) -> bool {
        true
    }
    fn rarity(&self, i: &It) -> Option<String> {
        i.1.map(String::from)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let mut font = |name: &str, s: f64| -> Result<(Font, f64), String> {
        let fnt = FntFile::load(&read_arena2(name).ok_or(format!("{name}: no ARENA2"))?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        Ok((Font { tex: shots.ui.upload(&shots.gpu, w, h, &rgba), fnt }, s))
    };
    let fonts = Fonts {
        title: font("FONT0000.FNT", 2.0)?,
        body: font("FONT0003.FNT", 2.0)?,
        small: font("FONT0003.FNT", 1.5)?,
        web: None,
    };
    let n = FRAME_N as u32;
    let frame = shots.ui.upload(&shots.gpu, n, n, &frame_rgba());
    let dress = Dress::new(Skin::EnhancedPlus, None);
    let kit = Kit::new(dress, Some(KitArt { frame }));
    let view = View::new(common::W as f64, common::H as f64, dress, &fonts);
    let e = |name: &str, item: It, sub: Option<&str>, why: Option<&str>| PackEntry {
        key: None,
        item,
        name: name.into(),
        sub: sub.map(String::from),
        why: why.map(String::from),
    };
    let entries = vec![
        e("Iron Longsword", ("w", Some("rare")), Some("Rare"), None),
        e("Steel Dagger", ("w", None), Some("Worn"), None),
        e("Iron Longsword", ("w", None), Some("New"), None),
        e("Quest Letter", ("o", None), None, Some("A quest needs it")),
        e("Leather Boots", ("a", Some("magic")), Some("Magic"), None),
        e("Silver Ring", ("j", None), None, None),
    ];
    let sift = PackSift { refused_open: true, ..PackSift::default() };
    let words = PackWords::default();
    let none = |_: &It| None;
    let picker = PackPicker {
        entries: &entries,
        chosen: Some(2),
        sift: &sift,
        rules: &Law,
        words: &words,
        menus: vec![(SiftKey::Tier, "Rarity".into())],
        picture: &none,
    };
    let (sheet, _) = picker.sheet(&view, Rect::new(10.0, 10.0, 600.0, 580.0));
    let mut quads = Quads::new();
    sheet.draw(&kit, &fonts, &mut quads);
    shots.save(&format!("uia-rs-intro-packpick-{v}"), &quads)
}
