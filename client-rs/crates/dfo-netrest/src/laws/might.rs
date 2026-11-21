//! `src/net/mightLaw.js`: a kit's might on the wire. `mightOk` and `mightX` are dfo-events' (`elite::pay`); this adds the
//! two the mint and the judge use.
//!
//! Full paths of the JS this module ports: `src/net/mightLaw.js`.

use serde_json::Value;

pub use dfo_events::elite::pay::might_ok;

use crate::js::{jsmath, round};

/// `src/net/mightLaw.js` MIGHT_NONE: the gate's reference alone.
pub const MIGHT_NONE: f64 = 100.0;
/// `src/net/mightLaw.js` MIGHT_MOST: ten times the reference.
pub const MIGHT_MOST: f64 = 1000.0;

/// `src/net/mightLaw.js` `mightOf(pcts)`: per cents onto a blow, multiplied, as a whole might within its bounds.
pub fn might_of(pcts: &[f64]) -> f64 {
    let k = pcts.iter().fold(1.0, |k, p| k * (1.0 + jsmath::max(0.0, *p) / 100.0));
    jsmath::max(MIGHT_NONE, jsmath::min(MIGHT_MOST, round(MIGHT_NONE * k)))
}

/// `src/net/mightLaw.js` `mightSigned(kit)`: the kit's judged might, or None where none was judged.
pub fn might_signed(kit: &Value) -> Option<f64> {
    kit.as_f64().filter(|x| might_ok(*x))
}
