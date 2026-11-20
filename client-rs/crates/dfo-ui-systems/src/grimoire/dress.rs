//! The Grimoire dress's choices, tones and colour laws, ported from `src/ui/grimoireDress.js`. The colour laws answer
//! the same CSS strings the JS writes (`hsl(26 60% 21%)`), so a test can hold them to the JS; [`css_rgba`] reads any
//! of them back as RGBA for drawing.

pub const GRIMOIRE_DRESS: &str = "grimoire";

/// A pref's choices: `(token, label)`, the first the default.
pub type Choices = &'static [(&'static str, &'static str)];

pub const GRIMOIRE_PAGES: Choices = &[("cream", "Cream page"), ("scroll", "Tan scroll")];
pub const GRIMOIRE_BACKDROPS: Choices = &[("desk", "The desk"), ("map", "The map")];
pub const GRIMOIRE_VITALS: Choices = &[("upright", "Upright vials"), ("row", "Vials in a row")];
pub const GRIMOIRE_SPELLBOOKS: Choices = &[("book", "DFO book"), ("pack", "GrimoireUI's own")];
pub const GRIMOIRE_DIALS: Choices = &[("classic", "Daggerfall icons"), ("pack", "Grimoire paintings")];

/// `grimoireDial()` and its siblings: the stored pref when it is one of the choices, else the default.
pub fn choice(choices: Choices, pref: Option<&str>) -> &'static str {
    choices.iter().find(|(k, _)| Some(*k) == pref).unwrap_or(&choices[0]).0
}

/// `plusDress`: the URL's `dress` (grimoire or none) over the stored pref.
pub fn plus_dress(url: Option<&str>, pref: Option<&str>) -> &'static str {
    let id = match url {
        Some(u) if u == GRIMOIRE_DRESS || u == "none" => Some(u),
        _ => pref,
    };
    if id == Some(GRIMOIRE_DRESS) {
        GRIMOIRE_DRESS
    } else {
        "none"
    }
}

pub const RARITY_INK: &[(&str, &str)] = &[
    ("magic", "#1f4f9e"),
    ("rare", "#5c4600"),
    ("legendary", "#9a4210"),
    ("aetheric", "#1d6a86"),
    ("artifact", "#5e2a96"),
    ("gilded", "#a3122e"),
];
pub const TEMP_INK: &[(&str, &str)] = &[("cold", "#1f4f9e"), ("hot", "#7a4a00"), ("warn", "#7a5424")];

/// `GRIM_TONES`.
pub const GRIM_TONES: &[(&str, &str)] = &[
    ("ink", "#2b1a0c"),
    ("inkSoft", "#5b3b1f"),
    ("inkFaint", "#80603e"),
    ("red", "#8e1a10"),
    ("redHi", "#b52418"),
    ("redDeep", "#5a0a06"),
    ("yellow", "#f4e04c"),
    ("yellowDeep", "#c8a52a"),
    ("goldLeaf", "#d8b04a"),
    ("cream", "#efdcae"),
    ("page", "#e3c995"),
    ("scroll", "#c99a5c"),
    ("tan", "#b3834a"),
    ("wood", "#3a2414"),
    ("woodDark", "#1c1108"),
    ("woodLit", "#7a5230"),
    ("woodMid", "#53351d"),
    ("outline", "#140b04"),
];

/// A tone by name.
pub fn tone(name: &str) -> Option<&'static str> {
    GRIM_TONES.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

pub const GRIM_YELLOW: &str = "#f4e04c";
pub const INK_RED: &str = "hsl(5 80% 26%)";
const RED_L: f64 = 0.26;
pub const GRID_SIZES: [u32; 3] = [16, 32, 48];

/// `snapSize`: a font size moved to the pack face's whole grid.
pub fn snap_size(px: f64) -> u32 {
    if px <= 20.0 {
        16
    } else if px <= 40.0 {
        32
    } else {
        48
    }
}

/// JS `Math.round`.
fn round(v: f64) -> f64 {
    (v + 0.5).floor()
}

fn hex2(s: &str) -> Option<f64> {
    u8::from_str_radix(s, 16).ok().map(f64::from)
}

fn js_float(s: &str) -> f64 {
    // parseFloat: the longest leading number
    let end = s
        .char_indices()
        .take_while(|&(i, c)| c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && i == 0) || c == 'e')
        .last()
        .map_or(0, |(i, c)| i + c.len_utf8());
    s[..end].parse().unwrap_or(f64::NAN)
}

/// `parseColour`: a CSS colour as `[r, g, b, a]` (channels 0..255, alpha 0..1): a name, a hex or `rgb()`/`rgba()`.
pub fn parse_colour(s: &str) -> Option<[f64; 4]> {
    let t = s.trim().to_ascii_lowercase();
    match t.as_str() {
        "white" => return Some([255.0, 255.0, 255.0, 1.0]),
        "black" => return Some([0.0, 0.0, 0.0, 1.0]),
        "transparent" => return Some([0.0; 4]),
        _ => {}
    }
    if let Some(h) = t.strip_prefix('#') {
        if !(3..=8).contains(&h.len()) || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        return match h.len() {
            3 | 4 => {
                let v: Vec<f64> = h.chars().map(|c| hex2(&format!("{c}{c}")).unwrap()).collect();
                Some([v[0], v[1], v[2], if h.len() == 4 { v[3] / 255.0 } else { 1.0 }])
            }
            6 | 8 => Some([
                hex2(&h[0..2])?,
                hex2(&h[2..4])?,
                hex2(&h[4..6])?,
                if h.len() == 8 { hex2(&h[6..8])? / 255.0 } else { 1.0 },
            ]),
            _ => None,
        };
    }
    let inner = t.strip_prefix("rgba(").or_else(|| t.strip_prefix("rgb("))?.strip_suffix(')')?;
    if inner.contains(')') {
        return None;
    }
    let p: Vec<&str> =
        inner.split(|c: char| c.is_whitespace() || c == ',' || c == '/').filter(|x| !x.is_empty()).collect();
    if p.len() < 3 {
        return None;
    }
    let ch = |v: &str| if v.ends_with('%') { js_float(v) * 2.55 } else { js_float(v) };
    let a = match p.get(3) {
        None => 1.0,
        Some(v) if v.ends_with('%') => js_float(v) / 100.0,
        Some(v) => js_float(v),
    };
    let c = [ch(p[0]), ch(p[1]), ch(p[2]), a];
    (!c.iter().any(|v| v.is_nan())).then_some(c)
}

fn hsl([r, g, b, _]: [f64; 4]) -> [f64; 3] {
    let (r, g, b) = (r / 255.0, g / 255.0, b / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    if mx == mn {
        return [0.0, 0.0, l];
    }
    let d = mx - mn;
    let s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
    let h = if mx == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h * 60.0, s, l]
}

fn r3(v: f64) -> f64 {
    round(v * 1000.0) / 1000.0
}

/// A number as JS prints it (`0.3`, `1`, `-0.25`).
fn js_num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn hsla(h: f64, s: f64, l: f64, a: f64) -> String {
    let (h, s, l) = (round(h), round(s * 100.0), round(l * 100.0));
    if a >= 1.0 {
        format!("hsl({} {}% {}%)", js_num(h), js_num(s), js_num(l))
    } else {
        format!("hsl({} {}% {}% / {})", js_num(h), js_num(s), js_num(l), js_num(r3(a)))
    }
}

fn chroma([r, g, b, _]: [f64; 4]) -> f64 {
    (r.max(g).max(b) - r.min(g).min(b)) / 255.0
}

fn luma([r, g, b, _]: [f64; 4]) -> f64 {
    (0.299 * r + 0.587 * g + 0.114 * b) / 255.0
}

const INK_LUMA_MAX: f64 = 0.055;

fn readable_l(h: f64, s: f64, want: f64) -> f64 {
    let mut l = want;
    while l > 0.08 {
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;
        let (r1, g1, b1) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let lin = |v: f64| {
            let u = v + m;
            if u <= 0.03928 {
                u / 12.92
            } else {
                ((u + 0.055) / 1.055).powf(2.4)
            }
        };
        if 0.2126 * lin(r1) + 0.7152 * lin(g1) + 0.0722 * lin(b1) <= INK_LUMA_MAX {
            break;
        }
        l -= 0.01;
    }
    round(l * 100.0) / 100.0
}

/// `inkColour`: a word's colour on the page; `None` leaves the word as it stands.
pub fn ink_colour(c: &str) -> Option<String> {
    let v = parse_colour(c)?;
    let a = v[3];
    if a == 0.0 {
        return None;
    }
    let l = luma(v);
    if l < 0.42 {
        return None;
    }
    let [h, s, _] = hsl(v);
    let t = ((l - 0.42) / 0.5).min(1.0);
    if chroma(v) < 0.16 {
        return Some(hsla(26.0, 0.6, 0.21 - 0.13 * t, a));
    }
    if (50.0..=72.0).contains(&h) && chroma(v) > 0.5 {
        return Some(if a >= 1.0 { GRIM_YELLOW.into() } else { format!("rgba(244, 224, 76, {})", js_num(r3(a))) });
    }
    if (38.0..=72.0).contains(&h) {
        return Some(hsla(5.0, 0.8, RED_L, a));
    }
    if (18.0..38.0).contains(&h) {
        return Some(hsla(h, 0.72, readable_l(h, 0.72, 0.24), a));
    }
    let sat = s.clamp(0.55, 0.85);
    Some(hsla(h, sat, readable_l(h, sat, 0.25), a))
}

/// `woodColour`: a grey word warmed to the pack's tan on the wood.
pub fn wood_colour(c: &str) -> Option<String> {
    let v = parse_colour(c)?;
    if v[3] == 0.0 || chroma(v) >= 0.16 {
        return None;
    }
    let l = luma(v);
    (l >= 0.3).then(|| hsla(40.0, 0.5, (l * 0.95 + 0.04).clamp(0.66, 0.9), v[3]))
}

/// `woodWash`: a slate ground warmed to the wood's brown.
pub fn wood_wash(c: &str) -> Option<String> {
    let v = parse_colour(c)?;
    if v[3] == 0.0 || chroma(v) >= 0.22 {
        return None;
    }
    let l = luma(v);
    (l <= 0.75).then(|| hsla(28.0, 0.42, (l * 0.95).max(0.03), v[3]))
}

/// `washColour`: a dark ground becomes a faint brown wash on the page.
pub fn wash_colour(c: &str) -> Option<String> {
    let v = parse_colour(c)?;
    let a = v[3];
    if a == 0.0 {
        return None;
    }
    let l = luma(v);
    if l >= 0.35 {
        return None;
    }
    let [h, s, _] = hsl(v);
    if chroma(v) >= 0.12 && l > 0.08 {
        return Some(hsla(h, s.min(0.7), 0.42, a * 0.3));
    }
    Some(hsla(30.0, 0.45, 0.32, (a * 0.16).min(0.2)))
}

/// `lineColour`: a border or a shadow's colour on the page.
pub fn line_colour(c: &str, shadow: bool) -> Option<String> {
    let v = parse_colour(c)?;
    let a = v[3];
    if a == 0.0 {
        return None;
    }
    let l = luma(v);
    let [h, s, _] = hsl(v);
    if chroma(v) >= 0.16 {
        return (l > 0.45).then(|| hsla(if (38.0..=72.0).contains(&h) { 5.0 } else { h }, s.min(0.8), 0.34, a));
    }
    if l < 0.35 {
        return Some(hsla(26.0, 0.5, 0.17, if shadow { a * 0.45 } else { (a * 0.75).min(1.0) }));
    }
    Some(hsla(30.0, 0.38, 0.42, a))
}

/// Any colour these laws write (`hsl(h s% l% / a)` too) as RGBA 0..1, for drawing.
pub fn css_rgba(c: &str) -> Option<[f64; 4]> {
    if let Some(v) = parse_colour(c) {
        return Some([v[0] / 255.0, v[1] / 255.0, v[2] / 255.0, v[3]]);
    }
    let inner = c.trim().strip_prefix("hsl(")?.strip_suffix(')')?;
    let (hsl, a) = match inner.split_once('/') {
        Some((x, a)) => (x, js_float(a.trim())),
        None => (inner, 1.0),
    };
    let p: Vec<f64> = hsl.split_whitespace().map(|v| js_float(v.trim_end_matches('%'))).collect();
    let (h, s, l) = (*p.first()?, p.get(1)? / 100.0, p.get(2)? / 100.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Some([r + m, g + m, b + m, a])
}

/// `^\s*(?:\S\s*)?(words)\s*$`, case-folded: the word alone, or after one key cap ("E Leave").
fn word_after_cap(s: &str, words: &[&str]) -> bool {
    let t = s.trim().to_lowercase();
    let is = |w: &str| words.contains(&w);
    if is(&t) {
        return true;
    }
    let mut it = t.chars();
    it.next();
    is(it.as_str().trim_start())
}

/// `CANCEL_WORDS`.
pub fn is_cancel_word(s: &str) -> bool {
    word_after_cap(s, &["cancel", "stop", "back", "no", "never mind", "nevermind"])
}

/// `EXIT_WORDS`.
pub fn is_exit_word(s: &str) -> bool {
    word_after_cap(s, &["close", "exit", "done", "leave"])
}

/// `ATTRIBUTE_WORD`.
pub fn is_attribute_word(s: &str) -> bool {
    let t = s.trim().to_lowercase();
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"]
        .contains(&t.as_str())
}

/// `VITAL_WORD`.
pub fn is_vital_word(s: &str) -> bool {
    ["health", "fatigue", "magicka"].contains(&s.trim().to_lowercase().as_str())
}

/// `DIAL_WORD`: the dial door a label names (`\b(skills|magic|map|items)\b`).
pub fn dial_word(s: &str) -> Option<&'static str> {
    let t = s.to_lowercase();
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric() && c != '_').collect();
    ["skills", "magic", "map", "items"].into_iter().find(|w| words.contains(w))
}

/// `UNROLL_BEAT_MS` and `BOOK_BEAT_MS`.
pub const UNROLL_BEAT_MS: f64 = 250.0;
pub const BOOK_BEAT_MS: f64 = 250.0;

/// What a book window was showing: its kind, its tab and row, and when it went (ms).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BookShown {
    pub kind: String,
    pub tab: String,
    pub row: String,
    pub gone_at: Option<f64>,
}

/// The sound a book window makes when it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookSound {
    Open,
    Turn,
}

/// `bookSound`: a book redrawn within the beat turns a page (or says nothing); any other opens.
pub fn book_sound(was: Option<&BookShown>, now: &BookShown, t: f64) -> Option<BookSound> {
    let redrawn = was.is_some_and(|w| w.kind == now.kind && w.gone_at.is_some_and(|g| t - g <= BOOK_BEAT_MS));
    if !redrawn {
        return Some(BookSound::Open);
    }
    let w = was.unwrap();
    (w.tab != now.tab || w.row != now.row).then_some(BookSound::Turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_laws_say_the_js_strings() {
        assert_eq!(parse_colour("#abc"), Some([170.0, 187.0, 204.0, 1.0]));
        assert_eq!(parse_colour("rgba(10, 20, 30, 50%)"), Some([10.0, 20.0, 30.0, 0.5]));
        assert_eq!(parse_colour("#12345"), None);
        assert_eq!(ink_colour("#e9e4d9").as_deref(), Some("hsl(26 60% 9%)"));
        assert_eq!(ink_colour("#f4e04c").as_deref(), Some(GRIM_YELLOW));
        assert_eq!(ink_colour("#101010"), None);
        assert_eq!(line_colour("#000000", true).as_deref(), Some("hsl(26 50% 17% / 0.45)"));
        assert_eq!(css_rgba("hsl(0 100% 50%)"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(choice(GRIMOIRE_DIALS, Some("bogus")), "classic");
        assert_eq!(plus_dress(Some("none"), Some("grimoire")), "none");
    }

    #[test]
    fn words_and_sounds() {
        assert!(is_exit_word("E Leave"));
        assert!(is_cancel_word(" Never mind "));
        assert!(!is_cancel_word("Go back home"));
        assert_eq!(dial_word("Open the map"), Some("map"));
        let a = BookShown { kind: "spell".into(), tab: "a".into(), row: "1".into(), gone_at: Some(100.0) };
        let b = BookShown { row: "2".into(), gone_at: None, ..a.clone() };
        assert_eq!(book_sound(Some(&a), &b, 300.0), Some(BookSound::Turn));
        assert_eq!(book_sound(Some(&a), &b, 400.0), Some(BookSound::Open));
        assert_eq!(book_sound(Some(&a), &BookShown { gone_at: None, ..a.clone() }, 120.0), None);
    }
}
