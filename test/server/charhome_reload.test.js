// A page load on a character its home still holds (server/src/homeReload.js): the judge boots the record again, so a
// law that changed while the character was online reaches it. Over the real vault, home and judge; the socket and the
// home's storage are faked (test/homeHarness.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Character } from '../../server/src/characterHome.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { FORTIFY_PER_LEVEL_MAX } from '../../src/systems/spell/spellMaker.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome, fakeState, fakeSocket, skew } from '../homeHarness.mjs';

await judgeSetup();
/** The game server's judge with no stock record on file: a made spell needs none. */
const judgeContext = { spellsByIndex: new Map() };
const realJudge = (/** @type {any} */ body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeContext).body;

const MADE_INDEX = -7;
const LUCK_SUBTYPE = 6;
const emptyEffect = { type: -1, subType: -1 };
/** A made Fortify Luck that gives `perLevel` points a level, as a book keeps it. @param {number} perLevel */
const fortifySpell = (perLevel) => ({
  name: 'Old Luck',
  element: 4,
  rangeType: 0,
  icon: 1,
  cost: 0,
  index: MADE_INDEX,
  custom: true,
  effects: [
    {
      type: 9,
      subType: LUCK_SUBTYPE,
      durationBase: 1,
      durationMod: 60,
      durationPerLevel: 1,
      chanceBase: 1,
      chanceMod: 1,
      chancePerLevel: 1,
      magnitudeBaseLow: 1,
      magnitudeBaseHigh: 1,
      magnitudeLevelBase: perLevel,
      magnitudeLevelHigh: perLevel,
      magnitudePerLevel: 1,
    },
    emptyEffect,
    emptyEffect,
  ],
});
/** What the judge needs of a save to restore it, beside a fresh one. */
const MAKEUP = { race: 'breton', reflexes: 2, masteredSkills: [], arcanePath: null, pathPrompted: false };
const pointsPerLevel = (/** @type {any} */ save) => save.spells.map((/** @type {any} */ spell) => spell.effects[0].magnitudeLevelHigh);

/**
 * A character online since before the limit: checked out with no judge to boot it, its book past the limit, and then
 * the judge stood behind its home, answering by `answer`. `load` is a page's load on the same home, and `asks` lists
 * the kinds of act the judge heard.
 * @param {(body: any) => any} [answer]
 */
async function onlineBeforeTheLimit(answer = realJudge) {
  const stood = await standHome(null, { ...MAKEUP, spells: [fortifySpell(100)], lastMadeIndex: MADE_INDEX });
  /** @type {string[]} */
  const asks = [];
  Object.assign(stood.env, {
    GS_JUDGE_KEY: 'judge-key-for-the-reload',
    JUDGE: {
      fetch: async (/** @type {Request} */ request) => {
        const body = await request.json();
        asks.push(body.k);
        return Response.json(answer(body));
      },
    },
  });
  const load = async (hello = {}, home = stood.home, state = stood.state) => {
    const ws = fakeSocket(state, stood.a.character);
    skew.ms += 1000;
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await stood.mint(), ...hello }));
    return ws;
  };
  return { ...stood, asks, load };
}
/** The save a page was handed, out of its `ready` frames. @param {any} ws */
const handed = (ws) => JSON.parse(ws.all('ready').map((/** @type {any} */ frame) => frame.d).join(''));

test('home reload: a page that loads on a held character plays a record booted again, its old made spell brought to the limit under the same index, and the home keeps it', async () => {
  const { home, state, env, asks, load, kept, a } = await onlineBeforeTheLimit();
  assert.deepEqual(pointsPerLevel(kept()), [100], 'held as it was checked out');
  const ws = await load();
  assert.deepEqual(asks, ['boot'], 'one boot for the load');
  const save = handed(ws);
  assert.deepEqual(pointsPerLevel(save), [FORTIFY_PER_LEVEL_MAX]);
  assert.deepEqual([save.spells[0].name, save.spells[0].index], ['Old Luck', MADE_INDEX], 'the hotbar still names it');
  assert.deepEqual(pointsPerLevel(kept()), [FORTIFY_PER_LEVEL_MAX]);
  assert.equal(home.held.dirty, true, 'and it goes to the vault');
  // a home back from its storage holds the booted record too
  const again = fakeState(state.store);
  const back = new Character(again, env);
  await load({ ca: 0 }, back, again);
  assert.equal(back.held.id, a.character);
  assert.deepEqual(pointsPerLevel(JSON.parse(back.held.save)), [FORTIFY_PER_LEVEL_MAX]);
});

test("home reload: a reconnect boots nothing, so the book stays the one its page plays", async () => {
  const { home, asks, load, kept } = await onlineBeforeTheLimit();
  const ws = await load({ ca: home.held.owned.tn });
  assert.equal(ws.all('ready').length > 0, true);
  assert.deepEqual(asks, []);
  assert.deepEqual(pointsPerLevel(kept()), [100]);
});

test('home reload: the coin that waits at the home is in the save the judge reads, and is counted once', async () => {
  /** @type {any[]} */
  const read = [];
  const { home, load, kept } = await onlineBeforeTheLimit((body) => {
    read.push(body.save.goldPieces);
    return realJudge(body);
  });
  const before = kept().goldPieces;
  home.held.owned.pc = 25;
  const ws = await load();
  assert.deepEqual(read, [before + 25]);
  assert.deepEqual([handed(ws).goldPieces, kept().goldPieces, home.held.owned.pc], [before + 25, before + 25, 0]);
});

test('home reload: the marks a boot puts on the clock stand on the held clock, beside its own time', async () => {
  const { home, load, kept } = await onlineBeforeTheLimit();
  assert.equal(home.held.heldClock.dx, undefined, 'the checkout had no judge to cross the deeds');
  home.held.heldClock = { ...home.held.heldClock, minutes: 40 };
  await load();
  assert.deepEqual([home.held.heldClock.dx, kept().held.dx], [1, 1]);
  assert.ok(home.held.heldClock.minutes >= 40);
});

test('home reload: a boot that lowers the level lowers the tile, so the vault is told no level the save lacks', async () => {
  const { home, load } = await onlineBeforeTheLimit((body) => (body.k === 'boot' ? { ok: true, set: { level: 2 } } : { ok: false, why: 'x' }));
  home.held.summary = { ...home.held.summary, level: 9 };
  await load();
  assert.equal(home.held.summary.level, 2);
});

test('home reload: a boot that moves nothing writes nothing, so the save keeps the sequence an unsent copy builds on', async () => {
  const { home, asks, load, kept } = await onlineBeforeTheLimit();
  await load();
  home.held.dirty = false;
  const booted = kept();
  await load();
  assert.deepEqual(asks, ['boot', 'boot']);
  assert.deepEqual([home.held.dirty, kept()], [false, booted]);
});

test('home reload: a judge away, or one that refuses the record, leaves it as the home holds it, and the page plays', async () => {
  for (const [why, asked] of /** @type {const} */ ([['judge', 1], ['save', 2]])) {
    const { home, asks, load, kept } = await onlineBeforeTheLimit(() => ({ ok: false, why }));
    const ws = await load();
    assert.equal(asks.length, asked, why);
    assert.deepEqual([ws.closed, pointsPerLevel(handed(ws)), pointsPerLevel(kept())], [null, [100], [100]], why);
    assert.ok(home.held, `${why}: still held`);
  }
});

test('home reload: a save that moved while the judge read it stands', async () => {
  /** @type {any} */
  let stood = null;
  stood = await onlineBeforeTheLimit((body) => {
    stood.home.held.save = JSON.stringify({ ...JSON.parse(stood.home.held.save), goldPieces: 7 });
    return realJudge(body);
  });
  const ws = await stood.load();
  assert.deepEqual([handed(ws).goldPieces, pointsPerLevel(handed(ws))], [7, [100]]);
});
