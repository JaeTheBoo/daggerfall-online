//! src/world/water/kernelSea.js `kernelLine`: whether the sea holds the line between two native points, asked every
//! sixty-fourth of a pixel. The sea test itself (`createKernelSea`) samples the terrain kernel, which dfo-terrain
//! owns; it is handed in here as a closure.

use dfo_motor::jsmath::{ceil, hypot2, max};

/// Native units in a map pixel.
const NP: f64 = 32768.0;
/// How often (native units) a leg is asked of the sea: 12.8 m.
pub const KERNEL_SEA_STEP: f64 = NP / 64.0;
/// The pixels whose kernels the JS keeps at once.
pub const KERNEL_SEA_PIXELS: usize = 4096;

/// What a line answers: the sea holds it, or the first point it does not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KernelLine {
    Clear,
    Blocked { x: f64, z: f64 },
}

/// Asks `sea` along `a` to `b` every `KERNEL_SEA_STEP`; `skip_a`/`skip_b` leave an end unasked. No sea: clear.
pub fn kernel_line(
    a: (f64, f64),
    b: (f64, f64),
    sea: Option<&mut dyn FnMut(f64, f64) -> bool>,
    skip_a: bool,
    skip_b: bool,
) -> KernelLine {
    let Some(sea) = sea else { return KernelLine::Clear };
    let n = max(1.0, ceil(hypot2(b.0 - a.0, b.1 - a.1) / KERNEL_SEA_STEP));
    let mut i = if skip_a { 1.0 } else { 0.0 };
    let last = if skip_b { n - 1.0 } else { n };
    while i <= last {
        let x = a.0 + ((b.0 - a.0) * i) / n;
        let z = a.1 + ((b.1 - a.1) * i) / n;
        if !sea(x, z) {
            return KernelLine::Blocked { x, z };
        }
        i += 1.0;
    }
    KernelLine::Clear
}
