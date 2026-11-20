//! The staff pilot's bar, ported from `src/ui/staffPilotBar.js`: over the mini boss a staff member steers, the gate
//! boss bar with marks at half and a quarter of its health. The app names the boss (enemyDisplayName).

use dfo_ui_world::gate::BossBar;

/// Where the bar cuts its two marks.
pub const PILOT_BAR_MARKS: [f64; 2] = [0.5, 0.25];
/// `PILOT_BAR_TEXT.title`.
pub const PILOT_TITLE: &str = "Your mini boss";

/// `PILOT_BAR_TEXT.health`: the bar's health line (the app shows it where the bar takes a line).
pub fn pilot_health_line(hp: f64, max: f64) -> String {
    format!("Health {hp} / {max}")
}

/// `pilotBarModel`: the bar for the boss I steer, `None` once it is dead. Answers the bar and its health line.
pub fn pilot_bar_model(name: &str, health: f64, max_health: f64, dead: bool) -> Option<(BossBar, String)> {
    if dead {
        return None;
    }
    let max = max_health.round().max(1.0);
    let hp = health.round().max(0.0);
    let frac = (hp / max).clamp(0.0, 1.0);
    let bar = BossBar {
        name: name.into(),
        title: PILOT_TITLE.into(),
        frac,
        marks: PILOT_BAR_MARKS.to_vec(),
        spent: PILOT_BAR_MARKS.iter().map(|at| frac < *at).collect(),
        alpha: 1.0,
        low: frac > 0.0 && frac < 0.2,
        ..BossBar::default()
    };
    Some((bar, pilot_health_line(hp, max)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_are_spent_as_health_falls() {
        let (b, line) = pilot_bar_model("Ogre", 30.4, 100.0, false).unwrap();
        assert_eq!(b.spent, vec![true, false]);
        assert_eq!(line, "Health 30 / 100");
        assert!(pilot_bar_model("Ogre", 1.0, 1.0, true).is_none());
    }
}
