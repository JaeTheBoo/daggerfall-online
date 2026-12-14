// The law of a character's own gathering nodes (src/net/realm/spawnLaw.js): which pixels a home rolls as the character
// stands, which rolls the page sees, when a pixel rolls again, the budget that holds a leaping body to a rider's pace,
// and the seeds and vouchers signed with a key derived from the vault's. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHmac } from 'node:crypto';
import {
  newSpawnLedger, standSpawns, shownSpawns, shownRoll, spawnWindowOf, spawnApart, spawnSeed, spawnVoucher,
  spawnVoucherTrue, spawnVoucherFresh, vouchAskOk, spawnPixelOk, spawnWindowOk,
  SPAWN_HALF_HOUR_MS, SPAWN_ROLLS_MOST, SPAWN_ROLL_MS, SPAWN_SHOWN_PX, SPAWN_VOUCH_LIFE_S, SPAWN_VOUCH_SKEW_S, SPAWN_WINDOWS,
} from '../../src/net/realm/spawnLaw.js';
import { WORLD_PIXEL_BOUND } from '../../src/net/wire.js';

const DAY_MS = 86_400_000;
/** Noon of a UTC day, in milliseconds. */
const NOON = 20_725 * DAY_MS + 12 * 3_600_000;
const MINUTE = 60_000;
const KEY = 'v'.repeat(48);
const CI = 'r0123456789abcdef0123';
const PLAYER = 'p-account-1';

/** The pixels a ledger holds rolls for, as `x,y` keys, sorted. @param {any} ledger */
const rolled = (ledger) => [...ledger.rolls.keys()].sort();
/** The rolls the page sees, as `[x, y, w]`. @param {any} ledger */
const seen = (ledger) => shownSpawns(ledger).map((r) => [r.x, r.y, r.w]);
/** Stand a ledger at each pixel in turn, `gap` milliseconds apart from `from`. @param {any} ledger @param {[number, number][]} pixels */
function walk(ledger, pixels, from, gap = MINUTE) {
  let at = ledger;
  pixels.forEach((p, i) => (at = standSpawns(at, p, from + i * gap).ledger));
  return at;
}

test('spawn windows: a UTC day and its half hour, and the shapes the wire takes', () => {
  assert.deepEqual(spawnWindowOf(NOON), { d: 20_725, w: 24 });
  assert.deepEqual(spawnWindowOf(NOON + SPAWN_HALF_HOUR_MS - 1), { d: 20_725, w: 24 });
  assert.deepEqual(spawnWindowOf(NOON + SPAWN_HALF_HOUR_MS), { d: 20_725, w: 25 });
  assert.deepEqual(spawnWindowOf(NOON + 12 * 3_600_000), { d: 20_726, w: 0 }, 'midnight starts the next day at its first half hour');
  assert.equal(SPAWN_WINDOWS, 48);
  assert.ok(spawnWindowOk(20_725, 0) && spawnWindowOk(20_725, 47));
  assert.ok(!spawnWindowOk(20_725, 48) && !spawnWindowOk(-1, 0) && !spawnWindowOk(20_725, 1.5) && !spawnWindowOk('1', 0));
  assert.ok(spawnPixelOk([10, -20]) && !spawnPixelOk([10]) && !spawnPixelOk([WORLD_PIXEL_BOUND, 0]) && !spawnPixelOk('10,20'));
  assert.equal(spawnApart([3, 4], [5, 1]), 3, 'a diagonal step counts as one');
});

for (const [where, x, y] of /** @type {const} */ ([['in the Bay', 412, 188], ['past the Bay, west', -120, 640], ['past the Bay, north', 900, -35]])) {
  test(`spawns ${where}: a first stand rolls the 3 x 3 around the character, its own pixel first, and the page sees them all (mutants: reach)`, () => {
    const before = newSpawnLedger(NOON);
    const { ledger, made } = standSpawns(before, [x, y], NOON);
    assert.equal(made.length, 9);
    assert.deepEqual([made[0].x, made[0].y], [x, y], 'the pixel stood in rolls first');
    assert.ok(made.every((r) => spawnApart([r.x, r.y], [x, y]) <= 1 && r.d === 20_725 && r.w === 24 && r.made === NOON));
    assert.equal(seen(ledger).length, 9);
    assert.equal(ledger.budget, SPAWN_ROLLS_MOST - 9);
    assert.equal(before.rolls.size, 0, 'the ledger handed in is never changed');
    assert.equal(before.at, null);
  });

  test(`spawns ${where}: a step rolls only the pixels it brings into reach, and a roll vanishes past ${SPAWN_SHOWN_PX} pixels (mutants: kept, shown)`, () => {
    const first = standSpawns(newSpawnLedger(NOON), [x, y], NOON).ledger;
    const step = standSpawns(first, [x + 1, y], NOON + MINUTE);
    assert.deepEqual(step.made.map((r) => [r.x, r.y]).sort(), [[x + 2, y - 1], [x + 2, y], [x + 2, y + 1]].sort());
    assert.equal(seen(step.ledger).length, 12, 'the column left behind is one pixel off reach, still in sight');
    const far = standSpawns(step.ledger, [x + 3, y], NOON + 2 * MINUTE);
    assert.ok(!seen(far.ledger).some(([px]) => px === x - 1), `the column ${SPAWN_SHOWN_PX + 2} pixels off is out of sight`);
    assert.equal(shownRoll(far.ledger, x - 1, y, 20_725, 24), null);
    assert.ok(shownRoll(far.ledger, x + 1, y, 20_725, 24), 'a roll two pixels off is still shown');
  });

  test(`spawns ${where}: stepping out and back never rerolls, standing still never refills, and a pixel left a half hour rolls again (mutants: the half hour, stayed)`, () => {
    let ledger = standSpawns(newSpawnLedger(NOON), [x, y], NOON).ledger;
    const at = (px) => ledger.rolls.get(`${px},${y}`);
    // out of sight and back inside the half hour: the same rolls
    ledger = walk(ledger, [[x + 4, y], [x, y]], NOON + MINUTE);
    assert.equal(at(x - 1).w, 24, 'stepping out and back keeps the roll');
    assert.equal(at(x - 1).made, NOON);
    // standing still for two hours: nothing rolls, however often the road tells it
    const still = walk(ledger, Array.from({ length: 8 }, () => [x, y]), NOON + 10 * MINUTE, 15 * MINUTE);
    assert.deepEqual(seen(still), seen(ledger), 'standing still never refills');
    // gone a half hour, and back: the pixels it left roll again in the window it came back in
    const back = walk(still, [[x + 5, y], [x, y]], NOON + 3 * 3_600_000 - 5 * MINUTE, 5 * MINUTE);
    assert.equal(back.rolls.get(`${x},${y}`).w, 30, 'a pixel left and come back to after the half hour rolls again');
    assert.equal(back.rolls.get(`${x},${y}`).made, NOON + 3 * 3_600_000);
  });

  test(`spawns ${where}: a pixel back in reach under a half hour after its roll keeps it, even left between (mutants: young)`, () => {
    let ledger = standSpawns(newSpawnLedger(NOON), [x, y], NOON).ledger;
    ledger = standSpawns(ledger, [x + 2, y], NOON + 5 * MINUTE).ledger;
    ledger = standSpawns(ledger, [x, y], NOON + SPAWN_HALF_HOUR_MS - 1).ledger;
    assert.equal(ledger.rolls.get(`${x - 1},${y}`).made, NOON, 'back a moment inside the half hour: kept');
    ledger = standSpawns(ledger, [x + 2, y], NOON + SPAWN_HALF_HOUR_MS).ledger;
    ledger = standSpawns(ledger, [x, y], NOON + SPAWN_HALF_HOUR_MS + MINUTE).ledger;
    assert.equal(ledger.rolls.get(`${x - 1},${y}`).made, NOON + SPAWN_HALF_HOUR_MS + MINUTE, 'left again past it: rolled anew');
  });

  test(`spawns ${where}: a roll of an earlier day has lapsed, so a body standing at midnight rolls anew at the next stand (mutants: the day)`, () => {
    const late = NOON + 11 * 3_600_000 + 50 * MINUTE;
    let ledger = standSpawns(newSpawnLedger(late), [x, y], late).ledger;
    ledger = standSpawns(ledger, [x, y], late + 20 * MINUTE).ledger;
    assert.ok([...ledger.rolls.values()].every((r) => r.d === 20_726 && r.w === 0));
    assert.equal(rolled(ledger).length, 9);
  });
}

test('spawns: the budget holds a body that leaps the map to the pace of the fastest honest one (mutants: budget)', () => {
  let ledger = newSpawnLedger(NOON);
  for (let i = 0; i < SPAWN_ROLLS_MOST / 9; i++) ledger = standSpawns(ledger, [100 + 50 * i, 100], NOON).ledger;
  assert.equal(ledger.budget, 0);
  const dry = standSpawns(ledger, [700, 300], NOON);
  assert.equal(dry.made.length, 0, 'a leap with the budget spent rolls nothing');
  assert.equal(seen(dry.ledger).length, 0);
  const later = standSpawns(dry.ledger, [700, 300], NOON + 2 * SPAWN_ROLL_MS);
  assert.deepEqual(later.made.map((r) => [r.x, r.y]), [[700, 300], [700, 299]], 'two rolls back in two waits, the pixel stood in first');
  const full = standSpawns(later.ledger, [700, 300], NOON + 1000 * SPAWN_ROLL_MS);
  assert.equal(full.made.length, 7, 'a standing body still rolls the pixels in reach it never rolled');
  assert.equal(full.ledger.budget, SPAWN_ROLLS_MOST - 7, 'the budget fills no further than its most');
});

test('spawns: a pixel past the world rolls nothing, and an empty ledger shows nothing', () => {
  const edge = WORLD_PIXEL_BOUND - 1;
  const { made } = standSpawns(newSpawnLedger(NOON), [edge, 0], NOON);
  assert.equal(made.length, 6, 'the column past the bound stands no roll');
  assert.deepEqual(shownSpawns(newSpawnLedger(NOON)), []);
});

test('spawn seeds: one character, pixel, day and half hour make one seed, under a key derived apart from the vault\'s (mutants: seed)', async () => {
  const seed = await spawnSeed(KEY, CI, 412, 188, 20_725, 24);
  assert.ok(Number.isSafeInteger(seed) && seed >= 0 && seed < 2 ** 32);
  assert.equal(await spawnSeed(KEY, CI, 412, 188, 20_725, 24), seed, 'the same roll, the same seed');
  const derived = createHmac('sha256', KEY).update('dfo node spawns').digest();
  const want = createHmac('sha256', derived).update(`seed:${CI}:412:188:20725:24`).digest().readUInt32BE(0);
  assert.equal(seed, want, 'the first four bytes of the spawns key\'s signature');
  const others = await Promise.all([
    spawnSeed(KEY, 'r1123456789abcdef0123', 412, 188, 20_725, 24),
    spawnSeed(KEY, CI, 413, 188, 20_725, 24),
    spawnSeed(KEY, CI, 412, 189, 20_725, 24),
    spawnSeed(KEY, CI, 412, 188, 20_726, 24),
    spawnSeed(KEY, CI, 412, 188, 20_725, 25),
    spawnSeed('w'.repeat(48), CI, 412, 188, 20_725, 24),
  ]);
  assert.ok(others.every((s) => s !== seed), 'another character, pixel, day, half hour or key: another seed');
  assert.equal(await spawnSeed('', CI, 412, 188, 20_725, 24), null, 'no vault key, no seed');
});

test('spawn vouchers: the home\'s word for an account\'s character near a roll, checked by its signature and its time (mutants: voucher)', async () => {
  const roll = { x: -120, y: 640, d: 20_725, w: 24 };
  const v = await spawnVoucher(KEY, PLAYER, CI, roll, 1_790_000_000);
  assert.match(String(v), /^-120\.640\.20725\.24\.1790000000\.[0-9a-f]{64}$/);
  assert.deepEqual(await spawnVoucherTrue(KEY, PLAYER, CI, v), { ...roll, t: 1_790_000_000 });
  assert.equal(await spawnVoucherTrue(KEY, 'p-account-2', CI, v), null, 'another account');
  assert.equal(await spawnVoucherTrue(KEY, PLAYER, 'r1123456789abcdef0123', v), null, 'another character');
  assert.equal(await spawnVoucherTrue('w'.repeat(48), PLAYER, CI, v), null, 'another key');
  const forged = String(v).replace('.640.', '.641.');
  assert.equal(await spawnVoucherTrue(KEY, PLAYER, CI, forged), null, 'a pixel moved under the signature');
  for (const bad of [null, 42, '', 'x.640.20725.24.1.' + 'a'.repeat(64), String(v) + '0', `1.2.3.48.4.${'a'.repeat(64)}`])
    assert.equal(await spawnVoucherTrue(KEY, PLAYER, CI, bad), null, `refused: ${bad}`);
  assert.equal(await spawnVoucher('', PLAYER, CI, roll, 1), null, 'no vault key, no voucher');
  const at = 1_790_000_000;
  assert.ok(spawnVoucherFresh(at - SPAWN_VOUCH_LIFE_S, at) && spawnVoucherFresh(at + SPAWN_VOUCH_SKEW_S, at));
  assert.ok(!spawnVoucherFresh(at - SPAWN_VOUCH_LIFE_S - 1, at) && !spawnVoucherFresh(at + SPAWN_VOUCH_SKEW_S + 1, at));
  assert.ok(vouchAskOk({ q: 1, x: -120, y: 640, d: 20_725, w: 24 }));
  for (const bad of [null, { x: 1, y: 2, d: 3, w: 4 }, { q: 1, x: 1.5, y: 2, d: 3, w: 4 }, { q: 1, x: 1, y: 2, d: 3, w: 48 }])
    assert.ok(!vouchAskOk(bad), JSON.stringify(bad));
});
