//! A picture made with the panel pass (`src/scenes/panelPicture.js`) and a ship's picture on the shipmaster's card
//! (`src/scenes/shipPortraits.js`).
//!
//! A furniture tile or a ship's card shows the thing itself: drawn once, small, by the panel pass into a box of the
//! frame under the window's card, then copied out. This holds the box, the studio light, the ship's camera and the
//! queue of asks; the draw and the copy are the renderer's (`Renderer::panel_frame` is not ported yet).
//!
//! Departure: the JS answers a promise of a blob URL. Here [`ShipPortraits::draw`] answers which asks to draw this
//! frame (with their box and camera) and which gave up; the caller keeps the pictures it made.

use dfo_render::camera::{look_at, mirror_projection_x, perspective, Mat4};

/// The ground a picture stands on: the decorator's preview's.
pub const PANEL_PICTURE_CLEAR: [f32; 4] = [0.055, 0.063, 0.075, 1.0];
/// Its key light, from above and in front. Nothing of the world's light is used, because a picture is kept for the
/// session and one drawn beside a lantern would stay red.
pub const PANEL_PICTURE_LIGHT: [f32; 3] = [0.0, 0.707, -0.707];
/// Its even ambient.
pub const PANEL_PICTURE_AMBIENT: f32 = 0.8;

/// A box in pixels: the frame's own for [`canvas_box_under`]'s answer, the page's (CSS) for its inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PxBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `canvasBoxUnder`: a box of the frame, in its own pixels, `w` by `h` (no larger than `under` holds), centred under
/// the element box `under`. `canvas` is the frame's size in its own pixels, `shown` where it stands on the page. None
/// when there is no room (under 16 pixels a side).
pub fn canvas_box_under(canvas: (f64, f64), shown: PxBox, under: PxBox, w: f64, h: f64) -> Option<PxBox> {
    if shown.w.is_nan() || shown.h.is_nan() || shown.w <= 0.0 || shown.h <= 0.0 {
        return None;
    }
    let sx = canvas.0 / shown.w;
    let sy = canvas.1 / shown.h;
    let k = 1f64.min((under.w * sx).floor() / w).min((under.h * sy).floor() / h);
    let pw = (w * k).floor();
    let ph = (h * k).floor();
    if pw.is_nan() || ph.is_nan() || pw < 16.0 || ph < 16.0 {
        return None;
    }
    Some(PxBox {
        x: js_round((under.x - shown.x + under.w / 2.0) * sx - pw / 2.0),
        y: js_round((under.y - shown.y + under.h / 2.0) * sy - ph / 2.0),
        w: pw,
        h: ph,
    })
}

/// `Math.round`: halves go up.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// The ship picture's size in frame pixels.
pub const SHIP_PORTRAIT_W: f64 = 480.0;
pub const SHIP_PORTRAIT_H: f64 = 240.0;
/// How many pictures one frame draws.
pub const SHIP_PORTRAITS_A_FRAME: usize = 1;
/// An ask the world cannot answer in this long gives none: the card keeps the ship's glyph.
pub const SHIP_PORTRAIT_WAIT_MS: f64 = 30_000.0;
/// How she is seen: turned from her length (radians) and from a little above.
pub const SHIP_PORTRAIT_TURN: f64 = 1.15;
pub const SHIP_PORTRAIT_LOOK_DOWN: f64 = 0.22;
const FOV: f64 = 30.0 * (std::f64::consts::PI / 180.0);

/// `shipPortraitCamera`: the projection and view her picture is drawn with, her box (`[x0, y0, z0, x1, y1, z1]`)
/// whole in the frame, seen off her quarter from above.
pub fn ship_portrait_camera(b: [f64; 6], aspect: f64) -> (Mat4, Mat4) {
    let c = [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0, (b[2] + b[5]) / 2.0];
    let d = ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2) + (b[5] - b[2]).powi(2)).sqrt() / 2.0;
    let rad = if d != 0.0 && !d.is_nan() { d } else { 1.0 };
    let dist = rad / (FOV / 2.0).sin();
    let flat = dist * SHIP_PORTRAIT_LOOK_DOWN.cos();
    let eye = [
        c[0] + flat * SHIP_PORTRAIT_TURN.sin(),
        c[1] + dist * SHIP_PORTRAIT_LOOK_DOWN.sin(),
        c[2] - flat * SHIP_PORTRAIT_TURN.cos(),
    ];
    let f = |v: [f64; 3]| [v[0] as f32, v[1] as f32, v[2] as f32];
    let near = 0.05f64.max(dist - rad * 1.5);
    let proj = mirror_projection_x(perspective(FOV as f32, aspect as f32, near as f32, (dist + rad * 1.5) as f32));
    (proj, look_at(f(eye), f(c), [0.0, 1.0, 0.0]))
}

/// One ask the frame drew: the hull, the frame's box to draw into and copy out, and the camera.
#[derive(Debug, Clone, PartialEq)]
pub struct PortraitDraw {
    pub hull: u32,
    pub rect: PxBox,
    pub proj: Mat4,
    pub view: Mat4,
}

#[derive(Debug, Clone, PartialEq)]
struct Ask {
    hull: u32,
    under: Option<PxBox>,
    asked: f64,
}

/// `createShipPortraits`' asks: each hull asked once for the session until it is drawn or given up.
#[derive(Debug, Default, Clone)]
pub struct ShipPortraits {
    asks: Vec<Ask>,
}

/// What one frame's turn answers.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PortraitTurn {
    pub drawn: Vec<PortraitDraw>,
    /// Hulls whose ask timed out: the card keeps her glyph, and the next window asks again.
    pub gave_up: Vec<u32>,
}

impl ShipPortraits {
    /// `picture(hull, where)`: a card asks for her picture under its box. An ask still waiting takes the newer box.
    pub fn picture(&mut self, hull: u32, under: Option<PxBox>, now_ms: f64) {
        match self.asks.iter_mut().find(|a| a.hull == hull) {
            Some(a) => a.under = under,
            None => self.asks.push(Ask { hull, under, asked: now_ms }),
        }
    }

    /// `draw()`: the frame's turn after the world's pass. `ship_box(hull)` is her box once every part has come.
    pub fn draw(
        &mut self,
        now_ms: f64,
        canvas: (f64, f64),
        shown: PxBox,
        mut ship_box: impl FnMut(u32) -> Option<[f64; 6]>,
    ) -> PortraitTurn {
        let mut out = PortraitTurn::default();
        let mut i = 0;
        while i < self.asks.len() && out.drawn.len() < SHIP_PORTRAITS_A_FRAME {
            let ask = &self.asks[i];
            if now_ms - ask.asked > SHIP_PORTRAIT_WAIT_MS {
                out.gave_up.push(self.asks.remove(i).hull);
                continue;
            }
            let rect = ask.under.and_then(|u| canvas_box_under(canvas, shown, u, SHIP_PORTRAIT_W, SHIP_PORTRAIT_H));
            let (Some(rect), Some(b)) = (rect, rect.and_then(|_| ship_box(ask.hull))) else {
                i += 1;
                continue;
            };
            let hull = self.asks.remove(i).hull;
            let (proj, view) = ship_portrait_camera(b, rect.w / rect.h);
            out.drawn.push(PortraitDraw { hull, rect, proj, view });
        }
        out
    }

    pub fn pending(&self) -> usize {
        self.asks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: PxBox = PxBox { x: 0.0, y: 0.0, w: 960.0, h: 540.0 };

    #[test]
    fn box_under_scales_and_centres() {
        // a 2x canvas: the 300x200 page box under it holds 600x400 pixels, so the 480x240 picture fits whole
        let b = canvas_box_under((1920.0, 1080.0), FULL, PxBox { x: 100.0, y: 50.0, w: 300.0, h: 200.0 }, 480.0, 240.0);
        assert_eq!(b, Some(PxBox { x: 260.0, y: 180.0, w: 480.0, h: 240.0 }));
        // a small box shrinks it, keeping the shape
        let s = canvas_box_under((960.0, 540.0), FULL, PxBox { x: 0.0, y: 0.0, w: 120.0, h: 100.0 }, 480.0, 240.0);
        assert_eq!(s, Some(PxBox { x: 0.0, y: 20.0, w: 120.0, h: 60.0 }));
        assert_eq!(
            canvas_box_under((960.0, 540.0), FULL, PxBox { x: 0.0, y: 0.0, w: 20.0, h: 5.0 }, 480.0, 240.0),
            None
        );
    }

    #[test]
    fn camera_sees_the_box_centre_ahead() {
        let (proj, view) = ship_portrait_camera([-2.0, 0.0, -10.0, 2.0, 6.0, 10.0], 2.0);
        // the centre (0, 3, 0) lies on the view's -z axis
        let c = [0.0f32, 3.0, 0.0];
        let vz = view[2] * c[0] + view[6] * c[1] + view[10] * c[2] + view[14];
        let vx = view[0] * c[0] + view[4] * c[1] + view[8] * c[2] + view[12];
        assert!(vz < 0.0 && vx.abs() < 1e-3);
        assert!(proj[0] < 0.0, "mirrored x");
    }

    #[test]
    fn one_a_frame_waits_for_the_ship_and_gives_up_late() {
        let mut p = ShipPortraits::default();
        let under = Some(PxBox { x: 0.0, y: 0.0, w: 480.0, h: 240.0 });
        p.picture(3, under, 0.0);
        p.picture(5, under, 0.0);
        p.picture(3, under, 10.0);
        assert_eq!(p.pending(), 2);
        let t = p.draw(100.0, (960.0, 540.0), FULL, |h| (h == 5).then_some([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]));
        assert_eq!(t.drawn.iter().map(|d| d.hull).collect::<Vec<_>>(), vec![5]);
        let t = p.draw(SHIP_PORTRAIT_WAIT_MS + 1.0, (960.0, 540.0), FULL, |_| None);
        assert_eq!(t.gave_up, vec![3]);
        assert_eq!(p.pending(), 0);
    }
}
