//! The room laws the staff tools read (src/net/wire.js, src/net/instanceRoom.js, src/net/privateInterior.js). dfo-wire and dfo-net keep
//! their copies private or behind a network stack this crate does not need, so the few patterns are here again.

use std::sync::LazyLock;

use regex::Regex;

use super::re;

const INSTANCE_TAG: &str = r"\.i[0-9a-f]{16}\.[0-9a-f]{8}";

static CELL: LazyLock<Regex> = LazyLock::new(|| re(r"^world:-?[0-9]{1,3},-?[0-9]{1,3}$"));
static WORLD: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^(?:dungeon:m[1-9][0-9]{{0,9}}(?:(?:\.[ms])?(?:\.c[1-9][0-9]{{0,2}})?|{INSTANCE_TAG})|interior:m[1-9][0-9]{{0,9}}\.[1-9][0-9]{{0,7}}(?:{INSTANCE_TAG})?)$"
    ))
});
static INSTANCE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(dungeon:m[1-9][0-9]{0,9}|interior:m[1-9][0-9]{0,9}\.[1-9][0-9]{0,7})\.i([0-9a-f]{16})\.([0-9a-f]{8})$")
});
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"^([0-9a-f]{16})\.([0-9a-f]{8})$"));
static CARAVAN: LazyLock<Regex> = LazyLock::new(|| re(r"^caravan:([0-9a-f]{24})$"));
static OWNED: LazyLock<Regex> =
    LazyLock::new(|| re(r"^owned:([a-f0-9]{32})\.([a-f0-9]{16}):(0|[1-9][0-9]{0,9})\.(0|[1-9][0-9]{0,9})$"));
static BOAT: LazyLock<Regex> = LazyLock::new(|| re(r"^owned:([a-f0-9]{32})\.([a-f0-9]{16}):boat\.([1-9][0-9]{0,15})$"));

/// src/net/wire.js `isCellRoom`: a streaming-world cell (`world:x,y`), past the Bay too (negative keys).
pub fn is_cell_room(key: &str) -> bool {
    CELL.is_match(key)
}

/// src/net/wire.js `isWorldRoom`: a dungeon's or a building's room, an instance's included.
pub fn is_world_room(key: &str) -> bool {
    WORLD.is_match(key)
}

/// An instance room's parts (src/net/instanceRoom.js `instanceOf`): the public room, its owner's digest and its epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub base: String,
    pub owner: String,
    pub epoch: String,
}

/// src/net/instanceRoom.js `instanceOf`.
pub fn instance_of(key: &str) -> Option<Instance> {
    let m = INSTANCE.captures(key)?;
    Some(Instance { base: m[1].into(), owner: m[2].into(), epoch: m[3].into() })
}

/// src/net/instanceRoom.js `instanceWord`: `<owner>.<epoch>`. Every `Instance` from `instance_of` has the right shape.
pub fn instance_word(i: &Instance) -> Option<String> {
    let w = format!("{}.{}", i.owner, i.epoch);
    WORD.is_match(&w).then_some(w)
}

/// src/net/instanceRoom.js `instanceOfWord`'s test: whether `word` names an instance.
pub fn is_instance_word(word: &str) -> bool {
    WORD.is_match(word)
}

/// What src/net/privateInterior.js `privateInteriorOf` reads a room key as.
#[derive(Clone, Debug, PartialEq)]
pub enum PrivateRoom {
    /// A caravan's room: its owner's park key.
    Caravan(String),
    /// An owned boat's cabin.
    Boat { owner: String, character: String, boat_uid: f64 },
    /// An owned interior: a home.
    Home { owner: String, character: String, map_id: f64, building_key: f64 },
}

impl PrivateRoom {
    /// The home's building key, if it is a home.
    pub fn building_key(&self) -> Option<f64> {
        match self {
            PrivateRoom::Home { building_key, .. } => Some(*building_key),
            _ => None,
        }
    }
}

/// src/net/privateInterior.js `privateInteriorOf`.
pub fn private_interior_of(key: &str) -> Option<PrivateRoom> {
    if let Some(c) = CARAVAN.captures(key) {
        return Some(PrivateRoom::Caravan(c[1].into()));
    }
    if let Some(b) = BOAT.captures(key) {
        let uid: f64 = b[3].parse().ok()?;
        return crate::js::is_safe_integer(uid).then(|| PrivateRoom::Boat {
            owner: b[1].into(),
            character: b[2].into(),
            boat_uid: uid,
        });
    }
    let m = OWNED.captures(key)?;
    let (map_id, building_key): (f64, f64) = (m[3].parse().ok()?, m[4].parse().ok()?);
    if map_id > 4_294_967_295.0 || building_key > 4_294_967_295.0 || building_key == 0.0 {
        return None;
    }
    Some(PrivateRoom::Home { owner: m[1].into(), character: m[2].into(), map_id, building_key })
}

/// src/net/wire.js `CHAT_WORLD_ROOM`: the hub's room, the World channel.
pub const CHAT_WORLD_ROOM: &str = "chat:world";
const CHAT_LANG_PREFIX: &str = "chat:lang.";
const CHAT_LANG_CODES: [&str; 15] =
    ["en", "de", "fr", "es", "pt", "it", "nl", "pl", "ru", "fi", "sv", "tr", "ja", "zh", "ko"];
/// src/net/hubShards.js `HUB_SHARDS`, src/net/wire.js `REGION_SPLIT` and `REGION_SHARDS`, and the regions' count.
const HUB_SHARDS: u32 = 16;
const REGION_SPLIT: u32 = 62;
const REGION_SHARDS: u32 = 4;
const CHAT_REGION_COUNT: u32 = 71;

static HUB_SHARD: LazyLock<Regex> = LazyLock::new(|| re(r"^chat:world\.([0-9]{1,2})$"));
static REGION_BUS: LazyLock<Regex> = LazyLock::new(|| re(r"^chat:region\.([0-9]{1,2})$"));
static REGION_SHARD: LazyLock<Regex> = LazyLock::new(|| re(r"^chat:region\.([0-9]{1,2})\.([0-9]{1,2})$"));

/// src/net/hubShards.js canon: a number written as JS writes it, under `n`.
fn canon(d: &str, n: u32) -> bool {
    d.parse::<u32>().is_ok_and(|v| v.to_string() == d && v < n)
}

/// src/net/wire.js `isSocialRoom`: the hub's room or one of its shards.
pub fn is_social_room(key: &str) -> bool {
    key == CHAT_WORLD_ROOM || HUB_SHARD.captures(key).is_some_and(|m| canon(&m[1], HUB_SHARDS))
}

/// src/net/wire.js `isChatRoom`: one of the chat's channels.
pub fn is_chat_room(key: &str) -> bool {
    key == CHAT_WORLD_ROOM
        || key == "chat:trade"
        || key == "chat:lfg"
        || REGION_BUS.captures(key).is_some_and(|m| canon(&m[1], CHAT_REGION_COUNT))
        || HUB_SHARD.captures(key).is_some_and(|m| canon(&m[1], HUB_SHARDS))
        || REGION_SHARD.captures(key).is_some_and(|m| canon(&m[1], REGION_SPLIT) && canon(&m[2], REGION_SHARDS))
        || key.strip_prefix(CHAT_LANG_PREFIX).is_some_and(|c| CHAT_LANG_CODES.contains(&c))
}

/// src/net/wire.js `cellRoomOfWire(x, z)`: the cell room a native-frame position stands in (32768 units a map pixel).
pub fn cell_room_of_wire(x: f64, z: f64) -> String {
    let px = (x / 32768.0).floor();
    let py = 499.0 - (z / 32768.0).floor();
    let n = |v: f64| crate::js::num_str((v / 16.0).floor());
    format!("world:{},{}", n(px), n(py))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms() {
        assert!(is_cell_room("world:-12,340"));
        assert!(is_world_room("dungeon:m12.m.c3"));
        assert!(!is_world_room("dungeon:m0"));
        let r = private_interior_of(&format!("owned:{}.{}:5.7", "a".repeat(32), "b".repeat(16)));
        assert_eq!(r.and_then(|r| r.building_key()), Some(7.0));
        assert!(private_interior_of(&format!("owned:{}.{}:5.0", "a".repeat(32), "b".repeat(16))).is_none());
        let i = instance_of(&format!("dungeon:m3.i{}.{}", "0".repeat(16), "f".repeat(8))).unwrap();
        assert_eq!(instance_word(&i).unwrap().len(), 25);
    }
}
