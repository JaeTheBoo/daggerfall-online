//! The fallen star's HUD (`src/ui/starfall`): the master's bar (`src/ui/starfall/starBar.js`, the gate bar's model in the star's
//! theme), the tracker plate (`src/ui/starfall/starTracker.js`) and the map's colours (`src/ui/starfall/starMapMark.js`). The words are
//! `STAR_CARD_TEXT` (`src/systems/starfall/starWords.js`). The star's state (its light, its coven, who holds it) is the
//! starfall client's: the caller hands the tracker's reading in [`StarTracker`].

use dfo_ui::native::{native_metrics, Metrics};
use dfo_ui::page::Tone;
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::card::{draw_card, CardLine};
use crate::superdungeon::{css, BossBar};

/// The star's violet, and the gold of a star held (`src/ui/starfall/starMapMark.js`).
pub const STAR_VIOLET_CSS: &str = "#b9a2ff";
pub const STAR_GOLD_CSS: &str = "#f0c96a";
/// `STAR_CIRCLE_AT` (`src/net/starfall/starfallLaw.js`).
pub const STAR_CIRCLE_AT: [f64; 2] = [2.0 / 3.0, 1.0 / 3.0];
/// A fallen master's bar stands this long, then fades over this long.
pub const STAR_BAR_FELL_HOLD_MS: f64 = 2500.0;
pub const STAR_BAR_FELL_FADE_MS: f64 = 800.0;

/// `STAR_CARD_TEXT`, the words the bar and the plate read.
pub mod star_text {
    pub fn name(heart: bool) -> &'static str {
        if heart {
            "Heart-Star"
        } else {
            "Fallen Star"
        }
    }
    pub fn near(town: &str) -> String {
        format!("Near {town}")
    }
    pub fn wave(w: u32, n: u32) -> String {
        format!("Wave {w} of {n}")
    }
    pub const WAITS: &str = "The coven waits";
    pub const GATHERS: &str = "The coven gathers";
    pub const BREATH: &str = "The coven draws breath";
    pub const HELD: &str = "Held";
    pub const LOST: &str = "Lost";
    pub const LIGHT: &str = "Light";
    pub const FALLING: &str = "Falling";
    pub fn left(time: &str) -> String {
        format!("{time} left")
    }
    pub fn falls(time: &str) -> String {
        format!("Falls at {time}")
    }
    pub fn master(heart: bool) -> &'static str {
        if heart {
            "Heart of the Web"
        } else {
            "Master of the Fallen Star"
        }
    }
    pub fn circle(n: u32, her: bool) -> String {
        format!("{n} of {} circle {}", if her { "her" } else { "its" }, if n == 1 { "stands" } else { "stand" })
    }
    pub const WARDED: &str = "Warded";
    pub const FELLED: &str = "Felled";
    pub fn defenders(n: u32) -> String {
        if n == 1 {
            "1 defender".into()
        } else {
            format!("{n} defenders")
        }
    }
    pub const LEGEND: &str = "Fallen star";
}

/// A master `b` as the bar reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StarMaster {
    pub name: String,
    pub heart: bool,
    pub hp: f64,
    pub max: f64,
    /// How many of its circle still stand.
    pub circle: u32,
    pub her: bool,
    pub defenders: u32,
    pub fell_at: Option<f64>,
}

/// `starBarModel(b, now)`.
pub fn star_bar_model(b: &StarMaster, now: f64) -> BossBar {
    let fell = b.fell_at.is_some();
    let frac = if fell {
        0.0
    } else if b.max > 0.0 {
        (b.hp / b.max).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let circle = if fell { 0 } else { b.circle };
    BossBar {
        ring: css(STAR_VIOLET_CSS),
        name: b.name.clone(),
        title: star_text::master(b.heart).into(),
        frac,
        marks: STAR_CIRCLE_AT.to_vec(),
        spent: STAR_CIRCLE_AT.iter().map(|at| frac < *at).collect(),
        warded: circle > 0,
        warded_text: Some(star_text::WARDED.into()),
        fallen: fell,
        fallen_text: star_text::FELLED.into(),
        callout: None,
        wrath: None,
        wrath_near: false,
        fighters: b.defenders,
        fighters_line: star_text::defenders(b.defenders),
        host: (circle > 0).then(|| star_text::circle(circle, b.her)),
        host_near: false,
        reckon_in: None,
        alpha: crate::superdungeon::fell_alpha(b.fell_at, now, STAR_BAR_FELL_HOLD_MS, STAR_BAR_FELL_FADE_MS),
        low: !fell && frac > 0.0 && frac < 0.2,
    }
}

/// The tracker's reading (`src/systems/starfall/starfallClient.js starTrackerModel`): `title, near, coven, phase, light, low, left, heart,
/// held`, the plate's parts in `STAR_TRACKER_KEYS` order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StarTracker {
    pub title: String,
    pub near: String,
    pub coven: String,
    pub phase: String,
    pub light: f64,
    pub low: bool,
    pub left: String,
    pub heart: bool,
    pub held: bool,
}

/// The plate's lines: title, near, coven, phase, the Light gauge, the time left; empty parts drop out.
pub fn star_tracker_lines(t: &StarTracker) -> Vec<CardLine> {
    let mut lines = vec![CardLine::new(&t.title, Tone::Title)];
    for (s, tone) in [(&t.near, Tone::Note), (&t.coven, Tone::Plain), (&t.phase, Tone::Plain)] {
        if !s.is_empty() {
            lines.push(CardLine::new(s, tone));
        }
    }
    lines.push(CardLine { text: star_text::LIGHT.into(), tone: Tone::Note, bar: Some(t.light.clamp(0.0, 1.0)) });
    if !t.left.is_empty() {
        lines.push(CardLine::new(&t.left, if t.low { Tone::Bad } else { Tone::Plain }));
    }
    lines
}

/// The plate at the top left, under the quest card's bottom `top` (virtual pixels). Answers the plate's box.
pub fn draw_star_tracker(out: &mut Quads, t: &StarTracker, top: f64, width: f64, height: f64, font: &Font) -> [f64; 4] {
    let m: Metrics = native_metrics(width, height);
    draw_card(out, m, font, 2.0, top, 100.0, &crate::superdungeon::wrap_card(font, star_tracker_lines(t), 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_masters_bar() {
        let b = StarMaster {
            name: "Vexis".into(),
            hp: 50.0,
            max: 100.0,
            circle: 2,
            her: true,
            defenders: 1,
            ..Default::default()
        };
        let bar = star_bar_model(&b, 0.0);
        assert_eq!(bar.spent, vec![true, false]);
        assert_eq!(bar.host.as_deref(), Some("2 of her circle stand"));
        assert_eq!(bar.fighters_line, "1 defender");
        assert!(bar.warded && !bar.low);
        let fell = star_bar_model(&StarMaster { fell_at: Some(0.0), ..b }, 2900.0);
        assert!(fell.fallen && fell.host.is_none() && fell.alpha == 0.5);
    }
}
