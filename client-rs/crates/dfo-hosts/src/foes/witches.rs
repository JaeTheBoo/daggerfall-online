//! The Wyrd's Hearth Offerings at a home's door, their display side (src/scenes/witchesHost.js): the offering's key, its
//! lantern's light and its words. What the bowl holds, a take and a fill are the festival service's (dfo-trades).

/// How often the player's town is asked for its offerings again (ms).
pub const OFFERING_REFRESH_MS: f64 = 60_000.0;
/// How near its door's middle the player stands to set an offering out (m).
pub const OFFERING_SET_REACH: f64 = 4.0;
/// The lantern's glow below the offering picture's top (m): 23 of 101 texels on a 1.7 m picture.
pub const OFFERING_LIGHT_DROP: f64 = 0.39;

/// offeringKey: an offering's target key, `witch:<mapId>:<buildingKey>`.
pub fn offering_key(map_id: f64, building_key: f64) -> String {
    format!("witch:{map_id}:{building_key}")
}

fn cakes(n: f64) -> String {
    if n == 1.0 {
        format!("{n} Soul Cake")
    } else {
        format!("{n} Soul Cakes")
    }
}

/// OFFERING_TEXT.whose: the offering's name over the door.
pub fn whose(owner: &str) -> String {
    format!("{owner}'s Hearth Offering")
}
/// OFFERING_TEXT's fixed words: the take, the fill and the take-in buttons, the set-out and the steal lines.
pub const TAKE: &str = "Take a Soul Cake";
pub const FILL: &str = "Fill";
pub const TAKE_IN: &str = "Take in";
pub const SET_OUT: &str = "You set out your Hearth Offering. Use Fill to put cakes in it.";
pub const STEAL: &str = "The Wyrd watch over offerings.";
/// OFFERING_TEXT.filled: what the bowl holds.
pub fn filled(n: f64) -> String {
    format!("The bowl holds {}.", cakes(n))
}
/// OFFERING_TEXT.tookIn: the offering taken in, with the cakes it gave back.
pub fn took_in(n: f64) -> String {
    if n > 0.0 {
        format!("You take in your offering. +{}", cakes(n))
    } else {
        "You take in your offering.".into()
    }
}
