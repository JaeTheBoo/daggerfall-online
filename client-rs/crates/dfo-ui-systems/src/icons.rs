//! The drawn icons: the profile icons (the festival's, Season One's and the daily wares', `src/ui/profileIcons.js` with
//! `src/ui/icons/seasonIconArt.js` and `src/ui/icons/dailyIconArt.js`) and the effects' emblems (`src/ui/icons/effectEmblemArt.js`),
//! each a round field in a bezel drawn in code. `src/ui/icons/iconKit.js`'s path helpers are ported as
//! [`gear_path`], [`star_path`] and [`glint_path`].
//!
//! The JS builds an SVG for the DOM. Here the still drawing of each icon (every animation left out, as the JS draws
//! one under reduced motion) is the JSON `art.json`, written from the JS by `conformance/assets/sysui_rest.mjs`
//! (`SYSUI_WRITE_ICONS=1`), and [`svg::render`] draws it. The motions are not drawn: an icon here is its still frame.

pub mod svg;

use std::sync::OnceLock;

use dfo_ui::image::UiImage;
use serde_json::Value;

/// The still drawings, keyed `icon:<key>` and `emblem:<slot>:<key>`.
pub const ART_JSON: &str = include_str!("icons/art.json");

fn art() -> &'static serde_json::Map<String, Value> {
    static ART: OnceLock<serde_json::Map<String, Value>> = OnceLock::new();
    ART.get_or_init(|| match serde_json::from_str(ART_JSON) {
        Ok(Value::Object(m)) => m,
        _ => serde_json::Map::new(),
    })
}

/// Every drawn key, sorted.
pub fn icon_keys() -> Vec<&'static str> {
    // serde_json's map keeps insertion order when another crate turns on `preserve_order`
    let mut keys: Vec<&'static str> = art().keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// A profile icon (`profileIconNode(doc, key, ..., { still: true })`) `size` pixels square.
pub fn profile_icon(key: &str, size: u32) -> Option<UiImage> {
    draw(&format!("icon:{key}"), size)
}

/// An effect's emblem (`effectEmblemNode(doc, slot, key, ..., { still: true })`) `size` pixels square.
pub fn effect_emblem(slot: &str, key: &str, size: u32) -> Option<UiImage> {
    draw(&format!("emblem:{slot}:{key}"), size)
}

/// Any drawn key from [`icon_keys`].
pub fn draw(key: &str, size: u32) -> Option<UiImage> {
    svg::render(&svg::Node::from_json(art().get(key)?)?, size)
}

/// JS `Math.round(n * 100) / 100` printed as JS prints a number.
fn f(n: f64) -> String {
    let v = (n * 100.0 + 0.5).floor() / 100.0;
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v}")
}

/// `gearPath`: a gear's outline about `(cx, cy)`, `teeth` square-shouldered teeth from `r_in` out to `r_out`.
pub fn gear_path(cx: f64, cy: f64, r_out: f64, r_in: f64, teeth: u32) -> String {
    let step = std::f64::consts::PI * 2.0 / teeth as f64;
    let mut pts = Vec::new();
    for i in 0..teeth {
        let a = i as f64 * step - std::f64::consts::FRAC_PI_2;
        for (da, r) in [(-0.3, r_in), (-0.2, r_out), (0.2, r_out), (0.3, r_in)] {
            pts.push(format!("{} {}", f(cx + (a + da * step).cos() * r), f(cy + (a + da * step).sin() * r)));
        }
    }
    format!("M{} Z", pts.join(" L"))
}

/// `starPath`: `n` points about `(cx, cy)` from `r1` at its points to `r2` between, turned by `rot`.
pub fn star_path(cx: f64, cy: f64, r1: f64, r2: f64, n: u32, rot: f64) -> String {
    let pts: Vec<String> = (0..n * 2)
        .map(|i| {
            let a = rot + i as f64 * std::f64::consts::PI / n as f64;
            let r = if i % 2 == 1 { r2 } else { r1 };
            format!("{} {}", f(cx + a.cos() * r), f(cy + a.sin() * r))
        })
        .collect();
    format!("M{} Z", pts.join(" L"))
}

/// `starPath`'s default turn: a point straight up.
pub const STAR_UP: f64 = -std::f64::consts::FRAC_PI_2;

/// `glintPath`: a four-pointed glint at `(x, y)` reaching `r`.
pub fn glint_path(x: f64, y: f64, r: f64) -> String {
    let (xs, ys) = (format!("{x}"), format!("{y}"));
    format!(
        "M{xs} {} L{} {} L{} {ys} L{} {} L{xs} {} L{} {} L{} {ys} L{} {} Z",
        f(y - r),
        f(x + r * 0.22),
        f(y - r * 0.22),
        f(x + r),
        f(x + r * 0.22),
        f(y + r * 0.22),
        f(y + r),
        f(x - r * 0.22),
        f(y + r * 0.22),
        f(x - r),
        f(x - r * 0.22),
        f(y - r * 0.22),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawing_renders() {
        let keys = icon_keys();
        assert_eq!(keys.len(), 27);
        for k in keys {
            let img = draw(k, 64).unwrap_or_else(|| panic!("{k} did not draw"));
            let opaque = img.rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
            // the round field covers about pi/4 of the square
            assert!(opaque > 64 * 64 / 2, "{k}: {opaque} opaque pixels");
            // the corners stay clear
            assert_eq!(img.rgba[3], 0, "{k}");
        }
    }

    #[test]
    fn kit_paths() {
        assert_eq!(
            glint_path(10.0, 5.0, 2.0),
            "M10 3 L10.44 4.56 L12 5 L10.44 5.44 L10 7 L9.56 5.44 L8 5 L9.56 4.56 Z"
        );
        assert!(star_path(32.0, 32.0, 10.0, 4.5, 5, STAR_UP).starts_with("M32 22 L"));
    }
}
