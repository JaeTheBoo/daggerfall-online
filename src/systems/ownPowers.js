// @ts-check
// Whose own powers count: the local player's entity, and a player's record a game server rolls from. The server marks
// that sheet `servedPlayer` (game-server/src/character.js recordStats) and keeps it a peer for every other read; a
// peer's stand-in is neither. Both read the entity alone, for one server process holds many seats' sheets. A power that
// keeps a memory in its module (a stack, a count, a window, a mark) keeps the local player's there, so a record's reads
// it only while the server has that seat's own in its place (game-server/src/seatRolls.js): `memoryHeldFor` says so.

/** Whether this entity's own powers count: a player's own, never a peer's stand-in. */
export const ownPowers = (entity) => !!entity?.isPlayer && (!entity.peer || entity.servedPlayer === true);

/** Whether this entity is a player's record a game server rolls from: its powers count, and it plays online. */
export const servedRecord = (entity) => !!entity?.isPlayer && entity.servedPlayer === true;

/** The record whose seat's memories stand in the power modules now, or null. @type {any} */
let seated = null;

/**
 * Runs `fn`, a game server's roll on the record `entity`, while that seat's memories stand in the power modules.
 * Answers what `fn` answers.
 * @template T @param {any} entity @param {() => T} fn @returns {T}
 */
export function asSeated(entity, fn) {
  const was = seated;
  seated = entity;
  try {
    return fn();
  } finally {
    seated = was;
  }
}

/** Whether the memories in the power modules are this entity's: the local player's own, or the record seated now. */
export const memoryHeldFor = (entity) => ownPowers(entity) && (!servedRecord(entity) || entity === seated);
