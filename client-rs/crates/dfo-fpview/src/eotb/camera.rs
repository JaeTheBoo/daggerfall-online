//! Eye Of The Beholder's third-person camera (src/player/eyeOfTheBeholder/eotbCamera.js): the mod's offsets read from
//! its settings, the per-axis bounds casts, the shoulder auto-switch and its revert, the wheel's ladder, the auto-toggle
//! table, the smoothed eye with the minimum-distance floor and the port's own line-of-sight cast. Units are metres.
//!
//! The JS camera calls the billboard, the torch, the popup and its listeners directly; here those calls are queued as
//! [`CameraEvent`]s for the caller to drain.

use super::billboard::{auto_toggle, auto_toggle_rows, ToggleFlags, AUTO_TOGGLE_ROWS};
use crate::mw_camera::sea_zoom_step;
use dfo_mw::jsmath::{hypot3, v8math};
use serde_json::Value;
use std::collections::BTreeMap;

pub const EYE_RADIUS: f64 = 0.25;
pub const BOUNDS_INITIAL: f64 = 2.0;
pub const MAX_Z: f64 = -10.0;
pub const OVERRIDE_ORDER: [&str; 3] = ["Boat", "Mount", "Weapon"];
pub const AUTO_TOGGLE_ARMED: &str = "Auto-toggle POV enabled!";
pub const AUTO_TOGGLE_DISARMED: &str = "Auto-toggle POV disabled!";

/// The mod's 57 settings keys and their defaults (src/systems/modSettings.js MOD_SETTINGS['eye-of-the-beholder']), in the
/// registry's order: the order its sections are compared in.
pub const SETTINGS_DEFAULTS: &str = r#"[["Enabled",true],["Camera.StartInThirdPerson",false],["Camera.FrontalPlaneOffset",[0,0.5]],["Camera.LongitudinalDistance",2],["Camera.MinimumDistance",0.8],["Camera.RidingOffset",1],["Camera.Speed",10],["Camera.Dampen",1],["Camera.Auto-Switch",true],["Camera.SwitchResetTime",3],["Camera.TogglePerspective","KeypadEnter"],["Camera.SwitchShoulder","B"],["CameraOverrideWeapon.Enable",false],["CameraOverrideWeapon.FrontalPlaneOffset",[0,0.5]],["CameraOverrideWeapon.LongitudinalDistance",2],["CameraOverrideMount.Enable",false],["CameraOverrideMount.FrontalPlaneOffset",[0,0.5]],["CameraOverrideMount.LongitudinalDistance",2],["CameraOverrideBoat.Enable",false],["CameraOverrideBoat.FrontalPlaneOffset",[0,0]],["CameraOverrideBoat.LongitudinalDistance",2],["CameraOverrideBoat.Target",1],["CameraScrolling.ScrollableZOffset",true],["CameraScrolling.ScrollIncrement",0.2],["CameraScrolling.ScrollableZOffsetAxis","Mouse ScrollWheel"],["AutoTogglePerspective.ToggleInput","KeypadPlus"],["AutoTogglePerspective.OnFoot",0],["AutoTogglePerspective.OnFootMelee",0],["AutoTogglePerspective.OnFootRanged",0],["AutoTogglePerspective.OnFootSpell",0],["AutoTogglePerspective.OnHorse",0],["AutoTogglePerspective.OnHorseReady",0],["AutoTogglePerspective.OnLycan",0],["AutoTogglePerspective.OnTransitionInterior",0],["AutoTogglePerspective.OnTransitionExterior",0],["Graphics.Enable",true],["Graphics.OnFoot",0],["Graphics.OnHorse",0],["Graphics.LayeredGear",3],["Graphics.ReadyStance",2],["Graphics.TurnToView",1],["Graphics.AttackStrings",3],["Graphics.MirrorTime",3],["Graphics.PingPongOffset",1],["Graphics.FirstPersonBillboard",1],["Graphics.ShowCart",true],["Graphics.TorchOffset",1],["Animation.WalkCycleSpeed",1],["Animation.SyncFootsteps",true],["Animation.BillboardScale",1],["Animation.FineBillboardScale",0],["Animation.GlobalOffsetScale",1],["Animation.FineGlobalOffsetScale",0],["Compatibility.Don'tHideWeapon",false],["Compatibility.Don'tHideHorse",false],["Compatibility.Don'tOffsetAttacks",false],["Debug.ShowMessages",true]]"#;

fn defaults() -> Vec<(String, Value)> {
    let v: Vec<(String, Value)> = serde_json::from_str(SETTINGS_DEFAULTS).expect("settings defaults are JSON");
    v
}

/// The settings reader: (key) -> the stored value, None for unset (the default is taken).
pub type SettingsGet<'a> = &'a dyn Fn(&str) -> Option<Value>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Override {
    pub enabled: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// readCameraSettings: the mod's values as LoadSettings reads them (Z negated: a positive distance is behind).
#[derive(Clone, Debug, PartialEq)]
pub struct CameraSettings {
    pub start_in_third: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub min_z: f64,
    pub riding: f64,
    pub speed: f64,
    pub dampen: f64,
    pub mirror_auto: bool,
    pub mirror_time: f64,
    pub scrollable: bool,
    pub increment: f64,
    pub boat_target: f64,
    /// The nine AutoTogglePerspective rows by name.
    pub auto: BTreeMap<String, i32>,
    pub auto_pov_switch: bool,
    pub billboard: bool,
    pub first_person_billboard: f64,
    pub hide_weapon: bool,
    pub hide_horse: bool,
    pub offset_attacks: bool,
    pub debug_messages: bool,
    pub boat: Override,
    pub mount: Override,
    pub weapon: Override,
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

pub fn read_camera_settings(get: Option<SettingsGet>) -> CameraSettings {
    let defs = defaults();
    let g = |key: &str| -> Value {
        match get.and_then(|f| f(key)) {
            Some(v) if !v.is_null() => v,
            _ => defs.iter().find(|(k, _)| k == key).map_or(Value::Null, |(_, v)| v.clone()),
        }
    };
    let frontal = |section: &str| {
        let t = g(&format!("{section}.FrontalPlaneOffset"));
        [t.get(0).map_or(0.0, num), t.get(1).map_or(0.0, num)]
    };
    let ov = |section: &str| {
        let [x, y] = frontal(section);
        Override {
            enabled: truthy(&g(&format!("{section}.Enable"))),
            x,
            y,
            z: -num(&g(&format!("{section}.LongitudinalDistance"))),
        }
    };
    let [x, y] = frontal("Camera");
    let mut auto = BTreeMap::new();
    for row in AUTO_TOGGLE_ROWS.iter().chain(["OnTransitionInterior", "OnTransitionExterior"].iter()) {
        let v = g(&format!("AutoTogglePerspective.{row}"));
        auto.insert((*row).to_string(), if v.is_null() { auto_toggle::DONT_CHANGE } else { num(&v) as i32 });
    }
    let auto_pov_switch = auto.values().map(|&v| v as i64).sum::<i64>() > 0;
    CameraSettings {
        start_in_third: truthy(&g("Camera.StartInThirdPerson")),
        x,
        y,
        z: -num(&g("Camera.LongitudinalDistance")),
        min_z: num(&g("Camera.MinimumDistance")),
        riding: num(&g("Camera.RidingOffset")),
        speed: num(&g("Camera.Speed")),
        dampen: num(&g("Camera.Dampen")),
        mirror_auto: truthy(&g("Camera.Auto-Switch")),
        mirror_time: num(&g("Camera.SwitchResetTime")),
        scrollable: truthy(&g("CameraScrolling.ScrollableZOffset")),
        increment: num(&g("CameraScrolling.ScrollIncrement")),
        boat_target: num(&g("CameraOverrideBoat.Target")),
        auto,
        auto_pov_switch,
        billboard: g("Graphics.Enable") != Value::Bool(false),
        first_person_billboard: num(&g("Graphics.FirstPersonBillboard")),
        hide_weapon: g("Compatibility.Don'tHideWeapon") == Value::Bool(true),
        hide_horse: g("Compatibility.Don'tHideHorse") == Value::Bool(true),
        offset_attacks: g("Compatibility.Don'tOffsetAttacks") == Value::Bool(true),
        debug_messages: g("Debug.ShowMessages") != Value::Bool(false),
        boat: ov("CameraOverrideBoat"),
        mount: ov("CameraOverrideMount"),
        weapon: ov("CameraOverrideWeapon"),
    }
}

/// Each section's values as the JS serialises them, for LoadSettings' HasChanged.
fn section_values(get: Option<SettingsGet>) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for (key, _) in defaults() {
        let v = get.and_then(|f| f(&key)).unwrap_or(Value::Null);
        out.entry(key.split('.').next().unwrap().to_string()).or_default().push(v);
    }
    out.into_iter().map(|(k, v)| (k, serde_json::to_string(&v).unwrap())).collect()
}

fn rot_y(v: [f64; 3], yaw: f64) -> [f64; 3] {
    let s = v8math::sin(yaw);
    let c = v8math::cos(yaw);
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

/// BODY's TransformVector: yaw alone.
pub fn body_vector(v: [f64; 3], yaw: f64) -> [f64; 3] {
    rot_y(v, yaw)
}

pub struct Basis {
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub forward: [f64; 3],
}

/// EYE's basis: yaw and pitch; up = forward x right.
pub fn eye_basis(yaw: f64, pitch: f64) -> Basis {
    let cp = v8math::cos(pitch);
    let sp = v8math::sin(pitch);
    let forward = [v8math::sin(yaw) * cp, sp, v8math::cos(yaw) * cp];
    let right = [v8math::cos(yaw), 0.0, -v8math::sin(yaw)];
    let up = [
        forward[1] * right[2] - forward[2] * right[1],
        forward[2] * right[0] - forward[0] * right[2],
        forward[0] * right[1] - forward[1] * right[0],
    ];
    Basis { right, up, forward }
}

pub fn eye_vector(v: [f64; 3], yaw: f64, pitch: f64) -> [f64; 3] {
    let Basis { right, up, forward } = eye_basis(yaw, pitch);
    [
        right[0] * v[0] + up[0] * v[1] + forward[0] * v[2],
        right[1] * v[0] + up[1] * v[1] + forward[1] * v[2],
        right[2] * v[0] + up[2] * v[1] + forward[2] * v[2],
    ]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    hypot3(a[0] - b[0], a[1] - b[1], a[2] - b[2])
}

/// Unity's Vector3.MoveTowards.
pub fn move_towards(from: [f64; 3], to: [f64; 3], step: f64) -> [f64; 3] {
    let d = dist(from, to);
    if d <= step || d == 0.0 {
        return to;
    }
    let k = step / d;
    [from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k, from[2] + (to[2] - from[2]) * k]
}

/// The player state the camera reads each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct CamState {
    pub riding: bool,
    pub weapon_ready: bool,
    pub transformed: bool,
    pub spellcasting: bool,
    /// None: the reverse of `weapon_ready`.
    pub sheathed: Option<bool>,
    pub using_bow: bool,
}

/// What the JS camera calls out to, queued for the caller.
#[derive(Clone, Debug, PartialEq)]
pub enum CameraEvent {
    /// PlayerBillboard.toggle(active, firstPerson).
    Billboard { active: bool, first_person: bool },
    /// The billboard's torchDefault.
    TorchDefault,
    /// The billboard's reload (settings changed).
    Reload,
    /// OnToggleOffset.
    Offset(bool),
    /// DaggerfallUI.PopupMessage.
    Popup(&'static str),
    /// Debug.Log.
    Log(&'static str),
}

/// Come Sail Away's boat as OnUpdateSailing reads it: the mesh object's position, its collider's centre already in
/// the object's own frame (inverseTransformVector), its collider's half-sizes, and the flag's position (the mesh's
/// own without one).
#[derive(Clone, Copy, Debug)]
pub struct Boat {
    pub position: [f64; 3],
    pub center_local: [f64; 3],
    pub extents: [f64; 3],
    pub flag_position: Option<[f64; 3]>,
}

/// The frame's eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeOut {
    pub eye: [f64; 3],
    pub third_person: bool,
    pub distance: f64,
    pub focal: Option<[f64; 3]>,
    /// The camera's own forward where the Spire biases the pitch (mw_view).
    pub look: Option<[f64; 3]>,
}

pub type Raycast<'a> = &'a dyn Fn([f64; 3], [f64; 3], f64) -> Option<f64>;

/// One frame's inputs to [`EotbCamera::eye`].
pub struct EyeIn<'a> {
    pub fp_eye: [f64; 3],
    pub feet: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub dt: f64,
    pub raycast: Option<Raycast<'a>>,
    pub pivot_floor: Option<f64>,
    pub state: CamState,
}

pub struct EotbCamera {
    offset: bool,
    offset_scroll: f64,
    mirror: bool,
    mirror_original: bool,
    mirror_timer: f64,
    pos_current: [f64; 3],
    pos_target: [f64; 3],
    bounds: [f64; 3],
    cfg: CameraSettings,
    pending: i32,
    last_eye: [f64; 3],
    last_dt: f64,
    last_state: CamState,
    forced_apply: bool,
    prev: Option<ToggleFlags>,
    auto_pov_switch: bool,
    started: bool,
    spell_hands_enabled: bool,
    sea_reach: f64,
    is_sailing: bool,
    boat: Option<Boat>,
    loaded: Option<BTreeMap<String, String>>,
    events: Vec<CameraEvent>,
}

impl Default for EotbCamera {
    fn default() -> Self {
        Self::new()
    }
}

impl EotbCamera {
    pub fn new() -> Self {
        let cfg = read_camera_settings(None);
        Self {
            offset: false,
            offset_scroll: 0.0,
            mirror: false,
            mirror_original: false,
            mirror_timer: 0.0,
            pos_current: [0.0; 3],
            pos_target: [0.0; 3],
            bounds: [BOUNDS_INITIAL; 3],
            auto_pov_switch: cfg.auto_pov_switch,
            cfg,
            pending: 0,
            last_eye: [0.0; 3],
            last_dt: 0.0,
            last_state: CamState::default(),
            forced_apply: false,
            prev: None,
            started: false,
            spell_hands_enabled: true,
            sea_reach: 0.0,
            is_sailing: false,
            boat: None,
            loaded: None,
            events: Vec::new(),
        }
    }

    pub fn mode(&self) -> &'static str {
        if self.offset {
            "third"
        } else {
            "first"
        }
    }
    pub fn third_person(&self) -> bool {
        self.offset
    }
    pub fn scroll(&self) -> f64 {
        self.offset_scroll
    }
    pub fn mirrored(&self) -> bool {
        self.mirror
    }
    pub fn bounds(&self) -> [f64; 3] {
        self.bounds
    }
    pub fn settings(&self) -> &CameraSettings {
        &self.cfg
    }
    pub fn pending_clicks(&self) -> i32 {
        self.pending
    }
    pub fn spell_hands_enabled(&self) -> bool {
        self.spell_hands_enabled
    }
    pub fn auto_armed(&self) -> bool {
        self.auto_pov_switch
    }
    pub fn started(&self) -> bool {
        self.started
    }
    pub fn previous(&self) -> Option<ToggleFlags> {
        self.prev
    }
    /// The events queued since the last drain.
    pub fn drain_events(&mut self) -> Vec<CameraEvent> {
        std::mem::take(&mut self.events)
    }

    /// OnUpdateSailing: setting sail takes the boat's mesh (its bounds and flag); leaving it keeps nothing new.
    pub fn on_update_sailing(&mut self, sailing: bool, boat: Option<Boat>) {
        self.is_sailing = sailing;
        if !sailing {
            self.events.push(CameraEvent::Log("EYE OF THE BEHOLDER - WE HAVE STOPPED SAILING!"));
            return;
        }
        self.events.push(CameraEvent::Log("EYE OF THE BEHOLDER - WE ARE NOW SAILING!"));
        self.boat = boat;
    }
    /// setComeSailAway: a new session for the boat (the mod on or off).
    pub fn reset_sailing(&mut self) {
        self.is_sailing = false;
        self.boat = None;
    }
    pub fn is_sailing(&self) -> bool {
        self.is_sailing
    }

    pub fn set_sea_reach(&mut self, metres: f64) {
        self.sea_reach = if metres.is_finite() && metres > 0.0 { metres } else { 0.0 };
    }

    /// posOffset: boat, mount, weapon, then the base arm; the base alone scales by the riding offset.
    pub fn pos_offset(&self, state: &CamState) -> [f64; 3] {
        let m = if self.mirror { -1.0 } else { 1.0 };
        let c = &self.cfg;
        if c.boat.enabled && self.is_sailing {
            return [m * c.boat.x, c.boat.y, c.boat.z - self.offset_scroll];
        }
        if c.mount.enabled && state.riding {
            return [m * c.mount.x, c.mount.y, c.mount.z - self.offset_scroll];
        }
        if c.weapon.enabled && state.weapon_ready {
            return [m * c.weapon.x, c.weapon.y, c.weapon.z - self.offset_scroll];
        }
        let r = if state.riding { c.riding } else { 0.0 };
        if self.mirror {
            return [-c.x, c.y, c.z + c.z * r - self.offset_scroll];
        }
        [c.x, c.y + c.y * r, c.z + c.z * r - self.offset_scroll]
    }

    fn check_bounds(&mut self, origin: [f64; 3], state: &CamState, yaw: f64, pitch: f64, raycast: Option<Raycast>) {
        let Basis { right, up, forward } = eye_basis(yaw, pitch);
        let axis = |this: &Self, i: usize, base: [f64; 3]| -> Option<f64> {
            let off = this.pos_offset(state);
            if off[i] == 0.0 {
                return None;
            }
            let dir = if off[i] < 0.0 { [-base[0], -base[1], -base[2]] } else { base };
            let len = (off[i] * 2.0).abs() + EYE_RADIUS;
            let hit = raycast.and_then(|r| r(origin, dir, len));
            Some(match hit {
                Some(h) if h < len => h - EYE_RADIUS * 2.0,
                _ => len,
            })
        };
        let bx = axis(self, 0, right);
        if let Some(b) = bx {
            self.bounds[0] = b;
        }
        if bx.is_some()
            && self.cfg.mirror_auto
            && self.bounds[0].abs() < self.pos_offset(state)[0].abs() / 2.0 + EYE_RADIUS
        {
            self.mirror = !self.mirror;
            if self.cfg.mirror_time > 0.0 {
                self.mirror_timer = 0.0;
            }
        }
        if let Some(b) = axis(self, 1, up) {
            self.bounds[1] = b;
        }
        if let Some(b) = axis(self, 2, forward) {
            self.bounds[2] = b;
        }
    }

    fn set_vector_bounds(&self, v: [f64; 3], state: &CamState) -> [f64; 3] {
        let off = self.pos_offset(state);
        let mut out = v;
        for i in 0..3 {
            let bound = self.bounds[i];
            if off[i] == 0.0 {
                continue;
            }
            if off[i] < 0.0 {
                if out[i] < -bound {
                    out[i] = -bound;
                }
            } else if out[i] > bound {
                out[i] = bound;
            }
        }
        out
    }

    /// ToggleOffset, whole.
    pub fn toggle_offset(&mut self, on: bool) -> bool {
        if on {
            self.offset_scroll = 0.0;
            self.pos_current = self.last_eye;
            self.events.push(CameraEvent::Billboard { active: self.cfg.billboard, first_person: false });
            self.spell_hands_enabled = false;
        } else {
            self.events.push(CameraEvent::TorchDefault);
            if self.cfg.first_person_billboard > 0.0 {
                self.events.push(CameraEvent::Billboard { active: self.cfg.billboard, first_person: true });
            } else {
                self.events.push(CameraEvent::Billboard { active: false, first_person: false });
            }
            self.spell_hands_enabled = true;
        }
        self.offset = on;
        self.events.push(CameraEvent::Offset(on));
        self.offset
    }

    fn revert_mirror(
        &mut self,
        head_local: [f64; 3],
        feet: [f64; 3],
        state: &CamState,
        yaw: f64,
        raycast: Option<Raycast>,
    ) {
        if self.pos_offset(state)[0] == 0.0 {
            return;
        }
        if self.mirror == self.mirror_original || self.cfg.mirror_time <= 0.0 {
            return;
        }
        if self.mirror_timer <= self.cfg.mirror_time {
            self.mirror_timer += self.last_dt;
            return;
        }
        let t = self.pos_target;
        let mut local = body_vector([t[0] - feet[0], t[1] - feet[1], t[2] - feet[2]], -yaw);
        local[0] = head_local[0];
        let origin = add(feet, body_vector(local, yaw));
        let off = self.pos_offset(state);
        let right = [v8math::cos(yaw), 0.0, -v8math::sin(yaw)];
        let dir = if off[0] < 0.0 { right } else { [-right[0], -right[1], -right[2]] };
        let len = (off[0] * 2.0).abs() + EYE_RADIUS;
        match raycast.and_then(|r| r(origin, dir, len)) {
            Some(hit) if hit < len => {
                if hit < off[0].abs() / 2.0 + EYE_RADIUS {
                    self.mirror_timer = 0.0;
                } else {
                    self.mirror = self.mirror_original;
                }
            }
            _ => self.mirror = self.mirror_original,
        }
    }

    /// LoadSettings: the fields, the derived auto switch when its section changed, and ToggleOffset re-run when the
    /// Camera, Graphics, Animation or Compatibility section changed.
    pub fn load_settings(&mut self, get: Option<SettingsGet>) -> &CameraSettings {
        let sections = section_values(get);
        let was = self.loaded.take();
        let changed = |s: &str| was.as_ref().is_none_or(|w| w.get(s) != sections.get(s));
        let auto_changed = changed("AutoTogglePerspective");
        let toggle = ["Camera", "Graphics", "Animation", "Compatibility"].iter().any(|s| changed(s));
        self.loaded = Some(sections);
        self.cfg = read_camera_settings(get);
        if auto_changed {
            self.auto_pov_switch = self.cfg.auto_pov_switch;
        }
        if toggle {
            self.events.push(CameraEvent::Reload);
            self.toggle_offset(self.offset);
        }
        &self.cfg
    }

    fn apply_row(&mut self, row: i32) -> bool {
        if row == auto_toggle::FIRST_PERSON && self.offset {
            self.toggle_offset(false);
        } else if row == auto_toggle::THIRD_PERSON && !self.offset {
            self.toggle_offset(true);
        }
        self.offset
    }

    fn on_game_start(&mut self, inside: bool) -> bool {
        if self.auto_pov_switch {
            let row = self.cfg.auto[if inside { "OnTransitionInterior" } else { "OnTransitionExterior" }];
            self.apply_row(row);
            return self.offset;
        }
        self.toggle_offset(self.cfg.start_in_third)
    }

    /// Start: once a boot; the fields the constructor would set put back, then ToggleOffset(StartInThirdPerson).
    pub fn start(&mut self) -> bool {
        if self.started {
            return self.offset;
        }
        self.started = true;
        self.mirror = false;
        self.mirror_original = false;
        self.mirror_timer = 0.0;
        self.offset_scroll = 0.0;
        self.bounds = [BOUNDS_INITIAL; 3];
        self.prev = None;
        self.toggle_offset(self.cfg.start_in_third)
    }
    pub fn on_new_game(&mut self, inside: bool) -> bool {
        self.on_game_start(inside)
    }
    pub fn on_load(&mut self, inside: bool) -> bool {
        self.on_game_start(inside)
    }
    /// OnPositionUpdate: the floating origin moved; the smoothing re-seeds.
    pub fn on_position_update(&mut self, d: [f64; 3]) {
        self.pos_current = add(self.pos_current, d);
        self.pos_target = add(self.pos_target, d);
        self.last_eye = add(self.last_eye, d);
    }
    /// The door rows: `kind` "Interior" or "Exterior".
    pub fn transition(&mut self, kind: &str) -> bool {
        let row = self.cfg.auto.get(&format!("OnTransition{kind}")).copied();
        match row {
            Some(r) if self.auto_pov_switch => self.apply_row(r),
            _ => self.offset,
        }
    }
    pub fn transition_decides(&self, kind: &str) -> bool {
        let row = self.cfg.auto.get(&format!("OnTransition{kind}")).copied();
        self.auto_pov_switch && matches!(row, Some(auto_toggle::FIRST_PERSON) | Some(auto_toggle::THIRD_PERSON))
    }
    /// ToggleInput: arm or disarm the table; an arming forces the fan-out this frame.
    pub fn toggle_auto(&mut self) -> bool {
        self.auto_pov_switch = !self.auto_pov_switch;
        if self.auto_pov_switch {
            self.forced_apply = true;
        }
        if self.cfg.debug_messages {
            self.events.push(CameraEvent::Popup(if self.auto_pov_switch {
                AUTO_TOGGLE_ARMED
            } else {
                AUTO_TOGGLE_DISARMED
            }));
        }
        self.auto_pov_switch
    }
    /// SwitchShoulder: mirrors X and re-bases the revert; gated by a zero X offset.
    pub fn switch_shoulder(&mut self) -> bool {
        if self.pos_offset(&self.last_state.clone())[0] == 0.0 {
            return self.mirror;
        }
        self.mirror = !self.mirror;
        self.mirror_original = self.mirror;
        self.mirror
    }
    /// The wheel, queued: positive toward the player.
    pub fn wheel(&mut self, clicks: i32) -> bool {
        if clicks == 0 {
            return false;
        }
        self.pending += clicks;
        true
    }

    /// Update's ladder and LateUpdate's table, once a frame. A settings change is the caller's load_settings.
    pub fn tick(&mut self, state: &CamState) -> bool {
        self.last_state = *state;
        let clicks = self.pending;
        self.pending = 0;
        let now = ToggleFlags {
            transformed: state.transformed,
            riding: state.riding,
            spellcasting: state.spellcasting,
            sheathed: state.sheathed.unwrap_or(!state.weapon_ready),
            ranged: state.using_bow,
        };
        if self.auto_pov_switch {
            for row in auto_toggle_rows(&now, self.prev.as_ref(), self.forced_apply) {
                let r = self.cfg.auto[row];
                self.apply_row(r);
            }
        }
        self.forced_apply = false;
        self.prev = Some(now);
        if !self.cfg.scrollable {
            return self.offset;
        }
        let z = self.pos_offset(state)[2];
        let near_end = -self.cfg.min_z;
        if !self.offset {
            if clicks < 0 {
                self.toggle_offset(true);
                self.offset_scroll = 0.0;
            }
            return self.offset;
        }
        let far = if self.sea_reach > -MAX_Z && !(self.cfg.boat.enabled && self.is_sailing) {
            -self.sea_reach
        } else {
            MAX_Z
        };
        let base_dist = -(z + self.offset_scroll);
        if far < MAX_Z && clicks != 0 && (-z > base_dist + 1e-6 || (clicks < 0 && -z >= base_dist - 1e-6)) {
            self.offset_scroll +=
                z + sea_zoom_step(-z, if clicks > 0 { 1.0 } else { -1.0 }, base_dist.min(-MAX_Z), -far);
            return self.offset;
        }
        if clicks > 0 {
            self.offset_scroll -= self.cfg.increment;
        } else if clicks < 0 {
            self.offset_scroll += self.cfg.increment;
        }
        if z < far {
            self.offset_scroll = -far + (self.pos_offset(state)[2] + self.offset_scroll);
        } else if z > near_end {
            self.toggle_offset(false);
        }
        self.offset
    }

    /// The frame's eye: the target and its smoothing, the minimum-distance floor and the line-of-sight cast.
    pub fn eye(&mut self, e: &EyeIn) -> EyeOut {
        self.last_eye = e.fp_eye;
        self.last_dt = e.dt;
        if !self.offset {
            return EyeOut { eye: e.fp_eye, third_person: false, distance: 0.0, focal: None, look: None };
        }
        let state = &e.state;
        let (feet, yaw, pitch) = (e.feet, e.yaw, e.pitch);
        let head_local = [0.0, e.fp_eye[1].max(e.pivot_floor.unwrap_or(f64::NEG_INFINITY)) - feet[1], 0.0];
        let origin = add(feet, body_vector(head_local, yaw));
        self.revert_mirror(head_local, feet, state, yaw, e.raycast);
        self.check_bounds(origin, state, yaw, pitch, e.raycast);
        let boat = if self.is_sailing && self.cfg.boat.enabled { self.boat } else { None };
        if let Some(b) = boat {
            let off = self.set_vector_bounds(self.pos_offset(state), state);
            let ext = b.extents[0].abs().max(b.extents[1].abs()).max(b.extents[2].abs());
            let reach = eye_vector([off[0] * ext, off[1] * ext, off[2] * ext], yaw, pitch);
            self.pos_target = if self.cfg.boat_target == 1.0 {
                add(b.flag_position.unwrap_or(b.position), reach)
            } else {
                add(add(b.position, b.center_local), reach)
            };
        } else {
            self.pos_target =
                add(origin, eye_vector(self.set_vector_bounds(self.pos_offset(state), state), yaw, pitch));
        }
        let mut s = self.cfg.speed;
        if self.cfg.dampen != 0.0 {
            s = (self.cfg.speed * dist(self.pos_current, self.pos_target)) / self.cfg.dampen;
        }
        self.pos_current = move_towards(self.pos_current, self.pos_target, e.dt * s);
        let min_z = self.pos_offset(state)[2] * self.cfg.min_z;
        if self.cfg.min_z != 0.0 && self.bounds[2] > min_z.abs() {
            let c = self.pos_current;
            let mut local = body_vector([c[0] - feet[0], c[1] - feet[1], c[2] - feet[2]], -yaw);
            if local[2] > min_z {
                local[2] = min_z;
            }
            self.pos_current = add(feet, body_vector(local, yaw));
        }
        if let Some(rc) = e.raycast {
            let c = self.pos_current;
            let d = [c[0] - origin[0], c[1] - origin[1], c[2] - origin[2]];
            let len = hypot3(d[0], d[1], d[2]);
            if len > 1e-6 {
                let dir = [d[0] / len, d[1] / len, d[2] / len];
                if let Some(hit) = rc(origin, dir, len + EYE_RADIUS * 2.0) {
                    if hit < len + EYE_RADIUS * 2.0 {
                        let keep = (hit - EYE_RADIUS * 2.0).max(0.0);
                        self.pos_current =
                            [origin[0] + dir[0] * keep, origin[1] + dir[1] * keep, origin[2] + dir[2] * keep];
                    }
                }
            }
        }
        EyeOut {
            eye: self.pos_current,
            third_person: true,
            distance: dist(self.pos_current, origin),
            focal: Some(origin),
            look: None,
        }
    }
}
