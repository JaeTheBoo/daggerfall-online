//! The frames the game server sends the client, and the client's verdict on each.
//!
//! [`Down`] is a frame as the server builds it, one variant a kind. [`read_down`] is the client's reader for the
//! kinds it has one for (src/scenes/gsShadowHost.js `onmessage` and the hosts it hands each kind to): a frame its
//! reader refuses is dropped, never acted on. The other kinds the client reads field by field.

use super::js::{get, normalize};
use super::read;
use super::up::{frame, nullable, Flag, HelloStats, Nullable};
use serde::{Deserialize, Serialize};
use serde_json::Value;

frame!(/** `welcome`: the seat stands (game-server/src/seats.js:167). */ Welcome {
    room: String,
    /// The relay id the seat answers to, null for none.
    id: Nullable<String> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    /// The server's tick rate and its tick now.
    hz: u32,
    tick: u64,
    /// Whether the server has walls for the room.
    built: bool,
    /// The stats the server runs this body on.
    stats: HelloStats,
    /// 1: the server answers round trips.
    rt: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// 1: the room is open ground the page leads its foes in.
    led: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// The server corrects movement.
    enforce: Option<bool> = (default, skip_serializing_if = "Option::is_none"),
    /// The server runs the room's foes, judges `loot` (the foes stream's key), rolls this player's bonus (`lb`) and
    /// counts its vitals (`vt`).
    foes: Option<bool> = (default, skip_serializing_if = "Option::is_none"),
    loot: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    lb: Flag = (default, skip_serializing_if = "Option::is_none"),
    vt: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `files`: the marks of the server's game files, `[name, mark]` (seats.js:181). */ Files { gf: Vec<(String, String)> });
frame!(/** `id`: the relay id the seat answers to now, and whether it took the page's (seats.js:215). */ Id {
    id: Option<String>,
    ok: u8,
});
frame!(/** `flag`: the server saw the body ahead of it (seats.js:109); the client logs it. */ Flagged {
    why: String,
    metres: f64,
    #[serde(rename = "shortS")]
    short_s: f64,
    at: Vec<f64>,
});
frame!(/** `fix`: correction `n`, where the server last believed the body (shadow.js:262). */ Fix {
    n: u64,
    p: [f64; 3],
    why: Option<String> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `state`: the doors the server refused, as the room has them (shadow.js:219). */ State { a: Vec<Value> });
frame!(/** `foes`: the server's foes stream, `data` the relay wire's foes frame (rooms.js:134). */ Foes { data: Value });
frame!(/** `stood`: the answer to a `stand` ask `n`: the foe's number `i`, or `no` (foes.js:829). */ Stood {
    n: u32,
    i: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    no: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `loot`: the room's words on the containers the server judges (loot.js:107). */ Loot {
    /// The room words, each the room host's law's (src/systems/roomLoot.js).
    l: Vec<Value>,
    /// This player's bonus lists `[canon, g, pieces, h]`.
    b: Option<Vec<Value>> = (default, skip_serializing_if = "Option::is_none"),
    /// The ids of the pieces granted, `[claim, uid]`.
    u: Option<Vec<(String, String)>> = (default, skip_serializing_if = "Option::is_none"),
    /// The containers' own lists `[canon, g, pieces, h]`.
    s: Option<Vec<Value>> = (default, skip_serializing_if = "Option::is_none"),
    /// Why claims were refused, `[claim, why]`.
    n: Option<Vec<(String, String)>> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `blow`: the verdict on this player's blow, by `hit` (`q`), `shot` (`sh`) or `cast` (`sp`) (foes.js:596). */ Blow {
    i: u64,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    d: f64,
    no: Flag = (default, skip_serializing_if = "Option::is_none"),
    pz: Flag = (default, skip_serializing_if = "Option::is_none"),
    q: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    sh: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    sp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `maul`: the verdict on a held foe's blow at another, or between a held foe and the server's `fo` (heldBlows.js:85). */ Maul {
    i: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    fo: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    at: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    d: f64,
    far: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `fu`: a power's follow-up the server rolled, `w` its name (seatPowers.js:32). */ FollowUp {
    i: u64,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    d: f64,
    w: String,
});
/// A foe's spell as the server landed it on this player (`harm`'s `sv`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Landed {
    /// GS_SPELL_WORD bits.
    pub o: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f: Option<f64>,
    /// What lingers, `[code, rounds]` (GS_LINGER).
    pub fx: Vec<[u32; 2]>,
}
frame!(/** `harm`: a foe's blow at this player, rolled on the server (foes.js:512, shots.js:605, spells.js:776). */ Harm {
    i: u64,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    dmg: f64,
    far: Flag = (default, skip_serializing_if = "Option::is_none"),
    mh: Option<Vec<f64>> = (default, skip_serializing_if = "Option::is_none"),
    pt: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    bp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    k: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    ra: Flag = (default, skip_serializing_if = "Option::is_none"),
    sp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    rf: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    bk: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    bh: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    sl: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    w: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    ev: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    sv: Option<Landed> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `vit`: the server cut this player's health (`c`), magicka (`cm`) or fatigue (`cf`) at word `w`, or called it dead (seatVitals.js:763). */ Vit {
    w: u32,
    c: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    d: Flag = (default, skip_serializing_if = "Option::is_none"),
    cm: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    cf: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `gain`: what this player's spell gave back, and a rider's bundle (spells.js:571). */ Gain {
    h: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    f: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    m: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    r: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    rn: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `fx`: a round the server ran on what a foe's spell left on this player (seatMagic.js:433). */ Fx {
    l: Vec<[u32; 2]>,
    f: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    m: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    dmg: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    w: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    ev: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `spell`: the server's word on cast `n`: the magicka `c` it took, the count `m` after (spells.js:240). */ Spell {
    n: u32,
    c: f64,
    m: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    no: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `calm`: a foe a language check calmed, its kind `m` and the skill `s` (seatSenses.js:66). */ Calm {
    i: u64,
    m: u32,
    s: u32,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `worn`: the answer to wear `q`, with `why` and the set the server holds where it refused (seatWear.js:110). */ Worn {
    q: u32,
    ok: u8,
    why: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    worn: Option<Vec<(String, u8)>> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `kit`: what each character wears, by relay id, rows of wire.js's look law, or null for one gone (seatWear.js:165). */ Kit {
    k: Vec<(String, Option<Vec<Value>>)>,
});
frame!(/** `deed`: the answer to a pocket (`pp`), a meeting (`tg`) or a bash (`bs`) (seatDeeds.js:133, :159, seatBash.js:31). */ Deed {
    k: String,
    q: u32,
    ok: u8,
    g: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    s: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    n: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    no: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `stats`: the record was read after the welcome: the body runs on these (seatUnread.js:65). */ Stats { stats: HelloStats });
frame!(/** `rt`: a round trip's answer (seatFeel.js:163). */ Rt { n: u16 });

/// A frame the game server sends the client, tagged by `t`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Down {
    Welcome(Welcome),
    Files(Files),
    Id(Id),
    Flag(Flagged),
    Fix(Fix),
    State(State),
    Foes(Foes),
    Stood(Stood),
    Loot(Loot),
    Blow(Blow),
    Maul(Maul),
    Fu(FollowUp),
    Harm(Harm),
    Vit(Vit),
    Gain(Gain),
    Fx(Fx),
    Spell(Spell),
    Calm(Calm),
    Worn(Worn),
    Kit(Kit),
    Deed(Deed),
    Stats(Stats),
    Rt(Rt),
}

impl Down {
    /// The frame back from its JSON value. Numbers are read as JS reads them, so `3.0` is a whole 3.
    pub fn from_value(v: &Value) -> Result<Self, serde_json::Error> {
        Self::deserialize(normalize(v))
    }
    /// The frame's text, as the server writes it.
    pub fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// The client's reader's verdict on a server frame: Some(true) read, Some(false) dropped, None for a kind the
/// client reads field by field with no reader (welcome, id, flag, state, foes, stood, stats, rt).
pub fn read_down(frame: &Value) -> Option<bool> {
    let t = get(frame, "t").and_then(Value::as_str)?;
    Some(match t {
        "files" => read::files(frame),
        "fix" => read::fix(frame),
        "loot" => read::loot(frame),
        "blow" => read::blow(frame),
        "maul" => read::maul(frame),
        "fu" => read::follow_up(frame),
        "harm" => read::harm(frame),
        "vit" => read::vit_down(frame),
        "gain" => read::gain(frame),
        "fx" => read::fx(frame),
        "spell" => read::spell(frame),
        "calm" => read::calm(frame),
        "worn" => read::worn(frame),
        "kit" => read::kit(frame),
        "deed" => read::deed_answer(frame),
        _ => return None,
    })
}
