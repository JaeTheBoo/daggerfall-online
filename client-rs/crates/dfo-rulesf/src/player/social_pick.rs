//! Picking another player to talk to (`src/player/socialPick.js`): `SOCIAL_REACH`, `openPeers`, `PEER_KEY_PREFIX`,
//! `peerIdOfKey`, `peerRayPick` and `peerRelationText`. `pickPeerInFront` is dfo-society `party_ping_caption`.

use serde_json::Value;

use dfo_actors::player::race::MOBILE_NPC_ACTIVATION_DISTANCE;

/// `SOCIAL_REACH`: a peer is picked as far as a townsperson is.
pub const SOCIAL_REACH: f64 = MOBILE_NPC_ACTIVATION_DISTANCE;
/// `PEER_KEY_PREFIX`: the pick key of a peer.
pub const PEER_KEY_PREFIX: &str = "peer:";
/// src/net/social.js `WHY_IN_PARTY`: the invite refused because the peer is already in the party.
pub const WHY_IN_PARTY: &str = "in your party";

/// JS truthiness of a field (missing is false).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `openPeers(peers, isMate)`: the peers a pick may land on. A peer in a closed view (`cv`) only if they are a mate.
pub fn open_peers<'a>(peers: &'a [Value], is_mate: &dyn Fn(&Value) -> bool) -> Vec<&'a Value> {
    peers.iter().filter(|p| truthy(Some(p)) && (!truthy(p.get("cv")) || is_mate(&p["id"]))).collect()
}

/// `peerIdOfKey(key)`: the peer's id in a pick key, or None.
pub fn peer_id_of_key(key: &str) -> Option<&str> {
    key.strip_prefix(PEER_KEY_PREFIX).filter(|id| !id.is_empty())
}

/// What `peerRayPick` answers: the pick key, the distance and the reach.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerPick {
    /// `peer:<id>`.
    pub key: String,
    /// How far the peer stands.
    pub distance: f64,
    /// The pick's reach.
    pub reach: f64,
}

/// `peerRayPick(hit, reach)`: a ray hit on a peer as the pick reads it, or None.
pub fn peer_ray_pick(peer_id: Option<&str>, distance: f64, reach: f64) -> Option<PeerPick> {
    let id = peer_id.filter(|id| !id.is_empty())?;
    distance.is_finite().then(|| PeerPick { key: format!("{PEER_KEY_PREFIX}{id}"), distance, reach })
}

/// `peerRelationText(acts)`: "In your party", "Friend", or None.
pub fn peer_relation_text(why_not_invite: Option<&str>, relation: Option<&str>) -> Option<&'static str> {
    if why_not_invite == Some(WHY_IN_PARTY) {
        Some("In your party")
    } else if relation == Some("friend") {
        Some("Friend")
    } else {
        None
    }
}
