// Who broke a rite, under the relay's setting `eventKills` (server/src/riteKills.js): under `server` the breakers are
// the accounts the game server's kills name as strikers of the circle's faithful, each once, and a page's word that
// it struck (`s`) lists nobody; the hub then pays the breach's kill to those. Under `log` the words list the breakers
// as before and the circle logs where they and the kills' strikers differ; under `page` the kills reach no circle.
// On real Rooms over fake state (test/fakeRoom.mjs), the kills through the Worker's half of the door.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { riteNativeOf, riteFaithfulOf, riteKillTag, riteWordUnderServer, RITE_UNITS_PER_M, RITE_SUMMONER_CAREER } from '../../src/net/gate/gateRite.js';
import { gateTimes } from '../../src/net/gate/gateLaw.js';
import { EVENT_ROLE_PACK, EVENT_KILL_GRACE_MS } from '../../src/net/eventKillLaw.js';
import { worldRoom, RITE_KEY, SOCIAL_ROOM, RITE_INTERNAL_DAY } from '../../src/net/wire.js';

const DAY = 200;
const TT = gateTimes(DAY);
const PX = 300;
const PY = 200;
const CELL = worldRoom(PX, PY);
const CI = `r${'0b'.repeat(10)}`;
const [NX, NZ] = riteNativeOf(DAY, PX, PY);
const AT = { x: NX + 3 * RITE_UNITS_PER_M, y: 0, z: NZ, yaw: 0, pitch: 0 };
const REST = riteFaithfulOf(DAY).filter((m) => !m.summoner);
const kill = (s, career, more = {}) => ({ s, ci: CI, k: 'kill', t: career, l: 3, e: riteKillTag(DAY, PX, PY), r: EVENT_ROLE_PACK, q: CELL, a: 'acct-hero', h: 40, w: [], ...more });

/** A rite's cell under `mode`, its clock in the rite's window, with seats that say the rite's word. */
async function rite(t, mode) {
  const realNow = Date.now;
  const clock = { t: TT.omenAt + 60_000 };
  Date.now = () => clock.t;
  const warn = console.warn;
  const log = console.log;
  const lines = [];
  console.warn = () => {};
  console.log = (s) => lines.push(String(s));
  t.after(() => {
    Date.now = realNow;
    console.warn = warn;
    console.log = log;
    eventKillsForget();
  });
  eventKillsForget();
  const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: mode } });
  const cell = world.room(CELL);
  const seat = async (id) => {
    const ws = cell.connect();
    await cell.hello(ws, id, AT, { tokenSub: `acct-${id}` });
    return ws;
  };
  const say = (ws, o) => cell.raw(ws, JSON.stringify({ t: 'rite', d: DAY, px: PX, py: PY, s: 0, f: 0, ...o }));
  const circle = () => cell.store.get(RITE_KEY)?.c?.[`${PX},${PY}`] ?? null;
  const listed = () => Object.keys(circle()?.h ?? {}).sort();
  const env = { ROOMS: world.ROOMS, EVENT_KILLS: mode };
  /** The accounts the hub pays at the breach's kill. */
  const paid = async () => (await (await world.ROOMS.get(SOCIAL_ROOM).fetch(new Request(`https://relay.internal${RITE_INTERNAL_DAY}`, { method: 'POST', body: JSON.stringify({ d: DAY }) }))).json()).h.sort();
  return { seat, say, circle, listed, paid, lines, clock, tell: (kills) => tellEventKills(env, 'p1', kills) };
}

test('rite strikers: a word under server says nothing of who struck', () => {
  assert.deepEqual(riteWordUnderServer({ t: 'rite', s: 1, f: 1, c: 1 }), { t: 'rite', s: 0, f: 0, c: 0 });
});

test('rite strikers, server, honest: the accounts the game server saw strike the faithful are the breakers, the hub pays them, and the seat that dealt the blow need not be in the cell (mutants: strikers not added; the hub not told of a striker added late)', async (t) => {
  const { seat, listed, paid, tell, circle } = await rite(t, 'server');
  await seat('hero');
  await tell([kill(1, REST[0].career, { w: ['acct-mate'] })]);
  assert.deepEqual(listed(), ['acct-hero', 'acct-mate'], 'the killing blow and the other striker');
  assert.equal(circle().h['acct-hero'], 'hero', 'named as its seat in the cell is');
  await tell([kill(2, RITE_SUMMONER_CAREER)]);
  assert.equal(circle().f, 1, 'the Summoner’s kill breaks the rite');
  assert.deepEqual(await paid(), ['acct-hero', 'acct-mate'], 'the hub pays the breach’s kill to the kills’ strikers');
  await tell([{ ...kill(1, REST[1].career), ci: `r${'0e'.repeat(10)}`, a: 'acct-late' }]);
  assert.deepEqual(await paid(), ['acct-hero', 'acct-late', 'acct-mate'], 'a striker after the break is told to the hub too');
});

test('rite strikers, server, cheating: a seat that says it struck with no kill of its own is not listed, a striker is listed once however often it is told, and a death no blow gave lists nobody (mutants: the word’s s read; a nb kill’s account listed)', async (t) => {
  const { seat, say, listed, tell } = await rite(t, 'server');
  const idle = await seat('idle');
  await tell([...REST.map((m, i) => kill(i + 1, m.career)), kill(50, RITE_SUMMONER_CAREER)]);
  await say(idle, { s: 1 });
  await say(idle, { s: 1, f: 1, c: 1 });
  assert.deepEqual(listed(), ['acct-hero'], 'the idle seat is not among the breakers');
  await tell([kill(51, REST[0].career), kill(52, REST[0].career, { w: ['acct-hero'] })]);
  await say(await seat('hero'), { s: 1 });
  assert.deepEqual(listed(), ['acct-hero'], 'listed once');
  await tell([{ ...kill(1, REST[0].career), ci: `r${'0f'.repeat(10)}`, a: 'acct-asker', nb: 1 }]);
  assert.deepEqual(listed(), ['acct-hero'], 'the asker of a foe that fell to no blow is not a breaker');
});

test('rite strikers, log: the words list the breakers as before, and a breaker the kills never named is logged once the grace has passed (mutant: the log not compared)', async (t) => {
  const { seat, say, listed, tell, lines, clock } = await rite(t, 'log');
  const idle = await seat('idle');
  const hero = await seat('hero');
  await tell([kill(1, RITE_SUMMONER_CAREER)]);
  await say(idle, { s: 1 });
  await say(hero, { s: 1 });
  assert.deepEqual(listed(), ['acct-hero', 'acct-idle'], 'the words list their speakers under log');
  assert.ok(!lines.some((l) => l.includes('who struck')), 'nothing logged inside the grace');
  clock.t += EVENT_KILL_GRACE_MS + 1_000;
  await say(idle, { s: 1 });
  assert.ok(lines.some((l) => l.includes('who struck') && l.includes('credited 2') && l.includes('kills 1')), lines.join('\n'));
});

test('rite strikers, page: the kills reach no circle and the word lists its speaker as before', async (t) => {
  const { seat, say, listed, tell } = await rite(t, 'page');
  const idle = await seat('idle');
  assert.equal(await tell([kill(1, RITE_SUMMONER_CAREER)]), 0, 'nothing handed on');
  await say(idle, { s: 1 });
  assert.deepEqual(listed(), ['acct-idle']);
});
