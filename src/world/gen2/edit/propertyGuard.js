// @ts-check
// WG2 PROTECTED PROPERTY: before a change is published, every record a player holds against the world - a home and its
// decor, rooms, containers and yard, a rental, a recall anchor, a quest's destination - is checked against what the
// change does, from the live publication to the one it makes. Ground laid or taken away over one's point, a building
// it names removed or moved, a building that stood and stands no more: each is a conflict, and publication is refused
// until a designer resolves it (an explicit move with its own mapping and rollback). Nothing is ever deleted silently.
import { opRect, OP_STAGE } from './editLayers.js';
import { legacyBuildingId } from '../settle/buildingRecord.js';
import { canonicalJson } from '../../../formats/worldData/worldDataJson.js';

export const PROTECTED_KINDS = Object.freeze(['home', 'decor', 'room', 'container', 'yard', 'rental', 'recall', 'quest']);
/** How far round a protected point a ground edit reaches it, world pixels (a home's yard and its approach). */
export const GUARD_PX = 0.15;

/** @typedef {{ kind: string, owner: string, at?: { x: number, y: number }, building?: string, mapId?: number, key?: number, layout?: string }} Protected */
/** @typedef {import('./editLayers.js').EditDoc} EditDoc */
/** @typedef {import('./editLayers.js').Op} Op */

/** The building id a protected record names: its own, or its legacy town, key and layout's. @param {Protected} p */
export const protectedBuilding = (p) => p.building ?? (p.mapId !== undefined && p.key !== undefined ? legacyBuildingId(p.mapId, p.key, p.layout ?? 'classic') : null);

/** A document's operations as the world stands them: its visible layers', in order. None for no document (the bake as
 *  it ships). @param {?EditDoc} doc @returns {Op[]} */
const standing = (doc) => (doc?.layers ?? []).filter((layer) => layer.visible).flatMap((layer) => layer.ops);
/** The operations of `a` that `b` does not hold, each copy counted. @param {Op[]} a @param {Op[]} b */
function without(a, b) {
  const left = new Map();
  for (const op of b) left.set(canonicalJson(op), (left.get(canonicalJson(op)) ?? 0) + 1);
  return a.filter((op) => {
    const k = canonicalJson(op), n = left.get(k) ?? 0;
    if (n > 0) left.set(k, n - 1);
    return n === 0;
  });
}

/**
 * The conflicts between a change - from the live document `from` (null: the bake as it ships) to `to` - and the
 * protected records. An operation a layer shown or hidden adds or takes away counts as one the change makes.
 * `retired`: the building ids that stand before the change and not after it (retiredBy). Answers `{ record, op?, why }`.
 * @param {?EditDoc} from @param {EditDoc} to @param {Protected[]} records @param {{ retired?: string[] }} [o]
 */
export function propertyConflicts(from, to, records, o = {}) {
  const out = [], retired = new Set(o.retired ?? []), before = standing(from), after = standing(to);
  const added = without(after, before), takenAway = without(before, after);
  for (const rec of records) {
    if (!PROTECTED_KINDS.includes(rec.kind)) { out.push({ record: rec, why: `unknown record kind ${rec.kind}` }); continue; }
    const id = protectedBuilding(rec), who = `${rec.kind} of ${rec.owner}`;
    if (id && retired.has(id)) out.push({ record: rec, why: `${who} is in ${id}, which the change retires` });
    for (const op of added) if (op.kind === 'building' && id && op.id === id) out.push({ record: rec, op, why: `${who}: ${id} is ${op.remove ? 'removed' : 'moved'}` });
    for (const op of takenAway) if (op.kind === 'building' && id && op.id === id && !op.remove) out.push({ record: rec, op, why: `${who}: ${id} is moved back` });
    const at = rec.at;
    if (!at) continue;
    // the ground over its point: a building's records are judged by their building, so a town drawn again round it is not
    const over = (/** @type {Op} */ op) => movesGround(op, !!id) && reaches(op, at);
    const was = before.filter(over), now = after.filter(over), laid = without(now, was), gone = without(was, now);
    for (const op of laid) out.push({ record: rec, op, why: `${who} stands under a ${op.kind}` });
    for (const op of gone) out.push({ record: rec, op, why: `${who} stands where a ${op.kind} is taken away` });
    if (!laid.length && !gone.length && was.some((op, i) => canonicalJson(op) !== canonicalJson(now[i]))) out.push({ record: rec, why: `${who} stands under edits laid in another order` });
  }
  return out;
}
/** Does an operation move the ground under it: a brush, a river or a road, and a town's own ground for a record that names
 *  no building? @param {Op} op @param {boolean} named */
const movesGround = (op, named) => op.kind !== 'building' && (OP_STAGE[op.kind] === 'erosion' || op.kind === 'road' || (op.kind === 'settlement' && !named));
/** Does an operation's own shape reach a point (a brush's circle, a road's line, a settlement's ground)? @param {Op} op @param {{ x: number, y: number }} at */
function reaches(op, at) {
  const r = opRect(op);
  if (!(at.x >= r.x - GUARD_PX && at.x <= r.x + r.w + GUARD_PX && at.y >= r.y - GUARD_PX && at.y <= r.y + r.h + GUARD_PX)) return false;
  if (op.x !== undefined && op.r !== undefined) return Math.sqrt((at.x - op.x) * (at.x - op.x) + (at.y - /** @type {number} */ (op.y)) * (at.y - /** @type {number} */ (op.y))) * 819.2 <= op.r + GUARD_PX * 819.2;
  return true;
}

/** The building ids a change takes away: those standing in the towns before it and in none after it (a town hidden or
 *  taken away, a district drawn again, a building removed). @param {{ buildings: { id: string }[] }[]} before
 *  @param {{ buildings: { id: string }[] }[]} after */
export function retiredBy(before, after) {
  const stands = new Set(after.flatMap((town) => town.buildings.map((b) => b.id)));
  return [...new Set(before.flatMap((town) => town.buildings.map((b) => b.id)))].filter((id) => !stands.has(id));
}
