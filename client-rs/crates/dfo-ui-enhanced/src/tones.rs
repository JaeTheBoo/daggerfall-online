//! The colours, kept as the JS writes them (CSS strings) so a test can compare them one for one, and parsed to RGBA
//! when drawn. `FRAME_TONES` is `src/ui/enhanced/enhancedFrame.js`'s; `TOKENS` is `ENHANCED_TOKENS` in
//! `src/ui/enhanced/enhancedStyle.js`; the Plus words are `src/ui/enhanced/enhancedPlusStyle.js`'s `STONE_*`.

pub type Rgba = [f64; 4];

/// `FRAME_TONES`: the kit's palette. Light falls from the top left.
pub mod frame {
    pub const OUTLINE: &str = "#050608";
    pub const STONE_HI: &str = "#c2b79a";
    pub const STONE_LIT: &str = "#9a9079";
    pub const STONE_MID: &str = "#7a7260";
    pub const STONE_LO: &str = "#5a5446";
    pub const STONE_DIM: &str = "#3a352a";
    pub const STONE_DARK: &str = "#25221b";
    pub const BRASS_HI: &str = "#f3cf86";
    pub const BRASS: &str = "#c08a3e";
    pub const BRASS_LO: &str = "#7a5424";
    pub const BRASS_DARK: &str = "#3d2a12";
    pub const GROUND: &str = "rgba(12,14,18,0.93)";
    pub const GROUND_PANEL: &str = "rgba(15,17,22,0.92)";
    pub const GROUND_BUTTON: &str = "#1c1f26";
    pub const GROUND_BUTTON_HI: &str = "#262a33";
    pub const GROUND_CHIP: &str = "rgba(12,14,18,0.84)";
    pub const GOLD: &str = "rgb(243,239,44)";
    pub const GROOVE: &str = "rgba(163,152,128,0.26)";

    /// `[jsKey, value]` for the conformance test.
    pub const ALL: [(&str, &str); 18] = [
        ("outline", OUTLINE),
        ("stoneHi", STONE_HI),
        ("stoneLit", STONE_LIT),
        ("stoneMid", STONE_MID),
        ("stoneLo", STONE_LO),
        ("stoneDim", STONE_DIM),
        ("stoneDark", STONE_DARK),
        ("brassHi", BRASS_HI),
        ("brass", BRASS),
        ("brassLo", BRASS_LO),
        ("brassDark", BRASS_DARK),
        ("ground", GROUND),
        ("groundPanel", GROUND_PANEL),
        ("groundButton", GROUND_BUTTON),
        ("groundButtonHi", GROUND_BUTTON_HI),
        ("groundChip", GROUND_CHIP),
        ("gold", GOLD),
        ("groove", GROOVE),
    ];
}

/// `ENHANCED_TOKENS`: the plain enhanced sheet's colours.
pub mod tokens {
    pub const INK: &str = "#0e1013";
    pub const SLATE: &str = "#171b21";
    pub const IRON: &str = "#2b323b";
    pub const BONE: &str = "#e9e4d9";
    pub const DIM: &str = "#9a9486";
    pub const BRASS: &str = "#c08a3e";
    pub const BLOOD: &str = "#8c3a32";
    pub const RUBY: &str = "#b91309";
    pub const VERDIGRIS: &str = "#4e7f72";
    pub const EMERALD: &str = "#2c7341";
    pub const CINNABAR: &str = "#bf2a1f";
    /// The `.px-win` frame and the `.act` press's edge.
    pub const FRAME_EDGE: &str = "#7d7460";
    pub const ACT_EDGE: &str = "rgba(125,116,96,0.55)";
    pub const ACT_WORD: &str = "#d8cfae";
    pub const WIN_GROUND: &str = "rgba(10,12,17,0.72)";
    pub const CARD_GROUND: &str = "#12161b";
}

/// `src/ui/enhanced/enhancedPlusStyle.js`: the words on stone.
pub mod plus {
    pub const STONE_DIM: &str = "#e2dccd";
    pub const STONE_WORD: &str = "#fbf8f0";
    pub const STONE_AMBER: &str = "#ffd98a";
    pub const STONE_RED: &str = "#ffc4bb";
}

/// DFU's yellow and its shadow, which both enhanced dresses use for a lit word.
pub const GOLD_SHADOW: &str = "rgb(93,77,12)";

/// A CSS colour as the JS writes it: `#rgb`, `#rrggbb`, `rgb(r,g,b)` or `rgba(r,g,b,a)`; `transparent` is clear.
/// Anything else is `None`.
pub fn parse(css: &str) -> Option<Rgba> {
    let s = css.trim();
    if s == "transparent" {
        return Some([0.0; 4]);
    }
    if let Some(h) = s.strip_prefix('#') {
        let n = |i: usize, len: usize| u8::from_str_radix(h.get(i..i + len)?, 16).ok();
        return match h.len() {
            3 => Some([n(0, 1)? * 17, n(1, 1)? * 17, n(2, 1)? * 17].map(|v| v as f64 / 255.0))
                .map(|[r, g, b]| [r, g, b, 1.0]),
            6 => Some([n(0, 2)?, n(2, 2)?, n(4, 2)?].map(|v| v as f64 / 255.0)).map(|[r, g, b]| [r, g, b, 1.0]),
            _ => None,
        };
    }
    let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
    let parts: Vec<f64> = inner.split(',').map(|p| p.trim().parse::<f64>()).collect::<Result<_, _>>().ok()?;
    match parts[..] {
        [r, g, b] => Some([r / 255.0, g / 255.0, b / 255.0, 1.0]),
        [r, g, b, a] => Some([r / 255.0, g / 255.0, b / 255.0, a]),
        _ => None,
    }
}

/// `parse` for the crate's own constants: a typo there is a bug, so it panics with the string.
pub fn c(css: &str) -> Rgba {
    parse(css).unwrap_or_else(|| panic!("bad colour {css:?}"))
}

/// The same colour at another alpha.
pub fn alpha(rgba: Rgba, a: f64) -> Rgba {
    [rgba[0], rgba[1], rgba[2], a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_forms_the_js_writes() {
        assert_eq!(c("#ff0000"), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(c("#fff"), [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(c("rgba(0,0,0,0.5)"), [0.0, 0.0, 0.0, 0.5]);
        assert_eq!(c("rgb(255, 0, 0)"), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(parse("red"), None);
        for (_, v) in frame::ALL {
            c(v);
        }
    }
}
