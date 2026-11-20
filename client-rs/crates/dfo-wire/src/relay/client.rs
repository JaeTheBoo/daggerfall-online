//! Client to relay: the frames the game sends, and `parseClient`'s refusals.

use super::limits as L;
use super::{chat_says_something, integer, is_object, js_len, pose_ok, safe_int, Body, Pose};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The live events a dev's token may stage (`LIVE_EVENTS` in wire.js).
pub const LIVE_EVENTS: &[&str] = &["dread", "sunbaby", "rocket", "newera"];
/// The channels a chat line or a roll may name (`CHAT_LINE_CHANNELS`).
pub const CHAT_LINE_CHANNELS: &[&str] = &["party", "guild", "staff"];
/// The most bytes a signed order (mute, ban, renown, guild, guildout, yard, home) may carry.
pub const ORDER_MAX: usize = 1024;
/// The most keys one linked chat item has (`validChatItem`).
pub const CHAT_ITEM_KEYS_MAX: usize = 48;
/// The longest key in a linked chat item.
pub const CHAT_ITEM_KEY_MAX: usize = 128;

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
    /// 1: the second wire offered (batched poses and frames).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w2: Option<u8>,
    /// 1: the hub's shards understood.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs: Option<u8>,
    /// A battle's pass (a token's shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sp: Option<String>,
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
        #[serde(rename = "final", default, skip_serializing_if = "std::ops::Not::not")]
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
    /// A piece of the towns table (`validRaidTownsIn`).
    #[serde(rename = "raidtowns")]
    Raidtowns {
        /// The piece.
        data: Value,
    },
    /// My health's share for a referee (`validVitIn`).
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

/// An order's shape: a string of 1 to 1024 characters.
fn order_ok(m: &Map<String, Value>) -> bool {
    m.get("order")
        .and_then(Value::as_str)
        .is_some_and(|s| (1..=ORDER_MAX).contains(&js_len(s)))
}

/// `validChatItem`: a plain object of 1-48 keys (none empty, none past 128, none `__proto__`) whose JSON fits
/// `CHAT_ITEM_MAX`; answers its JSON length.
fn chat_item_len(v: &Value) -> Option<usize> {
    let o = v.as_object()?;
    if o.is_empty()
        || o.len() > CHAT_ITEM_KEYS_MAX
        || o.keys()
            .any(|k| k.is_empty() || js_len(k) > CHAT_ITEM_KEY_MAX || k == "__proto__")
    {
        return None;
    }
    let n = js_len(&serde_json::to_string(v).ok()?);
    (n <= L::CHAT_ITEM_MAX as usize).then_some(n)
}

/// `validChatItems`: 1 to `CHAT_ITEMS_MAX` items, their JSON together within `CHAT_ITEMS_BYTES`.
fn chat_items_ok(v: &Value) -> bool {
    let Some(a) = v.as_array() else { return false };
    if a.is_empty() || a.len() > L::CHAT_ITEMS_MAX as usize {
        return false;
    }
    let mut bytes = 0;
    for it in a {
        match chat_item_len(it) {
            Some(n) => bytes += n,
            None => return false,
        }
        if bytes > L::CHAT_ITEMS_BYTES as usize {
            return false;
        }
    }
    true
}

/// A channel named on a line: absent, or one the relay routes.
fn channel_ok(m: &Map<String, Value>) -> bool {
    match m.get("ch") {
        None => true,
        Some(v) => v.as_str().is_some_and(|c| CHAT_LINE_CHANNELS.contains(&c)),
    }
}

/// The friend and party acts, and what each must name (`SOCIAL_ACTS`): `target` an account or a peer (one, never
/// both), `acct` an account, `party` a party, `""` nothing.
pub const SOCIAL_ACTS: &[(&str, &str)] = &[
    ("friend.request", "target"),
    ("friend.accept", "acct"),
    ("friend.decline", "acct"),
    ("friend.cancel", "acct"),
    ("friend.remove", "acct"),
    ("party.invite", "target"),
    ("party.accept", "party"),
    ("party.decline", "party"),
    ("party.leave", ""),
    ("party.kick", "acct"),
    ("party.lead", "acct"),
];

/// `validSocialAct`'s refusal: a known kind naming exactly what it needs, every id by the wire's id law.
fn social_ok(m: &Map<String, Value>) -> bool {
    let Some(needs) = m
        .get("k")
        .and_then(Value::as_str)
        .and_then(|k| SOCIAL_ACTS.iter().find(|(n, _)| *n == k))
        .map(|a| a.1)
    else {
        return false;
    };
    // named, and not by the id law, refuses the act
    let id = |k: &str| match m.get(k) {
        None => Some(false),
        Some(v) => word(Some(v), 4, 40).map(|_| true),
    };
    let (Some(acct), Some(peer), Some(party)) = (id("acct"), id("peer"), id("party")) else {
        return false;
    };
    match needs {
        "acct" => acct,
        "party" => party,
        "target" => acct != peer,
        _ => true,
    }
}

/// `amapBody`'s refusal: a dungeon key (`-?\d{1,4}/` and 1-64 visible characters) and 1 to `AMAP_KEYS_MAX` row keys
/// (`(act:)?\d{1,5}:\d{1,10}`).
fn amap_ok(m: &Map<String, Value>) -> bool {
    let digits = |s: &str, lo: usize, hi: usize| {
        (lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    let dungeon = m.get("k").and_then(Value::as_str).is_some_and(|k| {
        let Some((region, name)) = k.split_once('/') else {
            return false;
        };
        let n = js_len(name);
        js_len(k) <= 72
            && digits(region.strip_prefix('-').unwrap_or(region), 1, 4)
            && (1..=64).contains(&n)
            && name.chars().all(|c| !(c < ' ' || c == '\u{7f}'))
    });
    let row = |v: &Value| {
        v.as_str().is_some_and(|s| {
            let s2 = s.strip_prefix("act:").unwrap_or(s);
            js_len(s) <= 24
                && s2
                    .split_once(':')
                    .is_some_and(|(a, b)| digits(a, 1, 5) && digits(b, 1, 10))
        })
    };
    let rows = m
        .get("r")
        .and_then(Value::as_array)
        .is_some_and(|r| (1..=L::AMAP_KEYS_MAX as usize).contains(&r.len()) && r.iter().all(row));
    dungeon && rows
}

/// Keeps `key` only when `keep` holds for its value (a hello's offers: any other value is read as none).
fn keep_if(m: &mut Map<String, Value>, key: &str, keep: impl Fn(&Value) -> bool) {
    if m.get(key).is_some_and(|v| !keep(v)) {
        m.remove(key);
    }
}

/// The relay's check of one client frame (`parseClient` in wire.js): the frame, or the refusal in the JS's words.
/// `has_hello` says whether this socket's hello was taken already.
///
/// Every refusal `parseClient` makes before a kind's own body law is made here, in its order. A kind with a body
/// law of its own (see [`ClientToRelay`]) is checked for its hello and its size alone.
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
    let mut m = match v {
        Value::Object(m) => m,
        Value::Array(_) => Map::new(),
        _ => return no("not an object"),
    };
    let t = m.get("t").and_then(Value::as_str).unwrap_or("").to_string();
    let t = t.as_str();
    if !matches!(t, "world" | "foes" | "own" | "quest") && len > L::MAX_FRAME_BYTES as usize {
        return no("frame too large");
    }
    if matches!(t, "foes" | "own") && len > L::FOES_FRAME_MAX as usize {
        return no("frame too large");
    }
    if t == "quest" && len > L::QUEST_FRAME_MAX as usize {
        return no("frame too large");
    }
    let before = |name: &str| Err(Refusal(format!("{name} before hello")));
    let bad = |name: &str| Err(Refusal(format!("bad {name}")));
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
    let data_object = is_object(m.get("data"));
    let frame = match t {
        "world" => {
            if !has_hello {
                return before(t);
            }
            if !data_object {
                return bad(t);
            }
            keep_if(&mut m, "final", |v| v == &Value::Bool(true));
            m
        }
        "foes" | "hit" | "act" | "own" => {
            if !has_hello {
                return before(t);
            }
            if !data_object {
                return bad(t);
            }
            m
        }
        "trade" | "cast" | "card" | "page" | "duel" | "wed" | "wild" => {
            if !has_hello {
                return before(t);
            }
            if len > cap {
                return no("frame too large");
            }
            // each kind's body law refuses a data that is no object before it reads a field
            if !data_object {
                return bad(t);
            }
            m
        }
        "vit" | "wdun" | "holdem" | "iliac" | "gambit" => {
            if !has_hello {
                return before(t);
            }
            if len > cap {
                return no("frame too large");
            }
            m
        }
        "raidtowns" => {
            if !has_hello {
                return no("raid towns before hello");
            }
            m
        }
        "look" => {
            if !has_hello {
                return before(t);
            }
            // validLook: anything but an object (an array is one) is no look
            if !matches!(m.get("look"), Some(Value::Object(_) | Value::Array(_))) {
                return bad(t);
            }
            m
        }
        "park" | "caravan" | "gate" | "siege" | "arena" | "raid" | "sev" | "serpent" | "dragon"
        | "rite" | "star" | "dv" | "kt" | "eg" | "sd" | "ow" | "grant" | "stp" | "cfg" | "trav"
        | "party" => {
            if !has_hello {
                return before(t);
            }
            m
        }
        "social" | "amap" => {
            if !has_hello {
                return before(t);
            }
            if !(if t == "social" {
                social_ok(&m)
            } else {
                amap_ok(&m)
            }) {
                return bad(t);
            }
            m
        }
        "ping" => return Ok(ClientToRelay::Ping),
        "gp" => {
            return if has_hello {
                Ok(ClientToRelay::Gp)
            } else {
                before(t)
            }
        }
        "lease" => {
            if !has_hello {
                return before(t);
            }
            match m.get("l") {
                None => return Ok(ClientToRelay::Lease { l: None }),
                Some(Value::String(l)) if (1..=L::LEASE_WIRE_MAX as usize).contains(&js_len(l)) => {
                    m
                }
                _ => return bad(t),
            }
        }
        "hello" => {
            if has_hello {
                return no("hello twice");
            }
            if word(m.get("id"), 4, 40).is_none() {
                return no("bad id");
            }
            if word(m.get("secret"), 8, 64).is_none() {
                return no("bad secret");
            }
            if !matches!(m.get("look"), Some(Value::Object(_) | Value::Array(_))) {
                return no("bad look");
            }
            if !pose_ok(m.get("pose")) {
                m.insert("pose".into(), Value::Null);
            }
            if !m.get("name").is_some_and(Value::is_string) {
                m.insert("name".into(), Value::String(String::new()));
            }
            if m.contains_key("tok") && !token_ok(m.get("tok")) {
                return no("bad token");
            }
            if (m.contains_key("acct") || m.contains_key("asecret"))
                && (word(m.get("acct"), 4, 40).is_none() || word(m.get("asecret"), 8, 64).is_none())
            {
                return no("bad account");
            }
            let one = Value::from(1);
            if m.get("ps").is_some_and(|v| v != &one) {
                return no("bad account");
            }
            if m.get("cl").is_some_and(|v| v != &one) {
                return no("bad claim");
            }
            if m.contains_key("sp") && !token_ok(m.get("sp")) {
                return no("bad pass");
            }
            // an offer is 1 or none; written back as the integer the types hold (`1.0` is 1 to the JS)
            for k in ["w2", "hs", "ls", "sm", "fv"] {
                keep_if(&mut m, k, |v| v.as_f64() == Some(1.0));
                if m.contains_key(k) {
                    m.insert(k.into(), Value::from(1));
                }
            }
            for (k, max) in [
                ("gl", L::GROUND_LAW_WIRE_MAX),
                ("gv", L::GRANT_HELLO_LAW_WIRE_MAX),
                ("cv", L::CELL_HELLO_LAW_WIRE_MAX),
                ("ll", L::LOOT_HELLO_LAW_WIRE_MAX),
            ] {
                match safe_int(m.get(k)).filter(|n| (1..=max).contains(n)) {
                    Some(n) => m.insert(k.into(), Value::from(n)),
                    None => m.remove(k),
                };
            }
            m
        }
        "pose" => {
            if !has_hello {
                return before(t);
            }
            if !pose_ok(m.get("p")) {
                return bad(t);
            }
            m
        }
        "chat" => {
            if !has_hello {
                return before(t);
            }
            let says = m
                .get("text")
                .and_then(Value::as_str)
                .is_some_and(chat_says_something);
            if !says || m.get("me").is_some_and(|v| v != &Value::Bool(true)) {
                return bad(t);
            }
            match (m.get("items"), m.get("item")) {
                (Some(items), _) if !chat_items_ok(items) => return bad(t),
                (None, Some(item)) if chat_item_len(item).is_none() => return bad(t),
                _ => {}
            }
            if !channel_ok(&m) {
                return bad(t);
            }
            m
        }
        "roll" => {
            if !has_hello {
                return before(t);
            }
            let n = integer(m.get("n")).filter(|n| (1.0..=L::ROLL_DICE_MAX as f64).contains(n));
            let s = integer(m.get("m")).filter(|n| (2.0..=L::ROLL_SIDES_MAX as f64).contains(n));
            let k = integer(m.get("k")).filter(|n| n.abs() <= L::ROLL_MOD_MAX as f64);
            let (Some(n), Some(s), Some(k)) = (n, s, k) else {
                return bad(t);
            };
            if !channel_ok(&m) {
                return bad(t);
            }
            m.insert("n".into(), Value::from(n as i64));
            m.insert("m".into(), Value::from(s as i64));
            m.insert("k".into(), Value::from(k as i64));
            m
        }
        "say" | "narrate" => {
            if !has_hello {
                return before(t);
            }
            if !m
                .get("text")
                .and_then(Value::as_str)
                .is_some_and(chat_says_something)
            {
                return bad(t);
            }
            m
        }
        "stage" => {
            if !has_hello {
                return before(t);
            }
            if !m
                .get("kind")
                .and_then(Value::as_str)
                .is_some_and(|k| k.is_empty() || LIVE_EVENTS.contains(&k))
            {
                return bad(t);
            }
            m
        }
        "mute" | "ban" | "renown" | "guild" | "guildout" | "yard" | "home" => {
            if !has_hello {
                return before(t);
            }
            if !order_ok(&m) {
                return bad(t);
            }
            m
        }
        "find" => {
            if !has_hello {
                return before(t);
            }
            let one = Some(&Value::from(1));
            let (q, g, all) = (m.get("q"), m.get("g"), m.get("all"));
            if g == one && q.is_none() {
                return Ok(ClientToRelay::Find(Find {
                    q: None,
                    g: Some(1),
                    all: None,
                }));
            }
            if all == one && q.is_none() && g.is_none() {
                return Ok(ClientToRelay::Find(Find {
                    q: None,
                    g: None,
                    all: Some(1),
                }));
            }
            match q.and_then(Value::as_str) {
                Some(q) if (1..=L::HUB_FIND_Q_MAX as usize).contains(&js_len(q)) && g.is_none() => {
                    return Ok(ClientToRelay::Find(Find {
                        q: Some(q.to_string()),
                        g: None,
                        all: None,
                    }))
                }
                _ => return bad(t),
            }
        }
        "quest" => {
            if !has_hello {
                return before(t);
            }
            let q = m.get_mut("quest").and_then(Value::as_object_mut);
            let Some(q) = q else { return bad(t) };
            let named = q
                .get("questName")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty());
            if !named || !is_object(q.get("data")) {
                return bad(t);
            }
            keep_if(q, "displayName", Value::is_string);
            m
        }
        "who" => {
            if !has_hello {
                return before(t);
            }
            if word(m.get("id"), 4, 40).is_none() {
                return bad(t);
            }
            m
        }
        _ => return no("unknown message"),
    };
    // only a field the arms above left unread can fail here (a park's, a caravan's or a towns piece's missing data):
    // the JS's body law refuses it in its own words
    let name = if t == "raidtowns" { "raid towns" } else { t };
    serde_json::from_value(Value::Object(frame)).map_err(|_| Refusal(format!("bad {name}")))
}
