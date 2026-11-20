//! The skin choice, ported from `src/systems/uiSkin.js` and the Plus theme shelf in
//! `src/ui/enhanced/enhancedPlusStyle.js` (`plusTheme`, `setPlusTheme`).
//!
//! The JS stores `skin` as `'enhanced'` or `'classic'` in uiPrefs, and a `?skin=` page parameter overrides it for one
//! page load. In the JS, plain Enhanced is retired: `isEnhancedPlus()` answers what `isEnhanced()` does, so the stored
//! `'enhanced'` wears the Plus sheet. Departure: the Rust client keeps plain Enhanced as a third choice. Its token is
//! `'enhanced-plain'`, so a JS-written `'enhanced'` still means Enhanced Plus and nothing a player stored changes.

/// The three looks the app can switch between at run time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Skin {
    /// The classic 320x200 canvas windows (dfo-ui). This crate draws nothing for it.
    Classic,
    /// The enhanced sheet alone (`ENHANCED_CSS`): flat 2px frames, brass gems at the corners.
    Enhanced,
    /// The enhanced sheet with the Plus sheet laid over it (`PLUS_CSS`): the stone-and-brass kit and the themes.
    EnhancedPlus,
}

/// `DEFAULT_SKIN`: `'enhanced'`, which the JS dresses in Plus.
pub const DEFAULT_SKIN: Skin = Skin::EnhancedPlus;

impl Skin {
    pub const ALL: [Skin; 3] = [Skin::Classic, Skin::Enhanced, Skin::EnhancedPlus];

    /// The stored token (uiPrefs `skin`).
    pub fn token(self) -> &'static str {
        match self {
            Skin::Classic => "classic",
            Skin::Enhanced => "enhanced-plain",
            Skin::EnhancedPlus => "enhanced",
        }
    }

    /// The label a player reads (`SKIN_NAMES`, plus the Rust-only plain Enhanced).
    pub fn name(self) -> &'static str {
        match self {
            Skin::Classic => "Classic",
            Skin::Enhanced => "Enhanced",
            Skin::EnhancedPlus => "Enhanced Plus",
        }
    }

    /// A stored or URL token, or `None` for anything else (`clean`).
    pub fn parse(token: &str) -> Option<Skin> {
        Skin::ALL.into_iter().find(|s| s.token() == token)
    }

    /// `isEnhanced`: either enhanced dress.
    pub fn is_enhanced(self) -> bool {
        self != Skin::Classic
    }

    /// `isEnhancedPlus`.
    pub fn is_plus(self) -> bool {
        self == Skin::EnhancedPlus
    }
}

/// `uiSkin`: the override for this run (`?skin=`), else the stored choice, else the default. A token that names no
/// skin falls through to the next answer, as the JS reads a typo.
pub fn resolve_skin(override_token: Option<&str>, stored: Option<&str>) -> Skin {
    override_token.and_then(Skin::parse).or_else(|| stored.and_then(Skin::parse)).unwrap_or(DEFAULT_SKIN)
}

/// One Plus colour (`PLUS_THEMES`). Slate writes no theme sheet, so its grounds are `None`: the kit's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlusTheme {
    pub id: &'static str,
    pub name: &'static str,
    pub swatch: &'static str,
    pub ink: Option<&'static str>,
    pub slate: Option<&'static str>,
    pub iron: Option<&'static str>,
    pub ground: Option<&'static str>,
    pub panel: Option<&'static str>,
    pub button: Option<&'static str>,
    pub button_hi: Option<&'static str>,
    pub chip: Option<&'static str>,
    pub input: Option<&'static str>,
    /// Stone only: the grit and marble laid on every surface (`MARBLE(1, 0.2)`, `GRIT(0.55)`).
    pub textured: bool,
}

const fn theme(
    id: &'static str,
    name: &'static str,
    swatch: &'static str,
    t: [&'static str; 9],
    textured: bool,
) -> PlusTheme {
    PlusTheme {
        id,
        name,
        swatch,
        ink: Some(t[0]),
        slate: Some(t[1]),
        iron: Some(t[2]),
        ground: Some(t[3]),
        panel: Some(t[4]),
        button: Some(t[5]),
        button_hi: Some(t[6]),
        chip: Some(t[7]),
        input: Some(t[8]),
        textured,
    }
}

/// `PLUS_THEMES`, in the JS's order.
pub const PLUS_THEMES: [PlusTheme; 6] = [
    PlusTheme {
        id: "slate",
        name: "Slate",
        swatch: "#171b21",
        ink: None,
        slate: None,
        iron: None,
        ground: None,
        panel: None,
        button: None,
        button_hi: None,
        chip: None,
        input: None,
        textured: false,
    },
    theme(
        "stone",
        "Stone",
        "#6a6a64",
        [
            "#3c3c38",
            "#4a4a45",
            "#77776f",
            "#51514c",
            "#5a5a54",
            "#4a4a45",
            "#5f5f58",
            "rgba(60,60,56,0.9)",
            "rgba(30,30,28,0.75)",
        ],
        true,
    ),
    theme(
        "iron",
        "Iron",
        "#2f3844",
        [
            "#161b22",
            "#1f262f",
            "#3a4552",
            "#232a33",
            "#28303a",
            "#2c3440",
            "#36404d",
            "rgba(28,34,42,0.9)",
            "rgba(8,10,14,0.75)",
        ],
        false,
    ),
    theme(
        "ember",
        "Ember",
        "#3a1a14",
        [
            "#1a0d0a",
            "#24110d",
            "#4a2a22",
            "#2a1510",
            "#301914",
            "#3a1d16",
            "#4a261c",
            "rgba(40,20,15,0.9)",
            "rgba(14,6,4,0.75)",
        ],
        false,
    ),
    theme(
        "forest",
        "Forest",
        "#1c2e22",
        [
            "#0c140f",
            "#122018",
            "#2c4234",
            "#15231a",
            "#1a2b20",
            "#1f3226",
            "#284030",
            "rgba(20,34,25,0.9)",
            "rgba(5,10,7,0.75)",
        ],
        false,
    ),
    theme(
        "night",
        "Night",
        "#18203a",
        [
            "#0b0f1c",
            "#121831",
            "#2c3656",
            "#131a30",
            "#182038",
            "#1c2542",
            "#263052",
            "rgba(20,26,48,0.9)",
            "rgba(5,7,14,0.75)",
        ],
        false,
    ),
];

/// `DEFAULT_PLUS_THEME`.
pub const DEFAULT_PLUS_THEME: &str = "slate";

/// `plusTheme()`: the stored colour if it names a theme, else Slate.
pub fn plus_theme(stored: Option<&str>) -> &'static PlusTheme {
    stored.and_then(|id| PLUS_THEMES.iter().find(|t| t.id == id)).unwrap_or(&PLUS_THEMES[0])
}

/// What the app hands every draw: the skin and, under Plus, the colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress {
    pub skin: Skin,
    pub theme: &'static PlusTheme,
}

impl Dress {
    pub fn new(skin: Skin, theme_id: Option<&str>) -> Dress {
        Dress { skin, theme: plus_theme(theme_id) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_then_stored_then_default() {
        assert_eq!(resolve_skin(Some("classic"), Some("enhanced")), Skin::Classic);
        assert_eq!(resolve_skin(Some("modern"), Some("classic")), Skin::Classic);
        assert_eq!(resolve_skin(None, Some("enhanced")), Skin::EnhancedPlus);
        assert_eq!(resolve_skin(None, Some("enhanced-plain")), Skin::Enhanced);
        assert_eq!(resolve_skin(None, None), Skin::EnhancedPlus);
        assert_eq!(plus_theme(Some("nope")).id, "slate");
        assert_eq!(plus_theme(Some("ember")).name, "Ember");
    }
}
