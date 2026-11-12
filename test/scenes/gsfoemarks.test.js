// The room's champion and elite marks off the game server's foes stream (scenes/gsFoeMarks.js): a layout foe whose
// marks differ takes the server's into its record, a live one stands again from it, and its body's loot is rolled
// again at the next tick.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { adoptGsMarks } from '../../src/scenes/gsFoeMarks.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { serveGsLoot, gsLootLane, stopGsLoot } from '../../src/net/gsLootLane.js';
import { eliteHash } from '../../src/systems/eliteFoes.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';

const KEY = 'dungeon:4242';
const turn = () => new Promise((r) => setImmediate(r));

/** A dungeon's foes as a client built them: each its layout record, its kind, and whether it lies dead. */
function dungeon() {
  const rebuilt = [];
  const foe = (src, dead = false) => ({ src, mobileType: src.mobileType, dead });
  const foes = [
    foe({ mobileType: 20 }),
    foe({ mobileType: 20, eliteFoe: true, eliteSeed: 5 }),
    foe({ mobileType: 20 }, true),
    foe({ mobileType: 20 }),
    foe({ mobileType: 20, champion: 2 }),
    foe({ mobileType: 7 }),
  ];
  return { ctx: { foes, rebuildFoe: async (i) => (rebuilt.push(i), true) }, rebuilt };
}

const FRAME = {
  k: KEY,
  f: [
    { i: 0, t: 20, z: 1 },
    { i: 1, t: 20, z: 0 },
    { i: 2, t: 20, z: 1, d: 1 },
    { i: 3, t: 21, z: 1 },
    { i: 4, t: 20, z: 0, cp: 2 },
    { i: 5, t: 7, z: 0, cp: 3 },
    { i: 6, t: 7, z: 1 },
    { i: 0, t: 20 },
  ],
};

test('gs marks: a foe whose marks the server says otherwise takes them into its record, and a live one of the same kind stands again from it with its record landed', async () => {
  const { ctx, rebuilt } = dungeon();
  const landed = [];
  const changed = adoptGsMarks(ctx, FRAME, (r) => landed.push(r.i));
  assert.deepEqual(changed, [0, 1, 2, 3, 5], 'each foe whose marks differ, and no record that says none');
  const src = ctx.foes.map((f) => f.src);
  assert.deepEqual([src[0].eliteFoe, src[0].eliteSeed], [true, eliteHash('elite-trait', '4242', 0)], 'an elite, on the pick\'s own seed');
  assert.deepEqual([src[1].eliteFoe, src[2].eliteFoe, src[3].eliteFoe], [false, true, true]);
  assert.deepEqual([src[4].champion, src[5].champion], [2, 3], 'a champion, by its trait');
  await turn();
  assert.deepEqual(rebuilt, [0, 1, 5], 'the live ones stand again; a body and a foe the stream retypes do not');
  assert.deepEqual(landed, [0, 1, 5], 'and each new body takes its record');
  assert.deepEqual(adoptGsMarks(ctx, FRAME, () => {}), [], 'marks taken are taken once');
});

test('gs marks: the game server\'s foes frame takes the room\'s marks before it lands, and each body whose marks changed is composed again', async () => {
  const { ctx } = dungeon();
  const applied = [];
  const modes = { mode: 'dungeon', dungeonCtx: ctx, setDungeonAuthority() {}, applyDungeonFoes: (id, data) => applied.push([id, data.f.length]) > 0 };
  const host = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  const lane = serveGsLoot(KEY, () => true);
  try {
    assert.equal(host.apply(FRAME), false, 'before the welcome');
    host.welcome(true);
    assert.equal(host.apply(FRAME), true);
    assert.deepEqual([...gsLootLane(KEY).fresh].sort(), ['corpse:0', 'corpse:1', 'corpse:2', 'corpse:3', 'corpse:5'], 'each body whose marks changed, for the next compose');
    assert.equal(lane.fresh.size, 5);
    await turn();
    assert.deepEqual(applied, [[GS_FOE_OWNER, FRAME.f.length], [GS_FOE_OWNER, 1], [GS_FOE_OWNER, 1], [GS_FOE_OWNER, 1]], 'the frame, then each foe stood again');
  } finally {
    host.stop();
    stopGsLoot();
  }
});

test("gs marks: the rebuild is told to keep its new body only while the old one stands alive in its place - not once a frame killed it, nor once another body took the place", async () => {
  const { ctx } = dungeon();
  const asked = [];
  ctx.rebuildFoe = (i, how) => (asked.push([i, how.keep]), new Promise(() => {}));
  adoptGsMarks(ctx, { k: KEY, f: [{ i: 0, t: 20, z: 1 }, { i: 3, t: 20, z: 1 }] }, () => {});
  assert.deepEqual(asked.map(([i]) => i), [0, 3]);
  const [[, keep0], [, keep3]] = asked;
  const [old0, old3] = [ctx.foes[0], ctx.foes[3]];
  assert.deepEqual([keep0(old0), keep3(old3)], [true, true], 'each live in its place');
  old0.dead = true;
  assert.equal(keep0(old0), false, 'a frame killed it while it built');
  assert.equal(keep3({ ...old3 }), false, 'another body stands in its place');
  assert.equal(keep3(old3), true);
});

test('gs marks: a record past the page’s own layout names no foe of it, so a quest’s foe standing there takes no mark', async () => {
  const { ctx, rebuilt } = dungeon();
  // the page laid out three foes; a quest's foe and two more stand past them, where the server laid foes of its own
  Object.defineProperty(ctx, '_layoutFoes', { value: 3 });
  const marksOfRest = () => ctx.foes.slice(3).map((f) => [f.src.eliteFoe ?? false, f.src.champion ?? null]);
  const before = marksOfRest();
  const changed = adoptGsMarks(ctx, FRAME, () => {});
  assert.deepEqual(changed, [0, 1, 2], 'the layout’s own alone');
  assert.deepEqual(marksOfRest(), before, 'the foes past the layout stand as they stood');
  await turn();
  assert.ok(rebuilt.every((i) => i < 3));
});
