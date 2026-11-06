// @ts-check
// Whose own powers count: the local player's entity, and a player's record a game server rolls from. The server marks
// that sheet `servedPlayer` (game-server/src/character.js recordStats) and keeps it a peer for every other read; a
// peer's stand-in is neither. Both read the entity alone, for one server process holds many seats' sheets. A path's
// memory is swapped in for each seat's roll (game-server/src/seatRolls.js); any other power that keeps its memory in
// a module serves the local player alone, and `servedRecord` names the sheet it must not.

/** Whether this entity's own powers count: a player's own, never a peer's stand-in. */
export const ownPowers = (entity) => !!entity?.isPlayer && (!entity.peer || entity.servedPlayer === true);

/** Whether this entity is a player's record a game server rolls from: its powers count, and it plays online. */
export const servedRecord = (entity) => !!entity?.isPlayer && entity.servedPlayer === true;
