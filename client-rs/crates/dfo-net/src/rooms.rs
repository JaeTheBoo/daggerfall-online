//! What a room's key says about the room, as the session reads it: `wire.js` (isCellRoom, isWorldRoom, isChatRoom and
//! the rest), `hubShards.js`, `privateInterior.js`, `siegeRef.js` and `gateLaw.js`. These are the wire's own laws; they
//! live here until dfo-wire carries them. TAMRIEL-WIDE: a cell key is any pixel's, negative ones included.

use regex::Regex;
use std::sync::LazyLock;

/// `CHAT_WORLD_ROOM`, the hub's room: the World channel.
pub const CHAT_WORLD_ROOM: &str = "chat:world";
/// The prefix of a region's channel.
pub const CHAT_REGION_PREFIX: &str = "chat:region.";
/// The prefix of a language's channel.
pub const CHAT_LANG_PREFIX: &str = "chat:lang.";
/// The languages' channels (`CHAT_LANGS`' codes).
pub const CHAT_LANG_CODES: [&str; 15] = [
    "en", "de", "fr", "es", "pt", "it", "nl", "pl", "ru", "fi", "sv", "tr", "ja", "zh", "ko",
];
/// `CHAT_REGION_COUNT`: the Bay's 62 regions and the provinces' nine.
pub const CHAT_REGION_COUNT: u32 = 71;
/// `HUB_SHARDS`.
pub const HUB_SHARDS: u32 = 16;
/// `REGION_SPLIT`: the regions whose channel has shards.
pub const REGION_SPLIT: u32 = 62;
/// `REGION_SHARDS`.
pub const REGION_SHARDS: u32 = 4;
/// `GATE_COURTS_MAX`.
pub const GATE_COURTS_MAX: u32 = 16;
/// `instanceRoom.js` INSTANCE_TAG_SOURCE.
const INSTANCE_TAG: &str = r"\.i[0-9a-f]{16}\.[0-9a-f]{8}";

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap_or_else(|e| panic!("room law regex {s}: {e}"))
}

static CELL: LazyLock<Regex> = LazyLock::new(|| re(r"^world:-?[0-9]{1,3},-?[0-9]{1,3}$"));
static WORLD: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^(?:dungeon:m[1-9][0-9]{{0,9}}(?:(?:\.[ms])?(?:\.c[1-9][0-9]{{0,2}})?|{INSTANCE_TAG})|interior:m[1-9][0-9]{{0,9}}\.[1-9][0-9]{{0,7}}(?:{INSTANCE_TAG})?)$"
    ))
});
static HUB_SHARD: LazyLock<Regex> = LazyLock::new(|| re(r"^chat:world\.([0-9]{1,2})$"));
static REGION_BUS: LazyLock<Regex> = LazyLock::new(|| re(r"^chat:region\.([0-9]{1,2})$"));
static REGION_SHARD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^chat:region\.([0-9]{1,2})\.([0-9]{1,2})$"));
static SIEGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^siege:(0|[1-9][0-9]{0,9}):(0|[1-9][0-9]{0,5})$"));
static ROYAL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^royal:(0|[1-9][0-9]{0,9}):(0|[1-9][0-9]{0,5})$"));
static CARAVAN: LazyLock<Regex> = LazyLock::new(|| re(r"^caravan:([0-9a-f]{24})$"));
static OWNED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^owned:([a-f0-9]{32})\.([a-f0-9]{16}):(0|[1-9][0-9]{0,9})\.(0|[1-9][0-9]{0,9})$")
});
static BOAT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^owned:([a-f0-9]{32})\.([a-f0-9]{16}):boat\.([1-9][0-9]{0,15})$"));
static GATE: LazyLock<Regex> = LazyLock::new(|| {
    let courts: Vec<String> = (1..GATE_COURTS_MAX).map(|i| i.to_string()).collect();
    re(&format!(
        r"^gate:(?:0|[1-9][0-9]{{0,8}})(?:\.(?:{}))?$",
        courts.join("|")
    ))
});
static RELAY_WSS: LazyLock<Regex> =
    LazyLock::new(|| re(r"^wss://[A-Za-z0-9.-]+(:[0-9]+)?(/[A-Za-z0-9._~/-]*)?$"));
static RELAY_WS: LazyLock<Regex> =
    LazyLock::new(|| re(r"^ws://(localhost|127\.0\.0\.1)(:[0-9]+)?(/[A-Za-z0-9._~/-]*)?$"));

/// `hubShards.js` canon: a number written as JS writes it, under `n`.
fn canon(d: &str, n: u32) -> bool {
    d.parse::<u32>().is_ok_and(|v| v.to_string() == d && v < n)
}

/// `isCellRoom`: a streaming-world cell (`world:x,y`).
pub fn is_cell_room(key: &str) -> bool {
    CELL.is_match(key)
}
/// `isWorldRoom`: a dungeon's or a building's room, which keeps a world.
pub fn is_world_room(key: &str) -> bool {
    WORLD.is_match(key)
}
/// `isHubShard`: one of the hub's shards (never the bus itself).
pub fn is_hub_shard(key: &str) -> bool {
    HUB_SHARD
        .captures(key)
        .is_some_and(|m| canon(&m[1], HUB_SHARDS))
}
/// `isRegionBus`: a region's channel itself.
pub fn is_region_bus(key: &str) -> bool {
    REGION_BUS
        .captures(key)
        .is_some_and(|m| canon(&m[1], CHAT_REGION_COUNT))
}
/// `isRegionShard`: a shard of a region's channel.
pub fn is_region_shard(key: &str) -> bool {
    REGION_SHARD
        .captures(key)
        .is_some_and(|m| canon(&m[1], REGION_SPLIT) && canon(&m[2], REGION_SHARDS))
}
/// `isChatRoom`: one of `CHAT_ROOMS`.
pub fn is_chat_room(key: &str) -> bool {
    key == CHAT_WORLD_ROOM
        || key == "chat:trade"
        || key == "chat:lfg"
        || is_region_bus(key)
        || is_hub_shard(key)
        || is_region_shard(key)
        || key
            .strip_prefix(CHAT_LANG_PREFIX)
            .is_some_and(|c| CHAT_LANG_CODES.contains(&c))
}
/// `isRegionRoom`: a region's channel or one of its shards.
pub fn is_region_room(key: &str) -> bool {
    is_chat_room(key) && key.starts_with(CHAT_REGION_PREFIX)
}
/// `isSocialRoom`: the hub's, or one of its shards.
pub fn is_social_room(key: &str) -> bool {
    key == CHAT_WORLD_ROOM || is_hub_shard(key)
}
/// `isBattleRoom`: a siege's or a Royal Tourney's.
pub fn is_battle_room(key: &str) -> bool {
    SIEGE.is_match(key) || ROYAL.is_match(key)
}
/// `privateInteriorOf(key) != null`: an owned interior, an owned boat or a caravan.
pub fn is_private_interior(key: &str) -> bool {
    if CARAVAN.is_match(key) {
        return true;
    }
    if let Some(b) = BOAT.captures(key) {
        return b[3]
            .parse::<u64>()
            .is_ok_and(|n| n <= 9_007_199_254_740_991);
    }
    let Some(m) = OWNED.captures(key) else {
        return false;
    };
    let (map, building) = (
        m[3].parse::<u64>().unwrap_or(u64::MAX),
        m[4].parse::<u64>().unwrap_or(u64::MAX),
    );
    map <= 0xffff_ffff && building <= 0xffff_ffff && building != 0
}
/// `nativePoseRoom`: a room whose poses are MapsFile's frame.
pub fn native_pose_room(key: &str) -> bool {
    is_cell_room(key) || is_battle_room(key) || is_private_interior(key)
}
/// `isLayered`: a room that overflows into layers.
pub fn is_layered(key: &str) -> bool {
    is_cell_room(key) || is_world_room(key)
}
/// `groundRoom`: a room whose peers stand on each client's own ground.
pub fn ground_room(key: &str) -> bool {
    is_layered(key) || native_pose_room(key)
}
/// `streamsFoes`: a world room or a cell.
pub fn streams_foes(key: &str) -> bool {
    is_world_room(key) || is_cell_room(key)
}
/// `lootRoom`.
pub fn loot_room(key: &str) -> bool {
    streams_foes(key)
}
/// `roomLease.js` leaseRoom: any room but the hub's.
pub fn lease_room(key: &str) -> bool {
    !is_social_room(key)
}
/// `gateLaw.js` isGateRoom: a gate's boss room or one of its courts.
pub fn is_gate_room(key: &str) -> bool {
    GATE.is_match(key)
}
/// `hubShards.js` busOf: a shard's channel, or None.
pub fn bus_of(key: &str) -> Option<String> {
    if is_hub_shard(key) {
        return Some(CHAT_WORLD_ROOM.into());
    }
    if is_region_shard(key) {
        return key.rfind('.').map(|i| key[..i].to_string());
    }
    None
}
/// `isChannelShard`.
pub fn is_channel_shard(key: &str) -> bool {
    bus_of(key).is_some()
}
/// `channelOf`: a shard's channel, or the key itself.
pub fn channel_of(key: &str) -> String {
    bus_of(key).unwrap_or_else(|| key.to_string())
}
/// `seatLive.js` seatStreams: a dungeon's world room.
pub fn seat_streams(key: &str) -> bool {
    is_world_room(key) && key.starts_with("dungeon:")
}

/// `wire.js` relayUrl: wss:// anywhere, ws:// on localhost alone; anything else is no relay.
pub fn relay_url(url: &str) -> Option<String> {
    let mut s = url.trim();
    while let Some(t) = s.strip_suffix('/') {
        s = t;
    }
    (RELAY_WSS.is_match(s) || RELAY_WS.is_match(s)).then(|| s.to_string())
}

/// The first relay version a law asks for: `/^world(\d+)$/` read off a welcome's `v`, against `min`.
pub fn relay_at_least(v: Option<&str>, min: i64) -> bool {
    v.and_then(|v| v.strip_prefix("world"))
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|d| d.parse::<f64>().ok())
        .is_some_and(|n| n >= min as f64)
}

/// The predicates by their JS names, for the conformance test.
pub fn by_name(name: &str) -> Option<fn(&str) -> bool> {
    Some(match name {
        "isCellRoom" => is_cell_room,
        "isWorldRoom" => is_world_room,
        "isChatRoom" => is_chat_room,
        "isRegionRoom" => is_region_room,
        "isSocialRoom" => is_social_room,
        "isBattleRoom" => is_battle_room,
        "nativePoseRoom" => native_pose_room,
        "isLayered" => is_layered,
        "groundRoom" => ground_room,
        "streamsFoes" => streams_foes,
        "lootRoom" => loot_room,
        "leaseRoom" => lease_room,
        "isGateRoom" => is_gate_room,
        "isChannelShard" => is_channel_shard,
        "seatStreams" => seat_streams,
        _ => return None,
    })
}
