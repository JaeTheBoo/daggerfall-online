//! Keyframe animation, ported from src/formats/morrowind/mwAnim.js: text-key groups, per-bone tracks out of an
//! inline-animated NIF or an external .kf, track sampling, and the clip law (OpenMW's TextKeyMap, Animation::reset,
//! AnimState::shouldLoop and runAnimation's stepping). Display data only: the server decides what plays.
use crate::jsmath::hypot;
use crate::jsmath::v8math;
use crate::keys::{sample_key_group, segment};
use crate::nif::{key_type, Body, Key, KeyGroup, Nif, Ref, TextKey};
use serde::Serialize;
use std::collections::HashMap;

/// Every text key in the file, sorted by time (stable).
pub fn collect_text_keys(nif: &Nif) -> Vec<TextKey> {
    let mut keys: Vec<TextKey> = nif
        .records
        .iter()
        .filter_map(|r| if let Body::TextKeys(t) = &r.body { Some(t.keys.clone()) } else { None })
        .flatten()
        .collect();
    dfo_js::sort_by(&mut keys, |a, b| f64::from(a.time) - f64::from(b.time));
    keys
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AnimGroup {
    pub start: Option<f32>,
    pub stop: Option<f32>,
    #[serde(rename = "loopStart")]
    pub loop_start: Option<f32>,
    #[serde(rename = "loopStop")]
    pub loop_stop: Option<f32>,
    /// Every marker, lower case, with its time (the last one written wins).
    pub markers: Vec<(String, f32)>,
}

/// "Group: marker" text keys into named groups, in first-seen order; only groups with a start and a stop are kept.
/// The listing for a viewer; the playing law is [`reset_clip`].
pub fn parse_anim_groups(text_keys: &[TextKey]) -> Vec<(String, AnimGroup)> {
    let mut groups: Vec<(String, AnimGroup)> = vec![];
    for k in text_keys {
        for line in k.text.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let Some((name, marker)) = line.split_once(':') else { continue };
            let (name, marker) = (name.trim(), marker.trim().to_lowercase());
            if name.is_empty() || marker.is_empty() {
                continue;
            }
            let i = match groups.iter().position(|(n, _)| n == name) {
                Some(i) => i,
                None => {
                    groups.push((
                        name.to_string(),
                        AnimGroup { start: None, stop: None, loop_start: None, loop_stop: None, markers: vec![] },
                    ));
                    groups.len() - 1
                }
            };
            let g = &mut groups[i].1;
            match g.markers.iter_mut().find(|(m, _)| *m == marker) {
                Some(m) => m.1 = k.time,
                None => g.markers.push((marker.clone(), k.time)),
            }
            match marker.as_str() {
                "start" => g.start = Some(k.time),
                "stop" => g.stop = Some(k.time),
                "loop start" => g.loop_start = Some(k.time),
                "loop stop" => g.loop_stop = Some(k.time),
                _ => {}
            }
        }
    }
    groups.retain(|(_, g)| g.start.is_some() && g.stop.is_some());
    groups
}

/// The case-insensitive lookup onto [`parse_anim_groups`]'s list (exact name first).
pub fn find_anim_group<'a>(groups: &'a [(String, AnimGroup)], name: &str) -> Option<&'a AnimGroup> {
    groups
        .iter()
        .find(|(n, _)| n == name)
        .or_else(|| groups.iter().find(|(n, _)| n.to_lowercase() == name.to_lowercase()))
        .map(|(_, g)| g)
}

/// One bone's keyframes and its controller's timing.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Track {
    #[serde(rename = "startTime")]
    pub start_time: f32,
    #[serde(rename = "stopTime")]
    pub stop_time: f32,
    pub frequency: f32,
    pub phase: f32,
    #[serde(rename = "rotationType")]
    pub rotation_type: u32,
    #[serde(rename = "axisOrder")]
    pub axis_order: u32,
    #[serde(rename = "rotationKeys")]
    pub rotation_keys: Vec<Key>,
    #[serde(rename = "xyzRotations")]
    pub xyz_rotations: Option<[KeyGroup; 3]>,
    pub translations: KeyGroup,
    pub scales: KeyGroup,
}

/// A NiKeyframeController's track, or None when its data is not NiKeyframeData.
pub fn track_from_controller(nif: &Nif, ctrl: Ref) -> Option<Track> {
    let rec = nif.get(ctrl)?;
    let Body::DataController(c) = &rec.body else { return None };
    let Body::KeyframeData(d) = &nif.get(c.data)?.body else { return None };
    Some(Track {
        start_time: c.ctl.start_time,
        stop_time: c.ctl.stop_time,
        frequency: c.ctl.frequency,
        phase: c.ctl.phase,
        rotation_type: d.rotation_type,
        axis_order: d.axis_order.unwrap_or(0),
        rotation_keys: d.rotation_keys.clone(),
        xyz_rotations: d.xyz_rotations.clone(),
        translations: d.translations.clone(),
        scales: d.scales.clone(),
    })
}

fn chain(nif: &Nif, first: Ref) -> Vec<Ref> {
    let mut out = vec![];
    let mut r = first;
    while let Some(rec) = nif.get(r) {
        if out.len() > nif.records.len() {
            break; // a looped chain
        }
        out.push(r);
        r = rec.next().unwrap_or(-1);
    }
    out
}

/// Per-bone tracks keyed by lower-case bone name: a .kf's NiSequenceStreamHelper pairs its bone-name chain with its
/// controller chain; otherwise the first keyframe controller on each named record.
pub fn extract_tracks(nif: &Nif) -> HashMap<String, Track> {
    let mut tracks = HashMap::new();
    let helper = nif.roots.iter().filter_map(|&r| nif.get(r)).find(|r| r.kind == "NiSequenceStreamHelper");
    if let Some(h) = helper {
        let net = h.net().unwrap();
        let names: Vec<&str> = chain(nif, net.extra)
            .into_iter()
            .filter_map(|r| {
                if let Body::StringExtra(s) = &nif.get(r).unwrap().body {
                    Some(s.string.as_str())
                } else {
                    None
                }
            })
            .collect();
        let mut i = 0;
        for c in chain(nif, net.controller) {
            if nif.get(c).unwrap().kind != "NiKeyframeController" {
                continue;
            }
            let name = names.get(i).copied();
            i += 1;
            if let (Some(name), Some(t)) = (name.filter(|n| !n.is_empty()), track_from_controller(nif, c)) {
                tracks.insert(name.to_lowercase(), t);
            }
        }
        return tracks;
    }
    for rec in &nif.records {
        let Some(net) = rec.net() else { continue };
        if net.name.is_empty() || net.controller < 0 {
            continue;
        }
        if let Some(c) =
            chain(nif, net.controller).into_iter().find(|&c| nif.get(c).unwrap().kind == "NiKeyframeController")
        {
            if let Some(t) = track_from_controller(nif, c) {
                tracks.insert(net.name.to_lowercase(), t);
            }
        }
    }
    tracks
}

type Quat = [f64; 4];

/// Quaternion slerp on [w, x, y, z]; near-parallel keys lerp and renormalise.
fn slerp(a: Quat, b: Quat, u: f64) -> Quat {
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let mut bw = b;
    if dot < 0.0 {
        bw = b.map(|v| -v);
        dot = -dot;
    }
    if dot > 0.9995 {
        let out = [0, 1, 2, 3].map(|i| a[i] + u * (bw[i] - a[i]));
        let n = hypot(&out);
        return out.map(|v| v / n);
    }
    let theta = dot.acos();
    let s = v8math::sin(theta);
    let wa = v8math::sin((1.0 - u) * theta) / s;
    let wb = v8math::sin(u * theta) / s;
    [0, 1, 2, 3].map(|i| wa * a[i] + wb * bw[i])
}

fn axis_quat(axis: usize, angle: f64) -> Quat {
    let h = angle / 2.0;
    let mut q = [v8math::cos(h), 0.0, 0.0, 0.0];
    q[1 + axis] = v8math::sin(h);
    q
}

fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// Application order per NIF axis-order code (the reference's getXYZRotation table), applied left to right.
const AXIS_ORDERS: [[usize; 3]; 9] =
    [[0, 1, 2], [0, 2, 1], [1, 2, 0], [1, 0, 2], [2, 0, 1], [2, 1, 0], [0, 1, 0], [1, 2, 1], [2, 0, 2]];

fn quat_of(k: &Key) -> Quat {
    [0, 1, 2, 3].map(|i| k.value.axis(i) as f64)
}

fn sample_rotation(track: &Track, time: f64) -> Option<Quat> {
    if track.rotation_type == key_type::XYZ {
        let g = track.xyz_rotations.as_ref()?;
        let angles = [0, 1, 2].map(|i| sample_key_group(&g[i], 1, time).map_or(0.0, |v| v[0]));
        let order = AXIS_ORDERS.get(track.axis_order as usize).copied().unwrap_or(AXIS_ORDERS[0]);
        let mut q = axis_quat(order[0], angles[order[0]]);
        q = quat_mul(axis_quat(order[1], angles[order[1]]), q);
        q = quat_mul(axis_quat(order[2], angles[order[2]]), q);
        return Some(q);
    }
    let keys = &track.rotation_keys;
    if keys.is_empty() {
        return None;
    }
    let (i0, i1, u) = segment(keys, time);
    if i0 == i1 {
        return Some(quat_of(&keys[i0]));
    }
    // The quaternion interpolate knows Constant's nearer half and slerp for everything else.
    if track.rotation_type == key_type::CONSTANT {
        return Some(quat_of(if u > 0.5 { &keys[i1] } else { &keys[i0] }));
    }
    Some(slerp(quat_of(&keys[i0]), quat_of(&keys[i1]), u))
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrackSample {
    pub rotation: Option<[f64; 4]>,
    pub translation: Option<[f64; 3]>,
    pub scale: Option<f64>,
}

/// A bone track at a time (already inside the clip's range).
pub fn sample_track(track: &Track, time: f64) -> TrackSample {
    TrackSample {
        rotation: sample_rotation(track, time),
        translation: sample_key_group(&track.translations, 3, time).map(|v| [v[0], v[1], v[2]]),
        scale: sample_key_group(&track.scales, 1, time).map(|v| v[0]),
    }
}

// --- the clip law -----------------------------------------------------------------------------------------------

/// A text key in the clip law's form: f64 time, lower-case text.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ClipKey {
    pub time: f64,
    pub text: String,
}

/// ASCII-only lower case (A-Z), as the reference folds.
pub fn ascii_lower(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// Split each key on the character set [\r\n], trim, ASCII-lower, drop empties; every piece keeps its key's time.
pub fn normalize_text_keys(keys: &[TextKey]) -> Vec<ClipKey> {
    let mut out = vec![];
    for k in keys {
        for piece in k.text.split(['\r', '\n']) {
            let line = ascii_lower(piece.trim());
            if !line.is_empty() {
                out.push(ClipKey { time: k.time as f64, text: line });
            }
        }
    }
    out
}

/// The group a key names: everything before the first ": ".
pub fn text_key_group(text: &str) -> Option<&str> {
    text.find(": ").map(|at| &text[..at])
}

/// The animations a file offers: sorted, deduplicated groups.
pub fn clip_groups(keys: &[ClipKey]) -> Vec<String> {
    let mut v: Vec<String> = keys.iter().filter_map(|k| text_key_group(&k.text).map(str::to_string)).collect();
    v.sort();
    v.dedup();
    v
}

/// The first key (forward in time) whose text starts with `prefix`, or -1.
pub fn get_text_key_time(keys: &[ClipKey], prefix: &str) -> f64 {
    keys.iter().find(|k| k.text.starts_with(prefix)).map_or(-1.0, |k| k.time)
}

fn names_group(text: &str, g: &str) -> bool {
    text.starts_with(g) && text[g.len()..].starts_with(": ")
}

/// The group's earliest key whatever its action, or -1.
pub fn get_start_time(keys: &[ClipKey], group: &str) -> f64 {
    let g = ascii_lower(group);
    keys.iter().find(|k| names_group(&k.text, &g)).map_or(-1.0, |k| k.time)
}

/// The accum root's horizontal travel per second over a movement clip (calcAnimVelocity, animation.cpp).
pub fn anim_velocity(keys: &[ClipKey], track: Option<&Track>, group: &str) -> f64 {
    let Some(track) = track else { return 0.0 };
    let g = group.to_lowercase();
    let start = keys
        .iter()
        .rev()
        .find(|k| k.text == format!("{g}: start") || k.text == format!("{g}: loop start"))
        .map(|k| k.time);
    let mut stop = None;
    for k in keys.iter().rev() {
        if k.text == format!("{g}: stop") {
            stop = Some(k.time);
        } else if k.text == format!("{g}: loop stop") {
            stop = Some(k.time);
            break;
        }
    }
    let (Some(start), Some(stop)) = (start, stop) else { return 0.0 };
    if stop <= start || stop.is_nan() {
        return 0.0;
    }
    let (Some(a), Some(b)) =
        (sample_key_group(&track.translations, 3, start), sample_key_group(&track.translations, 3, stop))
    else {
        return 0.0;
    };
    hypot(&[a[0] - b[0], a[1] - b[1]]) / (stop - start)
}

/// The weapon short groups (sorted), from src/formats/morrowind/mwFirstPerson.js allWeaponShortGroups.
pub const WEAPON_SHORT_GROUPS: [&str; 11] =
    ["1b", "1h", "1s", "1t", "2b", "2c", "2w", "bow", "crossbow", "hh", "spell"];

/// Groups that always loop in Morrowind, whatever their keys (Animation::isLoopingAnimation).
pub const LOOPING_ANIMATIONS: [&str; 44] = [
    "walkforward",
    "walkback",
    "walkleft",
    "walkright",
    "swimwalkforward",
    "swimwalkback",
    "swimwalkleft",
    "swimwalkright",
    "runforward",
    "runback",
    "runleft",
    "runright",
    "swimrunforward",
    "swimrunback",
    "swimrunleft",
    "swimrunright",
    "sneakforward",
    "sneakback",
    "sneakleft",
    "sneakright",
    "turnleft",
    "turnright",
    "swimturnleft",
    "swimturnright",
    "spellturnleft",
    "spellturnright",
    "torch",
    "idle",
    "idle2",
    "idle3",
    "idle4",
    "idle5",
    "idle6",
    "idle7",
    "idle8",
    "idle9",
    "idlesneak",
    "idlestorm",
    "idleswim",
    "jump",
    "inventoryhandtohand",
    "inventoryweapononehand",
    "inventoryweapontwohand",
    "inventoryweapontwowide",
];

/// A real "<group>: loop start" key loops; else strip the longest weapon short group suffix and look in the set.
pub fn is_looping_animation(keys: &[ClipKey], group: &str) -> bool {
    let g = ascii_lower(group);
    if get_text_key_time(keys, &format!("{g}: loop start")) >= 0.0 {
        return true;
    }
    let suffix = WEAPON_SHORT_GROUPS.iter().filter(|s| g.ends_with(**s)).map(|s| s.len()).max().unwrap_or(0);
    LOOPING_ANIMATIONS.contains(&&g[..g.len() - suffix])
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ClipState {
    pub group: String,
    #[serde(rename = "startTime")]
    pub start_time: f64,
    #[serde(rename = "stopTime")]
    pub stop_time: f64,
    #[serde(rename = "loopStartTime")]
    pub loop_start_time: f64,
    /// +Infinity unless a loop stop is known: a clip with no "loop stop" key plays once.
    #[serde(rename = "loopStopTime")]
    pub loop_stop_time: f64,
    pub time: f64,
    pub playing: bool,
    #[serde(rename = "loopCount")]
    pub loop_count: f64,
    #[serde(rename = "loopingEnabled")]
    pub looping_enabled: bool,
    #[serde(rename = "nextKey")]
    pub next_key: usize,
}

#[derive(Clone, Debug)]
pub struct ClipOpts<'a> {
    pub loop_fallback: bool,
    pub start_point: f64,
    pub loop_count: f64,
    pub looping_enabled: bool,
    pub start: &'a str,
    pub stop: &'a str,
}

impl Default for ClipOpts<'_> {
    fn default() -> Self {
        ClipOpts {
            loop_fallback: false,
            start_point: 0.0,
            loop_count: f64::INFINITY,
            looping_enabled: true,
            start: "start",
            stop: "stop",
        }
    }
}

/// The first key at or after `time` (std::multimap::lower_bound).
fn lower_bound(keys: &[ClipKey], time: f64) -> usize {
    keys.iter().position(|k| k.time >= time).unwrap_or(keys.len())
}

/// Animation::reset: the clip's time range, or the reason it refuses (no guessing a range).
pub fn reset_clip(keys: &[ClipKey], group: &str, o: &ClipOpts) -> Result<ClipState, String> {
    let g = ascii_lower(group);
    if g.is_empty() {
        return Err("no group name given".into());
    }
    let groupend = keys
        .iter()
        .rposition(|k| names_group(&k.text, &g))
        .ok_or_else(|| format!("no key of group \"{g}\" - the file names no such animation"))?;
    let exact = |want: &str| (0..=groupend).rev().find(|&i| keys[i].text == want);
    let mut start_at = exact(&format!("{g}: {}", o.start));
    if start_at.is_none() && o.start == "loop start" {
        start_at = exact(&format!("{g}: start"));
    }
    let start_at = start_at.ok_or_else(|| format!("group \"{g}\" has no \"{g}: {}\" key", o.start))?;
    // The truncated compare: tolerates "Idle3: Stop." with its trailing period.
    let want = format!("{g}: {}", o.stop);
    let stop_at = (0..=groupend)
        .rev()
        .find(|&i| {
            let t = &keys[i].text;
            let cut = t.char_indices().nth(want.chars().count()).map_or(t.len(), |(b, _)| b);
            t[..cut] == want
        })
        .ok_or_else(|| format!("group \"{g}\" has no \"{g}: {}\" key", o.stop))?;
    let (start_time, stop_time) = (keys[start_at].time, keys[stop_at].time);
    if start_time > stop_time {
        return Err(format!(
            "group \"{g}\" starts at {} and stops at {}",
            crate::canon::js_number(start_time),
            crate::canon::js_number(stop_time)
        ));
    }
    let mut s = ClipState {
        group: g.clone(),
        start_time,
        stop_time,
        loop_start_time: start_time,
        loop_stop_time: if o.loop_fallback { stop_time } else { f64::INFINITY },
        time: start_time + (stop_time - start_time) * o.start_point,
        playing: true,
        loop_count: o.loop_count,
        looping_enabled: o.looping_enabled,
        next_key: 0,
    };
    // Loop keys already behind the playhead, from groupend down to (not into) the start key.
    for i in (start_at + 1..=groupend).rev() {
        let k = &keys[i];
        if k.time > s.time {
            continue;
        }
        if k.text == format!("{g}: loop start") {
            s.loop_start_time = k.time;
        } else if k.text == format!("{g}: loop stop") {
            s.loop_stop_time = k.time;
        }
    }
    s.next_key = lower_bound(keys, s.time);
    Ok(s)
}

/// AnimState::shouldLoop.
pub fn should_loop(s: &ClipState) -> bool {
    s.time >= s.loop_stop_time && s.looping_enabled && s.loop_count > 0.0
}

/// runAnimation's stepping: time advances in text-key-sized steps; `on_key(text, time, mine)` sees every key
/// crossed (`mine`: it names the playing group). The loop check runs in the same pass that stopped the clip.
pub fn advance_clip(s: &mut ClipState, keys: &[ClipKey], dt: f64, mut on_key: impl FnMut(&str, f64, bool)) {
    let mut timepassed = dt;
    let mut fire_to = |s: &mut ClipState| {
        while s.next_key < keys.len() && keys[s.next_key].time <= s.time {
            let k = &keys[s.next_key];
            s.next_key += 1;
            if k.text == format!("{}: loop start", s.group) {
                s.loop_start_time = k.time;
            } else if k.text == format!("{}: loop stop", s.group) {
                s.loop_stop_time = k.time;
            }
            on_key(&k.text, k.time, text_key_group(&k.text) == Some(s.group.as_str()));
        }
    };
    while s.playing {
        if !should_loop(s) {
            let target = s.time + timepassed;
            s.time = match keys.get(s.next_key) {
                Some(n) if n.time <= target => n.time,
                _ => target.min(s.stop_time),
            };
            s.playing = s.time < s.stop_time;
            timepassed = target - s.time;
            fire_to(s);
        }
        if should_loop(s) {
            s.loop_count -= 1.0;
            s.time = s.loop_start_time;
            s.playing = true;
            s.next_key = lower_bound(keys, s.time);
            fire_to(s);
            if s.time >= s.loop_stop_time {
                break;
            }
        }
        if timepassed <= 0.0 {
            break;
        }
    }
}
