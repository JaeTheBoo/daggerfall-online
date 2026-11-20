//! The Weir Key's arch (`src/scenes/eliteGates/egArch.js`): the key's refusals, where the arch stands, its site on the
//! wire and back, a stranger's arch word read, and its life. The arch's draw and pool are the hosts'.

use dfo_events::elite::law::{eg_times, BreachRec};
use dfo_events::gate::law::{GATE_COLLAPSE_MS, GATE_RISE_MS};
use dfo_sysb::nr::portal_stone::{portal_place, Probe, PORTAL_GROUND_PROBE};
use dfo_wire::relay::law::core::sanitize_name;
use dfo_worldrules::made::{gate_landing_for, LandingAt, GATE_LANDING_M};
use serde_json::{json, Value};

use crate::js::{is_safe_integer, jsmath, round};

/// `EG_ARCH_SCALE`: the arch is the gate's stone at this scale. `GATE_HALF_W` (src/world/gate/gateModel.js) is its model's own.
pub const EG_ARCH_SCALE: f64 = 0.62;
const GATE_HALF_W: f64 = 7.7282;
pub const EG_ARCH_HALF_W: f64 = GATE_HALF_W * EG_ARCH_SCALE;
/// `EG_ARCH_CLEAR_M`: the room kept clear about its foot.
pub const EG_ARCH_CLEAR_M: f64 = 8.0;
/// `EG_ARCH_LANDING_M`: how far before the arch the opener lands.
pub const EG_ARCH_LANDING_M: f64 = GATE_LANDING_M * EG_ARCH_SCALE;

/// The host's facts egKeyRefusal reads (unset fields are JS undefined).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyFacts {
    pub online: bool,
    pub guest: bool,
    pub exterior: Option<bool>,
    pub hold: Option<String>,
    pub water: bool,
    pub aboard: bool,
    pub within: Option<String>,
    pub near_gate: bool,
    pub near_arch: bool,
    pub held: bool,
    pub opening: bool,
    pub shut: bool,
    pub room: Option<bool>,
}

/// `egKeyRefusal`: the first of the key's refusals that stands, in the page's order, or None.
pub fn eg_key_refusal(f: &KeyFacts) -> Option<String> {
    let s = |x: &str| Some(x.to_string());
    if !f.online {
        return s("The key is cold. Go online to turn it.");
    }
    if f.guest {
        return s("Sign in to open an Elite Breach.");
    }
    if f.exterior == Some(false) {
        return s("The key wants open sky.");
    }
    if let Some(h) = f.hold.as_deref().filter(|h| !h.is_empty()) {
        return s(match h {
            "duel" => "You cannot open a breach in a duel.",
            "siege" => "The wards of this battle hold the key cold.",
            "enemies" => "You cannot open a breach with enemies nearby.",
            "journey" => "You cannot open a breach while you travel.",
            _ => "You cannot turn the key right now.",
        });
    }
    if f.water {
        return s("The key will not turn in the water.");
    }
    if f.aboard {
        return s("The key will not turn aboard a boat.");
    }
    if let Some(w) = f.within.as_deref().filter(|w| !w.is_empty()) {
        return Some(format!("You cannot open a breach within {w}."));
    }
    if f.near_gate || f.near_arch {
        return s("Another breach stands near.");
    }
    if f.held {
        return s("You hold a breach already.");
    }
    if f.opening {
        return s("The Weir Key turns. The Spire answers.");
    }
    if f.shut {
        return s("The Spire's road is shut. Try again soon.");
    }
    if f.room == Some(false) {
        return s("There is no room for it here.");
    }
    None
}

/// An angle in (-PI, PI], as src/scenes/eliteGates/egArch.js turns it.
fn wrap_yaw(a: f64) -> f64 {
    jsmath::atan2(jsmath::sin(a), jsmath::cos(a))
}

/// `egArchPlace`: the Portal Stone's place ahead of the opener, the arch turned to face them, with EG_ARCH_CLEAR_M clear
/// about its foot and ground under both its feet - `(at, yaw)`, or Err("room").
pub fn eg_arch_place(
    feet: [f64; 3],
    yaw: f64,
    ground: Option<Probe>,
    wall: Option<Probe>,
) -> Result<([f64; 3], f64), &'static str> {
    let at = portal_place(feet, yaw, ground, wall).map_err(|_| "room")?;
    let arch_yaw = wrap_yaw(yaw + std::f64::consts::PI);
    let across = [jsmath::cos(arch_yaw), 0.0, -jsmath::sin(arch_yaw)];
    let along = [jsmath::sin(arch_yaw), 0.0, jsmath::cos(arch_yaw)];
    let o = [at[0], at[1] + 1.0, at[2]];
    if let Some(wall) = wall {
        for d in [across, along] {
            for s in [1.0, -1.0] {
                if wall(o, [d[0] * s, 0.0, d[2] * s], EG_ARCH_CLEAR_M).is_some_and(f64::is_finite) {
                    return Err("room");
                }
            }
        }
    }
    if let Some(ground) = ground {
        for s in [1.0, -1.0] {
            let fx = at[0] + across[0] * EG_ARCH_HALF_W * s;
            let fz = at[2] + across[2] * EG_ARCH_HALF_W * s;
            match ground([fx, at[1] + 1.0, fz], [0.0, -1.0, 0.0], PORTAL_GROUND_PROBE) {
                Some(d) if d.is_finite() && d <= PORTAL_GROUND_PROBE => {}
                _ => return Err("room"),
            }
        }
    }
    Ok((at, arch_yaw))
}

/// The arch's site on the wire: its pixel, its foot in that pixel's own frame, its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchSite {
    pub px: f64,
    pub py: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
}

fn r2(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// `egArchSite`: the scene point `at` less the pixel's translation `t`, to the centimetre; the turn to 1e-4.
pub fn eg_arch_site(at: [f64; 3], yaw: f64, px: f64, py: f64, t: [f64; 3]) -> ArchSite {
    ArchSite {
        px,
        py,
        x: r2(at[0] - t[0]),
        y: r2(at[1] - t[1]),
        z: r2(at[2] - t[2]),
        yaw: round(wrap_yaw(yaw) * 1e4) / 1e4,
    }
}
/// `egArchSceneAt`: the site's foot in this scene.
pub fn eg_arch_scene_at(site: &ArchSite, t: [f64; 3]) -> [f64; 3] {
    [t[0] + site.x, t[1] + site.y, t[2] + site.z]
}
/// `egArchLandingFor`: the opener's landing before the arch (gateLandingFor's law, EG_ARCH_LANDING_M out), as
/// `(pos, normal)`; None off the built ground.
pub fn eg_arch_landing_for(
    site: &ArchSite,
    pixel_translation: &dyn Fn(f64, f64) -> [f64; 3],
    height_at: &dyn Fn(f64, f64) -> f64,
) -> Option<([f64; 3], [f64; 3])> {
    let rec = LandingAt { day: None, yaw: Some(site.yaw), px: site.px, py: site.py, spot: [site.x, site.z] };
    gate_landing_for(&rec, pixel_translation, height_at, EG_ARCH_LANDING_M)
}

fn finite(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}
/// src/net/wire.js `egSite`: a site read whole, or None.
pub fn eg_site(s: &Value) -> Option<ArchSite> {
    let pix = |k: &str| s.get(k).and_then(Value::as_f64).filter(|v| v.fract() == 0.0 && v.abs() < 8192.0);
    let (px, py) = (pix("px")?, pix("py")?);
    let near = |k: &str| s.get(k).and_then(finite).filter(|v| v.abs() <= 1e7);
    let (x, y, z) = (near("x")?, near("y")?, near("z")?);
    let yaw = s.get("yaw").and_then(finite).filter(|v| v.abs() <= 8.0)?;
    Some(ArchSite { px, py, x, y, z, yaw })
}

fn run_of(s: &str, lo: usize, hi: usize, ok: impl Fn(char) -> bool) -> bool {
    (lo..=hi).contains(&s.chars().count()) && s.chars().all(ok)
}

/// A stranger's arch word, read: the breach, its opener's name and account, when it opened, its errand, its site and
/// the call's signature.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchWord {
    pub b: String,
    pub o: String,
    pub os: String,
    pub op: f64,
    pub ew: f64,
    pub site: ArchSite,
    pub sg: String,
}

/// `validEgArchWord`: the call's arch fields each in its law, or None (one field outside it refuses the word whole).
pub fn valid_eg_arch_word(r: &Value) -> Option<ArchWord> {
    if !r.is_object() {
        return None;
    }
    let st = |k: &str| r.get(k).and_then(Value::as_str);
    let b = st("b").filter(|b| run_of(b, 16, 16, |c| c.is_ascii_digit() || ('a'..='f').contains(&c)))?;
    let os = st("os").filter(|s| run_of(s, 1, 64, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))?;
    st("o")?;
    let op = r.get("op").and_then(Value::as_f64).filter(|v| is_safe_integer(*v) && *v > 0.0)?;
    let ew = match r.get("ew") {
        None => 0.0,
        Some(v) => v.as_f64().filter(|v| is_safe_integer(*v) && (0.0..=999.0).contains(v))?,
    };
    let site = eg_site(r.get("site")?)?;
    let sg = st("sg").filter(|s| run_of(s, 86, 86, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))?;
    let o = sanitize_name(&r["o"]).as_str().unwrap_or_default().to_string();
    Some(ArchWord { b: b.into(), o, os: os.into(), op, ew, site, sg: sg.into() })
}

/// The arch's life at a moment: its phase, how far it stands out of the ground, whether its fire burns open, and its
/// times.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchLife {
    pub phase: &'static str,
    pub rise: f64,
    pub open: bool,
    pub sink_at: f64,
    pub open_at: f64,
    pub admit_until: f64,
}

/// `egArchLife`: from its opening `op`, rising, sealed, open until `sinkAt` (the first wake `wk`, its end `end` or the
/// open window's end, the soonest), then sinking; None before its opening and once sunk.
pub fn eg_arch_life(op: f64, wk: Option<f64>, end: Option<f64>, now: f64) -> Option<ArchLife> {
    let tm = eg_times(&BreachRec { opened_at: op, end_at: 0.0, why: None, woke_at: 0.0 });
    let pos = |v: Option<f64>| v.filter(|v| *v > 0.0).unwrap_or(f64::INFINITY);
    let sink_at = jsmath::min(jsmath::min(pos(wk), pos(end)), tm.admit_until);
    if now < op || now >= sink_at + GATE_COLLAPSE_MS {
        return None;
    }
    let up = jsmath::min(1.0, (now - op) / GATE_RISE_MS);
    let down = jsmath::max(0.0, (now - sink_at) / GATE_COLLAPSE_MS);
    let rise = jsmath::max(0.0, jsmath::min(up, 1.0 - down));
    let phase = if now >= sink_at {
        "sinking"
    } else if up < 1.0 {
        "rising"
    } else if now < tm.open_at {
        "sealed"
    } else {
        "open"
    };
    Some(ArchLife { phase, rise, open: phase == "open", sink_at, open_at: tm.open_at, admit_until: tm.admit_until })
}

/// The site as JSON, the JS's keys.
pub fn site_json(s: &ArchSite) -> Value {
    json!({ "px": s.px, "py": s.py, "x": s.x, "y": s.y, "z": s.z, "yaw": s.yaw })
}
