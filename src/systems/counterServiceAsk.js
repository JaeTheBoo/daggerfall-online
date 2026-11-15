// @ts-check
// A counter's paid repair or identification, asked of the realm where the home holds every skill: the trade window's
// confirmed lot goes as `repair` or `identify` acts (systems/tradeActs.js), and the window's own deal runs as each
// act's page half on its yes, so the gold is the home's change and the Mercantile use the home's. A lot past what one
// act names goes in parts, each with its share of the price by its own cost under the counter's law.
import { doAct, actThroughHome } from './realmActs.js';
import { skillsAllHeld } from '../net/realm/saveOwners.js';
import { SERVICE_PIECES_MOST } from '../net/realm/actKinds.js';
import { PIECE_UID_RE } from '../net/realm/pieceBookShape.js';
import { SERVICE_ACTS } from './tradeActs.js';
import { tradeCost, itemIsIdentified } from './tradeModes.js';
import { isBeingRepaired } from './repairService.js';
import { t } from './textManager.js';

const unnamedText = () => t('realm.service.unnamed', 'The realm does not hold one of those pieces yet. Try again in a moment.');

/** Is the trade window's mode a service the realm judges now? @param {string} mode */
export const serviceServed = (mode) => Object.hasOwn(SERVICE_ACTS, mode) && actThroughHome() && skillsAllHeld();

/** A lot's pieces the service works on: a repair's damaged ones not left at a shop, an identification's unknown ones. */
const openOf = (/** @type {string} */ mode, /** @type {any[]} */ lot) => lot.filter((it) => (mode === 'Repair' ? !isBeingRepaired(it) : !itemIsIdentified(it)));

/**
 * The lot's open pieces in parts of at most SERVICE_PIECES_MOST, each with its share of `price` by its own cost under
 * the counter's law (`ctx` the window's price context), the last taking what is left.
 * @param {string} mode @param {any[]} lot @param {number} price @param {any} ctx
 */
export function serviceParts(mode, lot, price, ctx) {
  const open = openOf(mode, lot);
  const parts = [];
  for (let i = 0; i < open.length; i += SERVICE_PIECES_MOST) parts.push(open.slice(i, i + SERVICE_PIECES_MOST));
  const costs = parts.map((p) => tradeCost(mode, p, ctx).cost);
  const whole = costs.reduce((a, b) => a + b, 0);
  let left = price;
  return parts.map((p, i) => {
    const g = i === parts.length - 1 ? left : whole > 0 ? Math.floor((price * costs[i]) / whole) : 0;
    left -= g;
    return { lot: p, g };
  });
}

/**
 * The confirmed lot asked as acts, one part after another. `commit(lot, g)` is the window's deal for a part, run on its
 * yes; the first part's carries the jobs already left at the shop, whose queue it stretches. Answers `{ ok, text }`,
 * the first refusal's.
 * @param {any} entity @param {string} mode @param {any[]} lot @param {number} price @param {any} ctx
 * @param {(lot: any[], g: number) => unknown} commit
 */
export async function askService(entity, mode, lot, price, ctx, commit) {
  const open = openOf(mode, lot);
  if (!open.length || !open.every((it) => typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid))) return { ok: false, text: unnamedText() };
  const booked = lot.filter((it) => !open.includes(it));
  const parts = serviceParts(mode, lot, price, ctx);
  for (const [i, part] of parts.entries()) {
    const a = { u: part.lot.map((it) => it.uid), g: part.g, ...(i ? { x: 1 } : {}) };
    const out = await doAct(entity, SERVICE_ACTS[/** @type {keyof typeof SERVICE_ACTS} */ (mode)], a, { half: () => commit([...(i ? [] : booked), ...part.lot], part.g) });
    if (!out.ok) return out;
  }
  return { ok: true, text: '' };
}
