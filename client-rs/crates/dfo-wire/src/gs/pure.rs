//! The pure functions of the game server's wire that the client computes: the frames it builds and the numbers it
//! rolls or hashes. Each matches its JS (named in its doc) on `conformance/fixtures/gs/vectors.json`.

use super::js::{self, get, num};
use super::laws::{
    GS_ADDRESS_MAX, GS_PASS_MAX, GS_REACHES, GS_SHEET_MATERIAL_MAX, GS_SHEET_SKILLS,
};
use super::other::{DUEL_TEMPLATE_MAX, MAX_STAT_VALUE, SKILL_HARD_CAP};
use super::read::{pick_box, pick_door};
use super::up::Pick;
use super::{
    door_step, GS_GUARD_REGISTRIES, GS_PICK_SNAPS_MAX, GS_TOLD_WHY, JUMP_BOOST_MAX,
    SPELL_EFFECT_KEYS,
};
use serde::Serialize;
use serde_json::Value;

/// gsWire.js `gsDoorRoll`: the roll in [0, 1) a blow's seed `ev` gives the power of code `code` (murmur3's mix).
pub fn door_roll(seed: u32, code: u32) -> f64 {
    let mut x = seed ^ code.wrapping_add(1).wrapping_mul(0x9e37_79b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    f64::from(x ^ (x >> 16)) / 4_294_967_296.0
}

/// gsWire.js `gsRollCode`: a registry's code, from 1; the mercy's; 0 for a name it does not know.
pub fn roll_code(name: &str) -> u32 {
    if name == "mercy" {
        return door_step::MERCY as u32;
    }
    GS_GUARD_REGISTRIES
        .iter()
        .position(|r| *r == name)
        .map_or(0, |i| i as u32 + 1)
}

/// A number's text as JS writes it, for the values a spell's key reads (whole numbers and short decimals).
fn js_number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e21 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// gsWire.js `spellKey`: FNV-1a over the spell's range, element and each real effect's numbers.
pub fn spell_key(spell: &Value) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    let mut mix = |v: Option<&Value>| {
        let text = match v {
            None | Some(Value::Null) => String::new(),
            Some(Value::Number(n)) => js_number(n.as_f64().unwrap_or(0.0)),
            other => js::js_string(other),
        };
        for unit in text.encode_utf16().chain(";".encode_utf16()) {
            hash = (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193);
        }
    };
    mix(get(spell, "rangeType"));
    mix(get(spell, "element"));
    for e in get(spell, "effects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if !num(get(e, "type")).is_some_and(|t| t >= 0.0) {
            continue;
        }
        for k in SPELL_EFFECT_KEYS {
            mix(get(e, k));
        }
    }
    hash
}

/// The input object PlayerMotor.update takes (gsWire.js `BITS` and the two axes).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[allow(missing_docs)]
pub struct MotorInput {
    pub forward: f64,
    pub strafe: f64,
    pub run: bool,
    pub auto_run: bool,
    pub back: bool,
    pub sneak: bool,
    pub jump: bool,
    pub up: bool,
    pub down: bool,
    pub crouch: bool,
}

impl MotorInput {
    fn bits(&self) -> [bool; 8] {
        [
            self.run,
            self.auto_run,
            self.back,
            self.sneak,
            self.jump,
            self.up,
            self.down,
            self.crouch,
        ]
    }
}

/// gsWire.js `encodeFrame`: one motor update as `[dt, yaw, pitch, forward, strafe, bits]`.
pub fn encode_frame(dt: f64, input: &MotorInput, yaw: f64, pitch: f64) -> [f64; 6] {
    let bits = input
        .bits()
        .iter()
        .enumerate()
        .fold(0u32, |b, (i, on)| if *on { b | 1 << i } else { b });
    let axis = |v: f64| if v.is_nan() { 0.0 } else { v };
    [
        dt,
        yaw,
        pitch,
        axis(input.forward),
        axis(input.strafe),
        f64::from(bits),
    ]
}

/// gsWire.js `inputOf`: the input back out of a frame's fields.
pub fn input_of(forward: f64, strafe: f64, bits: u32) -> MotorInput {
    let on = |i: u32| bits & (1 << i) != 0;
    MotorInput {
        forward,
        strafe,
        run: on(0),
        auto_run: on(1),
        back: on(2),
        sneak: on(3),
        jump: on(4),
        up: on(5),
        down: on(6),
        crouch: on(7),
    }
}

/// `^prefix-?\d+<sep>(.+)$`: what follows a lock key's head, or None.
fn after_head<'a>(key: &'a str, heads: &[&str], sep: char) -> Option<&'a str> {
    let rest = heads.iter().find_map(|h| key.strip_prefix(h))?;
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let tail = rest[digits..].strip_prefix(sep)?;
    let line_end = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    (digits > 0 && !tail.is_empty() && !tail.contains(line_end)).then_some(tail)
}

/// gsWire.js `pickFrameOf`: the `pick` frame for a lock the page opened, or None for one the server does not count.
/// `snaps` is the JS `Number(snaps)`: NaN reads as 0.
pub fn pick_frame_of(key: &str, snaps: f64) -> Option<Pick> {
    let t = snaps.trunc();
    let sn = if t.is_nan() || t == 0.0 {
        0.0
    } else {
        t.clamp(0.0, GS_PICK_SNAPS_MAX)
    } as u32;
    if let Some(door) = after_head(key, &["door:", "inner:"], ':').filter(|d| pick_door(d)) {
        return Some(Pick {
            k: door.into(),
            sn,
            b: None,
        });
    }
    after_head(key, &["d"], '|')
        .filter(|b| pick_box(b))
        .map(|b| Pick {
            k: b.into(),
            sn,
            b: Some(1),
        })
}

/// A damage door's word of a blow (gsWire.js `gsToldWhy`'s `how`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct How {
    pub round: bool,
    pub peer: bool,
    pub from_player: bool,
}

/// gsWire.js `gsToldWhy`: why a page tells its own number for a held foe, or None for the player's own shaft or spell.
pub fn told_why(kind: &str, how: How, striker: bool) -> Option<&'static str> {
    if how.round {
        return Some(GS_TOLD_WHY[0]);
    }
    if how.peer {
        return Some(GS_TOLD_WHY[1]);
    }
    if !how.from_player {
        return Some(if striker {
            GS_TOLD_WHY[2]
        } else {
            GS_TOLD_WHY[3]
        });
    }
    (kind != "arrow" && kind != "spell").then_some(GS_TOLD_WHY[4])
}

/// gsDeedLaw.js `deedMarkOf`: a mark held to the deed's law, each UTF-16 unit outside `[\w:.,|-]` made `_`, cut to
/// DEED_MARK_MAX units; None for an empty one.
pub fn deed_mark_of(s: &str) -> Option<String> {
    let m: String = s
        .encode_utf16()
        .take(super::laws::DEED_MARK_MAX)
        .map(|u| {
            char::from_u32(u32::from(u))
                .filter(|c| js::word_char(*c) || ":.,|-".contains(*c))
                .unwrap_or('_')
        })
        .collect();
    (!m.is_empty()).then_some(m)
}

/// gsAddress.js `gsAddressOf`: a game server's address as the client joins it, its scheme and host alone, or None.
pub fn address_of(value: &str) -> Option<String> {
    if value.is_empty() || js::js_len(value) > GS_ADDRESS_MAX || value.contains(['?', '#']) {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    let host = url.host_str().filter(|h| !h.is_empty())?;
    if !matches!(url.scheme(), "ws" | "wss")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
    {
        return None;
    }
    let port = url.port().map(|p| format!(":{p}")).unwrap_or_default();
    Some(format!("{}://{host}{port}", url.scheme()))
}

/// gsReach.js `gsReachOf`: the reach a word names, or `bay`.
pub fn reach_of(v: &str) -> &'static str {
    let word = v.trim_matches(js::js_space).to_lowercase();
    GS_REACHES
        .into_iter()
        .find(|r| *r == word)
        .unwrap_or(GS_REACHES[0])
}

/// gsWire.js `readStats`: a hello's motor stats as the server holds them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[allow(missing_docs)]
pub struct Stats {
    pub speed: f64,
    pub running: f64,
    pub swimming: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump: Option<f64>,
}

/// gsWire.js `readStats`: each stat held to [0, 1000] or its fallback; `jump` to [1, JUMP_BOOST_MAX] where it is.
pub fn read_stats(stats: &Value) -> Stats {
    let stat =
        |k: &str, fallback: f64| num(get(stats, k)).map_or(fallback, |v| v.clamp(0.0, 1000.0));
    Stats {
        speed: stat("speed", 50.0),
        running: stat("running", 30.0),
        swimming: stat("swimming", 30.0),
        jump: num(get(stats, "jump")).map(|j| j.clamp(1.0, JUMP_BOOST_MAX)),
    }
}

/// gsSheet.js `readGsSheet`: a hello's sheet as the server reads it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[allow(missing_docs)]
pub struct SheetRead {
    pub sk: Vec<u32>,
    pub st: Vec<u32>,
    pub w: Option<[u32; 2]>,
}

/// gsSheet.js `readGsSheet`: the sheet, or None for none or a malformed one (the hello still stands).
pub fn read_sheet(raw: &Value) -> Option<SheetRead> {
    let whole = |v: &Value, most: f64| {
        js::integer(Some(v)) && num(Some(v)).is_some_and(|n| (0.0..=most).contains(&n))
    };
    let wholes = |k: &str, n: usize, most: f64| {
        get(raw, k)
            .and_then(Value::as_array)
            .filter(|a| a.len() == n && a.iter().all(|v| whole(v, most)))
    };
    let as_u32 = |a: &Vec<Value>| a.iter().map(|v| v.as_f64().unwrap_or(0.0) as u32).collect();
    let sk = wholes("sk", GS_SHEET_SKILLS, SKILL_HARD_CAP)?;
    let st = wholes("st", 3, MAX_STAT_VALUE)?;
    let w = match get(raw, "w") {
        None => None,
        Some(Value::Array(w))
            if w.len() == 2
                && whole(&w[0], DUEL_TEMPLATE_MAX)
                && whole(&w[1], GS_SHEET_MATERIAL_MAX) =>
        {
            Some([
                w[0].as_f64().unwrap_or(0.0) as u32,
                w[1].as_f64().unwrap_or(0.0) as u32,
            ])
        }
        Some(_) => return None,
    };
    Some(SheetRead {
        sk: as_u32(sk),
        st: as_u32(st),
        w,
    })
}

/// base64url text to bytes, as gsPass.js `unb64u` reads it (atob refuses a length of 1 mod 4).
fn unb64u(text: &str) -> Option<Vec<u8>> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    };
    if text.is_empty() || text.len() % 4 == 1 {
        return None;
    }
    let sextets: Vec<u8> = text.bytes().map(val).collect::<Option<_>>()?;
    let mut out = Vec::with_capacity(sextets.len() * 3 / 4);
    for chunk in sextets.chunks(4) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, s)| n | u32::from(*s) << (18 - 6 * i));
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..chunk.len() - 1]);
    }
    Some(out)
}

/// gsPass.js `gsPassExpiry`: when a relay's pass runs out, in seconds, as its body says; None for text that is no pass.
/// Unchecked: the page reads its own pass only to ask for the next in time.
pub fn pass_expiry(pass: &str) -> Option<f64> {
    if js::js_len(pass) > GS_PASS_MAX {
        return None;
    }
    let body = &pass[..pass.find('.').unwrap_or(0)];
    let bytes = unb64u(body)?;
    let fields: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes)).ok()?;
    let e = fields.as_array()?.get(4);
    js::safe_integer(e).then(|| num(e)).flatten()
}
