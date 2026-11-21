//! The classic pad glyphs (`src/ui/padGlyphs.js`): each pad button drawn on an 11 x 11 pixel grid in two inks (`#`
//! the outline, `o` the mark), for Xbox and PlayStation families, so a prompt names the button the player presses.
//! The JS writes a crisp SVG; here [`glyph_image`] paints the grid into an RGBA picture at any size, nearest-neighbour.
//! The Enhanced Plus glyphs are src/ui/padGlyphsHD.js's (dfo-ui-hud).

use dfo_ui::image::UiImage;
use dfo_ui_enhanced::tones::{c, parse};

pub const GLYPH_SIZE: usize = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadFamily {
    Xbox,
    Ps,
}

/// `padFamilyOf(id)`: a pad's id naming Sony is PlayStation, every other Xbox.
pub fn pad_family_of(id: &str) -> PadFamily {
    let id = id.to_ascii_lowercase();
    if ["playstation", "dualshock", "dualsense", "sony", "054c"].iter().any(|k| id.contains(k)) {
        PadFamily::Ps
    } else {
        PadFamily::Xbox
    }
}

/// `GLYPH_AXIS_KEYS`: the axis presses that have glyphs.
pub const GLYPH_AXIS_KEYS: [&str; 6] = [
    "JoystickAxis7Button0",
    "JoystickAxis7Button1",
    "JoystickAxis6Button1",
    "JoystickAxis6Button0",
    "JoystickAxis9Button0",
    "JoystickAxis10Button0",
];

fn ring(mark: [&str; 5]) -> Vec<String> {
    let mut v: Vec<String> = ["...#####...", ".##.....##.", ".#.......#."].map(String::from).to_vec();
    v.extend(mark.iter().map(|r| format!("#..{r}..#")));
    v.extend([".#.......#.", ".##.....##.", "...#####..."].map(String::from));
    v
}

fn pill(rows: Vec<String>) -> Vec<String> {
    let mut v: Vec<String> = ["...........", "...........", ".#########."].map(String::from).to_vec();
    v.extend(rows.iter().map(|r| format!("#.{r}.#")));
    v.extend([".#########.", "...........", "..........."].map(String::from));
    v
}

fn word(a: [&str; 5], b: [&str; 5]) -> Vec<String> {
    a.iter().zip(b).map(|(x, y)| format!("{x}.{y}")).collect()
}

fn rows7(r: [&str; 5]) -> Vec<String> {
    r.map(String::from).to_vec()
}

const L3: [&str; 5] = ["o..", "o..", "o..", "o..", "ooo"];
const R3: [&str; 5] = ["oo.", "o.o", "oo.", "o.o", "o.o"];
const B3: [&str; 5] = ["oo.", "o.o", "oo.", "o.o", "oo."];
const ONE3: [&str; 5] = [".o.", "oo.", ".o.", ".o.", "ooo"];
const T3: [&str; 5] = ["ooo", ".o.", ".o.", ".o.", ".o."];
const TWO3: [&str; 5] = ["oo.", "..o", ".o.", "o..", "ooo"];
const A5: [&str; 5] = [".ooo.", "o...o", "ooooo", "o...o", "o...o"];
const B5: [&str; 5] = ["oooo.", "o...o", "oooo.", "o...o", "oooo."];
const X5: [&str; 5] = ["o...o", ".o.o.", "..o..", ".o.o.", "o...o"];
const Y5: [&str; 5] = ["o...o", ".o.o.", "..o..", "..o..", "..o.."];
const CIRCLE5: [&str; 5] = [".ooo.", "o...o", "o...o", "o...o", ".ooo."];
const SQUARE5: [&str; 5] = ["ooooo", "o...o", "o...o", "o...o", "ooooo"];
const TRIANGLE5: [&str; 5] = ["..o..", ".o.o.", ".o.o.", "o...o", "ooooo"];
const VIEW7: [&str; 5] = [".ooo...", ".o.o...", ".ooooo.", "...o.o.", "...ooo."];
const BARS7: [&str; 5] = ["ooooooo", ".......", "ooooooo", ".......", "ooooooo"];
const SHARE7: [&str; 5] = ["...o...", "..ooo..", "o..o..o", "o.....o", "ooooooo"];

fn dpad(dir: &str) -> Vec<String> {
    let u = if dir == "up" { 'o' } else { '.' };
    let d = if dir == "down" { 'o' } else { '.' };
    let l = if dir == "left" { "ooo" } else { "..." };
    let r = if dir == "right" { "ooo" } else { "..." };
    vec![
        "....###....".into(),
        format!("....#{u}#...."),
        format!("....#{u}#...."),
        format!("#####{u}#####"),
        format!("#{l}...{r}#"),
        format!("#{l}...{r}#"),
        format!("#{l}...{r}#"),
        format!("#####{d}#####"),
        format!("....#{d}#...."),
        format!("....#{d}#...."),
        "....###....".into(),
    ]
}

fn stick(left: bool) -> Vec<String> {
    let (l, r) = if left { ("##", "#.") } else { (".#", "##") };
    vec![
        "...#####...".into(),
        ".##.....##.".into(),
        ".#.......#.".into(),
        format!("{l}.......{r}"),
        format!("{l}..ooo..{r}"),
        format!("{l}..ooo..{r}"),
        format!("{l}..ooo..{r}"),
        format!("{l}.......{r}"),
        ".#.......#.".into(),
        ".##.....##.".into(),
        "...#####...".into(),
    ]
}

/// `unityButtonGlyph(family, code)`: the 11 rows of a button's glyph, or `None` for a code with none.
pub fn unity_button_glyph(family: PadFamily, code: &str) -> Option<Vec<String>> {
    let ps = family == PadFamily::Ps;
    Some(match code {
        "JoystickButton0" => ring(if ps { X5 } else { A5 }),
        "JoystickButton1" => ring(if ps { CIRCLE5 } else { B5 }),
        "JoystickButton2" => ring(if ps { SQUARE5 } else { X5 }),
        "JoystickButton3" => ring(if ps { TRIANGLE5 } else { Y5 }),
        "JoystickButton4" => pill(word(L3, if ps { ONE3 } else { B3 })),
        "JoystickButton5" => pill(word(R3, if ps { ONE3 } else { B3 })),
        "JoystickButton6" => pill(rows7(if ps { SHARE7 } else { VIEW7 })),
        "JoystickButton7" => pill(rows7(BARS7)),
        "JoystickButton8" => stick(true),
        "JoystickButton9" => stick(false),
        "JoystickAxis7Button0" => dpad("up"),
        "JoystickAxis7Button1" => dpad("down"),
        "JoystickAxis6Button1" => dpad("left"),
        "JoystickAxis6Button0" => dpad("right"),
        "JoystickAxis9Button0" => pill(word(L3, if ps { TWO3 } else { T3 })),
        "JoystickAxis10Button0" => pill(word(R3, if ps { TWO3 } else { T3 })),
        _ => return None,
    })
}

/// The JS's default ink, `#d8cfae`.
pub const GLYPH_INK: &str = "#d8cfae";

/// `glyphSvg`'s picture at `size` pixels: `#` in `color`, `o` in `accent` (else `color`); `None` for no glyph.
pub fn glyph_image(family: PadFamily, code: &str, size: u32, color: &str, accent: Option<&str>) -> Option<UiImage> {
    let rows = unity_button_glyph(family, code)?;
    let ink = parse(color).unwrap_or(c(GLYPH_INK));
    let mark = accent.and_then(parse).unwrap_or(ink);
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        let row = rows[(y as usize * GLYPH_SIZE) / size as usize].as_bytes();
        for x in 0..size {
            let ch = row[(x as usize * GLYPH_SIZE) / size as usize];
            let col = match ch {
                b'#' => ink,
                b'o' => mark,
                _ => continue,
            };
            let i = ((y * size + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[byte(col[0]), byte(col[1]), byte(col[2]), byte(col[3])]);
        }
    }
    Some(UiImage { width: size, height: size, rgba })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_eleven_by_eleven_and_families_differ() {
        for code in (0..10).map(|i| format!("JoystickButton{i}")).chain(GLYPH_AXIS_KEYS.iter().map(|s| s.to_string())) {
            for f in [PadFamily::Xbox, PadFamily::Ps] {
                let g = unity_button_glyph(f, &code).unwrap();
                assert_eq!(g.len(), 11, "{code}");
                assert!(g.iter().all(|r| r.len() == 11), "{code} {g:?}");
            }
        }
        assert!(unity_button_glyph(PadFamily::Xbox, "KeyA").is_none());
        assert_ne!(
            unity_button_glyph(PadFamily::Xbox, "JoystickButton0"),
            unity_button_glyph(PadFamily::Ps, "JoystickButton0")
        );
        assert_eq!(pad_family_of("Wireless Controller (STANDARD GAMEPAD Vendor: 054c)"), PadFamily::Ps);
        assert_eq!(pad_family_of("Xbox 360 Controller"), PadFamily::Xbox);
    }

    #[test]
    fn the_picture_paints_both_inks() {
        let img = glyph_image(PadFamily::Xbox, "JoystickButton0", 11, "#ffffff", Some("#ff0000")).unwrap();
        // row 0 col 3 is '#', row 3 col 4 is the A's 'o'
        assert_eq!(&img.rgba[3 * 4..3 * 4 + 4], &[255, 255, 255, 255]);
        let i = (3 * 11 + 4) * 4;
        assert_eq!(&img.rgba[i..i + 4], &[255, 0, 0, 255]);
        assert_eq!(img.rgba[3], 0, "row 0 col 0 is clear");
    }
}
