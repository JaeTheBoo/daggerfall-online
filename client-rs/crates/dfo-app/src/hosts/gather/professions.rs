//! The professions host (src/scenes/professionsHost.js `createProfessionsHost`): the gathering host's frame and keys as
//! the page hands them (the eye and its view, the feet, the keys the act reads, the world live under the player), and
//! the stations' words the professions pages say on the book's answer. The stations' acts, their fees and the Stores
//! are the account service's; a fee shown is the one the station says, never decided here.

use dfo_intent::Intent;

use super::haul::label;
use super::{GatherFrame, GatherInput};

pub const UNPORTED: &[(&str, &str)] = &[
    ("professions", "src/systems/smithItems.js:craftedText / mintPieces (a craft's made pieces: the pack's mint)"),
    ("professions", "src/net/chainLaw.js:refinedText / chainStopText (a craft's chain of works said)"),
    ("professions", "src/ui/craftXpWords.js:craftXpText (a craft's XP line)"),
    ("professions", "src/scenes/stationFeeHost.js:createStationFees (a station's fee through the home)"),
    ("professions", "src/systems/cookItems.js:shareFeastWith (a feast shared with the party: the relay's)"),
    ("professions", "src/ui/pickupFeed.js:showHaul's lode row (dfo-ui-social's feed draws no Motherlode row)"),
];

/// The view in degrees (yaw, pitch) of a look's direction, as professionsHost.js's `view()` says the camera's: the
/// yaw `atan2(x, z)`, the pitch over the ground's run - the bearing `aimAt` measures a node by.
pub fn view_of(fwd: [f64; 3]) -> (f64, f64) {
    (fwd[0].atan2(fwd[2]).to_degrees(), fwd[1].atan2(fwd[0].hypot(fwd[2])).to_degrees())
}

/// The gathering frame for a camera: `eye` its place, `fwd` its look, `feet` the walker's, `live` the world live under
/// the player (walking, no window, no death screen, no travel view).
pub fn frame_of(dt: f64, clocks: (f64, f64), eye: [f64; 3], fwd: [f64; 3], feet: [f64; 3], live: bool) -> GatherFrame {
    GatherFrame { dt, now_ms: clocks.0, wall_ms: clocks.1, eye, fwd, view: view_of(fwd), feet, live }
}

/// The keys the act reads from this frame's intents: E pressed, a strike (the swing's or the activation's press).
// shortcut: the client's input keeps Interact as a press, not a hold, so `held` is false and the steady hand, the net's
// wind and the knife's trace need the tool's Use; read the held key once dfo-app's Input keeps it.
pub fn input_of(intents: &[Intent]) -> GatherInput {
    let has = |i: &Intent| intents.iter().any(|x| x == i);
    GatherInput { held: false, attack: has(&Intent::Attack), choice: false, press: has(&Intent::Interact) }
}

/// A put-in's answer (`deposit`'s line): "3 Iron Ore put in the Stores."
pub fn deposit_text(material: &str, qty: f64, cc: bool) -> String {
    format!("{} {} put in the Stores.", dfo_travel::js::num_str(qty), label(material, qty, cc))
}

/// The counter a stocked material is bought at (`stock`'s `who`).
pub fn counter_who(counter: Option<&str>) -> &'static str {
    match counter {
        Some("furnisher") => "furnisher",
        Some("weavers") => "Weavers",
        Some("apothecaries") => "Apothecaries",
        _ => "smith",
    }
}

/// A stock's answer (`stock`'s line): what was bought, from whom, for how much silver.
pub fn stock_text(material: &str, qty: f64, marks: f64, counter: Option<&str>, cc: bool) -> String {
    let n = dfo_travel::js::num_str;
    format!("Bought {} {} from the {} for {} silver.", n(qty), label(material, qty, cc), counter_who(counter), n(marks))
}

/// A station not stood at (`craft`'s refusal): "You are not at an anvil."
pub fn not_at_text(a: &str) -> String {
    format!("You are not at {a}.")
}

/// A station's fee the purse cannot meet: "The smith asks 5 gold for the use of the anvil."
pub fn fee_text(who: &str, fee: f64, noun: &str) -> String {
    format!("The {who} asks {} gold for the use of the {noun}.", dfo_travel::js::num_str(fee))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_and_the_look_are_the_pages() {
        let i = input_of(&[Intent::Interact]);
        assert!(i.press && !i.attack && !i.held);
        let f = frame_of(0.05, (0.0, 0.0), [0.0; 3], [0.0, 0.0, 1.0], [0.0; 3], true);
        assert_eq!((f.fwd, f.view), ([0.0, 0.0, 1.0], (0.0, 0.0)));
        assert_eq!(fee_text("smith", 5.0, "anvil"), "The smith asks 5 gold for the use of the anvil.");
        assert_eq!(counter_who(Some("weavers")), "Weavers");
    }
}
