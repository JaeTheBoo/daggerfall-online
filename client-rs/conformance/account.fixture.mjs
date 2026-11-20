// The account service's routes as the game client calls them, recorded off the real code running offline: the
// Worker (server-account/src/index.js) over node:sqlite with every migration, driven by the client's own functions
// (src/net/accountClient.js and the other doors under src/). Writes fixtures/account/routes.json, which the Rust tests
// in crates/dfo-wire read. Deterministic: the clock and the random source are fixed, and no secret value is kept.
import { readFileSync, readdirSync, writeFileSync, mkdirSync, statSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { fileURLToPath } from 'node:url';
import { dirname, join, relative } from 'node:path';
import { serviceOf, bodyReadsOf } from './account/bodyReads.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const OUT = join(here, 'fixtures', 'account');

// ── A FIXED WORLD: the clock steps one second a request, and every random draw comes from one seed ──
// run-all.mjs runs every fixture in one process: each of these is put back at the end
const realNow = Date.now, realRandom = Math.random, realStackLimit = Error.stackTraceLimit;
const T0 = 1_790_000_000_000;
let tick = 0;
Date.now = () => T0 + tick * 1000;
let seed = 0x9e3779b9;
const next32 = () => { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed; };
Math.random = () => next32() / 2 ** 32;
const wc = globalThis.crypto;
wc.getRandomValues = (a) => { const b = new Uint8Array(a.buffer, a.byteOffset, a.byteLength); for (let i = 0; i < b.length; i++) b[i] = next32() & 255; return a; };
wc.randomUUID = () => { const h = [...wc.getRandomValues(new Uint8Array(16))].map((x) => x.toString(16).padStart(2, '0')).join(''); return `${h.slice(0, 8)}-${h.slice(8, 12)}-4${h.slice(13, 16)}-a${h.slice(17, 20)}-${h.slice(20, 32)}`; };
Error.stackTraceLimit = 80;
const realWarn = console.warn;
console.warn = () => {};   // the client's own warnings (a refused sign-in, a missing session) are expected here

const worker = (await import('../../server-account/src/index.js')).default;
const INDEX_FILE = join(root, 'server-account', 'src', 'index.js');
const service = serviceOf(join(root, 'server-account', 'src'));
const { _resetKeyForTests } = await import('../../server-account/src/signing.js');
const ac = await import('../../src/net/accountClient.js');
const { ACCEPTED } = await import('../../src/net/legalLaw.js');
const mail = await import('../../src/net/mail.js');
const post = await import('../../src/net/serverPost.js');
const report = await import('../../src/net/privateReport.js');
const lost = await import('../../src/net/lostSpoils.js');
const realm = await import('../../src/systems/realmSaves.js');
const cloud = await import('../../src/systems/cloudSaves.js');
const poi = await import('../../src/poi/poiService.js');
const realmHome = await import('../../src/systems/realmHome.js');
const { guildLogoUrl } = await import('../../src/net/guild/guildLogoLaw.js');
const { SESSION_PASS_HEADER } = await import('../../src/net/sessionPassLaw.js');
const { SAVE_DATA_PREFIX, SAVE_INFO_PREFIX } = await import('../../src/systems/characterId.js');
const { lawfulBirth } = await import('../../tools/lib/lawfulBirth.mjs');

// ── THE WORKER, as test/server/accountworker.test.js stands it (its d1() and stand(), copied), with R2 over a Map ──
function d1() {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  const dir = join(root, 'server-account', 'migrations');
  for (const f of readdirSync(dir).filter((n) => n.endsWith('.sql')).sort()) db.exec(readFileSync(join(dir, f), 'utf8'));
  return {
    prepare(sql) {
      const stmt = db.prepare(sql);
      let args = [];
      const api = {
        bind(...a) { args = a; return api; },
        async first() { return stmt.get(...args) ?? null; },
        async all() { return { results: stmt.all(...args) }; },
        async run() { const r = stmt.run(...args); return { meta: { changes: Number(r.changes) } }; },
        _result() { const results = stmt.all(...args); return { results, meta: { changes: Number(db.prepare('SELECT changes() AS c').get().c) } }; },
      };
      return api;
    },
    async batch(list) { db.exec('BEGIN'); try { const out = list.map((st) => st._result()); db.exec('COMMIT'); return out; } catch (e) { db.exec('ROLLBACK'); throw e; } },
  };
}
function r2() {
  const m = new Map();
  return {
    async put(key, body) { m.set(key, new Uint8Array(body instanceof ArrayBuffer ? body : ArrayBuffer.isView(body) ? body.slice().buffer : new TextEncoder().encode(String(body)))); return { key }; },
    async get(key) {
      const v = m.get(key);
      return v === undefined ? null : { key, size: v.byteLength, body: v, async text() { return new TextDecoder().decode(v); }, async arrayBuffer() { return v.slice().buffer; } };
    },
    async delete(key) { m.delete(key); },
    async list({ prefix = '' } = {}) { return { objects: [...m.keys()].filter((k) => k.startsWith(prefix)).map((key) => ({ key })) }; },
  };
}
_resetKeyForTests();
// An Ed25519 key from the fixed seed (PKCS#8's fixed prefix, then the 32-byte seed), so its signatures repeat run to run.
const keySeed = wc.getRandomValues(new Uint8Array(32));
const pkcs8 = Buffer.concat([Buffer.from('302e020100300506032b657004220420', 'hex'), Buffer.from(keySeed)]).toString('base64');
const OPEN = Object.fromEntries(['AURUM', 'BOARD', 'CHAPTERS', 'FESTIVAL', 'FIRMAMENT', 'MARKS', 'PASS', 'PROFESSIONS', 'QUESTLINES', 'SEATS', 'TOWNS'].map((k) => [`${k}_OPEN`, 'on']));
const env = { DB: d1(), SAVES: r2(), IDENTITY_PRIVATE_KEY: pkcs8, ACCOUNT_VERSION: 'test1', ALLOWED_ORIGIN: 'https://daggerfalljs.dev', ...OPEN };
const BASE = 'https://accounts.invalid';

// ── NO SECRET VALUE IS KEPT: these keys' values become placeholders of the same JSON type ──
const SECRET_KEYS = new Set(['secret', 'token', 'password', 'oldPassword', 'recoveryCode', 'recoveryCodes', 'code', 'verifier',
  'challenge', 'lease', 'order', 'outOrder', 'homeOrders', 'yardOrder', 'receipt', 'rs', 'ticket', 'sig', 'nonce', 'url', 'grant', 'rk']);
const seen = new Map();   // a secret value -> its placeholder, so the same value anywhere else is hidden too
const hide = (k, v) => {
  if (typeof v === 'string') { const p = `<${k}>`; if (v.length >= 8 && !/^<\w+>$/.test(v)) seen.set(v, p); return p; }
  if (Array.isArray(v)) return v.map((x) => hide(k, x));
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([kk, x]) => [kk, hide(k, x)]));
  return v;
};
function scrub(v, k = null) {
  if (k && SECRET_KEYS.has(k) && v != null) return hide(k, v);
  if (typeof v === 'string') return seen.get(v) ?? v;
  if (Array.isArray(v)) return v.map((x) => scrub(x));
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([kk, x]) => [kk, scrub(x, kk)]));
  return v;
}
const secretPath = (p) => p.split('/').map((seg) => seen.get(decodeURIComponent(seg)) ?? seg).join('/');

// ── THE RECORDER: a fetch that hands the request to worker.fetch and writes down what crossed ──
const calls = [];
let label = null;
let jsAt = null;
let inSweep = false;   // a sweep call's words are placeholders: its request is no shape the game sends
const SRC = join(root, 'src');
/** The outermost frame under src/: the client function the driver called. */
function callerOf(stack) {
  let found = null;
  for (const line of String(stack).split('\n').slice(1)) {
    const m = /at (?:async )?(?:(\S+) \()?(?:file:\/\/)?([^\s()]+):(\d+):\d+\)?$/.exec(line.trim());
    if (m && m[2].startsWith(SRC)) found = `${relative(root, m[2])}:${m[3]}`;
  }
  return found;
}
const parseJson = (t) => { try { return JSON.parse(t); } catch { return undefined; } };
async function recordFetch(url, init = {}) {
  const at = jsAt ?? callerOf(new Error().stack);
  const u = new URL(url);
  const method = (init.method ?? 'GET').toUpperCase();
  const headers = Object.keys(init.headers ?? {}).map((h) => h.toLowerCase()).sort();
  let request = null, requestBytes = null;
  const sentType = Object.entries(init.headers ?? {}).find(([h]) => h.toLowerCase() === 'content-type')?.[1] ?? '';
  const asJson = typeof init.body === 'string' && sentType.includes('json') ? parseJson(init.body) : undefined;
  if (asJson !== undefined) request = asJson;
  else if (typeof init.body === 'string') requestBytes = Buffer.byteLength(init.body);
  else if (init.body != null) requestBytes = init.body.byteLength ?? -1;
  tick += 1;
  const reads = { text: typeof init.body === 'string' ? init.body : null, keys: new Set(), whole: false };
  bodyWatch = reads;
  const res = await worker.fetch(new Request(url, { method, headers: init.headers, body: init.body }), env);
  bodyWatch = null;
  const type = res.headers.get('content-type') ?? '';
  const buf = Buffer.from(await res.arrayBuffer());
  const response = type.includes('json') ? parseJson(buf.toString('utf8')) ?? null : null;
  const responseHeaders = ['x-d1-bookmark', SESSION_PASS_HEADER, 'x-realm-seq', 'retry-after', 'etag'].filter((h) => res.headers.has(h));
  calls.push({ label, sweep: inSweep, at, method, path: u.pathname, query: u.search || null, headers, request, requestBytes, status: res.status,
    response, responseBytes: type.includes('json') ? null : buf.length, responseHeaders, reads });
  return new Response(buf, { status: res.status, headers: res.headers });
}

// ── BODY READS: the body object the service's readBody parses is watched, so each key a handler asks of it is known ──
// Only the first parse of the very text sent is watched (index.js readBody). A key asked is a key the handler reads,
// present or not; Object.keys, a spread or JSON.stringify of the body reads it whole.
let bodyWatch = null;
const realParse = JSON.parse;
const NOT_A_READ = new Set(['then', 'toJSON', 'constructor']);
JSON.parse = function parse(text, reviver) {
  const v = realParse(text, reviver);
  const w = bodyWatch;
  if (!w || w.text === null || text !== w.text || !v || typeof v !== 'object' || Array.isArray(v)) return v;
  bodyWatch = null;
  const note = (k) => { if (typeof k === 'string' && !NOT_A_READ.has(k)) w.keys.add(k); };
  return new Proxy(v, {
    get(t, k, r) { note(k); return Reflect.get(t, k, r); },
    has(t, k) { note(k); return Reflect.has(t, k); },
    getOwnPropertyDescriptor(t, k) { note(k); return Reflect.getOwnPropertyDescriptor(t, k); },
    ownKeys(t) { w.whole = true; return Reflect.ownKeys(t); },
  });
};

// A device's storage, as appStorage reads it.
const storageOf = (session) => {
  const m = new Map();
  const s = { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
  if (session) ac.keepSession(s, session);
  return s;
};
const ioOf = (secret) => ({ fetch: recordFetch, base: BASE, secret, now: Date.now, rand: Math.random });
const as = async (name, fn, at = null) => {
  label = name; jsAt = at;
  try { return await fn(); } catch (e) { return { threw: String(e?.message ?? e) }; } finally { label = null; jsAt = null; }
};

// ── THE CORE: a guest, an account, a sign-in, and the reads and writes a session makes ──
const anon = ioOf(null);
const PW = 'correct horse battery';
const g = await as('openGuest', () => ac.openGuest(anon, 'desktop', ACCEPTED));
let me = ioOf(g.data.secret);
await as('register', () => ac.register(me, 'Lattymoy', PW, ACCEPTED));
await as('register', () => ac.register(me, 'Lattymoy', 'short', ACCEPTED));
await as('login', () => ac.login(anon, 'Lattymoy', 'wrong password!'));
const li = await as('login', () => ac.login(anon, 'Lattymoy', PW, 'laptop'));
me = ioOf(li.data.secret);
const session = { ...li.data };
await as('readAccount', () => ac.readAccount(me));
await as('readAccount', () => ac.readAccount(ioOf('not-a-session-secret-at-all-000000')));
await as('mintIdentity', () => ac.mintIdentity(me));
await as('setEmail', () => ac.setEmail(me, 'latty@example.invalid'));
await as('setEmail', () => ac.setEmail(me, null));
await as('changePassword', () => ac.changePassword(me, 'wrong password!', 'another good one'));
await as('changePassword', () => ac.changePassword(me, PW, 'another good one'));
await as('changePassword', () => ac.changePassword(me, 'another good one', PW));
await as('chooseNameAs', () => ac.chooseNameAs(me, 'account'));
await as('equipTitle', () => ac.equipTitle(me, null));
await as('equipAura', () => ac.equipAura(me, null));
await as('beatPlay', () => ac.beatPlay(me));
await as('safetyBlocks', () => ac.safetyBlocks(me));
await as('safetyConduct', () => ac.safetyConduct(me, 1));
// a second account, to write to and to block
const g2 = await as('openGuest', () => ac.openGuest(anon, null, ACCEPTED));
const other = ioOf(g2.data.secret);
const reg2 = await as('register', () => ac.register(other, 'Corvina', PW, ACCEPTED));
await as('safetyBlock', () => ac.safetyBlock(me, g2.data.id));
await as('safetyUnblock', () => ac.safetyUnblock(me, g2.data.id));
// mail
await as('sendCall', () => mail.sendCall(other, { to: 'Lattymoy', subject: 'Hello', body: 'A letter for you.' }));
const box = await as('inboxCall', () => mail.inboxCall(me));
const letter = box?.data?.letters?.[0]?.id ?? 'none';
await as('readCall', () => mail.readCall(me, letter));
await as('deleteCall', () => mail.deleteCall(me, letter));
await as('deleteCall', () => mail.deleteCall(me, letter));
await as('sendCall', () => mail.sendCall(me, { to: 'Nobody Here', subject: 'x', body: 'y' }));
// realm characters: born, read, joined, saved, fetched, left
const rio = realm.realmIo({ fetch: recordFetch, storage: storageOf(session) });
const born = await as('realmCreate', () => realm.realmCreate(rio, 'Ysolde', { level: 1, race: 'Breton', className: 'Mage' }));
const cid = born?.data?.id ?? 'none';
const saveText = JSON.stringify({ goldPieces: 100, items: [], ...lawfulBirth(), name: 'Ysolde', characterId: cid });
await as('realmPut', () => realm.realmPut(rio, cid, { lease: born?.data?.lease, seq: 1, summary: { level: 1 } }, saveText));
await as('realmPut', () => realm.realmPut(rio, cid, { lease: born?.data?.lease, seq: 1, summary: { level: 1 } }, saveText));
await as('realmFetch', () => realm.realmFetch(rio, cid));
await as('realmList', () => realm.realmList(rio));
await as('realmLineages', () => realm.realmLineages(rio));
await as('realmUnions', () => realm.realmUnions(rio));
const joined = await as('realmJoin', () => realm.realmJoin(rio, cid));
const lease = joined?.data?.lease ?? born?.data?.lease ?? 'none';
await as('mintHomeToken', () => realmHome.mintHomeToken(me, cid));
await as('mintIdentity', () => ac.mintIdentity(me, cid));
// the reads a world asks
const factory = (name) => ac[name]({ fetch: recordFetch, storage: storageOf(session) });
await as('accountMarket.vendors', () => factory('accountMarket').vendors(17, cid));
await as('accountMarket.read', () => factory('accountMarket').read({ character: cid, region: 17, view: 'materials' }));
await as('accountMarket.myVendors', () => factory('accountMarket').myVendors(cid));
await as('accountMarket.road', () => factory('accountMarket').road(cid));
await as('accountMarks.balance', () => factory('accountMarks').balance());
await as('accountGuilds.mine', () => factory('accountGuilds').mine(cid));
await as('accountGuilds.invites', () => factory('accountGuilds').invites());
// two acts asked for one account (`as`): a placeholder account would never be the one signed in
await as('accountMarks.find', () => factory('accountMarks').find('loot', 'rid-0000000000000001', null));
await as('accountAurumCache.claim', () => factory('accountAurumCache').claim('cache-1', null, null));
await as('realmLeave', () => realm.realmLeave(rio, cid, lease));
await as('realmLeave', () => realm.realmLeave(rio, cid, 'stale-lease'));
// cloud saves: a local slot pushed, listed, pulled and removed
const cs = storageOf(session);
cs.setItem(`${SAVE_DATA_PREFIX}1`, '{"v":1}');
cs.setItem(`${SAVE_INFO_PREFIX}1`, JSON.stringify({ characterId: 'c0ffee00', saveName: 'Quick Save', characterName: 'Ysolde', dateAndTime: { gameTime: 1000, realTime: 5 }, dfuVersion: '1.0', saveVersion: 1 }));
const cio = cloud.cloudIo({ fetch: recordFetch, storage: cs });
await as('pushSlot', () => cloud.pushSlot(cio, cs, '1'));
const listed = await as('cloudList', () => cloud.cloudList(cio));
await as('pullSlot', () => cloud.pullSlot(cio, storageOf(session), listed?.saves?.[0] ?? { characterId: 'c0ffee00', saveName: 'Quick Save' }));
await as('removeCloudSlot', () => cloud.removeCloudSlot(cio, { characterId: 'c0ffee00', saveName: 'Quick Save' }));
await as('poiHistory', () => poi.poiHistory(me, 'poi-0123456789ab'));
await as('poiShelfEntry', () => poi.poiShelfEntry(me, 'lib-0123456789ab'));
await as('postBoxCall', () => post.postBoxCall(me));
await as('reportMineCall', () => report.reportMineCall(me));
await as('createHeartbeat', () => ac.call(me, '/v1/heartbeat', { beat: true }), 'src/net/heartbeat.js:173');
await as('createStaffMessages.ask', () => ac.call(me, '/v1/safety/staff-messages', {}), 'src/net/staffMessages.js:111');
await as('createStaffMessages.ok', () => ac.call(me, '/v1/safety/staff-message-ok', { id: 'none' }), 'src/net/staffMessages.js:81');
await as('lostCall', () => lost.lostCall(me, { day: 1, pieces: [] }));
await as('guildLogoUrl', () => recordFetch(guildLogoUrl(BASE, '0123456789abcdef0123456789abcdef')), 'src/net/guild/guildLogoLaw.js:22');
await as('discordWays', () => ac.discordWays(me));
// a recovery spent, a sign-out of one device, and of all of them
const codes = reg2?.data?.recoveryCodes ?? [reg2?.data?.recoveryCode];
await as('recover', () => ac.recover(anon, 'Corvina', 'AAAA-BBBB-CCCC', 'a new password here'));
await as('recover', () => ac.recover(anon, 'Corvina', codes[0], 'a new password here'));
const li3 = await as('login', () => ac.login(anon, 'Corvina', 'a new password here', 'phone'));
await as('logout', () => ac.logout(ioOf(li3.data.secret)));
const li4 = await as('login', () => ac.login(anon, 'Corvina', 'a new password here', 'tablet'));
await as('logout', () => ac.logout(ioOf(li4.data.secret), true));
await as('logout', () => ac.logout(ioOf(li4.data.secret)));

// ── THE SWEEP: every other door, called once with placeholder words, for its real path, method and refusal ──
const X = Array(7).fill('x');
const routeFn = (f) => typeof f === 'function' && /\/v1\/|realmAsk\(|\bask\(|\bput\(|\bcall\(/.test(f.toString());
inSweep = true;
const LAST = new Set(['logout']);   // a sign-out ends the session the sweep runs under: it goes last
const MODS = { accountClient: ac, mail, serverPost: post, privateReport: report, lostSpoils: lost, realmHome, poiService: poi, realmSaves: realm, cloudSaves: cloud };
const sweep = [];
for (const [file, mod] of Object.entries(MODS)) {
  for (const k of Object.keys(mod).sort()) {
    if (k === 'call' || /^_/.test(k) || !routeFn(mod[k])) continue;
    sweep.push([k, mod === ac && /^account[A-Z]/.test(k) ? 'factory' : file]);
  }
}
for (const [k, kind] of [...sweep.filter(([k]) => !LAST.has(k)), ...sweep.filter(([k]) => LAST.has(k))]) {
  const storage = storageOf(session);
  if (kind === 'factory') {
    let made;
    try { made = ac[k]({ fetch: recordFetch, storage }); } catch { continue; }
    if (typeof made === 'function') { await as(k, () => made(...X)); continue; }
    for (const m of Object.keys(made ?? {}).sort()) if (typeof made[m] === 'function') await as(`${k}.${m}`, () => made[m](...X));
    continue;
  }
  const io = kind === 'realmSaves' ? realm.realmIo({ fetch: recordFetch, storage }) : kind === 'cloudSaves' ? cloud.cloudIo({ fetch: recordFetch, storage }) : me;
  await as(k, () => MODS[kind][k](io, ...X));
}
await as('poiPutAsset', () => poi.poiPutAsset(me, new Uint8Array([1, 2, 3]), 'mesh'));
inSweep = false;

// ── ROUTES: a recorded path to its template, and each route's calls gathered ──
const TEMPLATES = [
  [/^\/v1\/saves\/[^/]+\/[^/]+\/(data|shot)$/, (m) => `/v1/saves/:character/:name/${m[1]}`],
  [/^\/v1\/saves\/[^/]+\/[^/]+$/, () => '/v1/saves/:character/:name'],
  [/^\/v1\/realm\/[^/]+\/data$/, () => '/v1/realm/:id/data'],
  [/^\/v1\/poi\/doc\/[^/]+$/, () => '/v1/poi/doc/:id'],
  [/^\/v1\/poi\/shelf\/[^/]+$/, () => '/v1/poi/shelf/:id'],
  [/^\/v1\/poi\/asset\/[^/]+$/, () => '/v1/poi/asset/:sha'],
  [/^\/v1\/guilds\/logo\/[0-9a-f]{32}$/, () => '/v1/guilds/logo/:id'],
];
const templateOf = (p) => { for (const [re, f] of TEMPLATES) { const m = re.exec(p); if (m) return f(m); } return p; };
const routes = new Map();
for (const c of calls) {
  const path = templateOf(c.path);
  const key = `${path} ${c.method}`;
  if (!routes.has(key)) routes.set(key, { path, method: c.method, calls: [] });
  routes.get(key).calls.push(c);
}

// ── AUTH: each route asked once with no credential - 401 `auth` is a route that needs the bearer ──
for (const r of routes.values()) {
  const c = r.calls[0];
  tick += 1;
  const res = await worker.fetch(new Request(`${BASE}${c.path}`, {
    method: r.method, headers: r.method === 'GET' || r.method === 'DELETE' ? {} : { 'content-type': 'application/json' },
    body: r.method === 'GET' || r.method === 'DELETE' ? undefined : '{}',
  }), env);
  const body = await res.json().catch(() => null);
  const needs = res.status === 401 && body?.error === 'auth';
  const sends = r.calls.some((x) => x.headers.includes('authorization'));
  const always = r.calls.every((x) => x.headers.includes('authorization'));
  r.auth = needs ? 'bearer' : sends ? 'bearer-optional' : 'none';
  // a route whose every call was answered 404 `not-found` never reached a handler here
  r.unserved = r.calls.every((x) => x.status === 404 && x.response?.error === 'not-found');
  if (needs && !always) r.auth = 'bearer';
}

// ── EVERY /v1/ LITERAL THE GAME SPELLS IS A ROUTE HERE, OR NAMED AS LEFT OUT ──
const EXCLUDED = [
  { path: '/v1/gs/', reason: 'game server to account service (src/net/gs*Law.js, charHome.js GS_REC_PATH): server-to-server, behind a shared key' },
  { path: '/v1/vault/', reason: "the relay's character homes to the account service (src/net/realm/vaultWire.js, x-dfo-vault-key); /v1/vault/metrics is the game server's measure" },
  { path: '/v1/judge', reason: "the game server's internal port (src/net/realm/actKinds.js JUDGE_PATH, x-dfo-judge-key): relay to game server" },
  { path: '/v1/stock', reason: "the game server's internal port beside the judge (src/net/realm/stockBook.js): relay to game server" },
  { path: '/v1/boss', reason: "the game server's door for a room's asks (src/net/bossBlowLaw.js): relay to game server" },
  { path: '/v1/eg/live', reason: 'relay to game server (src/net/eliteGates/egDurable.js EG_LIVE_PATH): not the account service' },
  { path: '/v1/law', reason: "the relay's public path the account service pushes signed orders to (src/net/wire.js SAFE_LAW_PATH): relay-only" },
  { path: '/v1/restart', reason: "the relay's door a deploy tells a restart at (src/net/wire.js RESTART_PATH): relay-only" },
  { path: '/v1/mod/hidden-seen', reason: "relay to account service, signed by x-relay-seen-sig (src/net/hiddenSeen.js): relay-only" },
  { path: '/v1/...', reason: "a placeholder in accountClient.js call's doc comment, not a route" },
];
const literals = [];
(function walk(dir) {
  for (const n of readdirSync(dir).sort()) {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) { walk(p); continue; }
    if (!/\.(m?js)$/.test(n)) continue;
    readFileSync(p, 'utf8').split('\n').forEach((line, i) => {
      for (const m of line.matchAll(/['`](\/v1\/[^'`$?\s]*)/g)) literals.push({ at: `${relative(root, p)}:${i + 1}`, lit: m[1], line });
    });
  }
})(SRC);
const tre = (t) => new RegExp(`^${t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/:[a-z]+/g, '[^/]+')}$`);
const routeRes = [...routes.values()].map((r) => [r.path, tre(r.path)]);
const covered = (lit) => EXCLUDED.some((e) => (e.path.endsWith('/') ? lit.startsWith(e.path) : lit === e.path || lit === `${e.path}/`))
  || routeRes.some(([p, re]) => re.test(lit) || (lit.endsWith('/') && p.startsWith(lit) && p.length > lit.length) || re.test(lit.replace(/\/$/, '')));
const missing = literals.filter((l) => !covered(l.lit));
if (missing.length) {
  for (const l of missing) realWarn(`MISSING ${l.at} ${l.lit}`);
  throw new Error(`${missing.length} /v1/ literal(s) in src/ are neither a route in routes.json nor excluded`);
}

// ── WRITE routes.json ──
const fake = (status, text) => async () => new Response(text, { status, headers: { 'content-type': 'application/json' } });
/** What `call` answers for a refusal's status and body: the JS itself, handed the answer by a fake fetch. */
const callRefusal = async (status, body) => {
  ac._resetBusyForTests();
  return ac.call({ fetch: fake(status, body === null ? '' : JSON.stringify(body)), base: BASE, secret: null, now: Date.now, rand: Math.random }, '/v1/mail/send', { to: 'x' });
};
const SAMPLES_MAX = 3;
const ok = (s) => s >= 200 && s < 300;
const out = [];
const usedNames = new Set();
for (const r of [...routes.values()].sort((a, b) => (a.path === b.path ? a.method.localeCompare(b.method) : a.path.localeCompare(b.path)))) {
  const first = r.calls[0];
  let name = first.label;
  if (usedNames.has(name)) name = `${name}.${r.method.toLowerCase()}`;
  usedNames.add(name);
  const js = r.calls.find((c) => c.at)?.at ?? null;
  // the keys the handler reads off the body: in its source (account/bodyReads.mjs), and as watched on every call that
  // sent one; a body read whole adds the keys it carried
  const read = r.method === 'GET' ? null : bodyReadsOf(service, INDEX_FILE, r.path, [...routes.values()].map((x) => x.path));
  const keys = new Set(read?.keys ?? []);
  let whole = !!read?.whole;
  for (const c of r.calls) {
    if (!c.reads) continue;
    for (const k of c.reads.keys) keys.add(k);
    if (c.reads.whole && c.request && typeof c.request === 'object' && !Array.isArray(c.request)) {
      whole = true;
      for (const k of Object.keys(c.request)) if (!(c.sweep && /^\d+$/.test(k))) keys.add(k);
    }
  }
  // samples: a 2xx for each request shape (its keys), then each refusal word once
  const picked = [];
  const shapes = new Set();
  const words = new Set();
  for (const c of r.calls) {
    const shape = JSON.stringify(c.request && typeof c.request === 'object' ? Object.keys(c.request).sort() : c.request);
    if (ok(c.status) && !c.sweep && !shapes.has(shape) && shapes.size < 3) { shapes.add(shape); picked.push(c); }
  }
  if (!picked.length) { const two = r.calls.find((c) => ok(c.status)); if (two) picked.push(two); }
  for (const c of r.calls) {
    if (picked.length >= SAMPLES_MAX + 2) break;
    const w = `${c.status} ${c.response?.error ?? ''}`;
    if (ok(c.status) || words.has(w)) continue;
    words.add(w); picked.push(c);
  }
  const samples = picked.map((c) => scrub({
    ...(c.sweep ? { sweep: true } : {}),
    ...(r.path !== c.path ? { path: secretPath(c.path) } : {}), ...(c.query ? { query: c.query } : {}),
    headers: c.headers, request: c.request, ...(c.requestBytes != null ? { request_bytes: c.requestBytes } : {}),
    status: c.status, response: c.response, ...(c.responseBytes != null ? { response_bytes: c.responseBytes } : {}),
    ...(c.responseHeaders.length ? { response_headers: c.responseHeaders } : {}),
  }));
  // each refusal as `call` answers it (the JSON doors' shared envelope; realmAsk and ask keep fewer fields of it)
  for (const sm of samples) if (!ok(sm.status) && sm.response_bytes == null) sm.refusal = await callRefusal(sm.status, sm.response);
  out.push({
    name, js, method: r.method, path: r.path, auth: r.auth,
    headers: [...new Set(r.calls.flatMap((c) => c.headers))].sort(),
    request_keys: [...keys].sort(), ...(whole ? { request_whole: true } : {}),
    ...(r.method !== 'GET' && !read && r.calls.some((c) => c.request && typeof c.request === 'object') ? { request_keys_note: 'no guard names this path in index.js: the keys are the ones watched at run time' } : {}),
    exercised: !r.unserved,
    ...(r.unserved ? { note: 'every call answered 404 not-found: no handler ran in this environment' } : {}),
    samples,
  });
}

// ── THE REFUSAL ENVELOPE: `call` itself, answered by a fake fetch, for the bodies the service never sends ──
const keeps20 = Array.from({ length: 20 }, (_, i) => `g${i}`);
const ENVELOPES = [
  [500, '<html>Bad gateway</html>'],
  [502, ''],
  [400, '{"error":"body"}'],
  [409, '{"error":42,"why":"w"}'],
  [400, '"just a string"'],
  [400, '[1,2,3]'],
  [400, 'null'],
  [403, JSON.stringify({ error: 'x', why: 'w', seq: 3, at: 1.5, card: 7, position: 2, wait: 9007199254740992, keeps: ['a', 1, 'b', null], cakes: 3, bowls: '4', rs: 'rs-w' })],
  [409, JSON.stringify({ error: 'guild-keeps', keeps: keeps20 })],
  [409, JSON.stringify({ error: 'stale', seq: -4, at: 0, keeps: 'nope', cakes: 2.5, bowls: 9007199254740991, rs: 5, card: 'ace' })],
  [403, JSON.stringify({ error: 'banned', until: 1790000600, reason: `  ${'r'.repeat(250)}  ` })],
  [403, JSON.stringify({ error: 'banned', until: 0, reason: 'none' })],
  [403, JSON.stringify({ error: 'banned', until: 1790000600, reason: '   ' })],
  [403, JSON.stringify({ error: 'banned', until: -5 })],
  [403, JSON.stringify({ error: 'not-banned', until: 1790000600, reason: 'kept out' })],
  [401, JSON.stringify({ error: 'auth' })],
  [404, JSON.stringify({ error: 'not-found', position: 1e300 })],
];
const envelopes = [];
for (const [status, text] of ENVELOPES) {
  ac._resetBusyForTests();
  const js = await ac.call({ fetch: fake(status, text), base: BASE, secret: null, now: Date.now, rand: Math.random }, '/v1/mail/send', { to: 'x' });
  envelopes.push({ status, body: parseJson(text) ?? null, body_text: text, js_result: js });
}

// ── MALFORMED BODIES THE SERVICE REFUSES: a field of the wrong JSON type, which a typed request refuses too ──
const fresh = (await as('login', () => ac.login(anon, 'Lattymoy', PW, 'invalid-bodies'))).data.secret;   // the sweep signed `me` out
const INVALID = [
  ['/v1/auth/register', { handle: 5, password: PW, ...ACCEPTED, set: true }, fresh],
  ['/v1/auth/login', { handle: 'Lattymoy', password: ['x'], label: null }, null],
  ['/v1/auth/login', { handle: null, password: PW, label: null }, null],
  ['/v1/account/password', { oldPassword: PW, password: 12345678 }, fresh],
  ['/v1/account/email', { email: 5 }, fresh],
  ['/v1/mail/send', { to: 'Corvina', subject: 3, body: 'x' }, fresh],
  ['/v1/mail/read', { id: 7 }, fresh],
  ['/v1/mail/delete', { id: ['x'] }, fresh],
  ['/v1/realm/join', { id: 7 }, fresh],
  ['/v1/realm/leave', { id: cid, lease: 7 }, fresh],
  ['/v1/realm/create', { name: 12, summary: null }, fresh],
  ['/v1/auth/recover', { handle: 'Lattymoy', code: 5, password: PW, set: true }, null],
];
const invalid = [];
for (const [path, body, secret] of INVALID) {
  tick += 1;
  const res = await worker.fetch(new Request(`${BASE}${path}`, { method: 'POST', headers: { 'content-type': 'application/json', ...(secret ? { authorization: `Bearer ${secret}` } : {}) }, body: JSON.stringify(body) }), env);
  invalid.push({ path, method: 'POST', request: body, status: res.status, response: await res.json().catch(() => null) });
}

const doc = scrub({
  about: 'The account service routes the game client calls, recorded off server-account/src/index.js run offline by client-rs/conformance/account.fixture.mjs. Secret values are placeholders.',
  routes: out,
  excluded: EXCLUDED,
  envelopes,
  invalid,
});
mkdirSync(OUT, { recursive: true });
const text = `${JSON.stringify(doc, null, 1)}\n`;
const leaked = [...seen.keys()].filter((v) => text.includes(JSON.stringify(v).slice(1, -1)));
if (leaked.length) throw new Error(`${leaked.length} secret value(s) would be written to routes.json`);
writeFileSync(join(OUT, 'routes.json'), text);
const nx = out.filter((r) => r.exercised).length;
console.warn = realWarn;
Date.now = realNow; Math.random = realRandom; Error.stackTraceLimit = realStackLimit;
delete wc.getRandomValues; delete wc.randomUUID;   // own properties over Crypto.prototype's
console.log(`account: ${out.length} routes (${nx} exercised, ${out.length - nx} no handler ran), ${calls.length} calls, ${literals.length} literals checked, ${(text.length / 1024).toFixed(0)} KiB`);
