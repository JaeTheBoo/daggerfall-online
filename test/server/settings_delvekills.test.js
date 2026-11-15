// A Delve's kills under the relay's setting `eventKills` (server/src/delveKills.js): a site's foe carries its plan, its
// site, its wave and its page's layer (delveLaw.js delveKillTag), its captain the page's naming, and the game server
// tells each kill; the Worker's door calls the dungeon's room by name, in that layer. Under `server` the kills count
// the wave's deaths and the captain's fall wins the site, and the machine's word counts neither; under `log` they are
// counted beside its word. On a real dungeon Room over fake state (test/fakeRoom.mjs), and the page's tags on the
// real Delve host (test/scenes/delve/delveRig.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { DELVE_KIND_NAMES, DP, HOLD_WAVES, HOLD_GATHER_MS, HOLD_BREATH_MS, HOLD_CAPTAIN_MIN_MS, HOLD_WAVE_MAX_MS, delvePlanHash, delveKillTag } from '../../src/net/delve/delveLaw.js';
import { starClearFloorMs } from '../../src/net/starfall/starfallLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { validDelveIn, validDelveOut, worldRoom } from '../../src/net/wire.js';
import { dungeonOf, seedFor, run } from '../scenes/delve/delveRig.mjs';
import { _setDelveWireForTests, wireDelve } from '../../src/net/delve/delveLink.js';
import { _resetForTests } from '../../src/systems/uiPrefs.js';
import { delvePlaceOf, isDelvePlace } from '../../server/src/delveKills.js';

const KEY = 'dungeon:m7';
const HOLD = { i: 0, kind: 'hold', x: 10, y: 0, z: 20, r: 4, vault: [13.4, 0, 20] };
const tupleOf = (s) => [s.i, DELVE_KIND_NAMES.indexOf(s.kind) + 1, s.x, s.y, s.z, s.r, ...s.vault];
const PLAN = { t: 'dv', k: 'pl', h: delvePlanHash([{ ...HOLD, tier: 'regular' }]), e: 0, s: [tupleOf(HOLD)] };
const word = (o = {}) => ({ t: 'dv', k: 'w', h: PLAN.h, i: 0, lv: 10, o: 1, kw: 0, kn: 0, wc: 0, cf: 0, st: -1, hb: 0, iw: 1, ...o });
const CI = `r${'0c'.repeat(10)}`;
const kill = (s, w, more = {}) => ({ s, ci: CI, k: 'kill', t: 7, l: 3, e: delveKillTag(PLAN.h, 0, w, 0), r: EVENT_ROLE_PACK, q: KEY, a: 'acct-A', h: 40, w: [], ...more });
const seen = (ws) => ws.sent.filter((m) => m.t === 'dv' && m.k === 'dl' && m.i === 0).at(-1);

/** A dungeon's room under `mode`, one player in the Hold's ward, its word a second as it fights. */
async function hold(t, mode) {
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  const warn = console.warn;
  console.warn = () => {};
  t.after(() => {
    Date.now = realNow;
    console.warn = warn;
  });
  eventKillsForget();
  const world = fakeRooms({ now: () => clock, vars: { EVENT_KILLS: mode } });
  const r = world.room(KEY);
  const A = r.connect();
  await r.hello(A, 'id-A', null, { name: 'A', kind: 'linked', tokenSub: 'acct-A', charLevel: 10 });
  const stand = () => r.pose(A, { x: HOLD.x, y: 0, z: HOLD.z, yaw: 0, pitch: 0 });
  await stand();
  const say = async (o) => r.raw(A, JSON.stringify(o));
  const beat = async (ms, o = {}) => {
    for (let k = 0; k < ms; k += 1_000) {
      clock += 1_000;
      await stand();
      await say(word(o));
    }
  };
  await say(PLAN);
  await say(word());
  clock += HOLD_GATHER_MS;
  await stand();
  await say(word());
  assert.equal(seen(A).p, DP.wave, 'the first wave stands');
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  const led = () => r.room._dv.plans.get(PLAN.h).recs.get(0).led;
  /** Every wave cleared on the machine's word, as far as its captain. */
  const toCaptain = async () => {
    for (let w = seen(A).w; w <= HOLD_WAVES; w++) {
      await beat(starClearFloorMs(seen(A).wz, 1) + 1_000);
      await say(word({ kw: w, wc: w }));
      await beat(HOLD_BREATH_MS + 1_000);
    }
    assert.equal(seen(A).p, DP.captain, 'the captain stands');
  };
  return { A, say, beat, led, toCaptain, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('settings, delve kills: under server the wave’s deaths are the server’s kills, and only the captain’s kill wins the site; the machine’s word says neither', async (t) => {
  const { A, say, beat, toCaptain, tell } = await hold(t, 'server');
  assert.equal(await tell([kill(1, 1), kill(2, 1), kill(3, 2)]), 3, 'the dungeon’s room took them');
  assert.equal(seen(A).kn, 2, 'two of wave 1; one stood for wave 2 counts nothing');
  await say(word({ kw: 1, kn: 5 }));
  assert.equal(seen(A).kn, 2, 'the machine’s word of five deaths moves nothing');
  await toCaptain();
  await beat(HOLD_CAPTAIN_MIN_MS + 1_000, { cf: 1 });
  assert.equal(seen(A).p, DP.captain, 'the machine’s word of the captain’s fall wins nothing');
  await tell([kill(4, 0)]);
  assert.equal(seen(A).p, DP.captain, 'nor a foe of no wave that is not its captain');
  await tell([kill(5, 0, { r: EVENT_ROLE_NAMED })]);
  assert.equal(seen(A).p, DP.won, 'the captain’s kill on the server wins it');
  assert.equal(seen(A).me.ea, 1, 'and its earner may open its share');
});

test('settings, delve kills: a captain the server saw fall before it stood its floor wins at the machine’s next word past it', async (t) => {
  const { A, beat, led, toCaptain, tell } = await hold(t, 'server');
  await toCaptain();
  await tell([kill(1, 0, { r: EVENT_ROLE_NAMED })]);
  assert.deepEqual([seen(A).p, led().sc], [DP.captain, 1], 'too soon to win: its fall is kept');
  await beat(HOLD_CAPTAIN_MIN_MS + 1_000);
  assert.equal(seen(A).p, DP.won, 'won past the floor, whatever the word says of the captain');
});

test('settings, delve kills: the door calls the dungeon’s room in the layer its foe’s tag names, and no other kill’s', () => {
  assert.equal(delvePlaceOf(KEY, delveKillTag(PLAN.h, 0, 1, 0)), KEY);
  assert.equal(delvePlaceOf(KEY, delveKillTag(PLAN.h, 0, 1, 2)), `${KEY}#2`);
  assert.equal(delvePlaceOf(worldRoom(100, 200), delveKillTag(PLAN.h, 0, 1, 0)), null, 'a cell is no dungeon');
  assert.equal(delvePlaceOf(KEY, 'st.1.0.1.1.1'), null, 'a star’s kill is a cell’s');
  assert.deepEqual([isDelvePlace(`${KEY}#2`), isDelvePlace(KEY), isDelvePlace(worldRoom(100, 200))], [true, true, false]);
});

test('settings, delve kills: under log the machine’s word counts and the server’s kills are counted beside it', async (t) => {
  const { A, say, led, tell } = await hold(t, 'log');
  await tell([kill(1, 1), kill(2, 1)]);
  assert.deepEqual([seen(A).kn, led().sk?.kn], [0, 2], 'the word’s count, and the server’s two beside it');
  await say(word({ kw: 1, kn: 2 }));
  assert.equal(seen(A).kn, 2, 'the machine’s word counts');
});

test('settings, delve kills: online, the Hold’s foes are asked with their site, wave and layer, and the captain is named', async () => {
  _resetForTests();
  const door = wireDelve({ layer: 2 });
  _setDelveWireForTests({ send: (w) => !!validDelveIn(w), ready: () => true });
  const D = dungeonOf(seedFor('hold'), undefined, { online: () => true });
  const h = delvePlanHash(D.host.sites);
  const s = D.host.sites[0];
  const at = [s.x, s.y, s.z];
  const hear = (m) => door(validDelveOut({ t: 'dv', ph: h, ...m }));
  const dl = (o, me) => ({ k: 'dl', i: s.i, kd: 1, p: DP.idle, w: 0, wz: 0, kn: 0, wl: -1, nd: 0, fo: 1, nx: 0, rs: 0, ...o, me: { fm: 1, hd: -2, ea: 0, pa: 1, ...me } });
  await run(D, 100, at);
  hear(dl({ p: DP.gather, wl: 1_000 }, { fm: 0 }));
  hear({ k: 'ev', i: s.i, ev: [{ k: 'wave', w: 1, wz: 4 }] });
  hear(dl({ p: DP.wave, w: 1, wz: 4, wl: HOLD_WAVE_MAX_MS }, { fm: 0 }));
  await run(D, 300, at);
  hear(dl({ p: DP.wave, w: 1, wz: 4, wl: HOLD_WAVE_MAX_MS }));
  await run(D, 300, at);
  assert.equal(D.stood.length, 4, 'the wave stood, on my machine');
  assert.ok(D.stood.every((f) => f.eventTag === delveKillTag(h, s.i, 1, 2) && f.eventChief !== true), 'each of wave 1, in layer 2');
  for (const f of D.stood) Object.assign(f, { dead: true, entity: { ...f.entity, health: 0 } });
  hear({ k: 'ev', i: s.i, ev: [{ k: 'captain', traits: 0 }] });
  hear(dl({ p: DP.captain, w: HOLD_WAVES, wl: 60_000 }));
  await run(D, 300, at);
  const cap = D.stood.find((f) => f._delve?.cap);
  assert.deepEqual([cap?.eventTag, cap?.eventChief], [delveKillTag(h, s.i, 0, 2), true], 'the captain, named');
  D.host.destroy();
  wireDelve({});
  _setDelveWireForTests(null);
});
