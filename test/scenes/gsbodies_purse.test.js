// Coin taken off the body of a foe a game server holds, by a character whose purse a home holds
// (src/scenes/gsBodyHost.js, src/systems/roomLoot.js liftPiece, src/systems/gainGate.js). The server grants the coin
// and the home tells it as a change, so the page claims it of nobody and never reads it as gold paid out: a coin the
// page said it spent comes off the home's count, and the grant would only put it back.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsBodies } from '../../src/scenes/gsBodyHost.js';
import { goldStack, takeOneInto } from '../../src/systems/inventory.js';
import { baseSignature } from '../../src/systems/roomLoot.js';
import { setGainHome, goldRead, goldPlaced, gainPending } from '../../src/systems/gainGate.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { placeChange } from '../../src/net/realm/homeChange.js';

const G = 7;
const tick = () => new Promise((r) => setTimeout(r, 5));

/** A page with a home, 100 gold, and one fallen foe the server holds with 25 gold on it. */
function rig() {
  const lane = { key: 'world:1,1', bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: () => null };
  const entity = { items: [], goldPieces: 100 };
  const foe = { _gs: 3, dead: true, corpse: true, entity: { items: [] }, corpseDisabled: false };
  /** @type {any[]} */
  const sent = [];
  /** @type {{ cs: string[], sp: number }[]} */
  const frames = [];
  const session = {
    act: async () => ({ ok: true }),
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      frames.push({ cs: cs.map((c) => `${c.k}:${c.c}`), sp });
      return { ok: true, rs: cs.map((c) => ({ i: c.i, c: 0, why: 'proof' })) };
    },
  };
  setActHome(session, entity);
  setGainHome(session, entity, { later: () => {} });
  const bodies = createGsBodies({ send: (f) => (sent.push(f), true), lane: () => lane, entity, selfId: () => 'mac-0001', say: () => {}, now: () => 1000 });
  const word = (extra = {}) => ({ k: 'enc:3', g: G, lv: 2, tm: 55, s: [], si: [], ...extra });
  const items = [goldStack(25)];
  lane.bases.set('enc:3', { g: G, h: baseSignature(items), items: items.map((it) => ({ ...it })), full: items.map((it) => it.stackCount ?? null) });
  bodies.loot({ l: [word()] });
  bodies.fell(foe);
  goldRead();
  /** The server's verdict, with the home's change for what it granted, as the page hears the two. */
  const verdict = (/** @type {number} */ g) => {
    if (g > 0) {
      placeChange(entity, { c: g });
      goldPlaced(g);
    }
    bodies.loot({ l: [word({ ...(g > 0 ? { x: [0] } : {}), y: [[sent.at(-1).w.q[0].id, g]] })] });
  };
  const done = () => {
    setGainHome(null);
    setActHome(null);
  };
  return { entity, foe, bodies, frames, sent, verdict, done };
}

test('a server body\'s coin, granted: the purse holds it once, nothing is claimed and nothing is read as spent (mutants: the lift read as spent; the coin claimed bare)', async () => {
  const p = rig();
  try {
    assert.equal(takeOneInto(p.entity, p.foe.entity.items, p.foe.entity.items[0])?.stackCount, 25);
    assert.deepEqual([p.entity.goldPieces, gainPending(p.entity)], [125, 0], 'shown at once, and claimed of nobody');
    p.bodies.of(p.foe).after();
    assert.deepEqual([p.entity.goldPieces, p.sent.length], [100, 1], 'out of the hands until the verdict, which is asked');
    await tick();
    assert.equal(goldRead(), 0, 'coin that waits for its verdict was paid to nobody');
    p.verdict(25);
    assert.equal(p.entity.goldPieces, 125, 'the home\'s change is the coin, once');
    assert.equal(goldRead(), 0);
    await tick();
    assert.deepEqual(p.frames, [], 'the home heard no claim and no gold spent');
  } finally {
    p.done();
  }
});

test('a server body\'s coin, refused: the purse is as it was, and nothing is read as spent', async () => {
  const p = rig();
  try {
    takeOneInto(p.entity, p.foe.entity.items, p.foe.entity.items[0]);
    p.bodies.of(p.foe).after();
    p.verdict(0);
    await tick();
    assert.deepEqual([p.entity.goldPieces, goldRead(), p.frames], [100, 0, []]);
  } finally {
    p.done();
  }
});

test('gold the player does pay out is still read as spent beside a take', async () => {
  const p = rig();
  try {
    takeOneInto(p.entity, p.foe.entity.items, p.foe.entity.items[0]);
    p.bodies.of(p.foe).after();
    p.entity.goldPieces -= 30;
    assert.equal(goldRead(), 30);
    await tick();
    assert.deepEqual(p.frames, [{ cs: [], sp: 30 }]);
  } finally {
    p.done();
  }
});
