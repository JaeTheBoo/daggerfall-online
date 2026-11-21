//! What the page does with damage it resolved on a foe the game server holds (src/scenes/gsToldHost.js): the causes a
//! pool's door names for its next landing (`toldFall`, `toldQuestKill`, `toldCharge`, `toldPower`, `toldCause`) and
//! `createGsTold`'s `tell`, with every branch the page has: a mate's blow (nothing), a rider's charge, a power's own
//! blow, the player's own shaft or spell (nothing), an own companion's swing or shaft (`ally`, built by dfo-rulesg
//! `gs_foe_casts::ally_frame`, the same frame gsFoeCasts.js sends), a fall with where the foe came down (`led`) and
//! a quest's kill. dfo-app `hosts::gs::told` is the dungeon pool's narrower wiring of the same rule.

use std::collections::HashMap;

use dfo_rulesg::gs_foe_casts::{ally_frame, own_companion, Companion, HeldFoe};
use dfo_wire::gs::pure::{told_why, How};
use dfo_wire::gs::up::Up;
use dfo_wire::gs::GS_TOLD_WHY;
use serde_json::{json, Value};

/// The cause a pool's door names for its next landing on a foe, where the door's own words cannot say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A pool's ApplyFallDamage: the server checks it by the drop it saw.
    Fall,
    /// A quest setting its own foe's health to nothing (questFoeHost.js).
    Quest,
    /// A rider's charge into the foe (rrRidingHost.js chargeFoe): the server rolls it.
    Charge,
    /// A power's own blow of the player's (systems/playerDoor.js hurtFoe).
    Power,
}

/// The causes named per foe (the JS's WeakMap, keyed here by the foe's identity on the page).
#[derive(Clone, Debug, Default)]
pub struct Causes(HashMap<u64, Cause>);

impl Causes {
    /// `toldFall`, `toldQuestKill`, `toldCharge`, `toldPower`: names `cause` for the pool's next landing on `foe`.
    pub fn name(&mut self, foe: u64, cause: Cause) {
        self.0.insert(foe, cause);
    }
    /// `toldCause(f)`: the cause named for the foe's landing now, taken once.
    pub fn take(&mut self, foe: u64) -> Option<Cause> {
        self.0.remove(&foe)
    }
}

/// A held foe as `tell` reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToldFoe {
    /// `_gs`: the server's number for it.
    pub gs: u64,
    /// `inRoom(f.ai.feet)`: where it stands in the room's frame, `None` where it has no feet or they are out of the room.
    pub at: Option<[f64; 3]>,
    /// `ai.yaw`, 0 where it has none.
    pub yaw: f64,
}

/// What went up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Ally,
    Charge,
    Hit,
}

/// `tell(f, kind, dmg, striker, how, cause)`: damage `dmg` this page resolved on held foe `f`, with its door's `kind`,
/// its striker (`None` for none; a striker that is no companion has `companion` false), its word of the blow and the
/// cause its pool named. `asked` is `asked(striker, f)`: the companion's blow was asked of the server as it came due.
/// `send` puts a frame on the socket and answers whether it went.
#[allow(clippy::too_many_arguments)]
pub fn tell(
    f: &ToldFoe,
    kind: &str,
    dmg: f64,
    striker: Option<&Companion>,
    how: Option<How>,
    cause: Option<Cause>,
    asked: bool,
    send: &mut dyn FnMut(Value) -> bool,
) -> Option<Told> {
    let how = how.unwrap_or_default();
    // a mate's blow is sent by the mate's own seat; this one only came here through the relay
    if how.peer {
        return None;
    }
    if cause == Some(Cause::Charge) {
        return send(json!({ "t": "charge", "i": f.gs })).then_some(Told::Charge);
    }
    let why = if cause == Some(Cause::Power) { Some("other") } else { told_why(kind, how, striker.is_some()) };
    // the player's own shaft and spell are the server's to roll from its `shot` and its `cast`
    let wy = GS_TOLD_WHY.iter().position(|w| Some(*w) == why)?;
    if own_companion(striker) && (kind == "melee" || kind == "arrow") && !how.round {
        // a blow asked of the server as it came due has gone up already: this is only the page's own roll of it
        if asked {
            return None;
        }
        let foe = HeldFoe { gs: f.gs, dead: false, held: true, gs_own: false };
        let frame = ally_frame(striker?, &foe, kind == "arrow", None)?;
        return send(serde_json::to_value(Up::Ally(frame)).ok()?).then_some(Told::Ally);
    }
    // a fall is judged by the drop the server saw, so where the foe came down goes up before it
    if let (Some(Cause::Fall), Some([x, y, z])) = (cause, f.at) {
        send(json!({ "t": "led", "f": [[f.gs, x, y, z, f.yaw]] }));
    }
    let mut frame = json!({ "t": "hit", "i": f.gs, "xs": 1, "kind": if kind == "arrow" { "arrow" } else { "spell" },
                            "dmg": dmg, "wy": wy });
    match cause {
        Some(Cause::Fall) => frame["fl"] = json!(1),
        Some(Cause::Quest) => frame["qk"] = json!(1),
        _ => {}
    }
    send(frame).then_some(Told::Hit)
}
