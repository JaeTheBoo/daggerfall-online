// The feeder of made-up measure (tools/metricsFake.mjs): every batch it makes is one the law takes, the seed alone
// decides them, and fed through the service's two real doors they are kept once and read back by an admin.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { metricBatchOk, metricMinuteOf, metricJoinOf, METRIC_MINUTE_MS, METRIC_MAX_AGE_MS, METRIC_EVENT_KINDS } from '../../src/net/metricsLaw.js';
import { METRICS_MAX_BYTES } from '../../src/net/gsMetricsLaw.js';
import { ownerStaffSession } from '../staffKeySignIn.mjs';
import { FAKE_PLACES, FAKE_CAST, fakeScene, fakeBatch, fakeMinute, fakePoster, fakeFeed, parseFakeArgs } from '../../tools/metricsFake.mjs';

const { subtle } = globalThis.crypto;

test('the fake measure: every batch is one the law takes, within a batch\'s bytes, at real rooms with their pixels, and the seed and the minute alone decide it', () => {
  const last = metricMinuteOf(1_794_850_000_000);
  const ids = new Set();
  const kinds = new Set();
  let spikes = 0;
  // two hours of minutes, each judged at the moment a feeder would tell it
  for (let i = 0; i < 120; i++) {
    const minute = last - i * METRIC_MINUTE_MS;
    const scene = fakeScene(7, minute);
    if (scene.spike) spikes++;
    const tellers = fakeMinute(7, minute, 3);
    assert.deepEqual(tellers.map((b) => b.src), ['gs', 'home', 'home', 'home']);
    for (const b of tellers) {
      assert.equal(metricBatchOk(b, minute + METRIC_MINUTE_MS + 2000), true, `${b.src} at ${minute}`);
      assert.ok(JSON.stringify(b).length < METRICS_MAX_BYTES / 4);
      ids.add(b.id);
      for (const e of b.ev) kinds.add(e.k);
      for (const e of b.ev.filter((x) => x.r)) assert.ok(FAKE_PLACES.some(([r, x, y]) => r === e.r && x === e.x && y === e.y), 'an event stands at a place of the list');
      for (const e of b.ev.filter((x) => x.c)) assert.ok(FAKE_CAST.some((who) => who.c === e.c && who.a === e.a), 'and names one of the cast');
    }
    const [gs, ...homes] = tellers;
    const seats = gs.rows.find(([k]) => k === 'seats')[1];
    assert.equal(seats, scene.seats);
    assert.equal(homes.reduce((n, b) => n + b.rows.find(([k]) => k === 'homes')[1], 0), seats, 'the relay processes hold the seated between them');
    if (scene.spike) {
      assert.ok(gs.rows.find(([k]) => k === 'tick.p99')[1] >= 45, 'a spike shows in the tick');
      const crowded = gs.rooms.find(([room]) => room === scene.crowd[0]);
      assert.deepEqual([crowded[3], crowded[4]], [38, 300], 'with its crowded room');
      assert.ok(gs.ev.some((e) => e.k === 'slow' && e.r === scene.crowd[0]));
    }
  }
  assert.equal(ids.size, 120 * 4, 'every batch its own id');
  assert.ok(spikes >= 4, 'a spike or two in two hours');
  for (const k of ['cheat', 'watch', 'move', 'vitals', 'death', 'slow']) assert.ok(kinds.has(k), `${k} events told`);
  assert.ok([...kinds].every((k) => Object.hasOwn(METRIC_EVENT_KINDS, k)));
  // the seats rise and fall
  const seated = Array.from({ length: 24 * 60 }, (_, i) => fakeScene(7, last - i * METRIC_MINUTE_MS).seats);
  assert.ok(Math.max(...seated) - Math.min(...seated) >= 60);
  // the seed decides: the same again, another seed another story
  assert.deepEqual(fakeBatch({ seed: 7, src: 'gs', minute: last }), fakeBatch({ seed: 7, src: 'gs', minute: last }));
  assert.notDeepEqual(fakeBatch({ seed: 7, src: 'gs', minute: last }).rows, fakeBatch({ seed: 8, src: 'gs', minute: last }).rows);
  assert.notEqual(fakeBatch({ seed: 7, src: 'home', minute: last, proc: 0 }).id, fakeBatch({ seed: 7, src: 'home', minute: last, proc: 1 }).id);
  // a place past the Bay is among them, and every key joins as its family says
  assert.ok(FAKE_PLACES.some(([, x, y]) => x > 999 || y < 0));
  assert.ok(fakeMinute(7, last).flatMap((b) => b.rows).every(([k]) => ['sum', 'gauge'].includes(metricJoinOf(k))));
});

test('the fake measure: fed through the two real doors it is kept, a second feed of the same minutes adds nothing, and an admin reads it back', async () => {
  _resetVaultKey();
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const vaultKey = 'f'.repeat(48);
  const s = await standService({ GS_GRANT_PUBLIC_KEY: pub, GS_GRANT_AUDIENCE: 'beta', VAULT_KEY: vaultKey, STAFF_METRICS: 'on', DEVELOPER_HANDLES: 'boss' });
  const raw = s.env.DB._raw;
  const count = (table) => Number(raw.prepare(`SELECT COUNT(*) AS n FROM ${table}`).get().n);
  const post = fakePoster({ url: 'https://accounts.invalid/', gsKey: pair.privateKey, vaultKey, audience: 'beta', fetch: (u, init) => s.fetch(u, init) });
  const said = [];
  const feed = () => fakeFeed({ post, seed: 7, procs: 2, back: 6, once: true, say: (line) => said.push(line) }).done;
  const last = metricMinuteOf(Date.now()) - METRIC_MINUTE_MS;
  await feed();
  assert.match(said[0], /^back-dated 6 minutes: 18 batches kept, 0 known already, 0 refused$/);
  assert.equal(count('metric_batches'), 18);
  const rows = count('metric_minutes');
  await feed();
  assert.match(said[1], /: \d+ batches kept, \d+ known already, 0 refused$/);
  // a minute may have turned between the two feeds: all but its three batches are known
  assert.ok(count('metric_batches') <= 21 && count('metric_minutes') - rows < 80);
  assert.equal(raw.prepare("SELECT v, n FROM metric_minutes WHERE src = 'home' AND k = 'homes' AND minute = ?").get(last - 3 * METRIC_MINUTE_MS).n, 2, 'two relay processes told it, once each');

  await s.registered('Boss');
  const staff = (await ownerStaffSession(s, 'Boss')).body.session;
  const read = async (path) => (await s.fetch(`https://accounts.invalid${path}`, { headers: { 'x-staff-session': staff } })).json();
  const now = await read('/v1/metrics/now');
  assert.ok(now.last.gs > 0 && now.last.home > 0);
  assert.equal(now.head.seats, fakeScene(7, now.minute.gs).seats);
  assert.equal(now.head.homes, now.head.seats);
  const series = await read(`/v1/metrics/series?from=${last - 5 * METRIC_MINUTE_MS}&to=${last + METRIC_MINUTE_MS}&keys=seats,gold.*,cheat.*`);
  assert.deepEqual(series.keys.seats.pts.slice(0, 6).map(([t, v]) => [t, v]), Array.from({ length: 6 }, (_, i) => [last - (5 - i) * METRIC_MINUTE_MS, fakeScene(7, last - (5 - i) * METRIC_MINUTE_MS).seats]));
  assert.ok(Object.keys(series.keys).filter((k) => k.startsWith('gold.')).length >= 6, 'gold in and out by several sources');
  const rooms = await read('/v1/metrics/rooms');
  assert.ok(rooms.rooms.length >= 4 && rooms.rooms.every((r) => FAKE_PLACES.some(([room, x, y]) => room === r.r && x === r.x && y === r.y)));
  const events = await read('/v1/metrics/events?limit=500');
  assert.equal(events.ev.length, count('metric_events'));
  // the door refuses the feeder a minute older than the law takes
  const old = await post(fakeBatch({ seed: 7, src: 'home', minute: last - METRIC_MAX_AGE_MS - 2 * METRIC_MINUTE_MS }));
  assert.deepEqual([old.status, old.body], [400, { error: 'metrics-shape' }]);
  assert.deepEqual(await post(fakeBatch({ seed: 7, src: 'gs', minute: last - METRIC_MAX_AGE_MS - 2 * METRIC_MINUTE_MS })), { status: 0, body: { error: 'not-sealed' } });
});

test('the fake measure: its options are checked: one of a stand or an address, and a back-date within what the doors take', () => {
  assert.deepEqual([parseFakeArgs(['--stand']).stand, parseFakeArgs(['--stand']).history, parseFakeArgs(['--stand', '--once']).once], [true, 48, true]);
  const fed = parseFakeArgs(['--url', 'http://127.0.0.1:8961', '--seed', '11', '--back', '12', '--procs', '4']);
  assert.deepEqual([fed.url, fed.seed, fed.back, fed.procs, fed.stand], ['http://127.0.0.1:8961', 11, 12, 4, false]);
  for (const bad of [[], ['--stand', '--url', 'http://x'], ['--url', 'http://x', '--back', '30'], ['--stand', '--procs', '0'], ['--stand', '--nope'], ['--stand', '--seed', 'x']])
    assert.throws(() => parseFakeArgs(bad), undefined, bad.join(' '));
});
