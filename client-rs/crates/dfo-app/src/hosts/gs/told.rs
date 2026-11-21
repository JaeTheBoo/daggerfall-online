//! What the page does with damage it resolved on a foe the game server holds (src/scenes/gsToldHost.js `tell`). The
//! page's copy took none of it (hosts::dungeon::led `kept`); the number goes up as told, with why (`wy`) and the proof
//! the server checks it by: a fall (`fl`). The player's own shaft or spell is the server's to roll and sends nothing.

use dfo_wire::gs::pure::{told_why, How};
use dfo_wire::gs::GS_TOLD_WHY;
use serde_json::{json, Value};

use crate::hosts::dungeon::led::Told;

/// The `hit` frame a told blow sends, or None where the server rolls it itself.
// shortcut: the dungeon pool's Told row has no striker or `how`, so a fall is the world's and any other blow the
// player's own; a fall's `led` position waits for the pool to carry it.
// seam: a companion's blow goes up as an `ally` frame by dfo_rulesg::gs_foe_casts (ownCompanion and the ally law),
// which the logic thread ports; branch on the striker here once the Told row carries it and that module lands.
pub fn tell(t: &Told) -> Option<Value> {
    let fall = t.kind == "fall";
    let why = told_why(&t.kind, How { from_player: !fall, ..How::default() }, false)?;
    let wy = GS_TOLD_WHY.iter().position(|w| *w == why)?;
    let kind = if t.kind == "arrow" { "arrow" } else { "spell" };
    let mut f = json!({ "t": "hit", "i": t.n, "xs": 1, "kind": kind, "dmg": t.taken, "wy": wy });
    if fall {
        f["fl"] = json!(1);
    }
    Some(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_melee_number_goes_up_as_other_and_a_shaft_is_the_servers() {
        let melee = Told { n: 3, kind: "melee".into(), taken: 5.0 };
        assert_eq!(tell(&melee), Some(json!({ "t": "hit", "i": 3, "xs": 1, "kind": "spell", "dmg": 5.0, "wy": 4 })));
        assert_eq!(tell(&Told { n: 3, kind: "arrow".into(), taken: 5.0 }), None);
    }
}
