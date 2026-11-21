//! The travel view (the Overworld), as src/scenes/travelView.js `createTravelView` runs it: its four states (off,
//! rising, up, falling), the camera it hands the frame (src/player/travelCamera.js, ported in dfo-motor), the input it
//! takes while it is up (a drag orbits, the wheel zooms, the look keys turn it, the pause key brings it down) and its
//! readout's frame: the place plates of src/scenes/travelViewMarks.js `travelViewMarks` (the known places on the
//! grid's pixels, src/scenes/world.js `travelViewPlaces`), projected through the frame's own camera.
//!
//! Departures, named: the view has no heartbeat (the client's loop owns the frame, and a door or a window cuts the
//! view in the frame); the traveller's body is not held in third person (this client has no third-person hold).
//!
//! shortcut: the plates are the near places, bands and raiders only - no far places, dungeons, peers, quests or waypoints - and a
//! plate stands over its pixel's middle, not its town's rect (`tvPlaceRect`). A click on the view picks no journey
//! (this client has no Travel Options journeys). Upgrade as those systems reach the client.

use std::collections::HashSet;
use std::path::Path;

use dfo_motor::camera::travel as tv;
use dfo_render::Camera;
use dfo_terrain::TERRAIN_SIZE;
use dfo_ui_world::travel::view::{Mark, Projected, ViewFrame};

use crate::map_places::MapPlaces;

/// A press that moves further than this (px) before it lifts is a drag (the orbit), not a click.
pub const TV_CLICK_SLOP: f64 = 6.0;
/// The look keys' orbit and tilt, radians a second.
pub const TV_KEY_ORBIT_RATE: f64 = 1.6;
pub const TV_KEY_TILT_RATE: f64 = 0.9;
/// world.js TV_PLACE_LIFT: a plate floats this far over its town, m.
pub const TV_PLACE_LIFT: f64 = 24.0;
/// The keys the view turns instead of the traveller: TurnLeft, TurnRight, LookUp, LookDown.
pub const TV_LOOK_ACTIONS: [&str; 4] = ["TurnLeft", "TurnRight", "LookUp", "LookDown"];
/// TV_WORLD_ACTIONS: the world's two presses, never made from under the view.
pub const TV_WORLD_ACTIONS: [&str; 2] = ["ActivateCenterObject", "SwingWeapon"];

/// TRAVEL_VIEW_TEXT's refusals.
pub const TV_INDOORS: &str = "You can only survey the land from the open air.";
pub const TV_ENEMIES: &str = "You cannot survey the land with enemies nearby.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TvState {
    #[default]
    Off,
    Rising,
    Up,
    Falling,
}

/// The frame's camera while the view stands: the eye and look to draw from, and the blend (0 the head, 1 the sky).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TvFrame {
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub blend: f64,
}

#[derive(Default)]
pub struct TravelView {
    pub state: TvState,
    pub blend: f64,
    camera: Option<tv::TravelCamera>,
    /// The look keys held, in TV_LOOK_ACTIONS' order.
    look: [bool; 4],
    /// The left press: where it went down, where it is now, and whether it became a drag.
    press: Option<([f64; 2], [f64; 2], bool)>,
    last_heading: Option<f64>,
    /// The places' host, read on the first rise.
    places: Option<MapPlaces>,
    /// The plates, by the pixel, origin and reach they were made for.
    plates: Option<(PlatesKey, Vec<Plate>)>,
    /// The bands and the raiders about the traveller (tv_wild.rs).
    pub wild: crate::hosts::tv_wild::TvWild,
}

/// A plate: its key, its name and its scene point.
pub type Plate = (String, String, [f64; 3]);
type PlatesKey = ((i32, i32), (i32, i32), i32);

impl TravelView {
    pub fn active(&self) -> bool {
        self.state != TvState::Off
    }

    /// `enter`: up from the traveller's feet and heading; `refusal` is the host's `allowed`/`danger` answer. Answers
    /// the words said when the view will not rise.
    pub fn enter(&mut self, feet: [f64; 3], yaw: f64, refusal: Option<&'static str>) -> Option<&'static str> {
        if matches!(self.state, TvState::Up | TvState::Rising) {
            return None;
        }
        if refusal.is_some() {
            return refusal;
        }
        if self.state == TvState::Off {
            self.camera = Some(tv::initial_camera(feet, yaw));
        }
        self.state = TvState::Rising;
        None
    }

    /// `exit`: `cut` drops straight to off (a door, a window, a death); otherwise the camera falls back to the head.
    pub fn exit(&mut self, cut: bool) {
        match (self.state, cut) {
            (TvState::Off, _) => {}
            (_, true) => self.finish(),
            _ => self.state = TvState::Falling,
        }
    }

    /// The TravelView action: up, or down from a view rising or up.
    pub fn toggle(&mut self, feet: [f64; 3], yaw: f64, refusal: Option<&'static str>) -> Option<&'static str> {
        if matches!(self.state, TvState::Up | TvState::Rising) {
            self.exit(false);
            None
        } else {
            self.enter(feet, yaw, refusal)
        }
    }

    fn finish(&mut self) {
        let places = self.places.take();
        *self = TravelView { places, ..TravelView::default() };
    }

    /// A key's bound actions while the view stands (`onKey`): true when the view took it. The pause key brings it
    /// down, the look keys turn it, the world's presses are swallowed; the rest are the host's.
    pub fn key(&mut self, actions: &[&str], down: bool) -> bool {
        if !self.active() {
            return false;
        }
        if actions.contains(&"Escape") {
            if down {
                self.exit(false);
            }
            return true;
        }
        if actions.iter().any(|a| TV_WORLD_ACTIONS.contains(a)) {
            return true;
        }
        let mut took = false;
        for (i, a) in TV_LOOK_ACTIONS.iter().enumerate() {
            if actions.contains(a) {
                self.look[i] = down;
                took = true;
            }
        }
        took
    }

    /// The wheel's notches (positive: in), under the deck over the traveller.
    pub fn zoom(&mut self, notches: f64, cloud_base: Option<f64>) {
        if let Some(c) = self.camera.as_mut().filter(|_| notches != 0.0) {
            c.height_target = tv::zoom_target(c.height_target, notches, tv::ceiling_for(cloud_base));
        }
    }

    /// The left button at window `(x, y)`, down or up. Answers a click's point (a press that never dragged) on the up.
    pub fn button(&mut self, down: bool, x: f64, y: f64) -> Option<[f64; 2]> {
        if down {
            self.press = Some(([x, y], [x, y], false));
            return None;
        }
        let p = self.press.take()?;
        (!p.2 && self.state == TvState::Up).then_some([x, y])
    }

    /// The pointer moved: a held press past the slop orbits the view.
    pub fn pointer(&mut self, x: f64, y: f64) {
        let (Some((from, last, moved)), Some(c)) = (self.press.as_mut(), self.camera.as_mut()) else { return };
        if !*moved && (x - from[0]).hypot(y - from[1]) > TV_CLICK_SLOP {
            *moved = true;
        }
        if *moved {
            *c = tv::orbit_by(c, x - last[0], y - last[1]);
        }
        *last = [x, y];
    }

    /// `steer`, before the motor reads the heading: the look keys orbit the view, and while a movement key is held
    /// (`axes`: forward and strafe) the traveller turns toward the keys' way from the view. Answers the new heading.
    pub fn steer(&mut self, dt: f64, yaw: f64, axes: Option<(f64, f64)>) -> Option<f64> {
        let c = self.camera.as_mut()?;
        let held = |i: usize| f64::from(u8::from(self.look[i]));
        let (yaw_dir, tilt_dir) = (held(1) - held(0), held(3) - held(2));
        if yaw_dir != 0.0 || tilt_dir != 0.0 {
            *c = tv::turn_camera(c, yaw_dir * TV_KEY_ORBIT_RATE * dt, tilt_dir * TV_KEY_TILT_RATE * dt);
        }
        let (fwd, strafe) = axes?;
        Some(tv::turn_heading(yaw, tv::keys_heading(c.yaw, fwd, strafe).unwrap_or(c.yaw), dt))
    }

    /// `frame`: the camera stepped over the feet and blended from the head's view; None while off (and on the frame
    /// the fall lands, which draws from the head).
    pub fn frame(
        &mut self,
        dt: f64,
        head: tv::View,
        feet: [f64; 3],
        cloud_base: Option<f64>,
        mut height_at: impl FnMut(f64, f64) -> f64,
    ) -> Option<TvFrame> {
        let c = self.camera.as_ref()?;
        if self.state == TvState::Off {
            return None;
        }
        let r = tv::step_camera(c, feet, dt, tv::ceiling_for(cloud_base), Some(&mut height_at));
        self.camera = Some(r.camera);
        match self.state {
            TvState::Rising => {
                self.blend = (self.blend + dt / tv::TV_RISE_S).min(1.0);
                if self.blend >= 1.0 {
                    self.state = TvState::Up;
                }
            }
            TvState::Falling => {
                self.blend = (self.blend - dt / tv::TV_FALL_S).max(0.0);
                if self.blend <= 0.0 {
                    self.finish();
                    return None;
                }
            }
            _ => self.blend = 1.0,
        }
        let shown = tv::blend_view(&head, &tv::View { eye: r.eye, fwd: r.fwd }, self.blend);
        let a = tv::angles_of(shown.fwd);
        Some(TvFrame { eye: shown.eye, fwd: shown.fwd, yaw: a.yaw, pitch: a.pitch, blend: self.blend })
    }

    /// `travelViewPlaces` + `travelViewMarks`' plates: each known place (`known`, the character's discovery keys;
    /// None reveals all) on the pixels within `reach` of the traveller's pixel `at`, over its pixel's middle in the
    /// scene laid about pixel `origin`. Rebuilt only when the pixel, the origin or the reach changes, as the JS keeps
    /// `tvPlates`.
    #[allow(clippy::too_many_arguments)]
    pub fn place_marks(
        &mut self,
        arena2: &Path,
        at: (i32, i32),
        origin: (i32, i32),
        reach: i32,
        known: Option<&[u32]>,
        ground: impl Fn(f64, f64) -> Option<f64>,
        feet_y: f64,
    ) -> &[Plate] {
        let key = (at, origin, reach);
        if self.plates.as_ref().is_none_or(|p| p.0 != key) {
            let places = self.places.get_or_insert_with(|| MapPlaces::load(arena2));
            let known: Option<HashSet<u32>> = known.map(|k| k.iter().copied().collect());
            let mut out = Vec::new();
            for y in at.1 - reach..=at.1 + reach {
                for x in at.0 - reach..=at.0 + reach {
                    let Some(s) = places.summary_known(f64::from(x), f64::from(y), false, known.as_ref()) else {
                        continue;
                    };
                    let mx = (f64::from(x - origin.0) + 0.5) * TERRAIN_SIZE;
                    let mz = (f64::from(origin.1 - y) + 0.5) * TERRAIN_SIZE;
                    let gy = ground(mx, mz).unwrap_or(feet_y);
                    out.push((format!("place:{}", s.map_id), s.name, [mx, gy + TV_PLACE_LIFT, mz]));
                }
            }
            self.plates = Some((key, out));
        }
        self.plates.as_ref().map_or(&[], |p| &p.1)
    }

    /// `drawHud`'s frame: the feet, the chevron, the bar's words and the marks, projected through `cam` onto a
    /// `w x h` window.
    #[allow(clippy::too_many_arguments)]
    pub fn hud_frame(
        &mut self,
        cam: &Camera,
        w: f64,
        h: f64,
        feet: [f64; 3],
        yaw: f64,
        where_: String,
        hint: String,
        marks: &[Plate],
        wild: &[crate::hosts::tv_wild::WildMark],
    ) -> ViewFrame {
        let proj = |p: [f64; 3]| project(cam, p, w, h);
        let f = proj(feet);
        let ahead = tv::forward_of(yaw, 0.0);
        let a = proj([feet[0] + ahead[0] * 4.0, feet[1], feet[2] + ahead[2] * 4.0]);
        if let Some(d) = dfo_ui_world::travel::view::chevron_degrees(f, a) {
            self.last_heading = Some(d);
        }
        let marks = marks
            .iter()
            .map(|(key, label, at)| {
                let p = proj(*at);
                Mark {
                    key: key.clone(),
                    label: label.clone(),
                    kind: "place".into(),
                    x: p.x,
                    y: p.y,
                    front: p.front,
                    pick: true,
                    badge: false,
                }
            })
            .chain(wild.iter().map(|(key, label, at, kind)| {
                let p = proj(*at);
                // a band is pressable (OW-ATTACK); a sail is not
                let pick = kind.starts_with("band");
                Mark {
                    key: key.clone(),
                    label: label.clone(),
                    kind: (*kind).into(),
                    x: p.x,
                    y: p.y,
                    front: p.front,
                    pick,
                    badge: false,
                }
            }))
            .collect();
        ViewFrame { feet: Some(f), heading: self.last_heading, where_, hint, marks, ..ViewFrame::default() }
    }
}

/// `frameProject.behind`: a scene point in window pixels; behind the eye, mirrored through it (`front` false), so a
/// mark there is held at the edge its own way.
pub fn project(cam: &Camera, p: [f64; 3], w: f64, h: f64) -> Projected {
    let m = dfo_render::camera::multiply(&cam.proj(), &cam.view());
    let v = [p[0] as f32, p[1] as f32, p[2] as f32, 1.0];
    let c: Vec<f64> = (0..4).map(|r| f64::from((0..4).map(|k| m[k * 4 + r] * v[k]).sum::<f32>())).collect();
    let cw = if c[3].abs() < 1e-6 { 1e-6 } else { c[3].abs() };
    let (x, y) = (c[0] / cw, c[1] / cw);
    Projected { x: (x + 1.0) * 0.5 * w, y: (1.0 - y) * 0.5 * h, front: c[3] > 0.0 }
}

/// `travelViewLine`: inside a place, near one, or the wilds of the region.
pub fn travel_view_line(place: Option<&str>, near: Option<&str>, region: &str) -> String {
    match (place, near, region.is_empty()) {
        (Some(p), _, false) => format!("{p}, {region}"),
        (Some(p), _, true) => p.to_string(),
        (None, Some(n), false) => format!("Near {n}, {region}"),
        (None, Some(n), true) => format!("Near {n}"),
        (None, None, false) => format!("The wilds of {region}"),
        (None, None, true) => "The wilds".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> tv::View {
        tv::View { eye: [0.0, 1.7, 0.0], fwd: [0.0, 0.0, 1.0] }
    }

    #[test]
    fn it_rises_stands_and_falls_back_to_off() {
        let mut v = TravelView::default();
        assert_eq!(v.enter([0.0; 3], 0.0, None), None);
        assert_eq!(v.state, TvState::Rising);
        let mut f = None;
        for _ in 0..200 {
            f = v.frame(0.016, head(), [0.0; 3], None, |_, _| 0.0);
        }
        assert_eq!(v.state, TvState::Up);
        let f = f.expect("a frame while up");
        assert!(f.eye[1] > 100.0 && f.pitch < 0.0, "{f:?}");
        assert!(v.key(&["Escape"], true));
        assert_eq!(v.state, TvState::Falling);
        for _ in 0..200 {
            v.frame(0.016, head(), [0.0; 3], None, |_, _| 0.0);
        }
        assert_eq!(v.state, TvState::Off);
        assert!(v.frame(0.016, head(), [0.0; 3], None, |_, _| 0.0).is_none());
    }

    #[test]
    fn a_refusal_keeps_it_down_and_a_cut_drops_it_at_once() {
        let mut v = TravelView::default();
        assert_eq!(v.enter([0.0; 3], 0.0, Some(TV_ENEMIES)), Some(TV_ENEMIES));
        assert!(!v.active());
        v.toggle([0.0; 3], 0.0, None);
        assert!(v.active());
        v.exit(true);
        assert!(!v.active() && v.blend == 0.0);
    }

    #[test]
    fn a_drag_orbits_and_a_still_press_is_a_click_once_up() {
        let mut v = TravelView::default();
        v.enter([0.0; 3], 0.0, None);
        for _ in 0..200 {
            v.frame(0.016, head(), [0.0; 3], None, |_, _| 0.0);
        }
        let yaw = v.camera.unwrap().yaw;
        v.button(true, 100.0, 100.0);
        v.pointer(160.0, 100.0);
        assert_eq!(v.button(false, 160.0, 100.0), None);
        assert_ne!(v.camera.unwrap().yaw, yaw);
        v.button(true, 50.0, 50.0);
        assert_eq!(v.button(false, 52.0, 50.0), Some([52.0, 50.0]));
    }

    #[test]
    fn a_point_ahead_projects_in_front_and_one_behind_does_not() {
        let cam = Camera::new(1.0);
        let p = project(&cam, [0.0, 0.0, 10.0], 200.0, 100.0);
        assert!(p.front && (p.x - 100.0).abs() < 1e-3 && (p.y - 50.0).abs() < 1e-3, "{p:?}");
        assert!(!project(&cam, [0.0, 0.0, -10.0], 200.0, 100.0).front);
    }

    #[test]
    fn the_line_says_where_the_traveller_stands() {
        assert_eq!(travel_view_line(Some("Daggerfall"), None, "Daggerfall"), "Daggerfall, Daggerfall");
        assert_eq!(travel_view_line(None, Some("Wayrest"), "Wayrest"), "Near Wayrest, Wayrest");
        assert_eq!(travel_view_line(None, None, ""), "The wilds");
    }
}
