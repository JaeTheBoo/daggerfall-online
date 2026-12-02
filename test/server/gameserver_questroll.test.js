// A quest's items minted by the judge (game-server/src/questRolls.js): the game's own Item on a home's seed, the
// same items the page mints on that seed, from scripts read off the disk as the page reads them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questLines, questMinted } from '../../game-server/src/questRolls.js';
import { QUEST_ROLL_KIND } from '../../src/net/realm/questBook.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { Parser } from '../../src/systems/quest/parser.js';
import { setQuestHome, questMintLaid } from '../../src/systems/questHome.js';
import { questAskOf } from '../../server/src/homeQuests.js';
import { QUEST_FILES, questSource, loadTables } from '../qlSources.mjs';
import { magicWithoutFiles } from '../magicStandIn.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
// an artifact is minted off MAGIC.DEF: with no game files, DFU's own table stands in for it
magicWithoutFiles();
const judged = (/** @type {any} */ body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx).body;
const SEED = '00000000000000aa';
const ask = (s, more = {}) => ({ k: QUEST_ROLL_KIND, s, sd: SEED, n: 3, lv: 7, f: 0, rp: 1000, ...more });

test('quest roll: the judge reads every script as the page reads it', () => {
  loadTables();
  let n = 0;
  for (const f of QUEST_FILES.values()) {
    assert.deepEqual(questLines(f.name), questSource(f.name, true), f.name);
    n++;
  }
  assert.ok(n >= 308, `${n} scripts`);
  assert.equal(questLines('NO_SUCH_QUEST'), null);
});

test('quest roll: a script\'s gold and pieces are minted on the seed, the same every time', () => {
  const a = judged(ask('M0B00Y16'));
  assert.equal(a.ok, true);
  assert.deepEqual(Object.keys(a.gold), ['_gold_']);
  assert.ok(a.gold._gold_ >= 300 && a.gold._gold_ <= 801, `the formula at level 7: ${a.gold._gold_}`);
  assert.equal(a.items._magic_.questKey, 'M0B00Y16|3|_magic_');
  const b = judged(ask('M0B00Y16'));
  assert.deepEqual([b.gold, printOf(b.items._magic_)], [a.gold, printOf(a.items._magic_)], 'the same roll');
  assert.notDeepEqual(judged(ask('M0B00Y16', { n: 4 })).gold, a.gold, 'the next roll is another draw');
  assert.notDeepEqual(judged(ask('M0B00Y16', { sd: '00000000000000ab' })).gold, a.gold, 'another home, another draw');
  // a script's own purse is its script's
  assert.equal(judged(ask('S0000008')).gold.totemReward1, 25_000);
  // an artifact is the one its script names
  assert.equal(judged(ask('10C00Y00')).items._artifact_.name, 'Ring of Khajiit');
  // a guild's member is paid by its rank and the guild's power, a higher level more
  const ranked = judged(ask('M0B00Y16', { f: 41, g: { gg: 10, rk: 9, pw: 100 } }));
  assert.ok(ranked.gold._gold_ > a.gold._gold_ * 2, `${ranked.gold._gold_} against ${a.gold._gold_}`);
  assert.ok(judged(ask('M0B00Y16', { lv: 19 })).gold._gold_ > a.gold._gold_);
  // what it cannot read
  assert.deepEqual(judged(ask('NO_SUCH_QUEST')), { ok: false, why: 'script' });
  for (const bad of [ask('M0B00Y16', { sd: 'x' }), ask('M0B00Y16', { n: -1 }), ask('bad name'), ask('M0B00Y16', { g: { gg: 1, rk: 10, pw: 1 } }), ask('M0B00Y16', { rp: 99_999 })])
    assert.deepEqual(judged(bad), { ok: false, why: 'shape' }, JSON.stringify(bad));
});

test('quest roll: the page mints the same items on the same seed, and takes the home\'s where they differ', () => {
  loadTables();
  const hooks = { playerLevel: () => 7, getGuild: () => null, regionPriceAdjustment: () => 1000 };
  /** A session that answers nothing: only the seed matters here. */
  setQuestHome({ quest: async () => ({ ok: false }) }, { sd: SEED, n: 3 });
  try {
    for (const name of ['M0B00Y16', 'S0000008', '10C00Y00', 'A0C00Y00', 'K0C00Y00', 'N0B00Y08']) {
      const minted = questMinted(ask(name));
      const quest = new Parser().parse(questSource(name, true), 0, { hooks });
      assert.equal(quest.questRoll, 3, `${name}: the roll the page held`);
      let items = 0;
      for (const r of quest.resources.values()) {
        if (!r.isItem || !r.daggerfallUnityItem) continue;
        const sym = r.symbol.original;
        items++;
        assert.equal(r.daggerfallUnityItem.questKey, `${name}|3|${sym}`, `${name} ${sym}: the key`);
        if (sym in minted.gold) assert.equal(r.daggerfallUnityItem.stackCount, minted.gold[sym], `${name} ${sym}: the coin`);
        else assert.equal(printOf(r.daggerfallUnityItem), printOf(minted.items[sym]), `${name} ${sym}: the piece`);
      }
      assert.equal(items, Object.keys(minted.gold).length + Object.keys(minted.items).length, `${name}: every item`);
      // nothing to lay where the two agree
      assert.equal(questMintLaid(quest, minted.gold, minted.items), 0, name);
    }
    // where the page's own files made another piece, the home's is laid over it in the same record
    const quest = new Parser().parse(questSource('M0B00Y16', true), 0, { hooks });
    const magic = [...quest.resources.values()].find((r) => r.isItem && r.symbol.original === '_magic_');
    const gold = [...quest.resources.values()].find((r) => r.isItem && r.symbol.original === '_gold_');
    const rec = magic.daggerfallUnityItem;
    Object.assign(rec, { uid: 'ab'.repeat(8), equipSlot: 4 });
    const other = { ...structuredClone(rec), name: 'Another Piece', value: 4321, uid: undefined, questUID: 999 };
    assert.equal(questMintLaid(quest, { _gold_: 555 }, { _magic_: other }), 2);
    assert.equal(magic.daggerfallUnityItem, rec, 'the record is the same one');
    assert.deepEqual([rec.name, rec.value, rec.uid, rec.equipSlot, rec.questKey], ['Another Piece', 4321, 'ab'.repeat(8), 4, 'M0B00Y16|3|_magic_']);
    assert.equal(gold.daggerfallUnityItem.stackCount, 555);
    // gold already paid is left as it was paid
    gold.goldPaid = true;
    assert.equal(questMintLaid(quest, { _gold_: 777 }, {}), 0);
  } finally {
    setQuestHome(null);
  }
  // with no home a quest mints on its own dice, and carries no key
  const free = new Parser().parse(questSource('M0B00Y16', true), 0, { hooks, rolls: () => 0.5 });
  assert.equal([...free.resources.values()].some((r) => r.daggerfallUnityItem?.questKey), false);
  assert.equal(free.questRoll, undefined);
});

test('quest roll: a woman\'s quest mints the pieces her own page mints, and the home says her gender as her save holds it', () => {
  loadTables();
  const hooks = { playerLevel: () => 7, getGuild: () => null, regionPriceAdjustment: () => 1000, playerGender: () => 'female' };
  setQuestHome({ quest: async () => ({ ok: false }) }, { sd: SEED, n: 3 });
  try {
    for (const name of ['M0B00Y16', '10C00Y00', 'N0B00Y08']) {
      const minted = questMinted(ask(name, { gd: 1 }));
      const quest = new Parser().parse(questSource(name, true), 0, { hooks });
      for (const r of quest.resources.values()) {
        if (!r.isItem || !r.daggerfallUnityItem || r.symbol.original in minted.gold) continue;
        assert.equal(printOf(r.daggerfallUnityItem), printOf(minted.items[r.symbol.original]), `${name} ${r.symbol.original}`);
      }
      assert.equal(questMintLaid(quest, minted.gold, minted.items), 0, `${name}: nothing to lay over her page's own`);
    }
  } finally {
    setQuestHome(null);
  }
  assert.deepEqual(judged(ask('M0B00Y16', { gd: 2 })), { ok: false, why: 'shape' });
  const book = { sd: SEED };
  const m = { s: 'M0B00Y16', n: 3, f: 0, rp: 1000 };
  assert.equal(questAskOf(m, book, { gender: 'female' }, 7).gd, 1);
  assert.equal('gd' in questAskOf(m, book, { gender: 'male' }, 7), false);
  assert.equal('gd' in questAskOf(m, book, null, 7), false);
});
