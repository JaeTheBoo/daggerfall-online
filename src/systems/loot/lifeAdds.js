// @ts-check
// What reached a body alive: the pieces its foe's build did not leave in its list, such as an arrow lodged in it. A
// room's minter says them as the body's stored pieces at its birth. The game server's loot (game-server/src/loot.js)
// reads this rule; a client that hosts the room holds the same rule in its own scope (scenes/roomLootHost.js), and a
// test holds the two to one answer.
import { peerHanded } from '../peerWord.js';

/**
 * What a foe's build left in its list: the list itself and each piece's count.
 * @param {any} entity
 * @returns {{ list: any[], counts: Map<any, number> } | null}
 */
export function lootBuiltOf(entity) {
  const list = Array.isArray(entity?.items) ? entity.items : null;
  return list ? { list, counts: new Map(list.map((it) => [it, it?.stackCount ?? 1])) } : null;
}

/**
 * The pieces that reached a body after its build (`foe._lootBuilt`), as copies: each piece its build did not leave, and
 * a stack's growth past the count it left. A list some load replaced is no build's list, so it tells nothing. A piece
 * no peer may be handed is left out.
 * @param {{ _lootBuilt?: { list: any[], counts: Map<any, number> } | null, entity?: any }} foe
 * @returns {any[]}
 */
export function lifeAddsOf(foe) {
  const built = foe._lootBuilt;
  if (!built || foe.entity?.items !== built.list) return [];
  const out = [];
  for (const it of foe.entity.items) {
    if (!it) continue;
    const was = built.counts.get(it);
    if (was === undefined) {
      out.push({ ...it });
      continue;
    }
    const n = (it.stackCount ?? 1) - was;
    if (n > 0) out.push({ ...it, stackCount: n });
  }
  return peerHanded(out) ?? [];
}
