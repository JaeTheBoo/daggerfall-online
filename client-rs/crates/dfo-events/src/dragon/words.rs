//! The dragon's words (`src/systems/dragon/dragonWords.js`): its names, its fight's and sky's lines, its blows' names,
//! the bar's lines, the relay's refusals, and its hoard's and claim's lines.

use super::mount::DRAGON_MOUNT_ONLINE;
use crate::raid::util::fill;

/// `dragonName`: by look, 0 the brass, 1 the Aetherbright.
pub fn dragon_name(b: bool) -> &'static str {
    if b {
        "The Aetherbright Dragon"
    } else {
        "The Dwarven Dragon"
    }
}
/// `dragonTitle`.
pub fn dragon_title() -> &'static str {
    "Rourken Outrider"
}

/// Where it circles, by the compass's English ways (north for a way it does not know).
fn dragon_way(dir: &str) -> &'static str {
    match dir {
        "north-east" => "to the north-east",
        "east" => "to the east",
        "south-east" => "to the south-east",
        "south" => "to the south",
        "south-west" => "to the south-west",
        "west" => "to the west",
        "north-west" => "to the north-west",
        _ => "to the north",
    }
}
/// `DRAGON_WORDS.circles(dir, b)`.
pub fn dragon_circles(dir: &str, b: bool) -> String {
    let p = if b { "A blue dragon circles in the sky {way}." } else { "A dragon circles in the sky {way}." };
    fill(p, &[("way", dragon_way(dir).into())])
}
/// `DRAGON_WORDS`: the fight's lines; `fell` takes the dragon's name.
pub fn dragon_words(key: &str, name: &str) -> String {
    match key {
        "grounded" => "It crashes down! Strike it while it is on the ground.".into(),
        "aloft" => "It beats its wings and climbs back into the sky.".into(),
        "phase2" => "The dragon roars. Steam pours from its seams!".into(),
        "phase3" => "Its coil spins wild. Shrapnel falls from the sky!".into(),
        "fell" => fill("{name} falls from the sky!", &[("name", name.into())]),
        "gone" => "The dragon climbs away into the clouds.".into(),
        _ => String::new(),
    }
}
/// `DRAGON_BLOW_NAMES`, by the brain's keys.
pub fn dragon_blow_name(key: &str) -> &'static str {
    match key {
        "strafe" => "Strafing Run",
        "volley" => "Cannon Volley",
        "breath" => "Scalding Breath",
        "crash" => "Crash Landing",
        "claw" => "Claw Rake",
        "tail" => "Tail Sweep",
        "gust" => "Takeoff Gust",
        "vent" => "Overpressure",
        "rain" => "Shrapnel Rain",
        _ => "",
    }
}
/// `DRAGON_BAR_WORDS.aloft`.
pub const DRAGON_BAR_ALOFT: &str = "Aloft";
/// `DRAGON_BAR_WORDS.grounded(s)`.
pub fn dragon_bar_grounded(s: &str) -> String {
    fill("Grounded {s}s", &[("s", s.into())])
}
/// `DRAGON_BAR_WORDS.climbs(left)`.
pub fn dragon_bar_climbs(left: &str) -> String {
    fill("It climbs away in {left}", &[("left", left.into())])
}
/// `DRAGON_BAR_WORDS.fighters(n)`.
pub fn dragon_bar_fighters(n: f64) -> String {
    if n == 1.0 {
        "1 fighting it".into()
    } else {
        fill("{n} fighting it", &[("n", n.into())])
    }
}
/// `DRAGON_NO_TEXT`: the relay's refusals, code by code.
pub fn dragon_no_text(code: &str) -> &'static str {
    match code {
        "gone" => "The dragon is gone.",
        "far" => "Come closer to the dragon to fight it.",
        "full" => "Too many fight this dragon already.",
        "slain" => "The dragon is already slain.",
        "reload" => "Your game is out of date. Save, then reload or update the app to fight the dragon.",
        _ => "",
    }
}
/// `DRAGON_SPOILS_TEXT.granted(b)`.
pub fn dragon_spoils_granted(b: bool) -> String {
    fill("{name}'s hoard is yours. It is in your pack.", &[("name", dragon_name(b).into())])
}
pub const DRAGON_SPOILS_RECOVERED: &str = "A dragon's hoard is in your pack.";
/// `DRAGON_SPOILS_TEXT.kept(who)`.
pub fn dragon_spoils_kept(who: &str) -> String {
    if who.is_empty() {
        "The dragon's hoard waits for the one who fought it.".into()
    } else {
        fill("The dragon's hoard waits for {who}.", &[("who", who.into())])
    }
}
/// `DRAGON_CLAIM_TEXT.recorded(n)`.
pub fn dragon_claim_recorded(n: f64) -> String {
    fill("The dragon's fall is on your record. Dragons slain: {n}.", &[("n", n.into())])
}
pub const DRAGON_CLAIM_GUEST: &str =
    "This dragon is not on your record yet: only registered accounts keep one. Add a username this week and it counts.";
/// `DRAGON_CLAIM_TEXT.tamed()`.
pub fn dragon_claim_tamed() -> &'static str {
    if DRAGON_MOUNT_ONLINE {
        "Its core still turns. The Dwarven Dragon is yours."
    } else {
        "Its core still turns. The Dwarven Dragon is yours to ride after a later update."
    }
}
pub const DRAGON_CLAIM_BOUND: &str = "The Dwarven Dragon is yours. Ride it from the Transport window.";
