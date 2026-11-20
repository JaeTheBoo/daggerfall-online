//! Shots of dfo-ui-frame's drawn screens at 960x600, one PNG each, to set beside the JS shots
//! (`client-rs/conformance/shots/uib/frame-*.js`).
//! `cargo run -p dfo-ui-frame --example frame -- <out-dir> [<shot> ...]`: the named shots only, else every one.
mod common;

use common::{read_arena2, Shots, H, W};
use dfo_assets::palette::DfPalette;
use dfo_ui::image::load_img_art;
use dfo_ui_frame::mid_text::MidScreenText;
use dfo_ui_frame::prison::PrisonScreen;
use dfo_ui_frame::staff::{Follow, StaffFollowBar};
use dfo_ui_frame::start_choice::{StartChoiceScreen, StartOption};

const STARTS: [(&str, &str); 8] = [
    ("IliacBay", "Breton/Redguard"),
    ("Skyrim", "Nord"),
    ("Morrowind", "DarkElf"),
    ("Imperial", ""),
    ("BlackMarsh", "Argonian"),
    ("Elsweyr", "Khajiit"),
    ("Valenwood", "WoodElf"),
    ("Sumurset", "HighElf"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Shots::new()?;
    let (w, h) = (W as f64, H as f64);
    let only: Vec<String> = std::env::args().skip(2).collect();
    let want = |n: &str| only.is_empty() || only.iter().any(|o| o == n);

    if want("startchoice") {
        // A Nord's start question, the Imperial start shut by the host.
        let options = STARTS
            .iter()
            .map(|(key, home)| StartOption {
                key: key.to_string(),
                homeland: home.split('/').any(|r| r == "Nord"),
                lock_note: (*key == "Imperial").then(|| "Offline only".to_string()),
            })
            .collect();
        let mut q = Vec::new();
        StartChoiceScreen::new(options).draw(&mut q, &s.f3, w, h);
        s.save("uib-rs-frame-startchoice", &q)?;
    }

    if want("prison") {
        // The prison screen with twelve days to serve.
        let pal = DfPalette::default();
        let read = |n: &str| read_arena2(n);
        let mut up = |p: &dfo_ui::image::UiImage| s.upload(p);
        let art = load_img_art(&read, &pal, "PRIS00I0.IMG", &mut up)?;
        let mut q = Vec::new();
        PrisonScreen::new(12, None).draw(&mut q, Some(art), &s.f3, w, h);
        s.save("uib-rs-frame-prison", &q)?;
    }

    if want("midtext") {
        // The mid-screen line at its default height.
        let mut t = MidScreenText::default();
        t.set("You feel a little more experienced.", 60.0);
        let mut q = Vec::new();
        t.draw(&mut q, &s.f3, w, h);
        s.save("uib-rs-frame-midtext", &q)?;
    }
    if want("followbar") {
        // The staff follow bar while following Mira: Pixelify Sans at 13px.
        let raster = dfo_ui_enhanced::webfont::rasterise(13.0, 400);
        let tex = s.upload(&raster.atlas);
        let face = raster.face(tex, 0.0);
        let f = Follow { following: true, name: "Mira".into(), seeing: true, ..Default::default() };
        let mut q = Vec::new();
        StaffFollowBar::default().draw(&mut q, &face, &f, w);
        s.save("uib-rs-frame-followbar", &q)?;
    }
    Ok(())
}
