// A character's own gathering nodes on the page (src/systems/spawnHome.js, src/scenes/gatherHost.js): the page keeps
// the rolls its home tells, tells the gathering host the pixels whose roll changed, and asks one voucher a roll for its
// harvests. Once the home has told its rolls, a pixel stands its herbs, veins, boulders and trees from its roll of the
// day, and none where there is none. A harvest of a roll's node carries the roll's voucher. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  setSpawnHome, spawnLeft, spawnsTold, spawnRollAt, spawnVoucherFor, onSpawnsChanged, askSpawnsAgain, VOUCHER_KEEP_MS,
} from '../../src/systems/spawnHome.js';
import { spawnWindowOf } from '../../src/net/realm/spawnLaw.js';
import { veins, utcDayOfMs, parseNodeKey } from '../../src/net/nodeLaw.js';
import { MINE_ACT } from '../../src/net/professionLaw.js';
import { SPAWN_SLOTS } from '../../src/net/toolGifts.js';
import { rig, tick, NOON, WOODS, GLENUMBRA } from '../gatherRig.mjs';

const SKYRIM = 64;
const { d: DAY, w: HALF_HOUR } = spawnWindowOf(NOON * 1000);
const PLACES = /** @type {const} */ ([['in the Bay', 405, GLENUMBRA], ['past the Bay', -120, SKYRIM]]);
const SEED = 0x9e3779b9;
/** The gathering kinds whose nodes a character's home rolls. */
const ROLLED_KINDS = Object.freeze(['herb', 'mine', 'tree']);

/** A home's session as realmHome.js makes it: its asks counted, and each voucher it signs named by its roll. */
function fakeHome() {
  const home = {
    asked: 0,
    vouched: /** @type {any[]} */ ([]),
    refuse: false,
    /** @type {((frame: any) => void) | null} */
    onSpawns: null,
    askSpawns() { home.asked += 1; },
    /** @param {{ x: number, y: number, d: number, w: number }} roll */
    async vouch(roll) {
      home.vouched.push(roll);
      return home.refuse ? { ok: false, why: 'gone' } : { ok: true, v: `voucher-${roll.x}-${roll.y}-${roll.w}-${home.vouched.length}` };
    },
  };
  return home;
}

/** Each pixel list the page tells its listeners. */
function hearing() {
  const heard = /** @type {string[][]} */ ([]);
  const unhear = onSpawnsChanged((pixels) => heard.push([...pixels].sort()));
  return { heard, unhear };
}

for (const [where, x, region] of PLACES) {
  test(`spawn home ${where}: the page keeps its home's rolls, drops a malformed one, and tells only the pixels whose roll changed (mutants: the page's rolls)`, () => {
    setSpawnHome(null);
    const home = fakeHome();
    const { heard, unhear } = hearing();
    setSpawnHome(home);
    assert.equal(home.asked, 1, 'a new home is asked its rolls');
    assert.equal(spawnsTold(), false, 'nothing told yet: the day\'s nodes stand');
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [
      [x, 150, DAY, HALF_HOUR, SEED], [x + 1, 150, DAY, HALF_HOUR, 7],
      [x, 151, DAY, 48, 7], [x, 152, DAY, HALF_HOUR, -1], [x, 153, DAY, HALF_HOUR, 2 ** 32], [x, 154, DAY, HALF_HOUR], [x, 155.5, DAY, HALF_HOUR, 7],
    ] });
    assert.equal(spawnsTold(), true);
    assert.deepEqual(spawnRollAt(x, 150), { x, y: 150, d: DAY, w: HALF_HOUR, seed: SEED });
    assert.deepEqual([151, 152, 153, 154].map((y) => spawnRollAt(x, y)), [null, null, null, null], 'a malformed roll is no roll');
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR, SEED], [x - 1, 150, DAY, HALF_HOUR, 9]] });
    assert.deepEqual(heard, [['*'], [`${x + 1},150`, `${x - 1},150`].sort()], 'the first telling restands all, then only what changed');
    askSpawnsAgain();
    assert.equal(home.asked, 2, 'the day\'s turn asks again');
    spawnLeft(fakeHome());
    assert.equal(spawnsTold(), true, 'another session leaving changes nothing');
    spawnLeft(home);
    assert.deepEqual([spawnsTold(), spawnRollAt(x, 150), heard.at(-1)], [false, null, ['*']], 'the home gone, the day\'s nodes stand again');
    unhear();
  });

  test(`spawn home ${where}: a roll keeps the Rare spawns its home tells, and one with malformed shares is no roll`, () => {
    setSpawnHome(null);
    const home = fakeHome();
    setSpawnHome(home);
    const shares = SPAWN_SLOTS.map((slot, i) => (i === 0 ? 10 : 0));
    const none = SPAWN_SLOTS.map(() => 0);
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [
      [x, 150, DAY, HALF_HOUR, SEED, ...shares], [x, 151, DAY, HALF_HOUR, SEED, 10], [x, 152, DAY, HALF_HOUR, SEED, ...none],
      [x, 153, DAY, HALF_HOUR, SEED, ...none.slice(1), 1000],
    ] });
    assert.deepEqual(spawnRollAt(x, 150), { x, y: 150, d: DAY, w: HALF_HOUR, seed: SEED, shares });
    assert.deepEqual([151, 152, 153].map((y) => spawnRollAt(x, y)), [null, null, null]);
    setSpawnHome(null);
  });

  test(`spawn home ${where}: one voucher is asked a roll and kept a while, a refusal is not kept, and a roll the home stops telling drops its voucher (mutants: the page's vouchers)`, async () => {
    setSpawnHome(null);
    const home = fakeHome();
    setSpawnHome(home);
    const roll = { x, y: 150, d: DAY, w: HALF_HOUR, seed: SEED };
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR, SEED]] });
    const now = NOON * 1000;
    const [first, shared] = await Promise.all([spawnVoucherFor(roll, now), spawnVoucherFor(roll, now)]);
    assert.equal(first, shared, 'two asks at once share one');
    assert.equal(await spawnVoucherFor(roll, now + VOUCHER_KEEP_MS - 1), first, 'kept while it has life to spare');
    assert.equal(home.vouched.length, 1);
    const renewed = await spawnVoucherFor(roll, now + VOUCHER_KEEP_MS);
    assert.notEqual(renewed, first, 'an old voucher is asked anew');
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR + 1, SEED]] });
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR, SEED]] });
    await spawnVoucherFor(roll, now + VOUCHER_KEEP_MS);
    assert.equal(home.vouched.length, 3, 'a roll told again after another is vouched anew');
    home.refuse = true;
    const later = now + 3 * VOUCHER_KEEP_MS;
    assert.equal(await spawnVoucherFor(roll, later), null);
    assert.equal(await spawnVoucherFor(roll, later), null);
    assert.equal(home.vouched.length, 5, 'a refusal is asked again');
    setSpawnHome(null);
    assert.equal(await spawnVoucherFor(roll, later), null, 'no home, no voucher');
    assert.equal(home.vouched.length, 5);
  });

  test(`spawn home ${where}: the gathering host stands a pixel's veins from its roll, none where the home rolled none, and a harvest carries the roll's voucher (mutants: the host's rolls)`, async () => {
    setSpawnHome(null);
    const home = fakeHome();
    setSpawnHome(home);
    const bodies = /** @type {any[]} */ ([]);
    const t = await rig({ px: x, answer: (body) => { bodies.push(body); return undefined; }, extra: { pixelInfo: () => ({ climate: WOODS, region }) } });
    const nodesHere = () => t.host.nodesOf(x, 150).filter((node) => ROLLED_KINDS.includes(node.kind));
    assert.deepEqual(new Set(nodesHere().map((node) => node.kind)), new Set(ROLLED_KINDS), 'the rig stands every rolled kind');
    assert.ok(nodesHere().every((node) => parseNodeKey(node.key)?.w === undefined), 'untold, the day\'s nodes');
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR, SEED]] });
    for (let i = 0; i < 6; i++) await tick();
    const law = veins({ x, y: 150, day: DAY, seed: SEED, climate: WOODS, region, confirmed: true });
    const stood = t.host.nodesOf(x, 150).filter((node) => node.what === 'vein');
    assert.ok(stood.length > 0);
    for (const node of stood) {
      assert.deepEqual(parseNodeKey(node.key), { kind: 'vein', x, y: 150, day: DAY, slot: node.slot, w: HALF_HOUR });
      assert.equal(node.material, law.find((lawVein) => lawVein.slot === node.slot)?.material, 'the roll\'s seed, not the day\'s');
    }
    const vein = stood[0];
    t.face(vein);
    t.host.tick(0.016);
    assert.equal(t.host.press(), true);
    for (let i = 0; i < 4; i++) await tick();
    for (let i = 0; i < 12 && t.host.acting(); i++) {
      t.input.v = { held: false, attack: false, choice: false };
      t.host.tick(MINE_ACT.swingS + 0.01);
      t.input.v = { held: false, attack: true, choice: false };
      t.host.tick(0.001);
    }
    t.input.v = { held: false, attack: false, choice: false };
    for (let i = 0; i < 6; i++) await tick();
    for (const answer of t.gate.answers) answer(undefined);
    for (let i = 0; i < 6; i++) await tick();
    assert.equal(bodies.length, 1);
    assert.deepEqual([bodies[0].node, bodies[0].v], [vein.key, `voucher-${x}-150-${HALF_HOUR}-1`]);
    home.onSpawns?.({ t: 'spawns', at: [x + 1, 150], r: [[x + 1, 150, DAY, HALF_HOUR, SEED]] });
    for (let i = 0; i < 6; i++) await tick();
    assert.deepEqual(nodesHere(), [], 'no roll here: no herbs, veins, boulders or trees');
    home.onSpawns?.({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY - 1, HALF_HOUR, SEED]] });
    for (let i = 0; i < 6; i++) await tick();
    assert.deepEqual(nodesHere(), [], 'a roll of another day is no roll today');
    t.host.dispose();
    setSpawnHome(null);
  });
}
