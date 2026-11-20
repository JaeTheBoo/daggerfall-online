// The account client, recorded off the real JS: accountClient.js `call` (headers, the D1 bookmark, the session pass,
// the busy gate, the answer's shape) and accountTokenMinter (reuse, the stretch, the cool, the sign-in line, shared
// flights, a ban, a refused session) over a fake fetch, storage and clock. Writes fixtures/net/account.json. Imported
// by net.fixture.mjs, which silences the console; this file sets Date.now to its own clock and puts it back.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const ac = await import('../../src/net/accountClient.js');
const BASE = 'https://acct.example';
const flush = () => new Promise((r) => setImmediate(r));
const outerNow = Date.now;

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  return { rand: () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; }, drawn };
}

/** A fetch answering each request with the next scripted answer: `{status, headers, body}` (body undefined: an
 *  unreadable body), `{fail: 'TimeoutError'|'TypeError'}`; every request kept as sent. */
function fakeFetch(asked) {
  const answers = [];
  const fetch = async (url, init) => {
    const headers = { ...init.headers };
    asked.push({ url, method: init.method, headers, body: init.body ?? null, keepalive: !!init.keepalive });
    const a = answers.shift();
    if (!a) throw new Error('fixture: no answer scripted');
    if (a.fail) throw Object.assign(new Error(a.fail), { name: a.fail });
    const h = Object.fromEntries(Object.entries(a.headers ?? {}).map(([k, v]) => [k.toLowerCase(), v]));
    return { ok: a.status >= 200 && a.status < 300, status: a.status, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => { if (a.body === undefined) throw new SyntaxError('bad'); return a.body; } };
  };
  return { fetch, answers };
}

function freshPage() {
  ac._resetBusyForTests();
  ac.forgetD1Bookmark();
  ac.forgetSessionPass();
}

// ── call ──
const calls = [];
{
  freshPage();
  let clock = 1_000_000;
  Date.now = () => clock;
  const { rand, drawn } = recordedRand(7);
  const asked = [];
  const { fetch, answers } = fakeFetch(asked);
  const heard = [];
  const offHome = ac.onHomeOrders((o) => heard.push({ home: o }));
  const offDiscord = ac.onDiscordAgain(() => heard.push({ discord: true }));
  const MARK_A = '00000001-00000002-00000003-aaaa';
  const MARK_OLD = '00000000-00000002-00000003-bbbb';
  const MARK_B = '00000002-00000002-00000003-cccc';
  const steps = [
    { at: 0, secret: 'sec-1', path: '/v1/account', answer: { status: 200, headers: { 'x-d1-bookmark': MARK_A, 'x-session-pass': 'pass-1' }, body: { ok: 1 } } },
    { at: 10, secret: 'sec-1', path: '/v1/prof/state', body: { character: 'Ada' }, answer: { status: 200, headers: { 'x-d1-bookmark': MARK_OLD }, body: { x: 1 } } },
    { at: 20, secret: 'sec-1', path: '/v1/homes/town', body: { town: 5 }, answer: { status: 503, headers: { 'retry-after': '7' }, body: { error: 'server' } } },
    { at: 30, secret: 'sec-1', path: '/v1/homes/town', body: { town: 5 } },
    { at: 40, secret: 'sec-1', path: '/v1/market/buy', body: { item: 1 }, answer: { status: 200, body: { homeOrders: ['h1', '', 3, 'h2'] } } },
    { at: 20_000, secret: 'sec-1', path: '/v1/account', answer: { status: 200, headers: { 'x-d1-bookmark': MARK_B }, body: {} } },
    { at: 20_010, secret: 'sec-1', path: '/v1/account', answer: { fail: 'TimeoutError' } },
    { at: 20_020, secret: 'sec-1', path: '/v1/homes/town', body: { town: 6 }, answer: { fail: 'TimeoutError' } },
    { at: 20_030, secret: 'sec-1', path: '/v1/account', answer: { status: 200, body: {} } },
    { at: 90_000, secret: 'sec-1', path: '/v1/homes/mine', body: {}, answer: { fail: 'TimeoutError' } },
    { at: 90_010, secret: 'sec-1', path: '/v1/market/buy', body: { item: 2 }, answer: { fail: 'TypeError' } },
    { at: 90_020, secret: 'sec-1', path: '/v1/saves' },
    { at: 90_030, secret: 'sec-1', path: '/v1/auth/login', body: { handle: 'ada', password: 'pw' }, answer: { status: 401, headers: { 'x-session-pass': 'pass-2' }, body: { error: 'auth' } } },
    { at: 90_040, secret: 'sec-2', path: '/v1/guilds/act', body: { a: 1 }, answer: { status: 409, headers: { 'x-session-pass': 'pass-3' }, body: { error: 'busy', why: 'w', seq: 3, at: 5, card: 'c', position: 1, wait: 2.5, keeps: ['a', 3, 'b'], cakes: 1, bowls: 2, rs: 'r' } } },
    { at: 90_050, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 403, body: { error: 'banned', until: 99, reason: '  bad words  ' } } },
    { at: 90_060, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 403, body: { error: 'banned', until: 0 } } },
    { at: 90_070, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 403, body: { error: 'discord-again' } } },
    { at: 90_080, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 502 } },
    { at: 90_090, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 200 } },
    { at: 90_100, secret: 'sec-2', path: '/v1/x', body: { a: 1 }, answer: { status: 204 } },
    { at: 90_110, secret: null, path: '/v1/account', answer: { status: 200, headers: { 'x-d1-bookmark': MARK_A }, body: { a: 'b' } } },
    { at: 90_120, secret: 'sec-2', path: '/v1/renown/report', body: { r: 1 }, keepalive: true, answer: { status: 200, body: { ok: true } } },
    { at: 120_000, secret: 'sec-2', path: '/v1/saves', answer: { status: 200, body: [] } },
    { at: 120_010, secret: 'sec-2', path: '/v1/homes/town', body: { town: 1 }, answer: { status: 503, headers: { 'retry-after': '200' }, body: { error: 'queue' } } },
    { at: 120_020, secret: 'sec-2', path: '/v1/homes/rooms', body: { town: 1 } },
    { at: 300_000, secret: 'sec-2', path: '/v1/homes/rooms', body: { town: 1 }, answer: { status: 200, headers: { 'x-d1-bookmark': 'not a mark!' }, body: { rooms: [] } } },
    { at: 300_010, secret: 'sec-2', path: '/v1/homes/town', body: { town: 1 }, answer: { status: 503, headers: { 'retry-after': ' 3 ' }, body: { error: 'server' } } },
  ];
  for (const step of steps) {
    clock = 1_000_000 + step.at;
    asked.length = 0; heard.length = 0; answers.length = 0;
    if (step.answer) answers.push(step.answer);
    const holds = [];
    const res = await ac.call({ fetch, base: BASE, secret: step.secret, keepalive: !!step.keepalive, now: () => clock, rand, hold: async (ms) => { holds.push(ms); } }, step.path, step.body ?? null);
    calls.push({ step, sent: [...asked], holds, res, heard: [...heard], busyUntil: ac.busyUntil(), mark: ac.d1BookmarkFor(step.secret ?? 'sec-2'), pass: ac.sessionPassFor(step.secret ?? 'sec-2') });
  }
  offHome(); offDiscord();
  calls.rands = drawn;
}

// ── the token minter ──
async function minterRun({ name, character = null, steps }) {
  freshPage();
  let clock = 5_000_000;
  Date.now = () => clock;
  const { rand, drawn } = recordedRand(23);
  const realRandom = Math.random;
  Math.random = rand;   // the mint's own call draws its busy wait from Math.random: one recorded stream for both
  const asked = [];
  const { fetch, answers } = fakeFetch(asked);
  const store = new Map([[ac.SESSION_KEY, JSON.stringify({ id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-m' })], [ac.SERVICE_KEY, BASE]]);
  const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => { store.set(k, String(v)); }, removeItem: (k) => { store.delete(k); } };
  let named = character;
  const minter = ac.accountTokenMinter({ fetch, storage, character: () => named, now: () => clock, rand });
  const records = [];
  for (const step of steps) {
    clock = 5_000_000 + step.at;
    asked.length = 0; answers.length = 0;
    for (const a of step.answers ?? []) answers.push(a);
    let ret = null;
    switch (step.op) {
      case 'mint': ret = await minter(step.room ?? null); break;
      case 'two': ret = await Promise.all([minter(step.rooms[0]), minter(step.rooms[1])]); break;
      case 'opened': minter.opened(step.room, step.tok); break;
      case 'unopened': minter.unopened(step.room, step.tok); break;
      case 'holds': ret = minter.holds(step.room); break;
      case 'ahead': ret = minter.ahead(step.room ?? null, step.within ?? 0); await flush(); await flush(); break;
      case 'forget': minter.forget(); break;
      case 'named': named = step.named; break;
      default: throw new Error(`account fixture: unknown step ${step.op}`);
    }
    records.push({ step, sent: [...asked], ret, lastWhy: minter.lastWhy, coolMs: minter.coolMs(), busyUntil: ac.busyUntil(), signedIn: !!ac.storedSession(storage) });
  }
  Math.random = realRandom;
  return { name, character, rands: drawn, records };
}

const TOK = (token, extra = {}) => ({ status: 200, body: { token, name: 'Ada', kind: 'account', ...extra } });
const minters = [];
minters.push(await minterRun({
  name: 'reuse within the minute, a room opened is minted afresh, the stretch through a failure, the cool, the line',
  steps: [
    { at: 0, op: 'mint', room: 'world:1,2', answers: [TOK('tok1')] },
    { at: 10, op: 'mint', room: 'world:1,2' },
    { at: 20, op: 'opened', room: 'world:1,2', tok: 'tok1' },
    { at: 30, op: 'holds', room: 'world:1,2' },
    { at: 40, op: 'holds', room: 'hub:0' },
    { at: 50, op: 'mint', room: 'world:1,2', answers: [TOK('tok2')] },
    { at: 60, op: 'opened', room: 'world:1,2', tok: 'tok1' },
    { at: 70, op: 'unopened', room: 'world:1,2', tok: 'tok2' },
    { at: 61_000, op: 'holds', room: 'hub:0' },
    { at: 61_010, op: 'mint', room: 'hub:0', answers: [{ status: 503, body: { error: 'server' } }] },
    { at: 61_020, op: 'mint', room: 'hub:0' },
    { at: 61_030, op: 'mint', room: 'region:5' },
    { at: 61_040, op: 'opened', room: 'region:5', tok: 'tok2' },
    { at: 300_000, op: 'mint', room: 'region:5', answers: [{ status: 503, body: { error: 'queue', position: 4, wait: 5000 } }] },
    { at: 300_010, op: 'mint', room: 'region:5' },
    { at: 300_020, op: 'ahead', room: 'region:5', within: 1000 },
    { at: 306_000, op: 'named', named: 'Bob' },
    { at: 306_010, op: 'mint', room: 'region:5', answers: [TOK('tok3', { level: 12 })] },
    { at: 306_020, op: 'mint', room: 'hub:0' },
    { at: 306_030, op: 'named', named: null },
    { at: 306_040, op: 'mint', room: 'hub:0', answers: [TOK('tok4')] },
  ],
}));
minters.push(await minterRun({
  name: 'one flight shared, ahead of a door, forgotten, a token-less answer, failures doubling, a ban, a refused session',
  character: 'Cy',
  steps: [
    { at: 0, op: 'two', rooms: ['world:3,4', 'hub:0'], answers: [TOK('tok5')] },
    { at: 10, op: 'opened', room: 'world:3,4', tok: 'tok5' },
    { at: 20, op: 'two', rooms: ['world:3,4', 'world:3,4'], answers: [TOK('tok6')] },
    { at: 30, op: 'ahead', room: 'hub:0', within: 1000 },
    { at: 40, op: 'ahead', room: 'world:3,4', within: 1000, answers: [TOK('tok7')] },
    { at: 50, op: 'ahead', room: 'hub:0', within: 70_000, answers: [TOK('tok8')] },
    { at: 60, op: 'forget' },
    { at: 70, op: 'holds', room: 'hub:0' },
    { at: 80, op: 'mint', room: 'hub:0', answers: [{ status: 200, body: { name: 'Ada' } }] },
    { at: 90, op: 'mint', room: 'hub:0' },
    { at: 3_000, op: 'mint', room: 'hub:0', answers: [{ status: 500, body: { error: 'server' } }] },
    { at: 3_010, op: 'mint', room: null },
    { at: 3_020, op: 'ahead', room: null },
    { at: 20_000, op: 'mint', room: 'hub:0', answers: [TOK('tok9')] },
    { at: 20_010, op: 'forget' },
    { at: 20_020, op: 'mint', room: 'hub:0', answers: [{ status: 403, body: { error: 'banned', until: 99 } }] },
    { at: 90_000, op: 'mint', room: 'hub:0', answers: [{ fail: 'TypeError' }] },
    { at: 200_000, op: 'mint', room: 'hub:0', answers: [{ status: 401, body: { error: 'auth' } }] },
    { at: 200_010, op: 'mint', room: 'hub:0' },
    { at: 200_020, op: 'holds', room: 'hub:0' },
    { at: 200_030, op: 'ahead', room: 'hub:0' },
  ],
}));

Date.now = outerNow;
writeFileSync(join(OUT, 'account.json'), JSON.stringify({ base: BASE, calls: { steps: calls, rands: calls.rands }, minters }));
