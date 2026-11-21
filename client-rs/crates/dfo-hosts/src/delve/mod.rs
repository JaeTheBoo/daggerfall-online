//! Delve II's pieces seen and heard, the display side of `src/scenes/delve/`: the crystals a site stands (its sources,
//! its seals, the Vigil's relic), where its flames burn and its weights lie ([`props`], src/scenes/delve/delveProps.js), and the Litany's
//! plates and the sounds of a site ([`litany`], src/scenes/delve/delveLitany.js). Each reads a site's ledger as the room last sent it
//! ([`DelveLook`]); the ledger itself, the blows on a piece, the carries and the foes are the server's and the law's
//! (dfo-events::delve).

pub mod litany;
pub mod props;

/// A weight's state on the ledger (`wt[j]`): its `s` (src/net/delve/delveLaw.js WEIGHT), the plate it sits on and where it lies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeightLook {
    pub s: f64,
    pub p: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// The ledger fields the looks read (src/scenes/delve/delveOnline.js delveView's shape): the phase `p` (src/net/delve/delveLaw.js DP), the count `k`,
/// the pieces' health `hp` out of `hx`, the relic's light `lt`, the lit braziers' bits `lb`, the flame's state `fl` and
/// spot `fx`, the weights `wt`, the encounter clock `ec` with the show's start `sh`, the Litany's `order` and `next`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DelveLook {
    pub p: f64,
    pub k: f64,
    pub hp: Vec<f64>,
    pub hx: f64,
    pub lt: Option<f64>,
    pub lb: u32,
    /// None: the ledger names no flame state (a view always does; a bare ledger may not).
    pub fl: Option<f64>,
    pub fx: Option<[f64; 3]>,
    pub wt: Vec<WeightLook>,
    pub ec: f64,
    pub sh: f64,
    pub order: Vec<usize>,
    pub next: usize,
}

/// A DP phase's number by its name (src/net/delve/delveLaw.js DP).
pub(crate) fn dp(name: &str) -> f64 {
    dfo_events::delve::law::DP.iter().find(|(n, _)| *n == name).map_or(-1.0, |(_, v)| *v)
}
