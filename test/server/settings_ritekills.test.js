// The faithful's kills under the relay's setting `eventKills` (server/src/riteKills.js): each of a circle's faithful
// carries its circle (gateRite.js riteKillTag), and the game server tells each kill to the circle's cell. Under
// `server` the Summoner's kill breaks the rite and the hub is told, every one of the day's faithful killed opens the
// cage, and a word says neither; under `log` the falls are counted beside the words. On real Rooms over fake state
// (test/fakeRoom.mjs), the kills through the Worker's half of the door (eventKills.js tellEventKills); the page's tag
// on the real rite host with a stand-in pool.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { riteNativeOf, riteLocalOf, riteFaithfulOf, riteKillTag, RITE_UNITS_PER_M, RITE_SUMMONER_CAREER } from '../../src/net/gate/gateRite.js';
import { gateTimes } from '../../src/net/gate/gateLaw.js';
import { EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';
import { worldRoom, RITE_KEY } from '../../src/net/wire.js';
import { createRiteHost } from '../../src/scenes/riteHost.js';
import { restoreModSaveRecords } from '../../src/systems/modSaveData.js';

const DAY = 200;
const TT = gateTimes(DAY);
const PX = 300;
const PY = 200;
const CELL = worldRoom(PX, PY);
const CI = `r${'0b'.repeat(10)}`;
const [NX, NZ] = riteNativeOf(DAY, PX, PY);
const AT = { x: NX + 3 * RITE_UNITS_PER_M, y: 0, z: NZ, yaw: 0, pitch: 0 };
const FAITHFUL = riteFaithfulOf(DAY);
const kill = (s, career) => ({ s, ci: CI, k: 'kill', t: career, l: 3, e: riteKillTag(DAY, PX, PY), r: EVENT_ROLE_PACK, q: CELL, a: 'acct-peer-0001', h: 40, w: [] });
const settle = async () => {
  for (let i = 0; i < 12; i++) await new Promise((r) => setImmediate(r));
};

async function rite(t, mode) {
  const realNow = Date.now;
  Date.now = () => TT.omenAt + 60_000;
  const warn = console.warn;
  console.warn = () => {};
  t.after(() => {
    Date.now = realNow;
    console.warn = warn;
  });
  eventKillsForget();
  const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: mode } });
  const cell = world.room(CELL);
  const ws = cell.connect();
  await cell.hello(ws, 'peer-0001', AT);
  const say = (o) => cell.raw(ws, JSON.stringify({ t: 'rite', d: DAY, px: PX, py: PY, s: 0, f: 0, ...o }));
  const circle = () => cell.store.get(RITE_KEY)?.c?.[`${PX},${PY}`] ?? null;
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  return { say, circle, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('settings, rite kills: each of the faithful the rite host stands carries its circle’s tag', async () => {
  restoreModSaveRecords({});
  const [E, N] = riteLocalOf(DAY);
  const made = [];
  const host = createRiteHost({
    now: () => TT.omenAt + 60_000,
    omen: () => ({ site: { day: DAY, px: PX, py: PY, place: 'Copperham', near: 'Copperham' } }),
    pixelTranslation: () => [0, 0, 0],
    groundAt: () => 0,
    feet: () => [E + 50, 0, N],
    online: () => true,
    foes: {
      spawn: async (career, [x, z], o) => {
        const f = { mobileType: career, site: o.site, transient: true, position: [x, 0, z], entity: { maxHealth: 10, health: 10 }, ai: {} };
        made.push(f);
        return f;
      },
      list: () => made,
      drop: () => {},
      remove: () => {},
      reclaim: () => {},
      campId: () => 1,
    },
    peerSprang: () => false,
    peerHeldAgo: () => null,
    forgetPeer: () => {},
    sprang: () => {},
    unsprang: () => {},
    struckAt: () => null,
    send: () => true,
    say: () => {},
    sayNear: () => {},
  });
  host.frame();
  await settle();
  host.frame();
  assert.equal(made.length, FAITHFUL.length, 'the faithful stood');
  assert.ok(made.every((f) => f.eventTag === riteKillTag(DAY, PX, PY)), 'each asked of the server with its circle');
  restoreModSaveRecords({});
});

test('settings, rite kills: under server the Summoner’s kill breaks the rite and the hub is told, and the last of the faithful opens the cage; the words say neither', async (t) => {
  const { say, circle, tell } = await rite(t, 'server');
  await say({ s: 0, f: 1, c: 1 });
  assert.equal(circle(), null, 'a word that the Summoner and every one fell moves nothing');
  const rest = FAITHFUL.filter((m) => !m.summoner);
  assert.notEqual(rest[1].career, rest[0].career, 'the day’s first two of the faithful are of two careers');
  assert.equal(await tell(rest.slice(1).map((m, i) => kill(i + 1, m.career))), rest.length - 1, 'the circle’s cell took them');
  assert.deepEqual([circle().f, circle().cl ?? 0], [0, 0], 'the Summoner stands, and one of the faithful');
  await tell([kill(50, RITE_SUMMONER_CAREER)]);
  assert.equal(circle().f, 1, 'the Summoner’s kill breaks the rite');
  assert.equal(circle().told, 1, 'and the hub is told, with the one account the kills named');
  await tell([kill(50, RITE_SUMMONER_CAREER), kill(51, rest[1].career)]);
  assert.equal(circle().cl ?? 0, 0, 'a kill sent again, and one more of a career already counted, open nothing');
  await tell([kill(52, rest[0].career)]);
  assert.equal(circle().cl, 1, 'the last of the day’s faithful opens the cage');
});

test('settings, rite kills: under log the words break the rite and the server’s kills are counted beside them', async (t) => {
  const { say, circle, tell } = await rite(t, 'log');
  await say({ s: 1 });
  await tell([kill(1, RITE_SUMMONER_CAREER)]);
  assert.deepEqual([circle().f, circle().sk?.rt?.f], [0, 1], 'the words’ break, and the server’s beside it');
  await say({ s: 1, f: 1 });
  assert.equal(circle().f, 1, 'the word breaks it');
});
