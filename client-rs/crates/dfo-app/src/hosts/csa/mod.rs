//! Come Sail Away's runtime, the player's own boats (src/systems/comeSailAway/comeSailAway.js
//! `createComeSailAwayRuntime`), stood as far as the client sails them: the save's placed boats (`modData`'s
//! `come-sail-away` record) read and written back, a boat placed or laid up, the helm taken and left at her rudder
//! (ActivateRudder), and each frame at the helm her way and turn stepped by dfo-sea's helm in the runtime's order with
//! her helmsman carried at her DrivePosition. Her rig is read off the mod's prefab (dfo-hosts `sea::helm_hull`).
//!
//! CLIENT-DECIDES as in the JS: the helm, her place and her way are the client's (dfo-sea `boat`'s docs). What leaves
//! the client is the save's record (the realm keeps it) and her word to the others ([`Csa::wire_view`]).
//!
//! Not stood here (each its own port): the item arms (deeds, parts, packing), the cargo window, the variant picker,
//! the position reading on the map, the wind widget, the sounds, the time dial, the water walk and the console.

use std::collections::HashMap;

use dfo_hosts::sea::aboard::Pose;
use dfo_hosts::sea::helm_hull::{helm_points, hull_of, HelmPoints};
use dfo_hosts::sea::pool::{BoatKind, BoatPool};
use dfo_hosts::sea::spawn::{default_dir, set_boat_variant, spawn_into, ModPrefabs, SpawnCtx};
use dfo_intent::{Intent, MoveKeys};
use dfo_sea::boat::{self, BoatState, Frame, Hull, Settings, V3};
use serde_json::{json, Map, Value};

use dfo_scene::naval::deck_fittings::Fitting;

use crate::world::boats::SeaBoat;
use crate::world::passage::Uid;
use crate::world::sea_decks::yaw_delta;

/// The mod's vendor key in a save's `modData` (COME_SAIL_AWAY_VENDOR).
pub const VENDOR: &str = "come-sail-away";
/// ACTIVATION_DISTANCE: a boat's triggers answer within this reach.
pub const ACTIVATION_DISTANCE: f64 = 3.2;
pub const START_TEXT: &str = "You control the boat!";
pub const STOP_TEXT: &str = "You stop controlling the boat!";

/// One of my boats (the runtime's `Boat`, as much as the helm and the save read).
#[derive(Clone, Debug)]
pub struct OwnBoat {
    pub uid: Option<Uid>,
    /// Her helm's view: her rig, her root's pose, her bob, her nodes, her way.
    pub hull: Hull,
    pub points: HelmPoints,
    pub pixel: Option<(i64, i64)>,
    pub inside: bool,
    pub lights: bool,
    /// Her cargo as the save keeps it (SerializeItems: plain item records).
    pub items: Vec<Value>,
    pub value: Option<f64>,
    /// PASSAGE: a booked ship's voyage, kept with her.
    pub charter: Option<Value>,
}

impl OwnBoat {
    fn pose(&self) -> Pose {
        Pose { position: self.hull.pos, rotation: self.hull.rot }
    }
    /// Her DrivePosition in the world (her root's frame carried by her pose).
    pub fn drive(&self) -> Option<V3> {
        self.points.drive.map(|p| dfo_hosts::sea::aboard::world_of(&self.pose(), p))
    }
}

/// `quatLookRotation(direction)` for a level direction: her turn about up.
fn look_rotation(dir: V3) -> [f64; 4] {
    let yaw = dir[0].atan2(dir[2]);
    [0.0, (yaw / 2.0).sin(), 0.0, (yaw / 2.0).cos()]
}
/// A turn about up as the world's boats draw it (radians).
fn yaw_of(q: [f64; 4]) -> f64 {
    let f = boat::quat_rotate(q, [0.0, 0.0, 1.0]);
    f[0].atan2(f[2])
}

fn v3(v: &Value) -> V3 {
    let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    [n("x"), n("y"), n("z")]
}
fn o3(p: V3) -> Value {
    json!({ "x": p[0], "y": p[1], "z": p[2] })
}

/// The rig of each hull and variant, spawned once off the mod's prefabs: her Hull at the origin and her helm points.
type Rig = Option<(Hull, HelmPoints)>;

/// The runtime's state.
pub struct Csa {
    pub boats: Vec<OwnBoat>,
    /// `state.CurrentBoat`: the boat at my helm.
    pub current: Option<usize>,
    pub st: BoatState,
    pub set: Settings,
    pub temporary_ship: bool,
    /// `state.PackedCargoes`, by her number.
    pub packed: Map<String, Value>,
    /// The save's map markers, kept as they were read (the position reading is not stood).
    markers: Vec<Value>,
    prefabs: Option<Option<ModPrefabs>>,
    rigs: HashMap<(i64, i64), Rig>,
    /// The sail ladder's keys last frame (a press is a key newly down).
    was: MoveKeys,
    keys: MoveKeys,
    /// The save's record changed since it was last written back.
    pub dirty: bool,
}

impl Default for Csa {
    fn default() -> Self {
        Csa {
            boats: Vec::new(),
            current: None,
            st: BoatState::default(),
            set: Settings::default(),
            temporary_ship: false,
            packed: Map::new(),
            markers: Vec::new(),
            prefabs: None,
            rigs: HashMap::new(),
            was: MoveKeys::default(),
            keys: MoveKeys::default(),
            dirty: false,
        }
    }
}

/// Where a helm taken or left sets her helmsman down, and the way it faces him (her bow, as the helm is taken).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub feet: V3,
    pub face: Option<f64>,
}

/// What a frame at the helm hands the client: where her helmsman stands, the turn the deck gave him (degrees), the
/// lines said and the fatigue her oars cost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HelmOut {
    pub feet: Option<V3>,
    pub turn_deg: f64,
    pub said: Vec<String>,
    pub fatigue: f64,
}

impl Csa {
    fn rig(&mut self, hull: i64, variant: i64) -> Rig {
        if let Some(r) = self.rigs.get(&(hull, variant)) {
            return r.clone();
        }
        let prefabs = self.prefabs.get_or_insert_with(|| ModPrefabs::load(&default_dir()).ok());
        let r = prefabs.as_ref().and_then(|p| {
            // the rig reads no picture's size or model's bounds: none are asked
            let (size, bounds) = (|_: i64, _: i64| None, |_: i64| None);
            let ctx = SpawnCtx {
                prefabs: p,
                player: ([0.0; 3], [0.0, 0.0, 0.0, 1.0]),
                billboard_size: &size,
                model_bounds: &bounds,
            };
            let mut pool = BoatPool::new();
            let (_, mut b) = spawn_into(&mut pool, BoatKind::Mine, hull, 0, None, &ctx).ok()?;
            if variant != 0 {
                set_boat_variant(&mut pool.tree, &mut b, usize::try_from(variant).ok()?, &ctx).ok()?;
            }
            Some((hull_of(&pool.tree, &b), helm_points(&pool.tree, &b)))
        });
        self.rigs.insert((hull, variant), r.clone());
        r
    }

    /// `PlaceBoat`: a boat of `hull` and `variant` stood at `pos`, her bow along `dir`. None for a hull the mod has no
    /// prefab for.
    pub fn place(&mut self, hull: i64, variant: i64, pos: V3, dir: V3) -> Option<usize> {
        let (mut h, points) = self.rig(hull, variant)?;
        h.pos = pos.map(dfo_motor::jsmath::fround);
        h.rot = look_rotation(dir);
        let b = OwnBoat {
            uid: None,
            hull: h,
            points,
            pixel: None,
            inside: false,
            lights: false,
            items: Vec::new(),
            value: None,
            charter: None,
        };
        self.boats.push(b);
        self.dirty = true;
        Some(self.boats.len() - 1)
    }

    /// `applySaveData`: the save's boats stood, her cargo and the packed cargoes read. A helm the record holds is let
    /// go (world.js csaHelmLeft: the load may land elsewhere than her helm).
    // shortcut: a placed boat's x and z are read in this scene's frame (the client's ground keeps no floating origin, so
    // the record's own origin is taken as this load's); carry them by a pixel origin's change when a save made on
    // another origin is met.
    pub fn restore(&mut self, data: &Value) {
        self.stop_sailing();
        self.boats.clear();
        let lift = -data.pointer("/worldCompensation/y").and_then(Value::as_f64).unwrap_or(0.0);
        for p in data.get("placedBoats").and_then(Value::as_array).into_iter().flatten() {
            let (hull, variant) = (p["Hull"].as_i64().unwrap_or(0), p["Variant"].as_i64().unwrap_or(0));
            let at = v3(&p["Position"]);
            let Some(i) = self.place(hull, variant, [at[0], at[1] + lift, at[2]], v3(&p["Direction"])) else {
                continue;
            };
            let b = &mut self.boats[i];
            b.uid = p["UID"].as_f64().filter(|u| *u > 0.0).map(|u| u as Uid);
            b.pixel =
                p["MapPixel"].get("X").and_then(Value::as_i64).zip(p["MapPixel"].get("Y").and_then(Value::as_i64));
            b.inside = p["inside"].as_bool().unwrap_or(false);
            b.lights = p["lights"].as_bool().unwrap_or(false);
            b.items = p["Items"].as_array().cloned().unwrap_or_default();
            b.value = p["Value"].as_f64();
            b.charter = p.get("Charter").filter(|c| c.is_object()).cloned();
        }
        self.markers = data["placedMapMarkers"].as_array().cloned().unwrap_or_default();
        if let Some(w) = data.get("windVector") {
            self.st.wind_vector_current = v3(w);
        }
        self.packed = data["packedCargoes"].as_object().cloned().unwrap_or_default();
        self.dirty = false;
    }

    /// `getSaveData`: the record as the save keeps it (the scene has no compensation: nought).
    pub fn save_data(&self) -> Value {
        let boats: Vec<Value> = (self.boats.iter())
            .map(|b| {
                let mut r = json!({
                    "UID": b.uid,
                    "Hull": b.hull.hull,
                    "Variant": b.hull.variant,
                    "MapPixel": b.pixel.map(|(x, y)| json!({ "X": x, "Y": y })),
                    "Position": o3(b.hull.pos),
                    "Direction": o3(boat::quat_rotate(b.hull.rot, [0.0, 0.0, 1.0])),
                    "Items": b.items,
                    "lights": b.lights,
                    "inside": b.inside,
                });
                if let Some(v) = b.value.filter(|v| v.is_finite()) {
                    r["Value"] = json!(v);
                }
                if let Some(c) = &b.charter {
                    r["Charter"] = c.clone();
                }
                r
            })
            .collect();
        let mut out = json!({
            "worldCompensation": o3([0.0; 3]),
            "placedBoats": boats,
            "placedMapMarkers": self.markers,
            "currentBoat": self.current.map_or(-1, |i| i as i64),
            "TemporaryShip": self.temporary_ship,
            "sailPosition": self.st.sail_position,
            "moveVectorCurrent": o3(self.st.move_vector_current),
            "moveVectorTarget": o3(self.st.move_vector_target),
            "windVector": o3(self.st.wind_vector_current),
            "packedCargoes": self.packed,
        });
        if self.st.sail_way > 0.0 {
            out["sailWay"] = json!(self.st.sail_way);
        }
        out
    }

    /// The save's own record read (`modData.come-sail-away`; none: no boats).
    pub fn read_save(&mut self, save: &Value) {
        self.restore(save.pointer(&format!("/modData/{VENDOR}")).unwrap_or(&Value::Null));
    }
    /// The record written back into `save` once it changed.
    pub fn write_save(&mut self, save: &mut Value) {
        if !self.dirty {
            return;
        }
        let Some(md) = save.as_object_mut().map(|o| o.entry("modData").or_insert_with(|| json!({}))) else { return };
        if let Some(md) = md.as_object_mut() {
            md.insert(VENDOR.into(), self.save_data());
            self.dirty = false;
        }
    }

    pub fn is_sailing(&self) -> bool {
        self.current.is_some()
    }

    /// `StartSailing`: the helm taken - her oars at rest, no canvas of this helm's, the Ship handling kept (the
    /// responsive helm, the Features row's default). Answers where her helmsman stands, facing her bow.
    pub fn start_sailing(&mut self, i: usize) -> Option<Placed> {
        let b = self.boats.get(i)?;
        self.current = Some(i);
        boat::start_sailing(&mut self.st, true);
        // shortcut: her load is not weighed (UpdateBoatCargoMod): she sails as unladen; weigh it when the pack's
        // and the wagon's weights reach the runtime.
        self.was = MoveKeys::default();
        self.dirty = true;
        Some(Placed { feet: b.drive()?, face: Some(yaw_of(b.hull.rot)) })
    }

    /// `StopSailing` (the head and the tail at once): her sails lowered, her way and turn stopped, the helm let go.
    pub fn stop_sailing(&mut self) -> Option<Placed> {
        let i = self.current.take()?;
        let b = &mut self.boats[i];
        for s in b.hull.sails.iter_mut().filter(|s| s.has_animator) {
            s.stowed = true;
        }
        b.hull.way = 0.0;
        let st = &mut self.st;
        st.sail_position = 0;
        st.move_vector_target = [0.0; 3];
        st.move_vector_current = [0.0; 3];
        (st.turn_current, st.turn_target, st.last_weight) = (0.0, 0.0, 0.0);
        st.gale = None;
        st.oar_throttle = 0;
        self.temporary_ship = false;
        self.dirty = true;
        Some(Placed { feet: b.drive()?, face: None })
    }

    /// `LayUpBoat`: a boat of mine taken off the water, her cargo kept under her number. False for a boat with no
    /// number or at the helm.
    // shortcut: no caller yet (the Fleet's lay-up and passageHost.js's call it); drop the allow when one does.
    #[allow(dead_code)]
    pub fn lay_up(&mut self, i: usize) -> bool {
        let Some(uid) = self.boats.get(i).and_then(|b| b.uid) else { return false };
        if self.current == Some(i) {
            return false;
        }
        let b = self.boats.remove(i);
        if !b.items.is_empty() {
            let kept = self.packed.entry(uid.to_string()).or_insert_with(|| json!([]));
            if let Some(k) = kept.as_array_mut() {
                k.extend(b.items);
            }
        }
        if let Some(c) = self.current.as_mut().filter(|c| **c > i) {
            *c -= 1;
        }
        self.dirty = true;
        true
    }

    /// The press chain: Activate at a boat's rudder takes or leaves her helm (ActivateRudder, the Grab arm), and at
    /// the helm the move keys are hers (the ladder and the rudder), never the body's.
    // shortcut: the rudder's trigger is found by the eye's reach to her DrivePosition, not by the activation ray's hit
    // on its collider; ray it when the boats' colliders join the press.
    pub fn take_press(
        &mut self,
        intents: Vec<Intent>,
        eye: V3,
        said: &mut Vec<String>,
    ) -> (Vec<Intent>, Option<Placed>) {
        let mut at = None;
        let mut out = Vec::with_capacity(intents.len());
        for i in intents {
            match i {
                Intent::Activate if self.is_sailing() => {
                    at = self.stop_sailing();
                    said.push(STOP_TEXT.into());
                }
                Intent::Activate => match self.rudder_in_reach(eye) {
                    Some(b) => {
                        at = self.start_sailing(b);
                        said.push(START_TEXT.into());
                    }
                    None => out.push(Intent::Activate),
                },
                Intent::Move(k) if self.is_sailing() => {
                    self.keys = k;
                    out.push(Intent::Move(MoveKeys::default()));
                }
                other => out.push(other),
            }
        }
        (out, at)
    }

    fn rudder_in_reach(&self, eye: V3) -> Option<usize> {
        let d =
            |b: &OwnBoat| b.drive().map(|p| dfo_sysb::js::jsmath::hypot3(p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]));
        (0..self.boats.len())
            .filter_map(|i| d(&self.boats[i]).filter(|d| *d <= ACTIVATION_DISTANCE).map(|d| (i, d)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The frame's keys at the helm (csaScene's latch: the ladder's press is a key newly down).
    fn frame_of(&mut self, dt: f64, time: f64) -> Frame {
        let (k, was) = (self.keys, self.was);
        self.was = k;
        Frame {
            dt,
            time,
            move_right: k.right,
            move_left: k.left,
            run: k.run,
            up: k.forward && !was.forward,
            down: k.back && !was.back,
            horizontal: f64::from(i8::from(k.right) - i8::from(k.left)),
            ..Frame::default()
        }
    }

    /// One frame at the helm, in the runtime's order (the frame's end, FixedUpdate's current, Update, LateUpdate and
    /// the bob): `nodes` reads her five nodes (0 water), `sweep` her sweeps' directions.
    pub fn step_with(
        &mut self,
        fr: &Frame,
        nodes: &mut dyn FnMut(&Hull) -> [f64; 5],
        sweep: &mut dyn FnMut(&Hull) -> Vec<V3>,
    ) -> Option<HelmOut> {
        let i = self.current?;
        let b = &mut self.boats[i];
        let before = b.pose();
        boat::end_of_frame(&mut self.st, fr.dt);
        // shortcut: the pixel's neighbours are not read (the open sea's current: half the wind); read them when the
        // ground hands its 3x3 of land.
        boat::fixed_update_current(&mut self.st, &self.set, None, b.hull.pos, false, false);
        let said = boat::update_sailing(&mut self.st, &mut b.hull, &self.set, fr);
        boat::late_update_sailing(&mut self.st, &mut b.hull, fr, nodes, sweep);
        boat::bob(&self.st, &mut b.hull, fr.time, i);
        let after = b.pose();
        Some(HelmOut { feet: b.drive(), turn_deg: yaw_delta(&before, &after), said: said.hud, fatigue: said.fatigue })
    }

    /// One client frame of `dt` seconds at game time `time`: at the helm, her step over the water `water(x, z)`
    /// answers (her sweeps meet nothing: see the shortcut). None ashore.
    // shortcut: her sweeps (Physics.SphereCastAll) meet no collider; she stops only where her nodes leave the water.
    pub fn frame(&mut self, dt: f64, time: f64, water: &dyn Fn(f64, f64) -> bool) -> Option<HelmOut> {
        self.current?;
        let fr = self.frame_of(dt, time);
        let i = self.current?;
        let pts = self.boats[i].points.nodes;
        let mut nodes = |h: &Hull| {
            let pose = Pose { position: h.pos, rotation: h.rot };
            pts.map(|p| {
                let w = dfo_hosts::sea::aboard::world_of(&pose, p);
                if water(w[0], w[2]) {
                    0.0
                } else {
                    1.0
                }
            })
        };
        self.step_with(&fr, &mut nodes, &mut |_| Vec::new())
    }

    /// My boats as the world's boats draw them.
    pub fn sea_boats(&self) -> Vec<SeaBoat> {
        (self.boats.iter())
            .filter(|b| !b.inside)
            .map(|b| SeaBoat {
                hull: b.hull.hull,
                variant: usize::try_from(b.hull.variant).unwrap_or(0),
                at: b.hull.pos,
                yaw: yaw_of(b.hull.rot),
            })
            .collect()
    }
}

/// DECK-PROPS: a boat's fittings off her Fleet record's `deck` (world.js fittingsOf: `fleetShip(uid)?.deck`, through
/// its door), none for a boat with no number or no record.
fn fittings_of(save: Option<&Value>, uid: Option<Uid>) -> Vec<Fitting> {
    let ships = save.and_then(|s| s.pointer("/modData/Fleet/ships")).and_then(Value::as_array);
    let rec = uid.and_then(|u| ships?.iter().find(|r| r["uid"].as_f64() == Some(u as f64)));
    let deck = dfo_sea::marks::fittings_of(rec.map_or(&Value::Null, |r| &r["deck"]));
    deck.into_iter()
        .map(|f| Fitting { m: u32::try_from(f.m).unwrap_or(0), x: f.x, z: f.z, yaw: f.yaw as i64 })
        .collect()
}

/// The runtime as the client's frame holds it: my boats drawn after the naval host's, the save's record read the
/// first time a save is met and written back as it changes.
#[derive(Default)]
pub struct CsaHost {
    pub rt: Csa,
    /// The naval host's boats as it last handed them.
    sea: Vec<SeaBoat>,
    shown: bool,
    read: bool,
}

impl CsaHost {
    /// The world's boats this frame: the naval host's (`sea`, when it handed them) then mine, or None to leave the
    /// world's own (an offline scene's) as they are.
    pub fn boats(&mut self, sea: Option<Vec<SeaBoat>>) -> Option<Vec<SeaBoat>> {
        let handed = sea.is_some();
        if let Some(s) = sea {
            self.sea = s;
        }
        let mine = self.rt.sea_boats();
        let was = std::mem::replace(&mut self.shown, !mine.is_empty());
        (handed || self.shown || was).then(|| self.sea.iter().cloned().chain(mine).collect())
    }

    /// Each boat's fittings, in [`CsaHost::boats`]' order: the sea's none, mine her Fleet record's.
    pub fn fittings(&self, save: Option<&Value>) -> Vec<Vec<Fitting>> {
        let mine = self.rt.boats.iter().filter(|b| !b.inside).map(|b| fittings_of(save, b.uid));
        std::iter::repeat_n(Vec::new(), self.sea.len()).chain(mine).collect()
    }

    /// The save's record: read the first time a save is met, then written back whenever it changed.
    pub fn keep(&mut self, save: Option<&mut Value>) {
        let Some(save) = save else { return };
        if std::mem::replace(&mut self.read, true) {
            self.rt.write_save(save);
        } else {
            self.rt.read_save(save);
        }
    }
}

#[cfg(test)]
mod tests;
