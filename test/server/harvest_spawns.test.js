// A harvest of a character's own node (server-account/src/harvestSpawns.js): a node of a home's roll is taken only with
// the home's voucher for that very roll, signed for this account's character a short while before the harvest, and it
// rolls with the seed the service works out itself; a refused voucher's cause is logged. GATHER_SPAWNS says what becomes
// of a node of the day's: `off` takes it, `measure` takes it and logs it, `on` refuses it and logs it. In the Bay and
// past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { veins, nodeKey } from '../../src/net/nodeLaw.js';
import { xpForRank, tierOpen } from '../../src/net/professionLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { spawnSeed, spawnVoucher, spawnWindowOf, SPAWN_VOUCH_LIFE_S } from '../../src/net/realm/spawnLaw.js';
import { forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { spawnsModeOf } from '../../server-account/src/harvestSpawns.js';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';

const KEY = 'vault-key-for-the-spawn-harvests';
const MINER_RANK = 55;
const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const { d: DAY, w: HALF_HOUR } = spawnWindowOf(NOW * 1000);
const PLACES = /** @type {const} */ ([
  ['in the Bay', { x: 300, y: 200 }, { climate: CLIMATES.Mountain, region: 23, jungle: false }],
  ['past the Bay', { x: -120, y: 640 }, { climate: CLIMATES.Mountain, region: 64, jungle: false }],
]);

/** The service with a judge that reads `ground` everywhere, the vault's key, the switch at `mode`, and a miner of
 *  Mining 55. @param {any} ground @param {string} [mode] */
async function stand(ground, mode = undefined) {
  forgetJudgedGround();
  const service = await standService({ PROFESSIONS_OPEN: 'on', VAULT_KEY: KEY, ...(mode ? { GATHER_SPAWNS: mode } : {}), ...judgeBound(fakeJudge(ground)) });
  const raw = service.env.DB._raw;
  const miner = await service.seated('Miner');
  raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, NULL, ?)")
    .run(miner.id, miner.character, xpForRank(MINER_RANK), NOW);
  return { service, raw, miner };
}

/** Runs `body` with the clock at NOW. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  Date.now = () => NOW * 1000;
  try {
    await body();
  } finally {
    Date.now = realNow;
  }
}

/**
 * The vein of `pixel`'s roll in half hour `w` the miner can work whose material the seed moves off the day's, with
 * its key. @param {any} miner @param {{ x: number, y: number }} pixel @param {any} ground @param {number} [w]
 */
async function rolledVein(miner, pixel, ground, w = HALF_HOUR) {
  const seed = /** @type {number} */ (await spawnSeed(KEY, miner.character, pixel.x, pixel.y, DAY, w));
  const at = { ...pixel, day: DAY, climate: ground.climate, region: ground.region, confirmed: true };
  const daily = veins(at);
  for (const rolled of veins({ ...at, seed })) {
    const sameSlot = daily.find((dayVein) => dayVein.slot === rolled.slot);
    if (tierOpen(MINER_RANK, rolled.tier) && rolled.material !== sameSlot?.material)
      return { vein: rolled, key: nodeKey({ kind: 'vein', ...pixel, day: DAY, slot: rolled.slot, w }) };
  }
  throw new Error('no telling vein');
}

/** What `body` answers and the spawn lines it logs. @param {() => Promise<any>} body */
async function sayingWhat(body) {
  const said = /** @type {string[]} */ ([]);
  const log = console.log;
  console.log = (/** @type {unknown[]} */ ...words) => {
    const line = words.join(' ');
    if (line.startsWith('spawns:')) said.push(line);
  };
  try {
    return { answer: await body(), said };
  } finally {
    console.log = log;
  }
}

/** The harvest of node `key` with voucher `v` (none when null). */
const harvest = (/** @type {any} */ rig, /** @type {string} */ key, /** @type {string | null} */ v, /** @type {any} */ ground, /** @type {string} */ rid) =>
  rig.service.call('/v1/prof/harvest', {
    character: rig.miner.character, node: key, kind: 'ore', climate: ground.climate, region: ground.region,
    act: { glints: 0, clean: false }, at: NOW - 2, rid, ...(v ? { v } : {}),
  }, rig.miner.secret);

for (const [where, pixel, ground] of PLACES) {
  test(`spawn harvests ${where}: a node of the home's roll with its voucher is taken, rolled with the seed the service works out, and once (mutants: spawn harvest)`, () => atNow(async () => {
    const rig = await stand(ground, 'on');
    const { vein: rolled, key } = await rolledVein(rig.miner, pixel, ground);
    const v = await spawnVoucher(KEY, rig.miner.id, rig.miner.character, { ...pixel, d: DAY, w: HALF_HOUR }, NOW - 30);
    const answer = await harvest(rig, key, v, ground, 'sp-000001');
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    assert.equal(answer.body.material, rolled.material, 'the seed\'s material, not the day\'s');
    const again = await harvest(rig, key, v, ground, 'sp-000002');
    assert.deepEqual(again.body, { error: 'node-taken' }, 'the voucher stands for the roll, and each node is taken once');
    const next = await rolledVein(rig.miner, pixel, ground, (HALF_HOUR + 1) % 48);
    const vNext = await spawnVoucher(KEY, rig.miner.id, rig.miner.character, { ...pixel, d: DAY, w: (HALF_HOUR + 1) % 48 }, NOW - 30);
    assert.equal((await harvest(rig, next.key, vNext, ground, 'sp-000003')).status, 200, 'the next half hour\'s roll is its own nodes');
  }));

  test(`spawn harvests ${where}: a node of a home's roll with no voucher, a stale one, another roll's, another character's or another account's is refused, its cause logged (mutants: spawn voucher)`, () => atNow(async () => {
    const rig = await stand(ground);
    const { key } = await rolledVein(rig.miner, pixel, ground);
    const roll = { ...pixel, d: DAY, w: HALF_HOUR };
    const refusals = [
      ['no voucher', null, 'none'],
      ['a stale one', await spawnVoucher(KEY, rig.miner.id, rig.miner.character, roll, NOW - 2 - SPAWN_VOUCH_LIFE_S - 1), 'stale'],
      ['the next pixel\'s', await spawnVoucher(KEY, rig.miner.id, rig.miner.character, { ...roll, x: pixel.x + 1 }, NOW - 30), 'another roll'],
      ['another half hour\'s', await spawnVoucher(KEY, rig.miner.id, rig.miner.character, { ...roll, w: (HALF_HOUR + 1) % 48 }, NOW - 30), 'another roll'],
      ['another character\'s', await spawnVoucher(KEY, rig.miner.id, 'r0123456789abcdef0123', roll, NOW - 30), 'unsigned'],
      ['another account\'s', await spawnVoucher(KEY, 'another-account', rig.miner.character, roll, NOW - 30), 'unsigned'],
      ['another key\'s', await spawnVoucher('another-vault-key', rig.miner.id, rig.miner.character, roll, NOW - 30), 'unsigned'],
    ];
    let n = 10;
    for (const [what, v, cause] of refusals) {
      const { answer, said } = await sayingWhat(() => harvest(rig, key, /** @type {string | null} */ (v), ground, `sp-0000${n++}`));
      assert.deepEqual([answer.status, answer.body], [409, { error: 'prof-vouch' }], what);
      assert.deepEqual(said, [`spawns: ${rig.miner.id} voucher refused (${cause}) for a vein at ${pixel.x},${pixel.y}`], `${what}: its cause logged`);
    }
    assert.equal(rig.raw.prepare('SELECT COUNT(*) AS n FROM node_harvests').get().n, 0, 'nothing taken');
    const fresh = await spawnVoucher(KEY, rig.miner.id, rig.miner.character, roll, NOW - 2 - SPAWN_VOUCH_LIFE_S);
    assert.equal((await harvest(rig, key, fresh, ground, 'sp-000099')).status, 200, 'a voucher at the edge of its life stands');
  }));
}

test('spawn harvests: a node of the day\'s is taken under `off` and `measure`, logged under `measure`, and refused and logged under `on` (mutants: spawn switch)', () => atNow(async () => {
  const [, pixel, ground] = PLACES[0];
  const dayKey = nodeKey({ kind: 'vein', ...pixel, day: DAY, slot: 0 });
  const said = /** @type {string[]} */ ([]);
  for (const [mode, status] of /** @type {const} */ ([[undefined, 200], ['off', 200], ['measure', 200], ['on', 409]])) {
    const rig = await stand(ground, mode);
    const { answer, said: lines } = await sayingWhat(() => harvest(rig, dayKey, null, ground, 'sp-000200'));
    said.push(...lines);
    assert.equal(answer.status, status, `${mode}: ${JSON.stringify(answer.body)}`);
    if (status === 409) assert.deepEqual(answer.body, { error: 'prof-spawn' });
  }
  assert.equal(said.filter((line) => /^spawns: \S+ took a day's vein$/.test(line)).length, 1, 'one line, under measure alone');
  assert.equal(said.filter((line) => /^spawns: \S+ refused a day's vein$/.test(line)).length, 1, 'one line, under on alone');
  assert.equal(said.length, 2, 'no line under off');
  assert.deepEqual(['', 'off', 'measure', 'on', 'ON', 'yes'].map((mode) => spawnsModeOf({ GATHER_SPAWNS: mode })), ['off', 'off', 'measure', 'on', 'off', 'off']);
}));
