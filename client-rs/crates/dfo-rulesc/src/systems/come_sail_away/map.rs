//! `src/systems/comeSailAway/comeSailAwayMap.js`: the boat's sea chart. Which sheet a pixel's chart is (the Bay's map, or
//! the Tamriel sheet past it), the chart's rectangle on the screen, the pixel under the mouse, the markers the
//! player sets (placed, matched, measured, saved, labelled), and C#'s float-to-string the chart's text uses.
//!
//! The pictures the chart is drawn on (`travelMapPicture`, `tamrielMapPicture`) and the overlay's draw list
//! (`mapOverlayDraws`) are here too. The Tamriel frame's fit is src/world/tamriel/tamrielFrame.js's module state; here
//! it is [`Fit`], the host's.

use crate::js::jsmath::{self, fround as f};
use dfo_worldrules::fish::round_to_int;

/// The travel map's file and its interior.
pub const TRAVEL_MAP_IMG: &str = "TRAV0I00.IMG";
pub const TRAVEL_MAP_INTERIOR: [f64; 2] = [320.0, 160.0];
/// The Tamriel map's file, sheet name and scale.
pub const TAMRIEL_MAP_IMG: &str = "TMAP00I0.IMG";
pub const MAP_SHEET_TAMRIEL: &str = "tamriel";
pub const TAMRIEL_SHEET_PX: f64 = 2.5;
/// The picture's size (src/world/tamriel/tamrielFrame.js).
pub const PICTURE_W: f64 = 320.0;
pub const PICTURE_H: f64 = 200.0;
/// The Bay's grid (BAY-OWN: the Bay's own map, 1000 by 500).
pub const BAY_W: f64 = 1000.0;
pub const BAY_H: f64 = 500.0;

/// The markers' colour names, by mode (`MAP_MARKER_MODE_LABELS`).
pub const MAP_MARKER_MODE_LABELS: [&str; 8] = ["Yellow", "Green", "Cyan", "Blue", "Magenta", "Red", "White", "Gray"];
/// The help lines.
pub const MAP_HELP_LINES: [&str; 5] = [
    "Left-click to place a marker",
    "Right-click to remove a marker",
    "Press 1-8 to change the marker color",
    "Hold Left Shift for finer placement",
    "Press Esc to exit",
];

/// The Tamriel frame's fit: the Bay's origin on the continent's grid and the Bay pixels a picture unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub ox: f64,
    pub oy: f64,
    pub ppu: f64,
}

impl Default for Fit {
    fn default() -> Self {
        Fit { ox: 862.0, oy: 975.0, ppu: 18.75 }
    }
}

impl Fit {
    /// A Bay pixel on the picture (`bayToPicture`).
    pub fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64) {
        ((x + self.ox) / self.ppu, (y + self.oy) / self.ppu)
    }
}

/// Whether a pixel is the Bay's (`inBay`).
pub fn in_bay(x: f64, y: f64) -> bool {
    x >= 0.0 && y >= 0.0 && x < BAY_W && y < BAY_H
}

/// The chart sheet a pixel's chart is drawn on (`mapSheetAt`): None for the Bay's map (or no pixel), the Tamriel
/// sheet for a pixel past the Bay within the continent.
pub fn map_sheet_at(pixel: Option<(f64, f64)>, fit: &Fit) -> Option<&'static str> {
    let (x, y) = pixel?;
    if !x.is_finite() || !y.is_finite() || in_bay(x, y) {
        return None;
    }
    let (x0, y0, w, h) = (-fit.ox, -fit.oy, PICTURE_W * fit.ppu, PICTURE_H * fit.ppu);
    (x >= x0 && y >= y0 && x < x0 + w && y < y0 + h).then_some(MAP_SHEET_TAMRIEL)
}

/// A screen rectangle, as Unity's GUI has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The Bay map's rectangle, centred on the screen rect at `scale` (`mapRect`), in float32.
pub fn map_rect(screen: Rect, scale: [f64; 2]) -> Rect {
    let num2 = f(1e3 * scale[0]);
    let num3 = f(500.0 * scale[1]);
    Rect {
        x: f(f(f(screen.x) + f(f(f(screen.w) * scale[0]) / 2.0)) - f(num2 / 2.0)),
        y: f(f(f(screen.y) + f(f(f(screen.h) * scale[1]) / 2.0)) - f(num3 / 2.0)),
        w: num2,
        h: num3,
    }
}

/// The sheet's rectangle (`sheetRect`): the Bay map's, or the Tamriel sheet's centred on it.
pub fn sheet_rect(screen: Rect, scale: [f64; 2], sheet: Option<&str>) -> Rect {
    let r = map_rect(screen, scale);
    if sheet != Some(MAP_SHEET_TAMRIEL) {
        return r;
    }
    let w = f(f(PICTURE_W * TAMRIEL_SHEET_PX) * scale[0]);
    let h = f(f(PICTURE_H * TAMRIEL_SHEET_PX) * scale[1]);
    Rect { x: f(r.x + f(f(r.w - w) / 2.0)), y: f(r.y + f(f(r.h - h) / 2.0)), w, h }
}

/// A marker on the chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub position: [f64; 2],
    pub label: String,
    /// The colour, as the host keeps it.
    pub color: serde_json::Value,
    /// The sheet it is on (None: the Bay's map).
    pub sheet: Option<String>,
}

/// Whether a marker stands on a pixel of a sheet (`markerOn`).
pub fn marker_on(m: &Marker, pos: [f64; 2], sheet: Option<&str>) -> bool {
    m.sheet.as_deref() == sheet && m.position[0] == pos[0] && m.position[1] == pos[1]
}

/// A marker's distance from a pixel of a sheet; infinite on another sheet (`markerDistance`).
pub fn marker_distance(m: &Marker, pos: [f64; 2], sheet: Option<&str>) -> f64 {
    if m.sheet.as_deref() == sheet {
        vector2_int_distance(m.position, pos)
    } else {
        f64::INFINITY
    }
}

/// A marker as the save keeps it (`savedMarker`).
pub fn saved_marker(m: &Marker) -> serde_json::Value {
    let mut o = serde_json::json!({
        "position": { "x": m.position[0], "y": m.position[1] },
        "label": m.label,
        "color": m.color,
    });
    if let Some(s) = m.sheet.as_ref().filter(|s| !s.is_empty()) {
        o["sheet"] = serde_json::json!(s);
    }
    o
}

/// Whether a GUI rect holds a point (`guiRectContains`).
pub fn gui_rect_contains(r: Rect, p: [f64; 2]) -> bool {
    p[0] >= r.x && p[0] < f(r.x + r.w) && p[1] >= r.y && p[1] < f(r.y + r.h)
}

/// `Vector2Int.Distance`, in float32 (`vector2IntDistance`).
pub fn vector2_int_distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    f(jsmath::sqrt((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])))
}

/// The mouse in GUI space: y from the top (`guiMouse`).
pub fn gui_mouse(screen_h: f64, mouse: [f64; 2]) -> [f64; 2] {
    [f(mouse[0]), f(f(screen_h) - f(mouse[1]))]
}

/// The chart pixel under a GUI point (`mapPixelUnder`).
pub fn map_pixel_under(rect: Rect, gui: [f64; 2]) -> [f64; 2] {
    [round_to_int(f(gui[0] - rect.x)), round_to_int(f(gui[1] - rect.y))]
}

/// The day of the month with its suffix (`dayOfMonthWithSuffix`): day 0 is "1st".
pub fn day_of_month_with_suffix(day: f64) -> String {
    let d = day + 1.0;
    let s = if d == 1.0 || d == 21.0 {
        "st"
    } else if d == 2.0 || d == 22.0 {
        "nd"
    } else if d == 3.0 || d == 23.0 {
        "rd"
    } else {
        "th"
    };
    format!("{}{s}", crate::js::number_to_string(d))
}

/// A marker's label (`markerLabel`).
pub fn marker_label(pos: [f64; 2], day_with_suffix: &str, month_name: &str) -> String {
    let n = crate::js::number_to_string;
    format!("({}, {}) - {day_with_suffix} of {month_name}", n(pos[0]), n(pos[1]))
}

/// Seven significant digits of a positive finite number, rounded half up on its exact value (as the JS's
/// `toPrecision(7)` and `toExponential(6)` do): the digits and the exponent of the first.
fn sig7(x: f64) -> (Vec<u8>, i32) {
    let s = format!("{x:.800e}");
    let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
    let mut exp: i32 = exp.parse().unwrap_or(0);
    let digits: Vec<u8> = mant.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
    let mut d: Vec<u8> = digits.iter().take(7).copied().collect();
    while d.len() < 7 {
        d.push(0);
    }
    if digits.get(7).is_some_and(|x| *x >= 5) {
        let mut i = 6;
        loop {
            if d[i] < 9 {
                d[i] += 1;
                break;
            }
            d[i] = 0;
            if i == 0 {
                d.insert(0, 1);
                d.truncate(7);
                exp += 1;
                break;
            }
            i -= 1;
        }
    }
    (d, exp)
}

fn strip_zeros(s: String) -> String {
    if !s.contains('.') {
        return s;
    }
    let t = s.trim_end_matches('0');
    t.strip_suffix('.').unwrap_or(t).to_string()
}

/// C#'s `float.ToString()` (`csFloatString`): seven significant digits, exponent form outside 1e-5..1e7.
pub fn cs_float_string(v: f64) -> String {
    let v = f(v);
    if v.is_nan() {
        return "NaN".into();
    }
    if v == f64::INFINITY {
        return "Infinity".into();
    }
    if v == f64::NEG_INFINITY {
        return "-Infinity".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    let (d, exp) = sig7(v.abs());
    let ds: String = d.iter().map(|x| char::from(b'0' + x)).collect();
    if exp >= 7 || exp <= -5 {
        let mant = strip_zeros(format!("{}.{}", &ds[..1], &ds[1..]));
        return format!("{sign}{mant}E{}{:02}", if exp < 0 { "-" } else { "+" }, exp.abs());
    }
    let fixed = if exp >= 6 {
        ds
    } else if exp >= 0 {
        let k = exp as usize + 1;
        format!("{}.{}", &ds[..k], &ds[k..])
    } else {
        format!("0.{}{ds}", "0".repeat((-exp - 1) as usize))
    };
    format!("{sign}{}", strip_zeros(fixed))
}

/// Where the player's cross stands on the Tamriel sheet (`tamrielCrossAt`).
pub fn tamriel_cross_at(pixel: [f64; 2], r: Rect, fit: &Fit) -> [f64; 2] {
    let (px, py) = fit.bay_to_picture(pixel[0], pixel[1]);
    [f(f(px) * f(r.w / PICTURE_W)), f(f(py) * f(r.h / PICTURE_H))]
}

/// DaggerfallTravelMapWindow.regionPanelOffset: the travel map's interior starts this many rows down.
pub const REGION_PANEL_OFFSET: usize = 12;

/// An RGBA picture, rows top down.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// `travelMapPicture`: TRAV0I00.IMG's interior (`indices`, `bitmap_w` a row) sampled nearest at each texel's centre
/// to `width` x `height`, each index's colour `color_of`'s.
pub fn travel_map_picture(
    indices: &[u8],
    bitmap_w: usize,
    color_of: &dyn Fn(u8) -> [u8; 3],
    width: usize,
    height: usize,
) -> Picture {
    let (iw, ih) = (TRAVEL_MAP_INTERIOR[0], TRAVEL_MAP_INTERIOR[1]);
    let mut data = vec![0u8; width * height * 4];
    for y in 0..height {
        let sy = (ih - 1.0).min(dfo_js::round(((y as f64 + 0.5) * ih) / height as f64 - 0.5)) as usize;
        for x in 0..width {
            let sx = (iw - 1.0).min(dfo_js::round(((x as f64 + 0.5) * iw) / width as f64 - 0.5)) as usize;
            let c = color_of(indices.get((sy + REGION_PANEL_OFFSET) * bitmap_w + sx).copied().unwrap_or(0));
            let i = (y * width + x) * 4;
            data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Picture { width, height, data }
}

/// `tamrielMapPicture`: TMAP00I0.IMG whole, a texel a picture pixel.
pub fn tamriel_map_picture(indices: &[u8], width: usize, height: usize, color_of: &dyn Fn(u8) -> [u8; 3]) -> Picture {
    let mut data = vec![0u8; width * height * 4];
    for (i, px) in data.chunks_exact_mut(4).enumerate() {
        let c = color_of(indices.get(i).copied().unwrap_or(0));
        px.copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    Picture { width, height, data }
}

fn rgba(r: f64, g: f64, b: f64, a: f64) -> serde_json::Value {
    serde_json::json!({ "r": f(r), "g": f(g), "b": f(b), "a": f(a) })
}

/// What `mapOverlayDraws` reads of the runtime's frame (`o`).
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub screen_rect: Rect,
    pub screen: [f64; 2],
    pub scale: [f64; 2],
    /// The mouse in GUI space.
    pub mouse: [f64; 2],
    pub unscaled_time: f64,
    pub showing_position: bool,
    pub pixel: [f64; 2],
    pub markers: Vec<Marker>,
    pub marker_mode: usize,
    pub opacity: f64,
    pub line_thickness: f64,
    pub marker_thickness: f64,
    pub outline_thickness: f64,
    pub marker_thickness_raw: f64,
    pub click_range: f64,
}

/// `mapOverlayDraws(o)`: OnGUI's map as a draw list, each `{ kind: 'quad', tex, rect, color }` or
/// `{ kind: 'text', text, x, y, scale, color, shadow, shadowPos }`: the backdrop, the sheet, the blinking cross, the
/// help lines, the colour line, the sheet's markers and the labels of those near the mouse.
pub fn map_overlay_draws(o: &Overlay, fit: &Fit) -> Vec<serde_json::Value> {
    use serde_json::json;
    let mut draws = Vec::new();
    let quad = |d: &mut Vec<serde_json::Value>, tex: &str, x: f64, y: f64, w: f64, h: f64, color: serde_json::Value| {
        d.push(json!({ "kind": "quad", "tex": tex, "rect": { "x": f(x), "y": f(y), "w": f(w), "h": f(h) }, "color": color }));
    };
    let shadow3 = json!([3, 3]);
    let text_color = rgba(243.0 / 255.0, 239.0 / 255.0, 44.0 / 255.0, 1.0);
    let text = |d: &mut Vec<serde_json::Value>, s: &str, pos: [f64; 2]| {
        d.push(json!({
            "kind": "text", "text": s, "x": f(pos[0]), "y": f(pos[1]), "scale": 3, "color": text_color,
            "shadow": rgba(0.0, 0.0, 0.0, 1.0), "shadowPos": shadow3,
        }));
    };
    quad(&mut draws, "line", 0.0, 0.0, o.screen[0], o.screen[1], rgba(0.0, 0.0, 0.0, o.opacity));
    let sheet = map_sheet_at(Some((o.pixel[0], o.pixel[1])), fit);
    let r = sheet_rect(o.screen_rect, o.scale, sheet);
    let (num2, num3) = (r.w, r.h);
    quad(&mut draws, sheet.unwrap_or("map"), r.x, r.y, r.w, r.h, rgba(1.0, 1.0, 1.0, 1.0));
    let val4 = map_pixel_under(r, o.mouse);
    if o.showing_position && f(jsmath::sin(f(f(o.unscaled_time) * 5.0))) > 0.0 {
        let t = o.line_thickness;
        let [cx, cy] = if sheet.is_some() {
            tamriel_cross_at(o.pixel, r, fit)
        } else {
            [f(f(o.pixel[0]) * o.scale[0]), f(f(o.pixel[1]) * o.scale[1])]
        };
        let red = rgba(1.0, 0.0, 0.0, 1.0);
        quad(&mut draws, "line", f(r.x + f(cx - t)), r.y, 1.0 + t * 2.0, num3, red.clone());
        quad(&mut draws, "line", r.x, f(f(r.y + cy) - t), num2, 1.0 + t * 2.0, red);
    }
    for (i, line) in MAP_HELP_LINES.iter().enumerate() {
        text(&mut draws, line, [0.0, 20.0 * i as f64]);
    }
    let label = MAP_MARKER_MODE_LABELS.get(o.marker_mode).copied().unwrap_or("undefined");
    text(&mut draws, &format!("Current marker color is {label}"), [0.0, f(o.screen[1] - 20.0)]);
    let shown: Vec<&Marker> = o.markers.iter().filter(|m| m.sheet.as_deref() == sheet).collect();
    for m in &shown {
        let (t, ot) = (o.marker_thickness, o.outline_thickness);
        let (x, y) = (f(f(r.x + m.position[0]) - t), f(f(r.y - t) + m.position[1]));
        let (w, h) = (1.0 + t * 2.0, 1.0 + t * 2.0);
        if ot != 0.0 {
            quad(&mut draws, "line", f(x - ot), f(y - ot), w + ot * 2.0, h + ot * 2.0, rgba(0.0, 0.0, 0.0, 1.0));
        }
        quad(&mut draws, "line", x, y, w, h, m.color.clone());
    }
    for m in &shown {
        // the label's rect takes the raw thickness, not the Final one Left Shift zeroes
        let t = o.marker_thickness_raw;
        let (x, y) = (f(f(r.x + m.position[0]) - t), f(f(r.y - t) + m.position[1]));
        if vector2_int_distance(val4, m.position) <= o.click_range {
            text(&mut draws, &m.label, [f(x + 10.0), f(y - 20.0)]);
        }
    }
    draws
}
