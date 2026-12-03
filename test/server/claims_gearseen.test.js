// A questline's ending gear is paid only on a step of the play the server sees itself: a kill, a dungeon, a building
// other than the questor's, or one of another town. A binding the server cannot see falls to the steps it sees on the
// way there; pieces a script asks held are asked of the home's copy; an ending with none stands on the quest's own
// reward steps, and where they show none it is watched, its gear once a character. An ending the server cannot tell
// from a better sibling is minted as that sibling. Over the real vault and judge, claims on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questGearOf, bestOf } from '../../game-server/src/questGear.js';
import { questLines, questRead } from '../../game-server/src/questRolls.js';
import { restoredSheet } from '../../game-server/src/character.js';
import { askQuestGear, heldWays } from '../../server/src/homeQuestGear.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questSeated, questBookOf, questWatchedFree, questWatchedPaid, QUEST_WATCHED_MAX } from '../../src/net/realm/questBook.js';
import { questEndingSteps, questRewardWays } from '../../src/systems/quest/questSteps.js';
import { sheetFor, SHEETS } from '../../src/systems/questlines/qlSheets.js';
import { payProfileOf } from '../../src/systems/questlines/qlRewards.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { SAVE_VERSION } from '../../src/systems/save/save.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { freshSave } from '../realmSeat.mjs';
import { standHome } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: {
      fetch: async (/** @type {Request} */ req) => {
        const bytes = new Uint8Array(await req.arrayBuffer());
        if (req.url.endsWith(STOCK_PATH)) return Response.json({ ok: true, got: JSON.parse(new TextDecoder().decode(bytes)).take.map(() => false) });
        return Response.json(judgeBody(bytes, judgeCtx).body);
      },
    },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const FEED = 'f'.repeat(16);
const GUILD = 'interior:m4326545.100';
const STORE = 'interior:m4326545.200';
const DEN = 'dungeon:m4326545.300';
/** A building of another town than the guild's. */
const FAR = 'interior:m4400017.100';
/** A courier's errand: carried to a person another town holds. */
const ERRAND = 'R0C10Y01';
/** The giant's quest: the giant slain and the merchant led to a store. */
const GIANT_Q = 'M0B00Y16';
/** The warriors' line's last step: told in a tavern. */
const LAST = 'QLWR04';

/** A character's home under claims on with script `s` taken in the guild, its pack `items`. @param {string} s */
async function stood(s, items = /** @type {any[]} */ ([])) {
  const H = await standHome('on', { goldPieces: 100, items, characterId: `c-${s.toLowerCase()}` });
  withJudge(H.env);
  let q = 0;
  let e = 0;
  await H.home._seat(GUILD, true);
  const n = questBookHeld(H.home.held)?.n ?? 0;
  /** The script taken again, on `home` over `ws`: answers the end's frame on ending `o`. */
  const again = async (/** @type {string} */ o, home = H.home, ws = H.ws) => {
    await H.send({ t: 'quest', q: ++q, k: 'take', s, n: questBookHeld(home.held)?.n ?? 0, f: 0, rp: 1000 }, ws, home);
    assert.equal(ws.last('quested').ok, true, JSON.stringify(ws.last('quested')));
    await H.send({ t: 'quest', q: ++q, k: 'end', s, ok: 1, o }, ws, home);
    return ws.last('quested');
  };
  await H.send({ t: 'quest', q: ++q, k: 'take', s, n, f: 0, rp: 1000 });
  assert.equal(H.ws.last('quested').ok, true, JSON.stringify(H.ws.last('quested')));
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++e, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const walk = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await H.home._seat(from, false);
    await H.home._seat(to, true);
  };
  const end = async (/** @type {string} */ o) => {
    await H.send({ t: 'quest', q: ++q, k: 'end', s, ok: 1, o });
    return H.ws.last('quested');
  };
  const pack = async (/** @type {any} */ it) => {
    await H.send({ t: 'pack', q: ++q, as: [{ i: U(++q), k: 'quest', it }] });
    return H.ws.last('packed').rs[0];
  };
  const inSave = (/** @type {any} */ it) => JSON.parse(H.home.held.save).items.some((/** @type {any} */ x) => printOf(x) === printOf(it));
  const checkpoint = () => H.checkpoint({ ...H.kept(), items: JSON.parse(H.home.held.save).items });
  return { H, n, killed, walk, end, pack, inSave, checkpoint, again };
}

/** Each ending's steps of script `s`, as the judge reads them. @param {string} s */
function stepsOf(s) {
  const sheet = /** @type {any} */ (sheetFor(s));
  const lines = /** @type {string[]} */ (questLines(s));
  const read = /** @type {any} */ (questRead({ s, sd: '0123456789abcdef', n: 1, lv: 5, f: 0, rp: 0 }));
  return { sheet, read, of: (/** @type {any} */ x) => questEndingSteps(lines, read.facts, x, x.id === (sheet.success ?? 'done')) };
}

test("gear seen, an honest courier: the errand carried to another town's building, the piece laid (mutants: a far seat not marked; the far atom unread)", async () => {
  const c = await stood(ERRAND);
  await c.walk(GUILD, FAR);
  await c.walk(FAR, GUILD);
  const r = await c.end('delivered');
  assert.equal(r.gear?.length, 3, JSON.stringify(r).slice(0, 200));
  const got = await c.pack(r.gear[0].item);
  assert.ok(got.uid, JSON.stringify(got));
  assert.ok(c.inSave(r.gear[0].item), 'laid at once: the far seat is held');
});

test('gear seen, an honest rescue and a questline\'s last step each get their gear (mutants: a seen step read as none)', async () => {
  const g = await stood(GIANT_Q);
  await g.walk(GUILD, DEN);
  await g.killed(16);
  await g.walk(DEN, STORE);
  await g.walk(STORE, GUILD);
  const rg = await g.end('rescued');
  assert.equal(rg.gear?.length, 3);
  assert.ok((await g.pack(rg.gear[2].item)).uid);
  assert.ok(g.inSave(rg.gear[2].item), 'the rescue laid');
  const l = await stood(LAST);
  await l.walk(GUILD, STORE);
  await l.walk(STORE, GUILD);
  const rl = await l.end('truth');
  assert.equal(rl.gear?.length, 3, JSON.stringify(rl).slice(0, 200));
  assert.ok((await l.pack(rl.gear[1].item)).uid);
  assert.ok(l.inSave(rl.gear[1].item), 'the last step laid');
});

test('gear seen, the errand ended at once: the piece kept and never laid, nor on a building of its own town (mutants: an unseen binding read as nothing asked; any building taken for a far one)', async () => {
  const c = await stood(ERRAND);
  const r = await c.end('delivered');
  const st = questBookHeld(c.H.home.held).t.find((/** @type {any} */ t) => t.s === ERRAND)?.st ?? {};
  assert.ok(Object.values(st).every((w) => Array.isArray(w) && w.length && w.every((t) => t.length)), `never an empty way: ${JSON.stringify(st)}`);
  // the one chosen is kept under its id to wait for its steps, never laid
  const got = r.gear?.[0] ? await c.pack(r.gear[0].item) : null;
  assert.ok(!got || got.uid, JSON.stringify(got));
  assert.equal((r.gear ?? []).some((/** @type {any} */ p) => c.inSave(p.item)), false, 'not laid at the end');
  await c.walk(GUILD, STORE);
  await c.walk(STORE, GUILD);
  await c.checkpoint();
  assert.equal((r.gear ?? []).some((/** @type {any} */ p) => c.inSave(p.item)), false, 'the destination never visited');
  // the errand played after all: the piece kept is laid
  await c.walk(GUILD, FAR);
  await c.checkpoint();
  assert.ok(r.gear?.[0] && c.inSave(r.gear[0].item), 'laid once the far building is sat in');
  // a building of the questor's own town sat in before the end is no delivery either
  const d = await stood(ERRAND);
  await d.walk(GUILD, STORE);
  await d.walk(STORE, GUILD);
  const rd = await d.end('delivered');
  assert.ok((await d.pack(rd.gear[0].item)).uid);
  await d.checkpoint();
  assert.equal(d.inSave(rd.gear[0].item), false, 'not laid on its own town');
});

test('gear seen, the plain ending the server cannot tell from the greater: minted as the greater, its tier and its pieces (mutants: the claimed ending\'s seed; its tier)', () => {
  const sheet = restoredSheet({ ...freshSave({ name: 'Aldric', characterId: 'c-least' }), v: SAVE_VERSION }, judgeCtx.spellsByIndex);
  const ask = (/** @type {string} */ o) => asOnlinePage(() => questGearOf(sheet, { s: ERRAND, sd: '0123456789abcdef', n: 3, o, lv: 10 }));
  const defied = ask('defied');
  const delivered = ask('delivered');
  assert.ok(defied?.pieces.length && delivered?.pieces.length);
  assert.deepEqual(defied.pieces.map((p) => printOf(p.item)), delivered.pieces.map((p) => printOf(p.item)));
  assert.deepEqual(defied.pieces.map((p) => p.tier), delivered.pieces.map((p) => p.tier));
  assert.deepEqual(delivered.steps, [['r']], 'on the claimed ending\'s own steps');
  // the giant's plain `left` asks one of another town where its greater ending asks a building: never told apart
  const { sheet: gs, of } = stepsOf(GIANT_Q);
  const left = gs.outcomes.find((/** @type {any} */ x) => x.id === 'left');
  const rescued = gs.outcomes.find((/** @type {any} */ x) => x.id === 'rescued');
  assert.equal(bestOf(gs, left, of(left), of).id, 'rescued');
  assert.equal(payProfileOf(bestOf(gs, left, of(left), of)).step, 1);
  // the greater keeps its own: a sibling paying less is never minted for it
  assert.equal(bestOf(gs, rescued, of(rescued), of), rescued);
  // a watched ending shows no play at all: never minted as a sibling the server sees
  assert.equal(bestOf(gs, left, [], of), left);
  // a sibling asking more than the claimed ending's play shows is no sibling
  const done = gs.outcomes.find((/** @type {any} */ x) => x.id === 'done');
  assert.equal(bestOf(gs, done, of(done), of), done);
});

test('gear seen, the reading: no ending\'s steps are empty, an unseen binding falls to the seen steps on its way (mutants: the strip kept; the bare task names unread; a piece given to a foe not its kill)', () => {
  for (const s of [ERRAND, GIANT_Q, LAST, 'N0B00Y06', 'R0C10Y02']) {
    const { sheet, of } = stepsOf(s);
    for (const o of sheet.outcomes ?? []) {
      const w = of(o) ?? [];
      assert.ok(w.every((t) => t.length && t.some((a) => /^(k\d+|b|r|d)$/.test(a))), `${s} ${o.id}: ${JSON.stringify(w)}`);
    }
  }
  assert.deepEqual(stepsOf(ERRAND).of({ id: 'delivered' }), [['r']]);
  // the mummy's wrappings are given to it: packing them is its kill
  const { sheet: ms, of: mo } = stepsOf('N0B00Y06');
  assert.ok(mo(ms.outcomes.find((/** @type {any} */ x) => x.id === 'done')).every((t) => t.some((a) => /^k\d+$/.test(a))));
  // the wood the script asks held, at the questor's seat: the home's copy holds it or not as the ending is told
  const { sheet: fw, of: fo } = stepsOf('FetchWood01');
  assert.deepEqual(fo(fw.outcomes.find((/** @type {any} */ x) => x.id === 'done')), [['h:9.1604.2', 'q']]);
  const { sheet: f4, of: f4o } = stepsOf('FetchWood04');
  assert.deepEqual(f4o(f4.outcomes.find((/** @type {any} */ x) => x.id === 'done')), [['h:9.1604.8', 'q']]);
  // a take's own reward steps never ask a piece held: the home holds those to its record, not to a copy at a moment
  assert.deepEqual(stepsOf('FetchWood01').read.steps, { _reward_: [[]] });
  // a script that truly shows the server no step: its ending answers no way
  const { sheet: ia, of: io } = stepsOf('QLIA01');
  assert.deepEqual(io(ia.outcomes.find((/** @type {any} */ x) => x.id === 'won')), []);
});

test('gear seen, an ending of no seen way of its own stands on the quest\'s reward steps, at its own step; one whose reward shows none mints nothing (mutants: the reward unread; a way of no play kept)', () => {
  const sheet = restoredSheet({ ...freshSave({ name: 'Aldric', characterId: 'c-reward' }), v: SAVE_VERSION }, judgeCtx.spellsByIndex);
  const ask = (/** @type {string} */ s, /** @type {string} */ o) => asOnlinePage(() => questGearOf(sheet, { s, sd: '0123456789abcdef', n: 3, o, lv: 10 }));
  const double = ask('N0B00Y09', 'double');
  const loyal = ask('N0B00Y09', 'loyal');
  assert.deepEqual([double?.steps, double?.pieces.length], [[['b']], 3]);
  assert.deepEqual(ask('L0A01L00', 'coin')?.steps, [['b'], ['k139']]);
  // each at its own step: two endings on one reward are not one mint
  assert.notDeepEqual(double?.pieces.map((p) => printOf(p.item)), loyal?.pieces.map((p) => printOf(p.item)));
  assert.deepEqual(ask('FetchWood01', 'done')?.steps, [['h:9.1604.2', 'q']]);
  assert.equal(ask('FetchWood01', 'done')?.watch, undefined);
  // one whose reward shows none is watched: its own gear on no way, never a better sibling's
  const heart = ask('QLTF03', 'heart');
  assert.deepEqual([heart?.steps, heart?.watch, heart?.pieces.length], [[], 1, 3]);
  const held = ask('QLTF03', 'held');
  assert.notDeepEqual(heart?.pieces.map((p) => printOf(p.item)), held?.pieces.map((p) => printOf(p.item)));
  assert.equal(ask('R0C10Y01', 'delivered')?.watch, undefined, 'a seen ending is never watched');
});

test('gear seen, an ending on its reward steps through the home: ended at once the piece is kept and never laid; laid once the reward\'s building is sat in', async () => {
  const c = await stood('A0C00Y00');
  const r = await c.end('done');
  assert.equal(r.gear?.length, 3, JSON.stringify(r).slice(0, 200));
  assert.ok((await c.pack(r.gear[0].item)).uid);
  await c.checkpoint();
  assert.equal(c.inSave(r.gear[0].item), false, 'nothing played: kept, not laid');
  await c.walk(GUILD, STORE);
  await c.checkpoint();
  assert.ok(c.inSave(r.gear[0].item), 'laid on the reward\'s step');
});

/** The gear endings that show the server no way of their own and stand on the quest's reward steps. */
const REWARD_ENDINGS = [
  'N0B00Y09 double', 'N0B00Y09 loyal', 'L0A01L00 coin', 'L0A01L00 offering', 'K0C00Y09 alive', 'A0C00Y00 done',
  'S0000011 barenziah', 'QLTF02 unwound', 'QLTF02 wound',
];
/** The gear endings held to pieces in the home's copy as they are told. */
const HELD_ENDINGS = ['FetchWood01 done', 'FetchWood02 done', 'FetchWood03 done', 'FetchWood04 done'];
/** The gear endings no step of whose play the server sees, nor of the quest's reward: watched, once a character. A
 *  change here is a change of what pays. */
const WATCHED_ENDINGS = [
  'M0B60Y10 quiet', 'M0B60Y10 reported', 'N0B40Y07 returned', 'N0B40Y07 burned', 'C0B00Y04 done', 'A0C00Y16 done',
  'A0C00Y17 defended', 'A0C00Y17 delivered', 'A0C41Y18 destroyed', 'RRMSTARM1 done', 'QLIA01 won', 'QLIA02 named',
  'QLIS02 delivered', 'QLIW02 done', 'QLOC02 sailed', 'QLTF01 met', 'QLTF03 heart', 'QLTF03 held',
];

test('gear seen, every sheet: which gear endings the server sees, which it mints as a better sibling, which stand on the reward (mutants: a clock read as nothing asked; a `not` in an `or` read so; a piece dropped in a place not read)', () => {
  const reward = [];
  const nothing = [];
  const held = [];
  let seen = 0;
  let raised = 0;
  const all = createHash('sha256');
  for (const sheet of /** @type {Map<string, any>} */ (SHEETS).values()) {
    const lines = questLines(sheet.quest);
    if (!lines) continue;
    const { of, read } = stepsOf(sheet.quest);
    for (const o of sheet.outcomes ?? []) {
      if (o.failure || payProfileOf(o).gear !== true) continue;
      const w = of(o);
      all.update(`${sheet.quest} ${o.id} ${JSON.stringify(w)}
`);
      if (!w?.length) {
        (questRewardWays(read.steps).length ? reward : nothing).push(`${sheet.quest} ${o.id}`);
        continue;
      }
      if (w.some((t) => t.some((a) => a.startsWith('h:')))) held.push(`${sheet.quest} ${o.id}`);
      else seen++;
      const best = bestOf(sheet, o, w, of);
      if (best !== o) raised++;
      assert.ok(payProfileOf(best).step >= payProfileOf(o).step, `${sheet.quest} ${o.id}: never less than its own`);
    }
  }
  assert.deepEqual(reward.sort(), [...REWARD_ENDINGS].sort());
  assert.deepEqual(nothing.sort(), [...WATCHED_ENDINGS].sort());
  assert.deepEqual(held.sort(), [...HELD_ENDINGS].sort());
  assert.equal(seen, 321);
  assert.equal(seen + held.length + reward.length + nothing.length, 352, 'every gear ending pays an honest play');
  assert.equal(raised, 34);
  // every gear ending's steps as read: a change to the reading or the scripts changes what each piece waits on
  assert.equal(all.digest('hex').slice(0, 16), '280fbfa8968206b4');
});

test('gear seen, a seat: a building of another town marks the far step, one of the take\'s own town only the building (mutants: the town not compared)', () => {
  const book = { sd: '0123456789abcdef', n: 2, t: [{ s: ERRAND, n: 1, at: 0, tr: GUILD }] };
  const near = /** @type {any} */ (questSeated(book, STORE));
  assert.equal(near.t[0].sb, 1);
  assert.equal(near.t[0].so, undefined);
  const far = /** @type {any} */ (questSeated(near, FAR));
  assert.equal(far.t[0].so, 1);
  assert.equal(/** @type {any} */ (questSeated(book, GUILD)).t[0].sb, undefined, "the questor's own seat is no step");
  assert.ok(questBookOf(far));
});

test('gear seen, the home: a judge answer with an empty way, or a way of no seen step, pays nothing (mutants: the guard dropped)', async () => {
  const env = (/** @type {any} */ steps) => ({
    GS_JUDGE_KEY: 'k'.repeat(40),
    GS_JUDGE_URL: 'http://judge.test',
    JUDGE: { fetch: async () => Response.json({ ok: true, steps, pieces: [{ item: { name: 'x' }, kind: 'weapon', tier: 'magic' }] }) },
  });
  const a = { s: ERRAND, sd: '0123456789abcdef', n: 1, o: 'delivered' };
  assert.equal(await askQuestGear(env([[]]), 'id', a, '{}'), null);
  assert.equal(await askQuestGear(env([['q']]), 'id', a, '{}'), null);
  assert.equal(await askQuestGear(env([['r'], ['i:_x_']]), 'id', a, '{}'), null);
  assert.ok(await askQuestGear(env([['r']]), 'id', a, '{}'));
  assert.deepEqual((await askQuestGear(env([['h:9.1604.2', 'q']]), 'id', a, '{}'))?.steps, [['h:9.1604.2', 'q']]);
  // watched: no way at all, said so; a watch word over steps leaves no way either
  const watched = (/** @type {any} */ steps) => ({ ...env(steps), JUDGE: { fetch: async () => Response.json({ ok: true, steps, watch: 1, pieces: [{ item: { name: 'x' }, kind: 'weapon', tier: 'magic' }] }) } });
  const w = await askQuestGear(watched([]), 'id', a, '{}');
  assert.deepEqual([w?.steps, w?.watch], [[[]], true]);
  assert.deepEqual((await askQuestGear(watched([['r']]), 'id', a, '{}'))?.steps, [[]]);
});

/** Wood bundles, `n` of them in one stack. @param {number} n */
const wood = (n) => ({ name: 'Wood Bundle', group: 'UselessItems2', templateIndex: 1604, stackCount: n, value: 1, weightInKg: 1 });

test('gear held, the wood: a finish holding the bundles the script asks gets its gear, laid at once; one without gets nothing (mutants: the count; the group; a quest piece or a summoned one counted)', async () => {
  const c = await stood('FetchWood01', [wood(2)]);
  assert.ok(JSON.parse(c.H.home.held.save).items.some((/** @type {any} */ x) => x.templateIndex === 1604), 'the home holds the wood');
  const r = await c.end('done');
  assert.equal(r.gear?.length, 3, JSON.stringify(r).slice(0, 200));
  assert.ok((await c.pack(r.gear[0].item)).uid);
  assert.ok(c.inSave(r.gear[0].item), 'laid: the wood held and the questor\'s seat');
  assert.equal(c.H.home.held.flags?.['watch-ending-gear'], undefined, 'a seen ending is no watched one');
  const none = await stood('FetchWood01');
  const rn = await none.end('done');
  assert.equal(rn.ok, true);
  assert.equal(rn.gear, undefined, 'no wood, no gear');
  const short = await stood('FetchWood04', [wood(7)]);
  assert.equal((await short.end('done')).gear, undefined, 'seven bundles of the eight asked');
});

test('gear held, the reading of the home\'s copy: a stack its size, rows added, the wagon counted, a quest\'s own or summoned piece none', () => {
  const ways = [['h:9.1604.2', 'q'], ['b']];
  assert.deepEqual(heldWays(ways, { items: [wood(1), wood(1)] }), [['q'], ['b']]);
  assert.deepEqual(heldWays(ways, { items: [wood(1)], wagonItems: [wood(1)] }), [['q'], ['b']]);
  assert.deepEqual(heldWays(ways, { items: [wood(1)] }), [['b']]);
  assert.deepEqual(heldWays(ways, { items: [{ ...wood(2), questItem: true }] }), [['b']]);
  assert.deepEqual(heldWays(ways, { items: [{ ...wood(2), timeForItemToDisappear: 5 }] }), [['b']]);
  assert.deepEqual(heldWays(ways, { items: [{ ...wood(2), group: 'UselessItems1' }] }), [['b']]);
  assert.deepEqual(heldWays(ways, { items: [{ ...wood(2), templateIndex: 1603 }] }), [['b']]);
  assert.deepEqual(heldWays(ways, null), [['b']]);
});

for (const [s, o] of [['QLIA01', 'won'], ['M0B60Y10', 'quiet']]) {
  test(`gear watched, ${s} ${o}: its gear the first time, flagged; taken and ended again none, nor after a restart (mutants: the mark unread; unkept; the flag)`, async () => {
    const c = await stood(s);
    const r = await c.end(o);
    assert.equal(r.gear?.length, 3, JSON.stringify(r).slice(0, 200));
    assert.ok((await c.pack(r.gear[0].item)).uid);
    assert.ok(c.inSave(r.gear[0].item), 'laid at once: no step is asked');
    assert.equal(c.H.home.held.flags?.['watch-ending-gear'], 1);
    assert.deepEqual(questBookHeld(c.H.home.held).eg, [`${s}|${o}`]);
    const r2 = await c.again(o);
    assert.equal(r2.ok, true);
    assert.equal(r2.gear, undefined, 'no second set');
    assert.equal(c.H.home.held.flags?.['watch-ending-gear-again'], 1);
    // the mark rides the record: a home started again over the same storage still holds it
    await c.H.home._flush?.();
    const back = await c.H.restart();
    assert.deepEqual(questBookHeld(back.home.held).eg, [`${s}|${o}`]);
    await back.home._seat(GUILD, true);
    assert.equal((await c.again(o, back.home, back.ws)).gear, undefined, 'none after the restart');
  });
}

test('gear watched, the mark: kept apart for each script and ending, cut to its most, never a malformed one', () => {
  let b = questWatchedPaid({ sd: '0123456789abcdef', n: 1 }, 'QLTF03', 'heart');
  assert.equal(questWatchedFree(b, 'QLTF03', 'heart'), false);
  assert.equal(questWatchedFree(b, 'QLTF03', 'held'), true);
  assert.equal(questWatchedFree(b, 'QLIA01', 'heart'), true);
  for (let i = 0; i < QUEST_WATCHED_MAX; i++) b = questWatchedPaid(b, `S${i}`, 'done');
  assert.equal(b?.eg?.length, QUEST_WATCHED_MAX);
  assert.equal(questWatchedFree(b, 'QLTF03', 'heart'), true, 'the oldest goes past the most');
  assert.equal(questWatchedFree(b, `S${QUEST_WATCHED_MAX - 1}`, 'done'), false);
  assert.deepEqual(questBookOf({ sd: '0123456789abcdef', eg: ['QLIA01|won', 'QLIA01|won', 'no bar', 'a|b|c', 7] })?.eg, ['QLIA01|won']);
});
