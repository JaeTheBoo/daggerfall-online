//! Starfall's words, ported from `src/systems/starfall/starWords.js`: who held a star, the region's lines, the lines
//! at the star, and the tracker's, bar's, map card's and Timers window's words. English as the text core falls back.

use serde_json::Value;

use crate::js::{num_str, to_int32};

fn plural(n: f64, one: &str, other: &str) -> String {
    if n == 1.0 {
        one.to_string()
    } else {
        other.replace('#', &num_str(n))
    }
}

/// Who held a star: the first few by name (`top`'s non-empty strings), and how many more of `c`.
pub fn held_by(top: &Value, c: f64) -> String {
    let names: Vec<&str> = top
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let more = (f64::from(to_int32(c)) - names.len() as f64).max(0.0);
    if names.is_empty() {
        return if more > 0.0 { plural(more, "1 defender", "# defenders") } else { String::new() };
    }
    if more > 0.0 {
        return format!("{} and {}", names.join(", "), plural(more, "1 other", "# others"));
    }
    if names.len() == 1 {
        return names[0].to_string();
    }
    format!("{} and {}", names[..names.len() - 1].join(", "), names[names.len() - 1])
}

/// The omen over the region (the Heart-Star's own on the Witches' Night).
pub fn region_omen(town: &str, witches: &str, heart: bool) -> String {
    let star = if heart { "The Heart-Star is" } else { "A star is" };
    format!("{star} falling toward {town}. {witches} are at their rite.")
}
/// The landing.
pub fn region_fell(town: &str) -> String {
    format!("A star has fallen near {town}.")
}
/// Held, with who held it.
pub fn region_held(town: &str, top: &Value, c: f64) -> String {
    let by = held_by(top, c);
    if by.is_empty() {
        format!("The star near {town} is held.")
    } else {
        format!("The star near {town} is held by {by}.")
    }
}

/// A wave's call, `w` 1..4 (clamped).
pub fn at_wave(w: f64) -> &'static str {
    const CALLS: [&str; 4] = [
        "The coven comes for the star!",
        "What the coven called comes out of the dark.",
        "What the coven made comes for the star.",
        "Mephala's own join the fight.",
    ];
    CALLS[(f64::from(to_int32(w)).clamp(1.0, 4.0) - 1.0) as usize]
}
pub const AT_BREATH: &str = "The star's light steadies.";
pub const AT_LOW: &str = "The star is going dark!";
pub const AT_HELD: &str = "The star is held. Its thread burns away.";
pub const AT_HELD_HEART: &str = "The Heart-Star is held. Its thread burns away.";
pub const AT_LOST: &str = "The coven has taken the star.";
pub const AT_DAWN: &str = "Dawn. The coven pulls the last light home.";
/// The master's circle broken: hers or its.
pub fn at_circle_broken(her: bool) -> String {
    format!("{} circle is broken.", if her { "Her" } else { "Its" })
}

/// A star's name on its card.
pub fn card_name(heart: bool) -> &'static str {
    if heart {
        "Heart-Star"
    } else {
        "Fallen Star"
    }
}
pub fn card_near(town: &str) -> String {
    format!("Near {town}")
}
pub fn card_wave(w: &str, n: &str) -> String {
    format!("Wave {w} of {n}")
}
pub const CARD_WAITS: &str = "The coven waits";
pub const CARD_GATHERS: &str = "The coven gathers";
pub const CARD_BREATH: &str = "The coven draws breath";
pub const CARD_HELD: &str = "Held";
pub const CARD_LOST: &str = "Lost";
pub const CARD_LIGHT: &str = "Light";
pub const CARD_FALLING: &str = "Falling";
pub const CARD_WARDED: &str = "Warded";
pub const CARD_FELLED: &str = "Felled";
pub const CARD_LEGEND: &str = "Fallen star";
pub const CARD_TAKES: &str = "The coven takes it when this runs out";
/// Held by whom, on the card.
pub fn card_held_by(top: &Value, c: f64) -> String {
    let by = held_by(top, c);
    if by.is_empty() {
        CARD_HELD.into()
    } else {
        format!("Held by {by}")
    }
}
pub fn card_left(time: &str) -> String {
    format!("{time} left")
}
pub fn card_falls(time: &str) -> String {
    format!("Falls at {time}")
}
/// The master's bar title.
pub fn card_master(heart: bool) -> &'static str {
    if heart {
        "Heart of the Web"
    } else {
        "Master of the Fallen Star"
    }
}
/// How many of the circle stand.
pub fn card_circle(n: f64, her: bool) -> String {
    let whose = if her { "her" } else { "its" };
    format!("{} of {whose} circle {}", num_str(n), if n == 1.0 { "stands" } else { "stand" })
}
/// The defenders at the star.
pub fn card_defenders(n: f64) -> String {
    plural(n, "1 defender", "# defenders")
}
/// The Timers window's next fall.
pub fn card_comes(heart: bool) -> &'static str {
    if heart {
        "The Heart-Star falls"
    } else {
        "A star falls"
    }
}
pub fn card_rite(witches: &str) -> String {
    format!("{witches} are at their rite")
}
