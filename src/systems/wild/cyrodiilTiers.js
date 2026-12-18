// @ts-check
// CYRODIIL'S FOUR TIERS - the Borderlands, the Wilds, the Heartlands and the Heart - by a pixel's depth from the
// province's edge (cyrodiilZone.js's mask). A tier's foes stand by the tier's share (a quarter more at the edge, twice
// in the Heart, wildZone.js WILD_RING_LOOT): the open sea's four times on health and half the sea's on blows, in packs
// four times as many. Its loot is its share richer. No player may attack another here. The elite halls
// (wildDungeons.js) and the Greater Giants (wildGiants.js) stand by tier, and a fast journey into a tier costs its fee,
// one every ten minutes. Online alone: offline Cyrodiil is a province like the others. Not a DFU member.
import { t } from '../textManager.js';
import { CYRODIIL_FOE_DAMAGE_MULT, WILD_FOE_HEALTH_MULT, WILD_RINGS, wildRingLoot } from './wildZone.js';
import { wildInside, wildRingAt } from './wildMask.js';

/** A tier's name (1 the Borderlands .. 4 the Heart; anything else the Heart's). */
export function cyrodiilTierName(ring) {
  switch (Math.max(1, Math.min(WILD_RINGS, ring | 0 || WILD_RINGS))) {
    case 1:
      return t('cyrodiil.tier.borderlands', 'The Borderlands');
    case 2:
      return t('cyrodiil.tier.wilds', 'The Wilds');
    case 3:
      return t('cyrodiil.tier.heartlands', 'The Heartlands');
    default:
      return t('cyrodiil.tier.heart', 'The Heart');
  }
}
/** A tier's share over the usual, in whole percent: 25 at the edge to 100 in the Heart. */
export const cyrodiilTierPercent = (ring) => Math.round((wildRingLoot(ring) - 1) * 100);
/**
 * How many times its health a tier's foe has, against the same foe outside the tiers: four times its tier's share.
 * @param {number} ring 1 the Borderlands to 4 the Heart.
 * @returns {number} 5 at the Borderlands, 6, 7, and 8 in the Heart.
 */
export const cyrodiilFoeHealthTimes = (ring) => Math.round(WILD_FOE_HEALTH_MULT * wildRingLoot(ring));
/**
 * How many times as hard a tier's foe hits, against the same foe outside the tiers: twice its tier's share.
 * @param {number} ring 1 the Borderlands to 4 the Heart.
 * @returns {number} 2.5 at the Borderlands, 3, 3.5, and 4 in the Heart.
 */
export const cyrodiilFoeBlowTimes = (ring) => CYRODIIL_FOE_DAMAGE_MULT * wildRingLoot(ring);

/** A fast journey that lands in a tier costs its fee: 2,500 gold at the edge to 15,000 in the Heart. */
export const CYRODIIL_TRAVEL_FEES = Object.freeze([2500, 5000, 10000, 15000]);
export const cyrodiilTravelFee = (ring) =>
  CYRODIIL_TRAVEL_FEES[Math.max(1, Math.min(WILD_RINGS, ring | 0 || 1)) - 1];
/** One fast journey into the tiers each this long. */
export const CYRODIIL_TRAVEL_WAIT_MS = 10 * 60_000;

/**
 * A FAST JOURNEY's law - from where the traveller stands to map pixel `to` (`{ x, y }`), with the tiers' `mask` (null
 * offline: no tiers), the last journey into the tiers at `lastAt` (ms, or null), `now`, and the gold the traveller can
 * pay. A journey that lands outside Cyrodiil is free. One that lands in it waits out CYRODIIL_TRAVEL_WAIT_MS from the last
 * and costs the fee of the tier it lands in, so no journey hops a tier for nothing. Answers `{ ok: true, fee }`, or
 * `{ ok: false, text }`.
 * @param {{ to: { x: number, y: number } | null, mask: any, now?: number, lastAt?: number | null, gold?: number }} journey
 */
export function cyrodiilJourney({ to, mask, now = Date.now(), lastAt = null, gold = 0 }) {
  if (!mask || !to || !wildInside(mask, to.x, to.y)) return { ok: true, fee: 0 };
  const wait = Number.isFinite(lastAt) ? CYRODIIL_TRAVEL_WAIT_MS - (now - /** @type {number} */ (lastAt)) : 0;
  if (wait > 0) return { ok: false, text: CYRODIIL_TIER_TEXT.travelWait(Math.ceil(wait / 60_000)) };
  const ring = wildRingAt(to.x, to.y, mask);
  const fee = cyrodiilTravelFee(ring);
  if (!(gold >= fee)) return { ok: false, text: CYRODIIL_TIER_TEXT.travelPoor(fee, ring) };
  return { ok: true, fee };
}

const money = (/** @type {number} */ gold) => Number(gold).toLocaleString('en-US');

/** The tiers' words, read when they are said (in the language of the moment). */
export const CYRODIIL_TIER_TEXT = Object.freeze({
  /** A tier's line: its name, its foes' health and blows over the usual, and how much richer its loot. */
  tier: (/** @type {number} */ ring) =>
    t(
      'cyrodiil.tier.line',
      '{tier}: foes have {health} times their usual health and hit {blows, number} times as hard, for {pct}% more loot.',
      {
        tier: cyrodiilTierName(ring),
        health: cyrodiilFoeHealthTimes(ring),
        blows: cyrodiilFoeBlowTimes(ring),
        pct: cyrodiilTierPercent(ring),
      },
    ),
  enter: (/** @type {number} */ ring) =>
    `${t('cyrodiil.tier.enter', 'You enter the tiers of Cyrodiil.')} ${CYRODIIL_TIER_TEXT.tier(ring)}`,
  leave: () => t('cyrodiil.tier.leave', 'You leave the tiers of Cyrodiil.'),
  /** Crossed into another tier, deeper or back out. */
  cross: (/** @type {number} */ ring, /** @type {boolean} */ deeper) =>
    deeper
      ? t('cyrodiil.tier.deeper', 'Deeper. {line}', { line: CYRODIIL_TIER_TEXT.tier(ring) })
      : t('cyrodiil.tier.outward', 'Back out. {line}', { line: CYRODIIL_TIER_TEXT.tier(ring) }),
  /** The HUD's tile: the tier and its loot. */
  chip: (/** @type {number} */ ring) =>
    t('cyrodiil.tier.chip', 'Cyrodiil - {tier}, +{pct}% loot', {
      tier: cyrodiilTierName(ring),
      pct: cyrodiilTierPercent(ring),
    }),
  /** The HUD tile's card: the tier, what it does to foes and loot, and that no player may attack another here. */
  tipCard: (/** @type {number} */ ring, /** @type {string | null} */ foot) => ({
    title: t('cyrodiil.tier.tipTitle', 'Cyrodiil'),
    meta: t('cyrodiil.tier.tipMeta', 'Tiers'),
    lines: [
      CYRODIIL_TIER_TEXT.tier(ring),
      t('cyrodiil.tier.tipPeace', 'Foes and loot grow by tier toward the Heart. No player can attack you here.'),
    ],
    foot: foot ? t('cyrodiil.tier.tipFoot', 'Tier {foot}', { foot }) : null,
  }),
  travelWait: (/** @type {number} */ minutes) =>
    t(
      'cyrodiil.travel.wait',
      'You can make one fast journey into Cyrodiil every ten minutes. You can go again in {n, plural, one {# minute} other {# minutes}}.',
      { n: minutes },
    ),
  travelPoor: (/** @type {number} */ fee, /** @type {number} */ ring) =>
    t('cyrodiil.travel.poor', 'A journey to {tier} costs {gold} gold.', {
      tier: cyrodiilTierName(ring),
      gold: money(fee),
    }),
  travelPaid: (/** @type {number} */ fee) =>
    t('cyrodiil.travel.paid', 'You pay {gold} gold for the Imperial road.', { gold: money(fee) }),
  sealed: () => t('cyrodiil.hall.sealed', 'The way in is sealed. Only the halls marked on the map are open today.'),
  hallName: (/** @type {number} */ x, /** @type {number} */ y) =>
    t('cyrodiil.hall.name', 'Elite hall ({x},{y})', { x: String(x), y: String(y) }),
  alreadyThere: () => t('cyrodiil.hall.alreadyThere', 'You are already there.'),
  arrived: () => t('cyrodiil.hall.arrived', 'You have arrived.'),
  /** A Greater Giant fell: the box's three rows, and the chat's line. */
  giantFellRows: (/** @type {number} */ ring) => [
    t('cyrodiil.giant.fell', 'A Greater Giant has fallen!'),
    t('cyrodiil.giant.trembles', '{tier} trembles as it hits the ground.', { tier: cyrodiilTierName(ring) }),
    t('cyrodiil.giant.rises', 'It will rise again in half an hour.'),
  ],
  giantFellLine: (/** @type {number} */ ring) =>
    t('cyrodiil.giant.fellIn', 'A Greater Giant has fallen in {tier}.', { tier: cyrodiilTierName(ring) }),
  giantCall: () => t('cyrodiil.giant.call', 'The Greater Giant bellows, and the giants of Cyrodiil answer its call!'),
});
