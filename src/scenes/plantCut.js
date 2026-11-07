// @ts-check
// THE SICKLE CUTS THE PLANT IT PASSES THROUGH. A patch the Sickle works stands its flats as a batch of its own (the
// gathering host's VEIN-CRACKS law, scenes/gatherHost.js `isolated`), and each plant the hook has drawn back to the hand
// goes under the ground, the rest of the patch standing. A patch whose herbs are taken stands cut for the day while its
// food is still there; an act let go before its end stands it whole again, nothing lost. Kept by the node's key, as a
// crack is, so a pixel stood again stands the patch as it was cut.

/** @param {{ renderer: { moveBillboardBatch: (b: any, centers: number[][]) => boolean } | null }} deps */
export function createPlantCut({ renderer }) {
  /** key -> the plants down: their indices in the batch, in the order they fell */
  const cut = new Map();
  /** key -> the batches that stand the patch: each with its centres as stood, and its flats' size */
  const held = new Map();

  function apply(key) {
    const down = new Set(cut.get(key) ?? []);
    for (const heldBatch of held.get(key) ?? []) {
      const sunk = (heldBatch.size?.h ?? 1) + 1;   // under the ground by its height and a metre, as a felled tree's flat
      renderer?.moveBillboardBatch(heldBatch.batch, heldBatch.centers.map((centre, i) => (down.has(i) ? [centre[0], centre[1] - sunk, centre[2]] : centre)));
    }
  }

  return {
    /** Whether a patch has any plant down - its flats then stand apart. */
    has: (key) => (cut.get(key)?.length ?? 0) > 0,
    /** A batch standing a worked patch's flats (`centers` as stood, `size` each flat's): cut as the patch is. */
    hold(key, batch, centers, size) {
      const list = held.get(key) ?? [];
      list.push({ batch, centers: centers.map((centre) => [...centre]), size });
      held.set(key, list);
      if (cut.has(key)) apply(key);
    },
    /** The size of a worked patch's flats, null until one stands. */
    size: (key) => held.get(key)?.[0]?.size ?? null,
    /** The first `n` of `order` (the batch's indices, in the order the Sickle takes them) down. */
    to(key, order, n) {
      const now = order.slice(0, Math.max(0, n));
      const was = cut.get(key) ?? [];
      if (now.length === was.length && now.every((value, i) => value === was[i])) return false;
      cut.set(key, now);
      apply(key);
      return now.length > was.length;
    },
    /** An act let go before its end: the patch stands whole again. */
    undo(key) {
      if (!cut.delete(key)) return;
      apply(key);
    },
    /** Batches gone (a pixel stood again or torn down) are kept by no patch. */
    forget(gone) {
      if (!gone?.length) return;
      for (const [key, list] of held) {
        const keep = list.filter((heldBatch) => !gone.includes(heldBatch.batch));
        if (keep.length) held.set(key, keep);
        else held.delete(key);
      }
    },
    clear() {
      cut.clear();
      held.clear();
    },
  };
}
