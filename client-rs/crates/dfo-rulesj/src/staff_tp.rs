//! A staff line as the client reads it (src/scenes/staffTp.js): `/tp <x> <y>` a pixel of the world's grid (either sign),
//! `/glow` the client's own, everything else the staff commands' (dfo-powers `staff`); the help lines without the
//! Bay's bound; and the places `/tp <place>` searches, in the order it always read them.

use dfo_powers::staff::commands::{parse_staff_command, StaffCommand, STAFF_HELP_LINES};
use dfo_powers::staff::glow::{parse_glow_command, GlowCommand, GLOW_HELP_LINE};
use dfo_travel::world::{world_pixel_ok, BAY_THEATRE};
use std::collections::HashSet;

/// What a staff line is.
#[derive(Clone, Debug, PartialEq)]
pub enum StaffLine {
    /// `/tp <x> <y>` on the world's grid.
    Pixel {
        px: f64,
        py: f64,
    },
    Glow(GlowCommand),
    Staff(StaffCommand),
}

/// TP_XY: `/tp`, a space, a whole number, a space, a whole number (any case).
fn tp_xy(t: &str) -> Option<(&str, &str)> {
    let rest = t.get(..3).filter(|p| p.eq_ignore_ascii_case("/tp")).map(|_| &t[3..])?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let mut parts = rest.split_whitespace();
    let (a, b) = (parts.next()?, parts.next()?);
    let num = |s: &str| {
        let d = s.strip_prefix('-').unwrap_or(s);
        !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit())
    };
    (parts.next().is_none() && num(a) && num(b)).then_some((a, b))
}

/// parseStaffLine: what a staff line is, or none. `god` and `fly` the toggles' present state.
pub fn parse_staff_line(text: &str, god: bool, fly: bool) -> Option<StaffLine> {
    let Some((a, b)) = tp_xy(text.trim()) else {
        return match parse_glow_command(text) {
            Some(g) => Some(StaffLine::Glow(g)),
            None => parse_staff_command(text, god, fly).map(StaffLine::Staff),
        };
    };
    let (px, py) = (a.parse::<f64>().unwrap_or(f64::NAN), b.parse::<f64>().unwrap_or(f64::NAN));
    if !world_pixel_ok(px) || !world_pixel_ok(py) {
        return parse_staff_command("/tp", god, fly).map(StaffLine::Staff);
    }
    Some(StaffLine::Pixel { px, py })
}

/// staffHelpLines: the lines `/staff` shows, the pixel's without the Bay's bound, and `/glow`'s.
pub fn staff_help_lines() -> Vec<String> {
    let mut out: Vec<String> =
        STAFF_HELP_LINES.iter().map(|l| l.strip_suffix(" (x 0-999, y 0-499)").unwrap_or(l).to_string()).collect();
    out.push(GLOW_HELP_LINE.to_string());
    out
}

/// A place `/tp <place>` may reach.
#[derive(Clone, Debug, PartialEq)]
pub struct TpPlace {
    pub name: String,
    pub px: f64,
    pub py: f64,
}

/// staffTpPlaces: the location index's places (`(key "px,py", name)`), then TESA's stood places (`(name, bx, by)`) on no
/// indexed pixel, then the registry's places past the Bay (`(name, px, py, theatre)`) on a pixel neither holds.
pub fn staff_tp_places(
    index: &[(String, String)],
    stood: &[(String, i64, i64)],
    registry: &[(String, i64, i64, i64)],
) -> Vec<TpPlace> {
    // an index key's parts as Number reads a whole number's digits
    let num = |s: &str| if s.trim().is_empty() { 0.0 } else { s.trim().parse::<f64>().unwrap_or(f64::NAN) };
    let mut places: Vec<TpPlace> = index
        .iter()
        .map(|(k, name)| {
            let mut it = k.split(',');
            let px = it.next().map_or(f64::NAN, num);
            let py = it.next().map_or(f64::NAN, num);
            TpPlace { name: name.clone(), px, py }
        })
        .collect();
    let keys: HashSet<&str> = index.iter().map(|(k, _)| k.as_str()).collect();
    let mut held: HashSet<String> = keys.iter().map(|k| k.to_string()).collect();
    for (name, bx, by) in stood {
        let k = format!("{bx},{by}");
        if !keys.contains(k.as_str()) {
            places.push(TpPlace { name: name.clone(), px: *bx as f64, py: *by as f64 });
            held.insert(k);
        }
    }
    for (name, px, py, theatre) in registry {
        if *theatre != BAY_THEATRE && !held.contains(&format!("{px},{py}")) {
            places.push(TpPlace { name: name.clone(), px: *px as f64, py: *py as f64 });
        }
    }
    places
}
