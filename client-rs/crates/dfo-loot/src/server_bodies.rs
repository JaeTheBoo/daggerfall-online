//! What a foe's body may hold while a realm character plays (`src/systems/loot/serverBodies.js`): the list the game
//! server rolled for it, and its quest's own pieces. The client never rolls a body's list in the server's place.

use dfo_items::Item;

/// `isQuestPiece(it)`: a piece its quest minted or gave its foe to carry.
pub fn is_quest_piece(it: &Item) -> bool {
    it.get("questItem") == Some(&serde_json::Value::Bool(true))
        || it.get("questClone") == Some(&serde_json::Value::Bool(true))
        || it.str("questKey").is_some()
}

/// `unservedBody(entity)`: a foe the game server holds fell with no list of the server's. Where the server holds the
/// room's foes (`server_holds_foes_here`) and a realm character plays (`act_through_home`), its body keeps its quest's
/// pieces and nothing else. Answers whether the body was read; the caller marks it (`_gsUnserved`) so it says why it
/// is empty when first opened.
pub fn unserved_body(items: &mut Vec<Item>, act_through_home: bool, server_holds_foes_here: bool) -> bool {
    if !act_through_home || !server_holds_foes_here {
        return false;
    }
    items.retain(is_quest_piece);
    true
}
