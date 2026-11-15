// @ts-check
// A Create Item's piece, picked where the server holds it: the cast landed on the game server, which counts one piece
// owed, and the pick is told to it as a deed (seatDeeds.js `ci`). The character's home mints the piece and tells it as
// a change that adds it (server/src/homeServedPieces.js); the page lays it and says it. Where no game server runs the
// room, or the home holds no rules, the page mints the piece itself as it always did.
import { grantCreatedItem } from './createItem.js';
import { deedServed, tellDeed } from './deedDoor.js';
import { servedCasts } from './servedCasts.js';
import { homeLaysServed } from './soulHome.js';
import { hudText } from './notify.js';

/** Whether a pick now is the server's: its cast went to a game server and the home lays what it makes. */
export const conjureServed = () => homeLaysServed() && deedServed() && !!servedCasts();

/**
 * Row `i` of the picker picked: told to the game server where it holds the cast, and answered null; else the piece the
 * page minted (createItem.js grantCreatedItem). @param {any} entity @param {number} i @param {any} [opts]
 */
export function conjurePicked(entity, i, opts = {}) {
  if (!conjureServed()) return grantCreatedItem(entity, i, opts);
  tellDeed({ k: 'ci', x: i });
  return null;
}

/** The line a conjured piece is said with. @param {any} made */
export const conjuredLine = (made) => `${made.name}${made.stackCount > 1 ? ` (${made.stackCount})` : ''} conjured.`;

/** The home's word on a piece it conjured, said once the change laid it in `entity`'s pack. @param {any} f @param {any} entity */
export function conjureTold(f, entity) {
  if (f?.w !== 'conj' || typeof f.u !== 'string') return false;
  const made = (entity?.items ?? []).find((/** @type {any} */ it) => it?.uid === f.u);
  if (made) hudText(conjuredLine(made));
  return !!made;
}
