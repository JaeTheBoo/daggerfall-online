//! The captain's choice of load at the helm (src/scenes/naval/navalLoads.js): which guns the choice is for, the wheel's
//! step, the helm button's label and the line said. The choice goes to the server as a request
//! (`Intent::Ui` screen "helm", verb "load"); the deck's loads and what each shot does are the server's.

use dfo_intent::{Intent, UiAsk};
use dfo_sea::gunnery::battery_of;

/// The quiet the wheel keeps before it steps again (seconds), counted from its last notch.
pub const SHOT_WHEEL_S: f64 = 0.18;

/// The load groups, in the order a hull's first one with guns is found (src/systems/naval/navalGunnery.js LOAD_GROUPS).
pub const LOAD_GROUPS: [&str; 3] = ["broadside", "bow", "stern"];

/// src/systems/naval/shotKinds.js SHOT_ORDER: the loads the wheel steps through.
pub const SHOT_ORDER: [&str; 4] = ["round", "grape", "chain", "heated"];

/// A load's name (English; the text key is `naval.shot.<id>`).
pub fn shot_name(shot: &str) -> &'static str {
    match shot {
        "grape" => "Grapeshot",
        "chain" => "Chain shot",
        "heated" => "Heated shot",
        _ => "Round shot",
    }
}

/// A load group's name (the text key is `naval.shot.group.<id>`).
pub fn group_name(group: &str) -> &'static str {
    match group {
        "bow" => "Bow chasers",
        "stern" => "Stern guns",
        _ => "Broadsides",
    }
}

/// The load group a battery's side is in (`loadGroupOf`).
pub fn load_group_of(side: Option<&str>) -> Option<&'static str> {
    match side? {
        "starboard" | "port" => Some("broadside"),
        "bow" => Some("bow"),
        "stern" => Some("stern"),
        _ => None,
    }
}

/// A side of `group` with guns on `hull`, not barrels (`gunSideOf`).
pub fn gun_side_of(hull: i64, group: &str) -> Option<&'static str> {
    let sides: &[&'static str] = match group {
        "broadside" => &["starboard", "port"],
        "bow" => &["bow"],
        "stern" => &["stern"],
        _ => &[],
    };
    sides.iter().copied().find(|s| battery_of(hull, s).is_some_and(|b| b.0 != "barrel"))
}

/// The group the guns are laid with or the look bears on, else her first with guns; with its side (`groupAt`).
pub fn group_at(hull: i64, look_side: Option<&str>) -> Option<(&'static str, &'static str)> {
    let look = load_group_of(look_side).filter(|g| gun_side_of(hull, g).is_some());
    let group = look.or_else(|| LOAD_GROUPS.iter().copied().find(|g| gun_side_of(hull, g).is_some()))?;
    Some((group, gun_side_of(hull, group)?))
}

/// The load after `shot` the other way or this (`nextShot`): `dir` 1 on, -1 back.
pub fn next_shot(shot: &str, dir: i32) -> &'static str {
    let i = SHOT_ORDER.iter().position(|s| *s == shot).unwrap_or(0);
    let n = SHOT_ORDER.len();
    SHOT_ORDER[(i + if dir < 0 { n - 1 } else { 1 }) % n]
}

/// The helm's ask to step the load of the group at hand, and the line said ("Broadsides: Grapeshot - loading").
/// None with no guns to load.
pub fn cycle(hull: i64, look_side: Option<&str>, load_now: &str, dir: i32) -> Option<(Intent, String)> {
    let (group, side) = group_at(hull, look_side)?;
    let shot = next_shot(load_now, dir);
    let ask = Intent::Ui(UiAsk { screen: "helm".into(), verb: "load".into(), args: vec![side.into(), shot.into()] });
    Some((ask, format!("{}: {} - loading", group_name(group), shot_name(shot))))
}

/// The helm button's label ("Broadsides: Grapeshot"), or None with no guns to load.
pub fn label(hull: i64, look_side: Option<&str>, load_of: impl Fn(&str) -> String) -> Option<String> {
    let (group, side) = group_at(hull, look_side)?;
    Some(format!("{}: {}", group_name(group), shot_name(&load_of(side))))
}

/// The wheel while the guns are laid: one step a turn, after [`SHOT_WHEEL_S`] of quiet since its last notch.
#[derive(Clone, Copy, Debug)]
pub struct ShotWheel {
    at: f64,
}

impl Default for ShotWheel {
    fn default() -> Self {
        ShotWheel { at: f64::NEG_INFINITY }
    }
}

impl ShotWheel {
    /// A notch at `now` (seconds): `None` the wheel is not the guns' (the camera's zoom takes it); `Some(None)` the
    /// guns' and quiet too short to step; `Some(Some(dir))` step the load that way.
    pub fn notch(&mut self, now: f64, delta_y: f64, aiming: bool, at_helm: bool) -> Option<Option<i32>> {
        if !aiming || delta_y == 0.0 || delta_y.is_nan() || !at_helm {
            return None;
        }
        let quiet = now - self.at >= SHOT_WHEEL_S;
        self.at = now;
        Some(quiet.then_some(if delta_y > 0.0 { 1 } else { -1 }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_sides_by_hull() {
        // the Rowboat (0) carries no guns; the Galleon (4) broadsides, bow chasers and stern guns
        assert_eq!(group_at(0, Some("starboard")), None);
        assert_eq!(group_at(4, Some("port")), Some(("broadside", "starboard")));
        // gunSideOf from Node: the Galleon's stern carries barrels, none to load
        assert_eq!(gun_side_of(4, "bow"), Some("bow"));
        assert_eq!(gun_side_of(4, "stern"), None);
        assert_eq!(load_group_of(Some("bow")), Some("bow"));
        assert_eq!(load_group_of(None), None);
    }

    #[test]
    fn the_load_steps_round_and_says_so() {
        assert_eq!(next_shot("round", 1), "grape");
        assert_eq!(next_shot("round", -1), "heated");
        assert_eq!(next_shot("heated", 1), "round");
        let (ask, line) = cycle(4, Some("starboard"), "round", 1).unwrap();
        assert_eq!(line, "Broadsides: Grapeshot - loading");
        assert_eq!(
            ask,
            Intent::Ui(UiAsk {
                screen: "helm".into(),
                verb: "load".into(),
                args: vec!["starboard".into(), "grape".into()]
            })
        );
        assert_eq!(label(4, None, |_| "chain".into()).as_deref(), Some("Broadsides: Chain shot"));
    }

    #[test]
    fn the_wheel_steps_after_a_quiet() {
        let mut w = ShotWheel::default();
        assert_eq!(w.notch(1.0, 3.0, false, true), None);
        assert_eq!(w.notch(1.0, 3.0, true, true), Some(Some(1)));
        assert_eq!(w.notch(1.1, -3.0, true, true), Some(None));
        assert_eq!(w.notch(1.25, -3.0, true, true), Some(None));
        assert_eq!(w.notch(1.5, -3.0, true, true), Some(Some(-1)));
    }
}
