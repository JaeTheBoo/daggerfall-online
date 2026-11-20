//! The frames the client sends the game server, and the server's verdict on each.
//!
//! [`Up`] is a frame as the client builds it, one variant a kind, its fields under their JS names: serialising one
//! gives the frame the JS sends (numbers aside: `1.0` for JS's `1`, which `JSON.parse` reads as the same number).
//! [`read_up`] is the server's door (game-server/src/gameServer.js and seats.js `readFrame`): the close a frame gets,
//! or none. The server's readers, not serde, decide what a frame is: a frame serde would take may still be refused.

use super::door::{CLOSE_BAD_FRAME, CLOSE_BAD_HELLO};
use super::js::{among_str, get, integer, js_len, normalize, nullish, num, string};
use super::read;
use super::{IN_DT_MAX, IN_FRAMES_MAX};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A field that may be missing, null or a value: `None` missing, `Some(None)` null.
pub type Nullable<T> = Option<Option<T>>;

/// serde for a [`Nullable`] field: missing stays missing, null stays null.
pub mod nullable {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    /// A missing field is skipped by `skip_serializing_if`; null and a value are written.
    pub fn serialize<S: Serializer, T: Serialize>(
        v: &Option<Option<T>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match v {
            Some(Some(x)) => x.serialize(s),
            _ => s.serialize_none(),
        }
    }
    /// A field that is there is `Some`, null or not.
    pub fn deserialize<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
        d: D,
    ) -> Result<Option<Option<T>>, D::Error> {
        Option::<T>::deserialize(d).map(Some)
    }
}

/// A flag the JS writes as `1` where it is set and leaves out where it is not.
pub type Flag = Option<u8>;

/// The motor stats a hello claims.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HelloStats {
    pub speed: f64,
    pub running: f64,
    pub swimming: f64,
    /// The jump boost without a Jump spell (gsShadowHost.js `jumpBase`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump: Option<f64>,
}

/// The sheet a hello claims (gsSheet.js `gsSheetOf`): four skills, three attributes, the weapon in hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub sk: Vec<u32>,
    pub st: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<[u32; 2]>,
}

/// A made spell a cast carries: range, element, each real effect's numbers in SPELL_EFFECT_KEYS order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Carried {
    pub r: u8,
    pub e: u8,
    pub f: Vec<Vec<i32>>,
}

/// The piece an item's cast came from: its id `u`, or its place `p` in the pack, and its spell `s`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Used {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p: Option<u32>,
    pub s: u32,
}

/// The technique a loose is (gsShots.js `techniquePart`): its id, and a Volley's fall (`c`, `r`) or one of its
/// shafts (`v`, `k`), with its shafts `n` and the conjured ones' bits `m`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotTechnique {
    pub i: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub k: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub m: Option<u32>,
}

/// A rest's ask for its encounter (roomEncounters.js `RestAsk`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RestAsk {
    pub t: u32,
    pub lo: f64,
    pub hi: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v: Flag,
    pub f: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<[f64; 3]>,
}

/// A revenant's terms on an ask (gsWire.js `readGsRevenant`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Revenant {
    pub id: String,
    pub rk: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wr: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wd: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ad: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wq: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dr: Flag,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nm: Flag,
}

macro_rules! frame {
    ($(#[$doc:meta])* $name:ident { $($(#[$fdoc:meta])* $field:ident : $ty:ty $(= $attr:tt)?),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        pub struct $name { $($(#[$fdoc])* $(#[serde $attr])? pub $field: $ty),* }
    };
}
pub(crate) use frame;

frame!(/** `hello`: the first frame on a socket (gsShadowHost.js:267). */ Hello {
    /// The identity token the session minted for room `gs`.
    tok: String,
    room: String,
    /// The relay id, and the relay's pass for it (gsPass.js).
    id: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    pass: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    stats: HelloStats,
    sheet: Option<Sheet> = (default, skip_serializing_if = "Option::is_none"),
    /// 1: this client reports its health (gsVitalsHost.js `hello`).
    vt: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// The page's build tag; another build than the server's is closed CLOSE_OLD_PAGE.
    bt: Option<String> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `in`: the input batch, one entry a PlayerMotor update (gsShadowHost.js:411). */ In {
    /// `[dt, yaw, pitch, forward, strafe, bits]` each (pure.rs `encode_frame`).
    f: Vec<[f64; 6]>,
    /// The frames the body jumped on.
    j: Vec<u32>,
    /// Where the body stands, in the room's frame.
    p: [f64; 3],
    /// The water's level in the room's frame, null for none: always written.
    w: Option<f64>,
    free: bool,
    anchor: bool,
    /// The motor's step clock, on a free or anchored batch.
    a: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    /// 1: the weapon is sheathed.
    h: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// The last `fix` obeyed.
    n: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    /// A building's turn `[m0, m2, m8, m10]`, on an anchoring batch.
    o: Option<[f64; 4]> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `act`: door and platform records, mirrored from the relay's (gsShadowHost.js:208). */ Act {
    /// The level's ActionSystem records, each its own law's.
    a: Vec<Value>,
});
frame!(/** `id`: a changed relay id or pass (gsShadowHost.js:379). */ Id {
    id: String,
    pass: Option<String> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `staff`: a staff member's /heal or /god (gsShadowHost.js:192). */ Staff {
    k: String,
    on: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `pick`: a lock the page opened, and the picks that snapped (gsWire.js `pickFrameOf`). */ Pick {
    k: String,
    sn: u32,
    /// 1: a chest's or a crate's place, not a door's key.
    b: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `hit`: a blow on one of the server's foes (gsFoesHost.js:76, gsBlowHost.js:102, gsToldHost.js:73). */ Hit {
    i: u64,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    kind: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    /// The page's own number: read only for a told blow (`wy`).
    dmg: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    q: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    /// The piece the swing struck with: `[template, material]` and its id, or `bh` 1 the bare hand.
    w: Option<[u32; 2]> = (default, skip_serializing_if = "Option::is_none"),
    u: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    bh: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// The swing's terms (gsSwingTerms.js): way, off hand, technique and its press.
    sw: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    oh: Flag = (default, skip_serializing_if = "Option::is_none"),
    tc: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    tu: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    /// Why the page tells its number (GS_TOLD_WHY by place), and the proof it names: a fall, a quest's kill.
    wy: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    fl: Flag = (default, skip_serializing_if = "Option::is_none"),
    qk: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `ally`: a companion's swing, shaft (`sh`) or spell (`sp`) at a foe (gsFoesHost.js:68, gsFoeCasts.js:43). */ Ally {
    i: u64,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    n: u64,
    m: u32,
    f: [f64; 3],
    sh: Flag = (default, skip_serializing_if = "Option::is_none"),
    sp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `fcast`: a held foe's spell, as the page that leads it tells it (gsFoeCasts.js:73). */ FoeCast {
    i: u64,
    sp: u32,
    on: Vec<u64> = (default),
    rf: Flag = (default, skip_serializing_if = "Option::is_none"),
    ab: Flag = (default, skip_serializing_if = "Option::is_none"),
    me: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `charge`: a rider's mount ran into held foe `i` (gsToldHost.js:57). */ Charge { i: u64 });
frame!(/** `cast`: a spell this player released (gsMagicHost.js:115). */ Cast {
    n: u32,
    /// Its place in the book, or `it` the piece it came from.
    k: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    /// Its key (pure.rs `spell_key`).
    h: u32,
    /// The eye, or null.
    e: Nullable<[f64; 3]> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    /// The aim; the server makes it a unit.
    d: [f64; 3],
    s: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    m: Option<Carried> = (default, skip_serializing_if = "Option::is_none"),
    it: Option<Used> = (default, skip_serializing_if = "Option::is_none"),
    o: Flag = (default, skip_serializing_if = "Option::is_none"),
    a: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    rz: Flag = (default, skip_serializing_if = "Option::is_none"),
    on: Option<Vec<u32>> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `gift`: cast `n` reached the mates of relay ids `as` (gsMagicHost.js:151). */ Gift {
    n: u32,
    r#as: Vec<String>,
});
frame!(/** `reflect`: this player turned foe `i`'s spell `sp` back (gsMagicHost.js:214). */ Reflect {
    i: u64,
    sp: u32,
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `shot`: a shaft loosed (gsShots.js `gsShotOf`). */ Shot {
    n: u32,
    /// Where it left, mm-rounded.
    o: [f64; 3],
    d: [f64; 3],
    /// How long the bow was drawn, ms.
    dr: f64,
    w: [u32; 2],
    /// 1: a conjured arrow.
    s: Flag = (default, skip_serializing_if = "Option::is_none"),
    oh: Flag = (default, skip_serializing_if = "Option::is_none"),
    /// The held foe the shaft met, where the server flies none.
    on: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    tc: Option<ShotTechnique> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `rest`: a rest's ask for its encounter (gsFoesHost.js:172). */ Rest { rs: RestAsk });
frame!(/** `stand`: an ask that the server stand a foe of the page's (gsLedHost.js:218, :312). */ Stand {
    n: u32,
    m: u32,
    p: [f64; 3],
    y: Option<f64> = (default, skip_serializing_if = "Option::is_none"),
    g: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    pc: Flag = (default, skip_serializing_if = "Option::is_none"),
    ld: Flag = (default, skip_serializing_if = "Option::is_none"),
    al: Flag = (default, skip_serializing_if = "Option::is_none"),
    z: Flag = (default, skip_serializing_if = "Option::is_none"),
    bt: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    cp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    rl: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    hm: Flag = (default, skip_serializing_if = "Option::is_none"),
    sb: Flag = (default, skip_serializing_if = "Option::is_none"),
    hp: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    q: Flag = (default, skip_serializing_if = "Option::is_none"),
    wl: Flag = (default, skip_serializing_if = "Option::is_none"),
    cy: Flag = (default, skip_serializing_if = "Option::is_none"),
    ek: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    er: Flag = (default, skip_serializing_if = "Option::is_none"),
    lv: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    sd: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    rv: Option<Revenant> = (default, skip_serializing_if = "Option::is_none"),
    /// The relay's grant the foe stands on, whole (grantLaw.js), and its member.
    gr: Option<Value> = (default, skip_serializing_if = "Option::is_none"),
    gi: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `led`: where the led foes stand, `[i, x, y, z, facing]` each (gsLedHost.js:518). */ Led { f: Vec<[f64; 5]> });
frame!(/** `gone`: the page took down led foe `i` (gsLedHost.js:491). */ Gone { i: u64 });
frame!(/** `fate`: a held revenant rose (`k` 1, `rk` its rank) or knelt (`k` 2) (gsLedHost.js:187). */ Fate {
    i: u64,
    k: u8,
    rk: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `named`: a held foe took a revenant's name (gsLedHost.js:514). */ Named { i: u64, rv: Revenant });
frame!(/** `swing`: a led foe's blow came due, at the player, at held foe `at`, or at the server's foe `fo` (gsMaulHost.js:50). */ Swing {
    i: u64,
    at: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    fo: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    sh: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `sneak`: the page practised Stealth where the server runs the room (gsFoesHost.js:126). */ Sneak {});
frame!(/** `deed`: an act the server rolls (gsDeedLaw.js): pp, tk, pl, dr, tg, bs, ci, id; `c` the page's count (deedDoor.js:67). */ Deed {
    k: String,
    q: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    m: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    i: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    xs: Flag = (default, skip_serializing_if = "Option::is_none"),
    c: Option<u64> = (default, skip_serializing_if = "Option::is_none"),
    o: Option<u8> = (default, skip_serializing_if = "Option::is_none"),
    sn: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    lv: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    g: Flag = (default, skip_serializing_if = "Option::is_none"),
    x: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
    u: Option<Vec<String>> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `claim`: a take from a container the server judges (gsBodyHost.js:109). */ Claim {
    /// The room word (roomLoot.js `claimWord`): `k` the container, its terms, and `bq` or `q` the claim.
    w: Value,
});
frame!(/** `pull`: a staff member brings a player by relay id, account or name (gsStaffPull.js:16). */ Pull {
    id: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    a: Option<String> = (default, skip_serializing_if = "Option::is_none"),
    nm: Option<String> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `mark`: the page laid a Recall's anchor (gsMarkTell.js:24). */ Mark {});
frame!(/** `vit`: the page's report of its vitals (gsVitalsHost.js:143). */ Vit {
    n: u32,
    w: u32,
    h: f64,
    hm: f64,
    m: Nullable<f64> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    mm: Nullable<f64> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    f: Nullable<f64> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    fm: Nullable<f64> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    cv: Nullable<u32> = (default, skip_serializing_if = "Option::is_none", with = "nullable"),
    /// Potions drunk (pvpVitals.js DECLARE), each bottle's recipe, the damage door's claims `[w, code, n]`.
    u: Option<Vec<u8>> = (default, skip_serializing_if = "Option::is_none"),
    p: Option<Vec<i64>> = (default, skip_serializing_if = "Option::is_none"),
    g: Option<Vec<[f64; 3]>> = (default, skip_serializing_if = "Option::is_none"),
    rz: Flag = (default, skip_serializing_if = "Option::is_none"),
    it: Option<Vec<u32>> = (default, skip_serializing_if = "Option::is_none"),
    pl: Option<Vec<u8>> = (default, skip_serializing_if = "Option::is_none"),
    x: Flag = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `wear`: the worn set, `[id, slot]` a piece, and the slots of pieces with no id (gsWearHost.js:70). */ Wear {
    q: u32,
    worn: Vec<(String, u8)>,
    x: Option<Vec<u8>> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `gfx`: the marked files whose copy is not the server's (gsFileCheck.js:51). */ Gfx { f: Vec<String> });
frame!(/** `trip`: a journey's line in world metres `[x, z]`, and its near-enemies pace; no line ends it (gsTripTell.js:59). */ Trip {
    w: Option<Vec<[f64; 2]>> = (default, skip_serializing_if = "Option::is_none"),
    f: Option<u32> = (default, skip_serializing_if = "Option::is_none"),
});
frame!(/** `renown`: a Renown order the account service signed (gsRenownUp.js:24). Its text must begin RENOWN_HEAD. */ Renown { order: String });
frame!(/** `rt`: a round trip's ask (combatFeel.js:348); its text must be exactly `{"t":"rt","n":N}`. */ Rt { n: u16 });

/// A frame the client sends the game server, tagged by `t`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Up {
    Hello(Hello),
    In(In),
    Act(Act),
    Id(Id),
    Staff(Staff),
    Pick(Pick),
    Hit(Hit),
    Ally(Ally),
    Fcast(FoeCast),
    Charge(Charge),
    Cast(Cast),
    Gift(Gift),
    Reflect(Reflect),
    Shot(Shot),
    Rest(Rest),
    Stand(Stand),
    Led(Led),
    Gone(Gone),
    Fate(Fate),
    Named(Named),
    Swing(Swing),
    Sneak(Sneak),
    Deed(Deed),
    Claim(Claim),
    Pull(Pull),
    Mark(Mark),
    Vit(Vit),
    Wear(Wear),
    Gfx(Gfx),
    Trip(Trip),
    Renown(Renown),
    Rt(Rt),
}

impl Up {
    /// The frame's text, as the client puts it on the socket.
    pub fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
    /// A frame back from its JSON value. Numbers are read as JS reads them, so `3.0` is a whole 3.
    pub fn from_value(v: &Value) -> Result<Self, serde_json::Error> {
        Self::deserialize(normalize(v))
    }
}

/// Why the server closes a socket over a frame: the close code and its reason, as seats.js says them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// CLOSE_BAD_HELLO or CLOSE_BAD_FRAME.
    pub code: u16,
    /// `bad <kind>`, `bad input`, `hello first`, `not a frame`.
    pub reason: String,
}

/// The server's verdict on one frame the client sent: Ok where it reads on, Err with the close it answers. `hello`
/// is read as the first frame of a socket is; a kind the server does not know is ignored, as it is.
///
/// What is left to the server's state (a token's signature, a pass's seal, a renown order's, the build tag against
/// the server's own, whether an `act` record's door is near) is not judged here. A claim's pieces are taken as items
/// ([`super::room::TrustItems`]); [`read_up_with`] holds them to an item law.
pub fn read_up(frame: &Value) -> Result<(), Refused> {
    read_up_with(frame, &super::room::TrustItems)
}

/// [`read_up`], a claim's room word's pieces judged by `items`.
pub fn read_up_with(frame: &Value, items: &dyn super::room::ItemLaw) -> Result<(), Refused> {
    let bad = |reason: &str| {
        Err(Refused {
            code: CLOSE_BAD_FRAME,
            reason: reason.into(),
        })
    };
    if !frame.is_object() && !frame.is_array() {
        return Err(Refused {
            code: CLOSE_BAD_HELLO,
            reason: "not a frame".into(),
        });
    }
    let t = get(frame, "t").and_then(Value::as_str).unwrap_or("");
    let ok = match t {
        "hello" => {
            return if get(frame, "tok").is_some_and(Value::is_string)
                && get(frame, "room").is_some_and(Value::is_string)
            {
                Ok(())
            } else {
                Err(Refused {
                    code: CLOSE_BAD_HELLO,
                    reason: "hello first".into(),
                })
            }
        }
        "in" => {
            return if read::input_batch(frame) {
                Ok(())
            } else {
                bad("bad input")
            };
        }
        "act" => get(frame, "a")
            .and_then(Value::as_array)
            .is_some_and(|a| a.len() <= super::ACT_RECORDS_MAX),
        "trip" => read::trip(frame),
        "pick" => read::pick(frame),
        "id" => read::who_id(get(frame, "id")),
        "hit" => read::hit(frame),
        "ally" => read::ally_blow(frame),
        "fcast" => read::foe_cast(frame),
        "charge" => read::charge(frame),
        "cast" => read::cast(frame),
        "gift" => read::gift(frame),
        "reflect" => read::reflect(frame),
        "shot" => read::shot(frame),
        "rest" => read::rest(frame),
        "stand" => read::stand(frame),
        "led" => read::led(frame),
        "gone" => read::gone(frame),
        "fate" => read::fate(frame),
        "named" => read::named(frame),
        "swing" => read::swing(frame),
        "deed" => read::deed(frame),
        "claim" => read::claim(frame, items),
        "staff" => read::staff(frame),
        "pull" => read::pull(frame),
        "vit" => read::vit(frame),
        "wear" => read::wear(frame),
        "gfx" => read::files_differ(frame),
        _ => true,
    };
    if ok {
        Ok(())
    } else {
        bad(&format!("bad {t}"))
    }
}

/// actionSystem.js `ACTION_STATES`: a door's or a platform's states.
pub const ACTION_STATES: [&str; 4] = ["start", "forward", "end", "reverse"];
/// actionSystem.js `ACTION_LOCK_MAX`.
pub const ACTION_LOCK_MAX: f64 = 255.0;

/// actionSystem.js `validActionRecord`: whether one record of an `act` (or a `state`) is a door's or a platform's
/// state the server reads. A record of no shape is passed over, never a refused frame.
pub fn act_record(r: &Value) -> bool {
    let g = |k: &str| get(r, k);
    let unit = |v: Option<&Value>| num(v).is_some_and(|n| (0.0..=1.0).contains(&n));
    r.is_object()
        && string(g("key")).is_some_and(|k| !k.is_empty() && js_len(k) <= 128)
        && among_str(g("state"), &ACTION_STATES)
        && unit(g("t"))
        && (nullish(g("lock"))
            || (integer(g("lock"))
                && num(g("lock")).is_some_and(|n| (0.0..=ACTION_LOCK_MAX).contains(&n))))
        && (nullish(g("moveState"))
            || (among_str(g("moveState"), &ACTION_STATES)
                && (nullish(g("moveT")) || unit(g("moveT")))))
}

/// One motor update as the server replays it: `dt` cut to IN_DT_MAX, `forward` and `strafe` held to [-1, 1].
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MotorFrame(pub f64, pub f64, pub f64, pub f64, pub f64, pub u32);

/// An `in` frame as the server reads it (gsWire.js `InputBatch`), field for field.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InputBatch {
    pub frames: Vec<MotorFrame>,
    pub pos: [f64; 3],
    pub water: Option<f64>,
    pub free: bool,
    pub anchor: bool,
    pub turn: Option<[f64; 4]>,
    pub fix: f64,
    pub jumps: Option<Vec<u32>>,
    pub phase: Option<f64>,
    pub sheathed: bool,
}

/// gsWire.js `readInputBatch`: the batch the server replays, or None where it closes the socket `bad input`.
pub fn read_input_batch(frame: &Value) -> Option<InputBatch> {
    if !read::input_batch(frame) {
        return None;
    }
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    let list = |k: &str| {
        get(frame, k)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let frames = list("f")
        .iter()
        .map(|e| {
            let e: Vec<f64> = e
                .as_array()
                .map(|e| e.iter().map(n).collect())
                .unwrap_or_default();
            MotorFrame(
                e[0].min(IN_DT_MAX),
                e[1],
                e[2],
                e[3].clamp(-1.0, 1.0),
                e[4].clamp(-1.0, 1.0),
                e[5] as u32,
            )
        })
        .collect::<Vec<_>>();
    debug_assert!(frames.len() <= IN_FRAMES_MAX);
    let p = list("p");
    let opt = |k: &str| get(frame, k).and_then(Value::as_f64);
    let truthy = |k: &str| super::js::truthy(get(frame, k));
    let turn = get(frame, "o")
        .and_then(Value::as_array)
        .map(|o| [n(&o[0]), n(&o[1]), n(&o[2]), n(&o[3])]);
    let jumps = get(frame, "j")
        .filter(|j| super::js::truthy(Some(j)))
        .and_then(Value::as_array)
        .map(|j| j.iter().map(|i| n(i) as u32).collect());
    Some(InputBatch {
        frames,
        pos: [n(&p[0]), n(&p[1]), n(&p[2])],
        water: opt("w"),
        free: truthy("free"),
        anchor: truthy("anchor"),
        turn,
        fix: opt("n").unwrap_or(0.0),
        jumps,
        phase: opt("a"),
        sheathed: super::js::is(get(frame, "h"), 1.0),
    })
}
