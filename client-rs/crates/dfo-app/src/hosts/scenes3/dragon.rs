//! My tamed dragon (src/scenes/dragonKeepHost.js `createDragonKeep`) and my dragon under me as the world sees it
//! (src/scenes/dragonViewHost.js `createDragonViewHost`). The keep's law (systems/dragon/dragonKeep.js: where it waits,
//! its name, its bags, its upkeep) is the server's: each door here leaves as a request. The ride's view is dfo-hosts
//! `foes::dragon`'s: the camera's seat over my feet and how far my aura stands over them.
//!
//! The keep is read off the save each frame ([`DragonKeepHost::read`]) and its doors pressed off the activation ray
//! on the waiting dragon ([`DragonKeepHost::press`], by the interaction mode as HCC's horse is).
//!
//! The dragons' bodies are drawn by crate::world::sections's mounts: [`DragonView::pose`] (mine under me) and
//! [`DragonKeepHost::shown_feet`] (mine waiting or flying) are their rows.

use dfo_events::dragon::body::{DRAGON_BODY_H, DRAGON_BODY_R};
use dfo_events::dragon::keep::{
    dragon_keep_name, dragon_keep_text, keep_flight_at, keep_shown_at, DragonKeep, DRAGON_AWAY, DRAGON_RIDDEN,
    DRAGON_WAIT_BACK_M,
};
use dfo_events::dragon::words::dragon_name;
use dfo_hosts::foes::dragon::{dragon_aura_lift, dragon_seat_over, DRAGON_MOVING_MPS};
use dfo_intent::Intent;
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};
use serde_json::Value;

/// dragonKeepHost.js DRAGON_KEEP_REACH: its press reaches this far off its body's box (m).
pub const DRAGON_KEEP_REACH: f64 = 4.0;

/// The door the name prompt's answer is asked of (the client hands its text to [`DragonKeepHost::named`]).
pub const DRAGON_NAME_DOOR: &str = "dragonName";

/// The interaction mode a press is made in (activate.js ACTIVATE_MODE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeepMode {
    Grab,
    Steal,
    Talk,
    Info,
}

use super::{ask, HostOut};

/// The keep's doors (`door`): ride, call, send away, rename, open the bags.
#[derive(Debug, Default)]
pub struct DragonKeepHost {
    last_feet: Option<[f64; 3]>,
    was_riding: bool,
    /// The way the player last moved (rad): the dragon is called down behind it.
    pub heading: f64,
    /// The keep as the save holds it (`entity.dragonKeep`), None with no dragon held.
    pub keep: Option<DragonKeep>,
    /// The held dragon's look (`dragonLookOfItem`: 1 the Aetherbright).
    pub look: f64,
    /// The others' dragons as heard (`peers`), by owner.
    pub peers: std::collections::BTreeMap<String, PeerKeep>,
    /// `openNamePrompt`: the name box asked for, with the name it holds, for the client to open.
    pub naming: Option<String>,
}

impl DragonKeepHost {
    /// `tick()`: the player's way kept from their feet (a step over 0.3 m turns it).
    pub fn tick(&mut self, feet: Option<[f64; 3]>) {
        let Some(f) = feet else { return };
        let moved = self.last_feet.map(|l| (f[0] - l[0]).hypot(f[2] - l[2]));
        if let (Some(d), Some(l)) = (moved, self.last_feet) {
            if d > 0.3 {
                self.heading = (f[0] - l[0]).atan2(f[2] - l[2]);
            }
        }
        if moved.is_none_or(|d| d > 0.3) {
            self.last_feet = Some(f);
        }
    }

    /// `tick`'s mount and dismount: the keep the save takes now, None when it stands as it was. Mounted, it is
    /// ridden and the last mount; got down, it waits DRAGON_WAIT_BACK_M behind my last feet (native off the ground's
    /// `origin` pixel), or is away with nowhere it was left; on a horse or a cart it is not the last mount.
    pub fn mount_seen(&mut self, riding: bool, other_ride: bool, origin: Option<(i32, i32)>) -> Option<Value> {
        let k = self.keep.as_ref()?;
        let was_riding = std::mem::replace(&mut self.was_riding, riding);
        let mut put = None;
        if riding && k.where_ != DRAGON_RIDDEN {
            put = Some(k.ridden());
        } else if !riding && k.where_ == DRAGON_RIDDEN {
            put = Some(match (self.last_feet.filter(|_| was_riding), origin) {
                (Some(f), Some(o)) => {
                    let h = self.heading;
                    let (x, z) = (f[0] - h.sin() * DRAGON_WAIT_BACK_M, f[2] - h.cos() * DRAGON_WAIT_BACK_M);
                    let (cx, cz) = map_pixel_to_world_coords(o.0, o.1);
                    k.left(x * SCENE_MAP_RATIO + cx, z * SCENE_MAP_RATIO + cz, h)
                }
                _ => DragonKeep { where_: DRAGON_AWAY.into(), flight: None, ..k.clone() },
            });
        }
        if other_ride {
            put = Some(put.as_ref().unwrap_or(k).not_last());
        }
        let put = put.filter(|p| p != k)?;
        let saved = put.saved();
        self.keep = Some(put);
        Some(saved)
    }

    /// `keep()`: the save's keep (a fresh one for a dragon that has none), None with no dragon in the pack.
    pub fn read(&mut self, entity: Option<&Value>) {
        let items = entity.and_then(|e| e["items"].as_array());
        let mount = items.and_then(|i| dfo_events::dragon::mount::dragon_mount_of(i));
        let held = mount.is_some();
        self.look = mount.map_or(0.0, dfo_events::dragon::mount::dragon_look_of_item);
        self.keep = entity.filter(|_| held).map(|e| DragonKeep::restored(&e["dragonKeep"], &|it| it.clone()));
    }

    /// Where the waiting dragon stands in the scene (streamingWorld.js localFromWorld off the ground's `origin`
    /// pixel), its feet on `ground`; None where it does not stand still.
    pub fn waiting_feet(
        &self,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        now: f64,
    ) -> Option<[f64; 3]> {
        self.shown_feet(origin, ground, now).filter(|s| !s.1).map(|s| s.0)
    }

    /// `mineShown`: its feet as it shows at `now` (`back` metres behind its spot along its facing, `up` over the
    /// ground while it flies) and whether it flies; None where nothing shows.
    pub fn shown_feet(
        &self,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        now: f64,
    ) -> Option<([f64; 3], bool)> {
        let k = self.keep.as_ref()?;
        let s = keep_shown_at(Some(k), now)?.shape;
        let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
        let (x0, z0) = ((k.nx - cx) / SCENE_MAP_RATIO, (k.nz - cz) / SCENE_MAP_RATIO);
        let (x, z) = (x0 - k.yaw.sin() * s.back, z0 - k.yaw.cos() * s.back);
        Some(([x, ground(x, z).unwrap_or(0.0) + s.up, z], s.moving))
    }

    /// `targets` and `activate(key, distance, mode)`: an Activate on the waiting dragon's box. Out of reach says so;
    /// in reach the mode picks the door (Info names it, Steal opens its bags, Talk sends it away, else ride).
    /// Answers whether the press was the dragon's.
    #[allow(clippy::too_many_arguments)] // the ray, the mode and the place, as activate.js hands them
    pub fn press(
        &mut self,
        intents: &[Intent],
        mode: KeepMode,
        eye: [f64; 3],
        fwd: [f64; 3],
        feet: Option<[f64; 3]>,
        wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
        out: &mut HostOut,
    ) -> bool {
        let (Some(f), Some(k)) = (feet, self.keep.as_ref()) else { return false };
        let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if l <= 0.0 || !intents.contains(&Intent::Activate) {
            return false;
        }
        let dir = fwd.map(|v| v / l);
        let b = (
            [f[0] - DRAGON_BODY_R, f[1], f[2] - DRAGON_BODY_R],
            [f[0] + DRAGON_BODY_R, f[1] + DRAGON_BODY_H, f[2] + DRAGON_BODY_R],
        );
        // its box is on the ray's reach (RAY_DISTANCE), no wall nearer
        let Some(t) = crate::hosts::interior::doors::ray_aabb(eye, dir, b)
            .filter(|&t| t <= dfo_hosts::decor_base::RAY_DISTANCE && wall(eye, dir, t) >= t)
        else {
            return false;
        };
        let name = dragon_keep_name(Some(&k.name));
        if t > DRAGON_KEEP_REACH {
            out.says.push(dragon_keep_text("tooFar", &name));
            return true;
        }
        match mode {
            KeepMode::Info => self.naming = Some(k.name.clone()),
            KeepMode::Steal => self.door("bags", None, out),
            KeepMode::Talk => self.door("away", None, out),
            KeepMode::Grab => self.door("ride", None, out),
        }
        true
    }

    /// The name box's answer (`rename`): an empty name keeps the one it has (HCC's ResolveHorseNameInput).
    pub fn named(&mut self, text: &str, out: &mut HostOut) {
        let Some(k) = self.keep.as_ref() else { return };
        let n = dfo_events::dragon::keep::normalize_dragon_name(Some(text));
        let n = if n.is_empty() { k.name.clone() } else { n };
        if n.is_empty() {
            out.says.push(dragon_keep_text("nameless", ""));
        } else {
            self.door("rename", Some(&n), out);
        }
    }

    /// A door pressed: `verb` one of ride, call, away, rename (with the new name), bags.
    pub fn door(&mut self, verb: &str, name: Option<&str>, out: &mut HostOut) {
        let mut args = vec![self.heading.to_string()];
        args.extend(name.map(str::to_owned));
        out.intents.push(ask("dragon", verb, args));
    }
}

/// Another's dragon as their word said it (validDragonKeepRecord), its spot in my scene, heard at my clock (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct PeerKeep {
    pub spot: [f64; 3],
    pub yaw: f64,
    pub kind: Option<String>,
    pub age: f64,
    pub look: f64,
    pub name: String,
    pub heard_at: f64,
}

impl PeerKeep {
    /// `peerShown`: its feet at `t` (its flight run on from the age it was heard at) and whether it flies; None
    /// once it has flown off.
    pub fn shown(&self, t: f64) -> Option<([f64; 3], bool)> {
        let fl = self.kind.as_deref().and_then(|k| keep_flight_at(k, self.age + (t - self.heard_at)));
        if self.kind.as_deref() == Some("out") && fl.is_none() {
            return None;
        }
        let (back, up) = fl.map_or((0.0, 0.0), |f| (f.back, f.up));
        let p = self.spot;
        Some(([p[0] - self.yaw.sin() * back, p[1] + up, p[2] - self.yaw.cos() * back], fl.is_some()))
    }
}

impl DragonKeepHost {
    /// `peer(owner, raw, toScene)`: another's word kept (null or a bad record forgets theirs); `to_scene` turns the
    /// wire's spot into mine, None where it cannot stand (indoors).
    pub fn peer(&mut self, owner: &str, raw: &Value, to_scene: &dyn Fn([f64; 3]) -> Option<[f64; 3]>, now: f64) {
        let r = dfo_events::dragon::keep_wire::valid_dragon_keep_record(raw);
        let spot = r.as_ref().and_then(|r| {
            let p = r["spot"].as_array()?;
            to_scene([p[0].as_f64()?, p[1].as_f64()?, p[2].as_f64()?])
        });
        let (Some(r), Some(spot), false) = (r, spot, owner.is_empty()) else {
            self.peers.remove(owner);
            return;
        };
        let keep = PeerKeep {
            spot,
            yaw: r["yaw"].as_f64().unwrap_or(0.0),
            kind: r["kind"].as_str().map(str::to_owned),
            age: r["age"].as_f64().unwrap_or(0.0),
            look: r["look"].as_f64().unwrap_or(0.0),
            name: r["name"].as_str().unwrap_or("").to_owned(),
            heard_at: now,
        };
        self.peers.insert(owner.to_owned(), keep);
    }

    /// `activate` on another's: a press within reach of its box on the ground says its name (theirs yield to the
    /// rest, so only a ray that met nothing else asks). Answers whether it was pressed.
    pub fn press_peer(
        &self,
        intents: &[Intent],
        eye: [f64; 3],
        fwd: [f64; 3],
        now: f64,
        wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
        out: &mut HostOut,
    ) -> bool {
        let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        if l <= 0.0 || !intents.contains(&Intent::Activate) {
            return false;
        }
        let dir = fwd.map(|v| v / l);
        let hit = self.peers.values().filter_map(|p| {
            let f = p.shown(now).filter(|s| !s.1)?.0;
            let b = (
                [f[0] - DRAGON_BODY_R, f[1], f[2] - DRAGON_BODY_R],
                [f[0] + DRAGON_BODY_R, f[1] + DRAGON_BODY_H, f[2] + DRAGON_BODY_R],
            );
            let t = crate::hosts::interior::doors::ray_aabb(eye, dir, b)?;
            (t <= DRAGON_KEEP_REACH && wall(eye, dir, t) >= t).then_some((t, p))
        });
        let Some((_, p)) = hit.min_by(|a, b| a.0.total_cmp(&b.0)) else { return false };
        let name = if p.name.is_empty() { dragon_name(p.look == 1.0).to_owned() } else { p.name.clone() };
        out.says.push(name);
        true
    }
}

/// My dragon under me, drawn in the world while the camera is out of my head.
#[derive(Debug, Default)]
pub struct DragonView {
    ridden: bool,
    /// The ridden dragon's look (1 the Aetherbright).
    pub look: f64,
    shown: bool,
    last_feet: Option<[f64; 3]>,
    /// The sprite's drawn height (m), kept from the last frame it stood.
    pub height: f64,
    /// The drawn record ("record#frame"), set by the sprite drawer.
    pub record: String,
    /// Its pose this frame: feet, yaw and whether it walks.
    pub pose: Option<([f64; 3], f64, bool)>,
}

impl DragonView {
    /// `ride(player, items)`: the look of the dragon I ride (None on none); answers the camera's seat over my feet
    /// (0 on none).
    pub fn ride(&mut self, look: Option<f64>) -> f64 {
        self.ridden = look.is_some();
        self.look = look.unwrap_or(0.0);
        if self.ridden {
            dragon_seat_over(self.height)
        } else {
            0.0
        }
    }

    /// `frame(feet, yaw, eye, dt)`: `third` the camera out of my head.
    pub fn frame(&mut self, feet: [f64; 3], yaw: f64, third: bool, dt: f64) {
        self.shown = self.ridden && third;
        if !self.shown {
            self.last_feet = None;
            self.pose = None;
            return;
        }
        let speed = match self.last_feet {
            Some(l) if dt > 0.0 => {
                ((feet[0] - l[0]).powi(2) + (feet[1] - l[1]).powi(2) + (feet[2] - l[2]).powi(2)).sqrt() / dt
            }
            _ => 0.0,
        };
        self.last_feet = Some(feet);
        self.pose = Some((feet, yaw, speed > DRAGON_MOVING_MPS));
    }

    pub fn shown(&self) -> bool {
        self.shown
    }

    /// `auraLift()`: how far over my feet my aura stands this frame (m).
    pub fn aura_lift(&self) -> f64 {
        if self.shown {
            dragon_aura_lift(self.height, &self.record)
        } else {
            0.0
        }
    }
}

/// The arm as the dragon's camera asks it: no Morrowind rig stands in the app, so only the dragon under me lets the
/// view out of the head (mwView.js on a dragon: DRAGON-POV).
struct DragonArm {
    on: bool,
}

impl dfo_fpview::mw_view::ViewArm for DragonArm {
    fn can_third_person(&self) -> bool {
        self.on
    }
    fn upper_body_ready(&self) -> bool {
        true
    }
    fn standing_in(&self) -> bool {
        false
    }
    fn set_view_mode(&mut self, mode: &str) -> bool {
        mode == "first" || self.on
    }
    fn race_height_scale(&self) -> f64 {
        1.0
    }
    fn shoulder_stance(&self) -> Option<&'static str> {
        None
    }
}

/// The camera out of my head on my dragon (src/player/mwView.js `mwViewFrame` with `dragon`, and its wheel): the
/// wheel takes the view out about the rider's seat and back in; off the dragon it is always in the head.
// shortcut: only the dragon's seat lets the view out (no Morrowind rig or sprite body is drawn in the app); give the
// arm the rig's word once a body stands.
pub struct DragonCam {
    view: dfo_fpview::mw_view::MwView,
    /// The rider's seat over my feet (m) from the ride's last frame, 0 off a dragon.
    pub seat: f64,
    last: Option<std::time::Instant>,
}

impl Default for DragonCam {
    fn default() -> Self {
        let mut view = dfo_fpview::mw_view::MwView::new();
        view.eotb_enabled = false;
        DragonCam { view, seat: 0.0, last: None }
    }
}

impl std::fmt::Debug for DragonCam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DragonCam").field("seat", &self.seat).finish()
    }
}

impl DragonCam {
    /// `mwViewWheel(deltaY)` on the dragon: answers whether the wheel was the camera's.
    pub fn wheel(&mut self, dy: f64) -> bool {
        self.seat > 0.0 && self.view.wheel(&DragonArm { on: true }, dy)
    }

    /// Whether the view is out of my head now.
    pub fn third(&self) -> bool {
        self.seat > 0.0 && self.view.mw.third_person()
    }

    /// The frame's eye (`mwViewFrame`): out of my head on the dragon, None in it. `ray` the place's
    /// (origin, dir, max) distance, None for nothing to stop the camera.
    pub fn frame(
        &mut self,
        fp_eye: [f64; 3],
        yaw: f64,
        pitch: f64,
        ray: Option<dfo_fpview::eotb::camera::Raycast<'_>>,
    ) -> Option<[f64; 3]> {
        let now = std::time::Instant::now();
        let dt = self.last.map_or(0.0, |l| now.duration_since(l).as_secs_f64().min(0.25));
        self.last = Some(now);
        let mut arm = DragonArm { on: self.seat > 0.0 };
        if !arm.on {
            self.view.first_person(&mut arm);
            return None;
        }
        let feet = [fp_eye[0], fp_eye[1] - dfo_motor::motor::EYE_HEIGHT, fp_eye[2]];
        let f = dfo_fpview::mw_view::FrameIn {
            fp_eye,
            feet,
            yaw,
            pitch,
            dt,
            height_scale: None,
            raycast: ray,
            spherecast: None,
            eye_override: None,
            sea_reach: 0.0,
            pivot_floor: None,
            dragon: self.seat,
            seated: false,
            state: dfo_fpview::eotb::camera::CamState { riding: true, ..Default::default() },
            shoulder: "off",
            spire_camera: false,
            spire_shaft: None,
        };
        let out = self.view.frame(&mut arm, &f);
        out.third_person.then_some(out.eye)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_wheel_takes_the_view_out_only_on_the_dragon() {
        let mut c = DragonCam::default();
        assert!(!c.wheel(1.0), "on foot the wheel is not the camera's");
        assert_eq!(c.frame([0.0, 1.7, 0.0], 0.0, 0.0, None), None);
        c.seat = 2.0;
        assert!(c.wheel(1.0), "a notch out");
        let eye = c.frame([0.0, 1.7, 0.0], 0.0, 0.0, None).expect("out of the head");
        assert!(c.third() && (eye[0].abs() + eye[2].abs()) > 0.5, "behind the seat: {eye:?}");
        c.seat = 0.0;
        assert_eq!(c.frame([0.0, 1.7, 0.0], 0.0, 0.0, None), None);
        assert!(!c.third(), "off the dragon, back in the head");
    }

    #[test]
    fn the_waiting_dragon_off_the_save_is_pressed_by_the_mode() {
        let mut k = DragonKeepHost::default();
        let (cx, cz) = map_pixel_to_world_coords(-40, 300);
        let keep = json!({ "where": "waiting", "nx": cx + 20.0 * SCENE_MAP_RATIO, "nz": cz, "name": "Ember" });
        k.read(Some(&json!({ "items": [], "dragonKeep": keep })));
        assert!(k.keep.is_none(), "no dragon in the pack: no keep");
        let dragon = dfo_events::dragon::mount::DRAGON_MOUNT_TEMPLATE;
        k.read(Some(&json!({ "items": [{ "templateIndex": dragon }], "dragonKeep": keep })));
        let feet = k.waiting_feet((-40, 300), &|_, _| Some(2.0), 0.0);
        assert_eq!(feet, Some([20.0, 2.0, 0.0]), "past the Bay's west edge too");
        let flight = dfo_events::dragon::keep::KeepFlight { kind: "in".into(), at: 0.0 };
        k.keep.as_mut().unwrap().flight = Some(flight);
        let (fly, moving) = k.shown_feet((-40, 300), &|_, _| Some(2.0), 100.0).unwrap();
        assert!(moving && fly[1] > 2.0, "flying in, drawn in the air: {fly:?}");
        assert_eq!(k.waiting_feet((-40, 300), &|_, _| Some(2.0), 100.0), None, "no press on it in the air");
        k.keep.as_mut().unwrap().flight = None;
        let open = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        let mut out = HostOut::default();
        let far = [20.0, 3.5, -10.0];
        assert!(k.press(&[Intent::Activate], KeepMode::Grab, far, [0.0, 0.0, 1.0], feet, &open, &mut out));
        assert_eq!(out.says, vec![dragon_keep_text("tooFar", "Ember")]);
        let near = [20.0, 3.5, -6.0];
        assert!(k.press(&[Intent::Activate], KeepMode::Talk, near, [0.0, 0.0, 1.0], feet, &open, &mut out));
        assert_eq!(out.intents, vec![ask("dragon", "away", vec!["0".into()])]);
        assert!(k.press(&[Intent::Activate], KeepMode::Info, near, [0.0, 0.0, 1.0], feet, &open, &mut out));
        assert_eq!(k.naming.take().as_deref(), Some("Ember"), "the box opens on its name");
        k.named("  Ash ", &mut out);
        assert_eq!(out.intents[1], ask("dragon", "rename", vec!["0".into(), "Ash".into()]));
        k.named("", &mut out);
        assert_eq!(out.intents[2], ask("dragon", "rename", vec!["0".into(), "Ember".into()]), "keeps its name");
        assert!(!k.press(&[], KeepMode::Grab, near, [0.0, 0.0, 1.0], feet, &open, &mut out), "no press");
    }

    #[test]
    fn mounting_rides_the_keep_and_getting_down_leaves_it_behind_me() {
        let mut k = DragonKeepHost::default();
        let dragon = dfo_events::dragon::mount::DRAGON_MOUNT_TEMPLATE;
        k.read(Some(&json!({ "items": [{ "templateIndex": dragon }] })));
        assert_eq!(k.mount_seen(false, false, Some((-40, 300))), None, "away, on foot: as it was");
        let ridden = k.mount_seen(true, false, Some((-40, 300))).expect("mounted");
        assert_eq!((ridden["where"].as_str(), ridden["last"].as_bool()), (Some("ridden"), Some(true)));
        assert_eq!(k.mount_seen(true, false, Some((-40, 300))), None);
        k.tick(Some([0.0, 0.0, 0.0]));
        k.tick(Some([0.0, 0.0, 1.0]));
        let left = k.mount_seen(false, false, Some((-40, 300))).expect("got down");
        let (cx, cz) = map_pixel_to_world_coords(-40, 300);
        assert_eq!(left["where"], "waiting");
        assert!((left["nx"].as_f64().unwrap() - cx).abs() < 1e-6, "behind me along my way");
        assert!((left["nz"].as_f64().unwrap() - (cz - 6.0 * SCENE_MAP_RATIO)).abs() < 1e-6);
        assert_eq!(k.mount_seen(false, true, None).unwrap()["last"], false, "a horse ridden: not the last");
    }

    #[test]
    fn anothers_dragon_flies_in_from_its_heard_age_and_says_its_name_when_pressed() {
        let mut k = DragonKeepHost::default();
        let scene = |p: [f64; 3]| Some([p[0] - 100.0, p[1], p[2]]);
        k.peer("p1", &json!({ "p": [110.0, 2.0, 0.0], "yw": 0.0, "fl": [1, 6000], "n": "Ash" }), &scene, 0.0);
        let p = &k.peers["p1"];
        assert_eq!(p.spot, [10.0, 2.0, 0.0]);
        let (air, flying) = p.shown(500.0).unwrap();
        assert!(flying && air[1] > 2.0, "still coming: {air:?}");
        assert_eq!(p.shown(1500.0), Some(([10.0, 2.0, 0.0], false)), "landed");
        let open = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        let mut out = HostOut::default();
        assert!(k.press_peer(&[Intent::Activate], [10.0, 3.5, -5.0], [0.0, 0.0, 1.0], 1500.0, &open, &mut out));
        assert_eq!(out.says, vec!["Ash".to_string()]);
        k.peer("p1", &Value::Null, &scene, 2000.0);
        assert!(k.peers.is_empty(), "null forgets it");
    }

    #[test]
    fn the_keep_follows_my_way_and_the_view_shows_only_out_of_my_head() {
        let mut k = DragonKeepHost::default();
        k.tick(Some([0.0, 0.0, 0.0]));
        k.tick(Some([1.0, 0.0, 0.0]));
        assert!((k.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        let mut out = HostOut::default();
        k.door("call", None, &mut out);
        assert_eq!(out.intents.len(), 1);
        let mut v = DragonView::default();
        assert!(v.ride(Some(0.0)) > 0.0);
        v.frame([0.0; 3], 0.0, false, 0.016);
        assert!(!v.shown() && v.aura_lift() == 0.0);
        v.frame([0.0; 3], 0.0, true, 0.016);
        v.frame([1.0, 0.0, 0.0], 0.0, true, 0.1);
        assert!(v.shown() && v.pose.unwrap().2, "it walks at 10 m/s");
    }
}
