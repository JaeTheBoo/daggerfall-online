// A fallen star's defender is counted at the level its word says, never above the one its token signs: the band the
// star's foes are drawn at and the level its receipt says read it. tools/mutants/raidfixes.json.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { STAR_HOUR_MS, starTimes, starNativeOf, starLedgerId, starLevelBound } from '../../../src/net/starfall/starfallLaw.js';
import { worldRoom } from '../../../src/net/wire.js';
import { fakeRooms } from '../../fakeRoom.mjs';
import { FESTIVALS } from '../../../src/net/festivalLaw.js';

const quiet = async (fn) => { const w = console.warn, i = console.info; console.warn = () => {}; console.info = () => {}; try { return await fn(); } finally { console.warn = w; console.info = i; } };
const N = Math.ceil(FESTIVALS[0].fromMs / STAR_HOUR_MS) + 5, K = 0, PX = 100, PY = 200;
const T = starTimes(N, K);
const ON = (() => { const [x, z] = starNativeOf(N, K, PX, PY); return { x, y: 0, z, yaw: 0, pitch: 0 }; })();
const word = (o = {}) => ({ n: N, k: K, px: PX, py: PY, lv: 12, s: 0, o: 0, kw: 0, kn: 0, wc: 0, hb: 0, mf: 0, ...o });

async function withStar(fn) {
  const realNow = Date.now; const clock = T.fallAt + 1000; Date.now = () => clock;
  const r = fakeRooms({ now: () => clock }).room(worldRoom(PX, PY));
  const say = (ws, o = {}) => r.raw(ws, JSON.stringify({ t: 'star', ...word(o) }));
  try { await quiet(() => fn({ r, say })); } finally { Date.now = realNow; }
}

test('the level a star’s word may say: its own, held to the level the token signs, and its own where the token signs none', () => {
  assert.equal(starLevelBound(60, 3), 3, 'never above the token’s');
  assert.equal(starLevelBound(5, 40), 5, 'a speaker may say a lower one');
  assert.equal(starLevelBound(12, 12), 12);
  for (const none of [undefined, null, 0, -4, 2.5, '7']) assert.equal(starLevelBound(33, none), 33, `no level signed (${String(none)})`);
});

test('a star’s cell counts a defender at its token’s level when its page says a higher one, at the page’s when it says a lower one or the token signs none', async () => {
  await withStar(async ({ r, say }) => {
    const a = r.connect(), b = r.connect(), c = r.connect();
    await r.hello(a, 'peer-0001', ON, { charLevel: 3 });
    await r.hello(b, 'peer-0002', ON, { charLevel: 40 });
    await r.hello(c, 'peer-0003', ON);
    await say(a, { lv: 60 }); await say(b, { lv: 12 }); await say(c, { lv: 25 });
    const led = r.room._stars.get(starLedgerId(word()));
    assert.equal(led.a['acct-peer-0001'].lv, 3, 'the token’s 3, not the page’s 60');
    assert.equal(led.a['acct-peer-0002'].lv, 12, 'a lower word stands');
    assert.equal(led.a['acct-peer-0003'].lv, 25, 'no level signed: the word’s own');
  });
});
