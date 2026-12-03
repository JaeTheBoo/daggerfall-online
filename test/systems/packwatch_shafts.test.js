// A character's own shot arrows, picked back up, in every order a fight plays them: shots, shafts picked up from a
// wall or a body, saves in between, and the quiver emptied and refilled by its own shafts. The home must never take
// back a shaft the character loosed (src/systems/packWatch.js packLoosed, net/realm/pieceBook.js offerVerdict and
// arrivalVerdict). Seeded sequences over a real home; the one a seed fails on is printed whole.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE, spendAmmoFor } from '../../src/systems/inventory.js';
import { stacks, placePieces } from '../../src/net/realm/pieceBook.js';
import { setPackHome, packRead, packTold } from '../../src/systems/packWatch.js';
import { standHome } from '../homeHarness.mjs';

const sword = () => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const lcg = (/** @type {number} */ seed) => () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32);

async function stood(/** @type {number} */ quiver) {
  const H = await standHome('on', { items: [sword(), arrows(quiver)] });
  const save = JSON.parse(H.home.held.save);
  /** @type {any} */
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...asks });
      const f = H.ws.frames.find((/** @type {any} */ g) => g.t === 'packed' && g.q === n);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  /** @type {number[]} */
  const taken = [];
  setPackHome(session, entity, { later: () => {}, onTaken: (n) => taken.push(n) });
  const checkpoint = async () => {
    const before = H.ws.frames.length;
    await H.checkpoint({ ...JSON.parse(H.home.held.save), items: entity.items, wagonItems: entity.wagonItems });
    for (const f of H.ws.frames.slice(before)) if (f.t === 'own' && (f.x || f.b) && placePieces(entity, f)) packTold();
  };
  return { H, entity, taken, checkpoint };
}

test('own shafts: whatever the order of shots, pick-ups, reads and saves, the home takes back no shaft its character loosed', { timeout: 240_000 }, async () => {
  for (let seed = 1; seed <= 24; seed++) {
    const rnd = lcg(seed * 7919);
    const start = 1 + Math.floor(rnd() * 12);
    const { H, entity, taken, checkpoint } = await stood(start);
    /** @type {string[]} */
    const did = [`start ${start}`];
    let out = 0;
    const count = () => entity.items.filter(stacks).reduce((/** @type {number} */ n, /** @type {any} */ it) => n + it.stackCount, 0);
    try {
      for (let step = 0; step < 60; step++) {
        const r = rnd();
        if (r < 0.4 && count() > 0) {
          assert.equal(spendAmmoFor(entity.items, null), true);
          out++;
          did.push('shoot');
        } else if (r < 0.7 && out > 0) {
          const n = 1 + Math.floor(rnd() * Math.min(3, out));
          const quiver = entity.items.find(stacks);
          if (quiver) quiver.stackCount += n;
          else entity.items.push(arrows(n));
          out -= n;
          did.push(`pick ${n}`);
        } else if (r < 0.85) {
          await packRead();
          did.push('read');
        } else {
          await packRead();
          await checkpoint();
          did.push('save');
        }
        const want = count();
        if (did.at(-1) === 'read' || did.at(-1) === 'save') {
          assert.equal(count(), want);
          assert.deepEqual([taken.length, H.home.held.flags ?? null], [0, null], `seed ${seed}: ${did.join(', ')}`);
        }
      }
      const want = count();
      await packRead();
      await checkpoint();
      await packRead();
      assert.deepEqual([count(), taken.length, H.home.held.flags ?? null], [want, 0, null], `seed ${seed}: ${did.join(', ')}`);
    } finally {
      setPackHome(null);
    }
  }
});
