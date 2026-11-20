//! The gate night's other lines: the Vanguard's (src/scenes/gate/gateVanguard.js) and the Sundering's
//! (src/scenes/gate/gateFlame.js SUNDER_TEXT), each the event and its order. The Flame's body, blows and sounds wait on
//! src/world/gate/gateBoss.js's port (its act, frame and glow).

/// src/net/gate/gateBrain.js VG_WORD: the Vanguard's word kinds.
pub mod vg_word {
    pub const WAVE: u8 = 0;
    pub const CLEAR: u8 = 1;
    pub const LORD: u8 = 2;
    pub const BROKEN: u8 = 3;
    pub const PATIENCE: u8 = 4;
    pub const OPEN: u8 = 5;
}

pub const VANGUARD_RISES: &str = "His vanguard rises from the fire!";
pub const VANGUARD_CLEAR: &str = "The Bridgehead is clear.";
pub const VANGUARD_LORD: &str = "The Markynaz rises.";
pub const VANGUARD_BROKEN: &str = "The Vanguard is broken. The way to the Warden opens.";
pub fn vanguard_patience(boss: &str) -> String {
    format!("{boss} tires of waiting.")
}

/// vanguardOut: the Vanguard still holds the approach (its stage short of broken).
pub fn vanguard_out(stage: Option<f64>) -> bool {
    stage.is_some_and(|s| s < 2.0)
}

/// vanguardLine: the line a Vanguard word (`e` its kind, `s` its stage, `w` its wave) says, or None.
pub fn vanguard_line(e: u8, s: f64, w: f64, boss: &str) -> Option<String> {
    match e {
        vg_word::WAVE => (s == 0.0 && w == 1.0).then(|| VANGUARD_RISES.to_string()),
        vg_word::CLEAR => Some(VANGUARD_CLEAR.to_string()),
        vg_word::LORD => Some(VANGUARD_LORD.to_string()),
        vg_word::BROKEN => Some(VANGUARD_BROKEN.to_string()),
        vg_word::PATIENCE => Some(vanguard_patience(boss)),
        _ => None,
    }
}

/// The Flame's number among the bodies my blows meet (a host body's is from 1).
pub const FLAME_I: i32 = -1;
/// The Sundering's moments are said while they are news.
pub const SUNDER_LATE_MS: f64 = 2000.0;
pub fn sunder_kneels(name: &str) -> String {
    format!("{name} kneels! Bring the other half down!")
}
pub fn sunder_rises(name: &str) -> String {
    format!("{name} rises.")
}
pub const SUNDER_REJOIN: &str = "The halves rejoin in the first court. Run back!";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_match_the_js() {
        assert_eq!(vanguard_line(vg_word::WAVE, 0.0, 1.0, "R").as_deref(), Some(VANGUARD_RISES));
        assert_eq!(vanguard_line(vg_word::WAVE, 0.0, 2.0, "R"), None);
        assert_eq!(vanguard_line(vg_word::PATIENCE, 1.0, 0.0, "Ruhn").unwrap(), "Ruhn tires of waiting.");
        assert_eq!(vanguard_line(vg_word::OPEN, 0.0, 0.0, "R"), None);
        assert!(vanguard_out(Some(1.0)) && !vanguard_out(Some(2.0)) && !vanguard_out(None));
        assert_eq!(sunder_kneels("The Warden"), "The Warden kneels! Bring the other half down!");
    }
}
