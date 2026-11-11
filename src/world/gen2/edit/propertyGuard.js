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

/** The building id a protected record names: its own, or its legacy town, key and layout's. @param {Protected} property */
export const protectedBuilding = (property) => property.building ?? (property.mapId !== undefined && property.key !== undefined ? legacyBuildingId(property.mapId, property.key, property.layout ?? 'classic') : null);

/** A document's operations as the world stands them: its visible layers', in order. None for no document (the bake as
 *  it ships). @param {?EditDoc} doc @returns {Op[]} */
const standing = (doc) => (doc?.layers ?? []).filter((layer) => layer.visible).flatMap((layer) => layer.ops);
/** The operations of `a` that `b` does not hold, each copy counted. @param {Op[]} a @param {Op[]} b */
function without(a, b) {
  const left = new Map();
  for (const edit of b) left.set(canonicalJson(edit), (left.get(canonicalJson(edit)) ?? 0) + 1);
  return a.filter((edit) => {
    const k = canonicalJson(edit), n = left.get(k) ?? 0;
    if (n > 0) left.set(k, n - 1);
    return n === 0;
  });
}

/**
 * The conflicts between a change - from the live document `from` (null: the bake as it ships) to `to` - and the
 * protected records. An operation a layer shown or hidden adds or takes away counts as one the change makes.
 * `retired`: the building ids that stand before the change and not after it (retiredBy). Answers `{ record, op?, why }`.
 * @param {?EditDoc} from @param {EditDoc} to @param {Protected[]} records @param {{ retired?: string[] }} [options]
 */
export function propertyConflicts(from, to, records, options = {}) {
  const out = [], retired = new Set(options.retired ?? []), before = standing(from), after = standing(to);
  const added = without(after, before), takenAway = without(before, after);
  for (const rec of records) {
    if (!PROTECTED_KINDS.includes(rec.kind)) { out.push({ record: rec, why: `unknown record kind ${rec.kind}` }); continue; }
    const id = protectedBuilding(rec), who = `${rec.kind} of ${rec.owner}`;
    if (id && retired.has(id)) out.push({ record: rec, why: `${who} is in ${id}, which the change retires` });
    // its building removed or moved, or a move taken away (the building returned)
    const names = (/** @type {Op} */ edit) => edit.kind === 'building' && !!id && edit.id === id;
    const moves = [...added.filter(names).map((edit) => [edit, edit.remove ? 'removed' : 'moved']), ...takenAway.filter((edit) => names(edit) && !edit.remove).map((edit) => [edit, 'returned'])];
    for (const [edit, act] of moves) out.push({ record: rec, op: edit, why: `${who}: ${id} is ${act}` });
    const at = rec.at;
    if (!at) continue;
    // the ground over its point: a building's records are judged by their building, so a town drawn again round it is not
    const over = (/** @type {Op} */ edit) => movesGround(edit, !!id) && reaches(edit, at);
    const was = before.filter(over), now = after.filter(over), laid = without(now, was), gone = without(was, now);
    /** @type {[Op, string][]} */
    const ground = [...laid.map((edit) => /** @type {[Op, string]} */ ([edit, 'laid'])), ...gone.map((edit) => /** @type {[Op, string]} */ ([edit, 'removed']))];
    const moved = laid.length || gone.length ? -1 : was.findIndex((edit, i) => canonicalJson(edit) !== canonicalJson(now[i]));
    if (moved >= 0) ground.push([was[moved], 'reordered']);   // the same edits, laid in another order
    for (const [edit, act] of ground) out.push({ record: rec, op: edit, why: `${who} stands where a ${edit.kind} is ${act}` });
  }
  return out;
}
/** Does an operation move the ground under it: a brush, a river or a road, and a town's own ground for a record that names
 *  no building? @param {Op} edit @param {boolean} named */
const movesGround = (edit, named) => edit.kind !== 'building' && (OP_STAGE[edit.kind] === 'erosion' || edit.kind === 'road' || (edit.kind === 'settlement' && !named));
/** Does an operation's own shape reach a point (a brush's circle, a road's line, a settlement's ground)? @param {Op} edit @param {{ x: number, y: number }} at */
function reaches(edit, at) {
  const box = opRect(edit);
  if (!(at.x >= box.x - GUARD_PX && at.x <= box.x + box.w + GUARD_PX && at.y >= box.y - GUARD_PX && at.y <= box.y + box.h + GUARD_PX)) return false;
  if (edit.x !== undefined && edit.r !== undefined) return Math.sqrt((at.x - edit.x) * (at.x - edit.x) + (at.y - /** @type {number} */ (edit.y)) * (at.y - /** @type {number} */ (edit.y))) * 819.2 <= edit.r + GUARD_PX * 819.2;
  return true;
}

/** The building ids a change takes away: those standing in the towns before it and in none after it (a town hidden or
 *  taken away, a district drawn again, a building removed). @param {{ buildings: { id: string }[] }[]} before
 *  @param {{ buildings: { id: string }[] }[]} after */
export function retiredBy(before, after) {
  const stands = new Set(after.flatMap((town) => town.buildings.map((b) => b.id)));
  return [...new Set(before.flatMap((town) => town.buildings.map((b) => b.id)))].filter((id) => !stands.has(id));
}
