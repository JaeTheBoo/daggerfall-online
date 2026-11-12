// WHAT A HOUSE HELD, TAKEN OUT OF THE SCENE CACHE.
//
// A house the player loses without walking in to empty it (the arena took its cell, its town layout was retired) gives
// back what stood in it. Every entry of the house's scene is walked, its visits in other layouts (`<name>|<layout>`)
// with it, and nothing of it is left in the cache. Pure on the cache.
import { removePermanentScene } from './sceneCache.js';
import { templateByIndex } from './item/itemTemplates.js';

const copyItem = (it) => ({ ...it });
/** The light sources by template (Torch 247, Candle 253, Holy candle 269) and their item groups, as the dropped
 *  torches give them back when picked up; a light burns one point of condition every 20 seconds. */
const LIGHT_GROUPS = Object.freeze({ 247: 'UselessItems2', 253: 'UselessItems2', 269: 'ReligiousItems' });
const LIGHT_SECONDS_PER_CONDITION = 20;

/** A dropped light's saved entry (`{ position, time, itemTemplateIndex }`) as the item picking it up gives, or null for
 *  no light. Pure. */
export function droppedLightItem(torch) {
  const template = torch?.itemTemplateIndex | 0;
  const group = LIGHT_GROUPS[template];
  if (!group) return null;
  return {
    group,
    templateIndex: template,
    maxCondition: templateByIndex(template)?.hitPoints ?? 0,
    currentCondition: Math.max(1, Math.ceil((Number(torch.time) || 0) / LIGHT_SECONDS_PER_CONDITION)),
  };
}

/**
 * Every entry of the scene `from` and its other layouts' visits, out of the cache. Answers `own` (the owner's things
 * that stood in it), `refund` (what its catalogue pieces cost, whole), `goods` (its chests, storage, floor piles and
 * dropped lights, never the shelves' stock), the counts `pieces`, `hidden` and `lights`, and `permanent` (whether the
 * scene was kept for good). An entry `owned(entry)` says is not the owner's - a visit of a stranger's building at the
 * same key - gives back only what the player dropped there: its chests are the stranger's.
 */
export function takeHouseScene(cache, from, { owned = () => true } = {}) {
  const out = { own: [], refund: 0, goods: [], pieces: 0, hidden: 0, lights: 0, permanent: false };
  if (!cache?.scenes) return out;
  const isFrom = (name) => name === from || name.startsWith(`${from}|`);
  for (const [name, entry] of [...cache.scenes]) {
    if (!isFrom(name)) continue;
    cache.scenes.delete(name);
    const mine = owned(entry);
    if (mine) {
      for (const item of Object.values(entry?.decorOwn ?? {})) if (item) out.own.push(copyItem(item));
      for (const piece of entry?.decor ?? []) {
        if (piece?.item) continue; // an own thing's place, given back above
        out.pieces++;
        out.refund += Number.isSafeInteger(piece?.paid) && piece.paid > 0 ? piece.paid : 0;
      }
      out.hidden += Array.isArray(entry?.hiddenBase) ? entry.hiddenBase.length : 0;
      for (const container of entry?.lootContainers ?? [])
        if (Array.isArray(container?.items) && !String(container.key ?? '').startsWith('shelf'))
          out.goods.push(...container.items.map(copyItem));
      for (const list of Object.values(entry?.decorItems ?? {})) if (Array.isArray(list)) out.goods.push(...list.map(copyItem));
    }
    for (const pile of entry?.droppedPiles ?? [])
      if (Array.isArray(pile?.items)) out.goods.push(...pile.items.map(copyItem));
    for (const torch of entry?.droppedTorches ?? []) {
      const light = droppedLightItem(torch);
      if (light) {
        out.goods.push(light);
        out.lights++;
      }
    }
  }
  for (const name of [...(cache.permanent ?? [])])
    if (isFrom(name)) {
      out.permanent = true;
      cache.permanent.delete(name);
    }
  removePermanentScene(cache, from);
  return out;
}
