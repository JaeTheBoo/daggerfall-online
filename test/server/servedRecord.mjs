// A character as its own client plays it online, the same character as a game server restores its record, and one blow
// rolled on both: for the tests that hold the server's roll to the page's.
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { choosePath } from '../../src/systems/arcanePaths.js';
import { chooseMartialPath } from '../../src/systems/martialPaths.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerArrowDamage } from '../../src/combat/arrowFlight.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { recordStats } from '../../game-server/src/character.js';
import { rollAsSeat } from '../../game-server/src/seatRolls.js';
import { ARENA2, seeded } from './spellRoom.mjs';

/** Runs `fn` with the page's own switch (onlineLane.js isOnlinePage) at `online`: the client plays online, the server
 *  has no page. */
export function page(online, fn) {
  const had = Object.hasOwn(globalThis, 'location') ? globalThis.location : undefined;
  globalThis.location = { search: online ? '?online' : '' };
  try {
    return fn();
  } finally {
    if (had === undefined) delete globalThis.location;
    else globalThis.location = had;
  }
}
export const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
export const wear = (e, it) => (e.items.push(it), equipItem(e, it), it);
/** The client's worn sums, read again. */
export const refold = (e) => page(true, () => (computeEnchantmentMods(e), computeEntityMods(e)));
/** The Legendary `id` as it is found, identified. */
export function legendary(id) {
  const rec = LR.legendaryById(id);
  const t = rec.templates[0];
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  return Object.assign(LR.applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}
/** A Rare ring with these lines. */
export const ring = (affixes) => Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { rarity: 'rare', affixes, isIdentified: true });

/** A character at level 20, online, of `career`, its `mastered` skills at 150, its paths chosen and `kit` worn. */
export function character(career, mastered, { arcane = null, martial = null } = {}, kit = []) {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of mastered) {
    p.skills[id] = 100;
    assert.equal(masterSkill(p, id).ok, true);
    p.skills[id] = 150;
  }
  if (arcane) assert.equal(choosePath(p, arcane).ok, true);
  if (martial) assert.equal(chooseMartialPath(p, martial).ok, true);
  for (const it of kit) wear(p, it);
  refold(p);
  return p;
}
/** The client's character as a game server restores its record. */
export const served = async (client) => (await recordStats(JSON.stringify(snapshotPlayer(client)), { arena2: ARENA2 })).sheet;

/** `count` blows of `weapon` (or arrows from it) from `who` at `f`, each on its own seeded rolls: on the client, or on
 *  the server through the seat's door. The foe stands at `foeHealth` of its health for each, and `opts` is laid over
 *  each blow's own terms. Answers each blow. */
export function blows(f, who, weapon, online, { arrow = false, count = 40, foeHealth = 1, opts = {} } = {}) {
  return page(online, () => {
    const each = [];
    for (let k = 1; k <= count; k++) {
      f.entity.health = f.entity.maxHealth * foeHealth;
      f.entity.activeEffects = [];
      const roll = () =>
        arrow
          ? playerArrowDamage({ weapon }, f, { playerEntity: who, swing: { damage: 0, toHit: 0 }, rolls: seeded(k), ...opts })
          : calculateAttackDamage(who, f.entity, { weapon, rolls: seeded(k), ...opts });
      each.push(online ? roll() : rollAsSeat(who, f.entity, roll));
    }
    return each;
  });
}
