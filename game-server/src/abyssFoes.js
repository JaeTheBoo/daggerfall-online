// @ts-check
// An Ocean Hole's abyss's foes as its page's build leaves them (scenes/oceanHolesAbyss.js onDungeonSet): each flame foe
// destroyed, some of the rest made the deep's kinds, then the aquatic quota kept, by the shared law
// (src/world/oceanHoles.js). A rest encounter the server rolls there passes the same word.
import { abyssEnemyVerdict, ensureAbyssAquaticQuota, isDungeonLightFixture, ABYSS_DESTROY } from '../../src/world/oceanHoles.js';
import { enemyRoster } from '../../src/world/underwater/underwaterEnemies.js';
import { enemyHierarchyOrder } from '../../src/characters/dungeonEnemies.js';
import { ENEMY_BASICS, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { isHearthFlat } from '../../src/systems/survival/hearth.js';
import { DUNGEON_FIRE_FLAT } from '../../src/world/dungeon/dungeonFires.js';

/** Whether the server stands a foe of `type` at all (foes.js _build's own test), as its page stands one. @param {number} type */
export const standsAs = (type) => {
  const basics = ENEMY_BASICS[type];
  const kind = basics ? enemyEntityType(type) : null;
  return !!basics?.maleTexture && (kind === 'monster' || kind === 'class');
};

/** A record as the law reads an enemy (dungeonContext.js abyssFoeView): its kind now, alive until destroyed. @param {any} e */
const viewOf = (e) => ({
  e,
  src: e,
  get mobileType() { return e.mobileType; },
  get isClass() { return enemyEntityType(e.mobileType) === 'class'; },
  get loadID() { return e.loadID ?? 0; },
  questSpawn: false,
  demo: true,
  get dead() { return !!e.abyssGone; },
  entity: { health: 1 },
  get abyssWasHumanoid() { return !!e.abyssWasHumanoid; },
});

/** A record made the verdict's kind, as ApplyEnemySettings makes it: its gender drawn again. @param {any} v @param {any} to */
function retype(v, to) {
  v.e.mobileType = to.type;
  v.e.gender = undefined;
  v.e.abyssWasHumanoid = !!v.e.abyssWasHumanoid || to.wasHumanoid;
}

/**
 * The layout's records made the abyss's at pit `[x, y]`, in place: a destroyed one says `abyssGone`, a replaced one is
 * its new kind. Only records the server stands are enemies of its page's build, and the quota walks them in that
 * build's hierarchy order (dungeonEnemies.js enemyHierarchyOrder). @param {any[]} records @param {number[]} pit
 */
export function drownFoes(records, [x, y], roster = enemyRoster()) {
  const views = records.filter((e) => standsAs(e.mobileType)).map(viewOf);
  for (const v of views) {
    const to = abyssEnemyVerdict(v, x, y, roster);
    if (to === ABYSS_DESTROY) v.e.abyssGone = true;
    else if (to) retype(v, to);
  }
  const ordered = enemyHierarchyOrder(views, views.length);
  ensureAbyssAquaticQuota(() => ordered, x, y, roster, retype);
  return records;
}

/**
 * The kind a rest encounter rolled as `type` stands as in the abyss at pit `[x, y]`, the room's `n`th spawn there (its
 * page numbers a spawn's LoadID by its own count): null where the abyss destroys it. @param {number} type
 * @param {number[]} pit @param {number} n
 */
export function drownedSpawn(type, [x, y], n, roster = enemyRoster()) {
  const to = abyssEnemyVerdict({ mobileType: type, isClass: enemyEntityType(type) === 'class', loadID: n, questSpawn: false, demo: true }, x, y, roster);
  return to === ABYSS_DESTROY ? null : to ? to.type : type;
}

/**
 * The fires an abyss leaves of a dungeon's `fires`, `placed` of them its fire plan's own: its page takes every light
 * fixture (RemoveDungeonLightFixtures), and every fire with them once one hearth's flame is one, a layout's brazier or
 * a placed fire's flat (dungeonContext.js dropDungeonFires). @param {any[]} blocks @param {any[]} fires @param {number} placed
 */
export function abyssFires(blocks, fires, placed) {
  const { archive, record } = DUNGEON_FIRE_FLAT;
  const brazier = (f) => isHearthFlat(f.archive, f.record) && isDungeonLightFixture(f.archive, f.record);
  const out = (placed > 0 && isDungeonLightFixture(archive, record)) || blocks.some((b) => (b.layout.flats ?? []).some(brazier));
  return out ? [] : fires;
}
