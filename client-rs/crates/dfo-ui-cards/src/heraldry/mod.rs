//! A guild's heraldry, drawn (src/ui/heraldryArt.js): the forty devices, the divided fields, the banner (the cloth one
//! wide and three tall, its foot a swallowtail) and the shield (the small faces' swatch). Each picture is built as the
//! very SVG text the JS builds, then painted with dfo-ui-systems' SVG painter, so the tab, the swatch and the street
//! show one drawing.
//!
//! The devices' path parts are `devices.json`, written from the JS's DEVICE_ART by
//! `node -e "import('./src/ui/heraldryArt.js').then(...)"` (see the crate's report for the line); the heraldry's door
//! (heraldryOf, heraldryInk) is dfo-scene's `naval::flag`.

pub mod crest;
pub mod flag;
pub mod svgtext;
pub mod swatch;
pub mod ware;

use std::sync::OnceLock;

use dfo_scene::naval::flag::{heraldry_ink, heraldry_of, Arms, HERALDRY_COLOURS, HERALDRY_DEVICES};
use dfo_ui::image::UiImage;
use serde_json::Value;

/// heraldryLaw.js HERALDRY_COLOURS' names and hexes, in [`HERALDRY_COLOURS`]' order.
const COLOUR_ROWS: [(&str, &str); 16] = [
    ("Azure", "#3b6fd8"),
    ("Crimson", "#b3262e"),
    ("Gold", "#d4a017"),
    ("Argent", "#e6e6e6"),
    ("Sable", "#1d1d1d"),
    ("Vert", "#2f8f4e"),
    ("Purpure", "#7a3fa0"),
    ("Tenné", "#c46a1b"),
    ("Sanguine", "#7d1f1f"),
    ("Celeste", "#7fb3e6"),
    ("Murrey", "#8c2f5a"),
    ("Ochre", "#b88a2e"),
    ("Teal", "#1f7f7f"),
    ("Rose", "#d98aa0"),
    ("Ash", "#8a8a8a"),
    ("Umber", "#5a3e22"),
];

/// heraldryColourOf: a colour's name and hex by its key.
pub fn colour_of(key: &str) -> Option<(&'static str, &'static str)> {
    HERALDRY_COLOURS.iter().position(|k| *k == key).map(|i| COLOUR_ROWS[i])
}

/// A colour's hex, or None.
pub fn hex_of(key: &str) -> Option<&'static str> {
    colour_of(key).map(|c| c.1)
}

/// heraldryDeviceName: "Wolf", "Pair of Swords"; '' for no device.
pub fn device_name(device: &str) -> String {
    if !HERALDRY_DEVICES.contains(&device) {
        return String::new();
    }
    match device {
        "swords" => "Pair of Swords".into(),
        "scales" => "Pair of Scales".into(),
        d => d[..1].to_uppercase() + &d[1..],
    }
}

/// HERALDRY_DIVISION_NAMES.
pub fn division_name(division: &str) -> &'static str {
    match division {
        "pale" => "Per pale",
        "fess" => "Per fess",
        "bend" => "Per bend",
        "bend-sinister" => "Per bend sinister",
        "quarterly" => "Quarterly",
        "chevron" => "Per chevron",
        "saltire" => "Per saltire",
        _ => "Plain",
    }
}

/// heraldryText: "Azure bordered Gold, a Wolf", or '' for none.
pub fn heraldry_text(raw: &Arms) -> String {
    let Some(h) = heraldry_of(raw) else { return String::new() };
    let device = device_name(&h.device);
    let name = |k: &str| colour_of(k).map_or("", |c| c.0);
    let an = if device.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
    let charge = h.charge.as_deref().map(|c| format!(" {}", name(c))).unwrap_or_default();
    let charged = format!("{an} {device}{charge}");
    match (&h.division, &h.field2) {
        (Some(d), Some(f2)) => {
            format!("{} {} and {}, bordered {}, {charged}", division_name(d), name(&h.field), name(f2), name(&h.border))
        }
        _ => format!("{} bordered {}, {charged}", name(&h.field), name(&h.border)),
    }
}

/// heraldryKey: `field|border|device`, the division, second colour and charge after where there are any.
pub fn heraldry_key(raw: &Arms) -> String {
    let Some(h) = heraldry_of(raw) else { return String::new() };
    let base = format!("{}|{}|{}", h.field, h.border, h.device);
    if h.division.is_some() || h.charge.is_some() {
        format!(
            "{base}|{}|{}|{}",
            h.division.as_deref().unwrap_or("plain"),
            h.field2.as_deref().unwrap_or(""),
            h.charge.as_deref().unwrap_or("")
        )
    } else {
        base
    }
}

/// One part of a device: its path in the 100 box, a hole (`bg`, the field's colour) or a stroke `w` wide.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub d: String,
    pub bg: bool,
    pub w: Option<f64>,
}

/// DEVICE_ART: each device's parts.
pub fn device_art(device: &str) -> &'static [Part] {
    static ART: OnceLock<Vec<(String, Vec<Part>)>> = OnceLock::new();
    let art = ART.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("devices.json")).expect("devices.json parses");
        v.as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, parts)| {
                        let parts = parts.as_array().map(Vec::as_slice).unwrap_or_default();
                        let parts = parts
                            .iter()
                            .map(|p| Part {
                                d: p["d"].as_str().unwrap_or("").into(),
                                bg: p["bg"].as_bool().unwrap_or(false),
                                w: p["w"].as_f64(),
                            })
                            .collect();
                        (k.clone(), parts)
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    art.iter().find(|(k, _)| k == device).map_or(&[], |(_, p)| p.as_slice())
}

/// divisionPath: a divided field's second part over a `w` by `h` box; '' for plain.
pub fn division_path(division: &str, w: f64, h: f64) -> String {
    let (m, c) = (w / 2.0, h / 2.0);
    match division {
        "pale" => format!("M{m} 0 H{w} V{h} H{m} Z"),
        "fess" => format!("M0 {c} H{w} V{h} H0 Z"),
        "bend" => format!("M0 0 L{w} {h} L0 {h} Z"),
        "bend-sinister" => format!("M{w} 0 L{w} {h} L0 {h} Z"),
        "quarterly" => format!("M{m} 0 H{w} V{c} H{m} Z M0 {c} H{m} V{h} H0 Z"),
        "chevron" => format!("M0 {h} L{m} {:.1} L{w} {h} Z", h * 0.38),
        "saltire" => format!("M0 0 L{m} {c} L0 {h} Z M{w} 0 L{m} {c} L{w} {h} Z"),
        _ => String::new(),
    }
}

/// divisionComplement: the first colour's part, as even-odd path text.
pub fn division_complement(div_d: &str, w: f64, h: f64) -> String {
    if div_d.is_empty() {
        String::new()
    } else {
        format!("M0 0 H{w} V{h} H0 Z {div_d}")
    }
}

/// partClips: a divided field's two clip paths, `{clip}d` the division's part and `{clip}c` the rest.
pub fn part_clips(clip: &str, div_d: &str, w: f64, h: f64) -> String {
    format!(
        "<clipPath id=\"{clip}d\"><path d=\"{div_d}\"/></clipPath><clipPath id=\"{clip}c\"><path d=\"{}\" clip-rule=\"evenodd\"/></clipPath>",
        division_complement(div_d, w, h)
    )
}

fn part_svg(p: &Part, hex: &str) -> String {
    match p.w {
        Some(w) => format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{hex}\" stroke-width=\"{w}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            p.d
        ),
        None => format!("<path d=\"{}\" fill=\"{hex}\"/>", p.d),
    }
}

/// A divided field's hole clip ids and second colour.
pub struct Div<'a> {
    pub id: String,
    pub comp: String,
    pub hex: &'a str,
}

/// deviceLayers: the device at `transform`, its holes the field beneath (in each part of a divided field).
pub fn device_layers(device: &str, ink: &str, field: &str, transform: &str, div: Option<&Div>) -> String {
    let parts = device_art(device);
    let Some(div) = div else {
        let body: String = parts.iter().map(|p| part_svg(p, if p.bg { field } else { ink })).collect();
        return format!("<g transform=\"{transform}\">{body}</g>");
    };
    let in_part = |id: &str, p: &Part, hex: &str| {
        format!("<g clip-path=\"url(#{id})\"><g transform=\"{transform}\">{}</g></g>", part_svg(p, hex))
    };
    parts
        .iter()
        .map(|p| {
            if p.bg {
                format!("{}{}", in_part(&div.comp, p, field), in_part(&div.id, p, div.hex))
            } else {
                format!("<g transform=\"{transform}\">{}</g>", part_svg(p, ink))
            }
        })
        .collect()
}

/// BANNER_CLOTH, BANNER_BORDER_W, BANNER_DEVICE.
pub const BANNER_CLOTH: &str = "M0 0 H100 V300 L50 262 L0 300 Z";
pub const BANNER_BORDER_W: f64 = 16.0;
pub const BANNER_DEVICE: (f64, f64, f64) = (14.0, 84.0, 0.72);
/// SHIELD_CLOTH, SHIELD_BORDER_W, SHIELD_DEVICE.
pub const SHIELD_CLOTH: &str = "M8 4 H92 V46 C92 74 74 92 50 102 C26 92 8 74 8 46 Z";
pub const SHIELD_BORDER_W: f64 = 10.0;
pub const SHIELD_DEVICE: (f64, f64, f64) = (22.0, 16.0, 0.56);

pub(crate) fn clip_id(prefix: &str, key: &str) -> String {
    let k: String = key.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    format!("{prefix}{k}")
}

/// What a banner draws: a guild's arms, or a seat's plain cloth (two colours, `device` empty), or None (Ash).
fn drawn_of(raw: &Arms) -> Option<Arms> {
    heraldry_of(raw).or_else(|| {
        (raw.device.is_empty() && colour_of(&raw.field).is_some() && colour_of(&raw.border).is_some()).then(|| Arms {
            field: raw.field.clone(),
            border: raw.border.clone(),
            ..Arms::default()
        })
    })
}

fn divided(h: &Arms, w: f64, hh: f64) -> String {
    h.division.as_deref().map_or(String::new(), |d| division_path(d, w, hh))
}

/// bannerSvg: the banner `width` pixels wide and three times as tall; `None` draws the unheld's plain Ash cloth.
pub fn banner_svg(heraldry: Option<&Arms>, width: f64) -> String {
    let h = heraldry.and_then(drawn_of);
    let field = hex_of(h.as_ref().map_or("ash", |h| &h.field)).unwrap_or("#8a8a8a");
    let border = hex_of(h.as_ref().map_or("ash", |h| &h.border)).unwrap_or("#8a8a8a");
    let ink = h
        .as_ref()
        .and_then(|h| (!h.device.is_empty()).then(|| heraldry_ink(h)))
        .and_then(|k| hex_of(&k))
        .unwrap_or(border);
    let clip = match &h {
        Some(h) => {
            let key = heraldry_key(h);
            let key = if key.is_empty() { format!("{}{}{}", h.field, h.border, h.device) } else { key };
            clip_id("hb", &key)
        }
        None => "hbnone".into(),
    };
    let div_d = h.as_ref().map_or(String::new(), |h| divided(h, 100.0, 300.0));
    let f2 = h.as_ref().and_then(|h| h.field2.as_deref()).and_then(hex_of).unwrap_or("undefined");
    let parted = if div_d.is_empty() {
        String::new()
    } else {
        format!("<path d=\"{div_d}\" fill=\"{f2}\" clip-path=\"url(#{clip})\"/>")
    };
    let defs_more = if div_d.is_empty() { String::new() } else { part_clips(&clip, &div_d, 100.0, 300.0) };
    let (dx, dy, ds) = BANNER_DEVICE;
    let body = match &h {
        Some(h) => {
            let div = (!div_d.is_empty()).then(|| Div { id: format!("{clip}d"), comp: format!("{clip}c"), hex: f2 });
            format!(
                "<path d=\"{BANNER_CLOTH}\" fill=\"none\" stroke=\"{border}\" stroke-width=\"{}\" clip-path=\"url(#{clip})\"/>{}",
                BANNER_BORDER_W * 2.0,
                device_layers(&h.device, ink, field, &format!("translate({dx} {dy}) scale({ds})"), div.as_ref())
            )
        }
        None => String::new(),
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 300\" width=\"{width}\" height=\"{}\" role=\"img\" aria-label=\"banner\"><defs><clipPath id=\"{clip}\"><path d=\"{BANNER_CLOTH}\"/></clipPath>{defs_more}</defs><path d=\"{BANNER_CLOTH}\" fill=\"{field}\"/>{parted}{body}</svg>",
        width * 3.0
    )
}

/// shieldSvg: a guild's arms as a shield `size` pixels wide, or '' for none.
pub fn shield_svg(heraldry: &Arms, size: f64) -> String {
    let Some(h) = heraldry_of(heraldry) else { return String::new() };
    let field = hex_of(&h.field).unwrap_or("");
    let border = hex_of(&h.border).unwrap_or("");
    let ink = hex_of(&heraldry_ink(&h)).unwrap_or(border);
    let clip = clip_id("hs", &heraldry_key(&h));
    let div_d = divided(&h, 100.0, 104.0);
    let f2 = h.field2.as_deref().and_then(hex_of).unwrap_or("undefined");
    let parted = if div_d.is_empty() {
        String::new()
    } else {
        format!("<path d=\"{div_d}\" fill=\"{f2}\" clip-path=\"url(#{clip})\"/>")
    };
    let defs_more = if div_d.is_empty() { String::new() } else { part_clips(&clip, &div_d, 100.0, 104.0) };
    let div = (!div_d.is_empty()).then(|| Div { id: format!("{clip}d"), comp: format!("{clip}c"), hex: f2 });
    let (dx, dy, ds) = SHIELD_DEVICE;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 104\" width=\"{size}\" height=\"{}\" role=\"img\" aria-label=\"heraldry\"><defs><clipPath id=\"{clip}\"><path d=\"{SHIELD_CLOTH}\"/></clipPath>{defs_more}</defs><path d=\"{SHIELD_CLOTH}\" fill=\"{field}\"/>{parted}<path d=\"{SHIELD_CLOTH}\" fill=\"none\" stroke=\"{border}\" stroke-width=\"{}\" clip-path=\"url(#{clip})\"/>{}<path d=\"{SHIELD_CLOTH}\" fill=\"none\" stroke=\"#000\" stroke-opacity=\"0.6\" stroke-width=\"3\"/></svg>",
        js_round(size * 1.04),
        SHIELD_BORDER_W * 2.0,
        device_layers(&h.device, ink, field, &format!("translate({dx} {dy}) scale({ds})"), div.as_ref())
    )
}

/// Math.round.
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The banner as RGBA, `width` wide and three tall (drawBanner's picture: the swallowtail's cut clear).
pub fn banner_image(heraldry: Option<&Arms>, width: u32) -> Option<UiImage> {
    svgtext::paint(&banner_svg(heraldry, width as f64))
}

/// The shield as RGBA, `size` wide (drawShield's picture), or None for no arms.
pub fn shield_image(heraldry: &Arms, size: u32) -> Option<UiImage> {
    let s = shield_svg(heraldry, size as f64);
    if s.is_empty() {
        None
    } else {
        svgtext::paint(&s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arms(field: &str, border: &str, device: &str) -> Arms {
        Arms { field: field.into(), border: border.into(), device: device.into(), ..Arms::default() }
    }

    fn expected() -> Value {
        serde_json::from_str(include_str!("expected.json")).unwrap()
    }

    fn parted() -> Arms {
        Arms {
            division: Some("quarterly".into()),
            field2: Some("argent".into()),
            charge: Some("sable".into()),
            ..arms("crimson", "gold", "owl")
        }
    }

    #[test]
    fn every_device_has_art() {
        assert!(HERALDRY_DEVICES.iter().all(|d| !device_art(d).is_empty()));
    }

    #[test]
    fn the_svg_text_is_the_js_text() {
        let e = expected();
        assert_eq!(shield_svg(&arms("azure", "gold", "wolf"), 16.0), e["shieldPlain"].as_str().unwrap());
        assert_eq!(shield_svg(&parted(), 14.0), e["shieldParted"].as_str().unwrap());
        assert_eq!(banner_svg(Some(&arms("azure", "gold", "wolf")), 60.0), e["bannerPlain"].as_str().unwrap());
        assert_eq!(banner_svg(None, 60.0), e["bannerAsh"].as_str().unwrap());
        assert_eq!(shield_svg(&arms("ash", "gold", "wolf"), 16.0), "");
    }

    #[test]
    fn words_and_keys() {
        let e = expected();
        let t = [
            heraldry_text(&arms("azure", "gold", "wolf")),
            heraldry_text(&parted()),
            heraldry_text(&arms("vert", "gold", "eagle")),
        ];
        assert_eq!(serde_json::to_value(t).unwrap(), e["text"]);
        assert_eq!(heraldry_key(&parted()), e["key"][1].as_str().unwrap());
    }

    #[test]
    fn a_shield_paints_its_field_border_and_device() {
        let img = shield_image(&arms("azure", "gold", "wolf"), 100).unwrap();
        assert_eq!((img.width, img.height), (100, 104));
        let px = |x: u32, y: u32| &img.rgba[((y * img.width + x) * 4) as usize..][..4];
        assert_eq!(px(0, 0)[3], 0, "outside the shield is clear");
        assert_eq!(&px(10, 30)[..3], &[0xd4, 0xa0, 0x17], "the border is gold");
        assert_eq!(&px(30, 30)[..3], &[0x3b, 0x6f, 0xd8], "the field is azure");
    }
}
