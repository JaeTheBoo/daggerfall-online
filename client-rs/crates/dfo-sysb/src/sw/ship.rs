//! The ship as a way to travel (src/systems/ship.js, TransportManager's ship arm): whether the picker offers it, and
//! where a press goes. The host does the teleport and the fade; this answers where, what to remember, and how.

use dfo_economy::bank::{sailing_ship_coords, sails_ship, ShipHolder};

/// StreamingWorld.RepositionMethods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reposition {
    /// Back where the boarding was remembered.
    None,
    /// A random start marker of the ship's pixel.
    RandomStartMarker,
    /// Fast travel's own: a marker facing the travel's start.
    DirectionFromStartMarker,
}

/// A map pixel (world pixel coordinates: the ship's pixel is the Bay's own, from src/systems/banking.js SHIP_COORDS).
pub type Pixel = (f64, f64);

/// A boarding remembered: the pixel and the scene position (`{ mapPixel, pos, compensationFree }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Boarding {
    /// The map pixel the boarding was on.
    pub map_pixel: Pixel,
    /// The scene position, compensation-free when `compensation_free`.
    pub pos: [f64; 3],
    /// Written with the streamer's height compensation shed.
    pub compensation_free: bool,
}

/// `isShipAvailable({ canSail, ownsShip, ... })`: `answer` is the registered availability rule's word, if any
/// (setShipAvailable); with none, owning a ship is enough.
pub fn is_ship_available(can_sail: bool, owns_ship: bool, answer: Option<bool>) -> bool {
    can_sail && answer.unwrap_or(owns_ship)
}

/// `isOnShip(player, boardShipPosition, mapPixel)`: a remembered boarding and the player on the ship's own pixel.
pub fn is_on_ship(p: &ShipHolder, boarded: bool, map_pixel: Option<Pixel>) -> bool {
    let coords = sailing_ship_coords(p);
    boarded && coords.is_some() && map_pixel.is_some() && map_pixel == coords
}

/// `shipTransition`'s answer: where to go, how, what to restore and what to remember. The mode is always Foot.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipTransition {
    /// The map pixel to go to.
    pub go: Pixel,
    /// How the player is placed there.
    pub reposition: Reposition,
    /// On the ship already: the boarding to restore (then forgotten).
    pub restore: Option<Boarding>,
    /// Going aboard: the position to remember (the host's own, as it stands).
    pub remember_position: bool,
}

/// `shipTransition(player, { boardShipPosition, mapPixel, position })`: None when the player sails no ship.
pub fn ship_transition(p: &ShipHolder, board: Option<&Boarding>, map_pixel: Option<Pixel>) -> Option<ShipTransition> {
    let coords = sailing_ship_coords(p);
    if !sails_ship(p) {
        return None;
    }
    let coords = coords?;
    if let Some(b) = board.filter(|_| is_on_ship(p, true, map_pixel)) {
        return Some(ShipTransition {
            go: b.map_pixel,
            reposition: Reposition::None,
            restore: Some(b.clone()),
            remember_position: false,
        });
    }
    Some(ShipTransition {
        go: coords,
        reposition: Reposition::RandomStartMarker,
        restore: None,
        remember_position: true,
    })
}

/// `shipMemory(position, compensationY)`: the boarding's height with the streamer's compensation shed.
pub fn ship_memory(map_pixel: Pixel, pos: [f64; 3], compensation_y: f64) -> Boarding {
    Boarding { map_pixel, pos: [pos[0], pos[1] - compensation_y, pos[2]], compensation_free: true }
}

/// `shipRestorePos(restore, compensationY)`: the remembered spot in the current scene frame, or None for a memory
/// written raw (the host grounds that arrival).
pub fn ship_restore_pos(restore: Option<&Boarding>, compensation_y: f64) -> Option<[f64; 3]> {
    let r = restore.filter(|r| r.compensation_free)?;
    Some([r.pos[0], r.pos[1] + compensation_y, r.pos[2]])
}
