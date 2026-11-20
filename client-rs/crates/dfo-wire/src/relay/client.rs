//! Client to relay: the frames the game sends, and `parseClient`'s refusals.

use super::limits as L;
use super::{is_object, js_len, safe_int, Body, Pose};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The live events a dev's token may stage (`LIVE_EVENTS` in wire.js).
pub const LIVE_EVENTS: &[&str] = &["dread", "sunbaby", "rocket", "newera"];
/// The channels a chat line or a roll may name (`CHAT_LINE_CHANNELS`).
pub const CHAT_LINE_CHANNELS: &[&str] = &["party", "guild", "staff"];
/// The most bytes a signed order (mute, ban, renown, guild, guildout, yard, home) may carry.
pub const ORDER_MAX: usize = 1024;

/// Why the relay refused a frame: `parseClient`'s own words (`bad pose`, `frame too large`, `chat before hello`...).
/// The relay answers `{t:'error', m}` with them and closes the socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal(pub String);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Refusal {}

/// The hello: the first frame on a socket, naming the player, their look and pose, and what this build offers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hello {
    /// The peer id (4-40 of `A-Za-z0-9_-`), public.
    pub id: String,
    /// The id's secret (8-64 of `A-Za-z0-9_-`): a later hello with the same id must carry it.
    pub secret: String,
    /// The name the player asked for (the relay reads the verified one off the token).
    #[serde(default)]
    pub name: Value,
    /// The paperdoll's recipe (`validLook`'s shape: race, gender, faceIndex, class?, eo?, lg?, hc?, items).
    pub look: Value,
    /// Where the player stands, or null (a channel's hello, or a pose `validPose` refuses).
    pub pose: Option<Pose>,
    /// The identity token the account service signed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tok: Option<String>,
    /// The social hub's account id, with its secret: both or neither.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acct: Option<String>,
    /// The account's secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asecret: Option<String>,
    /// 1: this build takes its picture under the player's id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ps: Option<u8>,
    /// 1: this tab takes the seat; a reconnect does not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cl: Option<u8>,
    /// A battle's pass (a token's shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sp: Option<String>,
    /// 1: the second wire offered (batched poses and frames).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w2: Option<u8>,
    /// 1: the hub's shards understood.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs: Option<u8>,
    /// The ground law this build stands on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gl: Option<i64>,
    /// The grant law this build stands on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gv: Option<i64>,
    /// The cell law this build stands on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cv: Option<i64>,
    /// The loot law this build reads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ll: Option<i64>,
    /// 1: this build hands its hub's lease to the room.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ls: Option<u8>,
    /// 1: this build shows a staff message's box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sm: Option<u8>,
    /// 1: this build shows the freeze screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fv: Option<u8>,
}

/// A chat line: the words, a channel inside the room, an action (`/me`), and linked items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    /// The words, at most `CHAT_MAX` UTF-16 units once cleaned.
    pub text: String,
    /// `party`, `guild` or `staff`; absent for the room's own line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ch: Option<String>,
    /// `true`: the line is an action ("Bran waves").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub me: Option<bool>,
    /// 1 to `CHAT_ITEMS_MAX` plain item records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<Value>>,
    /// The first item again, for an older reader.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Value>,
}

/// A roll asked of the relay: `n` dice of `m` sides, plus `k`. The relay rolls; nothing here is a result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Roll {
    /// Dice, 1 to `ROLL_DICE_MAX`.
    pub n: i64,
    /// Sides, 2 to `ROLL_SIDES_MAX`.
    pub m: i64,
    /// Added, within `ROLL_MOD_MAX` either way.
    pub k: i64,
    /// A channel, as a chat line's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ch: Option<String>,
}

/// A signed order the account service made, carried by the client: the relay checks its signature, never the carrier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    /// The order, 1 to 1024 characters.
    pub order: String,
}

/// A search of everyone online: by name (`q`), my guild (`g: 1`) or everyone (`all: 1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Find {
    /// A name, 1 to `HUB_FIND_Q_MAX` characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// 1: my guild online.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub g: Option<u8>,
    /// 1: everyone online.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<u8>,
}

/// A quest shared with my party (the hub knows who that is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestShare {
    /// The quest's file name.
    #[serde(rename = "questName")]
    pub quest_name: String,
    /// The name the journal shows.
    #[serde(rename = "displayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The quest's save data.
    pub data: Body,
}

/// Every frame the client may send the relay, tagged by `t`. Variants carrying a [`Body`] are kinds whose body has
/// a law of its own in the JS (named on each); the body travels exactly as built.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum ClientToRelay {
    /// The first frame: who I am.
    #[serde(rename = "hello")]
    Hello(Box<Hello>),
    /// My pose, at most `POSE_HZ_MAX` a second.
    #[serde(rename = "pose")]
    Pose {
        /// The pose.
        p: Pose,
    },
    /// A keepalive; the relay answers `pong`.
    #[serde(rename = "ping")]
    Ping,
    /// My game server pass, asked for again.
    #[serde(rename = "gp")]
    Gp,
    /// A chat line, at most `CHAT_HZ_MAX` a second.
    #[serde(rename = "chat")]
    Chat(Chat),
    /// A roll asked of the relay.
    #[serde(rename = "roll")]
    Roll(Roll),
    /// The server's line (a dev's token alone).
    #[serde(rename = "say")]
    Say {
        /// The words.
        text: String,
    },
    /// The dungeon master's line (a dm's token alone).
    #[serde(rename = "narrate")]
    Narrate {
        /// The words.
        text: String,
    },
    /// A live event staged (a known kind), or ended (`""`).
    #[serde(rename = "stage")]
    Stage {
        /// One of [`LIVE_EVENTS`], or empty.
        kind: String,
    },
    /// A mute order.
    #[serde(rename = "mute")]
    Mute(Order),
    /// A ban order.
    #[serde(rename = "ban")]
    Ban(Order),
    /// A renown order.
    #[serde(rename = "renown")]
    Renown(Order),
    /// A guild order: my character's guild now.
    #[serde(rename = "guild")]
    Guild(Order),
    /// A guild-out order: a member removed, or a guild disbanded.
    #[serde(rename = "guildout")]
    Guildout(Order),
    /// A yard order (`yardWordLaw.js`).
    #[serde(rename = "yard")]
    Yard(Order),
    /// A home order.
    #[serde(rename = "home")]
    Home(Order),
    /// The hub's lease asked for (no `l`), or handed to a room.
    #[serde(rename = "lease")]
    Lease {
        /// The lease, 1 to `LEASE_WIRE_MAX` characters.
        #[serde(skip_serializing_if = "Option::is_none")]
        l: Option<String>,
    },
    /// A search of everyone online.
    #[serde(rename = "find")]
    Find(Find),
    /// A member beyond the welcome's roster, asked for by id.
    #[serde(rename = "who")]
    Who {
        /// The id.
        id: String,
    },
    /// A quest shared with my party.
    #[serde(rename = "quest")]
    Quest {
        /// The share.
        quest: QuestShare,
    },
    /// The room's memory, from its host (`final`: the socket's farewell).
    #[serde(rename = "world")]
    World {
        /// The memory, opaque to the relay.
        data: Body,
        /// `true` once, on the farewell.
        #[serde(rename = "final", default)]
        last: bool,
    },
    /// The host's live foes.
    #[serde(rename = "foes")]
    Foes {
        /// The foes, opaque to the relay.
        data: Body,
    },
    /// A blow on the host's foe.
    #[serde(rename = "hit")]
    Hit {
        /// The blow, opaque to the relay.
        data: Body,
    },
    /// A door, lever, mover or container changed.
    #[serde(rename = "act")]
    Act {
        /// The change, opaque to the relay.
        data: Body,
    },
    /// My own foes in a world room.
    #[serde(rename = "own")]
    Own {
        /// The foes, opaque to the relay.
        data: Body,
    },
    /// My look again, mid-session (`validLook`).
    #[serde(rename = "look")]
    Look {
        /// The look.
        look: Value,
    },
    /// A trade frame to one peer (`validTradeData`).
    #[serde(rename = "trade")]
    Trade {
        /// The trade.
        data: Body,
    },
    /// A beneficial spell at a party mate (`validCastData`).
    #[serde(rename = "cast")]
    Cast {
        /// The cast.
        data: Body,
    },
    /// A player's card, asked for or answered (`validCardData`).
    #[serde(rename = "card")]
    Card {
        /// The card.
        data: Body,
    },
    /// A journal page shown to one player (`validPageData`).
    #[serde(rename = "page")]
    Page {
        /// The page.
        data: Body,
    },
    /// A duel's word (`validDuelData`).
    #[serde(rename = "duel")]
    Duel {
        /// The word.
        data: Body,
    },
    /// A wedding's word (`validWedData`).
    #[serde(rename = "wed")]
    Wed {
        /// The word.
        data: Body,
    },
    /// The open zone's word (`validWildData`).
    #[serde(rename = "wild")]
    Wild {
        /// The word.
        data: Body,
    },
    /// My parked team (`validParkData`).
    #[serde(rename = "park")]
    Park {
        /// The team, or null.
        data: Value,
    },
    /// What a caravan's owner placed in it (`validCaravanData`).
    #[serde(rename = "caravan")]
    Caravan {
        /// The caravan's document, or null.
        data: Value,
    },
    /// A piece of the towns table, as the relay keeps it (`validRaidTownsIn`: its fields beside the kind; a client
    /// sends them in `data`).
    #[serde(rename = "raidtowns")]
    Raidtowns(Body),
    /// My health's share for a referee, as the relay keeps it (`validVitIn`: the client's `n` and `s` kept as
    /// `report` and `share`; a client sends `{t, n, s, seen}`).
    #[serde(rename = "vit")]
    Vit(Body),
    /// A word on the PvP zone's halls (`validWdunIn`).
    #[serde(rename = "wdun")]
    Wdun(Body),
    /// A word to a gate's boss room (`validGateIn`).
    #[serde(rename = "gate")]
    Gate(Body),
    /// A word to a siege's room (`validSiegeIn`).
    #[serde(rename = "siege")]
    Siege(Body),
    /// A word to the arena (`validArenaIn`).
    #[serde(rename = "arena")]
    Arena(Body),
    /// A word on a town's raid (`validRaidIn`).
    #[serde(rename = "raid")]
    Raid(Body),
    /// A word on a staff event (`validStaffEventIn`).
    #[serde(rename = "sev")]
    Sev(Body),
    /// A word on the sea serpent's fight (`validSerpentIn`).
    #[serde(rename = "serpent")]
    Serpent(Body),
    /// A word on the Dwarven Dragon's fight (`validDragonIn`).
    #[serde(rename = "dragon")]
    Dragon(Body),
    /// A word at the faithful's rite (`validRiteIn`).
    #[serde(rename = "rite")]
    Rite(Body),
    /// A word at a fallen star (`validStarIn`).
    #[serde(rename = "star")]
    Star(Body),
    /// A word at a dungeon's encounter (`validDelveIn`).
    #[serde(rename = "dv")]
    Dv(Body),
    /// A word aboard a crew's ship (`validKetchIn`).
    #[serde(rename = "kt")]
    Kt(Body),
    /// A word on an Elite Breach (`validEgIn`).
    #[serde(rename = "eg")]
    Eg(Body),
    /// A word on the Super dungeon (`validSdIn`).
    #[serde(rename = "sd")]
    Sd(Body),
    /// A word on the cell's overworld ledger (`validOwIn`).
    #[serde(rename = "ow")]
    Ow(Body),
    /// A word to the Hold'em table (`validHoldemIn`).
    #[serde(rename = "holdem")]
    Holdem(Body),
    /// A word to the Iliac table (`validIliacIn`).
    #[serde(rename = "iliac")]
    Iliac(Body),
    /// A word to the King's Gambit table (`validGambitIn`).
    #[serde(rename = "gambit")]
    Gambit(Body),
    /// A staff teleport (`validStaffTeleportIn`).
    #[serde(rename = "stp")]
    Stp(Body),
    /// A relay setting (`validRelayCfgIn`).
    #[serde(rename = "cfg")]
    Cfg(Body),
    /// A friend or party act (`validSocialAct`).
    #[serde(rename = "social")]
    Social(Body),
    /// My traveller mark (`validTravellerMark`, `validTravWords`).
    #[serde(rename = "trav")]
    Trav(Body),
    /// My party pose (`validPartyPose`).
    #[serde(rename = "party")]
    Party(Body),
    /// Automap rows I revealed (`amapBody`).
    #[serde(rename = "amap")]
    Amap(Body),
    /// A spawn grant asked (`grantLaw.js validGrantAsk`, read by the cell).
    #[serde(rename = "grant")]
    Grant(Body),
}

impl ClientToRelay {
    /// The frame as the client sends it: `JSON.stringify` of the frame, `t` first.
    pub fn to_text(&self) -> String {
        // a frame built of these types always serializes: every map key is a string
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// The cap a frame's first bytes earn before any parse (`frameCap`).
fn frame_cap(text: &str) -> usize {
    if text.starts_with(L::WORLD_PREFIX) {
        L::WORLD_FRAME_MAX as usize
    } else if text.starts_with(L::FOES_PREFIX) || text.starts_with(L::OWN_PREFIX) {
        L::FOES_FRAME_MAX as usize
    } else if text.starts_with(L::QUEST_PREFIX) {
        L::QUEST_FRAME_MAX as usize
    } else {
        L::MAX_FRAME_BYTES as usize
    }
}

/// `^[A-Za-z0-9_-]{lo,hi}$`.
fn word(v: Option<&Value>, lo: usize, hi: usize) -> Option<&str> {
    let s = v?.as_str()?;
    let ok = (lo..=hi).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    ok.then_some(s)
}

/// `TOKEN_RE`: `^[A-Za-z0-9]{1,8}\.[A-Za-z0-9_-]{1,928}\.[A-Za-z0-9_-]{1,128}$`.
fn token_ok(v: Option<&Value>) -> bool {
    let Some(s) = v.and_then(Value::as_str) else {
        return false;
    };
    let parts: Vec<&str> = s.split('.').collect();
    let part = |p: &str, lo: usize, hi: usize, dash: bool| {
        (lo..=hi).contains(&p.len())
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || (dash && (b == b'_' || b == b'-')))
    };
    parts.len() == 3
        && part(parts[0], 1, 8, false)
        && part(parts[1], 1, 928, true)
        && part(parts[2], 1, 128, true)
}

/// The relay's check of one client frame (`parseClient` in wire.js): the frame as the relay keeps it (each kind's
/// own law's projection: a pose clamped, a name and a line cleaned, a look checked), or the refusal in the JS's
/// words. `has_hello` says whether this socket's hello was taken already.
pub fn parse_client(text: &str, has_hello: bool) -> Result<ClientToRelay, Refusal> {
    let no = |s: &str| Err(Refusal(s.to_string()));
    let len = js_len(text);
    if len > frame_cap(text) {
        return no("frame too large");
    }
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return no("not JSON");
    };
    // an array is an object to the JS: it has no kind
    let m = match v {
        Value::Object(m) => m,
        Value::Array(_) => Map::new(),
        _ => return no("not an object"),
    };
    let t = m.get("t").and_then(Value::as_str).unwrap_or("").to_string();
    let frame = project(&t, &m, len, has_hello)?;
    let name = if t == "raidtowns" {
        "raid towns"
    } else {
        t.as_str()
    };
    // every projection above fits its variant; a miss would be this port's bug, refused rather than panicked on
    serde_json::from_value(Value::Object(frame)).map_err(|_| Refusal(format!("bad {name}")))
}

/// `{t, ...r}`: a law's answer spread beside the kind, or `None` when the law said no.
fn spread(t: &str, r: Value) -> Option<Body> {
    let Value::Object(r) = r else { return None };
    let mut f = Body::new();
    f.insert("t".into(), t.into());
    f.extend(r);
    Some(f)
}

/// `{t, key: v}` built in order.
fn frame_of(t: &str, fields: Vec<(&str, Value)>) -> Body {
    let mut f = Body::new();
    f.insert("t".into(), t.into());
    for (k, v) in fields {
        f.insert(k.into(), v);
    }
    f
}

/// `parseClient` after the parse: each kind's checks in the JS's order, and what the relay keeps of it.
fn project(t: &str, m: &Body, len: usize, has_hello: bool) -> Result<Body, Refusal> {
    use super::law::{core, directed, events, hub, num, peers, realms, tables};
    let no = |s: &str| Err(Refusal(s.to_string()));
    let bad = |name: &str| Err(Refusal(format!("bad {name}")));
    if !matches!(t, "world" | "foes" | "own" | "quest") && len > L::MAX_FRAME_BYTES as usize {
        return no("frame too large");
    }
    if matches!(t, "foes" | "own") && len > L::FOES_FRAME_MAX as usize {
        return no("frame too large");
    }
    if t == "quest" && len > L::QUEST_FRAME_MAX as usize {
        return no("frame too large");
    }
    let known = matches!(
        t,
        "world"
            | "foes"
            | "hit"
            | "act"
            | "own"
            | "trade"
            | "cast"
            | "card"
            | "page"
            | "duel"
            | "vit"
            | "wed"
            | "wdun"
            | "wild"
            | "look"
            | "park"
            | "caravan"
            | "gate"
            | "siege"
            | "arena"
            | "raid"
            | "sev"
            | "serpent"
            | "dragon"
            | "rite"
            | "star"
            | "dv"
            | "kt"
            | "eg"
            | "sd"
            | "raidtowns"
            | "ow"
            | "grant"
            | "lease"
            | "pose"
            | "chat"
            | "holdem"
            | "iliac"
            | "gambit"
            | "roll"
            | "say"
            | "narrate"
            | "stage"
            | "mute"
            | "ban"
            | "renown"
            | "guild"
            | "guildout"
            | "yard"
            | "home"
            | "stp"
            | "find"
            | "cfg"
            | "social"
            | "trav"
            | "party"
            | "quest"
            | "amap"
            | "who"
    );
    match t {
        "ping" => return Ok(frame_of(t, vec![])),
        "gp" if has_hello => return Ok(frame_of(t, vec![])),
        "hello" if has_hello => return no("hello twice"),
        "hello" => return hello(m),
        "raidtowns" if !has_hello => return no("raid towns before hello"),
        _ if !known && t != "gp" => return no("unknown message"),
        _ if !has_hello => return Err(Refusal(format!("{t} before hello"))),
        _ => {}
    }
    // the per-kind size caps, read after the hello's check
    let cap = match t {
        "trade" => L::TRADE_FRAME_MAX,
        "cast" => L::CAST_FRAME_MAX,
        "card" => L::CARD_FRAME_MAX,
        "page" => L::PAGE_FRAME_MAX,
        "duel" => L::DUEL_FRAME_MAX,
        "vit" => L::VIT_FRAME_MAX,
        "wed" => L::WED_FRAME_MAX,
        "wdun" => L::WDUN_FRAME_MAX,
        "wild" => L::WILD_FRAME_MAX,
        "holdem" => L::HOLDEM_FRAME_MAX,
        "iliac" => L::ILIAC_FRAME_MAX,
        "gambit" => L::GAMBIT_FRAME_MAX,
        _ => i64::MAX,
    } as usize;
    if len > cap {
        return no("frame too large");
    }
    let whole = Value::Object(m.clone());
    let field = |k: &str| m.get(k).cloned().unwrap_or(Value::Null);
    let law_data = |law: super::law::Law| -> Result<Body, Refusal> {
        match law(&field("data")) {
            Value::Null => bad(if t == "raidtowns" { "raid towns" } else { t }),
            data => Ok(frame_of(t, vec![("data", data)])),
        }
    };
    let law_spread = |law: super::law::Law, arg: &Value| -> Result<Body, Refusal> {
        spread(t, law(arg)).map_or_else(|| bad(if t == "raidtowns" { "raid towns" } else { t }), Ok)
    };
    let order = || match m.get("order").and_then(Value::as_str) {
        Some(o) if (1..=ORDER_MAX).contains(&js_len(o)) => {
            Ok(frame_of(t, vec![("order", o.into())]))
        }
        _ => bad(t),
    };
    let chat_text = || {
        m.get("text")
            .and_then(Value::as_str)
            .map(core::sanitize_chat_str)
            .unwrap_or_default()
    };
    let channel = |f: &mut Body| -> bool {
        match m.get("ch") {
            None => true,
            Some(Value::String(c)) if CHAT_LINE_CHANNELS.contains(&c.as_str()) => {
                f.insert("ch".into(), c.as_str().into());
                true
            }
            Some(_) => false,
        }
    };
    match t {
        "world" => {
            if !is_object(m.get("data")) {
                return bad(t);
            }
            let last = m.get("final") == Some(&Value::Bool(true));
            Ok(frame_of(
                t,
                vec![("data", field("data")), ("final", last.into())],
            ))
        }
        "foes" | "hit" | "act" | "own" => {
            if !is_object(m.get("data")) {
                return bad(t);
            }
            Ok(frame_of(t, vec![("data", field("data"))]))
        }
        "trade" => law_data(directed::valid_trade_data),
        "cast" => law_data(directed::valid_cast_data),
        "card" => law_data(directed::valid_card_data),
        "page" => law_data(directed::valid_page_data),
        "duel" => law_data(directed::valid_duel_data),
        "wed" => law_data(directed::valid_wed_data),
        "wild" => law_data(directed::valid_wild_data),
        "park" => law_data(directed::valid_park_data),
        "caravan" => law_data(directed::valid_caravan_data),
        "vit" => law_spread(directed::valid_vit_in, &whole),
        "wdun" => law_spread(directed::valid_wdun_in, &whole),
        "look" => match core::valid_look(&field("look")) {
            Value::Null => bad(t),
            look => Ok(frame_of(t, vec![("look", look)])),
        },
        "gate" => law_spread(events::valid_gate_in, &whole),
        "siege" => law_spread(events::valid_siege_in, &whole),
        "arena" => law_spread(tables::valid_arena_in, &whole),
        "raid" => law_spread(events::valid_raid_in, &whole),
        "sev" => law_spread(hub::valid_staff_event_in, &whole),
        "serpent" => law_spread(events::valid_serpent_in, &whole),
        "dragon" => law_spread(events::valid_dragon_in, &whole),
        "rite" => law_spread(events::valid_rite_in, &whole),
        "star" => law_spread(events::valid_star_in, &whole),
        "dv" => law_spread(realms::valid_delve_in, &whole),
        "kt" => law_spread(realms::valid_ketch_in, &whole),
        "eg" => law_spread(realms::valid_eg_in, &whole),
        "sd" => law_spread(realms::valid_sd_in, &whole),
        "raidtowns" => law_spread(events::valid_raid_towns_in, &field("data")),
        "ow" => law_spread(events::valid_ow_in, &whole),
        "holdem" => law_spread(tables::valid_holdem_in, &whole),
        "iliac" => law_spread(tables::valid_iliac_in, &whole),
        "gambit" => law_spread(tables::valid_gambit_in, &whole),
        "stp" => law_spread(hub::valid_staff_teleport_in, &whole),
        "cfg" => law_spread(hub::valid_relay_cfg_in, &whole),
        "social" => law_spread(hub::valid_social_act, &whole),
        "amap" => law_spread(hub::amap_body, &whole),
        "grant" => {
            // every ask's fields, carried for the cell's own law to read
            let mut f = frame_of(t, vec![]);
            for k in GRANT_ASK_FIELDS {
                if let Some(v) = m.get(*k) {
                    f.insert((*k).into(), v.clone());
                }
            }
            Ok(f)
        }
        "gp" => Err(Refusal("gp before hello".into())),
        "lease" => match m.get("l") {
            None => Ok(frame_of(t, vec![])),
            Some(Value::String(l)) if (1..=L::LEASE_WIRE_MAX as usize).contains(&js_len(l)) => {
                Ok(frame_of(t, vec![("l", l.as_str().into())]))
            }
            _ => bad(t),
        },
        "pose" => match core::valid_pose(&field("p")) {
            Value::Null => bad(t),
            p => Ok(frame_of(t, vec![("p", p)])),
        },
        "chat" => {
            let text = chat_text();
            if text.is_empty() || m.get("me").is_some_and(|v| v != &Value::Bool(true)) {
                return bad(t);
            }
            let items = match (m.get("items"), m.get("item")) {
                (Some(items), _) => match peers::valid_chat_items(items) {
                    Value::Array(a) => Some(a),
                    _ => return bad(t),
                },
                (None, Some(one)) if peers::valid_chat_item(one) => Some(vec![one.clone()]),
                (None, Some(_)) => return bad(t),
                (None, None) => None,
            };
            let mut f = frame_of(t, vec![("text", text.into())]);
            if !channel(&mut f) {
                return bad(t);
            }
            if m.get("me") == Some(&Value::Bool(true)) {
                f.insert("me".into(), true.into());
            }
            if let Some(items) = items {
                let first = items.first().cloned().unwrap_or(Value::Null);
                f.insert("items".into(), Value::Array(items));
                f.insert("item".into(), first);
            }
            Ok(f)
        }
        "roll" => {
            let Some((n, s, k)) = peers::valid_roll_spec(&whole) else {
                return bad(t);
            };
            let mut f = frame_of(t, vec![("n", num(n)), ("m", num(s)), ("k", num(k))]);
            if !channel(&mut f) {
                return bad(t);
            }
            Ok(f)
        }
        "say" | "narrate" => match chat_text() {
            text if text.is_empty() => bad(t),
            text => Ok(frame_of(t, vec![("text", text.into())])),
        },
        "stage" => match m.get("kind").and_then(Value::as_str) {
            Some(k) if k.is_empty() || LIVE_EVENTS.contains(&k) => {
                Ok(frame_of(t, vec![("kind", k.into())]))
            }
            _ => bad(t),
        },
        "mute" | "ban" | "renown" | "guild" | "guildout" | "yard" | "home" => order(),
        "find" => {
            let one = Some(&Value::from(1));
            let (q, g, all) = (m.get("q"), m.get("g"), m.get("all"));
            if g == one && q.is_none() {
                return Ok(frame_of(t, vec![("g", 1.into())]));
            }
            if all == one && q.is_none() && g.is_none() {
                return Ok(frame_of(t, vec![("all", 1.into())]));
            }
            match q.and_then(Value::as_str) {
                Some(q) if (1..=L::HUB_FIND_Q_MAX as usize).contains(&js_len(q)) && g.is_none() => {
                    Ok(frame_of(t, vec![("q", q.into())]))
                }
                _ => bad(t),
            }
        }
        "trav" => {
            if m.get("p") == Some(&Value::Null) {
                return Ok(frame_of(t, vec![("p", Value::Null)]));
            }
            // the mark, then the chase words beside it: whole, or the frame refused
            let p = hub::valid_traveller_mark(&field("p"));
            let Value::Object(words) = hub::valid_trav_words(&whole) else {
                return bad(t);
            };
            if p.is_null() {
                return bad(t);
            }
            let mut f = frame_of(t, vec![("p", p)]);
            f.extend(words);
            Ok(f)
        }
        "party" => match hub::valid_party_pose(&field("p")) {
            Value::Null => bad(t),
            p => Ok(frame_of(t, vec![("p", p)])),
        },
        "quest" => {
            let q = m.get("quest");
            let name = |k: &str| {
                q.and_then(|q| q.get(k))
                    .and_then(Value::as_str)
                    .map(|s| js_slice(s, L::QUEST_NAME_MAX as usize))
                    .unwrap_or_default()
            };
            let (quest_name, display_name) = (name("questName"), name("displayName"));
            let data = q
                .and_then(|q| q.get("data"))
                .cloned()
                .unwrap_or(Value::Null);
            if quest_name.is_empty() || !data.is_object() {
                return bad(t);
            }
            let quest = serde_json::json!({ "questName": quest_name, "displayName": display_name, "data": data });
            Ok(frame_of(t, vec![("quest", quest)]))
        }
        "who" => match word(m.get("id"), 4, 40) {
            Some(id) => Ok(frame_of(t, vec![("id", id.into())])),
            None => bad(t),
        },
        _ => no("unknown message"),
    }
}

/// The hello's own law: who I am, my look, my pose and my offers, each read as `parseClient` reads it.
fn hello(m: &Body) -> Result<Body, Refusal> {
    use super::law::core;
    let no = |s: &str| Err(Refusal(s.to_string()));
    let Some(id) = word(m.get("id"), 4, 40) else {
        return no("bad id");
    };
    let Some(secret) = word(m.get("secret"), 8, 64) else {
        return no("bad secret");
    };
    let look = core::valid_look(m.get("look").unwrap_or(&Value::Null));
    if look.is_null() {
        return no("bad look");
    }
    let pose = core::valid_pose(m.get("pose").unwrap_or(&Value::Null));
    let name = core::sanitize_name(m.get("name").unwrap_or(&Value::Null));
    let mut f = frame_of(
        "hello",
        vec![
            ("id", id.into()),
            ("secret", secret.into()),
            ("name", name),
            ("look", look),
            ("pose", pose),
        ],
    );
    if m.contains_key("tok") {
        if !token_ok(m.get("tok")) {
            return no("bad token");
        }
        f.insert("tok".into(), m["tok"].clone());
    }
    if m.contains_key("acct") || m.contains_key("asecret") {
        let (Some(acct), Some(asecret)) =
            (word(m.get("acct"), 4, 40), word(m.get("asecret"), 8, 64))
        else {
            return no("bad account");
        };
        f.insert("acct".into(), acct.into());
        f.insert("asecret".into(), asecret.into());
    }
    let one = |k: &str| m.get(k).and_then(Value::as_f64) == Some(1.0);
    if m.contains_key("ps") {
        if !one("ps") {
            return no("bad account");
        }
        f.insert("ps".into(), 1.into());
    }
    if m.contains_key("cl") {
        if !one("cl") {
            return no("bad claim");
        }
        f.insert("cl".into(), 1.into());
    }
    if m.contains_key("sp") {
        if !token_ok(m.get("sp")) {
            return no("bad pass");
        }
        f.insert("sp".into(), m["sp"].clone());
    }
    // an offer is 1 or none: any other value is read as no offer, never refused
    for k in ["w2", "hs"] {
        if one(k) {
            f.insert(k.into(), 1.into());
        }
    }
    for (k, max) in [
        ("gl", L::GROUND_LAW_WIRE_MAX),
        ("gv", L::GRANT_HELLO_LAW_WIRE_MAX),
        ("cv", L::CELL_HELLO_LAW_WIRE_MAX),
        ("ll", L::LOOT_HELLO_LAW_WIRE_MAX),
    ] {
        if let Some(n) = safe_int(m.get(k)).filter(|n| (1..=max).contains(n)) {
            f.insert(k.into(), n.into());
        }
    }
    for k in ["ls", "sm", "fv"] {
        if one(k) {
            f.insert(k.into(), 1.into());
        }
    }
    Ok(f)
}

/// The first `n` UTF-16 units of `s` (`String.prototype.slice(0, n)`), never cutting a character in two.
fn js_slice(s: &str, n: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        used += c.len_utf16();
        if used > n {
            break;
        }
        out.push(c);
    }
    out
}

/// The fields a spawn grant's ask may carry (`GRANT_ASK_FIELDS`).
const GRANT_ASK_FIELDS: &[&str] = &["k", "id", "kind", "n", "gs", "grs", "hs", "rows"];
