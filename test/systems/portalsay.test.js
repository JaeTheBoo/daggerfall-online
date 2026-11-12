// The page's word to its home that it opened a portal (src/systems/portalSay.js): told as the portal opens, again
// where the home was busy, with the count of the save taken before the stone was spent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setPortalHome, portalLeft, portalSaid, PORTAL_SAY_TRIES, PORTAL_SAY_MS } from '../../src/systems/portalSay.js';
import { portalFrameOk } from '../../src/net/realm/leapLaw.js';

const read = (/** @type {string} */ p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
/** A session that answers each ask from `answers`, in order, and keeps what it was asked. */
const session = (/** @type {any[]} */ answers) => {
  /** @type {any[]} */
  const asked = [];
  return {
    asked,
    portal: async (/** @type {number[]} */ to, /** @type {number | undefined} */ n) => {
      asked.push({ to, n });
      const a = answers.shift() ?? { ok: false, why: 'timeout' };
      return { n: n ?? 7, ...a };
    },
  };
};
/** A wait that passes at once and keeps how long it was asked to be. */
const waits = () => {
  /** @type {number[]} */
  const ms = [];
  return { ms, wait: async (/** @type {number} */ n) => void ms.push(n) };
};

test('portal say: a portal is told to the home as it opens, with the far end\'s pixel', async () => {
  const s = session([{ ok: true }]);
  setPortalHome(s);
  assert.equal(await portalSaid({ x: 640, y: 90 }), true);
  assert.deepEqual(s.asked, [{ to: [640, 90], n: undefined }]);
  // past the Bay as on it
  const w = session([{ ok: true }]);
  setPortalHome(w);
  assert.equal(await portalSaid({ x: -300, y: 1400 }), true);
  assert.deepEqual(w.asked[0].to, [-300, 1400]);
  setPortalHome(null);
});

test('portal say: a home that was busy is asked again, with the count the first ask carried', async () => {
  const s = session([{ ok: false, why: 'held' }, { ok: false, why: 'busy' }, { ok: true }]);
  const w = waits();
  setPortalHome(s);
  assert.equal(await portalSaid({ x: 640, y: 90 }, { wait: w.wait }), true);
  assert.deepEqual(s.asked.map((a) => a.n), [undefined, 7, 7], 'the save\'s count is the one taken before the stone was spent');
  assert.deepEqual(w.ms, [PORTAL_SAY_MS, PORTAL_SAY_MS]);
  // it gives up after its tries
  const busy = session(Array.from({ length: 9 }, () => ({ ok: false, why: 'busy' })));
  setPortalHome(busy);
  assert.equal(await portalSaid({ x: 640, y: 90 }, { wait: w.wait }), false);
  assert.equal(busy.asked.length, PORTAL_SAY_TRIES);
  // a refusal that another ask would not change is not asked again: the home may have spent the stone already
  for (const why of ['stone', 'off', 'shape', 'timeout', 'offline']) {
    const no = session([{ ok: false, why }]);
    setPortalHome(no);
    assert.equal(await portalSaid({ x: 640, y: 90 }, { wait: w.wait }), false, why);
    assert.equal(no.asked.length, 1, why);
  }
  setPortalHome(null);
});

test('portal say: with no home, or no pixel, nothing is told', async () => {
  setPortalHome(null);
  assert.equal(await portalSaid({ x: 640, y: 90 }), false);
  const s = session([{ ok: true }]);
  setPortalHome(s);
  for (const bad of [null, undefined, { x: 1.5, y: 2 }, { x: 1 }]) assert.equal(await portalSaid(/** @type {any} */ (bad)), false);
  assert.equal(s.asked.length, 0);
  // a session that left is told nothing, and one with no such method is no home
  portalLeft({});
  assert.equal(await portalSaid({ x: 1, y: 2 }), true);
  portalLeft(s);
  assert.equal(await portalSaid({ x: 1, y: 2 }), false);
  setPortalHome({});
  assert.equal(await portalSaid({ x: 1, y: 2 }), false);
});

test('portal say: the wiring - the stone\'s door says it, the session sends the frame the home reads, and the host hands the session over', () => {
  // told where the stone is spent, and before the portal stands: the pool is the Elite Gates' call's too, which spends none
  const stone = read('src/scenes/portalStoneHost.js');
  const spent = stone.indexOf('if (!spendPortalStone(item, live()))');
  const said = stone.indexOf('void portalSaid(pick.pixel);');
  assert.ok(spent > 0 && said > spent && said < stone.indexOf('portalGates.open(place.at'), 'after the spend, before the portal');
  assert.equal(read('src/scenes/portalGates.js').includes('portalSaid'), false);
  assert.equal(read('src/scenes/eliteGates/egCall.js').includes('portalSaid'), false);
  const home = read('src/systems/realmHome.js');
  assert.match(home, /async portal\(to, n = ckN\) \{/);
  assert.match(home, /link\.send\(\{ t: 'portal', q, n, to \}\);/);
  assert.match(home, /g\.t === 'portaled' && g\.q === q/);
  assert.ok(portalFrameOk({ t: 'portal', q: 1, n: 0, to: [640, 90] }), 'the frame as the session sends it');
  const host = read('src/scenes/realmHomeHost.js');
  assert.match(host, /setPortalHome\(null\);/);
  assert.match(host, /setPortalHome\(s\);/);
  assert.match(host, /portalLeft\(s\);/);
});
