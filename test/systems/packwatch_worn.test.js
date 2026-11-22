// A worn piece the home takes back comes off the doll as it leaves the lists (src/systems/packWatch.js packChanged,
// offDoll). A save writes the lists alone, so a piece left on the doll is drawn and counted all session, then gone at
// the next load with no word. Over the real home: a save's settle, a refused arrival, and a change that names no save.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { setItemFields, mintCondition } from '../../src/systems/item/itemTemplates.js';
import { equipItem, equipTableOf, armorValuesOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { setPackHome, packRead, packChanged } from '../../src/systems/packWatch.js';
import { REFUSED_WHY } from '../../src/systems/packRefusals.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
/** A steel helm as the game mints one (createItem.js createTempItem's armour arm). */
const helm = (more = {}) => ({ ...mintCondition(setItemFields({ group: 'Armor', templateIndex: 107, material: 0x0202 })), ...more });
const BARE = Array.from(armorValuesOf({}));

/** A home under claims `on`, a page over it wearing nothing, and the HUD lines the page speaks. */
async function stood() {
  const H = await standHome('on', { items: [sword()] });
  const save = JSON.parse(H.home.held.save);
  const entity = { isPlayer: true, items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  /** @type {string[]} */
  const lines = [];
  _resetNotifyForTests();
  registerPresenter({ hudText: (text) => (lines.push(text), true) });
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const at = ++q;
      await H.send({ t: 'pack', q: at, ...asks });
      const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === at);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  /** The page's save sent as a checkpoint, the home's changes placed as realmHomeHost.js places them. Answers them. */
  const checkpoint = async () => {
    const before = H.ws.frames.length;
    const saved = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: entity.items });
    const told = H.ws.frames.slice(before).filter((f) => f.t === 'own' && (f.x || f.b));
    for (const f of told) packChanged(entity, f);
    return { saved, told };
  };
  return { ...H, entity, lines, checkpoint };
}

test('worn pieces: a worn piece a save\'s settle drops comes off the doll, gives its armour back and is named', async () => {
  const { entity, lines, checkpoint } = await stood();
  const worn = helm({ uid: U(66) });
  entity.items.push(worn);
  equipItem(entity, worn);
  assert.equal(equipTableOf(entity)[EQUIP_SLOTS.Head], worn, 'worn on the head');
  assert.notDeepEqual(armorValuesOf(entity), BARE, 'and its armour counted');
  const { saved, told } = await checkpoint();
  assert.deepEqual(told.map((f) => [f.x, f.xs]), [[[U(66)], 1]], 'the home drops it, and says a save\'s settle did');
  assert.equal(saved.items.some((/** @type {any} */ it) => it.uid === U(66)), false);
  assert.deepEqual(entity.items.map((it) => it.uid), [JSON.parse(JSON.stringify(saved.items))[0].uid], 'out of the pack');
  assert.equal(equipTableOf(entity)[EQUIP_SLOTS.Head], null, 'and off the doll');
  assert.equal(worn.equipSlot, undefined);
  assert.deepEqual(armorValuesOf(entity), BARE, 'its armour given back');
  assert.deepEqual(lines, [`The server took back Helm. ${REFUSED_WHY.save}`]);
});

test('worn pieces: a worn piece the home refuses as an arrival comes off the doll with its line', async () => {
  const { entity, lines } = await stood();
  const worn = helm();
  entity.items.push(worn);
  equipItem(entity, worn);
  assert.equal(await packRead(), 1);
  assert.equal(entity.items.includes(worn), false, 'out of the pack');
  assert.equal(equipTableOf(entity)[EQUIP_SLOTS.Head], null, 'and off the doll');
  assert.deepEqual(armorValuesOf(entity), BARE, 'its armour given back');
  assert.deepEqual(lines, [`The server took back Helm. ${REFUSED_WHY.source}`]);
});

test('worn pieces: a change no save made (a court\'s seizure) takes a worn piece off with no line; one put back stays worn', async () => {
  const { entity, lines } = await stood();
  const seized = helm({ uid: U(70) });
  const kept = sword({ uid: U(71) });
  entity.items.push(seized, kept);
  equipItem(entity, seized);
  equipItem(entity, kept);
  assert.equal(packChanged(entity, { n: 1, x: [U(70)], b: [{ ...kept, currentCondition: 40 }] }), 2);
  assert.deepEqual([entity.items.includes(seized), equipTableOf(entity)[EQUIP_SLOTS.Head]], [false, null], 'the seized one gone and off');
  assert.deepEqual([equipTableOf(entity)[EQUIP_SLOTS.RightHand], kept.currentCondition], [kept, 40], 'the one put back stays in hand');
  assert.deepEqual(lines, [], 'the court says its own word');
});
