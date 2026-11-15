// The page's quests under its home (src/systems/questHome.js): a quest taken and ended is told, what the gold
// formula read goes with it, the next roll's number follows the home's, and the wiring that names quest gold and
// quest pieces to the home.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setQuestHome, questLeft, questTook, questOver, questRegardTold, _questRollNext } from '../../src/systems/questHome.js';
import { questFrameOk } from '../../src/net/realm/questBook.js';
import { Parser } from '../../src/systems/quest/parser.js';
import { questSource, loadTables } from '../qlSources.mjs';

const read = (/** @type {string} */ p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const SEED = '00000000000000aa';
/** A session that keeps each word and answers from `answers`, in order. */
const session = (/** @type {any[]} */ answers = []) => {
  /** @type {any[]} */
  const said = [];
  return { said, quest: async (/** @type {any} */ w) => (said.push(w), answers.shift() ?? { ok: false, why: 'timeout' }) };
};
const settle = async () => {
  for (let n = 0; n < 20; n++) await new Promise((r) => setImmediate(r));
};

test('quest home: a quest taken is told with what its gold was minted by, and the home\'s number is the next roll\'s', async () => {
  loadTables();
  const s = session([{ ok: true, n: 6, gold: { _gold_: 432 }, items: {} }, { ok: false, why: 'stale', n: 9 }]);
  setQuestHome(s, { sd: SEED, n: 5 });
  const guild = { guildGroup: 10, rank: 3, power: 61, isNonMember: false };
  const hooks = { playerLevel: () => 7, getGuild: (fid) => (fid === 41 ? guild : null), regionPriceAdjustment: () => 912.9 };
  const quest = new Parser().parse(questSource('M0B00Y16', true), 41, { hooks });
  assert.equal(quest.questRoll, 5);
  assert.equal(await questTook(quest), true);
  assert.deepEqual(s.said, [{ k: 'take', s: 'M0B00Y16', n: 5, f: 41, rp: 912, g: { gg: 10, rk: 3, pw: 61 } }]);
  assert.ok(questFrameOk({ q: 1, ...s.said[0] }), 'the word as the home reads it');
  assert.equal(_questRollNext(), 6);
  const gold = [...quest.resources.values()].find((r) => r.isItem && r.symbol.original === '_gold_');
  assert.equal(gold.daggerfallUnityItem.stackCount, 432, 'the home\'s coin is the quest\'s');
  // a quest the home did not take: its number is still the next roll's, and a non-member says no guild
  const other = new Parser().parse(questSource('K0C00Y00', true), 0, { hooks });
  assert.equal(other.questRoll, 6);
  assert.equal(await questTook(other), false);
  assert.deepEqual(s.said[1], { k: 'take', s: 'K0C00Y00', n: 6, f: 0, rp: 912 });
  assert.equal(_questRollNext(), 9);
  // its end
  questOver(quest);
  await settle();
  assert.deepEqual(s.said[2], { k: 'end', s: 'M0B00Y16', ok: 0 });
  // a session that left, a seed that is none, no home: nothing is told, and a quest mints on its own dice
  questLeft({});
  assert.equal(_questRollNext(), 9);
  questLeft(s);
  assert.equal(_questRollNext(), null);
  setQuestHome(s, { sd: 'not a seed', n: 1 });
  assert.equal(_questRollNext(), null);
  const free = new Parser().parse(questSource('M0B00Y16', true), 0, { hooks, rolls: () => 0.5 });
  assert.equal(await questTook(free), false);
  questOver(free);
  await settle();
  assert.equal(s.said.length, 3);
});

test("quest home: a questline's settled ending goes with the quest's end, and a script's line of regard is told as it ran; a word the home would not read is not sent (mutants: the ending not sent; the line not told)", async () => {
  const s = session();
  setQuestHome(s, { sd: SEED, n: 1 });
  questOver({ questName: 'M0B40Y05', questSuccess: true, ql: { outcome: 'peace' } });
  questOver({ questName: 'M0B40Y05', questSuccess: false, ql: { outcome: 'no such ending!' } });
  questRegardTold({ questName: 'C0B10Y15' }, '_questgiver_', 41, 7);
  questRegardTold({ questName: 'C0B10Y15' }, '_questgiver_', 41, 0);
  await settle();
  assert.deepEqual(s.said, [
    { k: 'end', s: 'M0B40Y05', ok: 1, o: 'peace' },
    { k: 'end', s: 'M0B40Y05', ok: 0 },
    { k: 'rep', s: 'C0B10Y15', p: '_questgiver_', f: 41, v: 7 },
  ]);
  for (const w of s.said) assert.ok(questFrameOk({ q: 1, ...w }), JSON.stringify(w));
  questLeft(s);
});

test('quest home: the wiring - every start and end tells the home, and quest gold and quest pieces are named to it', () => {
  const machine = read('src/systems/quest/machine.js');
  assert.match(machine, /this\.deps\.onQuestStarted\?\.\(quest\);\n\s+void questTook\(quest\);/, 'the one door every new quest starts through');
  assert.match(machine, /this\._reseatArrived\(quest\);[^\n]*\n\s+void questTook\(quest\);/, 'and a shared copy\'s arrival');
  assert.match(machine, /this\.deps\.onQuestEnded\?\.\(quest\);\n\s+questOver\(quest\);/);
  assert.match(machine, /addGold: \(amount, from\) => this\.deps\.addGold\?\.\(amount, from\),/);
  assert.match(read('src/scenes/quest/questBridge.js'), /addGold: \(n, from\) => ctx\.addGold\?\.\(n, from\),/);
  assert.match(read('src/systems/quest/actions.js'), /hooks\?\.addGold\?\.\(amount, dfItem\.questKey \?\? this\.parentQuest\);/);
  assert.match(read('src/scenes/world.js'), /addGold: \(n, q\) => addGold\(playerEntity, n, questGold\(n, q\)\),/, 'the host hands the key on as it stood');
  assert.match(read('src/systems/item/itemTransfer.js'), /addGoldPieces\(entity, coin\.stackCount \?\? 1, fromLocal \|\| isOwnStorage\(from\) \? 'told' : coinTaken\(coin, item\)\);/);
  const watch = read('src/systems/packWatch.js');
  assert.equal(watch.split("k: proof?.k ?? (from ? 'pile' : typeof it.questKey === 'string' ? 'quest' : 'find'),").length, 3, 'a single piece and a stack, where no proof names its kind');
  const host = read('src/scenes/realmHomeHost.js');
  assert.match(host, /setQuestHome\(boot\.claims === 'on' \|\| boot\.claims === 'log' \? s : null, boot\.qs\);/);
  assert.match(host, /questLeft\(s\);/);
  const home = read('src/systems/realmHome.js');
  assert.match(home, /link\.send\(\{ t: 'quest', q, \.\.\.word \}\);/);
  assert.match(home, /qs: f\.qs \?\? null/);
});
