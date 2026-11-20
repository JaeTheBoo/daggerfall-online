//! Your ladder replay (`src/systems/arena/arenaReplay.js`): a ladder bout recorded small at ten ticks a second (the
//! fighters' feet and facing as one-byte deltas with standing runs, base64), their health, their strikes and the bout
//! law's events; the record checked as it is read back; and the words that play it on the relay's bout mirror.

use super::js;
use super::ladder::{mobile, mobile_of_career};
use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// `REPLAY_VERSION`.
pub const REPLAY_VERSION: i64 = 1;
/// `REPLAY_KEEP`.
pub const REPLAY_KEEP: usize = 3;
/// `REPLAY_HZ`.
pub const REPLAY_HZ: f64 = 10.0;
/// `REPLAY_TICK_MS`.
pub const REPLAY_TICK_MS: f64 = 1000.0 / REPLAY_HZ;
/// `REPLAY_MAX_TICKS`: four minutes.
pub const REPLAY_MAX_TICKS: i64 = 4 * 60 * 10;
/// `REPLAY_FIGHTERS_MAX`.
pub const REPLAY_FIGHTERS_MAX: usize = 4;
/// `REPLAY_POS_Q`: a step of the feet, metres.
pub const REPLAY_POS_Q: f64 = 0.1;
/// `REPLAY_YAW_STEPS`.
pub const REPLAY_YAW_STEPS: i64 = 256;
/// `REPLAY_BYTES_MAX`.
pub const REPLAY_BYTES_MAX: usize = 64 * 1024;
/// `REPLAY_EVENTS`: the law's events a record keeps, by index.
pub const REPLAY_EVENTS: [&str; 20] = [
    "call",
    "crier",
    "walk",
    "count",
    "fight",
    "hit",
    "crit",
    "miss",
    "knockdown",
    "comeback",
    "stall",
    "flee",
    "yield",
    "fall",
    "ringout",
    "timeout",
    "end",
    "verdict",
    "heal",
    "done",
];
const RUN: i64 = -128;

fn nz(v: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else {
        v
    }
}
fn clamp_i(v: f64, lo: i64, hi: i64) -> i64 {
    let r = js::round(nz(v));
    (lo as f64).max((hi as f64).min(r)) as i64
}
fn q_pos(m: f64) -> i64 {
    clamp_i(m / REPLAY_POS_Q, -32000, 32000)
}
fn q_yaw(rad: f64) -> i64 {
    let s = REPLAY_YAW_STEPS as f64;
    let r = js::round((nz(rad) / (std::f64::consts::PI * 2.0)) * s);
    (((r % s) + s) % s) as i64
}
fn share255(hp: f64, max: f64) -> i64 {
    let m = if max.is_nan() || max == 0.0 { 1.0 } else { max };
    clamp_i((0f64.max(nz(hp)) / 1f64.max(m)) * 255.0, 0, 255)
}

/// `playerMobileOf(entity)`: the class enemy a player stands as in their own replay (the Warrior for a career of
/// their own making).
pub fn player_mobile_of(career_name: Option<&str>) -> i64 {
    match career_name.and_then(mobile_of_career) {
        Some(m) if (128..=145).contains(&m) => m,
        _ => mobile::WARRIOR,
    }
}

/// A fighter as a recording begins.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct RecFighter {
    pub id: String,
    pub name: Option<String>,
    pub side: Option<f64>,
    pub mobile: Option<f64>,
    pub gender: Option<String>,
    pub home: Option<String>,
    pub epithet: Option<String>,
    pub health: Option<f64>,
    pub max_health: Option<f64>,
}
/// A recorded fighter: name, side, mobile, gender, home, epithet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct RecRow {
    pub n: String,
    pub s: i64,
    pub m: i64,
    pub g: String,
    pub h: String,
    pub e: String,
}
/// The ladder bout a record is (nextLadderBout's fields).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct RecNext {
    pub tier: i64,
    pub bout: i64,
    pub label: String,
    pub tier_name: String,
    #[serde(default)]
    pub champion: bool,
    #[serde(default)]
    pub grand: bool,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub beasts: bool,
}
/// `newRecording`'s `next` as handed in.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct NextIn {
    pub tier: Option<f64>,
    pub bout: Option<f64>,
    pub label: Option<String>,
    pub tier_name: Option<String>,
    #[serde(default)]
    pub champion: bool,
    #[serde(default)]
    pub grand: bool,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub beasts: bool,
}
/// A recording in progress.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub struct Recording {
    pub t0: f64,
    pub at: i64,
    pub ids: Vec<String>,
    pub f: Vec<RecRow>,
    pub next: Option<RecNext>,
    pub sides: [Option<String>; 2],
    pub ticks: i64,
    pub start: Option<Vec<[i64; 3]>>,
    pub last: Option<Vec<[i64; 3]>>,
    pub deltas: Vec<Vec<i64>>,
    pub zeros: Vec<i64>,
    pub ev: Vec<Vec<Value>>,
    pub hp0: Vec<i64>,
    pub hp: Vec<i64>,
    pub hp_log: Vec<i64>,
    pub k: Vec<i64>,
    pub last_strike: Vec<f64>,
    pub full: bool,
}
fn banner(v: Option<&str>) -> Option<String> {
    v.filter(|b| *b == "red" || *b == "blue").map(Into::into)
}
/// `newRecording({ t0, fighters, next, sides, at })`: a recording begun at the bout's first bell.
pub fn new_recording(
    t0: f64,
    fighters: &[RecFighter],
    next: Option<&NextIn>,
    sides: [Option<&str>; 2],
    at: f64,
) -> Recording {
    let f = &fighters[..fighters.len().min(REPLAY_FIGHTERS_MAX)];
    let s40 = |s: &Option<String>| js::slice16(s.as_deref().unwrap_or(""), 0, 40);
    Recording {
        t0,
        at: nz(at).floor() as i64,
        ids: f.iter().map(|x| x.id.clone()).collect(),
        f: f.iter()
            .map(|x| RecRow {
                n: s40(&x.name),
                s: clamp_i(x.side.unwrap_or(f64::NAN), 0, 3),
                m: clamp_i(x.mobile.unwrap_or(f64::NAN), -1, 999),
                g: if x.gender.as_deref() == Some("female") { "female" } else { "male" }.into(),
                h: s40(&x.home),
                e: s40(&x.epithet),
            })
            .collect(),
        next: next.map(|n| RecNext {
            tier: clamp_i(n.tier.unwrap_or(f64::NAN), 0, 9),
            bout: clamp_i(n.bout.unwrap_or(f64::NAN), 0, 3),
            label: n.label.clone().unwrap_or_default(),
            tier_name: n.tier_name.clone().unwrap_or_default(),
            champion: n.champion,
            grand: n.grand,
            free: n.free,
            beasts: n.beasts,
        }),
        sides: [banner(sides[0]), banner(sides[1])],
        ticks: 0,
        start: None,
        last: None,
        deltas: f.iter().map(|_| Vec::new()).collect(),
        zeros: f.iter().map(|_| 0).collect(),
        ev: Vec::new(),
        hp0: f
            .iter()
            .map(|x| share255(x.health.or(x.max_health).unwrap_or(f64::NAN), x.max_health.unwrap_or(f64::NAN)))
            .collect(),
        hp: Vec::new(),
        hp_log: Vec::new(),
        k: Vec::new(),
        last_strike: f.iter().map(|_| f64::NEG_INFINITY).collect(),
        full: false,
    }
}
fn flush_run(r: &mut Recording, i: usize) {
    while r.zeros[i] > 0 {
        let n = r.zeros[i].min(127);
        r.deltas[i].push(RUN);
        r.deltas[i].push(n);
        r.zeros[i] -= n;
    }
}
/// `recordTick(R, t, poses, health)`: the ticks due at `t` - each fighter's pose `[x, z, yaw]` (or none, its last)
/// and health `[hp, max]` (or none).
pub fn record_tick(r: &mut Recording, t: f64, poses: &[Option<[f64; 3]>], health: &[Option<[f64; 2]>]) {
    if r.full {
        return;
    }
    let due = ((t - r.t0) / REPLAY_TICK_MS).floor();
    if r.hp.is_empty() {
        r.hp = r.hp0.clone();
    }
    while (r.ticks as f64) <= due {
        if r.ticks >= REPLAY_MAX_TICKS {
            r.full = true;
            break;
        }
        let q: Vec<[i64; 3]> = (0..r.f.len())
            .map(|i| match poses.get(i).copied().flatten() {
                Some(p) => [q_pos(p[0]), q_pos(p[1]), q_yaw(p[2])],
                None => r.last.as_ref().map_or([0, 0, 0], |l| l[i]),
            })
            .collect();
        match r.last.as_mut() {
            None => {
                r.start = Some(q.clone());
                r.last = Some(q);
            }
            Some(last) => {
                let mut pushes: Vec<(usize, Option<[i64; 3]>)> = Vec::new();
                for (i, qi) in q.iter().enumerate() {
                    let l = &mut last[i];
                    let dx = (qi[0] - l[0]).clamp(-127, 127);
                    let dz = (qi[1] - l[1]).clamp(-127, 127);
                    let mut dy = ((qi[2] - l[2] + 128) & 255) - 128;
                    if dy < -127 {
                        dy = -127;
                    }
                    l[0] += dx;
                    l[1] += dz;
                    l[2] = (l[2] + dy + 256) & 255;
                    pushes.push((i, (dx != 0 || dz != 0 || dy != 0).then_some([dx, dz, dy])));
                }
                for (i, d) in pushes {
                    match d {
                        None => r.zeros[i] += 1,
                        Some(d) => {
                            flush_run(r, i);
                            r.deltas[i].extend(d);
                        }
                    }
                }
            }
        }
        for i in 0..r.f.len() {
            let Some(h) = health.get(i).copied().flatten() else { continue };
            let s = share255(h[0], h[1]);
            if s != r.hp[i] {
                r.hp[i] = s;
                r.hp_log.extend([r.ticks, i as i64, s]);
            }
        }
        r.ticks += 1;
    }
}
/// `recordStrike(R, t, id)`: a strike begun - one a fighter in 300 ms.
pub fn record_strike(r: &mut Recording, t: f64, id: &str) {
    if r.full {
        return;
    }
    let Some(i) = r.ids.iter().position(|x| x == id) else { return };
    if t - r.last_strike[i] < 300.0 {
        return;
    }
    r.last_strike[i] = t;
    r.k.push(0f64.max(js::round((t - r.t0) / 10.0)) as i64);
    r.k.push(i as i64);
}
/// `recordEvent(R, e)`: one of the law's events, kept as `[t/10ms, kind, a, b, dmg, n, side, how]` with its trailing
/// defaults left off.
pub fn record_event(r: &mut Recording, e: &super::bout::BoutEvent) {
    if r.full {
        return;
    }
    let Some(k) = REPLAY_EVENTS.iter().position(|x| *x == e.k) else { return };
    let fi = |id: &Option<String>| -> i64 {
        match id {
            None => -1,
            Some(id) => r.ids.iter().position(|x| x == id).map_or(-1, |i| i as i64),
        }
    };
    let at = e.at;
    let mut row: Vec<Value> = vec![
        json!(0f64.max(js::round((at - r.t0) / 10.0)) as i64),
        json!(k),
        json!(fi(&e.a)),
        json!(fi(&e.b)),
        json!(clamp_i(e.dmg.map_or(0.0, |d| d as f64), 0, 99999)),
        json!(match e.n {
            None => -9,
            Some(n) => clamp_i(n as f64, -1, 3),
        }),
        json!(match e.side {
            None => -9,
            Some(None) => -1,
            Some(Some(s)) => clamp_i(s as f64, 0, 3),
        }),
        json!(e.how.as_deref().map(|h| js::slice16(h, 0, 12)).unwrap_or_default()),
    ];
    while row.len() > 2 {
        let j = row.len() - 1;
        let v = &row[j];
        let drop = (j <= 3 && v == &json!(-1))
            || (j == 4 && v == &json!(0))
            || ((j == 5 || j == 6) && v == &json!(-9))
            || (j == 7 && v == &json!(""));
        if !drop {
            break;
        }
        row.pop();
    }
    r.ev.push(row);
}

// ── THE RECORD ───────────────────────────────────────────────────────────────────────────────────────────────
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// `toBase64(bytes)`.
pub fn to_base64(bytes: &[u8]) -> String {
    let mut s = String::new();
    for i in (0..bytes.len()).step_by(3) {
        let a = u32::from(bytes[i]);
        let b = u32::from(bytes.get(i + 1).copied().unwrap_or(0));
        let c = u32::from(bytes.get(i + 2).copied().unwrap_or(0));
        let n = (a << 16) | (b << 8) | c;
        s.push(B64[((n >> 18) & 63) as usize] as char);
        s.push(B64[((n >> 12) & 63) as usize] as char);
        s.push(if i + 1 < bytes.len() { B64[((n >> 6) & 63) as usize] as char } else { '=' });
        s.push(if i + 2 < bytes.len() { B64[(n & 63) as usize] as char } else { '=' });
    }
    s
}
/// `fromBase64(s)`: the bytes, or `None` for a string that is not base64.
pub fn from_base64(s: &str) -> Option<Vec<u8>> {
    let u: Vec<u16> = s.encode_utf16().collect();
    if !u.len().is_multiple_of(4) {
        return None;
    }
    let idx = |c: u16| -> i64 {
        if c == u16::from(b'=') {
            -2
        } else {
            B64.iter().position(|&x| u16::from(x) == c).map_or(-1, |p| p as i64)
        }
    };
    let mut out = Vec::new();
    for ch in u.chunks(4) {
        let v: Vec<i64> = ch.iter().map(|&c| idx(c)).collect();
        if v.contains(&-1) || v[0] < 0 || v[1] < 0 || (v[2] == -2 && v[3] != -2) {
            return None;
        }
        let n = (v[0] << 18) | (v[1] << 12) | (v[2].max(0) << 6) | v[3].max(0);
        out.push(((n >> 16) & 255) as u8);
        if v[2] >= 0 {
            out.push(((n >> 8) & 255) as u8);
        }
        if v[3] >= 0 {
            out.push((n & 255) as u8);
        }
    }
    Some(out)
}

/// A bout's result as a record keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecResult {
    /// The winning side, or none (a draw).
    pub side: Option<i64>,
    /// How it ended.
    pub how: String,
}
/// A finished record (`finishRecording`'s answer, the save's shape).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct ReplayRecord {
    pub v: i64,
    pub at: i64,
    pub next: Option<RecNext>,
    pub f: Vec<RecRow>,
    pub sides: [Option<String>; 2],
    pub n: i64,
    pub s: Vec<i64>,
    pub d: String,
    pub hp0: Vec<i64>,
    pub hp: Vec<i64>,
    pub k: Vec<i64>,
    pub ev: Vec<Vec<Value>>,
    pub r: Option<RecResult>,
}
/// `finishRecording(R, result)`: the record a finished recording keeps, or `None` before its first tick.
pub fn finish_recording(r: &mut Recording, result: Option<(Option<i64>, &str)>) -> Option<ReplayRecord> {
    let start = r.start.clone()?;
    for i in 0..r.f.len() {
        flush_run(r, i);
    }
    let bytes: Vec<u8> = r.deltas.iter().flatten().map(|&x| (x & 255) as u8).collect();
    Some(ReplayRecord {
        v: REPLAY_VERSION,
        at: r.at,
        next: r.next.clone(),
        f: r.f.clone(),
        sides: r.sides.clone(),
        n: r.ticks,
        s: start.iter().flatten().copied().collect(),
        d: to_base64(&bytes),
        hp0: r.hp0.clone(),
        hp: r.hp_log.clone(),
        k: r.k.clone(),
        ev: r.ev.clone(),
        r: result.map(|(side, how)| RecResult { side, how: js::slice16(how, 0, 12) }),
    })
}

/// `decodePoses(rec)`: every fighter's pose at every tick, `[tick][fighter] = [qx, qz, qyaw]`, or `None`.
#[allow(clippy::needless_range_loop)] // index loops, as the JS walks them
pub fn decode_poses(rec: &ReplayRecord) -> Option<Vec<Vec<[i64; 3]>>> {
    let nf = rec.f.len();
    let n = rec.n;
    let bytes = from_base64(&rec.d)?;
    if rec.s.len() != nf * 3 {
        return None;
    }
    let mut out: Vec<Vec<[i64; 3]>> = (0..n.max(1)).map(|_| Vec::new()).collect();
    let sb = |b: u8| if b > 127 { i64::from(b) - 256 } else { i64::from(b) };
    let mut p = 0usize;
    for i in 0..nf {
        let mut l = [rec.s[i * 3], rec.s[i * 3 + 1], rec.s[i * 3 + 2]];
        let mut run = 0i64;
        out[0].push(l);
        for t in 1..n.max(0) as usize {
            if run == 0 && p < bytes.len() && sb(bytes[p]) == RUN {
                run = i64::from(bytes.get(p + 1).copied().unwrap_or(0));
                p += 2;
                if run < 1 {
                    return None;
                }
            }
            if run > 0 {
                run -= 1;
                out[t].push(l);
                continue;
            }
            if p + 3 > bytes.len() {
                return None;
            }
            l = [l[0] + sb(bytes[p]), l[1] + sb(bytes[p + 1]), (l[2] + sb(bytes[p + 2]) + 256) & 255];
            p += 3;
            out[t].push(l);
        }
        if run != 0 {
            return None;
        }
    }
    (p == bytes.len()).then_some(out)
}

fn is_int(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x.fract() == 0.0 && x >= lo && x <= hi)
}
fn is_str(v: Option<&Value>, max: usize) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| js::len16(s) <= max)
}
/// `replayOk(r)`: a replay record read back as it was written, or `None` for any other shape.
pub fn replay_ok(r: &Value) -> Option<ReplayRecord> {
    let o = r.as_object()?;
    if o.get("v").and_then(Value::as_f64) != Some(REPLAY_VERSION as f64) {
        return None;
    }
    let f = o.get("f")?.as_array()?;
    if f.is_empty() || f.len() > REPLAY_FIGHTERS_MAX {
        return None;
    }
    for x in f {
        let g = x.get("g").and_then(Value::as_str);
        if !x.is_object()
            || !is_str(x.get("n"), 40)
            || !is_int(x.get("s"), 0.0, 3.0)
            || !is_int(x.get("m"), -1.0, 999.0)
            || !(g == Some("male") || g == Some("female"))
            || !is_str(x.get("h"), 40)
            || !is_str(x.get("e"), 40)
        {
            return None;
        }
    }
    let nf = f.len() as f64;
    let n = o.get("n");
    let sides_ok = o.get("sides").and_then(Value::as_array).is_some_and(|s| {
        s.len() == 2 && s.iter().all(|b| b.is_null() || b.as_str() == Some("red") || b.as_str() == Some("blue"))
    });
    if !is_int(n, 1.0, REPLAY_MAX_TICKS as f64) || !is_int(o.get("at"), 0.0, 2f64.powi(40)) || !sides_ok {
        return None;
    }
    let n = n.and_then(Value::as_f64).unwrap_or(0.0);
    let hp0 = o.get("hp0").and_then(Value::as_array)?;
    if hp0.len() != f.len() || !hp0.iter().all(|v| is_int(Some(v), 0.0, 255.0)) {
        return None;
    }
    let hp = o.get("hp").and_then(Value::as_array)?;
    if hp.len() % 3 != 0
        || !hp.iter().enumerate().all(|(i, v)| {
            let hi = if i % 3 == 1 {
                nf - 1.0
            } else if i % 3 == 0 {
                n
            } else {
                255.0
            };
            is_int(Some(v), 0.0, hi)
        })
    {
        return None;
    }
    let k = o.get("k").and_then(Value::as_array)?;
    if k.len() % 2 != 0
        || !k.iter().enumerate().all(|(i, v)| is_int(Some(v), 0.0, if i % 2 == 1 { nf - 1.0 } else { 1e6 }))
    {
        return None;
    }
    let ev = o.get("ev").and_then(Value::as_array)?;
    let ev_ok = ev.iter().all(|e| {
        let Some(e) = e.as_array() else { return false };
        e.len() >= 2
            && e.len() <= 8
            && is_int(e.first(), 0.0, 1e6)
            && is_int(e.get(1), 0.0, (REPLAY_EVENTS.len() - 1) as f64)
            && e.iter().skip(2).take(2).all(|v| is_int(Some(v), -1.0, nf - 1.0))
            && (e.len() < 5 || is_int(e.get(4), 0.0, 99999.0))
            && e.iter().skip(5).take(2).all(|v| is_int(Some(v), -9.0, 3.0))
            && (e.len() < 8 || is_str(e.get(7), 12))
    });
    if !ev_ok {
        return None;
    }
    match o.get("next") {
        Some(Value::Null) => {}
        Some(nx) if nx.is_object() => {
            if !is_int(nx.get("tier"), 0.0, 9.0)
                || !is_int(nx.get("bout"), 0.0, 3.0)
                || !is_str(nx.get("label"), 60)
                || !is_str(nx.get("tierName"), 40)
            {
                return None;
            }
        }
        _ => return None,
    }
    if !is_str(o.get("d"), REPLAY_BYTES_MAX) {
        return None;
    }
    let rec: ReplayRecord = serde_json::from_value(r.clone()).ok()?;
    decode_poses(&rec)?;
    Some(rec)
}
/// `arenaReplaysRestore(raw)`: the save's replays, the newest first, `REPLAY_KEEP` at most.
pub fn arena_replays_restore(raw: &Value) -> Vec<ReplayRecord> {
    raw.as_array().map(|a| a.iter().filter_map(replay_ok).take(REPLAY_KEEP).collect()).unwrap_or_default()
}
/// `keepReplay(list, rec)`: a new replay kept first, the oldest past `REPLAY_KEEP` let go.
pub fn keep_replay(list: &Value, rec: &Value) -> Vec<ReplayRecord> {
    let old = arena_replays_restore(list);
    match replay_ok(rec) {
        Some(r) => std::iter::once(r).chain(old).take(REPLAY_KEEP).collect(),
        None => old,
    }
}
/// `replayBytes(rec)`: a record's size as the save holds it.
pub fn replay_bytes(rec: &Value) -> usize {
    serde_json::to_string(rec).map(|s| js::len16(&s)).unwrap_or(4)
}

/// `replayId(i)`: the relay's AI id a record's fighter wears.
pub fn replay_id(i: usize) -> String {
    format!("a{i}")
}
/// `replayBoutId(rec)`: a 16-hex bout id for a record.
pub fn replay_bout_id(at: i64, tier: i64, bout: i64, n: i64) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for c in format!("{at}:{tier}:{bout}:{n}").encode_utf16() {
        h ^= u32::from(c);
        h = h.wrapping_mul(16_777_619);
    }
    // JS's `h ^ 0x5a5a5a5a` is a signed 32-bit number: its hex carries a minus sign
    let x = (h ^ 0x5a5a_5a5a) as i32;
    let t = if x < 0 { format!("-{:x}", -i64::from(x)) } else { format!("{x:x}") };
    let s = format!("{h:08x}{t:0>8}");
    s.chars().take(16).collect()
}
fn bout_id_of(rec: &ReplayRecord) -> String {
    let (tier, bout) = rec.next.as_ref().map_or((0, 0), |x| (x.tier, x.bout));
    replay_bout_id(rec.at, tier, bout, rec.n)
}

/// The words that play a record (`replayFeed`'s answer): the fighters' first places, the bout's state at its first
/// bell, the record's last moment, and a cursor over its words.
#[derive(Clone, Debug)]
pub struct ReplayFeed {
    /// The fighters' places before the state.
    pub first: Vec<Value>,
    /// The bout's state at its first bell.
    pub st: Value,
    /// The record's last moment, ms.
    pub end: f64,
    words: Vec<(f64, Value)>,
    at: usize,
    t0: f64,
    poses: Vec<Vec<[i64; 3]>>,
}
impl ReplayFeed {
    /// `due(t)`: every word whose moment has come since the last call.
    pub fn due(&mut self, t: f64) -> Vec<Value> {
        let mut out = Vec::new();
        while self.at < self.words.len() && self.words[self.at].0 <= t - self.t0 {
            out.push(self.words[self.at].1.clone());
            self.at += 1;
        }
        out
    }
    /// `yawAt(i, t)`: a fighter's recorded facing then, radians.
    pub fn yaw_at(&self, i: usize, t: f64) -> f64 {
        let k = ((t - self.t0) / REPLAY_TICK_MS).floor();
        let k = 0f64.max(((self.poses.len() - 1) as f64).min(k));
        let k = if k.is_nan() { 0 } else { k as usize };
        let y = self.poses.get(k).and_then(|p| p.get(i)).map_or(0, |p| p[2]);
        (y as f64 / REPLAY_YAW_STEPS as f64) * std::f64::consts::PI * 2.0
    }
}
/// `replayFeed(rec, { t0, centre, o, limitMs })`: the words that play a record, or `None` for one that does not
/// decode.
#[allow(clippy::needless_range_loop)] // index loops, as the JS walks them
pub fn replay_feed(rec: &Value, t0: f64, centre: [f64; 3], o: Option<&str>, limit_ms: f64) -> Option<ReplayFeed> {
    let rec = replay_ok(rec)?;
    let poses = decode_poses(&rec)?;
    let x = |q: i64| centre[0] + q as f64 * REPLAY_POS_Q;
    let z = |q: i64| centre[2] + q as f64 * REPLAY_POS_Q;
    let nf = rec.f.len();
    let mut words: Vec<(f64, Value)> = Vec::new();
    for k in 1..poses.len() {
        for i in 0..nf {
            let (a, b) = (poses[k - 1][i], poses[k][i]);
            if a[0] == b[0] && a[1] == b[1] {
                continue;
            }
            let tm = (k - 1) as f64 * REPLAY_TICK_MS;
            let len = jsmath::hypot2((b[0] - a[0]) as f64, (b[1] - a[1]) as f64) * REPLAY_POS_Q;
            words.push((
                tm,
                json!({ "k": "mv", "i": replay_id(i), "x": x(a[0]), "z": z(a[1]), "tx": x(b[0]), "tz": z(b[1]),
                        "v": len / (REPLAY_TICK_MS / 1000.0), "at": t0 + tm }),
            ));
        }
    }
    let mut hp = rec.hp0.clone();
    for j in (0..rec.hp.len()).step_by(3) {
        if let Some(slot) = hp.get_mut(rec.hp[j + 1] as usize) {
            *slot = rec.hp[j + 2];
        }
        let h: Vec<Value> = hp.iter().enumerate().map(|(i, s)| json!([replay_id(i), s, 255])).collect();
        words.push((rec.hp[j] as f64 * REPLAY_TICK_MS, json!({ "k": "hp", "h": h })));
    }
    for j in (0..rec.k.len()).step_by(2) {
        let tm = rec.k[j] as f64 * 10.0;
        let i = rec.k[j + 1] as usize;
        let tick = ((poses.len() - 1) as f64).min((tm / REPLAY_TICK_MS).floor()) as usize;
        let me = poses[tick][i];
        let mut tg: i64 = -1;
        let mut best = f64::INFINITY;
        for q in 0..nf {
            if q == i || rec.f[q].s == rec.f[i].s {
                continue;
            }
            let p = poses[tick][q];
            let d = jsmath::hypot2((p[0] - me[0]) as f64, (p[1] - me[1]) as f64);
            if d < best {
                best = d;
                tg = q as i64;
            }
        }
        let at = if tg >= 0 { poses[tick][tg as usize] } else { me };
        words.push((
            tm,
            json!({ "k": "atk", "i": replay_id(i), "at": t0 + tm, "x": x(at[0]), "z": z(at[1]),
                    "tg": replay_id(tg.max(0) as usize) }),
        ));
    }
    for e in &rec.ev {
        let tm = e[0].as_f64().unwrap_or(0.0) * 10.0;
        let kind = REPLAY_EVENTS[e[1].as_u64().unwrap_or(0) as usize];
        if kind == "call" {
            words.push((tm, json!({ "k": "call" })));
            continue;
        }
        let mut ev = serde_json::Map::new();
        ev.insert("k".into(), json!(kind));
        ev.insert("at".into(), json!(t0 + tm));
        let g = |j: usize, d: i64| e.get(j).and_then(Value::as_i64).unwrap_or(d);
        if g(2, -1) >= 0 {
            ev.insert("a".into(), json!(replay_id(g(2, -1) as usize)));
        }
        if g(3, -1) >= 0 {
            ev.insert("b".into(), json!(replay_id(g(3, -1) as usize)));
        }
        if g(4, 0) > 0 {
            ev.insert("dmg".into(), json!(g(4, 0)));
        }
        if g(5, -9) != -9 {
            ev.insert("n".into(), json!(g(5, -9)));
        }
        if g(6, -9) != -9 {
            ev.insert("side".into(), if g(6, -9) == -1 { Value::Null } else { json!(g(6, -9)) });
        }
        if let Some(h) = e.get(7).and_then(Value::as_str).filter(|h| !h.is_empty()) {
            ev.insert("how".into(), json!(h));
        }
        words.push((tm, json!({ "k": "ev", "e": [Value::Object(ev)] })));
    }
    words.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let first: Vec<Value> = poses[0]
        .iter()
        .enumerate()
        .map(|(i, p)| {
            json!({ "k": "mv", "i": replay_id(i), "x": x(p[0]), "z": z(p[1]), "tx": x(p[0]), "tz": z(p[1]), "v": 0, "at": t0 })
        })
        .collect();
    let mut st = json!({
        "k": "st", "o": o.map_or_else(|| bout_id_of(&rec), Into::into), "kind": "pve", "ph": "call", "pa": t0,
        "fa": null, "lim": limit_ms, "me": "", "sp": 0,
        "f": rec.f.iter().enumerate().map(|(i, f)| json!([replay_id(i), if f.n.is_empty() { "?" } else { &f.n }, f.s,
            rec.hp0[i], 255, "", 1, f.m, 0, f.h, f.e])).collect::<Vec<_>>(),
    });
    if let Some(nx) = &rec.next {
        st["tier"] = json!(nx.tier);
        st["bout"] = json!(nx.bout);
    }
    let end = words.last().map_or(0.0, |w| w.0);
    Some(ReplayFeed { first, st, end, words, at: 0, t0, poses })
}
