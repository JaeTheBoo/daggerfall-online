//! The character slots, the same wardrobe as `conformance/shots/uia/intro-slots.js`: writes
//! `<dir>/uia-rs-intro-slots-<v>.png`. The law here is a stand-in for the head slot only (the app's is dfo-netrest's).
mod common;

use common::{read_arena2, Shots};
use dfo_assets::fnt::FntFile;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::Quads;
use dfo_ui_enhanced::kit::{frame_rgba, Kit, KitArt, Rect, FRAME_N};
use dfo_ui_enhanced::sheet::{Fonts, View};
use dfo_ui_enhanced::skin::{Dress, Skin};
use dfo_ui_intro::character_slots::{slots_sheet, CharacterSlots, SlotsLaw, Wardrobe, WornKind, ARMORY_SLOTS};

struct Law;
impl SlotsLaw for Law {
    fn kit_piece(&self, kit: Option<&str>, slot: &str) -> Option<String> {
        let i = ARMORY_SLOTS.iter().position(|s| *s == slot)?;
        match (slot, kit?.chars().nth(i)?) {
            ("head", 'a') => Some("burningcrown".into()),
            ("head", 'b') => Some("eternalhalo".into()),
            _ => None,
        }
    }
    fn kit_with(&self, kit: Option<&str>, _: &str, _: Option<&str>) -> Option<String> {
        kit.map(String::from)
    }
    fn effect_worn(&self, _: Option<&str>, _: &str) -> Option<String> {
        None
    }
    /// The Crown's line is Dagon's Fire, painted as the Gatebreaker title (src/ui/playerBadge.js): coal, fire, ember.
    fn paint(&self, _: WornKind, _: &str, key: &str) -> Option<Vec<[f64; 4]>> {
        match key {
            "burningcrown" => Some(vec![[0.62, 0.05, 0.07, 1.0], [1.0, 0.42, 0.08, 1.0], [1.0, 0.82, 0.32, 1.0]]),
            // the Halo's line is Eternal, painted as Genesis
            "eternalhalo" => Some(vec![[0.247, 0.388, 1.0, 1.0], [0.561, 0.357, 1.0, 1.0], [0.839, 0.722, 1.0, 1.0]]),
            _ => None,
        }
    }
    fn word(&self, _: WornKind, _: &str, key: &str) -> String {
        match key {
            "burningcrown" => "Crown of the Burning Door".into(),
            "eternalhalo" => "Eternal Halo".into(),
            k => k.into(),
        }
    }
    fn slot_name(&self, id: &str) -> String {
        match id {
            "head" => "Head",
            "torso" => "Torso",
            "arms" => "Arms",
            "legs" => "Legs",
            "weapon" => "Weapon",
            "kill" => "Kill effect",
            "portal" => "Portals",
            "mount" => "Mount",
            x => x,
        }
        .into()
    }
    fn choices(&self, slot: &str) -> Vec<String> {
        if slot == "head" {
            vec!["burningcrown".into(), "eternalhalo".into()]
        } else {
            Vec::new()
        }
    }
    fn look(&self, _: &str, key: &str, _: bool) -> String {
        if key == "burningcrown" {
            "A circlet of molten iron, with horns of flame and a door of white fire at the brow. Embers lift off the \
             points."
                .into()
        } else {
            String::new()
        }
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
        body: font("FONT0003.FNT", 1.5)?,
        small: font("FONT0003.FNT", 1.25)?,
        web: None,
    };
    let n = FRAME_N as u32;
    let frame = shots.ui.upload(&shots.gpu, n, n, &frame_rgba());
    let dress = Dress::new(Skin::EnhancedPlus, None);
    let kit = Kit::new(dress, Some(KitArt { frame }));
    let view = View::new(common::W as f64, common::H as f64, dress, &fonts);
    let w = Wardrobe { armory: Some("a0000".into()), armory_held: vec!["burningcrown".into()], ..Wardrobe::default() };
    let (sheet, _stage) = slots_sheet(&view, Rect::new(20.0, 20.0, 600.0, 560.0), &CharacterSlots::default(), &w, &Law);
    let mut quads = Quads::new();
    sheet.draw(&kit, &fonts, &mut quads);
    shots.save(&format!("uia-rs-intro-slots-{v}"), &quads)
}
