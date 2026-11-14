// What a foe's body may hold while a realm character plays: the list the game server rolled for it, and the pieces
// its quest put on it, which the character's home proves by the quest's own key. The page never rolls a list in the
// server's place, so a body the server rolled nothing for holds none of the page's roll.
import { actThroughHome } from '../realmActs.js';
import { serverHoldsFoesHere } from '../ledDoor.js';

/** Whether a piece on a body is its quest's own: one the quest minted, or gave its foe to carry
 *  (systems/quest/item.js, systems/quest/foe.js getClonedItemQueue). */
export const isQuestPiece = (/** @type {any} */ it) => !!it && (it.questItem === true || it.questClone === true || typeof it.questKey === 'string');

/**
 * A foe of a kind the game server holds fell with no list of the server's: it died before the server answered its
 * ask, or while the server could not be reached. Where the server holds foes in the room the player stands in and
 * a realm character plays, its body keeps its quest's pieces and nothing else. Answers whether the body was read.
 * @param {any} entity
 */
export function unservedBody(entity) {
  if (!entity || !actThroughHome() || !serverHoldsFoesHere()) return false;
  entity.items = (entity.items ?? []).filter(isQuestPiece);
  // the body says why it is empty the first time it is opened (scenes/corpseMarker.js)
  entity._gsUnserved = true;
  return true;
}
