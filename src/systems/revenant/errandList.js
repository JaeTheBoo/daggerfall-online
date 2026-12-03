// @ts-check
// An errand's haul as a spoils list (net/realm/spoilBook.js), the shape the game server answers and the page lays: its
// fate (won or hard-won), its gold, each piece, and each material for the Materials Bag. The gold, the pieces and the
// materials the game server sends as pieces are slots the character's home pays once; the fate is told with them.

/**
 * A haul (revenantErrands.js errandHaul) as a list. @param {{ won: boolean, gold: number, units: [string, number][], items: any[] }} haul
 * @returns {any[]}
 */
export function haulAsList(haul) {
  return [
    { kind: 'fate', won: haul?.won === true },
    ...(Number.isSafeInteger(haul?.gold) && haul.gold > 0 ? [{ kind: 'gold', gold: haul.gold }] : []),
    ...(haul?.items ?? []).map((item) => ({ kind: 'item', item })),
    ...(haul?.units ?? []).map(([m, n]) => ({ kind: 'unit', m, n })),
  ];
}

/**
 * A list read back as a haul: the gold its slot holds (and the key it is claimed by), its pieces and its materials.
 * A list that says no fate is a road that came back with nothing to tell, never a hurt one.
 * @param {any[]} list @returns {{ won: boolean, gold: number, key?: string, units: [string, number][], items: any[] }}
 */
export function listAsHaul(list) {
  const rows = Array.isArray(list) ? list : [];
  const fate = rows.find((p) => p?.kind === 'fate');
  const gold = rows.find((p) => p?.kind === 'gold' && Number.isSafeInteger(p.gold) && p.gold > 0);
  return {
    won: fate ? fate.won === true : true,
    gold: gold ? gold.gold : 0,
    ...(typeof gold?.key === 'string' ? { key: gold.key } : {}),
    items: rows.filter((p) => p?.kind === 'item' && p.item && typeof p.item === 'object' && typeof p.m !== 'string').map((p) => p.item),
    units: rows.flatMap((p) => {
      // a material the game server sent as its piece (`m` its key) is the bag's, as one only told is
      const n = p?.kind === 'item' ? p.item?.stackCount : p?.n;
      const ok = (p?.kind === 'unit' || (p?.kind === 'item' && p.item)) && typeof p.m === 'string' && Number.isSafeInteger(n) && n > 0;
      return ok ? [/** @type {[string, number]} */ ([p.m, n])] : [];
    }),
  };
}
