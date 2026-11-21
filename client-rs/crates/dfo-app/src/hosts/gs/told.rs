//! What the page does with damage it resolved on a foe the game server holds (src/scenes/gsToldHost.js `tell`). The
//! page's copy took none of it (hosts::dungeon::led `kept`); the number goes up as told, with why (`wy`) and the proof
//! the server checks it by: a fall (`fl`). The player's own shaft or spell is the server's to roll and sends nothing.

use serde_json::Value;

use crate::hosts::dungeon::led::Told;

/// The frames a told blow sends (dfo_rulesy::gs_told::tell, every branch the page has: a mate's blow sends nothing, a
/// rider's charge, a power's own blow, an own companion's swing or shaft as `ally`, a fall with its `led` first, a
/// quest's kill), none where the server rolls it itself.
// shortcut: the dungeon pool carries no feet or facing on its Told row yet, so a fall's `led` waits for them.
pub fn tell(t: &Told) -> Vec<Value> {
    let foe = dfo_rulesy::gs_told::ToldFoe { gs: t.n.max(0) as u64, at: t.at, yaw: t.yaw };
    let mut sent = Vec::new();
    let mut send = |f: Value| {
        sent.push(f);
        true
    };
    dfo_rulesy::gs_told::tell(&foe, &t.kind, t.taken, t.striker.as_ref(), t.how, t.cause, t.asked, &mut send);
    sent
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_melee_number_goes_up_as_other_and_a_shaft_is_the_servers() {
        let how = Some(dfo_wire::gs::pure::How { from_player: true, ..Default::default() });
        let melee = Told { n: 3, kind: "melee".into(), taken: 5.0, how, ..Told::default() };
        assert_eq!(tell(&melee), vec![json!({ "t": "hit", "i": 3, "xs": 1, "kind": "spell", "dmg": 5.0, "wy": 4 })]);
        assert!(tell(&Told { n: 3, kind: "arrow".into(), taken: 5.0, how, ..Told::default() }).is_empty());
        let fall = Told { kind: "fall".into(), taken: 2.0, at: Some([1.0, 0.0, 2.0]), ..melee.clone() };
        let fall = Told { cause: Some(dfo_rulesy::gs_told::Cause::Fall), how: None, ..fall };
        let sent = tell(&fall);
        assert_eq!(sent[0]["t"], "led", "where the foe came down goes up first");
        assert_eq!(sent[1]["fl"], 1);
    }
}
