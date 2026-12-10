// A soul the trap took from one of Enemy Expansion's monsters binds at the Item Maker as the classic monster of its
// kind (src/systems/enemyExpansion/dexSouls.js): the maker's list offers that classic soul, the judge's enchant rule
// takes it, and the enchant spends the expansion gem before a classic one that a shop prices higher. DFU counts only
// the 43 classic souls, so such a gem stayed filled for good.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DEX_SOUL_BINDS } from '../../../src/systems/enemyExpansion/dexSouls.js';
import { DEX_ENEMY_IDS } from '../../../src/systems/enemyExpansion/dexIds.js';
import { attemptSoulTrap, enumerateFilledTraps, removeFilledTrap, soulBindsAs, SOUL_BOUND_MONSTER_ID_COUNT } from '../../../src/systems/mysticism.js';
import { primaryPick, enchantmentCost } from '../../../src/systems/enchantmentCatalogue.js';
import { createEmptySoulTrap } from '../../../src/systems/shopStock.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { CRAFT_RULES } from '../../../src/systems/item/itemActs.js';
import { isClassEnemyId } from '../../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES as M } from '../../../src/characters/mobile/mobileTypes.js';
import { DWARVEN_DRAGON_ID } from '../../../src/characters/dwarvenDragonId.js';

/** The expansion's Dremora Churl and Fire Daemon. */
const CHURL = 285;
const DAEMON = 276;
/** A filled Soul Trap of id `uid`. @param {number} soul @param {string} uid */
const gem = (soul, uid) => Object.assign(createEmptySoulTrap(), { trappedSoulType: soul, uid });

test("expansion souls: each of the mod's monsters binds as a classic soul with a Soul Bound row, and its people, whom no trap takes, bind as none (mutants: a monster left unbound)", () => {
  const monsters = DEX_ENEMY_IDS.filter((id) => !isClassEnemyId(id));
  assert.equal(monsters.length, 35);
  assert.deepEqual(Object.keys(DEX_SOUL_BINDS).map(Number), monsters, 'every monster, and nothing else');
  for (const id of monsters) {
    const bound = soulBindsAs(id);
    assert.ok(bound !== null && bound >= 0 && bound < SOUL_BOUND_MONSTER_ID_COUNT, `${id} binds as ${bound}`);
    assert.equal(typeof enchantmentCost('SoulBound', bound), 'number', `${id}: Soul Bound prices ${bound}`);
  }
  for (const id of DEX_ENEMY_IDS.filter(isClassEnemyId)) assert.equal(soulBindsAs(id), null, `${id} is a person`);
  assert.deepEqual([soulBindsAs(M.Daedroth), soulBindsAs(0), soulBindsAs(-1), soulBindsAs(null), soulBindsAs(DWARVEN_DRAGON_ID), soulBindsAs(130)], [27, 0, null, null, null, null]);
  assert.deepEqual([soulBindsAs(CHURL), soulBindsAs(DAEMON)], [M.Daedroth, M.FireDaedra]);
});

test("expansion souls: a Dremora Churl trapped on the real road is offered at the maker as the Daedroth, at its price; an empty gem or none still offers nothing (mutants: an expansion soul unread; the classic bound dropped)", () => {
  const pack = [createEmptySoulTrap()];
  const foe = { activeEffects: [{ kind: 'soulTrap', chance: 100, ended: false }] };
  assert.equal(attemptSoulTrap(foe, CHURL, pack, 0).alert, 'trapSuccess');
  assert.equal(pack[0].trappedSoulType, CHURL, 'the gem keeps the soul it took');
  const souls = enumerateFilledTraps(pack);
  assert.deepEqual([...souls], [M.Daedroth]);
  const pick = primaryPick('SoulBound', { souls });
  assert.equal(pick.kind, 'choose');
  assert.deepEqual(pick.options.map((o) => [o.param, o.label, o.settings.enchantCost]), [[27, 'Daedroth', -100]]);
  assert.deepEqual([...enumerateFilledTraps([createEmptySoulTrap()])], []);
  assert.deepEqual([...enumerateFilledTraps([gem(-1, 'a1'), gem(DWARVEN_DRAGON_ID, 'a2')])], [], 'no soul, or one no table binds');
  assert.deepEqual([...enumerateFilledTraps([gem(M.Lich, 'a3'), gem(DAEMON, 'a4')])].sort((a, b) => a - b), [M.FireDaedra, M.Lich]);
});

test("expansion souls: binding spends the expansion gem before a classic one that binds the same; a classic soul alone is spent as before, and an Azura's Star is emptied only when no trap matched (mutants: the classic gem spent first)", () => {
  const classic = gem(M.Daedroth, 'b1');
  const churl = gem(CHURL, 'b2');
  const pack = [classic, churl];
  assert.equal(removeFilledTrap(pack, M.Daedroth), churl);
  assert.deepEqual(pack, [classic], 'the gem a shop prices higher stays');
  assert.equal(removeFilledTrap(pack, M.Daedroth), classic);
  assert.equal(removeFilledTrap([gem(CHURL, 'b3')], M.FireDaedra), null, 'a soul binds as its own classic monster alone');
  const star = { trappedSoulType: CHURL };
  const stars = [star];
  const isAzurasStar = (/** @type {any} */ it) => it === star;
  assert.deepEqual([...enumerateFilledTraps(stars, { isAzurasStar })], [M.Daedroth]);
  assert.equal(removeFilledTrap(stars, M.Daedroth, { isAzurasStar }), star);
  assert.deepEqual([stars.length, star.trappedSoulType], [1, null], 'the Star is emptied, never spent');
});

test("expansion souls: the judge's enchant rule takes a Daedroth bound from a Dremora Churl's gem, spends that gem and keeps the classic one; the Churl's own id, or a soul the pack holds none of, is refused (mutants: an expansion soul unread)", () => {
  const sword = () => Object.assign(createWeapon(120, 1, () => 0.5), { isIdentified: true, uid: 'c0000000000000a1' });
  const r = 'a'.repeat(64);
  const pack = () => [sword(), gem(M.Daedroth, 'c0000000000000b1'), gem(CHURL, 'c0000000000000b2')];
  const entity = { goldPieces: 1_000_000, items: pack() };
  const done = CRAFT_RULES.enchant(entity, { r, u: 'c0000000000000a1', e: [['FeatherWeight', -1, 0], ['SoulBound', M.Daedroth, 1]], m: 0 });
  assert.equal(done.ok, true, JSON.stringify(done));
  assert.deepEqual(entity.items.filter((it) => it.trappedSoulType != null).map((it) => it.uid), ['c0000000000000b1'], "the Churl's gem spent");
  const bound = entity.items.find((it) => it.uid === 'c0000000000000a1');
  assert.deepEqual(
    bound.enchantments.map((/** @type {any} */ e) => [e.key, e.parentEnchantment]).slice(1),
    [['SoulBound:27', 0], ['LowDamageVs:1', 'SoulBound:27'], ['BadReactionsFrom:2', 'SoulBound:27'], ['ItemDeteriorates:2', 'SoulBound:27']],
    "the item records the classic soul, and the Daedroth's own side effects with it",
  );
  const raw = { goldPieces: 1_000_000, items: pack() };
  assert.equal(CRAFT_RULES.enchant(raw, { r, u: 'c0000000000000a1', e: [['FeatherWeight', -1, 0], ['SoulBound', CHURL, 1]], m: 0 }).ok, false);
  const none = { goldPieces: 1_000_000, items: [sword(), gem(CHURL, 'c0000000000000b2')] };
  assert.equal(CRAFT_RULES.enchant(none, { r, u: 'c0000000000000a1', e: [['FeatherWeight', -1, 0], ['SoulBound', M.Lich, 1]], m: 0 }).ok, false);
  assert.equal(raw.items.length + none.items.length, 5, 'nothing spent on a refusal');
});
