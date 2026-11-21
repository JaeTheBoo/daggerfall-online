//! A room's strays back to their owner (src/systems/decor/decorPack.js returnUnstood): each of the room's own things
//! its restored pieces no longer stand, and every good it keeps for no piece it serves, handed to the pack's door and
//! said once. dfo-rulesc `systems::decor::pack` holds the pick and the line; dfo-rulesd `systems::decor::pack` the
//! pack's take and give. The room's pool (src/scenes/decor/decorRoom.js) comes in through [`StrayRoom`].

use dfo_rulesc::systems::decor::pack::{unstood_back_line, unstood_ids};
use serde_json::Value;

/// What returnUnstood asks of the room.
pub trait StrayRoom {
    /// `ownIds`: the owner's things the room's record keeps, in its order (None where the room has no such door).
    fn own_ids(&self) -> Option<Vec<String>>;
    /// `takeOwn`: the thing kept under `id`, taken out of the room (None where it holds none).
    fn take_own(&mut self, id: &str) -> Option<Value>;
    /// `takeUnserved`: the goods kept under no piece the room stands (None where the room has no such door).
    fn take_unserved(&mut self, pieces: &[Value]) -> Option<Vec<Value>>;
}

/// returnUnstood: what came back, each handed to `give`, and the line said through `say` when any did.
pub fn return_unstood(
    room: &mut dyn StrayRoom,
    pieces: &[Value],
    mut give: impl FnMut(&Value),
    say: Option<&mut dyn FnMut(String)>,
) -> Vec<Value> {
    let ids = room.own_ids().unwrap_or_default();
    let mut back: Vec<Value> = unstood_ids(&ids, pieces).into_iter().filter_map(|id| room.take_own(id)).collect();
    back.extend(room.take_unserved(pieces).unwrap_or_default());
    for it in &back {
        give(it);
    }
    if let (false, Some(say)) = (back.is_empty(), say) {
        say(unstood_back_line(&back));
    }
    back
}
