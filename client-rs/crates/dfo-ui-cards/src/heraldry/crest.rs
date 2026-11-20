//! A guild's arms as a picture, its logo where it has one (src/ui/guild/guildCrestArt.js): the shield the Insignia
//! Armlet wears, the Guild Crest portrait and the sail ([`draw_arms`]), the street banner with a logo
//! ([`draw_banner_arms`]) and the armlet's gilt crest ([`paint_crest`]). Arms without a logo are the heraldry's own
//! shield; a logo stands on the field in place of the device. Drawn onto an RGBA canvas, as the JS draws on a 2D one.

use dfo_scene::naval::flag::{heraldry_of, Arms};
use dfo_ui::image::UiImage;

use super::{banner_image, division_path, hex_of, shield_svg, svgtext, BANNER_DEVICE, SHIELD_BORDER_W, SHIELD_CLOTH};

/// The plain shield's field and border (Argent bordered Ash): a wearer in no guild, or one with no arms yet.
const PLAIN: (&str, &str) = ("#e6e6e6", "#8a8a8a");
/// Where a logo stands on the shield's 100 x 104 box (x, y, w, h).
const LOGO_BOX: (f64, f64, f64, f64) = (20.0, 14.0, 60.0, 60.0);
/// CREST_PX: the armlet's crest's side, pixels.
pub const CREST_PX: u32 = 128;

/// A blank canvas.
pub fn canvas(w: u32, h: u32) -> UiImage {
    UiImage { width: w, height: h, rgba: vec![0; (w * h * 4) as usize] }
}

/// Source-over of one straight-alpha pixel.
fn over_px(d: &mut [u8], s: [f64; 4]) {
    let sa = s[3] / 255.0;
    if sa <= 0.0 {
        return;
    }
    let da = d[3] as f64 / 255.0;
    let a = sa + da * (1.0 - sa);
    for c in 0..3 {
        d[c] = ((s[c] * sa + d[c] as f64 * da * (1.0 - sa)) / a).round() as u8;
    }
    d[3] = (a * 255.0).round() as u8;
}

/// SVG `body` (in canvas pixels) painted over `cv`.
fn paint_over(cv: &mut UiImage, body: &str) {
    let (w, h) = (cv.width, cv.height);
    let text = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">{body}</svg>");
    let Some(layer) = svgtext::paint(&text) else { return };
    for (d, s) in cv.rgba.chunks_exact_mut(4).zip(layer.rgba.chunks_exact(4)) {
        over_px(d, [s[0] as f64, s[1] as f64, s[2] as f64, s[3] as f64]);
    }
}

/// drawImage: `img` stretched over the rect (x, y, w, h) of `cv`, sampled bilinearly.
pub fn blit(cv: &mut UiImage, img: &UiImage, (x, y, w, h): (f64, f64, f64, f64)) {
    if img.width == 0 || img.height == 0 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let (iw, ih) = (img.width as f64, img.height as f64);
    let at = |px: i64, py: i64, c: usize| {
        let (px, py) = (px.clamp(0, img.width as i64 - 1), py.clamp(0, img.height as i64 - 1));
        img.rgba[((py * img.width as i64 + px) * 4) as usize + c] as f64
    };
    let (x0, y0) = (x.floor().max(0.0) as u32, y.floor().max(0.0) as u32);
    let (x1, y1) = (((x + w).ceil() as u32).min(cv.width), ((y + h).ceil() as u32).min(cv.height));
    for py in y0..y1 {
        for px in x0..x1 {
            let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
            if cx < x || cx >= x + w || cy < y || cy >= y + h {
                continue;
            }
            let (u, v) = ((cx - x) / w * iw - 0.5, (cy - y) / h * ih - 0.5);
            let (ux, vy) = (u.floor(), v.floor());
            let (fu, fv) = (u - ux, v - vy);
            let (ux, vy) = (ux as i64, vy as i64);
            let mut s = [0.0; 4];
            for (c, out) in s.iter_mut().enumerate() {
                let top = at(ux, vy, c) * (1.0 - fu) + at(ux + 1, vy, c) * fu;
                let bot = at(ux, vy + 1, c) * (1.0 - fu) + at(ux + 1, vy + 1, c) * fu;
                *out = top * (1.0 - fv) + bot * fv;
            }
            let i = ((py * cv.width + px) * 4) as usize;
            over_px(&mut cv.rgba[i..i + 4], s);
        }
    }
}

/// drawArms: the arms as a shield at (`x`, `y`), `size` wide, on `cv`: heraldryArt's shield where there is no logo,
/// else the field (its division), the logo in place of the device, the border; with no heraldry, the plain shield.
pub fn draw_arms(cv: &mut UiImage, heraldry: Option<&Arms>, x: f64, y: f64, size: f64, logo: Option<&UiImage>) -> bool {
    let h = heraldry.and_then(heraldry_of);
    let at = format!("translate({x} {y}) scale({})", size / 100.0);
    if let (Some(h), None) = (&h, logo) {
        let s = shield_svg(h, size);
        // the shield's drawing without its own <svg> box, set at (x, y) as drawShield sets it
        let inner = s.find('>').map_or("", |i| &s[i + 1..]).trim_end_matches("</svg>");
        paint_over(cv, &format!("<g transform=\"{at}\">{inner}</g>"));
        return true;
    }
    let field = h.as_ref().and_then(|h| hex_of(&h.field)).unwrap_or(PLAIN.0);
    let border = h.as_ref().and_then(|h| hex_of(&h.border)).unwrap_or(PLAIN.1);
    let division = h.as_ref().and_then(|h| {
        let d = division_path(h.division.as_deref()?, 100.0, 104.0);
        let f2 = h.field2.as_deref().and_then(hex_of).unwrap_or(field);
        Some(format!("<path d=\"{d}\" fill=\"{f2}\" clip-path=\"url(#armsclip)\"/>"))
    });
    let clip = format!("<defs><clipPath id=\"armsclip\"><path d=\"{SHIELD_CLOTH}\"/></clipPath></defs>");
    paint_over(
        cv,
        &format!(
            "<g transform=\"{at}\">{clip}<path d=\"{SHIELD_CLOTH}\" fill=\"{field}\"/>{}</g>",
            division.unwrap_or_default()
        ),
    );
    if let Some(logo) = logo {
        // shortcut: the logo is not clipped to the shield; the border drawn over it hides its corners
        let k = size / 100.0;
        let (lx, ly, lw, lh) = LOGO_BOX;
        blit(cv, logo, (x + lx * k, y + ly * k, lw * k, lh * k));
    }
    paint_over(
        cv,
        &format!(
            "<g transform=\"{at}\">{clip}<path d=\"{SHIELD_CLOTH}\" fill=\"none\" stroke=\"{border}\" stroke-width=\"{}\" clip-path=\"url(#armsclip)\"/><path d=\"{SHIELD_CLOTH}\" fill=\"none\" stroke=\"#000\" stroke-opacity=\"0.6\" stroke-width=\"3\"/></g>",
            SHIELD_BORDER_W * 2.0
        ),
    );
    true
}

/// drawBannerArms: the banner `w` wide and three tall, and an approved logo over its device on a square of its field.
pub fn draw_banner_arms(heraldry: Option<&Arms>, w: u32, logo: Option<&UiImage>) -> Option<UiImage> {
    let mut cv = banner_image(heraldry, w)?;
    let Some(logo) = logo else { return Some(cv) };
    let k = w as f64 / 100.0;
    let (bx, by, bs) = BANNER_DEVICE;
    let (side, x, y) = (100.0 * bs * k, bx * k, by * k);
    let field = heraldry.and_then(heraldry_of).and_then(|h| hex_of(&h.field)).unwrap_or(PLAIN.0);
    paint_over(&mut cv, &format!("<rect x=\"{x}\" y=\"{y}\" width=\"{side}\" height=\"{side}\" fill=\"{field}\"/>"));
    blit(&mut cv, logo, (x, y, side, side));
    Some(cv)
}

/// The rivets round the crest's rim, where a smith would strike them.
const RIVETS: [(f64, f64); 7] =
    [(14.0, 10.0), (86.0, 10.0), (10.0, 44.0), (90.0, 44.0), (26.0, 80.0), (74.0, 80.0), (50.0, 96.0)];

/// paintCrest: the Insignia Armlet's crest on a [`CREST_PX`] square: a gilt frame (a shield of beaten gold, its rim lit,
/// its rivets struck) and the arms inset on it, clear round it.
pub fn paint_crest(heraldry: Option<&Arms>, logo: Option<&UiImage>) -> UiImage {
    let s = CREST_PX as f64;
    let (frame, fy) = (s * 0.92, s * 0.02);
    let fx = (s - frame) / 2.0;
    let rivets: String =
        RIVETS.iter().map(|(x, y)| format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"2.2\" fill=\"#fff6cc\"/>")).collect();
    let mut cv = canvas(CREST_PX, CREST_PX);
    paint_over(
        &mut cv,
        &format!(
            "<defs><linearGradient id=\"gilt\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"0\" x2=\"100\" y2=\"104\"><stop offset=\"0\" stop-color=\"#fff0b0\"/><stop offset=\"0.35\" stop-color=\"#d9a632\"/><stop offset=\"0.7\" stop-color=\"#8a5a12\"/><stop offset=\"1\" stop-color=\"#e8bd55\"/></linearGradient></defs><g transform=\"translate({fx} {fy}) scale({})\"><path d=\"{SHIELD_CLOTH}\" fill=\"url(#gilt)\" stroke=\"#4a2e06\" stroke-width=\"2.5\"/>{rivets}</g>",
            frame / 100.0
        ),
    );
    let inset = frame * 0.8;
    draw_arms(&mut cv, heraldry, (s - inset) / 2.0, fy + frame * 0.09, inset, logo);
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wolf() -> Arms {
        Arms { field: "azure".into(), border: "gold".into(), device: "wolf".into(), ..Arms::default() }
    }

    fn px(img: &UiImage, x: u32, y: u32) -> Vec<u8> {
        img.rgba[((y * img.width + x) * 4) as usize..][..4].to_vec()
    }

    #[test]
    fn arms_without_a_logo_are_the_heraldry_shield() {
        let mut a = canvas(100, 104);
        assert!(draw_arms(&mut a, Some(&wolf()), 0.0, 0.0, 100.0, None));
        assert_eq!(a.rgba, super::super::shield_image(&wolf(), 100).unwrap().rgba);
    }

    #[test]
    fn the_plain_shield_and_a_logo() {
        let mut a = canvas(100, 104);
        draw_arms(&mut a, None, 0.0, 0.0, 100.0, None);
        assert_eq!(px(&a, 30, 30), vec![0xe6, 0xe6, 0xe6, 255], "plain field is argent");
        assert_eq!(px(&a, 10, 30)[..3], [0x8a, 0x8a, 0x8a], "plain border is ash");
        let red = UiImage { width: 2, height: 2, rgba: [255, 0, 0, 255].repeat(4) };
        let mut b = canvas(100, 104);
        draw_arms(&mut b, Some(&wolf()), 0.0, 0.0, 100.0, Some(&red));
        assert_eq!(px(&b, 50, 44), vec![255, 0, 0, 255], "the logo stands in the device's place");
        assert_eq!(px(&b, 50, 85)[..3], [0x3b, 0x6f, 0xd8], "the field round it");
    }

    #[test]
    fn the_crest_is_gilt_round_the_arms() {
        let c = paint_crest(Some(&wolf()), None);
        assert_eq!((c.width, c.height), (128, 128));
        assert_eq!(px(&c, 0, 127)[3], 0, "clear round it");
        let rim = px(&c, 64, 11);
        assert!(rim[3] == 255 && rim[0] > 200 && rim[2] < 200, "the frame's top is gold: {rim:?}");
        assert_eq!(px(&c, 40, 40)[..3], [0x3b, 0x6f, 0xd8], "the arms inset");
    }

    #[test]
    fn a_banner_logo_stands_on_its_field() {
        let red = UiImage { width: 1, height: 1, rgba: vec![255, 0, 0, 255] };
        let b = draw_banner_arms(Some(&wolf()), 100, Some(&red)).unwrap();
        assert_eq!((b.width, b.height), (100, 300));
        assert_eq!(px(&b, 50, 120), vec![255, 0, 0, 255]);
    }
}
