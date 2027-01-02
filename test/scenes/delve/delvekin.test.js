// A delve site's groups are of one family (scenes/delve/delveHold.js, characters/foeKin.js): a wave, a Wellsprings
// source's pours and the rite's drifters each take their first kind off the table and the rest as its kin.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHoldFoes } from '../../../src/scenes/delve/delveHold.js';

const flush = () => new Promise((r) => setImmediate(r));
const site = () => ({ i: 0, kind: 'hold', x: 10, y: 0, z: 20, r: 4, tier: 'regular', vault: [13.4, 0, 20] });

/** A fake host whose table rolls `leads` in turn and whose kin of a kind `t` are `t * 100 + n`, the nth asked of any. */
function fakeHost(leads, { withKin = true, failFirst = 0 } = {}) {
  const pool = [],
    picked = [],
    kinOf = [];
  let fail = failFirst;
  const host = {
    spawn: async (type, at, opts) => {
      if (fail > 0) {
        fail--;
        return null;
      }
      const f = { type, at, kinGroup: opts.kinGroup, dead: false, ai: {}, entity: { health: 5 } };
      pool.push(f);
      return f;
    },
    remove: (f) => {
      f.dead = true;
      pool.splice(pool.indexOf(f), 1);
    },
    pick: () => {
      const t = leads[Math.min(picked.length, leads.length - 1)];
      picked.push(t);
      return t;
    },
    ...(withKin
      ? {
          kin: (t) => () => {
            kinOf.push(t);
            return t * 100 + kinOf.length;
          },
        }
      : {}),
    elites: () => false,
    alive: () => true,
    foes: () => pool,
    now: () => 0,
  };
  return { host, pool, picked, kinOf };
}

test('a wave takes its first kind off the table and each other as that kind\'s kin', async () => {
  const { host, pool, picked, kinOf } = fakeHost([31]);
  const H = createHoldFoes(site(), host);
  H.on({ k: 'wave', w: 1, wz: 4 });
  await flush();
  assert.deepEqual(picked, [31], 'the table rolls once for the wave');
  assert.deepEqual(kinOf, [31, 31, 31]);
  assert.deepEqual(
    pool.map((f) => f.type),
    [31, 3101, 3102, 3103],
  );
});

test('each wave rolls its own first kind; the captain is still the table\'s own roll', async () => {
  const { host, pool, picked } = fakeHost([31, 32, 145]);
  const H = createHoldFoes(site(), host);
  H.on({ k: 'wave', w: 1, wz: 2 });
  await flush();
  H.on({ k: 'wave', w: 2, wz: 2 });
  await flush();
  H.on({ k: 'captain', traits: 1 });
  await flush();
  assert.deepEqual(picked, [31, 32, 145]);
  assert.deepEqual(
    pool.map((f) => f.type),
    [31, 3101, 32, 3202, 145],
  );
});

test('a foe that will not stand asks again among the kin once the wave has its first kind', async () => {
  const { host, pool, picked } = fakeHost([31], { failFirst: 1 });
  const H = createHoldFoes(site(), host);
  H.on({ k: 'wave', w: 1, wz: 2 });
  await flush();
  assert.deepEqual(picked, [31]);
  assert.equal(pool.length, 2);
  assert.ok(
    pool.every((f) => f.type > 3100),
    'the first ask failed: the rest are kin',
  );
});

test('each source pours its own group, the drifters are one more, and a crumble starts them again', async () => {
  const { host, pool, picked } = fakeHost([31, 32, 15, 145]);
  const H = createHoldFoes(site(), host);
  H.pour(0, [1, 0, 1]);
  H.pour(1, [2, 0, 2]);
  H.pour(0, [1, 0, 1]);
  H.drift([3, 0, 3]);
  H.pour(1, [2, 0, 2]);
  await flush();
  assert.deepEqual(picked, [31, 32, 15]);
  assert.deepEqual(
    pool.map((f) => f.type),
    [31, 32, 3101, 15, 3202],
  );
  H.crumble();
  H.pour(0, [1, 0, 1]);
  await flush();
  assert.equal(picked.at(-1), 145, 'a new attempt rolls a new first kind');
});

test('a host with no kin rolls every foe off the table', async () => {
  const { host, pool, picked } = fakeHost([31, 32, 15], { withKin: false });
  const H = createHoldFoes(site(), host);
  H.on({ k: 'wave', w: 1, wz: 3 });
  await flush();
  assert.deepEqual(picked, [31, 32, 15]);
  assert.deepEqual(
    pool.map((f) => f.type),
    [31, 32, 15],
  );
});

test("the dungeon's delve host gives its foes' machine the kin at the player's level", () => {
  const src = readFileSync(new URL('../../../src/scenes/delve/delveHost.js', import.meta.url), 'utf8');
  assert.match(src, /kin: \(type\) => kinPickerOf\(type, lv\(\), \{ underground: true, allows: packFoesAllow\(location\) \}\),/);
});

test('an attempt\'s foes keep one truce, and the next attempt\'s another', async () => {
  const { host, pool } = fakeHost([31]);
  const H = createHoldFoes(site(), host);
  H.on({ k: 'wave', w: 1, wz: 3 });
  await flush();
  const first = new Set(pool.map((f) => f.kinGroup));
  assert.equal(first.size, 1);
  assert.ok([...first][0]);
  H.crumble();
  H.on({ k: 'wave', w: 1, wz: 1 });
  await flush();
  assert.ok(!first.has(pool.at(-1).kinGroup));
});
