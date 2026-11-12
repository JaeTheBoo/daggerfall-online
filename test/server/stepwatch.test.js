// The relay's step watch (server/src/stepWatch.js) against a real home: a room's poses judged, what they came to told
// to the character's home, and the home keeping it as flags. Nothing is refused or pulled back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { watchStep, _stepsWaiting, STEP_TELL_MS } from '../../server/src/stepWatch.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { PACE_KIND, STEP_MPS, STEP_HEADROOM, STEP_PACE_MS, STEP_GRACE_MS, stepCeilings } from '../../src/net/realm/stepLaw.js';
import { FIRM_NODES, START_KEYS } from '../../src/net/firmament/firmamentTree.js';
import { packTree, unpackTree, treeStats } from '../../src/net/firmament/firmamentLaw.js';
import { worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { standHome } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const pose = (x, more = {}) => ({ x, y: 0, z: 0, ...more });
const judgeCtx = await judgeSetup();
const judged = (/** @type {any} */ body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx).body;
/** The real judge behind a home's environment, as the relay reaches the game server's. */
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
/** One internal ask of a character's home, as a room makes it. */
const ask = async (/** @type {any} */ H, /** @type {any} */ m) =>
  (await H.env.CHARACTERS.get(H.a.character).fetch(new Request(`https://home/char/${H.a.character}`, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: H.env.VAULT_KEY }, body: JSON.stringify(m) }))).json();
/** Every star of the sign `start` opens. */
const starsOf = (/** @type {string} */ start) => [...FIRM_NODES.keys()].filter((k) => k !== start && k.startsWith(`${start.split('.')[0]}.`));

test('step watch: a town\'s poses are judged, the counts are told to the home at most once a while, and the home keeps them as flags', async () => {
  const H = await standHome('log');
  H.env.MOVES = 'log';
  const room = { env: H.env };
  const a = { key: 'town:5:7', ci: H.a.character };
  const ws = {};
  watchStep(room, ws, a, pose(0), 1000);
  watchStep(room, ws, a, pose(10), 2000);
  await settle();
  assert.deepEqual([_stepsWaiting(ws).f, H.home.held.flags ?? null], [0, null], 'an honest run tells nothing');
  // ten times a run: held its while with nothing pulled back (the state stands where the pose says), then counted
  // and told at once
  watchStep(room, ws, a, pose(170), 3000);
  await settle();
  assert.deepEqual([H.home.held.flags ?? null, _stepsWaiting(ws).held.length, _stepsWaiting(ws).state.x], [null, 1, 170]);
  watchStep(room, ws, a, pose(171), 3000 + STEP_GRACE_MS);
  await settle();
  assert.deepEqual([H.home.held.flags, _stepsWaiting(ws).held.length], [{ 'log-step-jump': 1 }, 0]);
  // inside the wait between two tells the counts gather; the first pose after it tells them
  watchStep(room, ws, a, pose(251), 4000 + STEP_GRACE_MS);
  watchStep(room, ws, a, pose(9000, { jp: 2 }), 5000 + STEP_GRACE_MS);
  watchStep(room, ws, a, pose(9001), 4000 + 2 * STEP_GRACE_MS);
  await settle();
  assert.deepEqual([H.home.held.flags, _stepsWaiting(ws).f, _stepsWaiting(ws).d], [{ 'log-step-jump': 1 }, 1, 1]);
  watchStep(room, ws, a, pose(9002), 3000 + STEP_GRACE_MS + STEP_TELL_MS);
  await settle();
  assert.deepEqual(H.home.held.flags, { 'log-step-jump': 1, 'log-step-fast': 1, 'log-step-told': 1 });
  assert.deepEqual([_stepsWaiting(ws).f, _stepsWaiting(ws).d], [0, 0]);
});

test('step watch: off unless the setting says log, and only a realm character\'s place room or the cell that covers its pose', async () => {
  const H = await standHome('log');
  const a = { key: 'town:5:7', ci: H.a.character };
  const far = (room, ws, at = a) => {
    watchStep(room, ws, at, pose(0), 1000);
    watchStep(room, ws, at, pose(9000), 2000);
    return _stepsWaiting(ws);
  };
  assert.equal(far({ env: H.env }, {}), null, 'the setting unset');
  H.env.MOVES = 'on';
  assert.equal(far({ env: H.env }, {}), null, 'a value the watch does not know');
  H.env.MOVES = 'log';
  assert.equal(far({ env: H.env }, {}, { ...a, key: 'chat:general' }), null, 'no place');
  assert.equal(far({ env: H.env }, {}, { key: a.key, ci: 'someone' }), null, 'no realm character');
  assert.equal(far({ env: H.env, _relayCfg: { moves: 'off' } }, {}), null, 'the hub\'s word stands over the var');
  // a world cell: its x and z are the map's units, and a halo's socket (the pose stands outside its cover) is not watched
  const cell = worldRoom(200, 200);
  const at = (px) => ({ x: px * PIXEL_UNITS + 100, y: 0, z: (499 - 200) * PIXEL_UNITS + 100 });
  const mine = {};
  watchStep({ env: H.env }, mine, { key: cell, ci: H.a.character }, at(200), 1000);
  watchStep({ env: H.env }, mine, { key: cell, ci: H.a.character }, { ...at(200), x: at(200).x + 400 }, 2000);
  assert.deepEqual([_stepsWaiting(mine).f, _stepsWaiting(mine).j], [0, 0], 'ten metres in a second, in units');
  const halo = {};
  watchStep({ env: H.env }, halo, { key: cell, ci: H.a.character }, at(900), 1000);
  assert.equal(_stepsWaiting(halo), null);
  await settle();
  assert.equal(H.home.held.flags ?? null, null);
});

test('step watch: a character is held to its own pace - the judge reads it off the save the home holds and the sky the vault keeps', async () => {
  // a save a page writes, which the judge restores as a seat's record
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  sheet.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  sheet.stats.speed = 55;
  const H = await standHome('log', snapshotPlayer(sheet));
  H.env.MOVES = 'log';
  withJudge(H.env);
  const room = { env: H.env };
  const a = { key: 'town:5:7', ci: H.a.character };
  const ws = {};
  const own = judged({ id: H.a.character, k: PACE_KIND, save: H.kept() });
  assert.ok(own.ok && own.foot * STEP_HEADROOM < STEP_MPS.foot - 4, `a new character runs well under the game's top speed: ${JSON.stringify(own)}`);
  // the first pose asks the home, which asks the judge behind its answer: the game's top speeds stand meanwhile
  watchStep(room, ws, a, pose(0), 1000);
  assert.equal(_stepsWaiting(ws).top, STEP_MPS);
  await settle();
  // the next ask, once the wait has passed and the body moved, hears the character's own
  watchStep(room, ws, a, pose(1), 1000 + STEP_PACE_MS);
  await settle();
  assert.deepEqual(_stepsWaiting(ws).top, stepCeilings(own));
  // a run kept up at a speed the game's top would pass and this character's own does not: the allowance of two
  // seconds is spent by the second step, and the third and fourth are over
  const run = Math.floor(own.foot * STEP_HEADROOM) + 5;
  assert.ok(run < STEP_MPS.foot);
  for (let n = 1; n <= 4; n++) watchStep(room, ws, a, pose(1 + n * run), n * 1000 + 1000 + STEP_PACE_MS);
  await settle();
  assert.deepEqual([H.home.held.flags ?? null, _stepsWaiting(ws).held.length], [null, 2], 'held their while first');
  watchStep(room, ws, a, pose(1 + 4 * run), 5000 + STEP_PACE_MS + STEP_GRACE_MS);
  await settle();
  assert.deepEqual([H.home.held.flags, _stepsWaiting(ws).f], [{ 'log-step-fast': 2 }, 0], 'still over under its own pace: counted');

  // its sky: the vault hands the tree with no save, the judge folds it, and the pace rises
  const sign = START_KEYS.find((s) => (treeStats(unpackTree(packTree({ start: s, keys: starsOf(s) }))).speed ?? 0) > 0);
  const tree = packTree({ start: sign, keys: starsOf(sign) });
  H.S.env.FIRMAMENT_OPEN = 'on';
  H.S.env.DB._raw.prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)').run(H.home.held.player, H.a.character, tree);
  const paceNow = async () => {
    Object.assign(H.home.pace, { at: -Infinity, firmAt: -Infinity });
    const r = await ask(H, { t: 'pace' });
    await settle();
    return r;
  };
  await paceNow();
  assert.equal(H.home.held.firm, tree, 'the home holds the sky the vault keeps');
  await paceNow();
  const starred = await paceNow();
  assert.deepEqual(starred, { ok: true, ...judged({ id: H.a.character, k: PACE_KIND, firm: tree, save: H.kept() }) });
  assert.ok(starred.foot > own.foot, `${starred.foot} with its stars against ${own.foot}`);
  // and a checkout hands the sky with the save: a home stood again holds it from its first moment
  const out = await H.home._checkout(await H.mint(), H.a.character, H.home.held.player);
  assert.equal(out.firm, tree);
});

test('step watch: a buff the page tells reaches the pace at once, and the steps run on it are not counted', async () => {
  const sheetOf = (/** @type {any[]} */ fx) => {
    const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
    e.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
    e.stats.speed = 55;
    e.activeEffects = fx;
    return snapshotPlayer(e);
  };
  const H = await standHome('log', sheetOf([]));
  H.env.MOVES = 'log';
  withJudge(H.env);
  const room = { env: H.env };
  const a = { key: 'town:5:7', ci: H.a.character };
  const ws = {};
  // the effects as a save writes them: a Fortify Speed that takes the character to its top
  const fx = sheetOf([{ kind: 'fortifyAttribute', stat: 'speed', magnitude: 45, roundsRemaining: 500 }]).activeEffects;
  const own = judged({ id: H.a.character, k: PACE_KIND, save: H.kept() });
  const buffed = judged({ id: H.a.character, k: PACE_KIND, save: { ...H.kept(), activeEffects: fx } });
  assert.ok(buffed.foot > own.foot + 1, `${buffed.foot} buffed against ${own.foot}`);
  let at = 1000;
  let x = 0;
  const step = async (/** @type {number} */ metres, /** @type {number} */ ms) => {
    at += ms;
    x += metres;
    watchStep(room, ws, a, pose(x), at);
    await settle();
  };
  watchStep(room, ws, a, pose(0), at);
  await settle();
  await step(1, STEP_PACE_MS);
  assert.deepEqual(_stepsWaiting(ws).top, stepCeilings(own));
  // the buff is cast: the body runs just under its new pace, which is over the old. The allowance drains, and the
  // steps past it are held
  const run = buffed.foot * STEP_HEADROOM - 0.2;
  for (let n = 0; n < 14 && !_stepsWaiting(ws).held.length; n++) await step(run, 1000);
  await step(run, 1000);
  assert.equal(_stepsWaiting(ws).held.length, 2);
  // the page's watch tells its sheet (sheetWatch.js): the home lays it on its save and asks the judge at once
  await H.send({ t: 'sheet', q: 1, n: 0, worn: [], fx });
  await settle();
  assert.deepEqual([H.ws.last('sheeted'), H.kept().activeEffects, H.home.pace.mps], [{ t: 'sheeted', q: 1, ok: true }, fx, { foot: buffed.foot, ride: buffed.ride, jump: buffed.jump }]);
  // the room asks again at its next step past the old pace, and judges by the new from then on
  await step(run, 1000);
  assert.deepEqual(_stepsWaiting(ws).top, stepCeilings(buffed));
  for (let n = 0; n < 6; n++) await step(run, 1000);
  assert.deepEqual([_stepsWaiting(ws).held.length, _stepsWaiting(ws).f, _stepsWaiting(ws).j, H.home.held.flags ?? null], [0, 0, 0, null], 'the steps held were judged again under the buffed pace, and none is counted');

  // a save the page took before it told the slice is older than it: the slice is laid over it, and a later save's own stands
  assert.deepEqual((await H.checkpoint({ ...H.kept(), activeEffects: [] })).activeEffects, [], 'the harness counts its saves from one: this one is newer');
  await H.send({ t: 'sheet', q: 2, n: 5, worn: [], fx });
  assert.deepEqual((await H.checkpoint({ ...H.kept(), activeEffects: [] })).activeEffects, fx);
  H.home.sliceSaid = { ...H.home.sliceSaid, n: 0 };
  assert.deepEqual((await H.checkpoint({ ...H.kept(), activeEffects: [] })).activeEffects, []);
  // held to its shape, and off where the setting is
  for (const bad of [{ t: 'sheet', q: 3, n: 0, worn: [['nope', 1]], fx: [] }, { t: 'sheet', q: 3, n: 0, worn: [], fx: 'x' }, { t: 'sheet', q: 3, worn: [], fx: [] }]) {
    await H.send(bad);
    assert.deepEqual(H.ws.last('sheeted'), { t: 'sheeted', q: 3, ok: false, why: 'shape' }, JSON.stringify(bad));
  }
  delete H.env.MOVES;
  await H.send({ t: 'sheet', q: 4, n: 0, worn: [], fx: [] });
  assert.deepEqual(H.ws.last('sheeted'), { t: 'sheeted', q: 4, ok: false, why: 'off' });
});

test('step watch: the home keeps a tell only where the setting says log, and holds it to its shape', async () => {
  const H = await standHome('log');
  const tell = { t: 'steps', room: 'town:5:7', f: 2, j: 0, d: 1, o: 40, v: 31, lf: 9, lr: 21 };
  assert.deepEqual([await ask(H, tell), H.home.held.flags ?? null, await ask(H, { t: 'pace' })], [{ ok: false }, null, { ok: false }], 'the setting unset');
  H.env.MOVES = 'log';
  assert.deepEqual([await ask(H, tell), H.home.held.flags], [{ ok: true }, { 'log-step-fast': 2, 'log-step-told': 1 }]);
  for (const bad of [{ ...tell, f: -1 }, { ...tell, room: 'nowhere' }, { ...tell, f: 0, d: 0 }, { ...tell, v: 1.5 }, { ...tell, lf: -2 }])
    assert.deepEqual(await ask(H, bad), { error: 'body' }, JSON.stringify(bad));
  assert.deepEqual(await ask(H, { t: 'pace' }), { ok: false }, 'with no judge to ask, a character has no pace of its own');
});
