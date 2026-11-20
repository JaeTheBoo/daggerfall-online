// Every account route's JS function called with sample arguments over a fake fetch, each request it sent kept
// (url, method, headers in order, body as sent) with its answer; the stored identity (storedSession, keepSession,
// adoptIdentity, forgetSession, the minter's issued identity); the private run's minter, subject and address; and the
// English refusal table. Writes fixtures/net/account2.json, replayed by crates/dfo-net/tests/net_account2.rs. The
// route functions and their parameters are found as net.account2.gen.mjs finds them. Date.now and Math.random are put
// back at the end, as net.fixture.mjs imports this beside the others.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { analyze, defaultsOf } from './net.account2.gen.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });
const outerNow = Date.now, outerRandom = Math.random;
Date.now = () => 1_790_000_000_000;
let seed = 99;
Math.random = () => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed / 2147483648; };

const ac = await import('../../src/net/accountClient.js');
const MODS = {
  'src/net/accountClient.js': ac,
  'src/net/mail.js': await import('../../src/net/mail.js'),
  'src/net/serverPost.js': await import('../../src/net/serverPost.js'),
  'src/net/privateReport.js': await import('../../src/net/privateReport.js'),
  'src/net/lostSpoils.js': await import('../../src/net/lostSpoils.js'),
  'src/poi/poiService.js': await import('../../src/poi/poiService.js'),
  'src/systems/realmSaves.js': await import('../../src/systems/realmSaves.js'),
  'src/systems/cloudSaves.js': await import('../../src/systems/cloudSaves.js'),
};
const realm = MODS['src/systems/realmSaves.js'], cloud = MODS['src/systems/cloudSaves.js'], poi = MODS['src/poi/poiService.js'];
const { guildLogoUrl } = await import('../../src/net/guild/guildLogoLaw.js');
const priv = await import('../../src/net/privateServer.js');
const { SAVE_DATA_PREFIX, SAVE_INFO_PREFIX } = await import('../../src/systems/characterId.js');

const BASE = 'https://acct.example';
const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };
const freshPage = () => { ac._resetBusyForTests(); ac.forgetD1Bookmark(); ac.forgetSessionPass(); };
function storageOf(session = SESSION) {
  const m = new Map([[ac.SERVICE_KEY, BASE]]);
  if (session) m.set(ac.SESSION_KEY, JSON.stringify(session));
  return { m, getItem: (k) => m.get(k) ?? null, setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
}
/** A fetch that answers every request with `answer`, keeping each as sent. */
function fakeFetch(sent, answer = { status: 200, body: { ok: 1 } }) {
  return async (url, init = undefined) => {
    sent.push({ url, method: init?.method ?? 'GET', headers: Object.entries(init?.headers ?? {}), body: typeof init?.body === 'string' ? init.body : init?.body == null ? null : `<${init.body.byteLength} bytes>`, keepalive: !!init?.keepalive });
    const h = { 'content-type': 'application/json' };
    return { ok: answer.status >= 200 && answer.status < 300, status: answer.status, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => answer.body, text: async () => JSON.stringify(answer.body), arrayBuffer: async () => new TextEncoder().encode(JSON.stringify(answer.body)).buffer };
  };
}

// ── THE ROUTES ──
// The sample a parameter is given in the `full` case: by its name, or `<name>-1`.
const SAMPLES = {
  who: { account: 'acct-2' }, at: { mapId: 3, buildingKey: 'b-1' }, carry: { held: 2, seen: 1 }, st: { v: 'vch-1' },
  lent: { character: 'c-1', realm: 5, region: 9 }, extra: { region: 4, character: 'c-1' }, born: { lineage: 'lin-1', person: 2 },
  accepted: { terms: 3, privacy: 4 }, sea: [1, 2], wg: ['w1', 'w2'], subs: ['s1', 's2'], as: 'a1', account: 'a1',
  summary: { level: 2, className: 'Łowca 😀' }, body: { k: 1, z: 'two' }, req: { character: 'c-1', n: 2 }, half: { id: 'r1', give: [1] },
  o: { to: 'Bob', text: 'hi' }, record: { rev: 1 }, doc: { parts: [] }, item: { name: 'shelf-1' }, tiles: [[1, 2]], pixels: [5, 6],
  cells: { '1': 2 }, receipts: ['r1', 'r2'], keys: ['k1'], ranks: ['r'], powers: { a: 1 }, tags: ['T1'], deltas: { a: 1 }, members: ['m1'],
  put: [{ id: 1 }], drop: [2], place: { x: 1 }, piece: { p: 1 }, tree: { n: 1 }, lines: ['l1'], dungeons: [1], heraldry: { c: 1 },
};
const CASES = ['full', 'num', 'dflt', 'empty', 'null', 'true'];
function argsFor(params, kase) {
  const one = (name, p) => {
    if (kase === 'num') return 7;
    if (kase === 'empty') return '';
    if (kase === 'null') return null;
    if (kase === 'true') return true;
    if (kase === 'dflt' && p?.has) return p.dflt ?? null;
    return SAMPLES[name] ?? `${name}-1`;
  };
  return params.map((p) => {
    if (p.kind === 'id') return one(p.name, p);
    if (kase === 'null') return null;
    if (kase === 'dflt') return Object.fromEntries(p.fields.filter((f) => !f.has).map((f) => [f.key, one(f.key)]));
    return Object.fromEntries(p.fields.map((f) => [f.key, one(f.key, f)]));
  });
}

const routes = await analyze();
const records = [];
for (const g of routes) {
  const r = g.route;
  const dflts = await defaultsOf(r);
  const kases = [...CASES, ...(g.door === 'post' || g.door === 'session' ? ['nosession'] : []), ...(/forget_on_auth/.test(g.code) ? ['auth'] : [])];
  for (const kase of kases) {
    freshPage();
    const sent = [];
    const answer = kase === 'auth' ? { status: 401, body: { error: 'auth' } } : { status: 200, body: { ok: 1 } };
    const fetch = fakeFetch(sent, answer);
    const storage = storageOf(kase === 'nosession' ? null : SESSION);
    const io = { fetch, base: BASE, secret: 'sec-1' };
    let args = argsFor(dflts, kase === 'nosession' || kase === 'auth' ? 'full' : kase);
    const mod = MODS[g.file ?? r.js.split(':')[0]];
    let res = null, threw = null, jsCaller = 'route';
    try {
      if (g.manual) {
        jsCaller = 'not callable in Node as the game calls it: the same door and body driven directly';
        switch (r.name) {
          case 'createHeartbeat': res = await ac.call(io, '/v1/heartbeat', args[0]); break;
          case 'createStaffMessages.ask': res = await ac.call(io, '/v1/safety/staff-messages', {}); break;
          case 'createStaffMessages.ok': res = await ac.call(io, '/v1/safety/staff-message-ok', { id: args[0] }); break;
          case 'guildLogoUrl': {
            jsCaller = 'route';
            args = [kase === 'full' ? '0123456789abcdef0123456789abcdef' : args[0]];
            const url = guildLogoUrl(BASE, args[0]);
            if (url == null) throw new Error('no url');
            res = await fetch(url).then(() => null);
            break;
          }
          case 'pushSlot': case 'pushSlot.put': {
            jsCaller = 'route (pushSlot reads the slot off storage: its card is the info written there)';
            const info = { characterId: kase === 'num' ? 'c7' : 'c-1', saveName: kase === 'num' ? 'Save 7' : 'Quick Save/1', characterName: kase === 'null' ? null : 'Ysolde', dateAndTime: kase === 'dflt' ? undefined : { gameTime: 1000, realTime: 5 }, dfuVersion: '1.0', saveVersion: kase === 'empty' ? undefined : 1 };
            const st = storageOf();
            st.setItem(`${SAVE_DATA_PREFIX}1`, '{"v":1}');
            st.setItem(`${SAVE_INFO_PREFIX}1`, JSON.stringify(info));
            res = await cloud.pushSlot(cloud.cloudIo({ fetch, storage: st }), st, '1');
            const keep = r.name === 'pushSlot' ? sent.slice(0, 1) : sent.slice(1, 2);
            sent.length = 0; sent.push(...keep);
            args = r.name === 'pushSlot' ? [info.characterId, info.saveName, JSON.parse(JSON.stringify(info))] : [info.characterId, info.saveName, '{"v":1}'];
            break;
          }
          case 'pullSlot': case 'pullSlot.get': {
            jsCaller = 'route';
            const card = { characterId: kase === 'num' ? 'c7' : 'c-1', saveName: 'Quick Save/1' };
            try { await cloud.pullSlot(cloud.cloudIo({ fetch, storage }), storageOf(), card); } catch { /* only its requests are kept */ }
            const keep = r.name === 'pullSlot' ? sent.slice(0, 1) : sent.slice(1, 2);
            sent.length = 0; sent.push(...keep);
            args = [card.characterId, card.saveName];
            break;
          }
          case 'poiPutAsset': {
            jsCaller = 'route (its name is the sha256 of the bytes: the Rust caller hands the hash)';
            res = await poi.poiPutAsset(io, new Uint8Array([1, 2, kase.length]), 'mesh');
            args = [/\/asset\/([0-9a-f]+)/.exec(sent[0].url)[1], 'mesh'];
            break;
          }
          default: throw new Error(`fixture: no driver for ${r.name}`);
        }
      } else if (g.factory) {
        const made = ac[g.factory]({ fetch, storage });
        const method = r.name.split('.')[1];
        res = await made[method](...args);
      } else if (g.door === 'realm') {
        res = await mod[r.name](realm.realmIo({ fetch, storage }), ...args);
      } else if (g.door === 'cloud') {
        res = await mod[r.name](cloud.cloudIo({ fetch, storage }), ...args);
      } else {
        res = await mod[r.name](io, ...args);
      }
    } catch (e) { threw = String(e?.message ?? e); }
    // the session as it stands after, and the answer, only where they are not the usual (to keep the fixture small)
    const after = storage.m.get(ac.SESSION_KEY) ?? null;
    const plain = JSON.stringify(res) === JSON.stringify({ ok: true, data: { ok: 1 }, status: 200 });
    records.push({ name: r.name, case: kase, door: g.door, args, sent, ...(plain ? {} : { res: res ?? null }), threw,
      ...(after === JSON.stringify(kase === 'nosession' ? null : SESSION) || (after === null && kase === 'nosession') ? {} : { after }), ...(jsCaller !== 'route' ? { js: jsCaller } : {}) });
  }
}

// ── THE STORED IDENTITY ──
const raw = (v) => (v === undefined ? null : typeof v === 'string' ? v : JSON.stringify(v));
const stored = [];
for (const v of ['', 'not json', 'null', '[]', '{"secret":""}', '{"secret":5}', '{"secret":"s","id":"a"}', '{"id":"a","secret":"s","glyphs":["g"],"extra":{"x":1}}']) {
  const st = storageOf(null); st.setItem(ac.SESSION_KEY, v);
  stored.push({ raw: v, session: ac.storedSession(st) });
}
const kept = [];
for (const who of [SESSION, { ...SESSION, glyphs: ['g1'], aura: null, icon: 'lexicon', armory: '0a000', effects: 'a00', nameAsAt: 5, other: 1 }, { secret: 's' }, 'a string', [1, 2], { name: undefined, secret: 's' }]) {
  const st = storageOf(null);
  let ret = null, threw = null;
  try { ret = ac.keepSession(st, who); } catch (e) { threw = String(e); }
  kept.push({ who: who === undefined ? null : who, ret, threw, after: st.m.get(ac.SESSION_KEY) ?? null });
}
const WAS = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1', glyphs: ['old'], aura: 'radiance', nameAsAt: 10 };
const ADOPT = [
  [WAS, { name: 'Lattymoy', kind: 'linked', secret: 'sec-1' }],
  [WAS, { name: 'Ada', kind: 'account' }],
  [WAS, { name: 'X', secret: 'other' }],
  [null, { name: 'X' }],
  [WAS, { glyphs: ['a', 'b', 5, 'c'.repeat(25), 'off1'], glyphsOff: ['off1'] }],
  [WAS, { glyphs: Array.from({ length: 20 }, (_, i) => `g${i}`) }],
  [WAS, { glyphs: ['old'] }],
  [WAS, { aura: 'radiance' }],
  [WAS, { aura: 'nonesuch', icon: 'lexicon', armory: 'zz', effects: 'a00' }],
  [WAS, { aura: null, icon: null, armory: '0a000', effects: null }],
  [{ ...WAS, aura: { odd: 1 } }, { name: 'Ada' }],
  [{ ...WAS, aura: { odd: 1 } }, { aura: null }],
  [WAS, { nameAsAt: 5 }],
  [WAS, { nameAsAt: 11 }],
  [{ ...WAS, nameAsAt: 'x' }, { nameAsAt: 3 }],
  [WAS, { nameAsAt: 1.5 }],
  [{ ...WAS, glyphs: 'not-an-array' }, { name: 'New' }],
  [WAS, {}],
  [WAS, null],
];
const adopted = [];
for (const [was, who] of ADOPT) {
  const st = storageOf(was);
  let ret = null, threw = null;
  try { ret = ac.adoptIdentity(st, who); } catch (e) { threw = String(e); }
  adopted.push({ was: was && JSON.stringify(was), who, ret, threw, after: st.m.get(ac.SESSION_KEY) ?? null });
}
const forgot = [];
for (const was of [SESSION, null]) {
  const st = storageOf(was);
  forgot.push({ was: was && JSON.stringify(was), ret: ac.forgetSession(st), after: st.m.get(ac.SESSION_KEY) ?? null });
}
// the minter's issued identity: what onIssued hears, and what is adopted into the session that asked
const ISSUED = [
  { token: 't1', name: 'Ada', kind: 'linked', title: 'Sir', glyphs: ['g1', 'g2'], level: 4, xp: 9 },
  { token: 't2', name: 'Cy the Bold', accountName: 'Lattymoy', nameAs: 'character', nameWhy: 'refused', nameWord: 'bold', glyphsOff: ['g2'], glyphs: ['g1', 'g2'], aura: 'radiance', effects: 5, icon: 'lexicon', armory: null, ribbon: [1, 2], house: { n: 1 }, guild: 'TAG', conduct: 'yes', hidden: 1, ts: [3], level: 1.5, xp: -1, title: null },
  { token: 't3', guild: 7, ribbon: 'r', house: 0, nameWhy: '', nameAs: 'x', accountName: '', conduct: true, hidden: true },
  { token: 't4', name: 'Bo', kind: 'guest', nameWhy: 'long' },
];
const issued = [];
for (const data of ISSUED) {
  freshPage();
  const st = storageOf(WAS);
  const heard = [];
  const minter = ac.accountTokenMinter({ fetch: fakeFetch([], { status: 200, body: data }), storage: st, onIssued: (w) => heard.push(w), now: Date.now, rand: () => 0.5 });
  const tok = await minter('hub:0');
  issued.push({ data, tok, who: heard[0] ?? null, after: st.m.get(ac.SESSION_KEY) ?? null, line: heard[0] ? ac.nameWhyText(heard[0]) : null });
}

// ── THE PRIVATE RUN: its minter's POST, its subject, the address of no service ──
const privMints = [];
const ANSWERS = [{ status: 200, body: { tok: 'ptok' } }, { status: 403, body: { tok: 'x' } }, { status: 200, body: { tok: 5 } }, { status: 200, body: null }, null];
const NAMES = ['Ada', null, '  ', 'Łowca\u0007 the  Bold', 42, 'x'.repeat(40)];
for (let i = 0; i < NAMES.length; i++) {
  const sent = [];
  const answer = ANSWERS[i % ANSWERS.length];
  const fetch = answer ? fakeFetch(sent, answer) : async (url, init) => { sent.push({ url, method: init.method, headers: Object.entries(init.headers), body: init.body, keepalive: false }); throw new TypeError('down'); };
  const url = i % 2 ? 'ws://localhost:7777' : 'ws://127.0.0.1:9000/x';
  const m = priv.privateMinter({ url }, { fetch, subject: () => 'p0123456789abcdef01234567', name: () => NAMES[i] });
  privMints.push({ url, name: NAMES[i], answer, sent, tok: await m() });
}
const subjects = [];
const realGrv = globalThis.crypto.getRandomValues;
for (const keptSub of [null, 'p0123456789abcdef01234567', 'p0123', 'q0123456789abcdef01234567', 'P0123456789ABCDEF01234567']) {
  const st = storageOf(null);
  if (keptSub) st.setItem('dfo.privateSubject', keptSub);
  const bytes = Array.from({ length: 12 }, (_, i) => (i * 37 + 11) & 255);
  globalThis.crypto.getRandomValues = (a) => { a.set(bytes); return a; };
  subjects.push({ kept: keptSub, bytes, made: priv.privateSubject(st), after: st.m.get('dfo.privateSubject') ?? null });
  globalThis.crypto.getRandomValues = realGrv;
}
const servers = ['ws://localhost:7777', 'ws://127.0.0.1:9/', 'wss://relay.example', 'ws://evil.example', '', 'http://localhost'].map((url) => ({ url, server: priv.privateServer({ privateServer: { url } }) }));
const bases = [null, 'https://acct.test', 'http://acct.test', 'https://a b', 'https://', 5].map((v) => {
  const st = storageOf(null); st.removeItem(ac.SERVICE_KEY); if (v != null) st.setItem(ac.SERVICE_KEY, v);
  return { stored: v, base: ac.serviceBase(st) };
});

// ── THE REFUSALS, in English (a `banned` with no end clears a ban an earlier fixture heard) ──
await ac.call({ fetch: fakeFetch([], { status: 403, body: { error: 'banned', until: 0 } }), base: BASE, secret: null }, '/v1/x', { a: 1 });
const refusals = Object.entries(ac.REFUSALS);
const texts = ['handle-taken', 'server', 'no-such-word', 'banned', 'busy'].map((w) => ({ word: w, text: ac.accountRefusalText(w) }));
const nameWhys = [{}, { nameWhy: 'refused', nameWord: 'bold', name: 'Lattymoy' }, { nameWhy: 'refused', name: 'L' }, { nameWhy: 'taken', name: 'L' }, { nameWhy: 'odd' }, { nameWhy: 5 }, null]
  .map((who) => ({ who, line: ac.nameWhyText(who) }));

Date.now = outerNow; Math.random = outerRandom;
const doc = { base: BASE, session: SESSION, routes: records, identity: { stored, kept, adopted, forgot, issued }, private: { noService: ac.PRIVATE_NO_SERVICE, mints: privMints, subjects, servers, bases }, refusals: { table: refusals, nameWhy: Object.entries(ac.NAME_WHY_TEXT), texts, nameWhys } };
const text = JSON.stringify(doc);
writeFileSync(join(OUT, 'account2.json'), text);
console.log(`account2: ${records.length} route calls over ${routes.length} routes, ${(text.length / 1024).toFixed(0)} KiB`);
