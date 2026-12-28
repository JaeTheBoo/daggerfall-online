// @ts-check
// What my armour stopped of a blow on me, said under the reticle (src/ui/hitNumbers.js showArmourStopped): for a blow my
// page rolled, one the game server rolled, and a breach body's. It counts only health the blow could take
// (src/combat/armourSaved.js).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { armourStopped } from '../../../src/combat/hitBeforeArmour.js';
import { atFullHealth, healthArmourSaved } from '../../../src/combat/armourSaved.js';
import { calculateAttackDamage, registerAttackResolutionListener } from '../../../src/combat/formulas.js';
import { installPcaao, uninstallPcaao } from '../../../src/combat/pcaao.js';
import { GS_HARM_ARMOUR_MAX, readGsHarm } from '../../../src/net/gsWire.js';
import { armourWords } from '../../../game-server/src/seatRolls.js';
import { servedRoll } from '../../../src/scenes/gsFoesHost.js';
import { ARMOUR_JOIN_MS, mountHitNumbers, showArmourStopped, unmountHitNumbers } from '../../../src/ui/hitNumbers.js';
import { makeEnemyEntity } from '../../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { hitNumberDocument } from '../../hitNumberDocument.mjs';
import { playerBody, inSuit, DAEDRIC } from '../../armouredBody.mjs';

const ORC = 7;
const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
const orc = (over = {}) => Object.assign(makeEnemyEntity(ORC, ENEMY_BASICS[ORC], { ...STATS, attackModifierFlags: 0 }, 12, () => 0.5), over);
const me = (armoured = true, over = {}) => {
  const body = { ...playerBody(50), skills: new Array(35).fill(0), career: {}, activeEffects: [], armorValues: new Array(7).fill(100), health: 1000, maxHealth: 1000, ...over };
  return armoured ? inSuit(body, DAEDRIC) : body;
};
/** Runs `body` with the enhanced HUD's numbers mounted on a document of their own. @param {(dom: any) => void} body */
function withNumbers(body) {
  const dom = hitNumberDocument();
  try {
    mountHitNumbers();
    body(dom);
  } finally {
    unmountHitNumbers();
    delete (/** @type {any} */ (globalThis).document);
  }
}

test('armour stopped: the points are of the hit before armour, at the scale the blow landed at', () => {
  assert.deepEqual([armourStopped(10, 4), armourStopped(30, 1.5), armourStopped(3, 1), armourStopped(0, 4)], [30, 15, 0, 0]);
});

test('armour saved: only the health the hit could take counts, and a foe\'s hit at full health can take all but a point', () => {
  const hurt = { health: 300, maxHealth: 500 };
  const full = { health: 500, maxHealth: 500 };
  assert.equal(healthArmourSaved(hurt, 100, 50), 50, 'a hit well inside the health: all the armour stopped');
  assert.equal(healthArmourSaved(hurt, 100, 5000), 200, 'without the armour it takes all 300, with it 100');
  assert.equal(healthArmourSaved(hurt, 400, 5000), 0, 'it kills either way');
  assert.equal(healthArmourSaved(full, 450, 5000), 49, 'at full health a foe\'s hit leaves a point');
  assert.equal(healthArmourSaved(full, 3000, 2500), 0, 'cut to the same 499 with the armour and without it');
  assert.equal(healthArmourSaved(full, 450, 5000, { foeHit: false }), 50, 'a world boss\'s strike leaves none');
  assert.equal(healthArmourSaved({ health: 0, maxHealth: 500 }, 5, 5), 0, 'the dead lose nothing more');
  assert.equal(healthArmourSaved({}, 100, 5000), 5000, 'no health known: no limit');
  assert.deepEqual([atFullHealth(full), atFullHealth(hurt), atFullHealth({ health: 5 })], [true, false, false]);
});

test('armour stopped: a sum under the reticle, one line for blows that land together, none without the enhanced HUD', () => {
  assert.equal(showArmourStopped(12), null, 'no enhanced HUD mounted: nothing drawn');
  withNumbers((dom) => {
    showArmourStopped(12, { now: 1000 });
    showArmourStopped(5.4, { now: 1000 + ARMOUR_JOIN_MS });
    assert.deepEqual(dom.words(), [['hitnum hitnum-armour', 'Armor stopped 17']], 'a crowd\'s blows are one sum');
    showArmourStopped(8, { now: 1001 + ARMOUR_JOIN_MS });
    assert.deepEqual(dom.words().at(-1), ['hitnum hitnum-armour', 'Armor stopped 8'], 'a later blow is its own');
    const before = dom.words().length;
    assert.equal(showArmourStopped(0.4), null, 'under a point: nothing');
    assert.equal(showArmourStopped(0), null);
    assert.equal(dom.words().length, before);
  });
});

test('armour stopped: a blow my page rolled says what the armour took of it; a bare body, another player and a foe say nothing', () => {
  installPcaao({ read: () => true, other: () => undefined });
  /** @type {any} */
  let heard = null;
  registerAttackResolutionListener('test:armour', (resolution) => { heard = resolution; });
  try {
    withNumbers((dom) => {
      const blowAt = (/** @type {any} */ target) => calculateAttackDamage(orc({ damageScale: 3 }), target, { toHitMod: 1000, rolls: () => 0.5, dfRand: () => 0, say: () => {} });
      blowAt(me(false));
      blowAt({ ...me(), peer: true });
      blowAt(orc());
      assert.deepEqual(dom.words(), []);
      const landed = blowAt(me());
      assert.ok(landed > 0 && heard.armourCut.before > heard.armourCut.after, 'the plate cut it');
      const stopped = Math.round(landed * (heard.armourCut.before / heard.armourCut.after - 1));
      assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${stopped}`]], 'at the foe\'s own scale, as the damage is');
      blowAt(me(true, { health: landed }));
      assert.deepEqual(dom.words(), [['hitnum hitnum-armour', `Armor stopped ${stopped}`]], 'a blow that takes all my health through the plate adds nothing');
    });
  } finally {
    registerAttackResolutionListener('test:armour', null);
    uninstallPcaao();
  }
});

test('armour stopped: a blow the game server rolled carries the share on its frame, and the page says it at its own scale', () => {
  const resolution = { armourCut: { before: 8, after: 2 } };
  assert.deepEqual(armourWords(resolution, 2), { ar: 300 });
  assert.deepEqual(armourWords(resolution, 0), {}, 'a blow that did no harm');
  assert.deepEqual([armourWords({}, 5), armourWords(null, 5)], [{}, {}], 'no armour in the way');
  assert.deepEqual(armourWords({ armourCut: { before: 1e9, after: 1 } }, 1), { ar: GS_HARM_ARMOUR_MAX });
  const harm = readGsHarm({ t: 'harm', i: 0, dmg: 2, ...armourWords(resolution, 2) });
  assert.equal(harm?.armourTimes, 4);
  assert.equal(Object.hasOwn(readGsHarm({ t: 'harm', i: 0, dmg: 2 }) ?? {}, 'armourTimes'), false, 'no word, no field');
  for (const ar of [0, -1, 1.5, '300', GS_HARM_ARMOUR_MAX + 1]) assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 2, ar }), null, `${ar} is a malformed frame`);
  withNumbers((dom) => {
    const landed = servedRoll(/** @type {any} */ (harm)).calculateAttackDamage(orc({ damageScale: 3 }), me());
    assert.deepEqual([landed, dom.words()], [6, [['hitnum hitnum-armour', 'Armor stopped 18']]]);
    servedRoll(/** @type {any} */ (harm)).calculateAttackDamage(orc({ damageScale: 3 }), me(true, { health: 10 }));
    assert.deepEqual(dom.words().at(-1), ['hitnum hitnum-armour', 'Armor stopped 22'], 'joined: 18, and 4 of the 10 health the second could take');
  });
});
