// A world event's foe kept from dying on its page until the game server holds it (scenes/gsEventTag.js
// eventHoldKept, scenes/gsLedHost.js `eventKept`, the street pool's damage door): under the relay's `eventKills` =
// `server` an event counts the kills the server holds, so a raider felled here before its hold, or in the gap while
// it is asked for again after a new tag, would count for nobody. The real street pool and the real led host, in a
// cell of the open world; the server's answers are the frames it sends.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createGsLedHost } from '../../src/scenes/gsLedHost.js';
import { EVENT_HOLD_WAIT_MS } from '../../src/scenes/gsEventTag.js';
import { setLedHost } from '../../src/systems/ledDoor.js';

const RAID = '3:7:600';
const OTHER_RAID = '3:7:601';
const CELL = 'world:12,27';
const ORC = 7;
const stubTex = { getSize: () => ({ width: 64, height: 120 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };

/** The street pool and the led host of a page in CELL, the host's frames kept and its clock in the test's hand. */
function street(t) {
  const sent = [];
  const clock = { now: 0 };
  const host = createGsLedHost({ mode: 'exterior' }, { send: (f) => sent.push(f) > 0, selfId: () => 'me', frameOf: () => ({ at: [0, 0, 0] }), now: () => clock.now, log: () => {} });
  host.welcome(true, CELL);
  t.after(() => {
    host.stop();
    setLedHost(null);
  });
  const pool = createExteriorFoes({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {}, textures: new Map() },
    collider: { raycast: () => 0.5, heightAt: () => 0 },
    fetchBytes: async (name) => {
      if (name === 'MONSTER.BSA') return Uint8Array.from([0, 0, 0x00, 0x01]);
      throw new Error(`no ${name} here`);
    },
    getTexture: async () => stubTex,
    uploadRecordFrame: () => {},
    currentMinute: () => 1000,
    playerEntity: { level: 1, reflexes: 2, skills: 30, items: [], stats: { strength: 50, agility: 50, luck: 50 } },
    audio: null, onPlayerHurt: () => {}, rand: () => 0.5, rolls: () => 0.5,
  });
  const raider = async () => {
    // a raid's spawner tags its foe just after it stands, so the pool's first ask waits a report for the tag
    const f = await pool.spawnFoe(ORC, [5, 0, 5], { feetGiven: true, transient: true });
    f.raidKey = RAID;
    return f;
  };
  // the pool steps once, as the world's frame does, and takes the led host's door
  pool.update(0, [0, 0, 0], [0, 1.6, 0]);
  /** My blow that would fell `f` many times over. */
  const fell = (f) => pool.damageFoe(f, 10_000, [0, 0, 0], null, { fromPlayer: true, kind: 'melee' });
  /** The led host's next report, which asks for each foe of the pool not yet asked for. */
  const report = () => host.pump((clock.now += 250));
  return { host, pool, sent, clock, raider, fell, report, asks: () => sent.filter((f) => f.t === 'stand') };
}

test('settings, event hold: a raider struck down before the server holds it stands on its last health, and once held its death is the server’s', async (t) => {
  const S = street(t);
  const f = await S.raider();
  S.fell(f);
  assert.deepEqual([f.dead, f.entity.health], [false, 1], 'kept from dying before its first ask');
  S.report();
  const ask = S.asks().at(-1);
  assert.equal(ask?.ek, RAID, 'asked with its raid’s tag');
  S.fell(f);
  assert.deepEqual([f.dead, f.entity.health], [false, 1], 'and while its ask is on its way');
  S.host.stood({ t: 'stood', n: ask.n, i: 41 });
  assert.equal(S.host.door.held(f), true);
  S.fell(f);
  assert.ok(S.sent.some((fr) => fr.t === 'hit' && fr.i === 41), 'held: the blow is told to the server, whose copy dies of it and is counted');
  assert.equal(f.dead, false, 'the page lands nothing of its own on a held foe');
  S.host.foes({ x: [{ i: 41, h: 0, d: 1 }] });
  assert.equal(f.dead, true, 'and the server’s record of the death is kept from it no longer');
});

test('settings, event hold: a raider retagged after its hold is kept again in the gap while it is asked for anew', async (t) => {
  const S = street(t);
  const f = await S.raider();
  S.fell(f);
  S.report();
  S.host.stood({ t: 'stood', n: S.asks().at(-1).n, i: 7 });
  f.entity.health = f.entity.maxHealth;
  S.clock.now += EVENT_HOLD_WAIT_MS * 4;
  f.raidKey = OTHER_RAID;
  S.report();
  assert.ok(S.sent.some((fr) => fr.t === 'gone' && fr.i === 7), 'let go: the copy the server held carried the old tag');
  S.fell(f);
  assert.deepEqual([f.dead, f.entity.health], [false, 1], 'a fresh wait: kept from dying until it is held again');
  S.report();
  assert.equal(S.asks().at(-1).ek, OTHER_RAID, 'asked for again with its new tag');
});

test('settings, event hold: a raider waits at most its while, and one the server refused is the page’s to kill', async (t) => {
  const S = street(t);
  const late = await S.raider();
  S.fell(late);
  assert.equal(late.dead, false);
  S.clock.now += EVENT_HOLD_WAIT_MS;
  S.fell(late);
  assert.equal(late.dead, true, 'no hold came in its while: it dies here');
  const refused = await S.raider();
  S.report();
  S.host.stood({ t: 'stood', n: S.asks().at(-1).n, no: 1 });
  S.fell(refused);
  assert.equal(refused.dead, true, 'refused: the page’s own foe');
  const plain = await S.pool.spawnFoe(ORC, [6, 0, 6], { feetGiven: true });
  S.fell(plain);
  assert.equal(plain.dead, true, 'a foe of no event dies as it always did');
});
