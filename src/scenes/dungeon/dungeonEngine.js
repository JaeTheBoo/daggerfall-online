// THE DUNGEON ENGINE: the dungeon's own systems beside the layout Daggerfall lays - its identity (plan and print), and
// the parts that make a dungeon read and play better without moving a block. The dungeon host builds it once, after its
// api, and calls it at a handful of doors: the frame, the draw, the save, the room's memory and the teardown. Each part
// owns its state and frees what it made.
import { dungeonPlanOf, dungeonPrint, printAgrees } from '../../world/dungeon/plan/dungeonPlan.js';
import { t } from '../../systems/textManager.js';

/** Said when a save's layout is not the one built: a size setting that changed, or the dungeon itself. */
export const movedForSizeText = () => t('dungeon.moved.size', 'The dungeon size setting changed, so you were moved to the entrance.');
export const movedForLayoutText = () => t('dungeon.moved.layout', 'This dungeon has changed since you saved, so you were moved to the entrance.');

/**
 * Builds the engine for one dungeon. `ctx.location` is the location as built, `ctx.blocks` the laid blocks; `parts`
 * are the systems it runs, each a factory `(engine) => part` whose part may answer any of the doors below.
 */
export function createDungeonEngine(ctx, parts = []) {
  const plan = dungeonPlanOf(ctx.location, { made: ctx.made ?? null });
  const print = dungeonPrint(plan, ctx.blocks ?? []);
  const engine = { ctx, plan, print };
  const live = [];
  for (const make of parts) {
    const part = make(engine);
    if (part) live.push(part);
  }
  const each = (door, ...args) => {
    for (const piece of live) piece[door]?.(...args);
  };
  const named = (door) => {
    const out = {};
    for (const piece of live) {
      const answer = piece[door]?.();
      if (answer != null) out[piece.name] = answer;
    }
    return Object.keys(out).length ? out : null;
  };
  return Object.assign(engine, {
    parts: live,
    /** Is a record minted under `recordPrint` this build's? A record from before prints is the stamps' to judge. */
    agrees: (recordPrint) => printAgrees(recordPrint, print),
    /** What the load says when it moves the player to the entrance: the size's reason, else the layout's. */
    movedText: (sizeMoved) => (sizeMoved ? movedForSizeText() : movedForLayoutText()),
    /** A press on one of the engine's keys (`engine:...`): the first part that owns it answers; 0 for none. */
    press(key, mode) {
      for (const piece of live) {
        const reply = piece.press?.(key, mode);
        if (reply != null) return reply;
      }
      return 0;
    },
    /** What one of the engine's keys holds, for the hover plaque; null for none. */
    contents(key) {
      for (const piece of live) {
        const reply = piece.contents?.(key);
        if (reply != null) return reply;
      }
      return null;
    },
    /** Where an online death in this dungeon wakes the player, or null for the door: the first part with a spot. */
    wakeSpot() {
      for (const piece of live) {
        const at = piece.wakeSpot?.();
        if (at) return at;
      }
      return null;
    },
    /** Is a due foe's respawn held? Any part may hold it (a player watching its marker). */
    respawnHeld: (foe) => live.some((piece) => piece.respawnHeld?.(foe) === true),
    /** The dungeon's ambient as the parts would have it: each part may change the colour the last one gave. */
    ambient(rgb) {
      let out = rgb;
      for (const piece of live) out = piece.ambient?.(out) ?? out;
      return out;
    },
    frame: (dt, feet, eye) => each('frame', dt, feet, eye),
    drawPass: (proj, view, eye) => each('drawPass', proj, view, eye),
    /** The save's record: each part's own, by name, and the print it was made under. */
    snapshot: () => ({ print, parts: named('snapshot') }),
    /** A save's record, laid back only under its own print; a save with none for this dungeon (or another's) lays back
     *  nothing, so each part forgets what this visit had before the load. */
    restore(rec) {
      const ours = !!rec && rec.print === print;
      for (const piece of live) piece.restore?.(ours ? (rec.parts?.[piece.name] ?? null) : null);
      return ours;
    },
    /** The room's memory: the shared half of each part, and the print. */
    memory: () => ({ print, parts: named('memory') }),
    /** The room's memory, applied only under its own print. */
    applyMemory(mem) {
      if (!mem || mem.print !== print) return false;
      for (const piece of live) piece.applyMemory?.(mem.parts?.[piece.name] ?? null);
      return true;
    },
    /** Tears every part down, last built first; a second call finds none left. */
    destroy() {
      for (const piece of live.splice(0).reverse()) piece.destroy?.();
    },
  });
}
