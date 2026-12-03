// One level a member aboard a Sky Ketch: the share it brings the Tonal Warden stands on the level its purse stands on,
// the one it boarded at (its token's, or 1 where the token signs none). The `in` word's own level is not read.
// tools/mutants/raidfixes.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { voyageWord } from '../../../src/net/ketch/ketchBrain.js';
import { KW_TTK_S, KW_SHARE_X } from '../../../src/net/ketch/ketchWarden.js';
import { dpsRef } from '../../../src/net/gate/gateBrain.js';
import { toBridge, poseOf, seeded } from './ketchSim.mjs';

test('a Ketch’s member joins the Warden’s fight at the level it boarded at, whatever level its `in` says: its share and its purse stand on one level', () => {
  const { V, now, core } = toBridge(2), rng = seeded(9);
  assert.equal(V.players.mem0.lv, 30, 'boarded at 30');
  V.players.mem1.lv = 1;   // as the relay boards a member whose token signs no level
  voyageWord(V, 'mem0', { k: 'in', lv: 5 }, poseOf(core.mem0), now, rng);
  voyageWord(V, 'mem1', { k: 'in', lv: 60 }, poseOf(core.mem1), now, rng);
  const f = V.wf;
  assert.deepEqual([f.players.mem0.lv, f.players.mem1.lv], [30, 1], 'each at its boarded level, not its word’s');
  assert.equal(f.players.mem1.share, KW_TTK_S * dpsRef(1) * KW_SHARE_X, 'a level-1 purse brings a level-1 share');
  assert.equal(f.max, KW_TTK_S * KW_SHARE_X * (dpsRef(30) + dpsRef(1)));
  for (const s of ['mem0', 'mem1']) assert.equal(f.players[s].lv, V.players[s].lv, `${s}: the share’s level is the purse’s`);
});
