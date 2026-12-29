// @ts-check
// The open world's packs as they come to stand (systems/packGrowth.js): a group's own members, the party's extra foes
// (systems/party/partyScale.js), and then the ones its growth adds, never past the pool's own bound. Online the relay's
// grant of a grown pack rolls its marks (net/grantLaw.js); with no grants the pack rolls them itself, once for all of
// it, by the same rule. The host draws the places and stands the foes. Not a DFU member.
import { SOLITARY_TYPES } from '../characters/mobile/mobileFactions.js';
import { GRANT_ELITE_MIN_RENOWN, grantElite, grantMarks } from '../net/grantLaw.js';
import { eliteRenownOpen } from '../systems/eliteFoes.js';
import { grownCount, grownMembers, packPay, packPayOf, packSize, wearPackShare } from '../systems/packGrowth.js';
import { ownPackLevel } from '../systems/packLevel.js';
import { partyGroupMembers } from '../systems/party/partyScale.js';
import { tierRing } from '../systems/wild/wildZone.js';

/**
 * A pack while its foes are stood, all of them in one turn: `own` of the `size` counted so far were there before it
 * grew, and `marks` are what it rolled with no grant.
 * @typedef {{ own: number, size: number, marks: { e: number, c: number[] } | null }} Pack
 */
/** One foe's place in its pack: whether the pack's growth `added` it, and its number once it stands.
 *  @typedef {{ pack: Pack, added: boolean, index: number }} PackPlace */

/** @param {Pack} pack @param {boolean} added @returns {PackPlace} */
const placeIn = (pack, added) => ({ pack, added, index: -1 });
/** @returns {Pack} */
const newPack = () => ({ own: 0, size: 0, marks: null });

/** Counts a foe into its pack as it comes to stand. @param {PackPlace | null | undefined} place */
export function joinPack(place) {
  if (!place) return;
  place.index = place.pack.size++;
  if (!place.added) place.pack.own++;
}

/** Whether a pack stands larger than it would have, with one of its own foes among it. @param {Pack | null | undefined} pack */
export const packGrew = (pack) => !!pack && pack.own > 0 && pack.own < pack.size;

/**
 * Marks a foe with what it pays of its own rewards: a grown pack's share, by the relay's grant where that says it, else by
 * its place in its pack. A foe of any other pack keeps the share it has, which is the whole of them if it was given none.
 * @param {{ packPay?: number }} entity @param {{ n: number, b?: number } | null | undefined} grant
 * @param {PackPlace | null} [place]
 */
export function wearPackPay(entity, grant, place = null) {
  if (grant?.b) wearPackShare(entity, { packPay: packPay(grant.b, grant.n) });
  else if (place && packGrew(place.pack)) wearPackShare(entity, { packPay: packPay(place.pack.own, place.pack.size) });
}

/** A foe's share of its rewards as its save keeps it: a field only where the share is less than whole.
 *  @param {{ packPay?: number }} entity */
export const savedPackPay = ({ packPay: pay }) => (packPayOf(pay) < 1 ? { packPay: pay } : {});

/**
 * The marks of a foe of a grown pack that stands on no grant's, or null for any other, which rolls its own.
 * @param {PackPlace | null | undefined} place @param {() => number} [rolls]
 * @returns {{ elite: boolean, champion: number | null } | null}
 */
export function ownPackMarks(place, rolls = Math.random) {
  if (!place || !packGrew(place.pack)) return null;
  const { pack, index } = place;
  const renown = eliteRenownOpen() ? GRANT_ELITE_MIN_RENOWN : 0;
  pack.marks ??= grantMarks(Math.floor(rolls() * 2 ** 32), pack.size, renown, pack.own);
  return { elite: grantElite(pack.marks, index), champion: pack.marks.c[index] >= 0 ? pack.marks.c[index] : null };
}

/** The level the packs a player meets outdoors grow by: none grow on a tiered ground (Cyrodiil and the open sea), whose
 *  packs are four times as many already. The arguments are ownPackLevel's.
 *  @param {any} player @param {Parameters<typeof ownPackLevel>[1]} [social] */
export const wildPackLevel = (player, social) => (tierRing() > 0 ? 0 : ownPackLevel(player, social));

/**
 * The packs of one host.
 * @param {{ partySize: () => number, level: () => number, cap: () => number, rolls?: () => number }} host `partySize` how
 *   many players meet a group, `level` the level its growth is read at (systems/packLevel.js), `cap` the pool's bound
 */
export function createWildPacks({ partySize, level, cap, rolls = Math.random }) {
  /** Each group's one growth roll: it is asked for its size before it stands. @type {WeakMap<object, number>} */
  const growthRolls = new WeakMap();
  /** @param {number[]} types */
  function rollOf(types) {
    if (!growthRolls.has(types)) growthRolls.set(types, rolls());
    return Number(growthRolls.get(types));
  }
  /** Every member's kind and whether the growth added it, the group's own and the party's extra first.
   *  @param {number[]} types */
  function membersOf(types) {
    const own = partyGroupMembers(types, partySize());
    const added = grownMembers(types, level(), rollOf(types)).slice(types.length);
    return [
      ...own.map((mobileType) => ({ mobileType, added: false })),
      ...added.map((mobileType) => ({ mobileType, added: true })),
    ].slice(0, cap());
  }

  return {
    /** How many of a group will stand. @param {number[]} types */
    sizeOf: (types) => membersOf(types).length,

    /**
     * A group to stand: each member's kind and its place in the pack, and how far round the group's anchor they stand,
     * wider for a pack that grew. A `fixed` group is its caller's own count.
     * @param {{ mobileTypes: number[], spacing: number, fixed?: boolean }} group
     * @returns {{ members: { mobileType: number, place: PackPlace | null }[], spacing: number }}
     */
    standing({ mobileTypes, spacing, fixed = false }) {
      if (fixed) return { members: mobileTypes.map((mobileType) => ({ mobileType, place: null })), spacing };
      const pack = newPack();
      const members = membersOf(mobileTypes);
      const own = members.filter((member) => !member.added).length || 1;
      return {
        members: members.map(({ mobileType, added }) => ({ mobileType, place: placeIn(pack, added) })),
        spacing: spacing * Math.sqrt(members.length / own),
      };
    },

    /**
     * The places of a wanderer and what comes with it: `count` of its kind, `extra` of them the party's own extra foes,
     * which do not grow. A solitary kind is always alone.
     * @param {number} mobileType @param {number} count @param {number} extra
     * @returns {PackPlace[]}
     */
    wanderers(mobileType, count, extra) {
      const pack = newPack();
      const alone = /** @type {Set<number>} */ (SOLITARY_TYPES).has(mobileType);
      const growing = Math.max(1, count - extra);
      const added = alone ? 0 : grownCount(growing, level(), rolls()) - growing;
      return Array.from({ length: count + added }, (_, index) => placeIn(pack, index >= count));
    },
  };
}

/** The most encounter foes a pool keeps where its bound for packs that did not grow is `most`, at pack level `level`.
 *  @param {number} most @param {number} level */
export const grownPoolCap = (most, level) => Math.ceil(most * packSize(level));
