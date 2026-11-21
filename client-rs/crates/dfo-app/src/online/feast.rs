//! A feast shared (src/scenes/professionsHost.js `setFeastShare` over src/systems/cookItems.js `shareFeastWith`): a
//! party dish eaten, its spell goes to each party mate at the table through the ally cast's frame (allyCast.js
//! `allyCastFrame`, a beneficial spell at the dish's level, laid on by the mate's own client), and the names it went to
//! are said.
//! shortcut: no dish is eaten online yet; the dish's use calls `share` once cookItems.js `dishUse` is ported.

use dfo_net::intent::NetWorld;
use dfo_net::relay::RelaySession;
use serde_json::{json, Value};

/// recipeLaw.js `DISH_LEVEL`: the level a dish's spell is cast at.
pub const DISH_LEVEL: f64 = 30.0;

/// The mates the feast `spell` went to, by name: each party peer the relay sees, sent the ally cast's frame.
// shortcut: the relay's posed peers stand for the ones in sight (host.peersNear); the room's halo is not read.
pub fn share(relay: Option<&mut RelaySession>, w: &NetWorld, spell: &Value, now: f64) -> Vec<String> {
    let Some(r) = relay else { return Vec::new() };
    let peers: Vec<(String, Option<String>)> = r
        .peers
        .values()
        .filter(|p| !p.pose.is_null())
        .map(|p| (p.id.clone(), p.name.as_str().map(str::to_string)))
        .collect();
    let ids: Vec<String> = peers.iter().map(|p| p.0.clone()).collect();
    let party = &w.social.picture;
    dfo_sysa::cook_items::share_feast_with(
        &ids,
        |id| party.is_party_peer(id),
        |id| {
            let frame = dfo_rulesf::systems::ally_cast::ally_cast_frame(spell, &json!(DISH_LEVEL), &json!(id));
            r.send_directed("cast", &frame, now)
        },
        |id| peers.iter().find(|p| p.0 == id).and_then(|p| p.1.clone()),
    )
}

/// cookItems.js `dishUse`'s feast line: the names the feast was shared with, said, or nothing.
pub fn shared_line(names: &[String]) -> Option<String> {
    dfo_sysa::cook_items::feast_shared_line(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_relay_the_feast_goes_to_no_one() {
        let w = NetWorld::default();
        assert!(share(None, &w, &json!({ "name": "Feast" }), 0.0).is_empty());
        assert_eq!(shared_line(&[]), None);
        assert_eq!(shared_line(&["Ada".into(), "Bo".into()]).as_deref(), Some("The feast is shared with Ada and Bo."));
    }
}
