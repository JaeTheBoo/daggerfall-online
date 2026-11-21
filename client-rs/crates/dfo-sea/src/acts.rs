//! The sea's acts as the page asks them: a kind and its arguments, which the home and the judge answer
//! (`src/scenes/seaHeld.js`, `src/scenes/naval/seaFightHeld.js`; their doors in `src/net/realm/actKinds.js`). The
//! client sends the intent and shows the answer; the judge decides the gold, the plunder and the credit.
//!
//! Each builder gives the arguments the JS sends. [`act_ok`] is the door the home holds them to, without the act's
//! own id (`i`) and the home's seed (`r`), which the act layer stamps.

use serde_json::{json, Map, Value};

use crate::js::safe_int;

/// `src/net/wire.js` WORLD_PIXEL_BOUND: a world pixel's bound either way.
pub const WORLD_PIXEL_BOUND: i64 = 8192;

/// The sea's act kinds the page asks.
pub const SEA_ACT_KINDS: [&str; 14] = [
    "chartRead",
    "cacheRaise",
    "jobTake",
    "jobDone",
    "jobDrop",
    "seaMeet",
    "seaShot",
    "seaTake",
    "seaCask",
    "seaClaim",
    "taskTake",
    "taskStudy",
    "taskHaul",
    "taskDrop",
];

/// A chart read from the pack: the piece's id (`chartReadHeld`).
pub fn chart_read(uid: &str) -> Value {
    json!({ "u": uid })
}
/// A treasure cache raised by its seed (`cacheRaiseHeld`).
pub fn cache_raise(seed: f64) -> Value {
    json!({ "s": crate::js::to_uint32(seed) })
}
/// A delivery taken: its id, the port it goes to (`"x,y"`) and its pay (`jobTakeHeld`).
pub fn job_take(id: &str, to: &str, pay: i64) -> Value {
    json!({ "o": id, "t": to, "p": pay })
}
/// A delivery handed over (`jobDoneHeld`).
pub fn job_done(id: &str) -> Value {
    json!({ "o": id })
}
/// A delivery given up (`jobDropHeld`).
pub fn job_drop(id: &str) -> Value {
    json!({ "o": id })
}
/// A ship of the sea met (`seaMeetOf`): her seed, her class's row, the map pixel the player sails at, and her waters
/// (0 open water, 1 the deep, 2 and up the Eltheric Ocean's bands).
pub fn sea_meet(seed: f64, class_row: usize, x: i64, y: i64, waters: i64) -> Value {
    json!({ "s": crate::js::to_uint32(seed), "c": class_row, "x": x, "y": y, "w": waters })
}
/// A ship taken as a prize (`src/scenes/naval/seaFightHeld.js`'s `seaTake`).
pub fn sea_take(seed: f64) -> Value {
    json!({ "s": crate::js::to_uint32(seed) })
}
/// A prize kept in the yard: her seed and her deed's id (`seaClaim`).
pub fn sea_claim(seed: f64, uid: i64) -> Value {
    json!({ "s": crate::js::to_uint32(seed), "u": uid })
}

fn whole(v: Option<&Value>, least: f64, most: f64) -> bool {
    safe_int(v).is_some_and(|n| (n as f64) >= least && (n as f64) <= most)
}
fn ship_number(v: Option<&Value>) -> bool {
    whole(v, 1.0, 9007199254740991.0)
}
fn pixel_ok(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|n| n.abs() < WORLD_PIXEL_BOUND)
}
fn str_of<'a>(a: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str)
}
/// `src/net/realm/saveOwners.js` JOB_ID_RE: `x,y:serial:n`.
pub fn job_id_ok(s: &str) -> bool {
    let mut parts = s.split(':');
    let (Some(place), Some(serial), Some(n), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    port_ok(place) && digits(serial, 1, 7) && digits(n, 1, 2)
}
fn digits(s: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}
/// `-?\d{1,5},-?\d{1,5}`: a port's map pixel.
fn port_ok(s: &str) -> bool {
    let Some((x, y)) = s.split_once(',') else { return false };
    let signed = |p: &str| digits(p.strip_prefix('-').unwrap_or(p), 1, 5);
    signed(x) && signed(y)
}
/// `src/net/realm/pieceBookShape.js` PIECE_UID_RE: sixteen lower hex digits.
fn uid_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// The home's door for a sea act's arguments (`src/net/realm/actKinds.js` ACT_KINDS[kind].ok, less the act id and the seed): whether
/// the home takes them. An unknown kind is refused.
pub fn act_ok(kind: &str, a: &Value) -> bool {
    let Some(a) = a.as_object() else { return false };
    let g = |k: &str| a.get(k);
    let job = || str_of(a, "o").is_some_and(job_id_ok);
    match kind {
        "chartRead" => uid_ok(g("u")),
        "cacheRaise" | "seaTake" => whole(g("s"), 0.0, 4294967295.0),
        "jobTake" => job() && str_of(a, "t").is_some_and(port_ok) && whole(g("p"), 5.0, 1_000_000.0),
        "jobDone" | "jobDrop" | "taskHaul" | "taskDrop" => job(),
        "seaMeet" => {
            whole(g("s"), 0.0, 4294967295.0)
                && whole(g("c"), 0.0, 63.0)
                && pixel_ok(g("x"))
                && pixel_ok(g("y"))
                && whole(g("w"), 0.0, 15.0)
        }
        "seaShot" => {
            let z = g("z").and_then(Value::as_array);
            let p = g("p").and_then(Value::as_array);
            whole(g("s"), 0.0, 4294967295.0)
                && ship_number(g("u"))
                && whole(g("d"), 0.0, 3.0)
                && whole(g("l"), 0.0, 3.0)
                && whole(g("v"), 0.0, 4294967295.0)
                && z.is_some_and(|z| (1..=8).contains(&z.len()) && z.iter().all(|x| whole(Some(x), 0.0, 2.0)))
                && p.is_some_and(|p| p.len() == 4 && p.iter().all(Value::is_number))
        }
        "seaCask" => whole(g("s"), 0.0, 4294967295.0) && whole(g("n"), 0.0, 3.0),
        "seaClaim" => whole(g("s"), 0.0, 4294967295.0) && ship_number(g("u")),
        "taskTake" => {
            job()
                && whole(g("k"), 0.0, 3.0)
                && whole(g("p"), 0.0, 1_000_000.0)
                && whole(g("d"), 1.0, 5.0)
                && whole(g("x"), -100_000.0, 100_000.0)
                && whole(g("y"), -100_000.0, 100_000.0)
                && whole(g("c"), -1.0, 63.0)
        }
        "taskStudy" => job() && whole(g("s"), 0.0, 4294967295.0),
        _ => false,
    }
}
