//! The page's word to its home that its character spent a stone on a portal (src/systems/portalSay.js). The home
//! spends it on its own copy and keeps where the portal leads; a home that was busy is asked again a few times. The
//! JS loop is a small state machine here: the host sends each ask and hands the answer back.

use dfo_travel::world::world_pixel_ok;
use serde_json::Value;

/// How many times a portal is told to a home that was busy.
pub const PORTAL_SAY_TRIES: u32 = 4;
/// The milliseconds between two asks.
pub const PORTAL_SAY_MS: f64 = 500.0;
/// What a home answers when it could not take the word yet.
pub const AGAIN: [&str; 2] = ["held", "busy"];

/// `leapPixelOk([x, y])`: a map pixel of the world.
pub fn leap_pixel_ok(x: f64, y: f64) -> bool {
    world_pixel_ok(x) && world_pixel_ok(y)
}

/// What to do after an answer.
#[derive(Clone, Debug, PartialEq)]
pub enum SayStep {
    /// Ask again after `PORTAL_SAY_MS`, carrying the save count `n` the home said.
    Again(Option<Value>),
    /// Stop: whether the home took it.
    Done(bool),
}

/// One portal being told: the tries left and the count the next ask carries.
#[derive(Clone, Debug, PartialEq)]
pub struct PortalSay {
    /// The pixel the portal opens to.
    pub to: [f64; 2],
    tried: u32,
    tries: u32,
    /// The save count the next ask carries (None on the first).
    pub n: Option<Value>,
}

impl PortalSay {
    /// `portalSaid(pixel, { tries })`'s start: None when there is no home or the pixel is no world pixel.
    pub fn start(has_home: bool, x: f64, y: f64, tries: u32) -> Option<Self> {
        (has_home && leap_pixel_ok(x, y)).then_some(PortalSay { to: [x, y], tried: 0, tries, n: None })
    }
    /// The home's answer `r` to the last ask (None for none); `same_home` false when the home changed meanwhile.
    pub fn answer(&mut self, r: Option<&Value>, same_home: bool) -> SayStep {
        self.tried += 1;
        if r.and_then(|r| r.get("ok")) == Some(&Value::Bool(true)) {
            return SayStep::Done(true);
        }
        let why = r.and_then(|r| r.get("why")).and_then(Value::as_str);
        if !why.is_some_and(|w| AGAIN.contains(&w)) || self.tried >= self.tries || !same_home {
            return SayStep::Done(false);
        }
        self.n = r.and_then(|r| r.get("n")).cloned();
        SayStep::Again(self.n.clone())
    }
}
