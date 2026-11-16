// The holder's Vestiges on a blow the game server rolled on an Elite Breach's body (server/src/egBlows.js egHeldOn), as
// its page lays them on its own number (net/eliteGates/egVestige.js egHolderBlow): Searing Edge's fire on a landed
// swing, Momentum's stacks counted from the blows the server landed, Bloodied Fury by the room's count, Overcharge on a
// spell. A miss stays nothing and builds nothing; a round of a lasting harm takes and builds no stack.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { egHeldOn } from '../../server/src/egBlows.js';
import { EG_V_BY_KEY, egHolderBlow } from '../../src/net/eliteGates/egVestige.js';
import { egHolderBlow as pageHolderBlow } from '../../src/systems/eliteGates/spireVestiges.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';

const vId = (key) => EG_V_BY_KEY[key].id;
const near = (a, b) => Math.abs(a - b) < 1e-9;

test('the holder\'s Vestiges on the game server\'s roll, as the page lays them: the fire on a landed swing alone, a stack a landed blow on one body to its cap, none built by a miss or a round, a new body starting again, Bloodied Fury under half the room\'s count, Overcharge on a spell (mutants: the miss; the stacks; the round; the count\'s line)', () => {
  assert.equal(pageHolderBlow, egHolderBlow, 'one law, the page\'s and the relay\'s');
  const vs = [[vId('searing'), 3], [vId('momentum'), 1], [vId('bloodied'), 3], [vId('overcharge'), 3]];
  const mm = { vs, bd: { v: 1 } };
  const B = { mem: { a: mm } };
  const on = (i, q, r, d, rd = false) => egHeldOn(B, 'a', { i, q, r }, d, rd);
  assert.equal(on(5, 1, HIT_KINDS.Melee, 0), 0, 'a miss: nothing, no fire');
  assert.equal(on(5, 2, HIT_KINDS.Melee, 100), 109, 'the first landed swing: the fire, no stack (the miss built none)');
  assert.equal(on(5, 3, HIT_KINDS.Shaft, 100), 104, 'a stack on that body');
  assert.equal(on(5, 3, HIT_KINDS.Shaft, 100), 108, 'the same blow on it again builds none more');
  assert.equal(on(6, 4, HIT_KINDS.Shaft, 100), 100, 'another body: again from none');
  assert.ok(near(on(6, 5, HIT_KINDS.Spell, 100, true), 120), 'a round: Overcharge, no stack');
  assert.equal(on(6, 6, HIT_KINDS.Shaft, 100), 104, 'and it built none');
  on(6, 7, HIT_KINDS.Shaft, 100);
  on(6, 8, HIT_KINDS.Shaft, 100);
  mm.bd.v = 0.4;
  assert.ok(near(on(6, 9, HIT_KINDS.Shaft, 100), 100 * 1.12 * 1.25), 'three stacks at most, and Bloodied Fury under half the count');
  // a cheat holds none: the roll as the server rolled it
  const bare = { mem: { b: { vs: [], bd: { v: 0.1 } } } };
  assert.equal(egHeldOn(bare, 'b', { i: 1, q: 1, r: HIT_KINDS.Melee }, 80, false), 80);
  assert.equal(egHeldOn(bare, 'x', { i: 1, q: 1, r: HIT_KINDS.Melee }, 80, false), 0, 'no member: nothing');
});
