//! src/scenes/portHost.js's rules: the lighthouse stair's refusal and a port's folk's sex and look.

use dfo_society::lw_seed::text_seed;

/// `stairRefusal`: the lighthouse stair's refusal for `way` ("up" or down), or None.
pub fn stair_refusal(way: &str, walking: bool, on_foot: bool, sailing: bool, foes: bool) -> Option<&'static str> {
    const SHUT: &str = "The lightkeeper keeps the stair shut just now.";
    if !walking {
        return Some(SHUT);
    }
    if way != "up" {
        return None;
    }
    if !on_foot {
        return Some("No horse climbs a lighthouse stair. Go up on foot.");
    }
    if sailing {
        return Some(SHUT);
    }
    foes.then_some("The lightkeeper bars the door while enemies are about.")
}

/// `folkOf`: a port's person's sex ("female" or "male": a recruit 35% female, any other 15%) and look variant, from
/// the site's key, the role and its index.
pub fn folk_of(key: &str, role: &str, i: &str) -> (&'static str, u32) {
    let h = text_seed(&format!("{key}|{role}|{i}"));
    let female_share = if role == "recruit" { 0.35 } else { 0.15 };
    let sex = if f64::from((h >> 4) & 0xff) / 256.0 < female_share { "female" } else { "male" };
    (sex, (h >> 13) & 3)
}
