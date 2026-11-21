//! A realm refusal in the Online door's words (`src/systems/realmSaves.js` `realmRefusalText`): the words this side
//! names itself, and the account service's own through its table (dfo-net `account_refusal_text`).

use dfo_net::account::account_refusal_text;

/// `realmRefusalText(error)`. The two `t()` lines are their English defaults.
pub fn realm_refusal_text(error: &str) -> &'static str {
    match error {
        "signed-out" => "Sign in, or continue as a guest, to play online.",
        "no-data" => "That online character was never saved. If you brought it in, press Bring online on it again or undo it. If you made it online, delete it and make it again.",
        "left" => "You left the realm.",
        "held" => "A trade or purchase is being settled. The save will follow.",
        "too-large" => "This character's save is too big for the realm. The realm keeps the last save it accepted.",
        "customs-load-once" => "Load this character once offline, then it can be brought online.",
        "test-room" => "A Test Room character plays offline only.",
        "private" => "You are on a private server. To bring an online character, use Copy to offline on it first, then load the copy. Your online character stays as it is.",
        "no-room" => "This device has no room for another save. Delete one, then copy again.",
        "unknown" => "The realm did not answer about a trade in progress. Join again to see how it ended.",
        "home" => "The realm now saves this character on its server. The game opens it again there, with your last save.",
        _ => account_refusal_text(error),
    }
}
