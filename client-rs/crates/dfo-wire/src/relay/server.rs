//! Relay to client: the frames the relay sends, and the client reader's state-free drops.

use super::limits as L;
use super::{is_object, js_len, law, safe_int, Body, Pose};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    /// Epoch seconds; 0 when lifted (a safe integer, however it is written).
    #[serde(serialize_with = "super::js_f64")]
    pub until: f64,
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
    Welcome(Body),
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
    Red(Body),
    /// The dungeon master speaking.
    #[serde(rename = "dm")]
    Dm(Body),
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
        /// Milliseconds, 1 to 60000 (a safe integer, however it is written).
        #[serde(serialize_with = "super::js_f64")]
        ms: f64,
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

/// Is a law's answer a yes? (`null`, `false`, `0` and `''` are the JS's no.)
fn yes(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false))
        && v.as_f64() != Some(0.0)
        && v.as_str() != Some("")
}

/// The text `sanitizeChat` leaves of a field: is there any? A line with nothing left is dropped.
fn says(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|t| !law::core::sanitize_chat_str(t).is_empty())
}

/// What the client's reader asks of a kind's body before it hands it on, whatever room it stands in: the arm's own
/// law (`_frame` in online.js). A frame one of these refuses is dropped in every room.
fn body_ok(t: &str, m: &Body) -> bool {
    use law::{core, directed, events, hub, peers, realms, tables};
    let whole = Value::Object(m.clone());
    let field = |k: &str| m.get(k).cloned().unwrap_or(Value::Null);
    let id_ok = m.get("id").is_some_and(Value::is_string);
    let law: Option<law::Law> = match t {
        "dref" => Some(directed::valid_duel_ref_out),
        "vit" => Some(directed::valid_vit_out),
        "wref" => Some(directed::valid_wild_ref_out),
        "wdun" => Some(directed::valid_wdun_out),
        "parkYeet" => Some(directed::valid_park_yeet),
        "arena" => Some(tables::read_arena_out),
        "holdem" => Some(tables::valid_holdem_out),
        "iliac" => Some(tables::valid_iliac_out),
        "gambit" => Some(tables::valid_gambit_out),
        "gate" => Some(events::valid_gate_out),
        "siege" => Some(events::valid_siege_out),
        "raid" => Some(events::valid_raid_out),
        "serpent" => Some(events::valid_serpent_out),
        "dragon" => Some(events::valid_dragon_out),
        "rite" => Some(events::valid_rite_out),
        "star" => Some(events::valid_star_out),
        "ow" => Some(events::valid_ow_out),
        "dv" => Some(realms::valid_delve_out),
        "sd" => Some(realms::valid_sd_out),
        "kt" => Some(realms::valid_ketch_out),
        "eg" => Some(realms::valid_eg_out),
        "sev" => Some(hub::valid_staff_event_out),
        "grant" => Some(hub::valid_grant_out),
        "home" => Some(hub::valid_home_frame),
        "yard" => Some(hub::valid_yard_frame),
        "social" => Some(hub::valid_social_frame),
        "stp" => Some(hub::valid_staff_teleport_out),
        "fol" => Some(hub::valid_follow_out),
        "cfg" => Some(hub::valid_relay_cfg_out),
        "party" => Some(hub::valid_party_frame),
        "amap" => Some(hub::valid_amap_frame),
        "quest" => Some(hub::valid_quest_frame),
        "hub" => Some(hub::hub_hop_of),
        // the pass is kept for the room it came in on; whether it is one at all is the room's alone to ignore
        "gp" => Some(hub::gs_pass_of),
        _ => None,
    };
    if let Some(law) = law {
        return yes(&law(&whole));
    }
    match t {
        // the directed frames: a sender, and the data its law takes (whom it names is the reader's own state)
        "trade" => id_ok && yes(&directed::valid_trade_data(&field("data"))),
        "cast" => id_ok && yes(&directed::valid_cast_data(&field("data"))),
        "card" => id_ok && yes(&directed::valid_card_data(&field("data"))),
        "page" => id_ok && yes(&directed::valid_page_data(&field("data"))),
        "duel" => id_ok && yes(&directed::valid_duel_data(&field("data"))),
        "wed" => id_ok && yes(&directed::valid_wed_data(&field("data"))),
        // a directed wild frame carries `data`; a room's word on its remains does not
        "wild" if m.contains_key("data") => id_ok && yes(&directed::wild_directed(&field("data"))),
        "wild" => yes(&directed::valid_wild_out(&whole)),
        "trav" => yes(&hub::valid_traveller_frame(&whole)),
        "watch" => yes(&hub::read_watch_receipt(&field("r"))),
        "maul" => yes(&hub::read_maul_proof(&field("p"))),
        "renown" => id_ok && yes(&peers::read_renown(&whole)),
        "guild" => id_ok,
        // restartSoon.js restartSecondsOk: told 5 to 900 seconds ahead
        "restart" => safe_int(m.get("s")).is_some_and(|s| (5..=900).contains(&s)),
        "pose" => id_ok && yes(&core::valid_pose(&field("p"))),
        "chat" if m.get("ch").and_then(Value::as_str) == Some("staff") => {
            safe_int(m.get("sl")).is_some_and(|n| n > 0)
        }
        "chat" => id_ok && says(m.get("text")),
        "red" | "dm" => says(m.get("text")),
        "roll" => {
            let mut roll = Body::new();
            for k in ["n", "m", "k", "dice", "total"] {
                if let Some(v) = m.get(k) {
                    roll.insert(k.into(), v.clone());
                }
            }
            id_ok && yes(&peers::valid_roll(&Value::Object(roll)))
        }
        "event" => match m.get("kind").and_then(Value::as_str) {
            Some("") => true,
            _ => yes(&peers::valid_live_event(&whole)),
        },
        "park" => {
            id_ok
                && m.get("k").and_then(Value::as_str).is_some_and(|k| {
                    k.len() == 24 && k.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                })
        }
        _ => true,
    }
}

/// The client's reader on one relay frame (`OnlineSession._receive` and `_frame`): the frame, or why it is dropped
/// whatever the session's state. Room and state checks (whose socket it came on, whether I host) are the caller's.
pub fn parse_relay(text: &str) -> Result<RelayToClient, Ignored> {
    if js_len(text) > L::INBOUND_FRAME_MAX as usize {
        return Err(Ignored("past INBOUND_FRAME_MAX".into()));
    }
    let v: Value = serde_json::from_str(text).map_err(|_| Ignored("not JSON".into()))?;
    parse_relay_value(super::js_ordered(v))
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
        "join" | "leave" => id_ok,
        "world" | "foes" | "own" | "hit" | "act" => id_ok && is_object(m.get("data")),
        "poses" => m.get("l").is_some_and(Value::is_array),
        "fb" => m.get("f").is_some_and(Value::is_array),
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
        // the reader keeps a count no smaller than its own seat (0 or 1): a negative one never
        "n" => safe_int(m.get("n")).is_some_and(|n| n >= 0),
        "parks" => m.get("data").is_some_and(Value::is_array),
        "caravan" => matches!(m.get("data"), Some(Value::Null | Value::Object(_))),
        "pose" | "chat" | "red" | "dm" | "roll" | "event" | "welcome" | "host" | "gp" | "trade"
        | "cast" | "card" | "page" | "duel" | "dref" | "wed" | "wild" | "vit" | "wref"
        | "arena" | "gate" | "siege" | "raid" | "sev" | "serpent" | "dragon" | "wdun" | "rite"
        | "dv" | "maul" | "star" | "sd" | "kt" | "eg" | "watch" | "grant" | "ow" | "park"
        | "parkYeet" | "renown" | "guild" | "holdem" | "iliac" | "gambit" | "restart" | "home"
        | "yard" | "social" | "stp" | "fol" | "back" | "hub" | "found" | "ldo" | "cfg"
        | "party" | "amap" | "quest" | "trav" | "error" => body_ok(t, &m),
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
                // `{t, id: e[0], p: e[1]}`: a missing entry is no key, as JSON writes the JS's undefined
                let mut f = Body::new();
                f.insert("t".into(), "pose".into());
                if let Some(id) = e.first() {
                    f.insert("id".into(), id.clone());
                }
                if let Some(p) = e.get(1) {
                    f.insert("p".into(), p.clone());
                }
                out.push(Value::Object(f));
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
                // an array is an object to the JS: read as a frame (of no kind)
                if !x.is_object() && !x.is_array() {
                    left -= 1;
                    continue;
                }
                match x.get("t").and_then(Value::as_str) {
                    Some("poses") => {
                        let l = x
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
