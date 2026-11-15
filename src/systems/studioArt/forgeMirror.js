// @ts-check
// A MIRRORED VIEW OF A RIGHT-HANDED LOOK. The forge draws five views and the game mirrors three of them for the other
// side, so a mirrored picture shows a left-handed body: the sword's sheath at the right hip. Where the look holds
// nothing and each worn piece off the body's middle has a twin at the other hip (`<layer>_l`, layers.py `hip_r`), a
// mirrored view is composed from its twin record, each such piece swapped for its twin first, so the mirror lays it
// back at its own hip. A record with something in hand, or a piece with no twin (the quiver, a weapon on the back),
// keeps the plain mirror: a left-handed body is right in itself, where half of one is not.
import LOOKS from './forgeLooks.json' with { type: 'json' };

/** The views the game draws mirrored for the other side (forgeMoves.js forgeView, eotbBillboard.js MIRRORED). */
export const MIRRORED_VIEWS = Object.freeze([1, 2, 3]);
/** A worn piece hung at one hip, which a mirror moves to the other: its twin hangs at the other hip. */
const HIP = /^(sheath|scabbard)_(sword|dagger|pistolet)(_|$)/;
/** A worn piece off the body's middle with no twin: the quiver at the right hip, a weapon slung across the back. */
const ONE_SIDE = /^(quiver$|sheath_(greatsword|axe|staff|bow|thunderlock)|scabbard_greatsword)/;
/** What a hand holds in a look that a mirror moves to the other hand. */
const IN_HAND = Object.freeze(['weapon', 'off', 'bow', 'staff', 'gun', 'shield']);
/** A layer drawn in a fist: the torch and the cast's light. */
const HELD_LAYER = /^(torch_l|spark)$/;

/** A hip piece's twin at the other hip (`<layer>_l` and back), or null for a piece with none. @param {string} layer */
export const hipTwin = (layer) => (HIP.test(layer) ? (layer.endsWith('_l') ? layer.slice(0, -2) : `${layer}_l`) : null);

/**
 * `look` as a mirrored view of `anim` composes it: each hip piece swapped for its twin, its dye with it. Null where the
 * mirror needs no twin (no hip piece) or cannot have one: something in hand, a piece off the middle with no twin, or a
 * twin the body does not draw in `anim`. @param {any} look @param {string} anim @param {any} [looks]
 */
export function mirroredLook(look, anim, looks = LOOKS) {
  if (!look || IN_HAND.some((key) => look[key])) return null;
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const gear = /** @type {string[]} */ (look.gear ?? []);
  const stacked = gear.filter((layer) => drawn[layer]?.includes(anim));   // what the look draws in this move
  if (stacked.some((layer) => HELD_LAYER.test(layer) || ONE_SIDE.test(layer))) return null;
  const hips = stacked.filter((layer) => hipTwin(layer));
  if (!hips.length || hips.some((layer) => !drawn[/** @type {string} */ (hipTwin(layer))]?.includes(anim))) return null;
  const dyes = { ...(look.dyes ?? {}) };
  for (const layer of hips) {
    const twin = /** @type {string} */ (hipTwin(layer));
    delete dyes[layer];
    if (look.dyes?.[layer] != null) dyes[twin] = look.dyes[layer];
  }
  return { ...look, gear: gear.map((layer) => hipTwin(layer) ?? layer), dyes };
}

/**
 * A person's look with a twin record beside each worn record seen from a mirrored view whose mirror needs one
 * (`mirror: true`, last of its own records, so the others keep theirs). `stacked(look, rec)` the look a record is drawn
 * in (forgeLayers.js lookAs, before its mirror). @param {any} look @param {(look: any, rec: any) => any} stacked
 * @param {any} [looks]
 */
export function withMirrorTwins(look, stacked, looks = LOOKS) {
  if (!look?.own?.length) return look;
  const twins = look.own.filter((/** @type {any} */ rec) => rec.worn === 'sheath' && !rec.mirror && MIRRORED_VIEWS.includes(rec.view) &&
    mirroredLook(stacked(look, rec), rec.anim, looks))
    .map((/** @type {any} */ rec) => ({ ...rec, mirror: true }));
  return twins.length ? { ...look, own: [...look.own, ...twins] } : look;
}

/** The record a mirrored view of own record `record` is drawn from: its twin, else itself. @param {any} look
 *  @param {number} record */
export function mirrorTwinOf(look, record) {
  const rec = look?.own?.[record];
  if (!rec || rec.mirror) return record;
  const twin = look.own.findIndex((/** @type {any} */ other) => other.mirror && other.anim === rec.anim && other.view === rec.view &&
    (other.as ?? null) === (rec.as ?? null) && other.worn === rec.worn && (other.record ?? null) === (rec.record ?? null));
  return twin < 0 ? record : twin;
}
