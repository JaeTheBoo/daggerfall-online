//! Relay to client: the frames the relay sends, and the client reader's state-free drops.

use super::client::LIVE_EVENTS;
use super::limits as L;
use super::{
    chat_says_something, integer, is_object, js_f64, js_f64_opt, js_len, pose_ok, safe_int, Body,
    Pose,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Why the client's reader drops a relay frame whatever its state: the frame is no frame, its kind is unknown, or a
/// field its kind's arm reads is out of law. The reader says nothing back; the frame is simply not acted on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ignored(pub String);

impl std::fmt::Display for Ignored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Ignored {}

/// The room's welcome, the answer to a hello: my id, the peers here, the host, the room's memory, the relay's clock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    /// My id, as the room took it.
    pub id: String,
    /// The peers in range: `{id, name, look, pose, title?, glyphs?, lv?, gt?, sub?...}`.
    pub peers: Vec<Value>,
    /// The room's host, or null.
    pub host: Value,
    /// The room's memory, or null.
    pub world: Value,
    /// The relay's clock, epoch ms.
    #[serde(serialize_with = "js_f64")]
    pub now: f64,
    /// Every other field the welcome carries (`v` the relay's version, `gm`, `n`, `gs`, `gp`, `ev`, `home`...).
    #[serde(flatten)]
    pub rest: Body,
}

/// A peer that joined: its id, name, look and pose, and its badge when it has one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Join {
    /// The peer's id.
    pub id: String,
    /// The rest (`name`, `look`, `pose`, `title`, `glyphs`, `lv`, `gt`, `sub`, `n`...).
    #[serde(flatten)]
    pub rest: Body,
}

/// A frame naming one peer and carrying an opaque `data` (the room's memory, foes, a blow, an act).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Said {
    /// Whose it is.
    pub id: String,
    /// What they said, opaque to the relay.
    pub data: Body,
    /// The rest (`g` the grant law's word...).
    #[serde(flatten)]
    pub rest: Body,
}

/// A time a state lasts to, epoch seconds (0: lifted).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Until {
    /// Epoch seconds; 0 when lifted.
    pub until: i64,
    /// Any other field.
    #[serde(flatten)]
    pub rest: Body,
}

/// A line the server says, known by its kind alone (no id, no name to forge).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// The words.
    pub text: String,
    /// When, epoch ms.
    #[serde(
        default,
        serialize_with = "js_f64_opt",
        skip_serializing_if = "Option::is_none"
    )]
    pub at: Option<f64>,
    /// Any other field.
    #[serde(flatten)]
    pub rest: Body,
}

/// Every frame the relay may send the client, tagged by `t`. A [`Body`] variant is read by its kind's own law in
/// the JS (`validGateOut`, `validSocialFrame`...), named on each; the body travels exactly as sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum RelayToClient {
    /// The answer to my hello.
    #[serde(rename = "welcome")]
    Welcome(Welcome),
    /// A peer joined.
    #[serde(rename = "join")]
    Join(Join),
    /// A peer left (`n`: the room's count now).
    #[serde(rename = "leave")]
    Leave(Join),
    /// A peer's pose.
    #[serde(rename = "pose")]
    Pose {
        /// The peer.
        id: String,
        /// The pose.
        p: Pose,
    },
    /// The second wire's batch of poses: `[id, slim pose]` each.
    #[serde(rename = "poses")]
    Poses {
        /// The entries.
        l: Vec<Value>,
    },
    /// The second wire's batch of frames, in the order the room said them.
    #[serde(rename = "fb")]
    Fb {
        /// The frames.
        f: Vec<Value>,
    },
    /// The answer to a ping.
    #[serde(rename = "pong")]
    Pong,
    /// The room's host changed.
    #[serde(rename = "host")]
    Host(Body),
    /// The room's memory, from its host.
    #[serde(rename = "world")]
    World(Said),
    /// A peer's live foes.
    #[serde(rename = "foes")]
    Foes(Said),
    /// A peer's own foes in a world room.
    #[serde(rename = "own")]
    Own(Said),
    /// A blow on my foe.
    #[serde(rename = "hit")]
    Hit(Said),
    /// A door, lever, mover or container another moved.
    #[serde(rename = "act")]
    Act(Said),
    /// A chat line (`id, name, text, at, sub?, ch?, me?, items?, item?, sg?`), or a staff nudge (`ch: 'staff', sl`).
    #[serde(rename = "chat")]
    Chat(Body),
    /// A roll the relay made (`validRoll`).
    #[serde(rename = "roll")]
    Roll(Body),
    /// The server speaking.
    #[serde(rename = "red")]
    Red(Line),
    /// The dungeon master speaking.
    #[serde(rename = "dm")]
    Dm(Line),
    /// I am muted until then, or no longer.
    #[serde(rename = "muted")]
    Muted(Until),
    /// My account is banned until then, or no longer.
    #[serde(rename = "banned")]
    Banned(Until),
    /// Staff froze my account until then, or no longer.
    #[serde(rename = "frozen")]
    Frozen(Until),
    /// A mute or ban order for me to carry to my other rooms.
    #[serde(rename = "law")]
    Law {
        /// The order.
        order: String,
    },
    /// My public line was refused for its pace: the next may go in `ms`.
    #[serde(rename = "slowed")]
    Slowed {
        /// Milliseconds, 1 to 60000.
        ms: i64,
    },
    /// A staff message waits for me.
    #[serde(rename = "smsg")]
    Smsg {
        /// The message's id.
        mi: String,
    },
    /// A restart is coming: save now (`s`).
    #[serde(rename = "restart")]
    Restart(Body),
    /// The live event staged (`kind`, `at`) or ended (`kind: ''`).
    #[serde(rename = "event")]
    Event(Body),
    /// Homes that moved (`validHomeFrame`).
    #[serde(rename = "home")]
    Home(Body),
    /// Yard cells that moved (`yardWordLaw.js validYardFrame`).
    #[serde(rename = "yard")]
    Yard(Body),
    /// A player's Renown rose.
    #[serde(rename = "renown")]
    Renown(Body),
    /// A player's guild tag changed (`gt` absent: none).
    #[serde(rename = "guild")]
    Guild(Body),
    /// My hub's lease, to hand to my lease rooms.
    #[serde(rename = "lease")]
    Lease {
        /// The lease.
        l: String,
    },
    /// The hub's lease door is on or off.
    #[serde(rename = "ldo")]
    Ldo(Body),
    /// A cell judges the poses that reach it now, or no longer.
    #[serde(rename = "rf")]
    Rf(Body),
    /// My hub link belongs on another shard (`hubHopOf`).
    #[serde(rename = "hub")]
    Hub(Body),
    /// The hub's count of everyone online.
    #[serde(rename = "n")]
    N(Body),
    /// The hub's answer to a search.
    #[serde(rename = "found")]
    Found(Body),
    /// My body goes back where it stood: my step outran my stats.
    #[serde(rename = "back")]
    Back(Body),
    /// My game server pass, sealed again (`gsPassOf`).
    #[serde(rename = "gp")]
    Gp(Body),
    /// The hub's word on my friends and party (`validSocialFrame`).
    #[serde(rename = "social")]
    Social(Body),
    /// A party member's pose (`validPartyFrame`).
    #[serde(rename = "party")]
    Party(Body),
    /// A party member's shared quest (`validQuestFrame`).
    #[serde(rename = "quest")]
    Quest(Body),
    /// A party member's revealed automap rows (`validAmapFrame`).
    #[serde(rename = "amap")]
    Amap(Body),
    /// A traveller's mark in my region (`validTravellerFrame`).
    #[serde(rename = "trav")]
    Trav(Body),
    /// A staff teleport's answer (`validStaffTeleportOut`).
    #[serde(rename = "stp")]
    Stp(Body),
    /// A hidden spectator's follow (`validFollowOut`).
    #[serde(rename = "fol")]
    Fol(Body),
    /// A relay setting's answer (`validRelayCfgOut`).
    #[serde(rename = "cfg")]
    Cfg(Body),
    /// A trade frame routed to me (`validTradeData`).
    #[serde(rename = "trade")]
    Trade(Body),
    /// A cast routed to me (`validCastData`).
    #[serde(rename = "cast")]
    Cast(Body),
    /// A card routed to me (`validCardData`).
    #[serde(rename = "card")]
    Card(Body),
    /// A journal page routed to me (`validPageData`).
    #[serde(rename = "page")]
    Page(Body),
    /// A duel's word routed to me (`validDuelData`).
    #[serde(rename = "duel")]
    Duel(Body),
    /// The duel referee's word (`validDuelRefOut`).
    #[serde(rename = "dref")]
    Dref(Body),
    /// A wedding's word routed to me (`validWedData`).
    #[serde(rename = "wed")]
    Wed(Body),
    /// The open zone's word: a directed blow (`data`), or a room's remains (`validWildOut`).
    #[serde(rename = "wild")]
    Wild(Body),
    /// The zone referee's word (`validWildRefOut`).
    #[serde(rename = "wref")]
    Wref(Body),
    /// A referee's word on my health pool (`validVitOut`).
    #[serde(rename = "vit")]
    Vit(Body),
    /// The arena's word (`readArenaOut`).
    #[serde(rename = "arena")]
    Arena(Body),
    /// A gate room's or the hub's word (`validGateOut`).
    #[serde(rename = "gate")]
    Gate(Body),
    /// A siege room's word (`validSiegeOut`).
    #[serde(rename = "siege")]
    Siege(Body),
    /// A raid's word (`validRaidOut`).
    #[serde(rename = "raid")]
    Raid(Body),
    /// A staff event's word (`validStaffEventOut`).
    #[serde(rename = "sev")]
    Sev(Body),
    /// The sea serpent's word (`validSerpentOut`).
    #[serde(rename = "serpent")]
    Serpent(Body),
    /// The Dwarven Dragon's word (`validDragonOut`).
    #[serde(rename = "dragon")]
    Dragon(Body),
    /// The PvP zone's halls (`validWdunOut`).
    #[serde(rename = "wdun")]
    Wdun(Body),
    /// A broken rite (`validRiteOut`).
    #[serde(rename = "rite")]
    Rite(Body),
    /// A dungeon's encounters (`validDelveOut`).
    #[serde(rename = "dv")]
    Dv(Body),
    /// A fallen Colossus's proof (`readMaulProof`).
    #[serde(rename = "maul")]
    Maul(Body),
    /// A fallen star (`validStarOut`).
    #[serde(rename = "star")]
    Star(Body),
    /// The Super dungeon (`validSdOut`).
    #[serde(rename = "sd")]
    Sd(Body),
    /// A crew's ship (`validKetchOut`).
    #[serde(rename = "kt")]
    Kt(Body),
    /// An Elite Breach (`validEgOut`).
    #[serde(rename = "eg")]
    Eg(Body),
    /// The watch's tick (`readWatchReceipt`).
    #[serde(rename = "watch")]
    Watch(Body),
    /// A spawn grant's answer (`validGrantOut`).
    #[serde(rename = "grant")]
    Grant(Body),
    /// The cell's overworld ledger (`validOwOut`).
    #[serde(rename = "ow")]
    Ow(Body),
    /// One owner's parked team.
    #[serde(rename = "park")]
    Park(Body),
    /// A cell's parked teams, whole.
    #[serde(rename = "parks")]
    Parks(Body),
    /// The town watch threw my parked team (`validParkYeet`).
    #[serde(rename = "parkYeet")]
    ParkYeet(Body),
    /// What a caravan's owner placed in it.
    #[serde(rename = "caravan")]
    Caravan(Body),
    /// The Hold'em table (`validHoldemOut`).
    #[serde(rename = "holdem")]
    Holdem(Body),
    /// The Iliac table (`validIliacOut`).
    #[serde(rename = "iliac")]
    Iliac(Body),
    /// The King's Gambit table (`validGambitOut`).
    #[serde(rename = "gambit")]
    Gambit(Body),
    /// The relay's refusal, then the socket closes.
    #[serde(rename = "error")]
    Error(Body),
}

/// `validRoll`: the spec's law, `n` dice each 1..m, the total their sum plus `k`.
fn roll_ok(m: &Body) -> bool {
    let n = integer(m.get("n")).filter(|n| (1.0..=L::ROLL_DICE_MAX as f64).contains(n));
    let s = integer(m.get("m")).filter(|s| (2.0..=L::ROLL_SIDES_MAX as f64).contains(s));
    let k = integer(m.get("k")).filter(|k| k.abs() <= L::ROLL_MOD_MAX as f64);
    let (Some(n), Some(s), Some(k), Some(Value::Array(dice))) = (n, s, k, m.get("dice")) else {
        return false;
    };
    if dice.len() != n as usize {
        return false;
    }
    let mut sum = 0.0;
    for d in dice {
        match integer(Some(d)) {
            Some(d) if (1.0..=s).contains(&d) => sum += d,
            _ => return false,
        }
    }
    integer(m.get("total")) == Some(sum + k)
}

/// The client's reader on one relay frame (`OnlineSession._receive` and `_frame`): the frame, or why it is dropped
/// whatever the session's state. Room and state checks (whose socket it came on, whether I host) are the caller's.
pub fn parse_relay(text: &str) -> Result<RelayToClient, Ignored> {
    if js_len(text) > L::INBOUND_FRAME_MAX as usize {
        return Err(Ignored("past INBOUND_FRAME_MAX".into()));
    }
    let v: Value = serde_json::from_str(text).map_err(|_| Ignored("not JSON".into()))?;
    parse_relay_value(v)
}

/// [`parse_relay`] on a frame already parsed (one entry of a batch).
pub fn parse_relay_value(v: Value) -> Result<RelayToClient, Ignored> {
    let Value::Object(m) = v else {
        return Err(Ignored("not an object".into()));
    };
    let drop = |why: &str| Err(Ignored(why.to_string()));
    let kind = m.get("t").and_then(Value::as_str).unwrap_or("").to_string();
    let t = kind.as_str();
    let id_ok = m.get("id").is_some_and(Value::is_string);
    let ok = match t {
        "pong" => return Ok(RelayToClient::Pong),
        "pose" => id_ok && pose_ok(m.get("p")),
        "join" | "leave" => id_ok,
        "world" | "foes" | "own" | "hit" | "act" => id_ok && is_object(m.get("data")),
        "poses" => m.get("l").is_some_and(Value::is_array),
        "fb" => m.get("f").is_some_and(Value::is_array),
        "chat" if m.get("ch").and_then(Value::as_str) == Some("staff") => {
            safe_int(m.get("sl")).is_some_and(|n| n > 0)
        }
        "chat" => {
            id_ok
                && m.get("text")
                    .and_then(Value::as_str)
                    .is_some_and(chat_says_something)
        }
        "red" | "dm" => m
            .get("text")
            .and_then(Value::as_str)
            .is_some_and(chat_says_something),
        "muted" | "banned" | "frozen" => safe_int(m.get("until")).is_some_and(|n| n >= 0),
        "law" => m
            .get("order")
            .and_then(Value::as_str)
            .is_some_and(|s| (1..=1024).contains(&js_len(s))),
        "slowed" => safe_int(m.get("ms")).is_some_and(|n| (1..=60_000).contains(&n)),
        "lease" => m
            .get("l")
            .and_then(Value::as_str)
            .is_some_and(|s| (1..=L::LEASE_WIRE_MAX as usize).contains(&js_len(s))),
        "smsg" => m
            .get("mi")
            .and_then(Value::as_str)
            .is_some_and(|s| js_len(s) <= 64),
        "rf" => {
            matches!(safe_int(m.get("on")), Some(0 | 1))
                && m.get("on").is_some_and(Value::is_number)
        }
        "n" => safe_int(m.get("n")).is_some(),
        "roll" => id_ok && roll_ok(&m),
        "event" => match m.get("kind").and_then(Value::as_str) {
            Some("") => true,
            Some(k) => LIVE_EVENTS.contains(&k) && safe_int(m.get("at")).is_some_and(|a| a > 0),
            None => false,
        },
        "parks" => m.get("data").is_some_and(Value::is_array),
        "caravan" => matches!(m.get("data"), Some(Value::Null | Value::Object(_))),
        "welcome" | "host" | "gp" | "trade" | "cast" | "card" | "page" | "duel" | "dref"
        | "wed" | "wild" | "vit" | "wref" | "arena" | "gate" | "siege" | "raid" | "sev"
        | "serpent" | "dragon" | "wdun" | "rite" | "dv" | "maul" | "star" | "sd" | "kt" | "eg"
        | "watch" | "grant" | "ow" | "park" | "parkYeet" | "renown" | "guild" | "holdem"
        | "iliac" | "gambit" | "restart" | "home" | "yard" | "social" | "stp" | "fol" | "back"
        | "hub" | "found" | "ldo" | "cfg" | "party" | "amap" | "quest" | "trav" | "error" => true,
        _ => return drop("unknown kind"),
    };
    if !ok {
        return drop(&format!("bad {t}"));
    }
    serde_json::from_value(Value::Object(m)).map_err(|e| Ignored(format!("bad {t}: {e}")))
}

/// What one frame stands for, as the client reads it (`_poses` and `_batch`): a `poses` batch is one `pose` frame
/// per `[id, pose]` entry; an `fb` batch is its frames in order, each run of poses read as its `poses`, nothing
/// nested; at most `WIRE2_BATCH_MAX` taken in all. Any other frame stands for itself. Entries are handed back as
/// JSON for [`parse_relay_value`], which reads each as if it came alone.
pub fn unbatch(frame: &RelayToClient) -> Vec<Value> {
    let max = L::WIRE2_BATCH_MAX as usize;
    let poses = |l: &[Value], max: usize, out: &mut Vec<Value>| -> usize {
        let mut i = 0;
        while i < l.len() && i < max {
            if let Value::Array(e) = &l[i] {
                out.push(json!({ "t": "pose", "id": e.first().cloned().unwrap_or(Value::Null), "p": e.get(1).cloned().unwrap_or(Value::Null) }));
            }
            i += 1;
        }
        i
    };
    let mut out = Vec::new();
    match frame {
        RelayToClient::Poses { l } => {
            poses(l, max, &mut out);
        }
        RelayToClient::Fb { f } => {
            let mut left = max;
            for x in f {
                if left == 0 {
                    break;
                }
                let Value::Object(o) = x else {
                    left -= 1;
                    continue;
                };
                match o.get("t").and_then(Value::as_str) {
                    Some("poses") => {
                        let l = o
                            .get("l")
                            .and_then(Value::as_array)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        left -= poses(l, left, &mut out).clamp(1, left);
                    }
                    Some("fb") => left -= 1,
                    _ => {
                        left -= 1;
                        out.push(x.clone());
                    }
                }
            }
        }
        other => out.push(serde_json::to_value(other).unwrap_or(Value::Null)),
    }
    out
}
