// What a blow of mine on a body the relay runs (him, a crystal, one of his host) carries out, when the game server rolls
// it (net/bossBlowLaw.js: the court's welcome says `bb`). The server rolls the blow whole, its to-hit too, so a swing or
// a shaft that reached a body goes out even when it missed here, or the server's to-hit would come on top of this
// machine's. A swing names its way, its hand and its technique (net/gsSwingTerms.js), as a swing at a held foe does. A
// spell goes out named: its place and key in my book, the piece an item's cast came from, or a round of the lasting
// harm my casts laid on that body; one it cannot name goes out not at all. Under the page's own numbers nothing
// changes: a blow under one point is none.
import { bookSpellName, usedPart } from '../../net/gsWire.js';
import { hitHand } from '../../net/gsHand.js';
import { gsSwingTerms, gsShaftTerms } from '../../net/gsSwingTerms.js';
import { struckShaft } from '../../combat/arrowFlight.js';
import { setBossPotionListener } from '../../combat/pvpPotions.js';
import { HIT_KINDS } from '../../net/gate/gateBrain.js';
import { playerDoor } from '../../systems/playerDoor.js';
import { strikesFromSmoke } from '../../systems/specialGems/zones.js';

/** Each fight's word of who rolls my blows, by the fight (the court, the Hour). @type {Map<string, () => boolean>} */
const servedBy = new Map();
/** The words as a list, so the ask in a frame makes nothing. @type {Array<() => boolean>} */
let servedFns = [];
/** @type {{ sp: [number, number] } | { it: any } | { rd: 1 } | null} */
let named = null;
/** The piece each item's release came from, by its token, as the server names it (gsWire.js usedPart). @type {WeakMap<object, any>} */
const itemCasts = new WeakMap();

/** Fight `key`'s word of who rolls my blows, asked as each blow goes; none (`fn` null) takes it away, only `was` when
 *  given, so a set taken down after its successor stood leaves the successor's word. @param {(() => boolean) | null} fn
 *  @param {string} [key] @param {(() => boolean) | null} [was] */
export function setBossServed(fn, key = 'gate', was = null) {
  if (typeof fn === 'function') servedBy.set(key, fn);
  else if (!was || servedBy.get(key) === was) servedBy.delete(key);
  servedFns = [...servedBy.values()];
}
/** Whether the game server rolls my blows in the fight I stand in now (one fight at a time says so). */
export const bossServed = () => {
  for (let i = 0; i < servedFns.length; i++) if (servedFns[i]()) return true;
  return false;
};

/** The page's save asked soon (systems/online/onlineCheckpoint.js createSaveSoon). @type {(() => unknown) | null} */
let saveSoon = null;
/**
 * `soon` saves my record when I drink a magicka bottle where the game server rolls my blows: its pool is counted from
 * the record its home holds, and a bottle that record no longer holds is credited there (game-server bossBlows.js).
 * Answers `soon`. @template T @param {T} soon
 */
export function bossSaves(soon) {
  const changed = /** @type {any} */ (soon)?.changed;
  saveSoon = typeof changed === 'function' ? changed : null;
  return soon;
}
setBossPotionListener((kinds) => {
  if (kinds.includes('magicka') && bossServed()) saveSoon?.();
});

/**
 * An item's release `token` came from `item` in `items` (my pack), casting `spell`: its claims on a body name the
 * piece. @param {any} token @param {any[]} items @param {any} item @param {any} spell
 */
export function bossItemCast(token, items, item, spell) {
  const it = token && typeof token === 'object' ? usedPart(items, item, spell) : null;
  if (it) itemCasts.set(token, it);
}

/** Runs `fn` with `name` the claim's name. @template T @param {any} name @param {() => T} fn @returns {T} */
function naming(name, fn) {
  const was = named;
  named = name;
  try {
    return fn();
  } finally {
    named = was;
  }
}

/**
 * Runs `fn` with spell `sp` named: the piece its release `token` came from, else its place in my book (else the first
 * with its key). The claim `fn` sends carries it. @template T @param {any} sp @param {any[] | null | undefined} book
 * @param {() => T} fn @param {any} [token] @returns {T}
 */
export function namingSpell(sp, book, fn, token = null) {
  const it = token && typeof token === 'object' ? itemCasts.get(token) : null;
  const k = it ? null : bookSpellName(sp, book);
  return naming(it ? { it } : k ? { sp: k } : null, fn);
}
/** Runs `fn` with its claim named a round of the lasting harm my casts laid on the body. @template T @param {() => T} fn @returns {T} */
export const asRound = (fn) => naming({ rd: 1 }, fn);

/**
 * A blow's claim `hit` (`{ d, r, ... }`) with the terms of the swing `weapon` (my PlayerWeapon) struck it with (`how`),
 * where the game server rolls it; as it is for a shaft or a spell, or under the page's own numbers.
 * @template {{ r: number }} T @param {T} hit @param {any} weapon @returns {T & { how?: any }}
 */
export const bossSwing = (hit, weapon) => (hit.r === HIT_KINDS.Melee && bossServed() ? { ...hit, how: bossHow(weapon) } : hit);

/** The word of a blow struck from my own smoke, one from behind on any body; none outside it. @returns {{ sm?: 1 }} */
const smokeTerm = () => (strikesFromSmoke(playerDoor()?.player?.()) ? { sm: 1 } : {});

/**
 * The terms of the swing `weapon` (my PlayerWeapon) strikes with now, and the piece in its hand (gsHand.js hitHand),
 * so the game server rolls the blow with the piece I hold where the record's pack holds it. @param {any} weapon
 * @returns {{ sw?: number, oh?: 1, tc?: string, tu?: number, sm?: 1, hw?: [number, number], hu?: string, hb?: 1 }}
 */
export function bossHow(weapon) {
  const h = hitHand(weapon?.strikingWeapon ?? null);
  const hand = h.bh === 1 ? { hb: /** @type {1} */ (1) } : h.w ? { hw: h.w, ...(h.u ? { hu: h.u } : {}) } : {};
  return { ...gsSwingTerms(weapon), ...smokeTerm(), ...hand };
}

/**
 * Where the game server rolls my blows, one that reached `body` for nothing here (`dealt` under one) goes out as
 * nothing through its door `land(body, 0, r)`, for the server to roll. @param {number} dealt
 * @param {(body: any, d: number, r: number) => any} land @param {any} body @param {number} r
 */
export function servedMiss(dealt, land, body, r) {
  if (bossServed() && !(dealt > 0)) land(body, 0, r);
}

/**
 * What a claim of `dmg` of kind `r` adds to its frame, or null when it goes out not at all; `how` a swing's terms.
 * @param {number} r @param {number} dmg @param {any} [how]
 * @returns {{ sp?: [number, number], it?: any, rd?: 1, sw?: number, oh?: 1, tc?: string, tu?: number, sm?: 1, hw?: [number, number], hu?: string, hb?: 1 } | null}
 */
export function blowTerms(r, dmg, how = null) {
  if (!bossServed()) return dmg >= 1 ? {} : null;
  // a shaft's claim goes as its shaft meets the body: the technique it was loosed by is that shaft's
  if (r === HIT_KINDS.Shaft) return { ...gsShaftTerms(struckShaft()?.technique), ...smokeTerm() };
  if (r !== HIT_KINDS.Spell) return r === HIT_KINDS.Melee && how ? { ...how } : {};
  return named ? { ...named } : null;
}
