// @ts-check
// The piece in a player's hand as the game server's frames name it: a swing's (gsWire.js readGsHit), a shot's bow and a
// technique's (gemWire.js). A leaf, for the pages that say it and the server that reads it.

/** The highest weapon template a frame names. */
export const HAND_TEMPLATE_MAX = 1000;
/** The highest material a frame names. */
export const HAND_MATERIAL_MAX = 15;
/** A valuable piece's id (itemLaw.js ITEM_UID_RE). */
export const HAND_ID = /^[0-9a-f]{16}$/;

/** Whether a value is a whole number from 0 to `most`. @param {unknown} value @param {number} most */
const isUpTo = (value, most) =>
  Number.isSafeInteger(value) && /** @type {number} */ (value) >= 0 && /** @type {number} */ (value) <= most;

/**
 * @typedef {{ w: [number, number], u?: string } | { bare: true }} GsHand
 * The piece a melee swing struck with, as the page holds it at the blow: `w` its `[template, material]` and `u` its
 * id where it has one, or `bh` 1 for the bare hand (a fist, the wraps, the beast's claws). The server rolls the blow
 * with that piece where the record's pack holds it (game-server/src/seatHand.js).
 */

/** A hit's hand part: undefined where it names none, null where it is malformed. @param {any} frame
 *  @returns {GsHand|null|undefined} */
export function readHitHand(frame) {
  if (frame.w == null && frame.u == null && frame.bh == null) return undefined;
  if (frame.bh != null) return frame.bh === 1 && frame.w == null && frame.u == null ? { bare: true } : null;
  const [template, material] = Array.isArray(frame.w) && frame.w.length === 2 ? frame.w : [null, null];
  if (!isUpTo(template, HAND_TEMPLATE_MAX) || !isUpTo(material, HAND_MATERIAL_MAX)) return null;
  if (frame.u == null) return { w: [template, material] };
  return typeof frame.u === 'string' && HAND_ID.test(frame.u) ? { w: [template, material], u: frame.u } : null;
}

/** A frame's hand part for the piece `blade` that struck (readHitHand): none for a piece the wire cannot name, which
 *  the server then rolls on the record's own hand. @param {any} blade
 *  @returns {{ bh: 1 } | { w: [number, number], u?: string } | {}} */
export function hitHand(blade) {
  if (!blade) return { bh: 1 };
  const { templateIndex, material, uid } = blade;
  if (!isUpTo(templateIndex, HAND_TEMPLATE_MAX) || !isUpTo(material ?? 0, HAND_MATERIAL_MAX)) return {};
  return { w: [templateIndex, material ?? 0], ...(typeof uid === 'string' && HAND_ID.test(uid) ? { u: uid } : {}) };
}
