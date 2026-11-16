// A questline's ending gear under its character's home: the page offers the pieces the home's answer to the quest's
// end carries, as the home minted them, and nothing of its own; a home that gave none gives the page nothing to offer.
// A home that keeps no quests (claims off) leaves the roll to the page, as it leaves a quest's own items. With no
// home the page rolls as it always has.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { QUESTLINES_PREF, freshState } from '../../../src/systems/questlines/qlLaw.js';
import { sheetFor } from '../../../src/systems/questlines/qlSheets.js';
import { createQuestlines } from '../../../src/systems/questlines/qlLayer.js';
import { setQuestHome, questOver } from '../../../src/systems/questHome.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { loadTables } from '../../qlSources.mjs';

loadTables();
setPref(QUESTLINES_PREF, true);
const skills = new Array(35).fill(20);
skills[SKILLS.LongBlade] = 70;
const FIGHTER = { level: 12, career: { weaponArmorShieldsBitfield: 0, forbiddenMaterialsFlags: 0 }, skills };

/** A quest of `name` ended on `outcomeId`, taken on the home's roll `roll` (none for a quest no home took). */
function endedQuest(name, outcomeId, uid, roll = undefined) {
  const o = sheetFor(name).outcomes.find((x) => x.id === outcomeId);
  const task = (o.on.task ?? '').replace(/^_|_$/g, '');
  return {
    questName: name, uid, questStartTime: uid * 100, displayName: name, questComplete: false, questSuccess: true,
    tasks: new Map([[task, { getTriggerValue: () => true }]]), resources: new Map(), activeLogMessages: new Map(),
    hooks: {}, ql: { ...freshState(), tier: 3, paid: true }, ...(roll !== undefined ? { questRoll: roll } : {}),
  };
}
function layerOf() {
  const rec = { offers: [], taken: [] };
  const layer = createQuestlines({
    machine: { quests: new Map() },
    ctx: { playerEntity: FIGHTER, onQuestlineOffer: (o) => rec.offers.push(o), offerReward: (_q, item) => rec.taken.push(item), changeReputation: () => {}, changeLegalRep: () => {} },
  });
  return { layer, rec };
}
const HOME_GEAR = [
  { item: { group: 'Weapons', templateIndex: 115, name: 'Home Sword', questKey: 'M0B00Y16|4|ql-0', isIdentified: true }, kind: 'weapon', tier: 'rare' },
  { item: { group: 'Armor', templateIndex: 102, name: 'Home Helm', questKey: 'M0B00Y16|4|ql-1', isIdentified: true }, kind: 'armor', tier: 'rare' },
];
const homeOf = (/** @type {any} */ answer) => ({ asked: /** @type {any[]} */ ([]), quest(/** @type {any} */ m) { this.asked.push(m); return Promise.resolve(answer); } });

test('ending gear under a home: no roll of the page\'s; the offer is the answer\'s pieces, taken as minted (mutants: the page\'s roll offered under a home; the answer\'s pieces not offered)', async () => {
  const session = homeOf({ t: 'quested', ok: true, gear: HOME_GEAR });
  setQuestHome(session, { sd: '0123456789abcdef', n: 4 });
  try {
    const { layer, rec } = layerOf();
    const quest = endedQuest('M0B00Y16', 'rescued', 1, 4);
    quest.hooks = { questGear: (q, r) => layer.gearHeard(q, r) };
    assert.equal(layer.ending(quest), null, 'nothing offered before the home answers');
    assert.equal(rec.offers.length, 0);
    questOver(quest);
    await new Promise((r) => setTimeout(r, 0));
    assert.deepEqual(session.asked.at(-1), { k: 'end', s: 'M0B00Y16', ok: 1, o: 'rescued' });
    assert.equal(rec.offers.length, 1);
    assert.deepEqual(rec.offers[0].pieces.map((p) => p.item.name), ['Home Sword', 'Home Helm']);
    assert.equal(rec.offers[0].outcome, 'rescued');
    assert.equal(layer.take(rec.offers[0].id, 1).questKey, 'M0B00Y16|4|ql-1');
    assert.equal(rec.taken[0].name, 'Home Helm');
    assert.equal(layer.gearHeard(quest, { ok: true, gear: HOME_GEAR }), null, 'one answer, one offer');
  } finally {
    setQuestHome(null);
  }
});

test('ending gear under a home that gives none: nothing offered; claims off leaves the roll to the page (mutants: a refusal answered with the page\'s roll)', () => {
  setQuestHome(homeOf(null), { sd: '0123456789abcdef', n: 4 });
  try {
    const { layer, rec } = layerOf();
    for (const [i, answer] of [{ ok: true }, { ok: false, why: 'judge' }, null, { ok: true, gear: [{ item: 'x' }] }].entries()) {
      const quest = endedQuest('M0B00Y16', 'done', 10 + i, 4);
      assert.equal(layer.ending(quest), null);
      assert.equal(layer.gearHeard(quest, answer), null);
    }
    assert.equal(rec.offers.length, 0);
    const off = endedQuest('M0B00Y16', 'done', 20, 4);
    layer.ending(off);
    const own = layer.gearHeard(off, { ok: false, why: 'off' });
    assert.equal(own?.pieces.length, 3, 'the page\'s own three where the home keeps no quests');
  } finally {
    setQuestHome(null);
  }
  // no home, or a quest no home took: the page's roll, at once
  const { layer } = layerOf();
  assert.equal(layer.ending(endedQuest('M0B00Y16', 'done', 30))?.pieces.length, 3);
});
