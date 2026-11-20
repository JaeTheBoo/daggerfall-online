//! DFU's virtual 320x200 screen on the window, ported from `src/ui/native/nativePanel.js`: an integer scale (at least
//! 1) and a centred letterbox, so classic art stays crisp.

pub const NATIVE_W: f64 = 320.0;
pub const NATIVE_H: f64 = 200.0;
/// DFU's DaggerfallDefaultTextColor (243, 239, 44).
pub const DEFAULT_TEXT_COLOR: [f64; 4] = [243.0 / 255.0, 239.0 / 255.0, 44.0 / 255.0, 1.0];
/// DFU's DaggerfallDefaultShadowColor (93, 77, 12).
pub const DEFAULT_SHADOW_COLOR: [f64; 4] = [93.0 / 255.0, 77.0 / 255.0, 12.0 / 255.0, 1.0];

/// The mapping from virtual to window pixels: `window = o + virtual * s`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub s: f64,
    pub ox: f64,
    pub oy: f64,
}

/// `nativeMetrics(canvas)`.
pub fn native_metrics(width: f64, height: f64) -> Metrics {
    let s = (width / NATIVE_W).min(height / NATIVE_H).floor().max(1.0);
    Metrics { s, ox: ((width - NATIVE_W * s) / 2.0).floor(), oy: ((height - NATIVE_H * s) / 2.0).floor() }
}

/// `pointToNative`: a window point in virtual pixels, or `None` outside the 320x200 panel.
pub fn point_to_native(m: Metrics, px: f64, py: f64) -> Option<(f64, f64)> {
    let (x, y) = ((px - m.ox) / m.s, (py - m.oy) / m.s);
    (x >= 0.0 && y >= 0.0 && x < NATIVE_W && y < NATIVE_H).then_some((x, y))
}
