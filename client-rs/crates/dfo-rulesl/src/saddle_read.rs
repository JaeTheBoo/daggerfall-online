//! The saddle panel's read (src/scenes/saddleHost.js createSaddleHost `read` and `motion`): the upkeep's base saddle
//! (`upkeep.saddle(mode)`, `dfo_trades::upkeep::runtime::Upkeep::saddle`) with the ride's own - the horse's name, the
//! wagon's word, the eased pace, the gait, the load, the reach of the wagon and its cargo, the view. The panel's drawing
//! is dfo-ui-enhanced's (`play::saddle`); the presses go through `Upkeep::act` with the saddle's reach (`near` always:
//! the horse is under its rider).
//!
//! Generic over the upkeep's horse and wagon halves (`SaddleHorse`, `WagonCard`): the read only carries them.

pub use dfo_ui_enhanced::play::saddle::{saddle_pace, SADDLE_MODES, SADDLE_SPEED_TAU};

/// `motion`'s state: the eased pace (m/s), the gallop and the walk the motor took.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SaddleMotion {
    pub speed: f64,
    pub galloping: bool,
    pub walking: bool,
}

impl SaddleMotion {
    /// `motion(dt, metres, gallop, walk)`: a pause (no `dt`, or no metres) holds the pace.
    pub fn motion(&mut self, dt: f64, metres: f64, gallop: bool, walk: bool) {
        self.galloping = gallop;
        self.walking = walk;
        self.speed = saddle_pace(self.speed, dt, metres);
    }
    /// Out of the saddle: all still.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// What the host reads beside the upkeep: whether a runtime (the transport's) stands, its horse's name if it has one,
/// the active wagon's word (a cart's), the wagon's load and limit, whether the wagon is near (the upkeep's reach) and
/// its cargo may be opened, and whether the view may toggle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RideIn {
    pub runtime: bool,
    pub horse_name: Option<String>,
    pub wagon_word: Option<String>,
    pub wagon_kg: f64,
    pub wagon_limit: f64,
    pub wagon_near: bool,
    pub cargo_allowed: bool,
    pub can_view: bool,
}

/// The panel's read.
#[derive(Clone, Debug, PartialEq)]
pub struct SaddleRead<H, W> {
    pub mode: String,
    pub name: String,
    pub wagon_name: String,
    pub speed: f64,
    pub galloping: bool,
    pub walks: bool,
    pub horse: Option<H>,
    pub wagon: Option<W>,
    pub oats: f64,
    pub apples: f64,
    pub kits: f64,
    /// A cart's load (kg, limit) where it has a limit.
    pub load: Option<(f64, f64)>,
    pub near: bool,
    pub wagon_near: bool,
    /// A cart's cargo open to the rider (None astride).
    pub cargo: Option<bool>,
    pub view: bool,
    /// The transport's runtime stands.
    pub hcc: bool,
}

/// `read(mode)`: None out of the saddle's modes. `horse`, `wagon` and the supplies are `upkeep.saddle(mode)`'s.
pub fn saddle_read<H, W>(
    mode: &str,
    m: &SaddleMotion,
    ride: &RideIn,
    horse: Option<H>,
    wagon: Option<W>,
    supplies: [f64; 3],
) -> Option<SaddleRead<H, W>> {
    if !SADDLE_MODES.contains(&mode) {
        return None;
    }
    let cart = mode == "Cart";
    let limit = if cart { ride.wagon_limit } else { 0.0 };
    Some(SaddleRead {
        mode: mode.to_string(),
        name: ride.horse_name.clone().filter(|_| ride.runtime).unwrap_or_default(),
        wagon_name: ride.wagon_word.clone().filter(|_| cart).unwrap_or_default(),
        speed: m.speed,
        galloping: mode == "Horse" && m.galloping,
        walks: mode == "Horse" && m.walking,
        horse,
        wagon: if cart { wagon } else { None },
        oats: supplies[0],
        apples: supplies[1],
        kits: supplies[2],
        load: (cart && limit > 0.0).then_some((ride.wagon_kg, limit)),
        near: true,
        wagon_near: ride.wagon_near,
        cargo: (cart && ride.runtime).then_some(ride.cargo_allowed),
        view: ride.can_view,
        hcc: ride.runtime,
    })
}
