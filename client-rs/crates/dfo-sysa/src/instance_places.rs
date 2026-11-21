//! Where a quest's dungeon opens its own room, and what an instance door offers (`src/systems/instancePlaces.js`):
//! the quests that name a site, the opener among them, a quest's own epoch, a line's remains laid whole, and the
//! door's rows (the public room, a party member's instance, my own, my guild's castle).

use regex::Regex;
use serde_json::{json, Value};
use std::sync::LazyLock;

use crate::js::{finite, to_number, to_uint32, truthy};

/// `SITE_TYPES` (src/systems/quest/place.js).
pub mod site_types {
    pub const NONE: f64 = 0.0;
    pub const TOWN: f64 = 1.0;
    pub const DUNGEON: f64 = 2.0;
    pub const BUILDING: f64 = 3.0;
}

/// The hex length of an instance's epoch (`INSTANCE_EPOCH_HEX`).
pub const INSTANCE_EPOCH_HEX: usize = 8;

/// The most rows the door offers: its keys are Digit1-Digit9.
pub const INSTANCE_ROWS_MAX: usize = 9;

static INSTANCE_ROOM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(dungeon:m[1-9][0-9]{0,9}|interior:m[1-9][0-9]{0,9}\.[1-9][0-9]{0,7})\.i([0-9a-f]{16})\.([0-9a-f]{8})$",
    )
    .unwrap_or_else(|_| unreachable!())
});

/// An instance room's parts (src/net/instanceRoom.js `instanceOf`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub base: String,
    pub owner: String,
    pub epoch: String,
}

/// `instanceOf(key)`: the parts of an instance's room key, or None for any other value.
pub fn instance_of(key: Option<&Value>) -> Option<Instance> {
    let m = INSTANCE_ROOM.captures(key?.as_str()?)?;
    Some(Instance { base: m[1].into(), owner: m[2].into(), epoch: m[3].into() })
}

/// `isInstanceEpoch(v)`: eight lowercase hex.
pub fn is_instance_epoch(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|s| s.len() == INSTANCE_EPOCH_HEX && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// A quest that still runs and stands in the world: not ended, not thrown away, not set aside.
fn live(q: &Value) -> bool {
    truthy(q)
        && !q.get("questComplete").is_some_and(truthy)
        && !q.get("questTombstoned").is_some_and(truthy)
        && q.get("shelvedAt").is_none_or(Value::is_null)
}

/// `x >>> 0` for a finite field, else None.
fn unsigned_of(v: Option<&Value>) -> Option<u32> {
    finite(v).map(to_uint32)
}

/// `questsAtSite(machine, site)`: the indices in `quests` (the machine's quests in their order) of the running
/// quests one of whose Places names this site. Each quest's `resources` is its resources' list.
pub fn quests_at_site(quests: &[Value], site: &Value) -> Vec<usize> {
    let mut out = Vec::new();
    let Some(id) = unsigned_of(site.get("mapId")).filter(|&id| id != 0) else { return out };
    let site_type = site.get("siteType");
    let building = site_type.and_then(Value::as_f64) == Some(site_types::BUILDING);
    let key = unsigned_of(site.get("buildingKey")).unwrap_or(0);
    if building && key == 0 {
        return out;
    }
    for (i, q) in quests.iter().enumerate() {
        if !live(q) {
            continue;
        }
        for r in q.get("resources").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
            let sd =
                if r.get("isPlace").is_some_and(truthy) { r.get("siteDetails").filter(|v| truthy(v)) } else { None };
            let Some(sd) = sd else { continue };
            if !strict_eq(sd.get("siteType"), site_type) || to_uint32(to_number(sd.get("mapId"))) != id {
                continue;
            }
            if building
                && (sd.get("unseated").is_some_and(truthy) || to_uint32(to_number(sd.get("buildingKey"))) != key)
            {
                continue;
            }
            out.push(i);
            break;
        }
    }
    out
}

/// `===` on two optional JSON values (a missing one is `undefined`).
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Array(_) | Value::Object(_)), _) | (_, Some(Value::Array(_) | Value::Object(_))) => false,
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// `openerQuestOf(machine, site)`: the oldest running quest that names the site (the lowest safe-integer uid).
pub fn opener_quest_of(quests: &[Value], site: &Value) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for i in quests_at_site(quests, site) {
        let uid = quests[i].get("uid").and_then(Value::as_f64).filter(|u| crate::js::is_safe_integer(*u));
        if let Some(u) = uid {
            if best.is_none_or(|(_, b)| u < b) {
                best = Some((i, u));
            }
        }
    }
    best.map(|(i, _)| i)
}

/// `questInstanceEpoch(quest, random)`: the quest's kept epoch, minted by `random` the first time.
pub fn quest_instance_epoch(quest: &mut Value, random: impl FnOnce() -> Value) -> Option<String> {
    if !truthy(quest) {
        return None;
    }
    if !is_instance_epoch(quest.get("instanceEpoch")) {
        if let Some(o) = quest.as_object_mut() {
            o.insert("instanceEpoch".into(), random());
        }
    }
    let e = quest.get("instanceEpoch");
    is_instance_epoch(e).then(|| e.and_then(Value::as_str).unwrap_or_default().to_string())
}

/// `remainsWholeAt(rows, site)`: the line's remains laid in this dungeon whole, where its public room is re-laid.
pub fn remains_whole_at<'a>(rows: &'a [Value], site: &Value) -> Vec<&'a Value> {
    if site.get("relaid") != Some(&Value::Bool(true)) {
        return Vec::new();
    }
    rows.iter()
        .filter(|r| {
            let place = r.get("place");
            let size = place.and_then(|p| p.get("dungeon")).and_then(|d| d.get("size"));
            size.and_then(Value::as_str) == Some("full")
                && strict_eq(place.and_then(|p| p.get("mapId")), site.get("mapId"))
        })
        .collect()
}

/// `remainsInstanceEpoch(row)`: eight hex of SHA-256 over the line's id and the row's; None for a row without both.
pub fn remains_instance_epoch(row: &Value) -> Option<String> {
    let line = row.get("line").filter(|v| truthy(v))?;
    let id = row.get("id").filter(|v| truthy(v))?;
    let text = format!("instance:epoch:{}:{}:remains", crate::js::js_string(line), crate::js::js_string(id));
    Some(dfo_events::raid::util::sha256_hex(&text)[..INSTANCE_EPOCH_HEX].to_string())
}

/// `questMountsHere({ online, builtSize })`.
pub fn quest_mounts_here(online: bool, built_size: Option<&str>) -> bool {
    !online || built_size == Some("full")
}

/// `questDungeonWhole({ online, instanceOk, questHere })`.
pub fn quest_dungeon_whole(online: bool, instance_ok: bool, quest_here: bool) -> bool {
    online && !instance_ok && quest_here
}

/// `startPublicShut({ startLair, questHere, relaid })`.
pub fn start_public_shut(start_lair: bool, quest_here: bool, relaid: bool) -> bool {
    start_lair && quest_here && relaid
}

/// A party member's instance the door may offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partner {
    pub acct: String,
    pub name: String,
    pub owner: String,
    pub epoch: String,
}

/// `partnerInstances(members, base, ownerOf, stood)`: each instance at `base` a member stands in (then the one the
/// relay last joined me to), whose owner is in the party; one row a room.
pub fn partner_instances(
    members: &[Value],
    base: Option<&str>,
    owner_of: impl Fn(&str) -> Option<String>,
    stood: Option<Instance>,
) -> Vec<Partner> {
    let mut out: Vec<Partner> = Vec::new();
    let Some(base) = base.filter(|b| !b.is_empty()) else { return out };
    let mut rooms: Vec<Option<Instance>> = members
        .iter()
        .map(|m| {
            let p = m.get("p").filter(|p| truthy(p));
            if p.is_some() && m.get("online") != Some(&Value::Bool(false)) {
                instance_of(p.and_then(|p| p.get("ins")))
            } else {
                None
            }
        })
        .collect();
    rooms.push(stood);
    for r in rooms.into_iter().flatten() {
        if r.base != base || out.iter().any(|o| o.owner == r.owner && o.epoch == r.epoch) {
            continue;
        }
        let owner = members
            .iter()
            .find(|o| o.get("acct").and_then(Value::as_str).is_some_and(|a| owner_of(a).as_deref() == Some(&r.owner)));
        if let Some(o) = owner {
            out.push(Partner {
                acct: o.get("acct").and_then(Value::as_str).unwrap_or_default().into(),
                name: o.get("name").and_then(Value::as_str).unwrap_or_default().into(),
                owner: r.owner,
                epoch: r.epoch,
            });
        }
    }
    out
}

/// What the door knows (`instanceOffer`'s argument).
#[derive(Clone, Debug, Default)]
pub struct OfferAsk {
    pub online: bool,
    pub instance_ok: bool,
    pub is_hold: bool,
    pub quest_here: bool,
    pub relaid: bool,
    pub partners: Vec<Partner>,
    /// The guild castle's `{ owner, epoch }`, each kept only when truthy.
    pub castle: Option<(String, String)>,
    pub start_lair: bool,
}

/// `instanceOffer(...)`: the door's rows as the JS writes them, or None for no popup.
pub fn instance_offer(a: &OfferAsk) -> Option<Vec<Value>> {
    if !a.online || !a.instance_ok {
        return None;
    }
    let mut rows = Vec::new();
    let public_last = a.quest_here && a.relaid;
    let no_public = a.is_hold || start_public_shut(a.start_lair, a.quest_here, a.relaid);
    if !no_public && !public_last {
        rows.push(json!({ "kind": "public" }));
    }
    if let Some((owner, epoch)) = a.castle.as_ref().filter(|(o, e)| !o.is_empty() && !e.is_empty()) {
        rows.push(json!({ "kind": "castle", "owner": owner, "epoch": epoch }));
    }
    let mine = a.quest_here || a.is_hold;
    let last_public = !no_public && public_last;
    let room = INSTANCE_ROWS_MAX as i64 - rows.len() as i64 - i64::from(mine) - i64::from(last_public);
    for p in a.partners.iter().take(room.max(0) as usize) {
        rows.push(json!({ "kind": "join", "name": p.name, "acct": p.acct, "owner": p.owner, "epoch": p.epoch }));
    }
    if mine {
        rows.push(json!({ "kind": "mine" }));
    }
    if last_public {
        rows.push(json!({ "kind": "public" }));
    }
    (rows.len() > usize::from(!a.is_hold)).then_some(rows)
}
