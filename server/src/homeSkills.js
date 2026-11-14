// @ts-check
// The skills as a character's home holds them (characterHome.js). Under `ownMode` `skills:server` every skill slot is
// the server's (saveOwners.js holdAllSkills): the game server's uses fold into the save, the referees' credits with
// them, the merge keeps the home's values, uses and progress against the page's, and each answer tells the page so
// (`ss`), which then tallies none of them itself. Otherwise only the five motion and Stealth slots are, as before.
import { holdAllSkills, skillsAllHeld, SERVER_SKILL_SLOTS } from '../../src/net/realm/saveOwners.js';

/** The slots held set by the home's modes (ownedFields.js ownModesOf). Answers whether every slot is held. @param {Record<string, string>} modes */
export function skillsHeldBy(modes) {
  holdAllSkills(modes?.skills === 'server');
  return skillsAllHeld();
}

/** What an answer tells the page of the slots held: `ss` 1 while every slot is the server's, else nothing. */
export const skillsSaid = () => (skillsAllHeld() ? { ss: 1 } : {});

/**
 * The referees' credits the copy just weighed (ownUses.js), placed to fold as the game server's are while every slot
 * is held: the copy's rise of each slot, from `was`, its uses before. Answers the uses added to the change told.
 * @param {(s: string, n: number, u: Record<string, number>) => void} place the home's _placeUses for this character
 * @param {number[]} was @param {number[]} now
 */
export function relayedUses(place, was, now) {
  /** @type {Record<string, number>} */
  const u = {};
  if (!skillsAllHeld()) return u;
  for (const i of SERVER_SKILL_SLOTS) {
    const n = (now[i] ?? 0) - (was[i] ?? 0);
    if (Number.isSafeInteger(n) && n > 0) place(String(i), n, u);
  }
  return u;
}
