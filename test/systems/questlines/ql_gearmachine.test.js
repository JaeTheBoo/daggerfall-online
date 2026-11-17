// The home's ending gear through the page's REAL quest machine: a Fighters Guild quest (M0B00Y15) taken under a home,
// its foes dead and its questor clicked, so its script gives the reward and ends in one task. The machine must hand
// the home's answer to the quest's end to the questlines (the quest's `questGear` hook), or the three pieces the home
// minted are never offered. The reward itself goes to the host's reward door at the script's `give pc`, so the quest's
// end is told to the home before any claim for its gold: the order the home's book is held to
// (test/server/claims_questend.test.js). test/systems/questlines/ql_homegear.test.js holds the layer alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { Symbol as QS } from '../../../src/systems/quest/symbol.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { QUESTLINES_PREF } from '../../../src/systems/questlines/qlLaw.js';
import { createQuestlines } from '../../../src/systems/questlines/qlLayer.js';
import { setQuestHome, questHomeHolds } from '../../../src/systems/questHome.js';
import { questDataOnThisClock } from '../../../src/systems/quest/questStamps.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { loadTables } from '../../qlSources.mjs';

const ROOT = fileURLToPath(new URL('../../..', import.meta.url));
const rd = (/** @type {string} */ p) => readFileSync(join(ROOT, p), 'utf8').replace(/^﻿/, '');
{
  /** @type {Record<string, string>} */
  const sources = {};
  for (const f of readdirSync(join(ROOT, 'vendor/dfu-quests/Tables'))) if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = rd(join('vendor/dfu-quests/Tables', f));
  loadQuestTables(sources);
}
loadTables();
setPref(QUESTLINES_PREF, true);
const NAME = 'M0B00Y15';
const tick = () => new Promise((r) => setTimeout(r, 0));

test('ending gear through the machine: the home\'s answer to a real quest\'s end is offered as its three pieces, and the end is told before the reward is claimed (mutants: the machine\'s questGear hook gone)', async () => {
  const skills = new Array(35).fill(20);
  skills[SKILLS.LongBlade] = 70;
  const entity = { level: 3, goldPieces: 50, items: [], skillUses: [], skills, career: { weaponArmorShieldsBitfield: 0, forbiddenMaterialsFlags: 0 } };
  /** @type {string[]} what the page did, in order */
  const did = [];
  /** @type {any[]} */
  const offers = [];
  const gear = [0, 1, 2].map((i) => ({ item: { group: 'Weapons', templateIndex: 115, name: `Home piece ${i}`, questKey: `${NAME}|1|ql-${i}`, isIdentified: true }, kind: 'weapon', tier: 'rare' }));
  const session = {
    quest: async (/** @type {any} */ m) => {
      did.push(`${m.k} ${m.s}${m.k === 'end' ? ` ${m.o} ok ${m.ok}` : ''}`);
      return m.k === 'take' ? { ok: true, n: m.n + 1, gold: { _reward_: 110 }, items: {} } : { ok: true, gear };
    },
  };
  setQuestHome(session, { sd: '0123456789abcdef', n: 1 });
  const now = { s: 1e6 };
  /** @type {any} */
  let layer = null;
  const deps = {
    nowSeconds: () => now.s, raisedSeconds: () => 0, skySeconds: () => 100 * 86400 + 12 * 3600, sharedClock: () => true,
    showPopup() {}, isPlayerInTown: () => true, giveItemToPlayer() {},
    addGold: (/** @type {number} */ amount) => did.push(`gold ${amount} claimed`),
    offerReward: (/** @type {any} */ _q, /** @type {any} */ item) => did.push(`reward of ${item?.stackCount} gold offered`),
    questlinesStamp: (/** @type {any} */ q) => layer?.stamp(q) ?? null,
    questReward: (/** @type {any} */ q, /** @type {any} */ item, /** @type {any} */ resource) => layer?.reward(q, item, resource) ?? null,
    questEnding: (/** @type {any} */ q) => layer?.ending(q) ?? null,
    questGear: (/** @type {any} */ q, /** @type {any} */ answer) => layer?.gearHeard(q, answer) ?? null,
    getQuestSourceLines: (/** @type {string} */ n) => rd(`vendor/dfu-quests/Quests/${n}.txt`).split(/\r?\n/).filter((l) => !/^\s*(place npc|create npc at|place foe|place item|reveal|create foe)/.test(l)),
  };
  const machine = new QuestMachine(deps);
  layer = createQuestlines({
    machine,
    ctx: { playerEntity: entity, onQuestlineOffer: (/** @type {any} */ o) => offers.push(o), offerReward: () => {}, changeReputation: () => {}, changeLegalRep: () => {}, addHUDText: () => {} },
  });
  const warn = console.warn;
  const say = console.log;
  console.warn = () => {};
  console.log = () => {};
  try {
    const q = machine.startQuestByName(NAME);
    const step = async (/** @type {number} */ n) => {
      for (let i = 0; i < n; i++) {
        now.s += 60;
        machine.tick();
        await tick();
      }
    };
    await step(2);
    assert.equal(q.questRoll, 1, 'taken under the home (guard)');
    // a quest loaded again is still the home's: its roll rides its save, so the page rolls no gear of its own for it;
    // a copy another holder sent is not
    const data = q.getSaveData();
    assert.equal(data.questRoll, 1);
    const loaded = new QuestMachine(deps);
    loaded.restoreSaveData(machine.getSaveData());
    const again = [...loaded.quests.values()].find((x) => x.questName === NAME);
    assert.deepEqual([again?.questRoll, questHomeHolds(again)], [1, true], 'loaded again, it is still the home\'s');
    assert.equal('questRoll' in questDataOnThisClock(data, 1e6, 1e6), false, 'a copy another holder sent carries no roll');
    for (const t of ['_mondead_', '_qgclicked_']) {
      q.startTask(new QS(t));
      await step(2);
    }
    await step(4);
    assert.deepEqual([q.questSuccess, q.questTombstoned, q.ql?.outcome], [true, true, 'done'], 'the quest ran to its end (guard)');
  } finally {
    console.warn = warn;
    console.log = say;
    setQuestHome(null);
  }
  assert.deepEqual(did, [`take ${NAME}`, 'reward of 110 gold offered', `end ${NAME} done ok 1`], 'the end is told before any claim for the gold');
  assert.equal(offers.length, 1, 'the home\'s gear is offered');
  assert.deepEqual(offers[0].pieces.map((/** @type {any} */ p) => p.item.name), ['Home piece 0', 'Home piece 1', 'Home piece 2']);
});
