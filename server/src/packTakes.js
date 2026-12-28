// @ts-check
// Goods put into the Stores that the account service never counted (looted, traded), witnessed by the character's home.
// A put-in's stamp is new in the page's save, and the goods must be gone from it: the home counts what its own save
// held against what the page's save holds now, keeps the count on the held clock (`tk`) and signs it for the page with
// each answer while the stamp stands. Units witnessed so leave the piece book's count of goods gone with no word, so
// none is put in the Stores and handed to another character as well.
import { bagTakesSaved } from '../../src/net/bagLaw.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { countOf, stackKeyOf, stacks } from '../../src/net/realm/pieceBook.js';
import { takeVoucher, takesKeptOf } from '../../src/net/takeVoucher.js';
import { isEnchanted } from '../../src/systems/inventory.js';
import { possessedItemLists } from '../../src/systems/item/possessedItems.js';
import { materialTemplatesOf } from '../../src/systems/professions/materialTemplates.js';

/** @typedef {import('../../src/net/takeVoucher.js').TakeKept} TakeKept */
/** @typedef {{ id: string, material: string, qty: number }} FreshTake a put-in the home's own save does not hold yet */
/** @typedef {{ units: number, kinds: Set<string>, pieces: Set<string> }} MaterialHeld one material in a save: its units,
 *  the kinds of stack they stand in, and the ids of its single pieces */
/** @typedef {{ fresh: FreshTake[], byTemplate: Map<number, string>, held: Map<string, number>, before: Map<string, MaterialHeld>, unproved: Map<string, number> }} TakesOpen
 *  the new put-ins of a page's save, what the home held of their materials before it, and how much of that unproved */

/** The materials of `takes` by each template their items may have. @param {FreshTake[]} takes */
function materialsByTemplate(takes) {
  /** @type {Map<number, string>} */
  const byTemplate = new Map();
  for (const { material } of takes)
    for (const template of materialTemplatesOf(material)) byTemplate.set(template, material);
  return byTemplate;
}

/** What `save` holds of each material of `byTemplate`, in every list the character has. A quest's item and an
 *  enchanted one are no material. @param {any} save @param {Map<number, string>} byTemplate */
function materialsHeld(save, byTemplate) {
  /** @type {Map<string, MaterialHeld>} */
  const held = new Map();
  for (const item of possessedItemLists(save, { crossed: true }).flat()) {
    const material = byTemplate.get(item?.templateIndex);
    if (material === undefined || item.questItem || isEnchanted(item)) continue;
    const entry = held.get(material) ?? { units: 0, kinds: new Set(), pieces: new Set() };
    entry.units += countOf(item);
    if (stacks(item)) entry.kinds.add(stackKeyOf(item));
    else if (typeof item.uid === 'string') entry.pieces.add(item.uid);
    held.set(material, entry);
  }
  return held;
}

/** The units of `counts` under the kinds of `entry`. @param {Record<string, number> | undefined} counts @param {MaterialHeld} entry */
const unitsUnder = (counts, entry) => [...entry.kinds].reduce((units, kind) => units + (counts?.[kind] ?? 0), 0);

/**
 * The units the home holds the character to have of one material: its save's and the arrivals it accepted since, less
 * what the character put down for others. @param {MaterialHeld} entry @param {any} book the piece book before the settle
 */
function unitsOwned(entry, book) {
  const handed = new Set([
    ...(book?.gv ?? []),
    ...(book?.of ?? []).map((/** @type {[string, string]} */ [uid]) => uid),
  ]);
  const piecesHanded = [...entry.pieces].filter((uid) => handed.has(uid)).length;
  return entry.units + unitsUnder(book?.sk, entry) - unitsUnder(book?.on, entry) - piecesHanded;
}

/**
 * The put-ins new in the page's save, with what the home held before it, or null for none. Read before the save is
 * settled (pieceBook.js packSettled), while the piece book still says what was put down.
 * @param {any} paged the page's save @param {() => any} heldSaveNow reads the home's own, asked only where the page's
 * marks a put-in @param {any} book the piece book, or null @returns {TakesOpen | null}
 */
export function takesOpened(paged, heldSaveNow, book) {
  const stamps = Object.entries(bagTakesSaved(paged?.bagTakes));
  if (!stamps.length) return null;
  const heldSave = heldSaveNow();
  const known = bagTakesSaved(heldSave?.bagTakes);
  const fresh = stamps
    .filter(([id]) => !Object.hasOwn(known, id))
    .map(([id, { material, qty }]) => ({ id, material, qty }));
  if (!fresh.length) return null;
  const byTemplate = materialsByTemplate(fresh);
  const before = materialsHeld(heldSave, byTemplate);
  const held = new Map([...before].map(([material, entry]) => [material, unitsOwned(entry, book)]));
  const unproved = new Map([...before].map(([material, entry]) => [material, unitsUnproved(book, entry)]));
  return { fresh, byTemplate, held, before, unproved };
}

/**
 * What each new put-in took out of the pack, once the page's save is settled: never more than it names, and a unit
 * counts for one put-in only.
 * @param {TakesOpen} open @param {any} settled the page's save as the home keeps it @returns {TakeKept[]}
 */
export function takesCounted({ fresh, byTemplate, held }, settled) {
  const after = materialsHeld(settled, byTemplate);
  const left = new Map([...held].map(([material, units]) => [material, units - (after.get(material)?.units ?? 0)]));
  /** @type {TakeKept[]} */
  const takes = [];
  for (const { id, material, qty } of fresh) {
    const units = Math.min(qty, Math.max(0, left.get(material) ?? 0));
    if (!units) continue;
    left.set(material, /** @type {number} */ (left.get(material)) - units);
    takes.push({ i: id, m: material, u: units });
  }
  return takes;
}

/** `counts` with up to `units` taken off the kinds of `entry`, and how many are still to take.
 *  @param {Record<string, number> | undefined} counts @param {MaterialHeld} entry @param {number} units */
function unitsOff(counts, entry, units) {
  const left = { ...(counts ?? {}) };
  let due = units;
  for (const kind of entry.kinds) {
    const off = Math.min(due, left[kind] ?? 0);
    left[kind] = (left[kind] ?? 0) - off;
    due -= off;
  }
  return { left, due };
}

/**
 * The piece book after `takes`: the units that went to the Stores no longer count as gone with no word, nor as room
 * for more to arrive, so they cannot be handed to another character. @param {any} book @param {TakesOpen} open @param {TakeKept[]} takes
 */
export function bookAfterTakes(book, { before }, takes) {
  const after = { ...(book ?? {}) };
  for (const { m: material, u: units } of takes) {
    const entry = before.get(material);
    if (!entry) continue;
    const gone = unitsOff(after.uk, entry, units);
    const room = unitsOff(after.sk, entry, gone.due);
    after.uk = gone.left;
    after.sk = room.left;
    let pieces = room.due;
    after.aw = (after.aw ?? []).filter(
      (/** @type {[string, string]} */ [uid]) => !(entry.pieces.has(uid) && pieces-- > 0),
    );
  }
  return after;
}

/**
 * The held clock `clock` with the put-ins the kept save still marks: those it kept before, and `takes`. A put-in the
 * page marks no more was answered, and its count is let go.
 * @param {unknown} clock @param {any} settled the save kept @param {TakeKept[]} takes
 */
export function clockWithTakes(clock, settled, takes) {
  const stamps = bagTakesSaved(settled?.bagTakes);
  const { tk = [], ...held } = heldOf(clock) ?? newHeld();
  const standing = takesKeptOf([...tk, ...takes]).filter((take) => stamps[take.i]?.material === take.m);
  return standing.length ? { ...held, tk: standing } : held;
}

/** The units of `entry` the home took in on the page's word alone, as `book` marks them (pieceBook.js `un`, `uc`).
 *  @param {any} book @param {MaterialHeld} entry */
function unitsUnproved(book, entry) {
  const marked = new Set(book?.un ?? []);
  return unitsUnder(book?.uc, entry) + [...entry.pieces].filter((uid) => marked.has(uid)).length;
}

/**
 * How many units of each put-in were marked unproved: a material's marks that fell with it, as a hand-over to another
 * player is judged (handOverLaw.js), so unmarked units go first. Only told, never refused.
 * @param {TakesOpen} open @param {TakeKept[]} takes @param {any} settledBook the piece book once the save is settled
 * @returns {{ take: TakeKept, unproved: number }[]}
 */
export function takesUnproved({ before, unproved }, takes, settledBook) {
  const fallen = new Map(
    [...before].map(([material, entry]) => [material, (unproved.get(material) ?? 0) - unitsUnproved(settledBook, entry)]),
  );
  return takes.flatMap((take) => {
    const units = Math.min(take.u, Math.max(0, fallen.get(take.m) ?? 0));
    if (!units) return [];
    fallen.set(take.m, /** @type {number} */ (fallen.get(take.m)) - units);
    return [{ take, unproved: units }];
  });
}

/** A log line for each put-in the pack gave up fewer units for than it names. @param {string} id @param {TakesOpen} open @param {TakeKept[]} takes */
function shortTakesSaid(id, { fresh, byTemplate }, takes) {
  const real = new Set(byTemplate.values());
  for (const { id: takeId, material, qty } of fresh) {
    const units = takes.find((take) => take.i === takeId)?.u ?? 0;
    // a key that names no material is the page's own text, and no log line repeats it
    if (units < qty)
      console.log(
        `stores: ${id} put in ${qty} ${real.has(material) ? material : 'of no material'}, ${units} left the pack`,
      );
  }
}

/**
 * The page's save `settled` witnessed for its put-ins: the piece book and the held clock of the home's record take
 * what was counted. @param {any} home the Character @param {any} h its record @param {TakesOpen | null} open @param {any} settled
 */
export function takesWitnessed(home, h, open, settled) {
  const takes = open ? takesCounted(open, settled) : [];
  if (open) {
    shortTakesSaid(h.id, open, takes);
    for (const { take, unproved } of takesUnproved(open, takes, home._pieceBook(h)))
      console.log(`stores: ${h.id} put in ${take.u} ${take.m}, ${unproved} of them unproved`);
  }
  if (open && takes.length) home._pieceBookSet(h, bookAfterTakes(home._pieceBook(h), open, takes));
  if (takes.length || heldOf(h.heldClock)?.tk) h.heldClock = clockWithTakes(h.heldClock, settled, takes);
}

/**
 * The vouchers of the put-ins that stand, by put-in id, as an answered checkpoint carries them (`tk`); nothing with
 * none, or with no vault key to sign by. @param {any} env @param {any} h the home's record
 * @returns {Promise<{ tk?: Record<string, string> }>}
 */
export async function takesTold(env, h) {
  const kept = heldOf(h.heldClock)?.tk ?? [];
  if (!kept.length || !env?.VAULT_KEY) return {};
  const told = kept.map(async ({ i: id, m: material, u: units }) => [
    id,
    await takeVoucher(env.VAULT_KEY, { player: h.player, character: h.id, id, material, units }),
  ]);
  return { tk: Object.fromEntries(await Promise.all(told)) };
}
