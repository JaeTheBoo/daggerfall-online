//! Retro mode's arithmetic (src/systems/retroMode.js): the world's texture and aspect for a mode, the pillarboxed
//! world viewport (DFU's SetRetroAspectViewport) and the UI's rectangle inside the pillars (`retroScreenRect`, DFU's
//! CustomScreenRect). The settings are read by the caller and handed in as the ints `getInt` returns (mode 0..2,
//! aspect 0..2); the retro pass that draws is the render thread's. dfo-ui-frame `hud_bits::UiScreen` lays the UI
//! out in the rectangle `retro_screen_rect` makes (its `rect` is `[x, y, w, h]`).

/// `RETRO_TARGETS`: the world's texture per mode (RetroTarget320x200, RetroTarget640x400).
pub fn retro_target_size(mode: i32, docked: bool) -> Option<[f64; 2]> {
    match (mode, docked) {
        (1, false) => Some([320.0, 200.0]),
        (2, false) => Some([640.0, 400.0]),
        // `RETRO_TARGETS_HUD`: the _HUD twins, for a docked large HUD
        (1, true) => Some([320.0, 154.0]),
        (2, true) => Some([640.0, 308.0]),
        _ => None,
    }
}

/// `retroWorldAspect`: the projection's aspect under retro mode (the texture's), or None when retro is off.
pub fn retro_world_aspect(mode: i32, docked: bool) -> Option<f64> {
    retro_target_size(mode, docked).map(|t| t[0] / t[1])
}

/// `Math.fround`.
fn fround(x: f64) -> f64 {
    f64::from(x as f32)
}

/// `retroPillarWidth`: SetRetroAspectViewport's pillar in whole screen pixels (C#'s float32 maths, hence the frounds).
pub fn retro_pillar_width(screen_w: f64, screen_h: f64, aspect: i32) -> f64 {
    let height_ratio = fround(fround(screen_h / 6.0) / 200.0);
    let classic = fround(320.0 * if aspect == 1 { 5.0 } else { 6.0 });
    let view_width = fround(classic * height_ratio).trunc();
    ((screen_w - view_width) / 2.0).trunc()
}

/// A rectangle as the JS returns it: `{ x, y, w, h }`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `retroAspectViewportRect`: the world's viewport in normalized bottom-left space; `hud_px` the docked bar's height
/// or 0. Not clamped: a window narrower than the target gives a negative pillar, as in DFU.
pub fn retro_aspect_viewport_rect(screen_w: f64, screen_h: f64, aspect: i32, hud_px: f64) -> Rect {
    let pillar = retro_pillar_width(screen_w, screen_h, aspect);
    let hud = if hud_px > 0.0 { fround(hud_px / screen_h) } else { 0.0 };
    let x = fround(pillar / screen_w);
    Rect { x, y: hud, w: fround(1.0 - x * 2.0), h: fround(1.0 - hud) }
}

/// `retroScreenRect`: the screen the UI lays out in while the pillarbox is up, in the pixels it is asked in. None
/// where retro mode (`mode`, RetroRenderingMode) or its aspect correction (`aspect`, RetroModeAspectCorrection) is
/// off, and where the window is narrower than the target.
pub fn retro_screen_rect(mode: i32, aspect: i32, screen_w: f64, screen_h: f64) -> Option<Rect> {
    let aspect = if mode != 0 { aspect } else { 0 };
    // `!(w > 0)`: NaN fails too
    if aspect == 0
        || screen_w.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || screen_h.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return None;
    }
    let pillar = retro_pillar_width(screen_w, screen_h, aspect);
    (pillar > 0.0).then_some(Rect { x: pillar, y: 0.0, w: screen_w - pillar * 2.0, h: screen_h })
}
