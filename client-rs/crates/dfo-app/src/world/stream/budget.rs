//! src/systems/buildBreather.js frameFitBudget: how much of a frame the stream's build may take. The JS breathes inside
//! a pixel's build (an await between models); here a pixel builds whole, so the slice decides how many pixels start
//! in a frame, and the first always does (the stream never stalls).

/// BUILD_SLICE_MS: milliseconds of build work a frame lends.
pub const BUILD_SLICE_MS: f64 = 6.0;
/// BUILD_SLICE_FLOOR_MS: the least a slice lends while the frame is heavy.
pub const BUILD_SLICE_FLOOR_MS: f64 = 3.0;
/// BUILD_SLICE_MARGIN_MS: what a frame keeps for itself past its own work.
pub const BUILD_SLICE_MARGIN_MS: f64 = 2.5;
/// BUILD_STREAM_AGE_MS: a stream that has been at it this long gets the whole slice again.
pub const BUILD_STREAM_AGE_MS: f64 = 2000.0;
/// BUILD_OVERWORLD_FRAME_MS: the frame a slice is sized against while the Overworld is up.
pub const BUILD_OVERWORLD_FRAME_MS: f64 = 1000.0 / 30.0;
/// BUILD_SLICE_OVERWORLD_MS: the most an Overworld slice lends.
pub const BUILD_SLICE_OVERWORLD_MS: f64 = 20.0;

/// One frame as the slice reads it: its interval and its own work so far (ms), how long the stream has been owed
/// pixels, whether something waits on the build, and whether the Overworld is up.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameFit {
    pub interval_ms: f64,
    pub busy_ms: f64,
    pub streaming_ms: f64,
    pub awaited: bool,
    pub overworld: bool,
}

/// frameFitBudget: this slice's milliseconds.
pub fn frame_fit_budget(f: FrameFit) -> f64 {
    if f.overworld {
        let left = BUILD_OVERWORLD_FRAME_MS - f.busy_ms - BUILD_SLICE_MARGIN_MS;
        return if left.is_nan() { BUILD_SLICE_MS } else { BUILD_SLICE_MS.max(BUILD_SLICE_OVERWORLD_MS.min(left)) };
    }
    if f.awaited || f.streaming_ms > BUILD_STREAM_AGE_MS {
        return BUILD_SLICE_MS;
    }
    let left = f.interval_ms - f.busy_ms - BUILD_SLICE_MARGIN_MS;
    // A NaN in is the old slice out, never a stall.
    if left.is_nan() {
        return BUILD_SLICE_MS;
    }
    BUILD_SLICE_FLOOR_MS.max(BUILD_SLICE_MS.min(left))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slice_is_what_the_frame_left_between_its_floor_and_its_whole() {
        let at = |interval_ms, busy_ms| frame_fit_budget(FrameFit { interval_ms, busy_ms, ..Default::default() });
        assert_eq!(at(16.7, 2.0), BUILD_SLICE_MS, "a light frame lends the whole slice");
        assert!((at(16.7, 10.0) - 4.2).abs() < 1e-9, "a heavier one what it left");
        assert_eq!(at(16.7, 16.0), BUILD_SLICE_FLOOR_MS, "a heavy one its floor");
        assert_eq!(at(f64::NAN, 1.0), BUILD_SLICE_MS, "a NaN never stalls");
        let old = FrameFit { interval_ms: 6.9, busy_ms: 6.0, streaming_ms: 2500.0, ..Default::default() };
        assert_eq!(frame_fit_budget(old), BUILD_SLICE_MS, "an old stream gets the whole slice again");
        let waited = FrameFit { awaited: true, ..old };
        assert_eq!(frame_fit_budget(FrameFit { streaming_ms: 0.0, ..waited }), BUILD_SLICE_MS);
        let ow = |busy_ms| frame_fit_budget(FrameFit { busy_ms, overworld: true, ..Default::default() });
        assert_eq!(ow(2.0), BUILD_SLICE_OVERWORLD_MS);
        assert_eq!(ow(30.0), BUILD_SLICE_MS, "never less than the ordinary slice");
    }
}
