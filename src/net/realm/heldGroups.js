// @ts-check
// The held groups the home said last (ownedFields.js OWN_HELD_GROUPS): a live set, as the skill slots held are
// (saveOwners.js holdAllSkills). The home sets it from its `ownMode` word and tells it on each answer (`hg`); the page
// sets it from what it hears, so both follow the word the home said last. Under `fleet` the ships, the cargo and the
// hands a port deals in go by the home's acts; under `guilds` the memberships and the reputation are the server's.
import { OWN_HELD_GROUPS } from './ownedFields.js';
import { holdPageFields } from './saveOwners.js';
import { holdStanding } from './standingReps.js';

/** @type {Set<string>} */
const held = new Set();

/** The groups held now, each one OWN_HELD_GROUPS names: their page fields become the server's. @param {unknown} names */
export function holdGroups(names) {
  held.clear();
  for (const g of Array.isArray(names) ? names : [])
    if (typeof g === 'string' && Object.hasOwn(OWN_HELD_GROUPS, g)) held.add(g);
  holdPageFields([...held].flatMap((g) => OWN_HELD_GROUPS[/** @type {keyof typeof OWN_HELD_GROUPS} */ (g)]));
  holdStanding(held.has('guilds') && held.has('standing'));
}
/** Whether group `g` is held now. @param {string} g */
export const groupHeld = (g) => held.has(g);
/** What an answer tells the page of the groups held: `hg` their names, else nothing. */
export const groupsSaid = () => (held.size ? { hg: [...held] } : {});
/** The groups an answer told, held on the page. @param {any} f */
export const groupsHeard = (f) => holdGroups(f?.hg);
