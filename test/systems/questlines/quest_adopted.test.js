// A quest its home never took (src/systems/questHome.js questAdopted). A new character's start quest is begun as the
// game starts, before the page has heard its home: its commission was minted with no key and the home was told of no
// quest, so the letter the player picked up in Privateer's Hold was a piece with no source, and was taken back. Once
// a home is heard the machine has the quest taken: it draws a roll, its pieces carry the home's key, and the home's
// mint is laid over them. The second half plays the home's side: the start's script taken, its letter kept.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../../src/systems/quest/tables.js';
import { SPINE_CHECK_TICKS } from '../../../src/systems/quest/mainSpine.js';
import { setQuestHome, questAdopted, questMintLaid } from '../../../src/systems/questHome.js';
import { questKeyOf } from '../../../src/net/realm/questBook.js';
import { BAY_START_QUEST } from '../../../src/systems/starts/starts.js';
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
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set' : false;
const tick = () => new Promise((r) => setTimeout(r, 0));
const SEED = '0123456789abcdef';
/** A script's lines, a start's from its own folder, with the lines a headless machine cannot place left out. */
const lines = (/** @type {string} */ n) => rd(n.startsWith('_START') ? `src/systems/starts/quests/${n}.txt` : `vendor/dfu-quests/Quests/${n}.txt`).split(/\r?\n/).filter((l) => !/^\s*(place npc|create npc at|place foe|place item|reveal|create foe|pc at)/.test(l));
const deps = () => ({ nowSeconds: () => 1e6, raisedSeconds: () => 0, skySeconds: () => 100 * 86400 + 12 * 3600, sharedClock: () => true, showPopup() {}, isPlayerInTown: () => true, giveItemToPlayer() {}, getQuestSourceLines: lines });
const pieceOf = (/** @type {any} */ q, /** @type {string} */ sym) => [...q.resources.values()].find((r) => r?.isItem && r.symbol?.original === sym)?.daggerfallUnityItem ?? null;
/** The machine run `n` ticks, each given the time to settle what it asked. */
const run = async (/** @type {any} */ m, /** @type {number} */ n) => {
  for (let i = 0; i < n; i++) {
    m.tick();
    await tick();
  }
};

test('a start quest begun before its home was heard is taken once the home is: a roll drawn, its letter keyed, the home told once (mutants: never taken; a piece of the home\'s own print left with no key)', async () => {
  /** @type {string[]} */
  const asked = [];
  const session = { quest: async (/** @type {any} */ m) => (asked.push(`${m.k} ${m.s} n ${m.n}`), m.k === 'take' ? { ok: true, n: m.n + 1, gold: {}, items: { _commission_: { ...made } } } : { ok: true }) };
  const warn = console.warn;
  console.warn = () => {};
  /** @type {any} */
  let made = null;
  try {
    setQuestHome(null);
    const m = new QuestMachine(deps());
    const q = m.startQuestByName(BAY_START_QUEST);
    await run(m, 2);
    const letter = pieceOf(q, '_commission_');
    assert.ok(letter, 'the start mints its commission (guard)');
    assert.deepEqual([q.questRoll, letter.questKey, asked], [undefined, undefined, []], 'with no home heard: no roll, no key, nobody told');
    // the home's own mint of the letter: the same piece, so the same print
    made = structuredClone(letter);
    setQuestHome(session, { sd: SEED, n: 4 });
    await run(m, SPINE_CHECK_TICKS * 2 + 2);
    assert.equal(q.questRoll, 4, 'the next roll is drawn');
    assert.equal(pieceOf(q, '_commission_').questKey, questKeyOf(BAY_START_QUEST, 4, '_commission_'), 'the letter is the home\'s to prove');
    assert.deepEqual(asked, [`take ${BAY_START_QUEST} n 4`], 'told once, however long it runs');
    assert.equal(questAdopted(q), false, 'a quest with its roll is taken already');
    // the home's answer alone keys a piece of its own print
    const bare = pieceOf(q, '_commission_');
    delete bare.questKey;
    assert.equal(questMintLaid(q, {}, { _commission_: { ...made } }), 1);
    assert.equal(bare.questKey, questKeyOf(BAY_START_QUEST, 4, '_commission_'));
    // a quest that mints no piece draws no roll and is told to nobody
    const none = { questName: 'S0000977', resources: new Map() };
    assert.deepEqual([questAdopted(none), 'questRoll' in none], [false, false]);
    // and with no home heard nothing is asked
    setQuestHome(null);
    const lone = new QuestMachine(deps());
    const lq = lone.startQuestByName(BAY_START_QUEST);
    await run(lone, SPINE_CHECK_TICKS + 2);
    assert.deepEqual([lq.questRoll, asked.length], [undefined, 1]);
  } finally {
    console.warn = warn;
    setQuestHome(null);
  }
});

test('the home\'s side, played: the start\'s script is taken, and its commission told as the quest\'s piece is kept (the letter a player picks up in Privateer\'s Hold)', { skip, timeout: 180_000 }, async () => {
  const { ptrProcess } = await import('../../../tools/redteam.mjs');
  ptrProcess();
  const red = await import('../../../tools/lib/redHome.mjs');
  const { questBookHeld } = await import('../../../server/src/homeQuests.js');
  const realm = await red.openRealm({ arena2: /** @type {string} */ (ARENA2) });
  try {
    const x = await realm.character({ gold: 100 });
    const before = x.held();
    const took = await x.quest({ k: 'take', s: BAY_START_QUEST, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
    assert.equal(took?.ok, true, JSON.stringify(took).slice(0, 200));
    const letter = took.items?._commission_;
    assert.ok(letter && typeof letter.questKey === 'string', `the judge mints the commission with its key: ${JSON.stringify(letter).slice(0, 200)}`);
    const a = await x.pack({ as: [{ i: x.nextId(), k: 'quest', it: letter }] });
    assert.match(a?.rs?.[0]?.uid ?? '', /^[0-9a-f]{16}$/, JSON.stringify(a?.rs?.[0]));
    await x.checkpoint({ items: [...x.items(), { ...letter, uid: a.rs[0].uid }] });
    assert.equal(x.held().items, before.items + 1, 'the letter is in the pack the home holds');
    // the same letter told as a plain find, as the page told it before, is still refused: the key is what proves it
    const y = await realm.character({ gold: 100 });
    const { questKey: _k, ...plain } = letter;
    assert.equal((await y.pack({ as: [{ i: y.nextId(), k: 'find', it: plain }] }))?.rs?.[0]?.no, 'source');
  } finally {
    realm.release();
  }
});
