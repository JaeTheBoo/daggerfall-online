//! The pure rules of `src/player/travelPick.js` besides `groundHit` (which `dfo_society::party_ping` holds): the
//! pointer's canvas point and what a pick on the travel map names.

pub const TV_PICK_MAX: f64 = 6000.0;
pub const TV_PICK_STEP_MIN: f64 = 2.0;
pub const TV_PICK_STEP_SHARE: f64 = 0.004;
pub const TV_PICK_REFINE: f64 = 14.0;

/// `canvasPoint(clientX, clientY, rect)`: the pointer inside the canvas (`rect` = its left and top, None for 0).
pub fn canvas_point(client_x: f64, client_y: f64, rect: Option<(f64, f64)>) -> [f64; 2] {
    let (l, t) = rect.unwrap_or((0.0, 0.0));
    [client_x - l, client_y - t]
}

/// What a travel-map pick names.
#[derive(Clone, Debug, PartialEq)]
pub enum PickKind<P> {
    /// The march stayed in the air.
    None,
    /// It went on over unbuilt ground.
    Far,
    /// A place under the hit.
    Place(P),
    Water,
    Ground,
}

/// `classifyPick({ hit, place, water })`: `hit_point` whether the march met ground, `unbuilt` its word on a miss.
pub fn classify_pick<P>(hit_point: bool, unbuilt: bool, place: Option<P>, water: bool) -> PickKind<P> {
    if !hit_point {
        return if unbuilt { PickKind::Far } else { PickKind::None };
    }
    match place {
        Some(p) => PickKind::Place(p),
        None if water => PickKind::Water,
        None => PickKind::Ground,
    }
}
