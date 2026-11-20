//! The Overhauls pane's looks (src/systems/overhauls.js): the Texture and Sound cards' options and the law that says
//! which one is in effect. The pane itself is [`super::enhanced_menu`]'s; this feeds its [`OverhaulPanel`]s.
//!
//! A sound look is a preset over Features rows: each row at one end, Classic its first state (Off, or a tier row's
//! first tier) and Enhanced its shipped default. The rows' stores (uiPrefs, mod settings) and the online lane's
//! forced values are the host's: it reads each row as a [`RowEnds`]. The texture looks read the Vanilla Enhanced
//! door (dfo-realm `vanilla`). The UI card's looks are the Rust client's skins (see `enhanced_menu`'s departures).

use super::enhanced_menu::{LookOption, OverhaulPanel};

/// The Features rows the sound looks set.
pub const SOUND_ROWS: [&str; 2] = ["enhanced-sounds", "mod-immersive-footsteps"];

/// A Features row's two ends and where it stands now, each as its value's string (`String(v)`).
#[derive(Clone, Debug, PartialEq)]
pub struct RowEnds {
    pub classic: String,
    pub enhanced: String,
    pub now: String,
    /// The online lane holds it at a forced value.
    pub forced: bool,
}

/// `rowEnds` of a tiered pref row: the first tier, and the default when it is a tier (else the last tier).
pub fn tier_ends(tiers: &[&str], default: Option<&str>) -> (String, String) {
    let first = tiers.first().copied().unwrap_or_default().to_string();
    let enhanced = match default {
        Some(d) if tiers.contains(&d) => d,
        _ => tiers.last().copied().unwrap_or_default(),
    };
    (first, enhanced.to_string())
}

/// The end a preset sets its rows to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Classic,
    Enhanced,
}

/// A preset is in effect when every row stands at its end.
pub fn preset_on(rows: &[RowEnds], end: End) -> bool {
    rows.iter().all(|r| &r.now == if end == End::Classic { &r.classic } else { &r.enhanced })
}

/// What applying a preset writes: each row's value at the end.
pub fn preset_writes(rows: &[RowEnds], end: End) -> Vec<String> {
    rows.iter().map(|r| if end == End::Classic { r.classic.clone() } else { r.enhanced.clone() }).collect()
}

/// `forcedRows`: the rows of a preset the online lane holds, said on the panel.
pub fn forced_rows<'a>(names: &[&'a str], rows: &[RowEnds]) -> Vec<&'a str> {
    names.iter().zip(rows).filter(|(_, r)| r.forced).map(|(n, _)| *n).collect()
}

fn look(id: &str, name: &str, by: &str, blurb: &str) -> LookOption {
    LookOption { id: id.into(), name: name.into(), by: by.into(), blurb: blurb.into() }
}

/// The Sound card, its option in effect read off the rows (none: the player's own mix, "Custom").
pub fn sound_panel(rows: &[RowEnds]) -> OverhaulPanel {
    let current = [End::Classic, End::Enhanced].iter().position(|&e| preset_on(rows, e));
    OverhaulPanel {
        id: "sound".into(),
        title: "Sound Overhaul".into(),
        effect: "Takes effect at once.".into(),
        empty: None,
        options: vec![
            look("classic", "Classic", "The original game", "The original game\u{2019}s own sounds, for a retro feel."),
            look("enhanced", "Enhanced", "DFO Online and Immersive Footsteps", "New and improved sounds and ambience."),
        ],
        current,
        at: None,
        blocked: None,
    }
}

/// What the texture card knows of the door.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextureState {
    pub classic_worn: bool,
    pub ve_worn: bool,
    /// Vanilla Enhanced's installed version.
    pub ve_version: Option<String>,
    /// What stands in Classic's way now (src/systems/vanillaEnhanced/vanillaEnhanced.js classicBlocked), or none.
    pub classic_blocked: Option<String>,
}

/// The Texture card, browsed at `at`. Classic's block is said only while Classic is the look browsed (the JS's is
/// the Classic option's own). shortcut: a loose pack's "Custom" note (customTextureNote) has no place on the Rust pane yet;
/// add it with the pane's line for it.
pub fn texture_panel(s: &TextureState, at: Option<usize>) -> OverhaulPanel {
    let ve_by = match &s.ve_version {
        Some(v) if !v.is_empty() => format!("carademono, version {v}"),
        _ => "carademono".into(),
    };
    let current = if s.classic_worn {
        Some(0)
    } else if s.ve_worn {
        Some(1)
    } else {
        None
    };
    OverhaulPanel {
        id: "texture".into(),
        title: "Texture Overhaul".into(),
        effect: "Takes effect when the world next loads.".into(),
        empty: None,
        options: vec![
            look(
                "classic",
                "Classic",
                "The original game",
                "The original game\u{2019}s own textures, for the classic look.",
            ),
            look(
                "vanilla-enhanced",
                "Vanilla Enhanced",
                &ve_by,
                "The original game\u{2019}s own textures, remastered and sharper: the ground, trees, rocks, city walls \
                 and dungeons.",
            ),
        ],
        current,
        at,
        blocked: s.classic_blocked.clone().filter(|_| at.or(current) == Some(0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(c: &str, e: &str, now: &str) -> RowEnds {
        RowEnds { classic: c.into(), enhanced: e.into(), now: now.into(), forced: false }
    }

    #[test]
    fn the_sound_card_reads_its_rows() {
        let on = [row("false", "true", "true"), row("false", "true", "true")];
        assert_eq!(sound_panel(&on).current, Some(1));
        let mix = [row("false", "true", "false"), row("false", "true", "true")];
        assert_eq!(sound_panel(&mix).current, None);
        assert_eq!(preset_writes(&mix, End::Classic), ["false", "false"]);
        assert_eq!(tier_ends(&["off", "on", "shadows"], Some("on")), ("off".into(), "on".into()));
        assert_eq!(tier_ends(&["off", "on"], Some("x")), ("off".into(), "on".into()));
        let mut forced = mix.clone();
        forced[1].forced = true;
        assert_eq!(forced_rows(&SOUND_ROWS, &forced), ["mod-immersive-footsteps"]);
    }
}
