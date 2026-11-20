//! A ship's flag, drawn (src/ui/flagArt.js): a 150 by 100 box, its hoist at the left, in the heraldry's own hand. One
//! drawing, two faces: the designer's SVG text ([`flag_svg`]) and the masthead cloth's RGBA ([`flag_image`], drawFlag:
//! no outline, the cut clear). The flag's door and key are dfo-scene's `naval::flag`.

use dfo_scene::naval::flag::{flag_key, ship_flag_of, RawFlag};
use dfo_ui::image::UiImage;

use super::{clip_id, device_layers, division_path, hex_of, part_clips, svgtext, Div};

/// FLAG_BOX: the fly and the hoist.
pub const FLAG_BOX: (f64, f64) = (150.0, 100.0);
/// The border, stroked this wide inside the cloth's edge.
pub const FLAG_BORDER_W: f64 = 9.0;

/// FLAG_CLOTH: each shape's cloth in the box.
pub fn flag_cloth(shape: &str) -> &'static str {
    match shape {
        "swallowtail" => "M0 0 H150 L112 50 L150 100 H0 Z",
        "pennant" => "M0 0 L150 40 V60 L0 100 Z",
        "burgee" => "M0 0 L150 50 L0 100 Z",
        _ => "M0 0 H150 V100 H0 Z",
    }
}

/// FLAG_DEVICE: where the device stands, by shape (x, y, scale).
pub fn flag_device(shape: &str) -> (f64, f64, f64) {
    match shape {
        "swallowtail" => (34.0, 19.0, 0.62),
        "pennant" | "burgee" => (10.0, 27.0, 0.46),
        _ => (44.0, 19.0, 0.62),
    }
}

/// The drawing; `canvas` is drawFlag's (its fallbacks, no outline).
fn flag_text(raw: &RawFlag, width: f64, canvas: bool) -> String {
    let Some(f) = ship_flag_of(raw) else { return String::new() };
    let cloth = flag_cloth(&f.shape);
    let clip = clip_id("sf", &flag_key(raw));
    let div_d = if f.division != "plain" { division_path(&f.division, FLAG_BOX.0, FLAG_BOX.1) } else { String::new() };
    let hex = |k: &Option<String>| k.as_deref().and_then(hex_of);
    let field = hex_of(&f.field).unwrap_or(if canvas { "#8a8a8a" } else { "null" });
    let f2 = hex(&f.field2).unwrap_or(if canvas { field } else { "null" });
    let (dx, dy, ds) = flag_device(&f.shape);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 150 100\" width=\"{width}\" height=\"{}\" role=\"img\" aria-label=\"flag\"><defs><clipPath id=\"{clip}\"><path d=\"{cloth}\"/></clipPath>{}</defs><path d=\"{cloth}\" fill=\"{field}\"/>",
        super::js_round(width * 2.0 / 3.0),
        if div_d.is_empty() { String::new() } else { part_clips(&clip, &div_d, FLAG_BOX.0, FLAG_BOX.1) }
    );
    if !div_d.is_empty() {
        s += &format!("<path d=\"{div_d}\" fill=\"{f2}\" clip-path=\"url(#{clip})\"/>");
    }
    if f.border.is_some() {
        let b = hex(&f.border).unwrap_or(if canvas { field } else { "null" });
        s += &format!(
            "<path d=\"{cloth}\" fill=\"none\" stroke=\"{b}\" stroke-width=\"{}\" clip-path=\"url(#{clip})\"/>",
            FLAG_BORDER_W * 2.0
        );
    }
    if let Some(device) = &f.device {
        let ink = hex(&f.charge).unwrap_or(if canvas { "#e6e6e6" } else { "null" });
        let div = (!div_d.is_empty()).then(|| Div { id: format!("{clip}d"), comp: format!("{clip}c"), hex: f2 });
        s += &format!(
            "<g clip-path=\"url(#{clip})\">{}</g>",
            device_layers(device, ink, field, &format!("translate({dx} {dy}) scale({ds})"), div.as_ref())
        );
    }
    if !canvas {
        s += &format!("<path d=\"{cloth}\" fill=\"none\" stroke=\"#000\" stroke-opacity=\"0.5\" stroke-width=\"2\"/>");
    }
    s + "</svg>"
}

/// flagSvg: the flag `width` pixels wide and two thirds as tall; '' for none.
pub fn flag_svg(raw: &RawFlag, width: f64) -> String {
    flag_text(raw, width, false)
}

/// drawFlag's cloth: `w` by two thirds of `w` (rounded), outside the shape clear; None for no flag.
pub fn flag_image(raw: &RawFlag, w: u32) -> Option<UiImage> {
    let s = flag_text(raw, w as f64, true);
    if s.is_empty() {
        return None;
    }
    svgtext::paint(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tail() -> RawFlag {
        let s = |v: &str| Some(v.to_string());
        RawFlag {
            shape: s("swallowtail"),
            field: s("teal"),
            division: s("bend"),
            field2: s("gold"),
            border: s("argent"),
            device: s("anchor"),
            charge: s("sable"),
            guild: None,
        }
    }

    #[test]
    fn the_flag_text_is_the_js_text() {
        let e: serde_json::Value = serde_json::from_str(include_str!("expected.json")).unwrap();
        assert_eq!(flag_svg(&tail(), 150.0), e["flag"].as_str().unwrap());
        assert_eq!(flag_svg(&RawFlag::default(), 150.0), "");
    }

    #[test]
    fn the_cloth_is_cut_and_bordered() {
        let img = flag_image(&tail(), 150).unwrap();
        assert_eq!((img.width, img.height), (150, 100));
        let px = |x: u32, y: u32| img.rgba[((y * 150 + x) * 4) as usize..][..4].to_vec();
        assert_eq!(px(148, 50)[3], 0, "the swallowtail's cut is clear");
        assert_eq!(px(3, 50), vec![0xe6, 0xe6, 0xe6, 255], "the border is argent");
        assert_eq!(px(20, 70), vec![0xd4, 0xa0, 0x17, 255], "the bend's lower part is gold");
        assert_eq!(px(60, 12), vec![0x1f, 0x7f, 0x7f, 255], "the field is teal");
    }
}
