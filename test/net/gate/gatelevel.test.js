// A gate's fighter stands at the level its token signs, in the court and in a court's copy: the share it brings, the
// purse its blows are held to and the level its receipt says. A page's own word of its level stands only where the
// token signs none. tools/mutants/raidfixes.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { fakeRooms } from '../../fakeRoom.mjs';
import * as H from '../../../src/net/hubShards.js';
import { GATE_BRAIN_V, GATE_DMG_WIRE_MAX } from '../../../src/net/wire.js';
import { gateTimes, gateRoomKey } from '../../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, BRAIN_TICK_MS, BOSS_TTK_S, HIT_CAP_X, HIT_KINDS, dpsRef, profileOf } from '../../../src/net/gate/gateBrain.js';

const quiet = async (fn) => { const keep = { info: console.info, warn: console.warn, log: console.log }; console.info = console.warn = console.log = () => {}; try { return await fn(); } finally { Object.assign(console, keep); } };
const DAY = 200;
const TT = gateTimes(DAY);
const KEY = gateRoomKey(DAY);
const at = (x, z) => ({ x: COURT_CENTRE[0] + x, y: 0, z: COURT_CENTRE[2] + z, yaw: 0, pitch: 0 });

/** A court and its copies on a clock of their own, the batches between them driven to rest between steps. */
async function court(fn) {
  const realNow = Date.now;
  let clock = TT.openAt + 1000;
  Date.now = () => clock;
  try {
    return await quiet(async () => {
      const W = fakeRooms({ now: () => clock });
      const F = W.room(KEY);
      const settle = async () => {
        for (let i = 0; i < 6; i++) {
          for (const [k, r] of [...W.made]) if (H.isCourtCopy(k)) await r.room._hubUpFlush();
          await F.room._downFlush();
          for (const [k, r] of [...W.made]) if (H.isCourtCopy(k)) await r.room._hubPoll();
        }
      };
      const into = async (k, peer, pose, who = {}) => {
        const C = W.room(`${KEY}#${k}`), ws = C.connect();
        ws.att.key = KEY; ws.att.ly = k;
        clock += 10;
        await C.hello(ws, peer, pose, who);
        await settle();
        return [C, ws];
      };
      const own = async (peer, pose, who = {}) => { const ws = F.connect(); clock += 10; await F.hello(ws, peer, pose, who); await settle(); return ws; };
      const say = async (R, ws, o) => { await R.raw(ws, JSON.stringify({ t: 'gate', ...o })); await settle(); };
      try { return await fn({ F, into, own, say, pass: (ms) => { clock += ms; } }); } finally {
        for (const [, r] of W.made) { clearTimeout(r.room._upT); clearTimeout(r.room._downT); clearTimeout(r.room._hubCountT); clearTimeout(r.room._owedSoon); clearTimeout(r.room._owedLate); }
      }
    });
  } finally { Date.now = realNow; }
}
const inWord = (lv) => ({ k: 'in', lv, bv: GATE_BRAIN_V });

test('a gate’s fighter whose token signs level 1 fights at level 1, whatever level its page says: its share, its purse and one blow’s cap are level 1’s', async () => {
  await court(async ({ F, own, say, pass }) => {
    const a = await own('peer-0001', at(0, 4), { charLevel: 1 });
    await say(F, a, inWord(60));
    const f = F.room._fight, p = f.players['acct-peer-0001'];
    assert.equal(p.lv, 1, 'the token’s level, not the page’s 60');
    assert.equal(f.max, BOSS_TTK_S * dpsRef(1) * profileOf(f).hpX);
    pass(BRAIN_TICK_MS);
    f.shieldUntil = 0;
    await say(F, a, { k: 'hit', q: 1, d: GATE_DMG_WIRE_MAX, r: HIT_KINDS.Spell });
    assert.ok(p.dealt > 0, 'the blow landed');
    assert.ok(p.dealt <= HIT_CAP_X * dpsRef(1) * profileOf(f).hitX + 1e-9, `one blow is held to level 1’s cap: ${p.dealt}`);
  });
});

test('a gate’s fighter whose token signs a level stands at it when its page says a lower one too, and a token that signs none leaves the page’s word standing', async () => {
  await court(async ({ F, own, say }) => {
    const a = await own('peer-0001', at(0, 4), { charLevel: 40 });
    await say(F, a, inWord(10));
    assert.equal(F.room._fight.players['acct-peer-0001'].lv, 40);
    const b = await own('peer-0002', at(3, 4));
    await say(F, b, inWord(30));
    assert.equal(F.room._fight.players['acct-peer-0002'].lv, 30, 'no level signed: the page’s own');
  });
});

test('a fighter in a court’s copy stands at its token’s level in the court’s fight', async () => {
  await court(async ({ F, into, say }) => {
    const [C, ws] = await into(1, 'peer-0009', at(0, 6), { charLevel: 2 });
    await say(C, ws, inWord(60));
    assert.equal(F.room._fight?.players['acct-peer-0009']?.lv, 2, 'the copy hands the court the level the token signed');
  });
});
