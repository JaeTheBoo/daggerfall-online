// The landmarks part of the dungeon engine: says a block's name the first time the player walks into it on a visit.
// The names are the landmark law's - the same on every client and every visit - so two players can say where they are.
import { isEnhanced } from '../../systems/uiSkin.js';
import { getPref } from '../../systems/uiPrefs.js';
import { LANDMARK_PREF, landmarkNames, landmarkLine } from '../../systems/dungeon/landmarkLaw.js';
import { blockIndexAt } from '../../world/rdbLayout.js';

/** The engine part, or null where no block has a name. */
export function landmarksPart(engine) {
  const blocks = engine.ctx.blocks ?? [];
  const names = landmarkNames(engine.plan, blocks);
  if (!names.some(Boolean)) return null;
  const on = () => isEnhanced() && getPref(LANDMARK_PREF) !== false;
  // the start block is where the player comes in: never announced
  const untold = () => new Set(blocks.flatMap((b, i) => (b.isStartingBlock ? [i] : [])));
  let told = untold(),
    at = -1;
  return {
    name: 'landmarks',
    frame(dt, feet) {
      if (!feet || !on()) return;
      const blockIndex = blockIndexAt(blocks, feet[0], feet[2]);
      if (blockIndex === at) return;
      at = blockIndex;
      if (blockIndex < 0 || !names[blockIndex] || told.has(blockIndex)) return;
      told.add(blockIndex);
      engine.ctx.hud?.add?.(landmarkLine(names[blockIndex]));
    },
    /** The name of the block a point stands over, or null. */
    nameAt: (x, z) => names[blockIndexAt(blocks, x, z)] ?? null,
    names: () => names.slice(),
    snapshot: () => ({ told: [...told] }),
    /** A save's record; one with none for this dungeon forgets the visit, so each name is said again. */
    restore(rec) {
      told = untold();
      at = -1;
      for (const i of Array.isArray(rec?.told) ? rec.told : []) if (Number.isInteger(i) && i >= 0 && i < names.length) told.add(i);
    },
  };
}
