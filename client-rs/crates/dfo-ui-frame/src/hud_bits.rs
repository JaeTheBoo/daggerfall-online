//! The HUD's small pieces with no drawing of their own:
//! - the renown bar's reading (`src/ui/hud/hudRenown.js`): the level, the bar's share, the ghost of XP still on its
//!   way and the `1,234 / 5,510 XP` words, from the renown law's progress (src/net/renown.js, dfo-netrest's `renown`);
//! - the HUD's own keys (`src/ui/hud/hudShortcuts.js`): the large HUD, the HUD shown or hidden, the retro screen;
//! - the HUD pieces' placer seat (`src/ui/hud/hudPlacer.js`) needs no port: the host places a piece when it builds it;
//! - the level-up door (`src/ui/levelUp/levelUpOpener.js`): the sheet's own key, pressed for the player;
//! - the retro screen's UI rectangle (`src/ui/uiScreen.js`): points moved into and out of it.

/// `RENOWN_HUD_TOP`: the bar's words at the cap.
pub const RENOWN_HUD_TOP: &str = "Highest";

/// The renown law's progress for an XP total (`renownProgress`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenownProgress {
    /// `renownForXp(xp)`.
    pub level: i64,
    pub into: i64,
    pub need: i64,
    pub frac: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RenownView {
    pub level: i64,
    pub bar: bool,
    pub frac: f64,
    pub ghost: f64,
    pub text: String,
}

/// `groupedXp`: thousands set off by commas.
pub fn grouped_xp(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `renownHudView(level, xp, pending)`: `None` for a level off the track; no bar when the XP is not that level's.
pub fn renown_hud_view(level: i64, max: i64, p: Option<RenownProgress>, pending: f64) -> Option<RenownView> {
    if level < 1 || level > max {
        return None;
    }
    let Some(p) = p.filter(|p| p.level == level) else {
        return Some(RenownView { level, bar: false, frac: 0.0, ghost: 0.0, text: String::new() });
    };
    if p.need <= 0 {
        return Some(RenownView { level, bar: true, frac: 1.0, ghost: 0.0, text: RENOWN_HUD_TOP.into() });
    }
    let more = if pending.is_finite() && pending > 0.0 { pending.trunc() } else { 0.0 };
    Some(RenownView {
        level,
        bar: true,
        frac: p.frac,
        ghost: (1.0 - p.frac).min(more / p.need as f64),
        text: format!("{} / {} XP", grouped_xp(p.into), grouped_xp(p.need)),
    })
}

/// The HUD's own keys, as the settings ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudKey {
    /// Flip `GUI.LargeHUD`.
    LargeHud,
    /// Show or hide the HUD.
    HudToggle,
    /// Flip the retro screen.
    RetroToggle,
}

/// `hudShortcutKey`: the action bound to the press, if one of the HUD's (a held key's repeat is none). `bound` answers
/// whether an action's hotkey is this press (src/systems/dialogShortcuts.js `hotkeyHit`).
pub fn hud_shortcut_key(repeat: bool, bound: &dyn Fn(&str) -> bool) -> Option<HudKey> {
    if repeat {
        return None;
    }
    [("LargeHUDToggle", HudKey::LargeHud), ("HUDToggle", HudKey::HudToggle), ("ToggleRetroPP", HudKey::RetroToggle)]
        .into_iter()
        .find(|(a, _)| bound(a))
        .map(|(_, k)| k)
}

/// `hudRenderEnabled` and its toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudShown(pub bool);

impl Default for HudShown {
    fn default() -> Self {
        HudShown(true)
    }
}

impl HudShown {
    pub fn toggle(&mut self) -> bool {
        self.0 = !self.0;
        self.0
    }
}

/// `openLevelUpWindow`: the key presses that open the character sheet (its chord's modifiers down first, up last), or
/// none when the sheet has no key.
pub fn level_up_presses(combo: Option<&[String]>) -> Vec<(String, bool)> {
    let Some(codes) = combo.filter(|c| !c.is_empty()) else { return Vec::new() };
    let mut out: Vec<(String, bool)> = codes.iter().map(|c| (c.clone(), true)).collect();
    out.extend(codes.iter().rev().map(|c| (c.clone(), false)));
    out
}

/// `uiCanvas`/`toUiPoint`/`fromUiPoint`: the retro screen's UI rectangle (`retroScreenRect`), `None` for the whole
/// window.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UiScreen {
    pub rect: Option<[f64; 4]>,
}

impl UiScreen {
    /// The size the UI lays out at.
    pub fn size(&self, width: f64, height: f64) -> (f64, f64) {
        self.rect.map_or((width, height), |r| (r[2], r[3]))
    }

    pub fn to_ui(&self, x: f64, y: f64) -> (f64, f64) {
        self.rect.map_or((x, y), |r| (x - r[0], y - r[1]))
    }

    pub fn from_ui(&self, x: f64, y: f64) -> (f64, f64) {
        self.rect.map_or((x, y), |r| (x + r[0], y + r[1]))
    }

    /// `onUiScreen`: the quads a screen drew at the UI's origin, moved onto the window.
    pub fn place(&self, quads: &mut [dfo_ui::Quad]) {
        if let Some(r) = self.rect {
            for q in quads {
                q.x += r[0];
                q.y += r[1];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renown_words_and_keys() {
        assert_eq!(grouped_xp(1234567), "1,234,567");
        assert_eq!(grouped_xp(999), "999");
        let p = RenownProgress { level: 9, into: 1234, need: 5510, frac: 1234.0 / 5510.0 };
        let v = renown_hud_view(9, 50, Some(p), 10_000.0).unwrap();
        assert_eq!(v.text, "1,234 / 5,510 XP");
        assert!((v.ghost - (1.0 - v.frac)).abs() < 1e-12);
        assert!(!renown_hud_view(9, 50, Some(RenownProgress { level: 8, ..p }), 0.0).unwrap().bar);
        assert!(renown_hud_view(51, 50, None, 0.0).is_none());
        assert_eq!(hud_shortcut_key(false, &|a| a == "HUDToggle"), Some(HudKey::HudToggle));
        assert_eq!(hud_shortcut_key(true, &|_| true), None);
        let presses = level_up_presses(Some(&["ShiftLeft".into(), "KeyC".into()]));
        assert_eq!(presses[1], ("KeyC".into(), true));
        assert_eq!(presses[2], ("KeyC".into(), false));
        let s = UiScreen { rect: Some([10.0, 20.0, 300.0, 200.0]) };
        assert_eq!(s.from_ui(s.to_ui(50.0, 60.0).0, s.to_ui(50.0, 60.0).1), (50.0, 60.0));
    }
}
