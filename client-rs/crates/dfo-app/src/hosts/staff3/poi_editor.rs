//! The POI editor in the world (src/scenes/poiEditorHost.js `createPoiEditorHost`), a builder's tool: the free eye
//! flown, looked, panned and orbited; a click picks a gizmo handle (a drag begins), else the POI or part under the ray;
//! the move, turn and size handles drag the selection as one undo step each; a new POI stands where the next click is;
//! the gizmo's lines for the draw. The eye, the gizmo and the edits are dfo-scene `poi::{editor_eye, gizmo, edit}`.
//! The world hands each event its cursor's ray (`rayAt`) and its answers through [`PoiWorld`].
//!
//! The editor opens offline alone, as the JS's `?editor` (refused online): [`PoiEditorHost::enter`] takes the gate.
//! Saving a document is a request (`poi save`); the account service answers it.
//!
//! Seams: a library asset's parts (`placeAsset`), the selection's boxes (`host.boxOf`) and `frameSelection` are not
//! stood; the working set is not laid over the streamed POIs (poiFeed.js `setOverlay`).

use dfo_intent::Intent;
use dfo_scene::poi::edit::{
    move_part, move_place, new_light, new_part, part_world_quat, quat_rotate, rotate_part, rotate_place, scale_part,
    scale_place, world_to_place, At, PartSpec, PoiEdit, PoiSel, POI_UNDO_DEPTH, V3,
};
use dfo_scene::poi::editor_eye::{
    camera_frame, eye_speed, handle_color, look_by, look_dir, wheel_speed, EyeCam, EyeDrag, Line, EYE_SPEED,
    POI_CLICK_SLOP, POI_EYE_ACTIONS, POI_PICK_REACH,
};
use dfo_scene::poi::gizmo::{
    begin_gizmo_drag, drag_result, gizmo_shape, gizmo_size, pick_handle, DragResult, Gizmo, GizmoDrag, GizmoMode,
    Handle, Snap, POI_GIZMO_PICK_PX, POI_GIZMO_PX, POI_SNAP_DEFAULT,
};
use serde_json::Value;

use crate::hosts::combat::ask;

const AXES_WORLD: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A ray through the cursor: origin and unit direction, in the scene frame.
pub type Ray = (V3, V3);

/// What the editor reads of the world.
pub struct PoiWorld<'a> {
    /// `host.pick`: the POI (its id) and part (its key) a ray meets within a reach.
    pub pick: &'a dyn Fn(V3, V3, f64) -> Option<(String, Option<String>)>,
    /// A map pixel's corner in the scene frame.
    pub translation: &'a dyn Fn(i64, i64) -> V3,
    /// The drawn ground's height at a scene point, None where it is not built.
    pub surface_at: &'a dyn Fn(f64, f64) -> Option<f64>,
    /// A scene point as its map pixel and the spot in that pixel's frame.
    pub scene_to_pixel: &'a dyn Fn(V3) -> Option<(i64, i64, f64, f64)>,
    /// The ground (or a model) a ray meets.
    pub ground_hit: &'a dyn Fn(V3, V3) -> Option<V3>,
    /// `host.partOf(id, key).box`: a standing part's world box `[x0, y0, z0, x1, y1, z1]`.
    pub part_box: &'a dyn Fn(&str, &str) -> Option<[f64; 6]>,
}

/// What waits for the next click: a new POI by its name, or a library asset (`placeAsset`: a model's `{ name, parts,
/// lights }` or one part) with the name a new POI round it takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Placing {
    Poi(String),
    #[allow(dead_code)] // shortcut: see place_asset
    Asset(Value, String),
}

/// The frame the world last drew: the eye, the vertical field of view and the canvas height.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: V3,
    pub fov_y: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Select,
    Move,
    Turn,
    Size,
}

/// A handle's drag: the selection it holds and the scene frame it began in (its POI pixel's translation).
struct Drag {
    state: GizmoDrag,
    sel: PoiSel,
    px: i64,
    py: i64,
    frame: V3,
}

/// The selection's pivot and axes.
struct Target {
    c: V3,
    axes: [V3; 3],
    light: bool,
    px: i64,
    py: i64,
}

pub struct PoiEditorHost {
    pub on: bool,
    pub edit: PoiEdit,
    pub mode: Mode,
    pub local: bool,
    pub snap_on: bool,
    pub snap: Snap,
    ctrl: bool,
    pub cam: EyeCam,
    pub speed: f64,
    look: bool,
    pan: bool,
    orbit: bool,
    keys: Vec<&'static str>,
    last: (f64, f64),
    pub hover: Option<Handle>,
    drag: Option<Drag>,
    press: Option<(f64, f64, bool)>,
    /// A new POI's name while it waits for its click.
    pub placing: Option<Placing>,
    /// A live POI clicked that is not open (the UI's word: open it for editing?).
    pub wants_open: Option<String>,
}

impl Default for PoiEditorHost {
    fn default() -> Self {
        let mut seed = 0x9e37_79b9_u64;
        let rand = Box::new(move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            std::array::from_fn(|i| (seed >> (8 * i + 16)) as u8)
        });
        PoiEditorHost {
            on: false,
            edit: PoiEdit::new(rand, POI_UNDO_DEPTH),
            mode: Mode::Move,
            local: false,
            snap_on: false,
            snap: POI_SNAP_DEFAULT,
            ctrl: false,
            cam: EyeCam::default(),
            speed: EYE_SPEED,
            look: false,
            pan: false,
            orbit: false,
            keys: Vec::new(),
            last: (0.0, 0.0),
            hover: None,
            drag: None,
            press: None,
            placing: None,
            wants_open: None,
        }
    }
}

impl PoiEditorHost {
    /// `enter`: open where the builder's camera stands; `allowed` the builder's gate (offline, the editor asked for).
    pub fn enter(&mut self, allowed: bool, cam: EyeCam) -> bool {
        if allowed {
            self.on = true;
            self.cam = cam;
            self.keys.clear();
        }
        self.on
    }

    /// `exit`: any drag let go, the drafts kept.
    pub fn exit(&mut self) {
        if self.drag.take().is_some() {
            self.edit.cancel();
        }
        (self.placing, self.press, self.hover) = (None, None, None);
        (self.look, self.pan, self.orbit, self.ctrl) = (false, false, false, false);
        self.keys.clear();
        self.on = false;
    }

    pub fn set_mode(&mut self, m: Mode) {
        self.mode = m;
        self.hover = None;
    }

    /// The eye this frame: flown along the look while the right button is held.
    pub fn camera_frame(&mut self, dt: f64) {
        if self.on && self.look {
            camera_frame(&mut self.cam, dt, self.speed, &self.keys);
        }
    }

    fn snap_now(&self) -> Option<Snap> {
        (self.snap_on != self.ctrl).then_some(self.snap)
    }

    /// A POI's origin in the scene frame, None while its ground is not built.
    fn origin_of(doc: &Value, w: &PoiWorld) -> Option<V3> {
        let p = &doc["place"];
        let f = |k: &str| p[k].as_f64().unwrap_or(0.0);
        let t = (w.translation)(p["px"].as_i64()?, p["py"].as_i64()?);
        let ground = if p["ground"] == "snap" { (w.surface_at)(t[0] + f("x"), t[2] + f("z"))? - t[1] } else { 0.0 };
        Some([t[0] + f("x"), t[1] + ground + f("y"), t[2] + f("z")])
    }

    fn target(&self, w: &PoiWorld) -> Option<Target> {
        let sel = self.edit.selection()?;
        let doc = self.edit.doc_of(&sel.id)?;
        let origin = Self::origin_of(doc, w)?;
        let place = &doc["place"];
        let r = quat_of(&place["r"]);
        let s = place["s"].as_f64().unwrap_or(1.0);
        let (px, py) = (place["px"].as_i64()?, place["py"].as_i64()?);
        let own =
            |q| if self.local || self.mode == Mode::Size { AXES_WORLD.map(|a| quat_rotate(q, a)) } else { AXES_WORLD };
        let at = |t: &Value| {
            let o = quat_rotate(r, v3_of(t));
            std::array::from_fn(|i| origin[i] + o[i] * s)
        };
        if let Some(l) = sel.light {
            let l = doc["lights"].get(l)?;
            return Some(Target { c: at(&l["t"]), axes: AXES_WORLD, light: true, px, py });
        }
        let Some(key) = &sel.part else { return Some(Target { c: origin, axes: own(r), light: false, px, py }) };
        let part = doc["parts"].as_array()?.iter().find(|p| p["key"].as_str() == Some(key))?;
        Some(Target { c: at(&part["t"]), axes: own(part_world_quat(place, part)), light: false, px, py })
    }

    fn gizmo(&self, w: &PoiWorld, v: &View) -> Option<(Gizmo, Target)> {
        let gm = match self.mode {
            Mode::Select => return None,
            Mode::Move => GizmoMode::Move,
            Mode::Turn => GizmoMode::Turn,
            Mode::Size => GizmoMode::Size,
        };
        let tg = self.target(w)?;
        if tg.light && gm != GizmoMode::Move {
            return None;
        }
        if self.edit.selection().is_some_and(|s| self.edit.shown_as(&s.id).is_some()) {
            return None;
        }
        let vd = std::array::from_fn::<f64, 3, _>(|i| tg.c[i] - v.eye[i]);
        let l = vd[0].hypot(vd[1]).hypot(vd[2]);
        let l = if l > 0.0 { l } else { 1.0 };
        let view_dir = vd.map(|c| c / l);
        let size = gizmo_size(v.eye, view_dir, tg.c, v.fov_y, v.h, POI_GIZMO_PX);
        let g = Gizmo { mode: gm, c: tg.c, axes: tg.axes, l: size, view_dir, px_world: size / POI_GIZMO_PX };
        Some((g, tg))
    }

    /// A drag's answer applied to the document as the drag found it.
    fn apply(doc: &mut Value, r: DragResult, sel: &PoiSel) {
        let place = doc["place"].clone();
        if let Some(l) = sel.light {
            if let (Some(light), DragResult::Move(d)) = (doc["lights"].get_mut(l), r) {
                move_part(&place, light, d);
            }
            return;
        }
        let part = sel
            .part
            .as_ref()
            .and_then(|k| doc["parts"].as_array_mut()?.iter_mut().find(|p| p["key"].as_str() == Some(k.as_str())));
        match (r, part) {
            (DragResult::Move(d), Some(p)) => move_part(&place, p, d),
            (DragResult::Move(d), None) => move_place(&mut doc["place"], d),
            (DragResult::Turn { deg: 0.0, .. }, _) => {}
            (DragResult::Turn { axis, deg }, Some(p)) => rotate_part(&place, p, axis, deg),
            (DragResult::Turn { axis, deg }, None) => rotate_place(&mut doc["place"], axis, deg),
            (DragResult::Size(f), Some(p)) => scale_part(p, f),
            (DragResult::Size(f), None) => {
                scale_place(&mut doc["place"], f.into_iter().find(|&x| x != 1.0).unwrap_or(1.0))
            }
        }
    }

    /// `pickAt`: a click's pick - the POI first, then a part of the POI already held; nothing lets go.
    fn pick_at(&mut self, ray: Option<Ray>, additive: bool, w: &PoiWorld) {
        let Some((o, d)) = ray else { return };
        let Some((id, key)) = (w.pick)(o, d, POI_PICK_REACH) else {
            if !additive {
                self.edit.select(None);
            }
            return;
        };
        if !self.edit.has(&id) {
            self.wants_open = Some(id);
            return;
        }
        if self.edit.shown_as(&id).is_some() {
            return;
        }
        let held = self.edit.selection().is_some_and(|s| s.id == id);
        self.edit.select(Some(PoiSel { id, part: if held { key } else { None }, light: None }));
    }

    /// `place`: a new POI where the click stands on the ground.
    fn place(&mut self, at: V3, w: &PoiWorld) {
        let (Some(placing), Some((px, py, x, z))) = (self.placing.take(), (w.scene_to_pixel)(at)) else { return };
        let ground = (w.surface_at)(at[0], at[2]);
        let lift = ground.map_or(0.0, |g| (at[1] - g).max(0.0));
        let (asset, fallback) = match placing {
            Placing::Poi(name) => {
                self.edit.create(&At { px, py, x, z, y: lift, name }, None, None);
                return;
            }
            Placing::Asset(a, f) => (a, f),
        };
        // `place`'s part arm: every piece of the model at once, one step, each from the model's origin in the POI's frame
        let sel = self.edit.selection().map(|s| s.id.clone());
        let ok = match &sel {
            Some(id) => self.edit.doc_of(id).and_then(|d| Self::origin_of(d, w)).is_some(),
            None => ground.is_some(),
        };
        if !ok {
            return;
        }
        let origin = |doc: &Value| Self::origin_of(doc, w);
        let mut fill = |doc: &mut Value| {
            let Some(o) = origin(doc) else { return };
            let local = world_to_place(&doc["place"], [at[0] - o[0], at[1] - o[1], at[2] - o[2]]);
            let one = [asset.clone()];
            let pieces = asset["parts"].as_array().map_or(&one[..], Vec::as_slice);
            for piece in pieces {
                let off = v3_of(&piece["t"]);
                let mats = piece["materials"].as_array().cloned().unwrap_or_default();
                let spec = PartSpec {
                    mesh: piece["mesh"].as_str().unwrap_or("").into(),
                    submeshes: piece["submeshes"].as_u64().map_or(mats.len().max(1), |n| n as usize),
                    name: piece["name"].as_str().unwrap_or("").into(),
                    materials: mats,
                    t: [local[0] + off[0], local[1] + off[1], local[2] + off[2]],
                    r: if piece["r"].is_array() { quat_of(&piece["r"]) } else { [0.0, 0.0, 0.0, 1.0] },
                    s: if piece["s"].is_array() { v3_of(&piece["s"]) } else { [1.0; 3] },
                };
                let mut part = new_part(doc, &spec);
                if let Some(c) = piece.get("collide") {
                    part["collide"] = c.clone();
                }
                if let Some(b) = piece.get("shadow").filter(|b| b.is_boolean()) {
                    part["shadow"] = b.clone();
                }
                if let Some(ps) = doc["parts"].as_array_mut() {
                    ps.push(part);
                }
            }
            for l in asset["lights"].as_array().map_or(&[][..], Vec::as_slice) {
                let t = v3_of(&l["t"]);
                let mut l = l.clone();
                l["t"] = new_light([local[0] + t[0], local[1] + t[1], local[2] + t[2]])["t"].clone();
                if !doc["lights"].is_array() {
                    doc["lights"] = Value::Array(Vec::new());
                }
                doc["lights"].as_array_mut().expect("just made").push(l);
            }
        };
        match sel {
            Some(id) => drop(self.edit.edit(&id, "place", |d| fill(d), None)),
            None => {
                let name = asset["name"].as_str().filter(|n| !n.is_empty()).map_or(fallback, str::to_owned);
                self.edit.create(&At { px, py, x, z, y: lift, name }, Some(&mut fill), None);
            }
        }
    }

    /// `pointerDown`: `button` 0 left, 1 middle, 2 right; `(x, y)` CSS px. Answers whether the editor took it.
    pub fn pointer_down(
        &mut self,
        button: u8,
        (x, y): (f64, f64),
        alt: bool,
        ray: Option<Ray>,
        w: &PoiWorld,
        v: &View,
    ) -> bool {
        if !self.on {
            return false;
        }
        self.last = (x, y);
        match button {
            2 => self.look = true,
            1 => self.pan = true,
            0 if alt => self.orbit = true,
            0 if self.placing.is_some() => {
                if let Some(at) = ray.and_then(|(o, d)| (w.ground_hit)(o, d)) {
                    self.place(at, w);
                }
            }
            0 => {
                if let (Some((g, tg)), Some(h), Some((o, d))) = (self.gizmo(w, v), self.hover, ray) {
                    let label = match self.mode {
                        Mode::Move => "move",
                        Mode::Turn => "turn",
                        _ => "size",
                    };
                    let sel = self.edit.selection().cloned();
                    if let (Some(state), Some(sel)) = (begin_gizmo_drag(&g, h, o, d), sel) {
                        if self.edit.begin(&sel.id, label) {
                            let frame = (w.translation)(tg.px, tg.py);
                            self.drag = Some(Drag { state, sel, px: tg.px, py: tg.py, frame });
                            return true;
                        }
                    }
                }
                self.press = Some((x, y, false));
            }
            _ => return false,
        }
        true
    }

    /// `pointerMove`: the eye looked, a drag previewed, or the handle under the cursor lit.
    pub fn pointer_move(&mut self, (x, y): (f64, f64), ctrl: bool, ray: Option<Ray>, w: &PoiWorld, v: &View) -> bool {
        if !self.on {
            return false;
        }
        let (dx, dy) = (x - self.last.0, y - self.last.1);
        self.last = (x, y);
        self.ctrl = ctrl;
        if self.look || self.pan || self.orbit {
            let how = if self.look {
                EyeDrag::Look
            } else if self.pan {
                EyeDrag::Pan
            } else {
                EyeDrag::Orbit(self.target(w).map(|t| t.c))
            };
            look_by(&mut self.cam, dx, dy, how, self.speed);
            return true;
        }
        if let Some(dr) = &self.drag {
            // the ray read in the frame the drag began in (a recentre mid-drag moves every pixel)
            let now = (w.translation)(dr.px, dr.py);
            let r = ray.and_then(|(o, d)| {
                let o = std::array::from_fn(|a| o[a] - (now[a] - dr.frame[a]));
                drag_result(&dr.state, o, d, self.snap_now())
            });
            if let Some(r) = r {
                let sel = dr.sel.clone();
                self.edit.preview(|doc| Self::apply(doc, r, &sel));
            }
            return true;
        }
        if let Some(p) = self.press.as_mut() {
            p.2 |= (x - p.0).hypot(y - p.1) > POI_CLICK_SLOP;
        }
        if self.placing.is_none() {
            self.hover =
                self.gizmo(w, v).zip(ray).and_then(|((g, _), (o, d))| pick_handle(&g, o, d, POI_GIZMO_PICK_PX));
        }
        true
    }

    /// `pointerUp`: a drag kept as one step, a click that did not wander a pick.
    pub fn pointer_up(&mut self, button: u8, shift: bool, ray: Option<Ray>, w: &PoiWorld) -> bool {
        if !self.on {
            return false;
        }
        match button {
            2 => {
                self.look = false;
                self.keys.clear();
            }
            1 => self.pan = false,
            _ if self.orbit => self.orbit = false,
            _ if self.drag.take().is_some() => {
                self.edit.commit();
            }
            _ => {
                if self.press.take().is_some_and(|p| !p.2) {
                    self.pick_at(ray, shift, w);
                }
            }
        }
        true
    }

    /// `wheel`: while flying, the eye's speed; else a step along the look.
    pub fn wheel(&mut self, delta_y: f64) -> bool {
        if !self.on {
            return false;
        }
        if self.look {
            self.speed = wheel_speed(self.speed, delta_y);
            return true;
        }
        let f = look_dir(self.cam.yaw, self.cam.pitch);
        let step = if delta_y < 0.0 { 1.0 } else { -1.0 } * (self.speed * 0.25).max(0.5);
        (0..3).for_each(|a| self.cam.pos[a] += f[a] * step);
        true
    }

    /// `keyDown`: `code` the key's code, `action` the input action it is bound to. Answers whether the editor acted;
    /// a save (Ctrl+S) asks the service for the selected POI.
    pub fn key_down(
        &mut self,
        code: &str,
        action: Option<&str>,
        ctrl: bool,
        shift: bool,
        out: &mut Vec<Intent>,
    ) -> bool {
        if !self.on {
            return false;
        }
        if code == "ControlLeft" || code == "ControlRight" {
            self.ctrl = true;
        }
        if self.look {
            return match action.and_then(|a| POI_EYE_ACTIONS.iter().find(|x| **x == a)) {
                Some(a) => {
                    if !self.keys.contains(a) {
                        self.keys.push(a);
                    }
                    true
                }
                None => false,
            };
        }
        if ctrl && (code == "KeyZ" || code == "KeyY") && self.drag.take().is_some() {
            self.edit.cancel();
            return true;
        }
        match (ctrl, code) {
            (true, "KeyZ") if shift => drop(self.edit.redo()),
            (true, "KeyZ") => drop(self.edit.undo()),
            (true, "KeyY") => drop(self.edit.redo()),
            (true, "KeyS") => {
                let Some(sel) = self.edit.selection() else { return true };
                let doc = self.edit.doc_of(&sel.id).map(Value::to_string).unwrap_or_default();
                out.push(ask("poi", "save", vec![sel.id.clone(), doc]));
            }
            (true, _) => return false,
            (_, "KeyQ") => self.set_mode(Mode::Select),
            (_, "KeyW") => self.set_mode(Mode::Move),
            (_, "KeyE") => self.set_mode(Mode::Turn),
            (_, "KeyR") => self.set_mode(Mode::Size),
            (_, "KeyX") => self.local = !self.local,
            (_, "Escape") => {
                if self.drag.take().is_some() {
                    self.edit.cancel();
                } else if self.placing.take().is_some() {
                } else if self.edit.selection().is_some() {
                    self.edit.select(None);
                } else {
                    // CLIENT-DECIDES: with nothing to let go, Escape leaves (back to the body) as the panel's Exit
                    // does (poiEditorMount.js exit 'back'); the JS's Escape stops at the selection.
                    self.exit();
                }
            }
            _ => return false,
        }
        true
    }

    /// `keyUp`: a flight key up, Ctrl let go.
    pub fn key_up(&mut self, code: &str, action: Option<&str>) -> bool {
        if !self.on {
            return false;
        }
        if code == "ControlLeft" || code == "ControlRight" {
            self.ctrl = false;
        }
        let before = self.keys.len();
        self.keys.retain(|k| Some(*k) != action);
        self.keys.len() != before
    }

    /// `lineSets`' gizmo: each handle shown, in its colour (the hovered one yellow).
    pub fn lines(&self, w: &PoiWorld, v: &View) -> Vec<Line> {
        let Some((g, _)) = self.gizmo(w, v) else { return self.box_lines(w) };
        gizmo_shape(g.mode, g.c, &g.axes, g.l, g.view_dir)
            .into_iter()
            .filter(|s| !s.hidden)
            .flat_map(|s| {
                let hot =
                    Some(s.handle) == self.hover || self.drag.as_ref().is_some_and(|d| d.state.handle == s.handle);
                let color = handle_color(if hot { "hover" } else { s.handle.name() }).unwrap_or([1.0; 4]);
                s.segs.into_iter().map(move |[a, b]| Line { a, b, color })
            })
            .chain(self.box_lines(w))
            .collect()
    }

    /// `placeNew`: a new POI where the next click is.
    pub fn place_new(&mut self, name: &str) {
        self.placing = Some(Placing::Poi(name.into()));
    }

    // shortcut: the library's Place asks the store for the asset (poiLibraryPanel.js place -> poiStore), which no
    // offline service answers yet; drop this allow when that answer calls it.
    #[allow(dead_code)]
    /// `placeAsset`: a library asset into the selected POI (none: a new POI round it) where the next click is.
    pub fn place_asset(&mut self, asset: Value, fallback: &str) {
        self.placing = Some(Placing::Asset(asset, fallback.into()));
    }

    /// `frameSelection`: the eye backed off along its look until the selection's box fills a third of the view.
    pub fn frame_selection(&mut self, w: &PoiWorld) -> bool {
        let Some(tg) = self.target(w) else { return false };
        let Some(sel) = self.edit.selection().cloned() else { return false };
        let half = |b: [f64; 6]| ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2) + (b[5] - b[2]).powi(2)).sqrt() / 2.0;
        let r = match &sel.part {
            Some(k) => (w.part_box)(&sel.id, k).map_or(4.0, half),
            None => self.doc_box(&sel.id, w).map_or(4.0, half),
        };
        let f = look_dir(self.cam.yaw, self.cam.pitch);
        let d = (r * 3.0).max(2.0);
        self.cam.pos = std::array::from_fn(|i| tg.c[i] - f[i] * d);
        true
    }

    /// A document's parts' boxes as one.
    fn doc_box(&self, id: &str, w: &PoiWorld) -> Option<[f64; 6]> {
        let doc = self.edit.doc_of(id)?;
        let mut b: Option<[f64; 6]> = None;
        for p in doc["parts"].as_array()? {
            let Some(pb) = p["key"].as_str().and_then(|k| (w.part_box)(id, k)) else { continue };
            b = Some(match b {
                None => pb,
                Some(b) => std::array::from_fn(|i| if i < 3 { b[i].min(pb[i]) } else { b[i].max(pb[i]) }),
            });
        }
        b
    }

    /// `host.boxOf`'s lines: the selection's box (the part held, else its whole POI), white.
    pub fn box_lines(&self, w: &PoiWorld) -> Vec<Line> {
        let Some(sel) = self.edit.selection() else { return Vec::new() };
        let b = match &sel.part {
            Some(k) => (w.part_box)(&sel.id, k),
            None => self.doc_box(&sel.id, w),
        };
        let Some(b) = b else { return Vec::new() };
        let c = |i: usize| {
            [b[if i & 1 == 0 { 0 } else { 3 }], b[if i & 2 == 0 { 1 } else { 4 }], b[if i & 4 == 0 { 2 } else { 5 }]]
        };
        let edges = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
        edges.iter().map(|&(a, z)| Line { a: c(a), b: c(z), color: [1.0, 1.0, 1.0, 0.8] }).collect()
    }

    /// `frame`: the working set laid over the live POIs (poiFeed.js setOverlay), each draft by id (None: hidden).
    pub fn overlay(&self) -> Vec<(String, Option<(Value, i64)>)> {
        self.edit.overlay()
    }

    /// `setEyeSpeed`.
    pub fn set_speed(&mut self, v: f64) {
        self.speed = eye_speed(v);
    }
}

fn v3_of(v: &Value) -> V3 {
    std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0))
}
fn quat_of(v: &Value) -> [f64; 4] {
    std::array::from_fn(|i| v[i].as_f64().unwrap_or(if i == 3 { 1.0 } else { 0.0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_poi_stands_at_the_click_and_a_drag_moves_it_one_step() {
        let pick = |_: V3, _: V3, _: f64| None;
        // a pixel past the Bay: its corner at the scene's origin
        let tr = |px: i64, py: i64| [(px - 2600) as f64 * 819.2, 0.0, -(py - 150) as f64 * 819.2];
        let surf = |_: f64, _: f64| Some(0.0);
        let s2p = |p: V3| Some((2600, 150, p[0], p[2]));
        let gh = |o: V3, d: V3| (d[1] < 0.0).then(|| std::array::from_fn(|i| o[i] + d[i] * (-o[1] / d[1])));
        let w = PoiWorld {
            pick: &pick,
            translation: &tr,
            surface_at: &surf,
            scene_to_pixel: &s2p,
            ground_hit: &gh,
            part_box: &|_, _| None,
        };
        let v = View { eye: [0.0, 10.0, -20.0], fov_y: 1.0, h: 800.0 };
        let mut h = PoiEditorHost::default();
        assert!(!h.enter(false, EyeCam::default()), "the gate refuses");
        assert!(h.enter(true, EyeCam::default()));
        h.placing = Some(Placing::Poi("Camp".into()));
        let down = |o: V3, at: V3| {
            (o, {
                let d = std::array::from_fn::<f64, 3, _>(|i| at[i] - o[i]);
                let l = d[0].hypot(d[1]).hypot(d[2]);
                d.map(|c| c / l)
            })
        };
        h.pointer_down(0, (0.0, 0.0), false, Some(down(v.eye, [5.0, 0.0, 5.0])), &w, &v);
        let id = h.edit.selection().expect("the new POI is held").id.clone();
        assert_eq!(h.edit.doc_of(&id).unwrap()["name"], "Camp");
        // the move gizmo's x arrow: hover it, drag it a metre along x
        h.set_mode(Mode::Move);
        let (g, _) = h.gizmo(&w, &v).expect("a gizmo at the POI");
        let tip = |k: f64| [g.c[0] + g.l * k, g.c[1], g.c[2]];
        h.pointer_move((1.0, 1.0), false, Some(down(v.eye, tip(0.6))), &w, &v);
        assert_eq!(h.hover, Some(Handle::X));
        h.pointer_down(0, (1.0, 1.0), false, Some(down(v.eye, tip(0.6))), &w, &v);
        h.pointer_move((9.0, 1.0), false, Some(down(v.eye, [g.c[0] + g.l * 0.6 + 1.0, g.c[1], g.c[2]])), &w, &v);
        h.pointer_up(0, false, None, &w);
        let x = h.edit.doc_of(&id).unwrap()["place"]["x"].as_f64().unwrap();
        assert!((x - 6.0).abs() < 0.01, "moved a metre east: {x}");
        let mut out = Vec::new();
        assert!(h.key_down("KeyZ", None, true, false, &mut out));
        let x = h.edit.doc_of(&id).unwrap()["place"]["x"].as_f64().unwrap();
        assert!((x - 5.0).abs() < 0.01, "one undo takes the drag back: {x}");
        h.key_down("KeyS", None, true, false, &mut out);
        assert_eq!(out.len(), 1, "a save is the service's request");
        // placeAsset: a model's two parts into the POI held, one undo step
        let asset = serde_json::json!({ "name": "Hut", "parts": [
            { "mesh": "a", "name": "Wall", "t": [0, 0, 0] }, { "mesh": "b", "name": "Roof", "t": [0, 2, 0] } ] });
        h.place_asset(asset, "Hut");
        h.pointer_down(0, (0.0, 0.0), false, Some(down(v.eye, [5.0, 0.0, 5.0])), &w, &v);
        assert_eq!(h.edit.doc_of(&id).unwrap()["parts"].as_array().map(Vec::len), Some(2));
    }
}
