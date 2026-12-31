// The chapter sheet in the judge (src/systems/chapterAct.js, game-server/src/chapterPull.js): a hall's price factor is
// the server's word, never the page's `f`. The game server reads the sheet from the account service's signed door
// (server-account/src/gsChapters.js) at start and on its own timer, and posts it to every judge thread, a thread
// started again too. A priced act's `f` must be its hall's factor by that sheet, at the seat's region, past the Bay
// too; a thread with no sheet answers `sheet`, which the page asks again; the page's own run keeps its own factor.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { request, createServer } from 'node:http';
import worker from '../../server-account/src/index.js';
import { standService, confirmChapters } from '../accountDb.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import {
  sealGsChapters,
  openGsChapters,
  GS_CHAPTERS_PATH,
  GS_CHAPTERS_SIG_HEADER,
  GS_CHAPTERS_AGE_MAX_MS,
} from '../../src/net/gsChaptersLaw.js';
import { sealGsGrants } from '../../src/net/gsGrantLaw.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { meritWeekOf, chapterHallFactor } from '../../src/net/npcChapterLaw.js';
import { createChapterSheet } from '../../src/net/chapterSheet.js';
import { setActPlaces } from '../../src/systems/actPlace.js';
import {
  chapterSheetWire,
  setChapterSheet,
  heldChapterSheet,
  hallFactionOfKey,
  chapterFactorRefusal,
  SHEET_WAIT,
} from '../../src/systems/chapterAct.js';
import { ACT_ASK_AGAIN, ACT_NOT_KEPT, JUDGE_KEY_HEADER, JUDGE_PATH, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { judgePost } from '../../game-server/src/actVerdict.js';
import { createActJudge, judgeFromEnv } from '../../game-server/src/actJudge.js';
import { createChapterPull, chapterPullFromEnv, CHAPTER_PULL_MS, CHAPTER_RETRY_MS } from '../../game-server/src/chapterPull.js';

const { subtle } = globalThis.crypto;
const STUB = new URL('./actJudgeStub.mjs', import.meta.url);
const KEY = '5f'.repeat(32);
const MAGES = 40, FIGHTERS = 41, KYNARETH = 35, AKATOSH = 26;
const DAGGERFALL = 17, ANTICLERE = 21, PAST_BAY = 64;
const PATRON = 'giron0wolfs';
const OTHER = 'gash0crows0';

/** The service's sheet as a page reads it: a chapter in each band, one past the Bay, a doctrine, a patron, a shut hall,
 *  and two rows a page's sheet drops. */
const ANSWER = Object.freeze({
  week: 100,
  chapters: [
    { f: MAGES, region: DAGGERFALL, strength: 10, band: 'failing', seats: [] },
    { f: FIGHTERS, region: DAGGERFALL, strength: 50, band: 'steady', seats: [] },
    { f: MAGES, region: PAST_BAY, strength: 75, band: 'thriving', seats: [] },
    { f: KYNARETH, region: PAST_BAY, strength: 95, band: 'ascendant', seats: [], doctrine: 'training' },
    { f: FIGHTERS, region: ANTICLERE, strength: 30, band: 'steady', seats: [], patron: { id: PATRON, name: 'Iron Wolves', tag: 'IW' } },
    { f: MAGES, region: ANTICLERE, strength: 15, band: 'failing', seats: [], patron: { id: PATRON, name: 'Iron Wolves', tag: 'IW' } },
    { f: AKATOSH, region: ANTICLERE, strength: 40, band: 'steady', seats: [], shut: true },
    { f: 'x', region: 1, strength: 50 },
    { f: MAGES, region: 2, strength: 'high' },
  ],
});

/** A fake reader of seats: each room a place, as the judge's reader answers (actPlace.js ActPlace). */
const PLACES = {
  'interior:mg-dagg': { regionIndex: DAGGERFALL, building: { type: 13, quality: 10, factionId: MAGES } },
  'interior:fg-dagg': { regionIndex: DAGGERFALL, building: { type: 13, quality: 10, factionId: FIGHTERS } },
  'interior:mg-far': { regionIndex: PAST_BAY, building: { type: 13, quality: 10, factionId: MAGES } },
  'interior:ky-far': { regionIndex: PAST_BAY, building: { type: 15, quality: 10, factionId: 92 } },
  'interior:fg-anti': { regionIndex: ANTICLERE, building: { type: 13, quality: 10, factionId: FIGHTERS } },
  'interior:mg-anti': { regionIndex: ANTICLERE, building: { type: 13, quality: 10, factionId: MAGES } },
  'interior:ak-anti': { regionIndex: ANTICLERE, building: { type: 15, quality: 10, factionId: AKATOSH } },
  'interior:mg-none': { regionIndex: 3, building: { type: 13, quality: 10, factionId: MAGES } },
  'interior:nowhere': { regionIndex: 71, building: null },
};
const reader = (room) => (Object.hasOwn(PLACES, room) ? { room, kind: 'interior', mapPixel: null, mapId: null, ...PLACES[room] } : null);
/** An act at `room` naming factor `f`. */
const at = (room, f) => ({ at: room, f });

test.afterEach(() => {
  setActPlaces(null);
  setChapterSheet(null);
});

test('chapter sheet: the service\'s answer as a thread takes it - each row the page\'s sheet keeps, its doctrine, patron and shut hall; the Chapters shut a sheet of DFU\'s halls; an answer that is no sheet none', () => {
  const wire = chapterSheetWire(ANSWER, 7);
  assert.deepEqual(wire, {
    rev: 7,
    closed: false,
    dev: false,
    rows: [
      [MAGES, DAGGERFALL, 10, null, null, false],
      [FIGHTERS, DAGGERFALL, 50, null, null, false],
      [MAGES, PAST_BAY, 75, null, null, false],
      [KYNARETH, PAST_BAY, 95, 'training', null, false],
      [FIGHTERS, ANTICLERE, 30, null, PATRON, false],
      [MAGES, ANTICLERE, 15, null, PATRON, false],
      [AKATOSH, ANTICLERE, 40, null, null, true],
    ],
  });
  assert.deepEqual(chapterSheetWire({ error: 'chapters-closed' }, 2), { rev: 2, closed: true, dev: false, rows: [] });
  assert.equal(chapterSheetWire({ ...ANSWER, dev: true }, 3).dev, true);
  assert.equal(chapterSheetWire({ chapters: [{ f: 41, region: 1, strength: 50, patron: { id: 'nope', name: 'x' } }] }, 1).rows[0][4], null, 'a patron the page would not keep');
  for (const no of [null, {}, { error: 'auth' }, { chapters: 'all' }]) assert.equal(chapterSheetWire(no, 1), null);
  assert.equal(chapterSheetWire(ANSWER, 1.5), null);
});

test('chapter factor: the page\'s own run carries no seat and keeps the factor its window showed, whatever the judge holds', () => {
  assert.equal(chapterFactorRefusal({ f: 0.8 }, 'spells', { hall: MAGES }), null);
  setChapterSheet(chapterSheetWire(ANSWER, 1));
  assert.equal(chapterFactorRefusal({ f: 0.8 }, 'spells', { hall: MAGES }), null);
  assert.equal(chapterFactorRefusal({ f: 1.25, at: '' }, 'training'), null);
});

test('chapter factor: a thread that has held no sheet answers `sheet`, which the page asks again; a seat no reader places is refused (mutants: the thread\'s sheet unchecked)', () => {
  setActPlaces(reader);
  assert.equal(chapterFactorRefusal(at('interior:mg-dagg', 1.25), 'spells'), SHEET_WAIT);
  assert.equal(SHEET_WAIT, 'sheet');
  assert.ok(ACT_ASK_AGAIN.includes(SHEET_WAIT) && ACT_NOT_KEPT.includes(SHEET_WAIT), 'the page asks again, and says the realm did not answer');
  setChapterSheet(chapterSheetWire(ANSWER, 1));
  assert.equal(chapterFactorRefusal(at('interior:gone', 1), 'spells'), 'seat');
  assert.equal(chapterFactorRefusal(at('interior:nowhere', 1), 'spells'), 'seat', 'a region past the world\'s 71');
  setActPlaces(null);
  assert.equal(chapterFactorRefusal(at('interior:mg-dagg', 1.25), 'spells'), 'seat', 'a judge with no reader');
});

test('chapter factor: each band\'s factor at its hall, by the server\'s sheet - Failing, Steady, Thriving past the Bay, Ascendant with the training doctrine; a forged `f` refused with words (mutants: the factor from the page\'s `f`; the region read)', () => {
  setActPlaces(reader);
  setChapterSheet(chapterSheetWire(ANSWER, 1));
  const ok = (room, f, service = 'spells', o = {}) => chapterFactorRefusal(at(room, f), service, o) === null;
  assert.ok(ok('interior:mg-dagg', 1.25), 'Failing');
  assert.ok(ok('interior:fg-dagg', 1, 'training'), 'Steady');
  assert.ok(ok('interior:mg-far', 0.9), 'Thriving, region 64');
  assert.ok(ok('interior:ky-far', 0.8, 'spells', { hall: KYNARETH }), 'Ascendant');
  assert.ok(ok('interior:ky-far', 0.8 * 0.9, 'training', { hall: KYNARETH }), 'Ascendant, and the training doctrine\'s tenth');
  assert.ok(ok('interior:mg-none', 1), 'a hall the sheet does not name is DFU\'s');
  // the same guild in two regions: each region's own band
  assert.ok(!ok('interior:mg-dagg', 0.9), 'Daggerfall\'s Failing price, never the Thriving one past the Bay');
  assert.ok(!ok('interior:mg-far', 1.25), 'and past the Bay, never Daggerfall\'s');
  const forged = chapterFactorRefusal(at('interior:mg-dagg', 0.8), 'spells');
  assert.equal(forged, 'The prices here have changed. Open the window again.');
  for (const f of [undefined, null, '1.25', 0, 2, 0.81]) assert.notEqual(chapterFactorRefusal(at('interior:mg-dagg', f), 'spells'), null, String(f));
  // the hall is the caller's word or the building's; a temple's building reads no chapter of its own (FACTION.TXT's child)
  assert.ok(ok('interior:ky-far', 1, 'spells'), 'the building\'s faction 92 is no chapter: DFU\'s');
  assert.ok(ok('interior:mg-dagg', 1, 'training', { hall: FIGHTERS }), 'the hall the caller names');
  assert.deepEqual([hallFactionOfKey('MagesGuild'), hallFactionOfKey('FightersGuild'), hallFactionOfKey('Kynareth'), hallFactionOfKey('Nope'), hallFactionOfKey(7)], [MAGES, FIGHTERS, KYNARETH, null, null]);
});

test('chapter factor: a patron\'s member pays the Thriving price - checked when the home names the player\'s guild, both prices taken when it names none; a shut hall refused; the Chapters shut price as DFU, a developer\'s alone take DFU\'s too', () => {
  setActPlaces(reader);
  setChapterSheet(chapterSheetWire(ANSWER, 1));
  const why = (room, f, o = {}) => chapterFactorRefusal(at(room, f), 'training', o);
  assert.equal(why('interior:fg-anti', 0.9, { guild: PATRON }), null, 'the patron\'s member, at a Steady hall');
  assert.notEqual(why('interior:fg-anti', 0.9, { guild: OTHER }), null, 'another guild\'s');
  assert.notEqual(why('interior:fg-anti', 0.9, { guild: null }), null, 'no guild');
  assert.equal(why('interior:fg-anti', 1, { guild: null }), null);
  assert.notEqual(why('interior:fg-anti', 1, { guild: PATRON }), null, 'a member pays the better price');
  assert.equal(why('interior:mg-anti', 0.9), null, 'the home named no guild: the patron\'s price stands');
  assert.equal(why('interior:mg-anti', 1.25), null, 'and the band\'s');
  assert.notEqual(why('interior:mg-anti', 0.8), null);
  assert.notEqual(why('interior:mg-dagg', 0.9), null, 'a chapter with no patron: the band\'s alone');
  assert.equal(why('interior:ak-anti', 1), "The hall is shut this Season, by the watch's order.");
  setChapterSheet(chapterSheetWire({ error: 'chapters-closed' }, 2));
  assert.equal(why('interior:mg-dagg', 1), null);
  assert.notEqual(why('interior:mg-dagg', 1.25), null);
  assert.equal(why('interior:ak-anti', 1), null, 'no Season shuts a hall while the Chapters are shut');
  setChapterSheet({ ...chapterSheetWire(ANSWER, 3), closed: true });
  assert.equal(why('interior:mg-dagg', 1), null, 'a shut sheet that still carries rows prices as DFU');
  assert.equal(why('interior:ak-anti', 1), null);
  setChapterSheet(chapterSheetWire({ ...ANSWER, dev: true }, 3));
  assert.equal(why('interior:mg-dagg', 1.25), null);
  assert.equal(why('interior:mg-dagg', 1), null, 'a page the switch keeps out reads no sheet');
  assert.notEqual(why('interior:mg-dagg', 0.9), null);
});

test('chapter factor: the page\'s factor for every hall of the sheet, made by the page\'s own sheet, is the judge\'s', async () => {
  const page = createChapterSheet({ door: { list: async () => ({ ok: true, data: ANSWER }) } });
  page.refresh();
  await new Promise((r) => setTimeout(r, 0));
  setActPlaces(reader);
  setChapterSheet(chapterSheetWire(ANSWER, 1));
  const halls = [['interior:mg-dagg', MAGES], ['interior:fg-dagg', FIGHTERS], ['interior:mg-far', MAGES], ['interior:ky-far', KYNARETH], ['interior:fg-anti', FIGHTERS], ['interior:mg-anti', MAGES], ['interior:mg-none', MAGES]];
  let n = 0;
  for (const [room, hall] of halls) {
    for (const service of ['training', 'spells']) {
      for (const guild of [null, PATRON, OTHER]) {
        const f = chapterHallFactor(page.chapterOf(hall, PLACES[room].regionIndex), service, guild);
        assert.equal(chapterFactorRefusal(at(room, f), service, { hall, guild }), null, `${room} ${service} ${guild}`);
        assert.equal(chapterFactorRefusal(at(room, f), service, { hall }), null, `${room} ${service}, no guild said`);
        n++;
      }
    }
  }
  assert.equal(n, 42);
});

test('chapter sheet in a thread: the main thread\'s post is held; one that is no sheet leaves the last standing (an outage keeps the last revision); a newer revision stands over it; a post this build does not know is let go', () => {
  judgePost('chapters', chapterSheetWire(ANSWER, 4));
  assert.deepEqual(heldChapterSheet(), { rev: 4, closed: false, dev: false, chapters: 7 });
  judgePost('chapters', { rev: 5 });
  judgePost('chapters', { rev: 5, closed: false, rows: [[1, 2]] });
  judgePost('chapters', undefined);
  assert.equal(heldChapterSheet().rev, 4, 'the last revision held');
  judgePost('reading', chapterSheetWire({ chapters: [] }, 9));
  assert.equal(heldChapterSheet().rev, 4);
  judgePost('chapters', chapterSheetWire({ chapters: [] }, 6));
  assert.deepEqual(heldChapterSheet(), { rev: 6, closed: false, dev: false, chapters: 0 });
});

/** A POST of `body` to the judge at `port`, answered as `{ status, json }`. */
function ask(port, body) {
  const text = JSON.stringify(body);
  return new Promise((resolve, reject) => {
    const req = request({ host: '127.0.0.1', port, method: 'POST', path: JUDGE_PATH, headers: { 'content-type': 'application/json', 'content-length': Buffer.byteLength(text), [JUDGE_KEY_HEADER]: KEY } }, (res) => {
      const parts = [];
      res.on('data', (d) => parts.push(d));
      res.on('end', () => resolve({ status: res.statusCode, json: JSON.parse(Buffer.concat(parts).toString('utf8')) }));
    });
    req.setTimeout(8000, () => req.destroy(new Error('no answer')));
    req.on('error', reject);
    req.end(text);
  });
}

test('chapter sheet to every thread: posted before the threads are ready, each thread holds it; a new revision reaches each; a thread started again after a stall holds the last before its first act (mutants: the thread post; the post to a thread started again)', async () => {
  const judge = await createActJudge({ key: KEY, port: 0, workers: 2, worker: STUB, runMs: 300, log: () => {} });
  try {
    judge.post('chapters', chapterSheetWire(ANSWER, 1));
    await judge.ready;
    const both = await Promise.all([ask(judge.port, { k: 'a', wait: 150 }), ask(judge.port, { k: 'b', wait: 150 })]);
    assert.deepEqual(both.map((r) => r.json.set), [{ heard: 'a', sheet: 1 }, { heard: 'b', sheet: 1 }], 'two threads, each the sheet');
    judge.post('chapters', chapterSheetWire(ANSWER, 2));
    const next = await Promise.all([ask(judge.port, { k: 'c', wait: 150 }), ask(judge.port, { k: 'd', wait: 150 })]);
    assert.deepEqual(next.map((r) => r.json.set.sheet), [2, 2]);
    const hung = await Promise.all([ask(judge.port, { k: 'hung', hang: true }), ask(judge.port, { k: 'hung', hang: true })]);
    assert.deepEqual(hung.map((r) => r.status), [500, 500], 'both threads ended and started again');
    const after = await Promise.all([ask(judge.port, { k: 'e', wait: 150 }), ask(judge.port, { k: 'f', wait: 150 })]);
    assert.deepEqual(after.map((r) => r.json.set.sheet), [2, 2], 'the new threads hold the last revision');
  } finally {
    await judge.close();
  }
});

async function keyPair() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }), raw, pkcs8 };
}

test('chapter sheet\'s door law: an ask signed for its audience opens, and is good for five minutes; another audience, another key, a grant\'s signature and a changed body never open it', async () => {
  const k = await keyPair();
  const other = await keyPair();
  const now = 1_800_000_000_000;
  const sealed = await sealGsChapters(k.privateKey, { subtle, nowMs: now, audience: 'beta' });
  const open = (body, sig, o = {}) => openGsChapters(body, sig, 'key' in o ? o.key : k.publicKey, { subtle, nowMs: o.now ?? now, audience: o.audience ?? 'beta' });
  assert.deepEqual(await open(sealed.body, sealed.sig), { ok: true });
  assert.deepEqual(await open(sealed.body, sealed.sig, { now: now + GS_CHAPTERS_AGE_MAX_MS }), { ok: true });
  assert.deepEqual(await open(sealed.body, sealed.sig, { now: now + GS_CHAPTERS_AGE_MAX_MS + 1 }), { error: 'gs-stale' });
  assert.equal(GS_CHAPTERS_AGE_MAX_MS, 300_000);
  assert.deepEqual(await open(sealed.body, sealed.sig, { audience: 'live' }), { error: 'gs-signature' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { key: other.publicKey }), { error: 'gs-signature' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { key: null }), { error: 'gs-closed' });
  const changed = new TextEncoder().encode(JSON.stringify({ v: 'gs-chapters1', at: now + 1 }));
  assert.deepEqual(await open(changed, sealed.sig), { error: 'gs-signature' });
  const grant = { uid: '00000000000000a1', account: 'acct-ann', ci: `r${'a'.repeat(20)}`, room: 'dungeon:m7:s', canon: 'enc:2', g: 0, p: 1, bonus: false, item: null, gold: 10, worth: 10, at: now };
  const g = await sealGsGrants([grant], k.privateKey, { subtle, nowMs: now, audience: 'beta' });
  assert.deepEqual(await open(g.body, g.sig), { error: 'gs-signature' }, 'a grant batch, signed as a grant, opens no ask');
  assert.deepEqual(await open(sealed.body, g.sig), { error: 'gs-signature' }, 'a grant\'s signature opens no ask');
  const signed = Buffer.concat([Buffer.from('gs-chapters1\nbeta\n'), sealed.body]);
  assert.ok(await subtle.verify({ name: 'Ed25519' }, k.publicKey, Buffer.from(sealed.sig, 'base64url'), signed), 'signed over its own first word, the audience, then the body');
  assert.equal(await sealGsChapters(null, { subtle, nowMs: now }), null);
  assert.equal(await sealGsChapters(k.privateKey, { subtle, nowMs: now, audience: 'No Name' }), null);
});

/** The service, with the game server's public half, its regions' chapters confirmed and their Strengths set. */
async function standSheet(open = 'on') {
  const k = await keyPair();
  const s = await standService({ GS_GRANT_PUBLIC_KEY: k.raw, CHAPTERS_OPEN: open });
  const raw = s.env.DB._raw;
  const nowS = Math.floor(Date.now() / 1000);
  raw.prepare('INSERT INTO npc_chapter_weeks (week, active, target, chapters, at) VALUES (?, 0, 60, 0, 0)').run(meritWeekOf(nowS) - 1);
  confirmChapters(raw, [DAGGERFALL], [MAGES, FIGHTERS]);
  confirmChapters(raw, [PAST_BAY], [MAGES]);
  raw.prepare('INSERT INTO npc_chapters (faction, region, strength, week, merit, at) VALUES (?, ?, 10, 0, 0, 0), (?, ?, 75, 0, 0, 0)').run(MAGES, DAGGERFALL, MAGES, PAST_BAY);
  const fetch = (url, init) => worker.fetch(new Request(url, init), s.env);
  return { ...s, k, fetch };
}

test('chapter sheet\'s door on the service: the game server\'s signed ask reads the sheet a page reads, past the Bay too; shut, it is answered closed; a developer\'s alone, marked; a stranger\'s ask, a stale one and a service with no key refused', async () => {
  assert.ok(ROUTES.has(GS_CHAPTERS_PATH));
  const s = await standSheet();
  const who = await s.registered('Pagereader');
  const page = await s.call('/v1/chapters/list', {}, who.secret);
  assert.equal(page.status, 200);
  const asked = async (o = {}) => {
    const sealed = await sealGsChapters(o.key ?? s.k.privateKey, { subtle, nowMs: o.now ?? Date.now(), audience: 'live' });
    const res = await s.fetch(`https://accounts.invalid${GS_CHAPTERS_PATH}`, { method: 'POST', headers: { [GS_CHAPTERS_SIG_HEADER]: o.sig ?? sealed.sig }, body: sealed.body });
    return { status: res.status, body: await res.json() };
  };
  const door = await asked();
  assert.equal(door.status, 200);
  assert.deepEqual(door.body, page.body, 'the page\'s own sheet');
  assert.deepEqual(door.body.chapters.map((c) => [c.f, c.region, c.band]), [[MAGES, DAGGERFALL, 'failing'], [FIGHTERS, DAGGERFALL, 'steady'], [MAGES, PAST_BAY, 'thriving']]);
  const stranger = await keyPair();
  assert.deepEqual(await asked({ key: stranger.privateKey }), { status: 401, body: { error: 'gs-signature' } });
  assert.deepEqual(await asked({ now: Date.now() - GS_CHAPTERS_AGE_MAX_MS - 1000 }), { status: 409, body: { error: 'gs-stale' } });
  const get = await s.fetch(`https://accounts.invalid${GS_CHAPTERS_PATH}`, { method: 'GET' });
  assert.equal(get.status, 405);
  const shut = await standSheet('off');
  const closed = await shut.fetch(`https://accounts.invalid${GS_CHAPTERS_PATH}`, await (async () => {
    const sealed = await sealGsChapters(shut.k.privateKey, { subtle, nowMs: Date.now() });
    return { method: 'POST', headers: { [GS_CHAPTERS_SIG_HEADER]: sealed.sig }, body: sealed.body };
  })());
  assert.deepEqual([closed.status, await closed.json()], [403, { error: 'chapters-closed' }]);
  const dev = await standSheet('dev');
  const pulled = [];
  const pull = createChapterPull({ url: 'https://accounts.invalid', key: dev.k.privateKey, post: (w) => pulled.push(w), fetch: dev.fetch, start: false, log: () => {} });
  assert.equal(await pull.pull(), true);
  assert.equal(pulled[0].dev, true, 'a developer\'s alone: the judge takes DFU\'s price too');
  const none = await standService({ CHAPTERS_OPEN: 'on' });
  const sealed = await sealGsChapters(s.k.privateKey, { subtle, nowMs: Date.now() });
  const res = await worker.fetch(new Request(`https://accounts.invalid${GS_CHAPTERS_PATH}`, { method: 'POST', headers: { [GS_CHAPTERS_SIG_HEADER]: sealed.sig }, body: sealed.body }), none.env);
  assert.deepEqual([res.status, await res.json()], [503, { error: 'gs-closed' }]);
});

test('chapter sheet\'s read: at start and on its own timer, numbered; a read that fails keeps the last and says so once; the Chapters shut read as closed; asked again sooner until a first read lands; off with no grant key (mutants: the read\'s post)', async () => {
  const s = await standSheet();
  const posted = [];
  const lines = [];
  let fail = false;
  const fetch = async (url, init) => {
    if (fail) throw new Error('connection refused');
    return s.fetch(url, init);
  };
  const pull = createChapterPull({ url: 'https://accounts.invalid', key: s.k.privateKey, post: (w) => posted.push(w), fetch, start: false, log: (l) => lines.push(l) });
  assert.equal(await pull.pull(), true);
  assert.deepEqual(posted.map((w) => [w.rev, w.closed, w.rows.length]), [[1, false, 3]]);
  assert.deepEqual(posted[0].rows.find((r) => r[1] === PAST_BAY), [MAGES, PAST_BAY, 75, null, null, false], 'past the Bay');
  fail = true;
  assert.equal(await pull.pull(), false);
  assert.equal(await pull.pull(), false);
  assert.equal(posted.length, 1, 'nothing posted: the threads keep revision 1');
  assert.deepEqual(lines, ['chapter sheet: the account service gave none (Error); the judge keeps revision 1']);
  assert.deepEqual(pull.stats(), { rev: 1, failed: 2 });
  fail = false;
  assert.equal(await pull.pull(), true);
  assert.equal(posted[1].rev, 2);
  // a game server started while the service is away asks again soon, then on the slow beat once a read landed
  assert.deepEqual([CHAPTER_PULL_MS, CHAPTER_RETRY_MS], [300_000, 30_000]);
  const asks = [];
  let away = true;
  const timed = createChapterPull({
    url: 'https://accounts.invalid', key: s.k.privateKey, post: () => {}, log: () => {}, retryMs: 20, pullMs: 60_000,
    fetch: async (url, init) => {
      asks.push(Date.now());
      if (away) return new Response(JSON.stringify({ error: 'busy' }), { status: 503 });
      return s.fetch(url, init);
    },
  });
  try {
    await new Promise((r) => setTimeout(r, 70));
    away = false;
    await new Promise((r) => setTimeout(r, 120));
    const n = asks.length;
    assert.ok(n >= 3, `asked again soon while none landed (${n})`);
    await new Promise((r) => setTimeout(r, 80));
    assert.equal(asks.length, n, 'then on the slow beat');
    assert.equal(timed.stats().rev, 1);
  } finally {
    timed.close();
  }
  const offLines = [];
  assert.equal(await chapterPullFromEnv({}, { url: 'https://accounts.invalid', post: () => {}, log: (l) => offLines.push(l) }), null);
  assert.equal(await chapterPullFromEnv({ GS_GRANT_KEY: 'not a key' }, { url: 'https://accounts.invalid', post: () => {}, log: (l) => offLines.push(l) }), null);
  assert.deepEqual(offLines, Array(2).fill('chapter sheet: off (no GS_GRANT_KEY): the judge holds no sheet, and priced acts are asked again'));
});

test('chapter sheet from the environment: the judge with the service\'s address reads the sheet at its start, signed with GS_GRANT_KEY, its threads still judging; closed, it reads no more', async () => {
  const k = await keyPair();
  const asks = [];
  /** The asks for the sheet: the judge reads its gathering tables at its start too, on their own path. */
  const chapterAsks = () => asks.filter(([path]) => path === GS_CHAPTERS_PATH);
  const service = createServer((req, res) => {
    const parts = [];
    req.on('data', (d) => parts.push(d));
    req.on('end', async () => {
      const opened = await openGsChapters(new Uint8Array(Buffer.concat(parts)), req.headers[GS_CHAPTERS_SIG_HEADER], k.publicKey, { subtle, nowMs: Date.now() });
      asks.push([req.url, opened.ok === true]);
      res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify(ANSWER));
    });
  });
  await new Promise((r) => service.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${service.address().port}`;
  const judge = await judgeFromEnv({ GS_JUDGE_KEY: KEY, GS_JUDGE_PORT: '0', GS_JUDGE_WORKERS: '1', GS_GRANT_KEY: k.pkcs8 }, { url, log: () => {} });
  try {
    await judge.ready;
    for (let i = 0; i < 50 && !chapterAsks().length; i++) await new Promise((r) => setTimeout(r, 20));
    assert.deepEqual(chapterAsks(), [[GS_CHAPTERS_PATH, true]]);
    const boot = await ask(judge.port, { id: 'c1', k: BOOT_KIND, save: {} });
    assert.equal(boot.status, 400, 'a thread that holds the sheet still judges: an empty save refused as one');
    assert.equal(boot.json.why, 'save');
  } finally {
    await judge.close();
    service.close();
  }
  assert.equal(chapterAsks().length, 1);
});
