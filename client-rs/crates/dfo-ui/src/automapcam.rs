//! The automap's cameras and the player marker, so the chrome's buttons move the map: the town map's orthographic
//! camera (`src/ui/automap/automapCamera.js`'s exterior half and `ExteriorAutomapWindow.runVerb`), the dungeon map's
//! View2D camera (the same file's top-view arms), and the marker trio of `src/ui/exteriorAutomapWindow.js`
//! `_drawMap` (the circle, the dark stamp, the white arrow) with `src/ui/meshStamp.js`'s top-down silhouette.
//!
//! The renderer's quads have no rotation, so the arrow is rasterised already turned ([`stamp_image`]); the caller
//! uploads it when the angle moves. Departures: the dungeon's View3D (the JS 3D automap pass belongs to the renderer)
//! is not here, so the grid button and the field of view verbs leave the top view as it is.

use crate::automap::PlanView;
use crate::image::UiImage;
use crate::{clip_quad, Quad, Quads, TexId, FULL_UV};

/// ExteriorAutomap's speeds and zoom bounds.
pub const EXT_SCROLL_SPEED: f64 = 100.0;
pub const EXT_ROTATE_SPEED: f64 = 150.0;
pub const EXT_ZOOM_SPEED: f64 = 50.0;
pub const EXT_ZOOM_SPEED_MOUSE_WHEEL: f64 = 2.0;
pub const EXT_DRAG_SPEED: f64 = 0.00345;
pub const EXT_MAX_ZOOM: f64 = 25.0;
pub const EXT_MIN_ZOOM: f64 = 250.0;
pub const EXT_NUM_MAX_BLOCKS: f64 = 8.0;
/// The marker's tile frame and reference span (UpdatePlayerMarker).
pub const MARKER_TILE_SCALE: f64 = 819.2;
pub const MARKER_REF_SPAN: f64 = 512.0;
pub const MARKER_CIRCLE_UNITS: f64 = 12.0;
pub const MARKER_ARROW_SCALE: f64 = 2.5;
pub const MARKER_STAMP_SCALE: f64 = 4.0;
pub const MARKER_STAMP_BIAS: f64 = 0.8;
pub const MARKER_CIRCLE_RGBA: [f64; 4] = [0.75, 0.71, 0.71, 1.0];
pub const MARKER_STAMP_RGBA: [f64; 4] = [0.353, 0.086, 0.086, 1.0];
/// The stamp's raster edge.
pub const STAMP_PX: u32 = 128;

/// Automap's top-view speeds, its View2D lens and the default slice.
pub const SCROLL_SPEED: f64 = 50.0;
pub const MOVE_PIVOT_SPEED: f64 = 10.0;
pub const MOVE_UP_DOWN_SPEED: f64 = 25.0;
pub const ROTATE_SPEED: f64 = 150.0;
pub const ROTATE_CAMERA_SPEED: f64 = 50.0;
pub const FIELD_OF_VIEW_2D: f64 = 15.0;
pub const CAMERA_HEIGHT_VIEW_FROM_TOP: f64 = 150.0;
pub const DEFAULT_SLICING_BIAS_Y: f64 = 0.2;

/// `computeExteriorZoom`: the starting orthographic size, clamped.
pub fn compute_exterior_zoom(start_zoom_multiplier: f64) -> f64 {
    (start_zoom_multiplier * EXT_NUM_MAX_BLOCKS).clamp(EXT_MAX_ZOOM, EXT_MIN_ZOOM)
}

/// `playerMarkerLayoutPos`: the marker in the layout's frame (C#'s `%` keeps the sign, as Rust's does).
pub fn player_marker_layout_pos(tile_x: f64, tile_z: f64, custom_offset: Option<(f64, f64)>) -> (f64, f64) {
    let (ox, oz) = custom_offset.unwrap_or((0.0, 0.0));
    let f = |v: f64| (v % MARKER_TILE_SCALE) / MARKER_TILE_SCALE * MARKER_REF_SPAN - MARKER_REF_SPAN * 0.5;
    (f(tile_x) + ox, f(tile_z) + oz)
}

/// What a verb asks beyond moving the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapAct {
    None,
    /// The layout's view mode moves on (Original, Extra, All).
    NextViewMode,
    /// The dungeon's focus moves to the next beacon (the caller knows where it is).
    NextFocus,
    Exit,
}

/// The town map's camera: the layout point at the panel's centre, the yaw (DFU's euler-y) and the orthographic
/// half-height in layout pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExteriorCam {
    pub center: (f64, f64),
    pub yaw_deg: f64,
    pub ortho_size: f64,
}

impl ExteriorCam {
    /// The camera an opened map starts with: on the marker (OnPush's ActionFocusPlayerPosition).
    pub fn new(start_zoom_multiplier: f64, marker: (f64, f64)) -> Self {
        ExteriorCam { center: marker, yaw_deg: 0.0, ortho_size: compute_exterior_zoom(start_zoom_multiplier) }
    }

    /// `exteriorZoom`.
    pub fn zoom(&mut self, speed: f64) {
        self.ortho_size = (self.ortho_size + speed).clamp(EXT_MAX_ZOOM, EXT_MIN_ZOOM);
    }

    /// `exteriorRotateAroundPlayerPos`: the marker's screen place holds.
    pub fn rotate_around(&mut self, amount: f64, dt: f64, pivot: (f64, f64)) {
        let a = (amount * dt).to_radians();
        let (dx, dz) = (self.center.0 - pivot.0, self.center.1 - pivot.1);
        // a turn about -up by -a: x' = x cos a + z sin a, z' = -x sin a + z cos a
        self.center = (pivot.0 + dx * a.cos() + dz * a.sin(), pivot.1 - dx * a.sin() + dz * a.cos());
        self.yaw_deg += amount * dt;
    }

    /// `exteriorDragPan`: a left drag of `(dx, dy)` window pixels.
    pub fn drag_pan(&mut self, dx: f64, dy: f64) {
        let k = EXT_DRAG_SPEED * self.ortho_size;
        let y = self.yaw_deg.to_radians();
        let (right, up) = ((y.cos(), -y.sin()), (y.sin(), y.cos()));
        self.center.0 += right.0 * -k * dx + up.0 * k * dy;
        self.center.1 += right.1 * -k * dx + up.1 * k * dy;
    }

    /// `runVerb`: one EXTERIOR_ACTIONS verb over `dt` seconds. `marker` is the player's layout place, `layout` the
    /// layout picture's size (the border jumps), `reset_zoom` the default zoom multiplier.
    pub fn run_verb(&mut self, verb: &str, dt: f64, marker: (f64, f64), layout: (f64, f64), reset_zoom: f64) -> MapAct {
        let y = self.yaw_deg.to_radians();
        let (right, up) = ((y.cos(), -y.sin()), (y.sin(), y.cos()));
        let v = EXT_SCROLL_SPEED * dt;
        let (half_w, half_h) = (layout.0.trunc() * 0.5, layout.1.trunc() * 0.5);
        match verb {
            "ActionMoveForward" => self.center = (self.center.0 + up.0 * v, self.center.1 + up.1 * v),
            "ActionMoveBackward" => self.center = (self.center.0 - up.0 * v, self.center.1 - up.1 * v),
            "ActionMoveLeft" => self.center = (self.center.0 - right.0 * v, self.center.1 - right.1 * v),
            "ActionMoveRight" => self.center = (self.center.0 + right.0 * v, self.center.1 + right.1 * v),
            "ActionMoveToNorthLocationBorder" => self.center.1 = half_h,
            "ActionMoveToSouthLocationBorder" => self.center.1 = -half_h,
            "ActionMoveToWestLocationBorder" => self.center.0 = -half_w,
            "ActionMoveToEastLocationBorder" => self.center.0 = half_w,
            "ActionRotateLeft" => self.yaw_deg += EXT_ROTATE_SPEED * dt,
            "ActionRotateRight" => self.yaw_deg -= EXT_ROTATE_SPEED * dt,
            "ActionRotateAroundPlayerPosLeft" => self.rotate_around(EXT_ROTATE_SPEED, dt, marker),
            "ActionRotateAroundPlayerPosRight" => self.rotate_around(-EXT_ROTATE_SPEED, dt, marker),
            "ActionMoveUpstairs" => self.zoom(-EXT_ZOOM_SPEED * dt),
            "ActionMoveDownstairs" => self.zoom(EXT_ZOOM_SPEED * dt),
            "ActionApplyMaxZoom" => self.ortho_size = EXT_MAX_ZOOM,
            "ActionApplyMinZoom" => self.ortho_size = EXT_MIN_ZOOM,
            "ActionFocusPlayerPosition" => self.center = marker,
            "ActionResetView" => *self = ExteriorCam::new(reset_zoom, marker),
            "ActionSwitchToNextExteriorAutomapViewMode" => return MapAct::NextViewMode,
            "ActionExit" => return MapAct::Exit,
            _ => {}
        }
        MapAct::None
    }

    /// The wheel (ActionZoom by the wheel speed): up zooms in.
    pub fn wheel(&mut self, dir: f64) {
        self.zoom(if dir < 0.0 { -EXT_ZOOM_SPEED_MOUSE_WHEEL } else { EXT_ZOOM_SPEED_MOUSE_WHEEL });
    }

    /// The top view this camera shows on a panel `panel_h` window pixels tall.
    pub fn plan_view(&self, panel_h: f64) -> PlanView {
        PlanView {
            centre: self.center,
            scale: panel_h / (2.0 * self.ortho_size),
            yaw_deg: self.yaw_deg,
            slice_y: f64::INFINITY,
        }
    }
}

/// The dungeon map's View2D camera, straight down: its place over the map, the yaw of its up vector, the rotation
/// pivot and the slice bias. The view's scale is the 15-degree lens at the camera's height over the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DungeonCam {
    pub pos: [f64; 3],
    pub yaw_deg: f64,
    pub pivot: [f64; 3],
    pub slicing_bias_y: f64,
}

impl DungeonCam {
    /// `resetCameraTransformViewFromTop` over the player, the pivot on the player.
    pub fn new(player: [f64; 3]) -> Self {
        DungeonCam {
            pos: [player[0], player[1] + CAMERA_HEIGHT_VIEW_FROM_TOP, player[2]],
            yaw_deg: 0.0,
            pivot: player,
            slicing_bias_y: DEFAULT_SLICING_BIAS_Y,
        }
    }

    fn basis(&self) -> ((f64, f64), (f64, f64)) {
        let y = self.yaw_deg.to_radians();
        ((y.cos(), -y.sin()), (y.sin(), y.cos()))
    }

    /// `rotateAround` about +y by `deg` through `about`.
    fn turn(&mut self, about: [f64; 3], deg: f64) {
        let a = deg.to_radians();
        let (dx, dz) = (self.pos[0] - about[0], self.pos[2] - about[2]);
        self.pos[0] = about[0] + dx * a.cos() + dz * a.sin();
        self.pos[2] = about[2] - dx * a.sin() + dz * a.cos();
        self.yaw_deg += deg;
    }

    /// One DUNGEON_ACTIONS verb over `dt` seconds (the top-view arms of src/ui/automap/automapCamera.js).
    pub fn run_verb(&mut self, verb: &str, dt: f64, player: [f64; 3]) -> MapAct {
        let (right, up) = self.basis();
        let mv = |p: &mut [f64; 3], d: (f64, f64), s: f64| {
            p[0] += d.0 * s;
            p[2] += d.1 * s;
        };
        match verb {
            "ActionMoveForward" => mv(&mut self.pos, up, SCROLL_SPEED * dt),
            "ActionMoveBackward" => mv(&mut self.pos, up, -SCROLL_SPEED * dt),
            "ActionMoveLeft" => mv(&mut self.pos, right, -SCROLL_SPEED * dt),
            "ActionMoveRight" => mv(&mut self.pos, right, SCROLL_SPEED * dt),
            "ActionMoveRotationPivotAxisForward" => mv(&mut self.pivot, up, MOVE_PIVOT_SPEED * dt),
            "ActionMoveRotationPivotAxisBackward" => mv(&mut self.pivot, up, -MOVE_PIVOT_SPEED * dt),
            "ActionMoveRotationPivotAxisLeft" => mv(&mut self.pivot, right, -MOVE_PIVOT_SPEED * dt),
            "ActionMoveRotationPivotAxisRight" => mv(&mut self.pivot, right, MOVE_PIVOT_SPEED * dt),
            "ActionRotateLeft" => self.turn(self.pivot, ROTATE_SPEED * dt),
            "ActionRotateRight" => self.turn(self.pivot, -ROTATE_SPEED * dt),
            "ActionRotateCameraLeft" => self.turn(self.pos, -ROTATE_CAMERA_SPEED * dt),
            "ActionRotateCameraRight" => self.turn(self.pos, ROTATE_CAMERA_SPEED * dt),
            "ActionMoveUpstairs" => self.pos[1] += MOVE_UP_DOWN_SPEED * dt,
            "ActionMoveDownstairs" => self.pos[1] -= MOVE_UP_DOWN_SPEED * dt,
            "ActionIncreaseSliceLevel" => self.slicing_bias_y += MOVE_UP_DOWN_SPEED * dt,
            "ActionDecreaseSliceLevel" => self.slicing_bias_y -= MOVE_UP_DOWN_SPEED * dt,
            "ActionResetRotationPivotAxis" => self.pivot = player,
            "ActionResetView" => *self = DungeonCam::new(player),
            "ActionSwitchFocusToNextBeaconObject" => return MapAct::NextFocus,
            "ActionExit" => return MapAct::Exit,
            _ => {}
        }
        MapAct::None
    }

    /// The wheel in the top view: ActionZoomIn/Out along the lens, by the distance to the player.
    pub fn wheel(&mut self, dir: f64, player: [f64; 3]) {
        let d =
            ((self.pos[0] - player[0]).powi(2) + (self.pos[1] - player[1]).powi(2) + (self.pos[2] - player[2]).powi(2))
                .sqrt();
        // wheel up (dir < 0) is ActionZoomInWheel: the camera comes down toward the floor
        self.pos[1] += dir.signum() * 0.06 * d;
    }

    /// The top view on a panel `panel_h` window pixels tall: the lens's half-height at the player's floor.
    pub fn plan_view(&self, panel_h: f64, player: [f64; 3]) -> PlanView {
        let h = (self.pos[1] - player[1]).max(1.0);
        PlanView {
            centre: (self.pos[0], self.pos[2]),
            scale: panel_h / (2.0 * h * (FIELD_OF_VIEW_2D / 2.0).to_radians().tan()),
            yaw_deg: self.yaw_deg,
            slice_y: player[1] + self.slicing_bias_y,
        }
    }
}

impl PlanView {
    /// `toPanelScreen`: a world point on a panel of window rect `[x, y, w, h]`.
    pub fn to_screen(&self, rect: [f64; 4], x: f64, z: f64) -> (f64, f64) {
        let y = self.yaw_deg.to_radians();
        let (dx, dz) = (x - self.centre.0, z - self.centre.1);
        let (sx, sy) = (dx * y.cos() - dz * y.sin(), dx * y.sin() + dz * y.cos());
        (rect[0] + rect[2] / 2.0 + sx * self.scale, rect[1] + rect[3] / 2.0 - sy * self.scale)
    }
}

/// A rasterised silhouette and the world span its picture covers (`rasterizeTopDown`'s `width * worldPerPx`).
pub struct Stamp {
    pub image: UiImage,
    pub units: f64,
}

/// `rasterizeTopDown` turned by `rad` (the screen rotation the JS hands the quad, clockwise on screen): the XZ
/// triangles' silhouette in white on a `size` square, one pixel of pad, north up. The turn is about the picture's
/// centre and corners that leave it are cut, so the picture is drawn `units` across, as unturned.
pub fn stamp_image(tris: &[[(f64, f64); 3]], size: u32, rad: f64) -> Stamp {
    let w = size.max(1) as usize;
    let mut rgba = vec![0u8; w * w * 4];
    let (mut min_x, mut max_x, mut min_z, mut max_z) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(x, z) in tris.iter().flatten() {
        (min_x, max_x, min_z, max_z) = (min_x.min(x), max_x.max(x), min_z.min(z), max_z.max(z));
    }
    let span = (max_x - min_x).max(max_z - min_z);
    if tris.is_empty() || span.is_nan() || span <= 0.0 {
        return Stamp { image: UiImage { width: w as u32, height: w as u32, rgba }, units: 0.0 };
    }
    let k = (w as f64 - 2.0) / span;
    let (cx, cz) = ((min_x + max_x) / 2.0, (min_z + max_z) / 2.0);
    let (c, s) = (rad.cos(), rad.sin());
    let half = w as f64 / 2.0;
    // the turned picture's pixel centre back to the unturned one, then to the world
    let inside = |px: f64, py: f64| {
        let (dx, dy) = (px - half, py - half);
        let (ux, uy) = (dx * c + dy * s, -dx * s + dy * c);
        let (x, z) = (cx + ux / k, cz - uy / k);
        tris.iter().any(|t| {
            let e = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) * (z - a.1) - (b.1 - a.1) * (x - a.0);
            let (w0, w1, w2) = (e(t[0], t[1]), e(t[1], t[2]), e(t[2], t[0]));
            // edge-on from above: no silhouette; both windings count
            let flat = (t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[1].1 - t[0].1) * (t[2].0 - t[0].0) == 0.0;
            !flat && ((w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0) || (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0))
        })
    };
    for py in 0..w {
        for px in 0..w {
            if inside(px as f64 + 0.5, py as f64 + 0.5) {
                rgba[(py * w + px) * 4..(py * w + px) * 4 + 4].copy_from_slice(&[255; 4]);
            }
        }
    }
    Stamp { image: UiImage { width: w as u32, height: w as u32, rgba }, units: w as f64 / k }
}

/// `rasterizeDisc`: the circle's white disc.
pub fn disc_image(size: u32) -> UiImage {
    let w = size.max(1) as usize;
    let r = w as f64 / 2.0;
    let mut rgba = vec![0u8; w * w * 4];
    for y in 0..w {
        for x in 0..w {
            let (dx, dy) = (x as f64 + 0.5 - r, y as f64 + 0.5 - r);
            if dx * dx + dy * dy <= r * r {
                rgba[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&[255; 4]);
            }
        }
    }
    UiImage { width: w as u32, height: w as u32, rgba }
}

/// The marker's art: the disc, the turned stamp (from [`stamp_image`] at [`marker_rad`]) and its world span.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkerArt {
    pub disc: TexId,
    pub stamp: TexId,
    pub units: f64,
}

/// The arrow's screen angle: the player's yaw (radians, the port's forward is `(sin, cos)`) and the map's turn.
pub fn marker_rad(player_yaw: f64, view: &PlanView) -> f64 {
    player_yaw - view.yaw_deg.to_radians()
}

fn centred(tex: TexId, (x, y): (f64, f64), d: f64, color: [f64; 4]) -> Quad {
    Quad { tex: Some(tex), x: x - d / 2.0, y: y - d / 2.0, w: d, h: d, uv: FULL_UV, color }
}

/// The circle and the dark stamp, drawn before the layout (`_drawMap` steps 1 and 2), cut to the panel `rect`.
pub fn draw_marker_under(out: &mut Quads, rect: [f64; 4], view: &PlanView, at: (f64, f64), yaw: f64, art: MarkerArt) {
    let k = view.scale;
    let m = view.to_screen(rect, at.0, at.1);
    out.extend(clip_quad(centred(art.disc, m, MARKER_CIRCLE_UNITS * k, MARKER_CIRCLE_RGBA), rect));
    if art.units > 0.0 {
        let s = view.to_screen(rect, at.0 - yaw.sin() * MARKER_STAMP_BIAS, at.1 - yaw.cos() * MARKER_STAMP_BIAS);
        let q = centred(art.stamp, s, art.units * MARKER_STAMP_SCALE * k, MARKER_STAMP_RGBA);
        out.extend(clip_quad(q, rect));
    }
}

/// The white arrow over the layout (`_drawMap` step 4).
pub fn draw_marker_arrow(out: &mut Quads, rect: [f64; 4], view: &PlanView, at: (f64, f64), art: MarkerArt) {
    if art.units > 0.0 {
        let m = view.to_screen(rect, at.0, at.1);
        let q = centred(art.stamp, m, art.units * MARKER_ARROW_SCALE * view.scale, [1.0; 4]);
        out.extend(clip_quad(q, rect));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exterior_verbs_move_the_camera() {
        let mut c = ExteriorCam::new(4.0, (10.0, 20.0));
        assert_eq!(c.ortho_size, 32.0);
        // wheel up zooms in on both maps
        c.wheel(-1.0);
        assert!(c.ortho_size < 32.0);
        c.wheel(1.0);
        assert_eq!(c.ortho_size, 32.0);
        let mut d = DungeonCam::new([0.0, 0.0, 0.0]);
        let before = d.plan_view(200.0, [0.0; 3]).scale;
        d.wheel(-1.0, [0.0; 3]);
        assert!(d.plan_view(200.0, [0.0; 3]).scale > before);
        c.run_verb("ActionMoveForward", 0.1, (10.0, 20.0), (256.0, 256.0), 4.0);
        assert!((c.center.1 - 30.0).abs() < 1e-9);
        c.run_verb("ActionApplyMinZoom", 0.0, (0.0, 0.0), (256.0, 256.0), 4.0);
        assert_eq!(c.ortho_size, EXT_MIN_ZOOM);
        c.run_verb("ActionMoveToEastLocationBorder", 0.0, (0.0, 0.0), (257.0, 256.0), 4.0);
        assert_eq!(c.center.0, 128.5);
        // a turn about the marker holds the marker's screen place
        let mut c = ExteriorCam::new(4.0, (0.0, 0.0));
        let marker = (30.0, -12.0);
        let rect = [0.0, 0.0, 300.0, 200.0];
        let before = c.plan_view(200.0).to_screen(rect, marker.0, marker.1);
        c.run_verb("ActionRotateAroundPlayerPosLeft", 0.2, marker, (256.0, 256.0), 4.0);
        let after = c.plan_view(200.0).to_screen(rect, marker.0, marker.1);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9, "{before:?} {after:?}");
        assert_eq!(c.run_verb("ActionExit", 0.0, marker, (1.0, 1.0), 4.0), MapAct::Exit);
    }

    #[test]
    fn dungeon_rotation_about_the_pivot_holds_the_pivot() {
        let player = [5.0, 0.0, 5.0];
        let mut c = DungeonCam::new(player);
        c.run_verb("ActionMoveRight", 0.2, player);
        assert_eq!(c.pos, [15.0, 150.0, 5.0]);
        let rect = [0.0, 0.0, 300.0, 200.0];
        let before = c.plan_view(200.0, player).to_screen(rect, player[0], player[2]);
        c.run_verb("ActionRotateLeft", 0.3, player);
        let after = c.plan_view(200.0, player).to_screen(rect, player[0], player[2]);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
        c.run_verb("ActionMoveUpstairs", 1.0, player);
        assert!(c.plan_view(200.0, player).scale < DungeonCam::new(player).plan_view(200.0, player).scale);
        c.run_verb("ActionResetView", 0.0, player);
        assert_eq!(c, DungeonCam::new(player));
    }

    #[test]
    fn the_stamp_turns_with_the_angle() {
        // a narrow north-pointing wedge: its tip is at the top unturned and at the right turned a quarter clockwise
        let tri = [[(-1.0, -4.0), (1.0, -4.0), (0.0, 4.0)]];
        let lit = |s: &Stamp, x: usize, y: usize| s.image.rgba[(y * 32 + x) * 4 + 3] == 255;
        let up = stamp_image(&tri, 32, 0.0);
        assert!((up.units - 8.0 * 32.0 / 30.0).abs() < 1e-9);
        assert!(lit(&up, 16, 6) && !lit(&up, 25, 16));
        let right = stamp_image(&tri, 32, std::f64::consts::FRAC_PI_2);
        assert!(lit(&right, 25, 16) && !lit(&right, 16, 6));
        let d = disc_image(8);
        assert_eq!(d.rgba[(4 * 8 + 4) * 4 + 3], 255);
        assert_eq!(d.rgba[3], 0);
    }

    #[test]
    fn marker_layout_pos_keeps_the_sign() {
        assert_eq!(player_marker_layout_pos(409.6, 0.0, None), (0.0, -256.0));
        let (x, _) = player_marker_layout_pos(-409.6, 0.0, Some((8.0, 0.0)));
        assert!((x - (-512.0 + 8.0)).abs() < 1e-9);
    }
}
