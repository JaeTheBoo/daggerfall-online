//! `cargo run -p dfo-ui-cards --example heraldry -- <out-dir> <version>`: the heraldry pictures at 960x600, as
//! `<out-dir>/uia-rs-cards-heraldry-<version>.png`. Twin of client-rs/conformance/shots/uia/cards-heraldry.js (same
//! places, same arms): every picture is set on one opaque RGBA sheet, drawn as one quad.
mod common;

use common::{Shots, H, W};
use dfo_scene::naval::flag::{Arms, RawFlag};
use dfo_ui::image::UiImage;
use dfo_ui::{Quad, FULL_UV, WHITE};
use dfo_ui_cards::heraldry::banner_image;
use dfo_ui_cards::heraldry::crest::{blit, canvas, draw_arms, paint_crest};
use dfo_ui_cards::heraldry::flag::flag_image;
use dfo_ui_cards::heraldry::swatch::heraldry_swatch;
use dfo_ui_cards::heraldry::ware::{guild_ware_image, WARE_KEYS};

fn arms(field: &str, border: &str, device: &str) -> Arms {
    Arms { field: field.into(), border: border.into(), device: device.into(), ..Arms::default() }
}

fn flag(
    shape: &str,
    field: &str,
    division: Option<&str>,
    field2: Option<&str>,
    border: &str,
    device: &str,
    charge: Option<&str>,
) -> RawFlag {
    let s = |v: Option<&str>| v.map(str::to_string);
    RawFlag {
        shape: s(Some(shape)),
        field: s(Some(field)),
        division: s(division),
        field2: s(field2),
        border: s(Some(border)),
        device: s(Some(device)),
        charge: s(charge),
        guild: None,
    }
}

/// Sets `img` at (x, y) 1:1.
fn put(sheet: &mut UiImage, img: Option<UiImage>, x: u32, y: u32) {
    if let Some(img) = img {
        blit(sheet, &img, (x as f64, y as f64, img.width as f64, img.height as f64));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let version = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let wolf = arms("azure", "gold", "wolf");
    let owl = Arms {
        division: Some("quarterly".into()),
        field2: Some("argent".into()),
        charge: Some("sable".into()),
        ..arms("crimson", "gold", "owl")
    };
    let eagle =
        Arms { division: Some("chevron".into()), field2: Some("sable".into()), ..arms("vert", "argent", "eagle") };
    let tail = flag("swallowtail", "teal", Some("bend"), Some("gold"), "argent", "anchor", Some("sable"));
    let pennant = flag("pennant", "crimson", None, None, "gold", "tower", None);

    let mut sheet = canvas(W, H);
    sheet.rgba.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[0x20, 0x20, 0x20, 255]));
    draw_arms(&mut sheet, Some(&wolf), 20.0, 20.0, 100.0, None);
    draw_arms(&mut sheet, Some(&owl), 140.0, 20.0, 100.0, None);
    draw_arms(&mut sheet, Some(&eagle), 20.0, 380.0, 200.0, None);
    put(&mut sheet, banner_image(Some(&wolf), 60), 320, 20);
    put(&mut sheet, banner_image(None, 60), 400, 20);
    put(&mut sheet, flag_image(&tail, 150), 480, 20);
    put(&mut sheet, flag_image(&pennant, 150), 650, 20);
    put(&mut sheet, flag_image(&tail, 300), 240, 380);
    put(&mut sheet, Some(paint_crest(Some(&wolf), None)), 20, 220);
    put(&mut sheet, Some(paint_crest(None, None)), 160, 220);
    put(&mut sheet, heraldry_swatch(&wolf, 14).and_then(|s| s.image), 260, 20);
    put(&mut sheet, heraldry_swatch(&owl, 14).and_then(|s| s.image), 280, 20);
    for (i, k) in WARE_KEYS.iter().enumerate() {
        let x = 300 + i as u32 * 64;
        put(&mut sheet, guild_ware_image(k, Some(&owl), 56), x, 220);
        put(&mut sheet, guild_ware_image(k, None, 56), x, 300);
    }

    let tex = shots.upload(&sheet);
    let out = vec![Quad { tex: Some(tex), x: 0.0, y: 0.0, w: W as f64, h: H as f64, uv: FULL_UV, color: WHITE }];
    shots.save(&format!("uia-rs-cards-heraldry-{version}"), &out)
}
