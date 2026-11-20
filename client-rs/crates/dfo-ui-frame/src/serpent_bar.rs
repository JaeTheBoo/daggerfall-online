//! The sea serpent's boss bar model (`src/ui/serpentBar.js`): the shape the shared boss bar draws - its health share,
//! the phase marks at two thirds and one third, the attack it is winding up (or STUNNED, strike its head), the dive's
//! countdown, the ships fighting it, the coil to break, and the fade once it falls. The serpent's state is the sea's
//! (net/serpent, dfo-sea); the host hands its reading in as [`SerpentState`].

pub const SERPENT_RING_CSS: &str = "#8fe3cf";
pub const STUN_CSS: &str = "#fff2a6";
/// `SERPENT_PHASE_AT` (src/net/serpent/serpentBrain.js): the health shares a phase turns at.
pub const SERPENT_PHASE_AT: [f64; 2] = [0.66, 0.33];
pub const SOUND_WARN_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const SOUND_NEAR_MS: f64 = 60.0 * 1000.0;
pub const SERPENT_FELL_HOLD_MS: f64 = 1500.0;
pub const SERPENT_FELL_FADE_MS: f64 = 600.0;

/// `SERPENT_CALL_CSS`: an attack's colour by its key.
pub fn call_css(key: &str) -> &'static str {
    match key {
        "lash" => "#ff8a4c",
        "ram" => "#ff6a3c",
        "breach" => "#ff9c5a",
        "spit" => "#9cf06a",
        "coil" => "#c69cff",
        "roar" => "#ffb46a",
        "cry" => "#8fe3cf",
        "mael" => "#7fd4ff",
        _ => SERPENT_RING_CSS,
    }
}

/// `serpentClock(ms)`: `42s`, or `4m 07s`.
pub fn serpent_clock(ms: f64) -> String {
    let s = (if ms.is_finite() { ms } else { 0.0 } / 1000.0).ceil().max(0.0) as i64;
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m {:02}s", s / 60, s % 60)
    }
}

pub fn ships_line(n: i64) -> String {
    if n == 1 {
        "1 ship fighting it".into()
    } else {
        format!("{n} ships fighting it")
    }
}

pub fn coil_line(h: i64, m: i64, mine: bool) -> String {
    if mine {
        format!("Its coils hold YOUR ship - {h} / {m}")
    } else {
        format!("Break the coil - {h} / {m}")
    }
}

pub fn phase_line(n: i64, name: &str) -> String {
    let roman = match n {
        1 => "I".to_string(),
        2 => "II".into(),
        3 => "III".into(),
        _ => n.to_string(),
    };
    format!("{roman} - {name}")
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Attack {
    pub key: String,
    pub name: String,
    pub t: Option<f64>,
    pub aimed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coil {
    pub h: i64,
    pub m: i64,
    pub mine: bool,
}

/// The serpent as the sea reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SerpentState {
    pub name: String,
    pub title: String,
    pub hp: f64,
    pub max: f64,
    pub phase: i64,
    pub phase_name: String,
    /// When it fell (ms), if it has.
    pub fell_at: Option<f64>,
    pub gone: bool,
    pub stunned: bool,
    pub stun_left_ms: f64,
    pub atk: Option<Attack>,
    pub warded: bool,
    /// Ms until it dives, if a dive is coming.
    pub sound_in: Option<f64>,
    pub fighters: i64,
    pub coil: Option<Coil>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Callout {
    pub text: String,
    pub color: &'static str,
    pub t: Option<f64>,
    pub dagon: bool,
    pub moving: bool,
}

/// `serpentBarModel`'s answer: what the boss bar draws.
#[derive(Debug, Clone, PartialEq)]
pub struct SerpentBar {
    pub name: String,
    pub title: String,
    pub frac: f64,
    pub marks: [f64; 2],
    pub phase: i64,
    pub spent: [bool; 2],
    pub warded: bool,
    pub fallen: bool,
    pub callout: Option<Callout>,
    pub wrath: Option<String>,
    pub wrath_near: bool,
    pub fighters: i64,
    pub fighters_line: String,
    pub host: Option<String>,
    pub reckon_in: Option<String>,
    pub alpha: f64,
    pub low: bool,
}

/// `serpentBarModel(b, now)`.
pub fn serpent_bar_model(b: &SerpentState, now: f64) -> SerpentBar {
    let fell = b.fell_at.is_some();
    let frac = if fell {
        0.0
    } else if b.max > 0.0 {
        (b.hp / b.max).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let live = !fell && !b.gone;
    let callout = if live && b.stunned {
        Some(Callout {
            text: format!("Stunned. Strike its head! {}s", (b.stun_left_ms / 1000.0).ceil()),
            color: STUN_CSS,
            t: None,
            dagon: false,
            moving: false,
        })
    } else {
        b.atk.as_ref().filter(|_| live).map(|a| Callout {
            text: a.name.clone(),
            color: call_css(&a.key),
            t: a.t,
            dagon: a.key == "cry" || a.key == "mael",
            moving: a.aimed,
        })
    };
    let since = b.fell_at.map_or(0.0, |at| (now - at).max(0.0));
    let alpha = if b.gone {
        0.0
    } else if fell {
        (1.0 - (since - SERPENT_FELL_HOLD_MS) / SERPENT_FELL_FADE_MS).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let sound_in = b.sound_in.filter(|s| s.is_finite()).unwrap_or(f64::INFINITY);
    SerpentBar {
        name: b.name.clone(),
        title: b.title.clone(),
        frac,
        marks: SERPENT_PHASE_AT,
        phase: b.phase,
        spent: [b.phase > 1, b.phase > 2],
        warded: !fell && b.warded,
        fallen: fell,
        callout,
        wrath: (!fell && sound_in <= SOUND_WARN_MS).then(|| format!("It dives in {}", serpent_clock(sound_in))),
        wrath_near: !fell && sound_in <= SOUND_NEAR_MS,
        fighters: b.fighters,
        fighters_line: ships_line(b.fighters),
        host: (!fell).then(|| phase_line(b.phase, &b.phase_name)),
        reckon_in: b.coil.map(|c| coil_line(c.h, c.m, c.mine)),
        alpha: (alpha * 20.0).round() / 20.0,
        low: !fell && frac > 0.0 && frac < 0.2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_reads_the_serpent() {
        let mut b = SerpentState {
            name: "Old Coil".into(),
            hp: 10.0,
            max: 100.0,
            phase: 2,
            phase_name: "Wrath".into(),
            stunned: true,
            stun_left_ms: 2100.0,
            sound_in: Some(125_000.0),
            fighters: 1,
            ..Default::default()
        };
        let m = serpent_bar_model(&b, 0.0);
        assert_eq!(m.callout.unwrap().text, "Stunned. Strike its head! 3s");
        assert_eq!(m.wrath.as_deref(), Some("It dives in 2m 05s"));
        assert!(m.low && !m.wrath_near);
        assert_eq!(m.host.as_deref(), Some("II - Wrath"));
        assert_eq!(m.spent, [true, false]);
        assert_eq!(m.fighters_line, "1 ship fighting it");
        b.fell_at = Some(0.0);
        assert_eq!(serpent_bar_model(&b, 1800.0).alpha, 0.5);
        assert_eq!(serpent_clock(59_001.0), "1m 00s");
    }
}
