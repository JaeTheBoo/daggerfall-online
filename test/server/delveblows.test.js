// A Delve's pieces' blows through the game server (server/src/delveBlows.js): a Wellsprings source and a seal as the
// game server's stand-in, the page's crystal; the `x` frame carrying a miss and the terms, the site's word saying `bb`;
// and the Wellsprings over the real Room with BOSS_BLOWS at `server`, an honest swing and a cheating claim, against the
// same blows under `page`.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { validDelveIn, validDelveOut, DELVE_HIT_MAX, DELVE_PIECES_MAX } from '../../src/net/wire.js';
import { createBossBlows, bossBodyOf, DELVE_STAND_IN } from '../../game-server/src/bossBlows.js';
import { STAND_LOOK } from '../../src/scenes/delve/delveBodies.js';
import { delvePieceBody } from '../../server/src/delveBlows.js';
import { DELVE_KIND_NAMES, DP, HOLD_GATHER_MS, springSpots, delvePlanHash, springCount, SPRING_MAX } from '../../src/net/delve/delveLaw.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { Room } from '../../server/src/index.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const DV_KEY = 'dungeon:m7';
const WS = { i: 3, kind: 'wellsprings', x: 10, y: 0, z: 150, r: 4, vault: [13.4, 0, 150] };
/** A ledger seed whose Wellsprings stand SPRING_MAX sources. */
const FULL_SEED = (() => {
  let s = 1;
  while (springCount(s, WS.i) !== SPRING_MAX) s++;
  return s;
})();
const PLAN = { t: 'dv', k: 'pl', h: delvePlanHash([{ ...WS, tier: 'regular' }]), e: 0, s: [[WS.i, DELVE_KIND_NAMES.indexOf(WS.kind) + 1, WS.x, WS.y, WS.z, WS.r, ...WS.vault]] };

test('a Delve\'s piece as the game server names it and rolls on: the page\'s crystal stand-in, a source and a seal by their kind, each piece its own number; the `x` frame carries a miss and the terms; the site\'s word says `bb` (mutants: the stand-in; the body; the wire)', () => {
  assert.equal(DELVE_STAND_IN.mobile, STAND_LOOK.mobile, 'the page\'s look');
  assert.deepEqual(readBossBody({ k: 'p', b: 'dv', m: 1, i: 20 }), { k: 'p', b: 'dv', m: 1, i: 20 });
  assert.equal(readBossBody({ k: 'p', b: 'dv', m: 2 }), null, 'a source or a seal');
  assert.deepEqual([delvePieceBody(WS, 2), delvePieceBody({ i: 1, kind: 'seals' }, 0)], [{ k: 'p', b: 'dv', m: 0, i: 3 * DELVE_PIECES_MAX + 2 }, { k: 'p', b: 'dv', m: 1, i: DELVE_PIECES_MAX }]);
  const bodies = new Map();
  const a = bossBodyOf(bodies, delvePieceBody(WS, 0)), b = bossBodyOf(bodies, delvePieceBody(WS, 1));
  assert.ok(a.crystal && a !== b, 'an unarmoured crystal, each piece its own');
  const x = { h: PLAN.h, i: 3, j: 1, q: 4 };
  assert.deepEqual(validDelveIn({ k: 'x', ...x, d: 0, r: 0, sw: 2 }), { k: 'x', ...x, d: 0, r: 0, sw: 2 });
  assert.deepEqual(validDelveIn({ k: 'x', ...x, d: 0, r: 2, sp: [0, 7] }), { k: 'x', ...x, d: 0, r: 2, sp: [0, 7] });
  assert.equal(validDelveIn({ k: 'x', ...x, d: 5, r: 0, sp: [0, 7] }), null, 'a swing names no spell');
  assert.equal(validDelveIn({ k: 'x', ...x, d: DELVE_HIT_MAX + 1, r: 0 }), null);
  const dl = { t: 'dv', k: 'dl', ph: PLAN.h, i: 3, kd: 1, p: 0, w: 0, wz: 0, kn: 0, wl: -1, nd: 0, fo: 0, nx: 0, rs: 0, me: { fm: 0, hd: -2, ea: 0, pa: 0 } };
  assert.equal(validDelveOut({ ...dl, bb: 1 }).bb, 1);
  assert.equal(validDelveOut({ ...dl, bb: 2 }), null);
});

/** The Wellsprings woken by its owner, as the red team's row stands it; `ci` the owner's character, or none. */
async function wellsprings(mode, { ci = CI(1), judge = true, level = 10 } = {}) {
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  const proto = /** @type {any} */ (Room.prototype);
  const kin = proto._instanceKinOf;
  proto._instanceKinOf = async () => true;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} }).room(DV_KEY));
  const save = await characterSave(ARENA2, { name: 'delver', kind: 'fighter', level });
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  const asked = [];
  Object.assign(r.room.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const say = (o) => r.raw(A, JSON.stringify(o));
  const stand = ([x, y, z]) => r.pose(A, { x, y, z, yaw: 0, pitch: 0 });
  const word = (o = {}) => ({ t: 'dv', k: 'w', h: PLAN.h, i: WS.i, lv: 10, o: 0, kw: 0, kn: 0, wc: 0, cf: 0, st: -1, hb: 0, iw: 1, ...o });
  const seen = () => A.sent.filter((m) => m.t === 'dv' && m.k === 'dl' && m.i === WS.i).at(-1);
  const A = r.connect();
  await r.hello(A, 'id-A', null, { name: 'A', kind: 'linked', tokenSub: 'acct-A', charLevel: level, ...(ci ? { ci, rc: 1 } : {}) });
  await stand([WS.x, 0, WS.z]);
  // the relay draws a ledger's seed at random, and the sources' count (two to four) off it: woken on a seed that
  // stands them all, so every run strikes the same sources
  const draw = crypto.getRandomValues;
  crypto.getRandomValues = (/** @type {any} */ a) => a.fill(FULL_SEED);
  try {
    await say(PLAN);
    await say(word({ o: 1 }));
    clock += HOLD_GATHER_MS;
    await say(word({ o: 1 }));
  } finally {
    crypto.getRandomValues = draw;
  }
  assert.equal(seen()?.p, DP.spring, 'the Wellsprings woke');
  assert.equal(seen().h.length, SPRING_MAX, 'all its sources');
  const spots = springSpots({ ...WS, tier: 'regular' }, seen().h.length);
  /** One blow on source `j` from beside it (or `at`), claiming `d`: what it took. */
  const strike = async (j, d, { at = null, r: kind = HIT_KINDS.Melee, gap = 3000, extra = {} } = {}) => {
    clock += gap;
    const was = seen().h[j];
    await stand(at ?? spots[j]);
    await say({ t: 'dv', k: 'x', h: PLAN.h, i: WS.i, j, d, r: kind, q: (clock / 1000) & 0x7fffffff, ...extra });
    return was - Math.max(0, seen().h[j] ?? was);
  };
  return { r, A, asked, seen, strike, done: () => (proto._instanceKinOf = kin) };
}

test('a Delve\'s pieces under BOSS_BLOWS=server: the site\'s word says `bb`; a page that claims the most a blow lands what its record rolls, where under `page` it lands the purse; a swing out of reach is never asked; a socket with no character, or no game server, lands nothing; under `log` the page\'s number lands and the roll is asked beside it (mutants: the roll asked; the answer folded; judged first; the word)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const page = await wellsprings(null);
    assert.equal(page.seen().bb, undefined, 'the page\'s numbers: no word');
    let capped = 0;
    for (let i = 0; i < 4; i++) capped += await page.strike(i % 2, DELVE_HIT_MAX);
    page.done();
    const server = await wellsprings('server');
    assert.equal(server.seen().bb, 1);
    let rolled = 0;
    for (let i = 0; i < 4; i++) rolled += await server.strike(i % 2, DELVE_HIT_MAX);
    t.diagnostic(`4 blows claiming ${DELVE_HIT_MAX}: the page's ${capped}, the server's ${rolled}`);
    assert.ok(rolled > 0 && rolled < capped, `the record's rolls (${rolled}), not the purse the page's claim took (${capped})`);
    assert.deepEqual([server.asked.length >= 4, server.asked[0].f, server.asked[0].blows[0].t], [true, `dv:${DV_KEY}`, { k: 'p', b: 'dv', m: 0, i: WS.i * DELVE_PIECES_MAX }]);
    // an honest miss goes out as nothing, and is rolled
    const n0 = server.asked.length;
    await server.strike(2, 0);
    assert.equal(server.asked.length, n0 + 1, 'a miss here is the game server\'s to roll');
    // judged first: a swing from across the ward is never rolled
    const n1 = server.asked.length;
    assert.equal(await server.strike(0, DELVE_HIT_MAX, { at: [5, 0, 150] }), 0);
    assert.equal(server.asked.length, n1, 'a swing out of reach is never asked');
    server.done();
    const stranger = await wellsprings('server', { ci: null });
    assert.deepEqual([await stranger.strike(0, DELVE_HIT_MAX), stranger.asked.length], [0, 0], 'no character: nothing, never asked');
    stranger.done();
    const away = await wellsprings('server', { judge: false });
    assert.equal(await away.strike(0, DELVE_HIT_MAX), 0, 'no game server: nothing');
    away.done();
    const log = await wellsprings('log');
    assert.equal(log.seen().bb, undefined);
    const logged = await log.strike(0, DELVE_HIT_MAX);
    for (let i = 0; i < 200 && log.asked.length < 1; i++) await new Promise((res) => setTimeout(res, 10));   // the ask beside it is not awaited
    assert.ok(logged > 0 && log.asked.length === 1, 'the page\'s number lands, the roll asked beside it');
    log.done();
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});
