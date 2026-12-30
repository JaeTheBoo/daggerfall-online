// The page's half of a realm character's home (src/systems/realmHome.js), over a fake home socket: the boot's hello,
// the checkpoints in parts and their answers, the device's copy of what the home has not answered, the commit's word,
// the drops and the hello again, the lent lease, the realm acts and the server's fields, the leave and the page's switch
// (src/scenes/realmHomeHost.js), and the held waits the home tells.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { framesOf, partsReader, HOME_CLOSE, HOME_PART_CHARS, HOME_LEND_MS, CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import {
  readUnsent, keepUnsent, packUnsent, claimUnsent, ownsUnsent, REALM_UNSENT_GRACE_MS, REALM_UNSENT_PACK_OVER, REALM_HELD_FIELD, realmSaveWithHeld, readStranded,
  realmStrandedText, realmRefusalText, createRealmSession as tabSession, sweepUnsent, REALM_RESTORED_TEXT,
  REALM_BOOT_SLOW_MS, realmBootBusyText,
} from '../../src/systems/realmSaves.js';
import {
  openHomeBoot, homeToken, homeBootSave, stampedText, stampIn, homeWord, claimsOf, newMark, mintHomeTokenInLine,
  HOME_STAMP_FIELD, HOME_ANSWER_MS, HOME_AGAIN_MS, HOME_AGAIN_MAX_MS, HOME_LINE_WAIT_MAX_MS, ACT_ANSWER_MS,
  ACT_WAIT_MAX_MS, ACT_RETRIES, ACT_RETRY_MS,
} from '../../src/systems/realmHome.js';
import { ACT_FRAME_MAX, ACTS_PER_MINUTE } from '../../src/net/realm/actKinds.js';
import { doAct, actSettle, actWaiting, setActHome } from '../../src/systems/realmActs.js';
import { SPEC_RESET_GOLD } from '../../src/systems/arcanePaths.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { SKILL_NAMES } from '../../src/systems/skills.js';
import { MINT_LINE_WAIT_MIN_MS, MINT_LINE_WAIT_MAX_MS, _resetBusyForTests } from '../../src/net/accountClient.js';
import { BOOT_HOLD_MAX_MS } from '../../src/ui/loadingScreen.js';
import { rollDoorLent } from '../../src/net/npcRollTracker.js';
import {
  charHomeOn, openRealmBoot, createRealmSession, createRollTracker, homeLineText, bootWords, CHAR_HOME_PARAM, reloadThroughHome, realmRestoredText,
} from '../../src/scenes/realmHomeHost.js';
import { armUnloadGuard, unloadGuardArmed, unloadGuardWouldAsk, resetUnloadGuard } from '../../src/systems/unloadGuard.js';
import { tellHeldWaits, heldWaitMs } from '../../src/systems/heldWaits.js';
import { setPracticeHome, setPracticeRoom } from '../../src/systems/practiceDoor.js';
import { REALM_HOSTS } from '../../src/net/realmHosts.js';

const ID = `r${'a'.repeat(20)}`;
const MARK = '0123456789abcdef';
const OTHER = 'fedcba9876543210';
const RELAY = `wss://${REALM_HOSTS.beta.relay}`;   // the page joins only a realm's own relay (net/realmHosts.js)
const b64url = (/** @type {string} */ s) => Buffer.from(s).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const tokOf = (/** @type {any} */ claims) => `v1.${b64url(JSON.stringify(claims))}.sig`;
const saveOf = (/** @type {any} */ o = {}) => JSON.stringify({ name: 'Ada', level: 2, goldPieces: 10, ...o });
const flush = async (n = 12) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
/** A promise's answer, or 'pending' while it has not settled a few turns on: a test then fails where it would hang. */
const settled = (/** @type {Promise<any>} */ p) => Promise.race([p, flush(48).then(() => 'pending')]);

function memStore() {
  const m = new Map();
  return {
    getItem: (/** @type {string} */ k) => (m.has(k) ? m.get(k) : null),
    setItem: (/** @type {string} */ k, /** @type {string} */ v) => { m.set(k, String(v)); },
    removeItem: (/** @type {string} */ k) => { m.delete(k); },
    key: (/** @type {number} */ i) => [...m.keys()][i] ?? null,
    get length() { return m.size; },
  };
}

/** A clock the test turns: `later` as the module takes it, `run(ms)` firing what falls due, `set()` the waits set so
 *  far. Before it stops, it lets a fetch under way set its next timer, so a chain of waits in line runs in one turn. */
function clock() {
  let t = 0;
  let set = 0;
  /** @type {Array<{ at: number, fn: () => void }>} */
  const due = [];
  const later = (/** @type {() => void} */ fn, /** @type {number} */ ms) => {
    set++;
    const e = { at: t + ms, fn };
    due.push(e);
    return () => { const i = due.indexOf(e); if (i >= 0) due.splice(i, 1); };
  };
  const next = () => due.sort((a, b) => a.at - b.at)[0];
  const run = async (/** @type {number} */ ms) => {
    const end = t + ms;
    for (;;) {
      let e = next();
      if (!e || e.at > end) { await flush(48); e = next(); }
      if (!e || e.at > end) break;
      due.shift();
      t = Math.max(t, e.at);
      e.fn();
      await flush();
    }
    t = end;
    await flush();
  };
  return { later, run, now: () => t, set: () => set };
}

/** A home on a fake relay. Each socket the page opens answers as the home does, a turn later; `hold` names the frames
 *  it leaves unanswered, `refuse` the word it answers a checkpoint with. */
function fakeHome({ text = saveOf(), seq = 3, lease = 'L1', door = /** @type {string | null} */ (null), svc = /** @type {number | null} */ (null) } = {}) {
  const home = {
    text, seq, lease, door,
    /** the sequence of the service's last move on the record, as the home's ready names it */ svc,
    /** @type {any[]} */ sockets: [],
    /** @type {any[]} */ got: [],
    /** @type {Set<string>} */ hold: new Set(),
    /** @type {string | null} */ refuse: null,
    /** @type {string[]} words a checkpoint is answered with, each once */ refuseOnce: [],
    /** @type {string | null} */ refuseLend: null,
    /** @type {string[]} words a hello is closed 1013 with, each once: try again later */ again: [],
    /** @type {string | null} the word every hello is refused with (4400) */ refuseHello: null,
    /** sockets opened while this is set stay opening until the test calls their `onopen` */ holdOpen: false,
    /** @type {number | null} the lend the home has out */ lent: null,
    /** @type {string[]} */ kept: [],
    /** @type {(f: any) => any} the judge's answer to an act, as the home hands it on in its `did` */
    judge: (/** @type {any} */ _f) => ({ ok: true, set: {} }),
    /** @type {Record<string, unknown> | null} the server's fields a checkpoint's answer tells the page */ ckSet: null,
    /** @type {Record<string, number> | null} the held waits its ready and each checkpoint's answer tell */ w: null,
    /** the last change the save its ready hands over holds */ tn: 0,
    /** @type {any} the last act the home kept, said again to a `last` with its mark and number */ lastDid: null,
    /** @type {Set<number>} acts held at the judge (`hold` has 'do'): a `last` for one says nothing */ judging: new Set(),
    last: () => home.sockets.at(-1),
    /** @type {any} */ WS: null,
  };
  class WS {
    constructor(/** @type {string} */ url) {
      this.url = url;
      this.reader = partsReader(REALM_TEXT_MAX_BYTES);
      /** @type {any} */ this.closed = null;
      /** @type {any[]} */ this.sent = [];
      /** @type {any} */ this.onopen = null;
      /** @type {any} */ this.onmessage = null;
      /** @type {any} */ this.onclose = null;
      /** @type {any} */ this.onerror = null;
      home.sockets.push(this);
      if (!home.holdOpen) setImmediate(() => this.onopen?.());
    }
    send(/** @type {string} */ raw) {
      const f = JSON.parse(raw);
      this.sent.push(f);
      home.got.push(f);
      if (f.t === 'do' && home.hold.has('do')) home.judging.add(f.n);
      if (!home.hold.has(f.t)) setImmediate(() => answer(this, f));
    }
    close(code = 1000, reason = '') {
      if (this.closed) return;
      this.closed = { code, reason };
      setImmediate(() => this.onclose?.({ code, reason }));
    }
    say(/** @type {any} */ f) { if (!this.closed) this.onmessage?.({ data: JSON.stringify(f) }); }
    drop(code = 1006, reason = '') {
      if (this.closed) return;
      this.closed = { code, reason };
      this.onclose?.({ code, reason });
    }
  }
  const answer = (/** @type {WS} */ ws, /** @type {any} */ f) => {
    if (ws.closed) return;
    if (f.t === 'hello') {
      // no hello while the lease is lent: the act may not have landed
      if (home.lent != null) { ws.say({ t: 'no', why: 'lent' }); ws.close(1013, 'lent'); return; }
      const again = home.again.shift();
      if (again) { ws.say({ t: 'no', why: again }); ws.close(1013, again); return; }
      if (home.refuseHello) { ws.say({ t: 'no', why: home.refuseHello }); ws.close(HOME_CLOSE.refused, home.refuseHello); return; }
      for (const p of framesOf({ t: 'ready', seq: home.seq, summary: null, ...(home.svc != null ? { svc: home.svc } : {}), ...(home.door ? { door: home.door } : {}), ...(home.w ? { w: home.w } : {}), ...(home.tn ? { tn: home.tn } : {}) }, home.text)) ws.say(p);
    }
    else if (f.t === 'ck') {
      const t = ws.reader.take(f);
      if (t == null) return;
      const once = home.refuseOnce.shift();
      if (once || home.refuse) { ws.say({ t: 'no', why: once ?? home.refuse, n: f.n }); return; }
      home.text = t;
      home.kept.push(t);
      ws.say({ t: 'ckd', n: f.n, ...(home.ckSet ? { set: home.ckSet } : {}), ...(home.w ? { w: home.w } : {}) });
    } else if (f.t === 'do') {
      // a judged act's gold goes as a numbered change, as the home numbers it
      const j = home.judge(f);
      const own = j.ok && j.own && !Number.isSafeInteger(j.own.n) ? { own: { n: ++home.tn, ...j.own } } : {};
      const did = { t: 'did', n: f.n, ...(f.m ? { m: f.m } : {}), ...j, ...own };
      if (did.ok && f.m) home.lastDid = did;
      ws.say(did);
    } else if (f.t === 'last') {
      // as the home answers: the act's did again, nothing while its judge holds it, else that it was not kept
      if (home.lastDid && home.lastDid.m === f.m && home.lastDid.n === f.n) ws.say(home.lastDid);
      else if (!home.judging.has(f.n)) ws.say({ t: 'did', n: f.n, m: f.m, ok: false, why: 'unkept' });
    }
    else if (f.t === 'lend') {
      if (home.refuseLend) ws.say({ t: 'no', why: home.refuseLend, n: f.n });
      else { home.lent = f.n; ws.say({ t: 'lent', n: f.n, lease: home.lease, seq: home.seq }); }
    } else if (f.t === 'acted') {
      if (home.lent !== f.n) { ws.say({ t: 'no', why: 'lend', n: f.n }); return; }
      home.lent = null;
      if (f.seq > home.seq) home.seq = f.seq;
      ws.say({ t: 'back', n: f.n, seq: home.seq });
    } else if (f.t === 'bye') { ws.say({ t: 'bye' }); ws.close(1000, 'left'); }
  };
  home.WS = WS;
  return home;
}

/** The account service as the page reaches it: the token's mint, and the realm's acts it records. A tab's save
 *  lands, or is refused with `put`; `puts` answers the next ones first, each once. A join names `bytes` when set. */
function fakeAccount({ rc = 1, ri = true, join = /** @type {string | null} */ (null) } = {}) {
  const acct = {
    rc,
    ri,
    join,
    /** @type {string | null} */ put: null,
    /** @type {Array<{ status: number, body: any }>} */ puts: [],
    /** @type {number | null} */ bytes: null,
    joinSeq: 3,
    /** @type {Array<{ path: string, body: any }>} */ asked: [],
    /** @param {string} url @param {any} init */
    fetch: async (url, init) => {
      const path = new URL(url).pathname;
      const body = init?.body ? JSON.parse(init.body) : null;
      acct.asked.push({ path, body });
      const json = (/** @type {any} */ o, status = 200) => new Response(JSON.stringify(o), { status, headers: { 'content-type': 'application/json' } });
      if (path === '/v1/auth/token') {
        const c = acct.rc === 1 ? { rc: 1, ci: body?.character } : body?.home === true && acct.ri ? { rc: 0, ri: body?.character } : { rc: 0 };
        return json({ token: tokOf(c), name: 'Ada', kind: 'guest' });
      }
      if (init?.method === 'PUT' && path === `/v1/realm/${ID}/data`) {
        const once = acct.puts.shift();
        if (once) return json(once.body, once.status);
        return acct.put ? json({ error: acct.put }, 409) : json({ seq: Number(init.headers['x-realm-seq']) });
      }
      if (path === '/v1/realm/join' && acct.join) return json({ error: acct.join }, 409);
      if (path === '/v1/realm/join') { acct.rc = 1; return json({ id: body.id, lease: 'J1', seq: acct.joinSeq, gzip: true, origin: 'device', ...(acct.bytes ? { bytes: acct.bytes } : {}) }); }
      if (path === '/v1/realm/die') return json({ ok: true });
      if (path === '/v1/realm/raise') return json({ held: false });
      if (path === '/v1/realm/wed') return json({ wed: false });
      return json({ error: 'not-found' }, 404);
    },
  };
  return acct;
}
const ioOf = (/** @type {any} */ acct, storage = memStore()) => ({ fetch: acct.fetch, base: 'https://acct.test', secret: 'sekrit', storage, player: 'p1' });
const mintOk = async (/** @type {any} */ _io, /** @type {string} */ id) => ({ ok: true, data: { token: tokOf({ rc: 1, ci: id }) } });

/** A boot through the fake home, and its session. */
async function booted({ home = fakeHome(), acct = fakeAccount(), storage = memStore(), lost = /** @type {string[]} */ ([]), o = {} } = {}) {
  const clk = clock();
  const io = ioOf(acct, storage);
  const boot = await openHomeBoot({ io, id: ID, relay: RELAY, WS: home.WS, later: clk.later, mint: mintOk, mark: MARK });
  assert.equal(boot.ok, true, JSON.stringify(boot));
  const s = boot.home({ onLost: (/** @type {string} */ w) => lost.push(w), hidden: () => false, watchHidden: () => {}, now: clk.now, rand: () => 0.5, ...o });
  return { home, acct, storage, io, clk, boot, s, lost };
}

test('a stamp rides last in the save, and is read back off its end or out of the parsed save', () => {
  assert.equal(stampedText('{"a":1}', MARK, 3), `{"a":1,"${HOME_STAMP_FIELD}":"${MARK}.3"}`);
  assert.equal(stampedText('{}', MARK, 1), `{"${HOME_STAMP_FIELD}":"${MARK}.1"}`);
  assert.equal(stampedText('not json', MARK, 1), 'not json');
  assert.deepEqual(stampIn(stampedText(saveOf(), MARK, 7)), { mark: MARK, n: 7 });
  assert.deepEqual(stampIn(JSON.stringify({ [HOME_STAMP_FIELD]: `${OTHER}.2`, b: 1 })), { mark: OTHER, n: 2 });
  assert.equal(stampIn(saveOf()), null);
  assert.equal(stampIn(JSON.stringify({ [HOME_STAMP_FIELD]: 'nope' })), null);
  assert.match(newMark(), /^[0-9a-f]{16}$/);
});

test("the home's words are the realm door's", () => {
  assert.equal(homeWord('stale'), 'lease');
  assert.equal(homeWord('replaced'), 'lease');
  assert.equal(homeWord('moved'), 'seq');
  assert.equal(homeWord('try-again'), 'offline');
  assert.equal(homeWord('busy'), 'offline');
  assert.equal(homeWord('leaving'), 'offline');
  assert.equal(homeWord('dead'), 'dead');
  assert.equal(homeWord(null), 'server');
  assert.deepEqual(claimsOf(tokOf({ rc: 1, ci: ID })), { rc: 1, ci: ID });
  assert.equal(claimsOf('junk'), null);
});

test("a home's token names the character in play, or names it at rest while no lease stands", async () => {
  const minted = (/** @type {any} */ claims) => async () => ({ ok: true, data: { token: tokOf(claims) } });
  const other = `r${'b'.repeat(20)}`;
  assert.equal((await homeToken({}, ID, { mint: minted({ rc: 1, ci: ID }) })).ok, true);
  assert.equal((await homeToken({}, ID, { mint: minted({ rc: 0, ri: ID }) })).ok, true);
  assert.deepEqual(await homeToken({}, ID, { mint: minted({ rc: 1, ri: ID }) }), { ok: false, error: 'token' }, 'at rest only beside rc 0');
  assert.deepEqual(await homeToken({}, ID, { mint: minted({ ri: ID }) }), { ok: false, error: 'token' });
  assert.deepEqual(await homeToken({}, ID, { mint: minted({ rc: 0 }) }), { ok: false, error: 'token' });
  assert.deepEqual(await homeToken({}, ID, { mint: minted({ rc: 1, ci: other }) }), { ok: false, error: 'token' });
  assert.deepEqual(await homeToken({}, ID, { mint: minted({ rc: 0, ri: other }) }), { ok: false, error: 'token' });
  assert.deepEqual(await homeToken({}, ID, { mint: async () => ({ ok: false, error: 'banned' }) }), { ok: false, error: 'banned' });
  const acct = fakeAccount();
  await homeToken(ioOf(acct), ID);
  assert.deepEqual(acct.asked, [{ path: '/v1/auth/token', body: { character: ID, home: true } }]);
});

test("the boot says hello with the token and plays the save the home hands over, in parts", async () => {
  const big = saveOf({ notes: 'x'.repeat(HOME_PART_CHARS + 1000), [REALM_HELD_FIELD]: [] });
  const home = fakeHome({ text: stampedText(big, OTHER, 4), seq: 9 });
  const { boot } = await booted({ home });
  const ws = home.last();
  assert.equal(ws.url, `${RELAY}${CHAR_HOME_PREFIX}${ID}`);
  assert.equal(ws.sent[0].t, 'hello');
  assert.deepEqual(claimsOf(ws.sent[0].tok), { rc: 1, ci: ID });
  assert.equal(boot.seq, 9);
  assert.equal(boot.lease, `home.${MARK}`, "no lease rides the page: this names the home's boot");
  assert.equal(boot.snap.name, 'Ada');
  assert.equal(boot.snap.characterId, ID);
  assert.equal(boot.snap.notes.length, HOME_PART_CHARS + 1000);
  assert.ok(!(HOME_STAMP_FIELD in boot.snap), 'the stamp is not the world\'s');
  assert.ok(!(REALM_HELD_FIELD in boot.snap));
  assert.deepEqual(boot.held, []);
});

test('a boot the home refuses says why: a token, another tab, no answer', async () => {
  const io = ioOf(fakeAccount());
  const refusing = (/** @type {(ws: any) => void} */ how) => {
    const home = fakeHome();
    home.hold.add('hello');
    const WS = class extends home.WS { constructor(/** @type {string} */ u) { super(u); setImmediate(() => setImmediate(() => how(this))); } };
    return WS;
  };
  const token = await openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: refusing((ws) => { ws.say({ t: 'no', why: 'token' }); ws.drop(HOME_CLOSE.refused); }) });
  assert.deepEqual(token, { ok: false, error: 'token' });
  const dead = await openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: refusing((ws) => ws.drop(HOME_CLOSE.refused, 'dead')) });
  assert.deepEqual(dead, { ok: false, error: 'dead' });
  const tab = await openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: refusing((ws) => ws.drop(HOME_CLOSE.replaced)) });
  assert.deepEqual(tab, { ok: false, error: 'lease' });
  const clk = clock();
  const home = fakeHome();
  home.hold.add('hello');
  const late = openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: home.WS, later: clk.later });
  await flush();
  await clk.run(HOME_ANSWER_MS);
  assert.deepEqual(await late, { ok: false, error: 'offline' });
  const junk = fakeHome({ text: 'not a save' });
  assert.deepEqual(await openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: junk.WS }), { ok: false, error: 'no-data' });
  assert.deepEqual(await openHomeBoot({ io, id: 'bad', relay: RELAY, mint: mintOk, WS: junk.WS }), { ok: false, error: 'no-realm-character' });
  assert.deepEqual(await openHomeBoot({ io, id: ID, relay: null, mint: mintOk, WS: junk.WS }), { ok: false, error: 'offline' });
});

test("the boot plays the device's copy only when it is newer than what the home holds", async () => {
  const storage = memStore();
  const home = stampedText(saveOf({ goldPieces: 2 }), MARK, 3);
  keepUnsent(storage, ID, 5, stampedText(saveOf({ goldPieces: 4 }), MARK, 4), { lease: MARK });
  const ahead = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(ahead.restored, true);
  assert.equal(ahead.snap.goldPieces, 4);
  keepUnsent(storage, ID, 5, stampedText(saveOf({ goldPieces: 3 }), MARK, 3), { lease: MARK });
  const held = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(held.snap.goldPieces, 2);
  assert.equal(readUnsent(storage, ID), null, 'a copy the home holds already is forgotten');
  keepUnsent(storage, ID, 5, saveOf({ goldPieces: 6 }), { lease: 'L0' });
  const plain = await homeBootSave({ storage, id: ID, seq: 5, text: saveOf({ goldPieces: 2 }) });
  assert.equal(plain.restored, true, 'a home save never stamped: the copy plays while the record is where it left it');
  assert.equal(plain.snap.goldPieces, 6);
  keepUnsent(storage, ID, 5, stampedText(saveOf({ goldPieces: 9 }), MARK, 8), { lease: MARK });
  const another = await homeBootSave({ storage, id: ID, seq: 5, text: stampedText(saveOf({ goldPieces: 2 }), OTHER, 1) });
  assert.notEqual(another.restored, true, "another page's save on the home: this copy is behind it");
  assert.equal(another.snap.goldPieces, 2);
});

test('a checkpoint goes to the home in parts, stamped, and is answered once the home keeps it', async () => {
  /** @type {Promise<any> | null} */
  let packing = null;
  const { home, s, storage, clk } = await booted({ o: { pack: (/** @type {string} */ t) => (packing = packUnsent(t)) } });
  home.hold.add('ck');
  const big = saveOf({ notes: 'y'.repeat(HOME_PART_CHARS * 2) });
  const p = s.checkpoint(big);
  await flush();
  assert.equal(s.busy, true);
  const parts = home.got.filter((f) => f.t === 'ck');
  assert.equal(parts.length, 3);
  assert.deepEqual(parts.map((f) => [f.n, f.i, f.of]), [[1, 0, 3], [1, 1, 3], [1, 2, 3]]);
  await clk.run(REALM_UNSENT_GRACE_MS);
  await packing;
  await flush();
  assert.ok(readUnsent(storage, ID)?.packed, 'the device keeps what the home has not answered, packed');
  home.hold.delete('ck');
  for (const f of parts) home.last().send(JSON.stringify(f));
  home.got.length = 0;
  const r = await p;
  assert.deepEqual(r, { ok: true, seq: 3 });
  assert.deepEqual(stampIn(home.text), { mark: MARK, n: 1 });
  assert.equal(readUnsent(storage, ID), null, 'kept by the home: the copy goes');
  assert.equal(s.busy, false);
  assert.equal(s.lease, `home.${MARK}`);
});

test("a checkpoint the home never answers waits on the device and goes with the next", async () => {
  const { home, s, storage, clk } = await booted();
  home.hold.add('ck');
  const p = s.checkpoint(saveOf({ level: 3 }));
  await flush();
  await clk.run(HOME_ANSWER_MS);
  assert.deepEqual(await p, { ok: false, error: 'offline' });
  assert.ok(s.missedSince != null);
  assert.ok(readUnsent(storage, ID));
  assert.equal(s.waiting, true);
  home.hold.delete('ck');
  const r = await s.checkpoint(saveOf({ level: 4 }));
  assert.equal(r.ok, true);
  assert.equal(JSON.parse(home.text).level, 4);
  assert.equal(s.missedSince, null);
  assert.equal(readUnsent(storage, ID), null);
});

test("a checkpoint the home holds back is 'held'; one it says is stale ends the session", async () => {
  const { home, s, lost } = await booted();
  home.refuse = 'held';
  assert.deepEqual(await s.checkpoint(saveOf()), { ok: false, error: 'held' });
  home.refuse = 'stale';
  assert.deepEqual(await s.checkpoint(saveOf()), { ok: false, error: 'lease' });
  assert.deepEqual(lost, ['lease']);
  assert.equal(s.lost, 'lease');
  assert.equal(s.lease, null);
  await flush();
  assert.ok(home.last().closed, 'a lost session closes its socket');
  assert.deepEqual(await s.checkpoint(saveOf()), { ok: false, error: 'lease' });
});

test("the commit's word feeds the trade hold and the locked pieces; a stuck commit is missed until the next", async () => {
  const { home, s } = await booted();
  /** @type {any[]} */
  const holds = [];
  /** @type {string[][]} */
  const locked = [];
  s.onTradeHeld = (/** @type {any} */ prev, /** @type {any} */ now, /** @type {any} */ why) => holds.push([prev, now, why]);
  s.onPiecesLocked = (/** @type {string[]} */ keys) => locked.push(keys);
  const key = 'a1b2c3d4e5f60718';
  home.last().say({ t: 'saved', seq: 5, held: 'law', why: { code: 'piece', t: 2 }, locked: [key, 'bad'] });
  assert.equal(s.seq, 5);
  assert.equal(s.tradeHeld, 'law');
  assert.deepEqual(s.tradeHeldWhy, { code: 'piece', t: 2 });
  assert.deepEqual(holds, [[null, 'law', { code: 'piece', t: 2 }]]);
  assert.deepEqual(s.lockedKeys, [key]);
  assert.deepEqual(locked, [[key]]);
  home.last().say({ t: 'no', why: 'no-room' });
  assert.ok(s.missedSince != null, "a commit the vault would not take: the realm holds nothing newer");
  home.last().say({ t: 'no', why: 'frame' });
  home.last().say({ t: 'saved', seq: 6, held: null, locked: [] });
  assert.equal(s.missedSince, null);
  assert.equal(s.tradeHeld, null);
});

test('the home that ends the session says why: lost, another tab, a refusal', async () => {
  for (const [how, want] of /** @type {Array<[(ws: any) => void, string]>} */ ([
    [(ws) => { ws.say({ t: 'lost', why: 'stale' }); }, 'lease'],
    [(ws) => { ws.say({ t: 'lost', why: 'dead' }); ws.drop(HOME_CLOSE.lost); }, 'dead'],
    [(ws) => ws.drop(HOME_CLOSE.lost), 'lease'],
    [(ws) => ws.drop(HOME_CLOSE.replaced), 'lease'],
    [(ws) => { ws.say({ t: 'no', why: 'banned' }); ws.drop(HOME_CLOSE.refused); }, 'banned'],
  ])) {
    const { home, s, lost } = await booted();
    how(home.last());
    await flush();
    assert.deepEqual(lost, [want]);
    assert.equal(s.lost, want);
    assert.equal(home.sockets.length, 1, 'no hello again');
  }
});

test('a socket that drops is said hello on again, and the checkpoints go on through the new one', async () => {
  const { home, s, clk, lost } = await booted();
  assert.equal((await s.checkpoint(saveOf({ level: 3 }))).ok, true);
  home.last().drop(1006);
  const p = s.checkpoint(saveOf({ level: 4 }));
  assert.deepEqual(await p, { ok: false, error: 'offline' });
  await clk.run(HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 2);
  assert.equal(home.last().sent[0].t, 'hello');
  await flush();
  assert.equal(JSON.parse(home.text).level, 4, "what waited goes once the home is back");
  assert.equal((await s.checkpoint(saveOf({ level: 5 }))).ok, true);
  assert.equal(home.last().sent.filter((f) => f.t === 'ck').at(-1).n, 3);
  assert.deepEqual(lost, []);
});

test("a hello again that finds another page's save, or a record moved under an unstamped home, ends the session", async () => {
  {
    const { home, s, clk, lost } = await booted();
    assert.equal((await s.checkpoint(saveOf())).ok, true);
    home.last().drop(1006);
    home.text = stampedText(saveOf({ level: 9 }), OTHER, 1);
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(lost, ['seq']);
    assert.equal(home.last().closed?.reason, 'moved');
  }
  {
    const { home, clk, lost } = await booted();
    home.last().drop(1006);
    home.seq = 8;
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(lost, ['seq']);
  }
  {
    const { home, clk, lost, s } = await booted();
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(lost, [], 'the same unstamped save at the same sequence is the one this page left');
    assert.equal(s.lost, null);
  }
});

test("a record the home's judge could not boot ends the session, at the boot or at a hello again, in words of its own (mutants: the word not fatal)", async () => {
  const io = ioOf(fakeAccount());
  const refused = fakeHome();
  refused.refuseHello = 'unbooted';
  assert.deepEqual(await openHomeBoot({ io, id: ID, relay: RELAY, mint: mintOk, WS: refused.WS }), { ok: false, error: 'unbooted' });
  assert.notEqual(realmRefusalText('unbooted'), realmRefusalText('server'), 'the door says it in words of its own');
  const { home, clk, lost } = await booted();
  home.refuseHello = 'unbooted';
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS);
  assert.deepEqual(lost, ['unbooted']);
  await clk.run(HOME_AGAIN_MAX_MS);
  await clk.run(HOME_AGAIN_MAX_MS);
  assert.equal(home.sockets.length, 2, 'never asked again');
});

test("a hello again keeps backing off while the home cannot be reached", async () => {
  const { home, clk, s } = await booted();
  home.hold.add('hello');
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 2);
  await clk.run(HOME_ANSWER_MS);
  await clk.run(HOME_AGAIN_MS * 2);
  assert.equal(home.sockets.length, 3, 'tried again after the doubled wait');
  home.hold.delete('hello');
  await clk.run(HOME_ANSWER_MS);
  await clk.run(HOME_AGAIN_MS * 4);
  assert.equal(home.sockets.length, 4);
  assert.equal(s.lost, null);
  assert.equal((await s.checkpoint(saveOf())).ok, true);
});

test('an act borrows the lease: lend, the act under the lent lease, acted, and the sequence the home answers', async () => {
  const { home, s } = await booted();
  /** @type {any} */
  let saw = null;
  const r = await s.transact(async (/** @type {any} */ at) => { saw = at; return { ok: true, seq: at.seq + 1, data: { paid: 5 } }; });
  assert.deepEqual(r, { ok: true, seq: 4, data: { paid: 5 } });
  assert.equal(saw.lease, 'L1');
  assert.equal(saw.seq, 3);
  assert.equal(saw.id, ID);
  const frames = home.got.filter((f) => f.t !== 'hello');
  assert.deepEqual(frames, [{ t: 'lend', n: 1 }, { t: 'acted', n: 1, seq: 4 }]);
  assert.equal(s.seq, 4);
  assert.equal(home.seq, 4);
});

test('an act waits for what is being kept, and one at a time', async () => {
  const { home, s } = await booted();
  home.hold.add('ck');
  const ck = s.checkpoint(saveOf({ level: 7 }));
  await flush();
  const t = s.transact(async (/** @type {any} */ at) => ({ ok: true, seq: at.seq }));
  assert.deepEqual(await s.transact(async () => ({ ok: true })), { ok: false, error: 'busy', why: 'busy' });
  assert.deepEqual(await s.checkpoint(saveOf()), { ok: false, error: 'held' }, 'no checkpoint while an act runs');
  home.hold.delete('ck');
  for (const f of home.got.filter((g) => g.t === 'ck')) home.last().send(JSON.stringify(f));
  assert.equal((await ck).ok, true);
  assert.equal((await t).ok, true);
  const order = home.got.map((f) => f.t).filter((x) => x !== 'hello');
  assert.ok(order.lastIndexOf('ck') < order.indexOf('lend'), 'the checkpoint is kept before the lend');
});

test('a lend the home refuses is that word; one never answered is given back when it comes late', async () => {
  const { home, s, clk } = await booted();
  home.refuseLend = 'busy';
  // a home lending to another ask says busy: the lend is asked again, three times in all, then given up
  const busy = s.transact(async () => ({ ok: true }));
  for (let i = 0; i < 3; i++) {
    await flush();
    await clk.run(ACT_RETRY_MS * 2);
  }
  assert.deepEqual(await busy, { ok: false, error: 'offline', why: 'offline' });
  assert.equal(home.got.filter((f) => f.t === 'lend').length, 3);
  home.refuseLend = null;
  home.hold.add('lend');
  const p = s.transact(async () => assert.fail('no act runs without the lease'));
  await flush();
  await clk.run(HOME_ANSWER_MS);
  assert.equal(home.got.filter((f) => f.t === 'acted').length, 0, "a lend waits past a frame's answer");
  await clk.run(HOME_LEND_MS - HOME_ANSWER_MS);
  assert.deepEqual(await p, { ok: false, error: 'offline', why: 'offline' });
  const n = home.got.filter((f) => f.t === 'lend').at(-1).n;
  home.last().say({ t: 'lent', n, lease: 'L1', seq: 3 });
  assert.deepEqual(home.got.at(-1), { t: 'acted', n, seq: 3 });
});

test("an act whose socket drops finds the lease back on the first hello the home lets in", async () => {
  const { home, s, clk, lost } = await booted();
  home.hold.add('acted');
  // the act is a service move: the home's next ready names it, and it is this page's own
  const p = s.transact(async (/** @type {any} */ at) => { home.seq = home.svc = at.seq + 2; return { ok: true, seq: at.seq + 2 }; });
  await flush();
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 2);
  assert.equal(home.last().closed?.code, 1013, 'refused while the lease is out');
  home.lent = null;
  await clk.run(HOME_AGAIN_MS * 2);
  assert.equal(home.sockets.length, 3);
  assert.deepEqual(home.last().sent.map((f) => f.t), ['hello']);
  assert.deepEqual(await p, { ok: true, seq: 5 });
  assert.equal(s.seq, 5);
  assert.deepEqual(lost, []);
});

test('a lend that runs out while the act runs is taken back by the home, and the page takes its word', async () => {
  {
    const { home, s, lost } = await booted();
    const r = await s.transact(async (/** @type {any} */ at) => {
      home.lent = null;
      home.seq = 6;
      home.last().say({ t: 'back', n: 1, seq: 6 });
      return { ok: true, seq: at.seq + 1 };
    });
    assert.deepEqual(r, { ok: true, seq: 4 });
    await flush();
    assert.deepEqual(home.last().sent.at(-1), { t: 'acted', n: 1, seq: 4 });
    assert.equal(s.seq, 6, "the home's sequence, read again");
    assert.deepEqual(lost, []);
  }
  {
    const { home, s, lost } = await booted();
    const r = await s.transact(async (/** @type {any} */ at) => { home.lent = null; return { ok: true, seq: at.seq }; });
    assert.deepEqual(r, { ok: true, seq: 3 });
    assert.deepEqual(lost, [], "'no' for the acted: the home has the lease already");
    assert.equal(s.lost, null);
    assert.equal((await s.checkpoint(saveOf())).ok, true);
  }
});

test("an act the home never gives back ends the session, for the record's sequence is not known", async () => {
  const { home, s, clk, lost } = await booted();
  home.hold.add('acted');
  const p = s.transact(async (/** @type {any} */ at) => ({ ok: true, seq: at.seq }));
  await flush();
  await clk.run(HOME_ANSWER_MS * 10);
  await p;
  assert.deepEqual(lost, ['unknown']);
});

test("the Roll's calls run under the lent lease, whatever lease they were handed", async () => {
  const { s } = await booted();
  /** @type {any[]} */
  const asked = [];
  const io = {
    read: async (/** @type {any[]} */ ...a) => { asked.push(['read', ...a]); return { ok: true }; },
    claim: async (/** @type {any[]} */ ...a) => { asked.push(['claim', ...a]); return { ok: true }; },
    other: () => 'same',
  };
  const door = rollDoorLent(io, s.borrow);
  assert.equal(door.other(), 'same');
  await door.read(ID, `home.${MARK}`, { a: 1 });
  await door.claim(ID, `home.${MARK}`, 'rid1', { x: 1 }, ['m']);
  assert.deepEqual(asked, [['read', ID, 'L1', { a: 1 }], ['claim', ID, 'L1', 'rid1', { x: 1 }, ['m']]]);
});

test('a fall goes under the lent lease, and the session ends dead; a held fall is raised under it', async () => {
  const { s, acct, lost } = await booted();
  assert.equal(await s.die('fell', { hold: true }), true);
  assert.equal(s.lost, 'dead');
  const die = acct.asked.find((a) => a.path === '/v1/realm/die');
  assert.deepEqual(die?.body, { id: ID, lease: 'L1', hold: true });
  assert.deepEqual(lost, [], "the page's own fall is not a loss it is told");
  const r = await s.raise(1234);
  assert.deepEqual(r, { ok: true, held: false });
  assert.deepEqual(acct.asked.find((a) => a.path === '/v1/realm/raise')?.body, { id: ID, lease: 'L1', diedAt: 1234 });
  assert.equal(s.lost, null);
});

test("a held fall's end goes through the home while it holds the character, so it hears the tombstone", async () => {
  const { s, acct, home } = await booted();
  assert.equal(await s.die('fell', { hold: true }), true);
  const lends = home.got.filter((f) => f.t === 'lend').length;
  assert.equal(await s.die('fell'), true);
  assert.equal(home.got.filter((f) => f.t === 'lend').length, lends + 1);
  assert.deepEqual(acct.asked.filter((a) => a.path === '/v1/realm/die').at(-1)?.body, { id: ID, lease: 'L1' });
  assert.equal(await s.die('fell'), true, 'ended already');
});

test("a wedding's half goes under the lent lease", async () => {
  const { s, acct } = await booted();
  const r = await s.wed('sid1', 'p2', `r${'b'.repeat(20)}`);
  assert.deepEqual(r, { ok: true, wed: false, union: null });
  assert.equal(acct.asked.find((a) => a.path === '/v1/realm/wed')?.body.lease, 'L1');
});

test("the leave sends what waits, then bye, and the home gives the lease back; a rejoin says hello again", async () => {
  const { home, s } = await booted();
  home.hold.add('ck');
  const ck = s.checkpoint(saveOf({ level: 8 }));
  await flush();
  home.hold.delete('ck');
  for (const f of home.got.filter((g) => g.t === 'ck')) home.last().send(JSON.stringify(f));
  const left = await s.leave();
  assert.deepEqual(left, { ok: true, data: { released: true } });
  assert.equal((await ck).ok, true);
  assert.equal(JSON.parse(home.text).level, 8);
  assert.equal(s.lost, 'left');
  assert.equal(home.got.at(-1).t, 'bye');
  await flush();
  const back = await s.rejoin();
  assert.deepEqual(back, { ok: true, seq: 3 });
  assert.equal(home.sockets.length, 2);
  assert.equal(s.lost, null);
  assert.equal((await s.checkpoint(saveOf({ level: 9 }))).ok, true);
});

test("the page's switch: off by default, the join; on, the hello to the home on the page's relay", async () => {
  assert.equal(charHomeOn(new URLSearchParams('')), false);
  assert.equal(charHomeOn(new URLSearchParams(`${CHAR_HOME_PARAM}=0`)), false);
  assert.equal(charHomeOn(new URLSearchParams(`${CHAR_HOME_PARAM}=1`)), true);
  const home = fakeHome();
  const off = fakeAccount();
  await openRealmBoot({ io: ioOf(off), id: ID }, { params: new URLSearchParams(`server=${RELAY}`), WS: home.WS });
  assert.ok(off.asked.some((a) => a.path === '/v1/realm/join'), 'off: the boot joins');
  assert.equal(home.sockets.length, 0);
  const on = fakeAccount();
  const boot = await openRealmBoot({ io: ioOf(on), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  assert.equal(boot.ok, true);
  assert.equal(home.sockets.length, 1);
  assert.equal(home.last().url, `${RELAY}${CHAR_HOME_PREFIX}${ID}`);
  assert.ok(!on.asked.some((a) => a.path === '/v1/realm/join'), 'on, with the lease standing: no join');
  assert.equal(typeof boot.home, 'function');
  home.last().close();
});

test("the page's switch unset: the join first, and the home when the service refuses the join for one", async () => {
  const home = fakeHome();
  const acct = fakeAccount({ join: 'home' });
  const boot = await openRealmBoot({ io: ioOf(acct), id: ID }, { params: new URLSearchParams(`server=${RELAY}`), WS: home.WS });
  assert.equal(boot.ok, true, JSON.stringify(boot));
  assert.deepEqual(acct.asked.map((a) => a.path), ['/v1/realm/join', '/v1/auth/token'], 'the join, refused, then the home\'s token');
  assert.equal(home.sockets.length, 1);
  assert.equal(typeof boot.home, 'function');
  home.last().close();
  const off = fakeAccount({ join: 'home' });
  const zero = await openRealmBoot({ io: ioOf(off), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=0&server=${RELAY}`), WS: home.WS });
  assert.equal(zero.ok, true, 'the switch said off is the default: the service still sends the page home');
  home.last().close();
  const dead = fakeAccount({ join: 'dead' });
  assert.deepEqual(await openRealmBoot({ io: ioOf(dead), id: ID }, { params: new URLSearchParams(`server=${RELAY}`), WS: home.WS }), { ok: false, error: 'dead', status: 409 });
  assert.equal(home.sockets.length, 2, "any other refusal is the join's own word");
});

test("a copy that continues the home's save plays, with the home's server fields over it, and says what it changes", async () => {
  const storage = memStore();
  const held = stampedText(saveOf({ race: 'Breton' }), MARK, 3);
  keepUnsent(storage, ID, 5, stampedText(saveOf({ goldPieces: 99, race: 'Argonian' }), MARK, 4), { lease: MARK });
  const later = await homeBootSave({ storage, id: ID, seq: 5, text: held });
  assert.equal(later.restored, true, "a later save of the page that stamped the home's");
  assert.equal(later.missed, false, 'an ordinary close: it plays without a word');
  assert.equal(later.snap.goldPieces, 99);
  assert.equal(later.snap.race, 'Breton', "a server field keeps the home's value");
  assert.ok(!(HOME_STAMP_FIELD in later.snap), "the copy's stamp was its old page's");
  assert.deepEqual(JSON.parse(later.text), later.snap, 'the text the session sends first');
  assert.deepEqual(later.copy, { g: ['gold'] });
  assert.ok(readUnsent(storage, ID), 'the copy stays until the home holds it');
  keepUnsent(storage, ID, 5, stampedText(saveOf({ goldPieces: 7 }), OTHER, 1), { lease: OTHER, base: `${MARK}.3` });
  const first = await homeBootSave({ storage, id: ID, seq: 5, text: held });
  assert.equal(first.restored, true, 'a page none of whose checkpoints reached the home: built on the very save it holds');
  assert.equal(first.snap.goldPieces, 7);
  keepUnsent(storage, ID, 5, saveOf({ goldPieces: 8 }), { lease: 'J1', base: `${MARK}.3` });
  const tab = await homeBootSave({ storage, id: ID, seq: 5, text: held });
  assert.equal(tab.restored, true, "a tab's copy, never stamped, built on the home's save at the record's own sequence");
  assert.equal(tab.snap.goldPieces, 8);
  keepUnsent(storage, ID, 5, saveOf({ goldPieces: 9 }), { lease: 'J1' });
  const plain = await homeBootSave({ storage, id: ID, seq: 5, text: saveOf() });
  assert.equal(plain.restored, true, 'a home save never stamped: the copy plays while the record is where it left it');
  assert.equal(plain.snap.goldPieces, 9);
});

test("a copy the home holds is forgotten; one built on a save another page replaced never plays, and is set aside when missed", async () => {
  const storage = memStore();
  const home = stampedText(saveOf({ level: 5 }), MARK, 6);
  keepUnsent(storage, ID, 5, stampedText(saveOf({ level: 3 }), MARK, 4), { lease: MARK, missed: true });
  const older = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(older.restored, undefined, 'an older save of the page the home holds a later one of');
  assert.equal(older.snap.level, 5);
  assert.equal(readUnsent(storage, ID), null, 'forgotten');
  keepUnsent(storage, ID, 5, stampedText(saveOf({ level: 5 }), MARK, 6), { lease: MARK, missed: true });
  const same = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(same.restored, undefined, 'the very save the home holds: a page-hide checkpoint that reached it');
  assert.equal(readUnsent(storage, ID), null, 'forgotten too');
  keepUnsent(storage, ID, 5, stampedText(saveOf({ level: 9 }), MARK, 8), { lease: MARK, missed: true, base: `${MARK}.7` });
  const other = await homeBootSave({ storage, id: ID, seq: 5, text: stampedText(saveOf({ level: 2 }), OTHER, 1) });
  assert.equal(other.restored, undefined, "another page's save on the home since");
  assert.equal(other.snap.level, 2);
  assert.equal(other.stranded, true);
  assert.equal(readUnsent(storage, ID), null);
  assert.equal(JSON.parse(/** @type {string} */ (readStranded(storage, ID)?.text)).level, 9, 'set aside, for the Online door to recover');
  keepUnsent(storage, ID, 4, stampedText(saveOf({ level: 9 }), OTHER, 2), { lease: OTHER, base: `${MARK}.6` });
  const moved = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(moved.restored, undefined, "built on the home's save, but the record moved since");
  assert.equal(readUnsent(storage, ID), null, 'never missed: dropped');
  keepUnsent(storage, ID, 5, saveOf({ level: 9 }), { lease: 'J1', missed: true });
  const fork = await homeBootSave({ storage, id: ID, seq: 5, text: home });
  assert.equal(fork.restored, undefined, "a tab's copy where the home holds a save the tab never built on");
  assert.equal(fork.snap.level, 5);
  assert.equal(fork.stranded, true);
  assert.match(realmStrandedText(), /played somewhere else/);
});

test("the boot plays a copy that continues the home's save under the door's refuse too, and sends it as its first checkpoint", async () => {
  const storage = memStore();
  keepUnsent(storage, ID, 3, saveOf({ goldPieces: 500 }), { lease: 'J1', missed: true });
  const home = fakeHome({ door: 'refuse' });
  const { boot, s } = await booted({ home, storage });
  assert.equal(boot.restored, true);
  assert.equal(boot.missed, true);
  assert.equal(boot.stranded, undefined);
  assert.equal(boot.snap.goldPieces, 500);
  assert.deepEqual(home.got.find((f) => f.t === 'copy'), { t: 'copy', g: ['gold'], kept: true });
  await flush();
  const cks = home.got.filter((f) => f.t === 'ck');
  assert.deepEqual(cks.map((f) => [f.n, f.summary?.level]), [[1, 2]], 'the copy goes first, before the world asks anything');
  assert.equal(JSON.parse(home.text).goldPieces, 500, 'the home holds it');
  assert.deepEqual(stampIn(home.text), { mark: MARK, n: 1 }, 'stamped by this page');
  assert.equal(readUnsent(storage, ID), null, 'the home took it: the copy goes');
  assert.equal(s.busy, false);
  const none = await booted({ home: fakeHome() });
  await flush();
  assert.deepEqual(none.home.got.map((f) => f.t), ['hello'], 'no copy: nothing goes before the world');
});

test("a page going sends its page-hide checkpoint at once, ahead of the bye, and keeps it on the device", async () => {
  const { home, s, storage } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 12 })); });
  home.hold.add('ck');
  const left = s.leave({ keepalive: true });
  const ws = home.last();
  assert.deepEqual(ws.sent.map((f) => f.t), ['hello', 'ck', 'bye'], 'sent in the leave\'s own turn, the bye last');
  assert.equal(ws.sent[1].n, 1);
  assert.deepEqual(await left, { ok: true, data: { released: false } });
  const kept = readUnsent(storage, ID);
  assert.equal(JSON.parse(/** @type {string} */ (kept?.text)).level, 12, 'the device keeps it, for a send the page did not live to finish');
  assert.deepEqual(stampIn(kept?.text), { mark: MARK, n: 1 });
  home.hold.delete('ck');
  await flush();
  assert.equal(ws.sent.filter((f) => f.t === 'ck').length, 1, 'once');
  // the socket already down: nothing can go, and the copy is all there is
  const down = await booted();
  down.home.last().drop();
  await flush();
  down.s.saveAsItGoes(() => { down.s.checkpoint(saveOf({ level: 13 })); });
  assert.deepEqual(await down.s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  assert.equal(JSON.parse(/** @type {string} */ (readUnsent(down.storage, ID)?.text)).level, 13);
  assert.equal(readUnsent(down.storage, ID)?.missed, true, 'never sent: marked, so no later boot drops it unsaid');
  assert.ok(!down.home.got.some((f) => f.t === 'bye'));
});

test("a page going while a checkpoint is out: the newer goes before the bye, and the older's answer leaves the device's copy", async () => {
  /** @type {string[]} */
  const packing = [];
  const { home, s, storage } = await booted({ o: { pack: (/** @type {string} */ t) => { packing.push(t); return new Promise(() => {}); } } });
  home.hold.add('ck');
  home.hold.add('bye');
  const out = s.checkpoint(saveOf({ level: 4 }));
  await flush();
  const big = saveOf({ level: 5, notes: 'z'.repeat(REALM_UNSENT_PACK_OVER) });
  s.saveAsItGoes(() => { s.checkpoint(big); });
  s.leave({ keepalive: true });
  const ws = home.last();
  assert.deepEqual(ws.sent.filter((f) => f.t !== 'hello').map((f) => f.t).slice(-1), ['bye']);
  assert.deepEqual([...new Set(ws.sent.filter((f) => f.t === 'ck').map((f) => f.n))], [1, 2]);
  assert.equal(JSON.parse(/** @type {string} */ (readUnsent(storage, ID)?.text)).level, 5, 'the page going wrote the newest as it stands');
  ws.say({ t: 'ckd', n: 1 });
  await flush();
  assert.equal((await out).ok, true);
  assert.equal(JSON.parse(/** @type {string} */ (readUnsent(storage, ID)?.text)).level, 5, "the older's answer leaves the newer copy on the device");
  assert.deepEqual(packing, [], 'nothing left to a packing the page will not live to finish');
});

test("a page none of whose checkpoints reached the home: its copy names the save it builds on, and the next boot plays it", async () => {
  const home = fakeHome({ text: stampedText(saveOf(), OTHER, 4) });
  const { s, storage } = await booted({ home });
  home.hold.add('ck');
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ goldPieces: 14 })); });
  await s.leave({ keepalive: true });
  const kept = readUnsent(storage, ID);
  assert.deepEqual([kept?.seq, kept?.base], [home.seq, `${OTHER}.4`], "the stamp of the home's save, as the page heard it");
  const next = await homeBootSave({ storage, id: ID, seq: home.seq, text: home.text });
  assert.equal(next.restored, true, 'the home still holds the save the copy builds on');
  assert.equal(next.snap.goldPieces, 14);
});

test("a join's save the homes' door refuses keeps its copy, ends quietly, and the boot through the home lands it", async () => {
  const storage = memStore();
  const acct = fakeAccount();
  acct.put = 'home';
  /** @type {string[]} */
  const lost = [];
  /** @type {string[]} */
  const toHome = [];
  const tab = createRealmSession({ io: ioOf(acct, storage), id: ID, lease: 'J1', seq: 3, gzip: false, onLost: (/** @type {string} */ w) => lost.push(w) }, { toHome: (/** @type {string} */ id) => toHome.push(id) });
  assert.deepEqual(await tab.checkpoint(saveOf({ goldPieces: 6 })), { ok: false, error: 'home' });
  assert.deepEqual(toHome, [ID], 'the page boots again through the home');
  assert.deepEqual(lost, [], 'quietly: no refusal at the door');
  const kept = readUnsent(storage, ID);
  assert.deepEqual([kept?.seq, kept?.missed, JSON.parse(/** @type {string} */ (kept?.text)).goldPieces], [3, true, 6], "kept at the record's own sequence");
  assert.match(realmRefusalText('home'), /saves this character on its server/);
  const home = fakeHome({ seq: 3 });
  const { boot } = await booted({ home, storage });
  assert.equal(boot.restored, true);
  assert.equal(boot.snap.goldPieces, 6);
  await flush();
  assert.equal(JSON.parse(home.text).goldPieces, 6, 'the home holds it');
  assert.equal(readUnsent(storage, ID), null);
  const other = fakeAccount();
  other.put = 'lease';
  const elsewhere = createRealmSession({ io: ioOf(other), id: ID, lease: 'J2', seq: 3, gzip: false, onLost: (/** @type {string} */ w) => lost.push(w) }, { toHome: (/** @type {string} */ id) => toHome.push(id) });
  await elsewhere.checkpoint(saveOf());
  assert.deepEqual([lost, toHome], [['lease'], [ID]], "any other loss is the world's");
});

test("a tab's copy names the home's save it builds on until a put of its own lands, and a refusal sending it home writes it at once", async () => {
  const tabOf = (/** @type {any} */ acct, /** @type {any} */ storage, o = {}) =>
    tabSession({ io: ioOf(acct, storage), id: ID, lease: 'J1', seq: 3, base: `${MARK}.2`, later: clock().later, hidden: () => false, watchHidden: () => {}, ...o });
  const refused = { acct: fakeAccount(), storage: memStore() };
  refused.acct.put = 'home';
  await tabOf(refused.acct, refused.storage).checkpoint(saveOf({ level: 6 }));
  assert.deepEqual([readUnsent(refused.storage, ID)?.seq, readUnsent(refused.storage, ID)?.base], [3, `${MARK}.2`], "refused at once: the copy builds on the home's save");
  const landed = { acct: fakeAccount(), storage: memStore() };
  const tab = tabOf(landed.acct, landed.storage);
  assert.equal((await tab.checkpoint(saveOf({ level: 6 }))).ok, true);
  landed.acct.put = 'home';
  await tab.checkpoint(saveOf({ level: 7 }));
  assert.deepEqual([readUnsent(landed.storage, ID)?.seq, readUnsent(landed.storage, ID)?.base], [4, undefined], "its own put landed: the copy builds on the tab's save");
  const big = { acct: fakeAccount(), storage: memStore() };
  big.acct.put = 'home';
  const text = saveOf({ level: 8, notes: 'z'.repeat(REALM_UNSENT_PACK_OVER) });
  await tabOf(big.acct, big.storage, { pack: () => new Promise(() => {}) }).checkpoint(text);
  assert.equal(readUnsent(big.storage, ID)?.text, text, 'the page reloads next: no packing it will not live to finish');
});

test('the page boots again through the home: the same character, the switch on, the relay kept, and no "Leave site?"', () => {
  /** @type {string[]} */
  const went = [];
  const at = { pathname: '/play/', search: `?${CHAR_HOME_PARAM}=0&server=${RELAY}&online=1&load=1&realm=rold&loadkey=k1`, replace: (/** @type {string} */ u) => { went.push(u); } };
  armUnloadGuard(() => true, { addEventListener: () => {} });
  assert.equal(unloadGuardWouldAsk(), true);
  reloadThroughHome(ID, { location: /** @type {any} */ (at), tab: memStore() });
  assert.equal(unloadGuardArmed(), false, 'the game itself navigates: the browser asks nothing, and the reload goes');
  resetUnloadGuard();
  assert.equal(went.length, 1);
  assert.ok(went[0].startsWith('/play/?'));
  const p = new URLSearchParams(went[0].slice('/play/'.length));
  assert.deepEqual([p.get(CHAR_HOME_PARAM), p.get('realm'), p.get('server'), p.get('loadkey')], ['1', ID, RELAY, null]);
});

test("a copy older than the service's last move never plays: set aside when missed, else dropped; one kept after it plays", async () => {
  const storage = memStore();
  const home = stampedText(saveOf({ level: 2 }), MARK, 3);
  const copy = () => stampedText(saveOf({ level: 4 }), MARK, 4);
  keepUnsent(storage, ID, 5, copy(), { lease: MARK, missed: true });
  const seized = await homeBootSave({ storage, id: ID, seq: 6, svc: 6, text: home });
  assert.equal(seized.restored, undefined, "a seizure keeps the page's stamp: only the move's sequence tells");
  assert.equal(seized.stranded, true);
  assert.equal(JSON.parse(/** @type {string} */ (readStranded(storage, ID)?.text)).level, 4, 'set aside, for the Online door');
  keepUnsent(storage, ID, 5, copy(), { lease: MARK });
  const quiet = await homeBootSave({ storage, id: ID, seq: 6, svc: 6, text: home });
  assert.deepEqual([quiet.restored, quiet.stranded, readUnsent(storage, ID)], [undefined, undefined, null], 'never refused: dropped');
  keepUnsent(storage, ID, 5, copy(), { lease: MARK });
  const after = await homeBootSave({ storage, id: ID, seq: 6, svc: 5, text: home });
  assert.equal(after.restored, true, "a move the page heard of, as its own act's: the copy came after it");
  keepUnsent(storage, ID, 5, copy(), { lease: MARK });
  const none = await homeBootSave({ storage, id: ID, seq: 6, svc: null, text: home });
  assert.equal(none.restored, true, 'no move named');
  // through the boot: the home's ready names the move
  const kept = memStore();
  keepUnsent(kept, ID, 3, stampedText(saveOf({ level: 4 }), OTHER, 4), { lease: OTHER, missed: true });
  const { boot } = await booted({ home: fakeHome({ text: stampedText(saveOf(), OTHER, 3), seq: 4, svc: 4 }), storage: kept });
  assert.deepEqual([boot.restored, boot.stranded, boot.snap.level], [undefined, true, 2]);
});

test("a hello again ends the session when the service moved the record past all this page heard", async () => {
  {
    const { home, s, clk, lost } = await booted();
    assert.equal((await s.checkpoint(saveOf({ level: 3 }))).ok, true);
    home.last().drop(1006);
    // a seizure while the page was away: the record one on, the page's own stamp kept
    home.seq = 4;
    home.svc = 4;
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(lost, ['seq']);
    assert.equal(home.last().closed?.reason, 'moved');
  }
  {
    const { home, s, clk, lost } = await booted({ home: fakeHome({ svc: 3 }) });
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(lost, [], 'a move this page booted on');
    assert.equal(s.lost, null);
  }
});

test("a page going whose save the home holds already says bye alone; one with a checkpoint still out sends its own", async () => {
  const { home, s, storage } = await booted();
  assert.equal((await s.checkpoint(saveOf({ level: 3 }))).ok, true);
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 3 })); });
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  assert.deepEqual(home.last().sent.map((f) => f.t), ['hello', 'ck', 'bye'], 'no checkpoint for the home to commit again');
  assert.equal(readUnsent(storage, ID), null, 'and nothing on the device: the home holds it');
  const out = await booted();
  assert.equal((await out.s.checkpoint(saveOf({ level: 3 }))).ok, true);
  out.home.hold.add('ck');
  void out.s.checkpoint(saveOf({ level: 4 }));
  await flush();
  out.s.saveAsItGoes(() => { out.s.checkpoint(saveOf({ level: 3 })); });
  await out.s.leave({ keepalive: true });
  assert.deepEqual(out.home.last().sent.filter((f) => f.t === 'ck').map((f) => f.n), [1, 2, 3]);
});

test("the Online door's sweep leaves a home page's copy for the boot, which reads whose save the record holds", () => {
  const storage = memStore();
  keepUnsent(storage, ID, 3, stampedText(saveOf({ level: 5 }), MARK, 2), { lease: MARK, base: `${MARK}.1` });
  assert.equal(sweepUnsent(storage, [{ id: ID, seq: 4 }]), 0);
  assert.ok(readUnsent(storage, ID), "kept: the record may hold this page's own earlier save");
  keepUnsent(storage, ID, 3, saveOf({ level: 5 }), { lease: 'J1' });
  assert.equal(sweepUnsent(storage, [{ id: ID, seq: 4 }]), 1, "a tab's copy behind the record goes, as before");
  assert.equal(readUnsent(storage, ID), null);
});

test("a join that plays the device's copy hands its session the base the copy's record names", async () => {
  const storage = memStore();
  keepUnsent(storage, ID, 3, saveOf({ level: 6 }), { lease: 'J0', missed: true, base: `${MARK}.2` });
  const acct = fakeAccount();
  acct.bytes = 100;
  const io = ioOf(acct, storage);
  const joined = await openRealmBoot({ io, id: ID }, { params: new URLSearchParams(''), tab: memStore() });
  assert.deepEqual([joined.ok, joined.restored], [true, true]);
  acct.put = 'home';
  /** @type {string[]} */
  const toHome = [];
  const tab = createRealmSession({ io, id: ID, lease: joined.lease, seq: joined.seq, gzip: false, onLost: () => {} }, { toHome: (/** @type {string} */ id) => toHome.push(id) });
  await tab.checkpoint(saveOf({ level: 7 }));
  assert.deepEqual(toHome, [ID]);
  assert.equal(readUnsent(storage, ID)?.base, `${MARK}.2`, "the home's save the copy built on, which its own text does not name");
});

test("a tab's copy leaves the home's base once the record holds the tab's own put: one adopted, or a rejoin one on", async () => {
  const tabOf = (/** @type {any} */ acct, /** @type {any} */ storage) =>
    tabSession({ io: ioOf(acct, storage), id: ID, lease: 'J1', seq: 3, base: `${MARK}.2`, later: clock().later, hidden: () => false, watchHidden: () => {} });
  const adopt = { acct: fakeAccount(), storage: memStore() };
  adopt.acct.puts.push({ status: 503, body: { error: 'server' } }, { status: 409, body: { error: 'seq', seq: 4 } }, { status: 409, body: { error: 'home' } });
  const a = tabOf(adopt.acct, adopt.storage);
  await a.checkpoint(saveOf({ level: 6 }));
  assert.equal(readUnsent(adopt.storage, ID)?.base, `${MARK}.2`, "its answer lost: still the home's save");
  await a.checkpoint(saveOf({ level: 7 }));
  assert.deepEqual([readUnsent(adopt.storage, ID)?.seq, readUnsent(adopt.storage, ID)?.base], [4, undefined], 'the put had landed: adopted');
  const back = { acct: fakeAccount(), storage: memStore() };
  back.acct.puts.push({ status: 503, body: { error: 'server' } });
  const b = tabOf(back.acct, back.storage);
  await b.checkpoint(saveOf({ level: 6 }));
  await b.leave({ keepalive: true });
  back.acct.joinSeq = 4;
  assert.equal((await b.rejoin()).ok, true);
  assert.deepEqual([readUnsent(back.storage, ID)?.seq, readUnsent(back.storage, ID)?.base], [4, undefined], "one on is the tab's own put");
});

test("the boot after the hand-off says the realm's own line, once; any other restore says the device kept the save", async () => {
  const tab = memStore();
  reloadThroughHome(ID, { location: /** @type {any} */ ({ pathname: '/play/', search: '', replace: () => {} }), tab });
  const params = new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`);
  const storage = memStore();
  keepUnsent(storage, ID, 3, saveOf({ goldPieces: 500 }), { lease: 'J1', missed: true });
  const first = fakeHome();
  const handed = await openRealmBoot({ io: ioOf(fakeAccount(), storage), id: ID }, { params, WS: first.WS, tab });
  assert.deepEqual([handed.restored, handed.missed, handed.handed], [true, true, true]);
  assert.equal(realmRestoredText(handed), realmRefusalText('home'), 'the player never left: the game opened it again');
  first.last().close();
  keepUnsent(storage, ID, 3, saveOf({ goldPieces: 600 }), { lease: 'J1', missed: true });
  const second = fakeHome();
  const again = await openRealmBoot({ io: ioOf(fakeAccount(), storage), id: ID }, { params, WS: second.WS, tab });
  assert.deepEqual([again.restored, again.handed], [true, undefined], 'the word is read once');
  assert.equal(realmRestoredText(again), REALM_RESTORED_TEXT);
  second.last().close();
});

test("a join's save refused 'home' as the page leaves: no boot again through the home, and the copy waits", async () => {
  const storage = memStore();
  const acct = fakeAccount();
  acct.put = 'home';
  /** @type {string[]} */
  const lost = [];
  /** @type {string[]} */
  const toHome = [];
  const tab = createRealmSession({ io: ioOf(acct, storage), id: ID, lease: 'J1', seq: 3, gzip: false, onLost: (/** @type {string} */ w) => lost.push(w) }, { toHome: (/** @type {string} */ id) => toHome.push(id) });
  // the title's exit: the last checkpoint, then the leave, in one turn
  const saved = tab.checkpoint(saveOf({ level: 6 }));
  await tab.leave();
  assert.deepEqual(await saved, { ok: false, error: 'home' });
  assert.deepEqual([toHome, lost], [[], []], 'the page goes where it was going');
  const kept = readUnsent(storage, ID);
  assert.deepEqual([kept?.seq, kept?.missed, JSON.parse(/** @type {string} */ (kept?.text)).level], [3, true, 6], "kept for the character's next boot");
});

test("the world's session and Roll: the home's for a home's boot, the realm's for a join's", async () => {
  const home = fakeHome();
  const boot = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  /** @type {string[]} */
  const lost = [];
  const s = createRealmSession({ io: null, id: ID, lease: boot.lease, seq: boot.seq, gzip: boot.gzip, onLost: (/** @type {string} */ w) => lost.push(w) });
  assert.equal(s.home, true);
  assert.equal(s.lease, boot.lease);
  const joined = createRealmSession({ io: null, id: ID, lease: 'L9', seq: 1, gzip: false, onLost: () => {} });
  assert.equal(joined.home, undefined, "a join's lease: the realm session");
  assert.equal(joined.lease, 'L9');
  /** @type {any[]} */
  const asked = [];
  const io = { read: async (/** @type {any[]} */ ...a) => { asked.push(a); return { ok: false, error: 'server' }; }, claim: async () => ({ ok: false }) };
  const roll = createRollTracker({ io, character: () => ID, lease: () => s.lease, read: () => ({}), members: () => [], write: () => {} });
  roll.tick();
  await flush();
  assert.equal(asked[0]?.[1], 'L1', "the Roll's read goes under the home's lent lease");
  assert.ok(home.got.some((f) => f.t === 'lend'));
  const plain = createRollTracker({ io, character: () => ID, lease: () => 'L9', read: () => ({}), members: () => [], write: () => {} });
  plain.tick();
  await flush();
  assert.equal(asked[1]?.[1], 'L9', "a join's session: the Roll's door as it is");
  assert.deepEqual(lost, []);
  home.last().close();
});

test("with no lease standing the boot's token names the character at rest, and nothing joins", async () => {
  const home = fakeHome();
  const acct = fakeAccount({ rc: 0 });
  const boot = await openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS });
  assert.equal(boot.ok, true);
  assert.deepEqual(acct.asked.map((a) => a.path), ['/v1/auth/token']);
  assert.deepEqual(claimsOf(home.last().sent[0].tok), { rc: 0, ri: ID });
  assert.equal(boot.origin, null);
  home.last().close();
  const old = fakeAccount({ rc: 0, ri: false });
  assert.deepEqual(await openHomeBoot({ io: ioOf(old), id: ID, relay: RELAY, WS: home.WS }), { ok: false, error: 'token' });
  assert.equal(home.sockets.length, 1, 'no hello with a token the home would refuse');
});

test('a part lost on the way sends the checkpoint again once; a save the home will never take leaves the session on', async () => {
  const { home, s, lost } = await booted();
  home.refuseOnce.push('parts');
  assert.deepEqual(await s.checkpoint(saveOf({ level: 5 })), { ok: true, seq: 3 });
  assert.equal(home.got.filter((f) => f.t === 'ck').length, 2);
  home.refuseOnce.push('parts', 'parts');
  assert.deepEqual(await s.checkpoint(saveOf({ level: 6 })), { ok: false, error: 'offline' }, 'once, not for ever');
  assert.deepEqual(lost, []);
  assert.equal((await s.checkpoint(saveOf({ level: 7 }))).ok, true, 'the next carries it');
  const next = await booted();
  next.home.refuseOnce.push('too-large');
  assert.deepEqual(await next.s.checkpoint(saveOf({ level: 7 })), { ok: false, error: 'too-large' });
  assert.equal(next.s.lost, null);
  assert.ok(next.s.missedSince != null);
  assert.ok(readUnsent(next.storage, ID), 'it waits on the device');
  assert.equal((await next.s.checkpoint(saveOf({ level: 8 }))).ok, true);
});

test("another character the account took is the lease's word", async () => {
  const { home, s, lost } = await booted();
  home.last().say({ t: 'lost', why: 'elsewhere' });
  home.last().drop(HOME_CLOSE.lost);
  await flush();
  assert.deepEqual(lost, ['lease']);
  assert.equal(s.lost, 'lease');
});

test('a boot the home cannot take yet says hello again a few times, each with a token of its own', async () => {
  const clk = clock();
  const home = fakeHome();
  const acct = fakeAccount();
  home.again.push('leaving', 'stale');
  const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
  await flush();
  await clk.run(HOME_AGAIN_MS * 3);
  const boot = await p;
  assert.equal(boot.ok, true, JSON.stringify(boot));
  assert.deepEqual(home.sockets.map((w) => w.closed?.code ?? null), [1013, 1013, null]);
  assert.equal(acct.asked.filter((a) => a.path === '/v1/auth/token').length, 3);
  const gone = fakeHome();
  gone.again.push(...Array(9).fill('lent'));
  const q = openHomeBoot({ io: ioOf(fakeAccount()), id: ID, relay: RELAY, WS: gone.WS, later: clk.later, mark: MARK });
  await flush();
  await clk.run(HOME_AGAIN_MAX_MS * 2);
  assert.deepEqual(await q, { ok: false, error: 'offline' });
  assert.equal(gone.sockets.length, 5, 'the first hello and four more, a second and doubling');
});

test('while the home lets the character go, a checkpoint waits on the device and a lend is given up, and the session goes on', async () => {
  const { home, s, storage, lost } = await booted();
  home.refuseLend = 'leaving';
  assert.deepEqual(await s.transact(async () => assert.fail('no act runs without the lease')), { ok: false, error: 'offline', why: 'offline' });
  home.refuseLend = null;
  home.refuseOnce.push('leaving');
  assert.deepEqual(await s.checkpoint(saveOf({ level: 5 })), { ok: false, error: 'offline' });
  assert.equal(s.lost, null);
  assert.ok(readUnsent(storage, ID), 'it waits on the device');
  assert.equal((await s.checkpoint(saveOf({ level: 6 }))).ok, true);
  assert.equal(JSON.parse(home.text).level, 6);
  assert.deepEqual(lost, []);
});

test('the leave waits for an act under way, and after its bye the page says nothing on that socket', async () => {
  {
    const { home, s } = await booted();
    /** @type {any} */
    let release = null;
    const act = s.transact(async (/** @type {any} */ at) => { await new Promise((r) => { release = r; }); return { ok: true, seq: at.seq }; });
    await flush();
    const left = s.leave();
    await flush();
    assert.equal(home.got.filter((f) => f.t === 'bye').length, 0, 'no bye while the lease is lent');
    release();
    assert.deepEqual(await act, { ok: true, seq: 3 });
    assert.deepEqual(await left, { ok: true, data: { released: true } });
    assert.deepEqual(home.got.filter((f) => f.t === 'acted' || f.t === 'bye').map((f) => f.t), ['acted', 'bye']);
  }
  {
    const { home, s, clk } = await booted();
    home.hold.add('lend');
    const p = s.transact(async () => assert.fail('no act runs without the lease'));
    await flush();
    await clk.run(HOME_LEND_MS);
    assert.deepEqual(await p, { ok: false, error: 'offline', why: 'offline' });
    const n = home.got.filter((f) => f.t === 'lend').at(-1).n;
    home.hold.add('bye');
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    const first = home.last();
    first.say({ t: 'lent', n, lease: 'L1', seq: 3 });
    await flush();
    assert.equal(first.sent.at(-1).t, 'bye', 'a late lent after the bye is left to the home');
    assert.deepEqual(await s.rejoin(), { ok: true, seq: 3 });
    assert.notEqual(home.last(), first);
    assert.deepEqual(home.last().sent.map((f) => f.t), ['hello'], 'a new hello on a new socket');
    assert.equal(first.sent.at(-1).t, 'bye');
  }
});

/** The account service with the sign-in line in front of its mint: the next `acct.queued` mints, or each mint `plan`
 *  names true, are told their place and to wait `acct.wait` ms, as the service answers them (503 `queue`). A null
 *  `acct.wait` tells no wait. The next mint after `acct.gate` is set waits for it before it is answered. */
function linedAccount({ queued = 0, wait = /** @type {number | null} */ (2500), plan = /** @type {boolean[] | null} */ (null) } = {}) {
  const acct = Object.assign(fakeAccount(), { queued, wait, gate: /** @type {Promise<any> | null} */ (null), gated: 0 });
  const inner = acct.fetch;
  acct.fetch = async (/** @type {string} */ url, /** @type {any} */ init) => {
    if (new URL(url).pathname !== '/v1/auth/token') return inner(url, init);
    const gate = acct.gate;
    acct.gate = null;
    if (gate) { acct.gated++; await gate; }
    const told = plan ? plan.shift() === true : acct.queued > 0;
    if (!told) return inner(url, init);
    if (!plan) acct.queued--;
    acct.asked.push({ path: '/v1/auth/token', body: JSON.parse(init.body), queued: true });
    const body = { error: 'queue', position: 4, ...(acct.wait == null ? {} : { wait: acct.wait }) };
    return new Response(JSON.stringify(body), { status: 503, headers: { 'content-type': 'application/json' } });
  };
  return acct;
}
const mintsOf = (/** @type {any} */ acct) => acct.asked.filter((/** @type {any} */ a) => a.path === '/v1/auth/token');

test("a home's token told its place in the sign-in line waits the told wait and asks again, and the boot goes on", async () => {
  try {
    const clk = clock();
    const home = fakeHome();
    const acct = linedAccount({ queued: 2, wait: 2500 });
    const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
    await flush();
    assert.equal(mintsOf(acct).length, 1);
    assert.equal(home.sockets.length, 0, 'no hello while the token waits in line');
    await clk.run(2499);
    assert.equal(mintsOf(acct).length, 1, 'never sooner than the told wait');
    await clk.run(251);
    assert.equal(mintsOf(acct).length, 2, 'asked again within the told wait and its jitter');
    await clk.run(2750);
    const boot = await settled(p);
    assert.equal(boot.ok, true, JSON.stringify(boot));
    assert.equal(mintsOf(acct).length, 3);
    for (const m of mintsOf(acct)) assert.deepEqual(m.body, { character: ID, home: true });
    assert.equal(home.sockets.length, 1);
    assert.equal(home.last().sent[0].t, 'hello');
  } finally {
    _resetBusyForTests();
  }
});

test("the line's wait is bounded: past HOME_LINE_WAIT_MAX_MS the mint answers the line's word, and any other word comes back at once", async () => {
  /** @type {number[]} */
  const waits = [];
  // a turn of the event loop per wait, so a loop that never ends still lets the runner's timeout fire
  const soon = (/** @type {() => void} */ fn, /** @type {number} */ ms) => { waits.push(ms); setImmediate(fn); return () => {}; };
  const most = HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 1;
  let asks = 0;
  const always = async () => {
    if (++asks > most) throw new Error('asked the line without bound');
    return { ok: false, error: 'queue', wait: MINT_LINE_WAIT_MAX_MS };
  };
  assert.equal((await mintHomeTokenInLine({}, ID, { mint: always, later: soon })).error, 'queue');
  const total = waits.reduce((a, b) => a + b, 0);
  assert.ok(total <= HOME_LINE_WAIT_MAX_MS && total + MINT_LINE_WAIT_MAX_MS > HOME_LINE_WAIT_MAX_MS, `waited ${total} ms of ${HOME_LINE_WAIT_MAX_MS}`);
  assert.equal(asks, most, 'one ask before any wait, and one after each');
  assert.equal(waits.length, most - 1);

  // mints that share `spent` share the bound
  const spent = { ms: HOME_LINE_WAIT_MAX_MS - MINT_LINE_WAIT_MAX_MS };
  waits.length = 0;
  asks = 0;
  assert.equal((await mintHomeTokenInLine({}, ID, { mint: always, later: soon, spent })).error, 'queue');
  assert.equal(asks, 2);
  assert.deepEqual(waits, [MINT_LINE_WAIT_MAX_MS], 'only what is left of the bound');
  assert.equal(spent.ms, HOME_LINE_WAIT_MAX_MS);

  for (const word of ['banned', 'auth', 'offline', 'server', 'no-realm-character']) {
    waits.length = 0;
    asks = 0;
    const r = await mintHomeTokenInLine({}, ID, { mint: async () => { asks++; return { ok: false, error: word }; }, later: soon });
    assert.equal(r.error, word);
    assert.equal(asks, 1, `${word} is asked once`);
    assert.deepEqual(waits, [], `${word} waits for nothing`);
  }

  // the boot's whole line wait, its hellos and their retries fit under the loading screen's ceiling
  let retries = 0;
  let hellos = 1;
  for (let w = HOME_AGAIN_MS; w <= HOME_AGAIN_MAX_MS; w *= 2) { retries += w; hellos++; }
  assert.ok(HOME_LINE_WAIT_MAX_MS + hellos * HOME_ANSWER_MS + retries < BOOT_HOLD_MAX_MS, 'the screen never lets go of a page in line');
});

test("the boot's tokens share one wait in the line: a hello the home asks again for gets only what is left of it", async () => {
  try {
    const clk = clock();
    const home = fakeHome();
    home.again = ['busy'];
    const n = HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS - 1;
    const acct = linedAccount({ plan: [...Array(n).fill(true), false, true, true, false], wait: MINT_LINE_WAIT_MAX_MS });
    const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
    await flush();
    await clk.run(HOME_LINE_WAIT_MAX_MS + HOME_AGAIN_MS + 2 * MINT_LINE_WAIT_MAX_MS);
    assert.deepEqual(await settled(p), { ok: false, error: 'queue' });
    assert.equal(mintsOf(acct).length, n + 3, "one more place in line fits the boot's wait, and the next does not");
  } finally {
    _resetBusyForTests();
  }
});

test("a boot that spent the line's whole wait still lets a later reconnect wait in line for its own token", async () => {
  try {
    const clk = clock();
    const home = fakeHome();
    const acct = linedAccount({ queued: HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS, wait: MINT_LINE_WAIT_MAX_MS });
    const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
    await flush();
    await clk.run(HOME_LINE_WAIT_MAX_MS);
    const boot = await settled(p);
    assert.equal(boot.ok, true, JSON.stringify(boot));
    assert.equal(mintsOf(acct).length, HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 1, 'every place in line, then the token');
    /** @type {string[]} */
    const lost = [];
    boot.home({ onLost: (/** @type {string} */ w) => lost.push(w), hidden: () => false, watchHidden: () => {}, now: clk.now, rand: () => 0.5 });
    // told to wait longer than the session's own retries would, so only a wait in line asks when the line says
    acct.queued = 1;
    acct.wait = 20_000;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(mintsOf(acct).length, HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 2, 'the reconnect asks for a token');
    await clk.run(19_000);
    assert.equal(mintsOf(acct).length, HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 2, 'and asks again no sooner than the line said');
    assert.equal(home.sockets.length, 1, 'no socket while its token waits in line');
    await clk.run(3000);
    assert.equal(home.sockets.length, 2);
    assert.equal(home.last().sent[0].t, 'hello');
    assert.deepEqual(lost, []);
  } finally {
    _resetBusyForTests();
  }
});

test("the page's own boot, with homes on, stands in the sign-in line, and the loading screen says so", async () => {
  try {
    const home = fakeHome();
    const acct = linedAccount({ queued: 2, wait: 0 });
    /** @type {string[]} */
    const lines = [];
    // the screen as the host reads it back: whatever was said last
    let shown = 'Opening the world';
    const said = (/** @type {string} */ t) => { lines.push(t); shown = t; };
    const words = { now: () => shown, say: said, back: said };
    const started = Date.now();
    const params = new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`);
    const boot = await openRealmBoot({ io: ioOf(acct), id: ID }, { params, WS: home.WS, words });
    assert.equal(boot.ok, true, JSON.stringify(boot));
    assert.equal(mintsOf(acct).length, 3);
    assert.ok(Date.now() - started >= 2000, "it waited the line's least wait before each ask again");
    assert.deepEqual(lines, [homeLineText(4), homeLineText(4), 'Opening the world'], 'each place in line, then the boot gets its own line back');
    assert.equal(shown, 'Opening the world');
    // a boot never told to wait leaves the screen's line alone
    lines.length = 0;
    const plain = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params, WS: fakeHome().WS, words: { now: () => 'x', say: said, back: said } });
    assert.equal(plain.ok, true);
    assert.deepEqual(lines, []);
  } finally {
    _resetBusyForTests();
  }
});

test('the loading screen the world hands in says the servers have issues while the join gets no answer', async () => {
  const clk = clock();
  /** @type {string[]} */
  const lines = [];
  const loading = { line: (/** @type {string} */ text) => { lines.push(text); } };
  const io = { ...ioOf(fakeAccount()), fetch: () => new Promise(() => {}) };
  void openRealmBoot({ io, id: ID }, { params: new URLSearchParams(''), WS: fakeHome().WS, tab: memStore(), loading, later: clk.later });
  await clk.run(REALM_BOOT_SLOW_MS - 1);
  assert.deepEqual(lines, [], 'a join still inside its time says nothing');
  await clk.run(1);
  assert.deepEqual(lines, [realmBootBusyText()]);
});

test('the loading screen says it while the home is slow to answer the hello, and never over a place in line', async () => {
  try {
    const clk = clock();
    /** @type {string[]} */
    const lines = [];
    const loading = { line: (/** @type {string} */ text) => { lines.push(text); } };
    const params = new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`);
    const slow = fakeHome();
    slow.holdOpen = true;
    void openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params, WS: slow.WS, loading, later: clk.later });
    await clk.run(REALM_BOOT_SLOW_MS);
    assert.deepEqual(lines, [realmBootBusyText()]);
    // in line, the boot says its place: the busy line's timer is off until the line lets it in
    lines.length = 0;
    const words = { now: () => 'Opening the world', say: () => {}, back: () => {} };
    const inLine = openRealmBoot({ io: ioOf(linedAccount({ queued: 1, wait: 0 })), id: ID }, { params, WS: fakeHome().WS, words, loading, later: clk.later });
    await flush();
    await clk.run(REALM_BOOT_SLOW_MS);
    assert.deepEqual(lines, []);
    assert.equal((await inLine).ok, true);
    await clk.run(REALM_BOOT_SLOW_MS);
    assert.deepEqual(lines, [], 'a boot that is done says nothing more');
  } finally {
    _resetBusyForTests();
  }
});

test("the boot's words go to the window's title too, for a page with no loading screen, and are given back", () => {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'document');
  Object.defineProperty(globalThis, 'document', { value: { title: 'Daggerfall Online - loading data' }, configurable: true, writable: true });
  try {
    const was = bootWords.now();
    bootWords.say(homeLineText(7));
    assert.equal(globalThis.document.title, homeLineText(7));
    bootWords.back(was);
    assert.equal(globalThis.document.title, 'Daggerfall Online - loading data');
  } finally {
    if (had) Object.defineProperty(globalThis, 'document', had);
    else delete (/** @type {any} */ (globalThis)).document;
  }
  // with no page at all, nothing throws
  bootWords.back(bootWords.now());
  bootWords.say('x');
});

test("a reconnect's socket still opening when a rejoin comes says nothing to the home", async () => {
  try {
    const { clk, home, s, lost } = await bootedInLine();
    home.holdOpen = true;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(home.sockets.length, 2, "the drop's socket is opening");
    const opening = home.last();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    home.holdOpen = false;
    assert.deepEqual(await s.rejoin(), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 3);
    opening.onopen?.();
    await flush();
    assert.deepEqual(opening.sent, [], 'it said no hello');
    assert.equal(opening.closed?.reason, 'gone');
    assert.equal(home.got.filter((f) => f.t === 'hello').length, 2);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("the loading screen's words for the line: the place when told, and the boot told each place, then let in", async () => {
  assert.equal(homeLineText(4), 'Many players are signing in. You are number 4 in line.');
  for (const no of [undefined, null, 0, -1, 2.5, '4']) assert.equal(homeLineText(no), 'Many players are signing in. You are in line.');
  try {
    const clk = clock();
    const home = fakeHome();
    const acct = linedAccount({ queued: 2, wait: 2500 });
    /** @type {any[]} */
    const heard = [];
    const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK, onLine: (r) => heard.push(r && r.position) });
    await flush();
    assert.deepEqual(heard, [4], 'told before the wait, not after it');
    await clk.run(6000);
    assert.equal((await settled(p)).ok, true);
    assert.deepEqual(heard, [4, 4, null], 'each place in line, then let in');
    // a boot never told to wait hears nothing
    heard.length = 0;
    const once = await openHomeBoot({ io: ioOf(fakeAccount()), id: ID, relay: RELAY, WS: fakeHome().WS, later: clk.later, mark: MARK, onLine: (r) => heard.push(r) });
    assert.equal(once.ok, true);
    assert.deepEqual(heard, []);
  } finally {
    _resetBusyForTests();
  }
});

test("a place in line told no wait, or a wait past the line's ceiling, holds the next ask within the line's bounds", async () => {
  /** @type {number[]} */
  const waits = [];
  const soon = (/** @type {() => void} */ fn, /** @type {number} */ ms) => { waits.push(ms); setImmediate(fn); return () => {}; };
  for (const told of [undefined, 0, 120_000]) {
    waits.length = 0;
    let asks = 0;
    const queue = { ok: false, error: 'queue', ...(told === undefined ? {} : { wait: told }) };
    const r = await mintHomeTokenInLine({}, ID, { mint: async () => (++asks === 1 ? queue : { ok: true, data: {} }), later: soon });
    assert.equal(r.ok, true);
    assert.equal(waits.length, 1);
    assert.ok(waits[0] >= MINT_LINE_WAIT_MIN_MS && waits[0] <= MINT_LINE_WAIT_MAX_MS, `told ${told}, held ${waits[0]}`);
  }
  // the service's own answer with no wait: the page still waits the line's least wait
  try {
    const clk = clock();
    const home = fakeHome();
    const acct = linedAccount({ queued: 1, wait: null });
    const p = openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
    await flush();
    assert.equal(mintsOf(acct).length, 1);
    await clk.run(MINT_LINE_WAIT_MIN_MS - 1);
    assert.equal(mintsOf(acct).length, 1, 'never sooner than the least wait');
    await clk.run(MINT_LINE_WAIT_MIN_MS);
    assert.equal((await settled(p)).ok, true);
    assert.equal(mintsOf(acct).length, 2);
  } finally {
    _resetBusyForTests();
  }
});

/** A boot through the lined service, with the line open, and its session on the test's clock. */
async function bootedInLine() {
  const clk = clock();
  const home = fakeHome();
  const acct = linedAccount();
  const boot = await openHomeBoot({ io: ioOf(acct), id: ID, relay: RELAY, WS: home.WS, later: clk.later, mark: MARK });
  assert.equal(boot.ok, true, JSON.stringify(boot));
  /** @type {string[]} */
  const lost = [];
  const s = boot.home({ onLost: (/** @type {string} */ w) => lost.push(w), hidden: () => false, watchHidden: () => {}, now: clk.now, rand: () => 0.5 });
  return { clk, home, acct, s, lost };
}

test("each hello after a drop waits in line on its own, however long the last one waited", async () => {
  try {
    const { clk, home, acct, lost } = await bootedInLine();
    acct.queued = HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS;
    acct.wait = MINT_LINE_WAIT_MAX_MS;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS + HOME_LINE_WAIT_MAX_MS);
    assert.equal(home.sockets.length, 2, "let in after the line's whole wait");
    const before = mintsOf(acct).length;
    // told a wait longer than the session's own retries, so only a wait in line asks when the line says
    acct.queued = 1;
    acct.wait = 20_000;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(mintsOf(acct).length, before + 1);
    await clk.run(19_000);
    assert.equal(mintsOf(acct).length, before + 1, 'no sooner than the line said');
    assert.equal(home.sockets.length, 2);
    await clk.run(3000);
    assert.equal(home.sockets.length, 3);
    assert.deepEqual(lost, []);
  } finally {
    _resetBusyForTests();
  }
});

test("a rejoin while a reconnect waits in line says hello once, and the older wait stops asking", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    acct.queued = 3;
    acct.wait = 25_000;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(mintsOf(acct).length, 2, "the drop's hello is in line");
    // the page goes into the back-forward cache and comes back while that hello still waits
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.wait = 2000;
    const back = s.rejoin();
    await clk.run(10_000);
    assert.deepEqual(await settled(back), { ok: true, seq: 3 });
    assert.equal(mintsOf(acct).length, 5, 'the rejoin stood in line twice, then was let in');
    assert.equal(home.sockets.length, 2);
    // its socket drops while the older wait still sleeps: the session says hello again all the same
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(home.sockets.length, 3);
    // the older wait ends and goes no further: no ask of the line, no hello
    await clk.run(60_000);
    assert.equal(mintsOf(acct).length, 6);
    assert.equal(home.sockets.length, 3);
    assert.equal(home.got.filter((f) => f.t === 'hello').length, 3);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("a reconnect asleep or still in line when a rejoin comes ends there, even while the rejoin waits", async () => {
  try {
    // asleep: the drop's reconnect waits out its backoff when the page leaves and comes back
    const { clk, home, acct, s, lost } = await bootedInLine();
    home.last().drop(1006);
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.queued = 1;
    acct.wait = 20_000;
    const back = s.rejoin();
    await clk.run(5000);
    assert.equal(mintsOf(acct).length, 2, 'only the rejoin asks');
    assert.equal(home.sockets.length, 1);
    await clk.run(20_000);
    assert.deepEqual(await settled(back), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 2);
    assert.equal(mintsOf(acct).length, 3);
    assert.deepEqual(lost, []);
  } finally {
    _resetBusyForTests();
  }
  try {
    // in line: its wait ends before the rejoin's does
    const { clk, home, acct, s, lost } = await bootedInLine();
    acct.queued = 2;
    acct.wait = 5000;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.wait = 20_000;
    const back = s.rejoin();
    await clk.run(10_000);
    assert.equal(mintsOf(acct).length, 3, 'the older wait asked once, the rejoin once');
    assert.equal(home.sockets.length, 1);
    await clk.run(20_000);
    assert.deepEqual(await settled(back), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 2);
    assert.equal(mintsOf(acct).length, 4);
    assert.deepEqual(lost, []);
  } finally {
    _resetBusyForTests();
  }
});

test("a reconnect's token that comes back after a rejoin is never said hello with", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    /** @type {(v?: any) => void} */
    let release = () => {};
    acct.gate = new Promise((r) => { release = r; });
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(acct.gated, 1, "the drop's mint is under way");
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    assert.deepEqual(await s.rejoin(), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 2);
    release();
    await clk.run(HOME_ANSWER_MS);
    assert.equal(home.sockets.length, 2, 'the older token goes no further');
    assert.equal(home.got.filter((f) => f.t === 'hello').length, 2);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("a second rejoin while the first still waits in line: the first gives way, and the session goes on", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.queued = 2;
    acct.wait = 5000;
    const first = s.rejoin();
    await flush();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.wait = 10_000;
    const second = s.rejoin();
    await flush();
    await clk.run(8000);
    assert.deepEqual(await settled(first), { ok: false, error: 'again' });
    await clk.run(5000);
    assert.deepEqual(await settled(second), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 2);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("a session that left stops asking the line for a reconnect's token", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    acct.queued = 1;
    acct.wait = 5000;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(mintsOf(acct).length, 2);
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    await clk.run(60_000);
    assert.equal(mintsOf(acct).length, 2, 'no token minted for a page that has gone');
    assert.equal(home.sockets.length, 1);
    assert.deepEqual(lost, []);
  } finally {
    _resetBusyForTests();
  }
});

test("a hello whose socket a rejoin outlived is closed when the home answers it, and the rejoin's goes on", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    home.hold.add('hello');
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS);
    assert.equal(home.sockets.length, 2, "the drop's hello waits for its answer");
    const held = home.last();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.queued = 1;
    acct.wait = 5000;
    const back = s.rejoin();
    await flush();
    home.hold.delete('hello');
    for (const p of framesOf({ t: 'ready', seq: home.seq, summary: null }, home.text)) held.say(p);
    await flush();
    assert.equal(held.closed?.reason, 'gone', 'the older hello is let in too late, and closed');
    await clk.run(6000);
    assert.deepEqual(await settled(back), { ok: true, seq: 3 });
    assert.equal(home.sockets.length, 3);
    assert.equal(home.last().closed, null);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("a hello after a drop whose line runs out tries again after its backoff, and the session goes on", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    const most = HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 1;
    acct.queued = most;
    acct.wait = MINT_LINE_WAIT_MAX_MS;
    home.last().drop(1006);
    await clk.run(HOME_AGAIN_MS + HOME_LINE_WAIT_MAX_MS);
    assert.equal(mintsOf(acct).length, 1 + most, "the drop's hello stood its whole wait in line");
    assert.equal(home.sockets.length, 1);
    await clk.run(2 * HOME_AGAIN_MS);
    assert.equal(mintsOf(acct).length, 2 + most, 'it asks again after its backoff');
    assert.equal(home.sockets.length, 2);
    assert.deepEqual(lost, []);
    assert.equal(s.lost, null);
  } finally {
    _resetBusyForTests();
  }
});

test("a rejoin whose line runs out ends the session with the line's word", async () => {
  try {
    const { clk, home, acct, s, lost } = await bootedInLine();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    acct.queued = HOME_LINE_WAIT_MAX_MS / MINT_LINE_WAIT_MAX_MS + 1;
    acct.wait = MINT_LINE_WAIT_MAX_MS;
    const back = s.rejoin();
    await flush();
    await clk.run(HOME_LINE_WAIT_MAX_MS + 1000);
    assert.deepEqual(await settled(back), { ok: false, error: 'queue' });
    assert.deepEqual(lost, ['queue']);
    assert.equal(s.lost, 'queue');
    assert.equal(home.sockets.length, 1);
  } finally {
    _resetBusyForTests();
  }
});

test("the page's boot says it is in line in the window's title with no words handed in, then gives the title back", async () => {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'document');
  /** @type {string[]} */
  const titles = [];
  let title = 'Daggerfall Online - loading data';
  const page = { get title() { return title; }, set title(v) { titles.push(v); title = v; } };
  Object.defineProperty(globalThis, 'document', { value: page, configurable: true, writable: true });
  try {
    const params = new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`);
    const boot = await openRealmBoot({ io: ioOf(linedAccount({ queued: 1, wait: 0 })), id: ID }, { params, WS: fakeHome().WS });
    assert.equal(boot.ok, true, JSON.stringify(boot));
    assert.deepEqual(titles, [homeLineText(4), 'Daggerfall Online - loading data']);
    assert.equal(title, 'Daggerfall Online - loading data');
  } finally {
    if (had) Object.defineProperty(globalThis, 'document', had);
    else delete (/** @type {any} */ (globalThis)).document;
    _resetBusyForTests();
  }
});

test("a page back from the cache that the home cannot take yet says hello again after its backoff, and the session goes on", async () => {
  // its lease still lent, the vault away, a checkout that met another join: each closed 1013, try again later
  for (const why of ['lent', 'maintenance', 'stale']) {
    const { home, s, clk, lost, storage } = await booted();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    await flush();
    // another tab looked at the character while this page was away, and played nothing
    claimUnsent(storage, ID, 'other');
    home.again = [why];
    assert.deepEqual(await s.rejoin(), { ok: false, error: 'offline', again: true }, why);
    assert.equal(s.lost, null, why);
    assert.equal(home.last().closed?.code, 1013);
    assert.equal(ownsUnsent(storage, ID, MARK), false, "the device's copy is claimed only once the home lets a hello in");
    await clk.run(HOME_AGAIN_MS);
    assert.equal(home.sockets.length, 3, `${why}: said hello again after its backoff`);
    assert.deepEqual(home.last().sent.map((f) => f.t), ['hello']);
    assert.equal(home.last().closed, null);
    assert.equal(ownsUnsent(storage, ID, MARK), true, "the device's copy is this page's again");
    assert.equal((await s.checkpoint(saveOf({ level: 9 }))).ok, true);
    assert.equal(JSON.parse(home.text).level, 9);
    assert.deepEqual(lost, [], why);
  }
});

test("a page that went into the cache during an act says hello again until the home has the lease back, and the act ends", async () => {
  const { home, s, clk, lost } = await booted();
  /** @type {(v?: any) => void} */
  let release = () => {};
  const act = s.borrow(async (/** @type {any} */ at) => { await new Promise((r) => { release = r; }); return { ok: true, lease: at.lease }; });
  await flush();
  assert.equal(home.lent, 1, 'the lease is out for the act');
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  await flush();
  assert.deepEqual(await s.rejoin(), { ok: false, error: 'offline', again: true }, "the home lets no hello in while its lease is lent");
  release();
  await clk.run(HOME_AGAIN_MS + 2 * HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 4, 'each hello refused while the lease is out');
  assert.ok(home.sockets.slice(1).every((w) => w.closed?.code === 1013));
  assert.equal(home.got.filter((f) => f.t === 'acted').length, 0, 'the act says nothing on a socket it left');
  // the lend runs out and the home takes the lease back
  home.lent = null;
  await clk.run(4 * HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 5);
  assert.equal(home.last().closed, null);
  assert.deepEqual(await settled(act), { ok: true, lease: 'L1' });
  assert.equal(s.lost, null);
  assert.deepEqual(lost, []);
  assert.equal((await s.checkpoint(saveOf({ level: 9 }))).ok, true);
});

test("a hello again after a rejoin the home could not take yet still ends the session on another page's save", async () => {
  const { home, s, clk, lost, storage } = await booted();
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  await flush();
  claimUnsent(storage, ID, 'other');
  home.again = ['lent'];
  assert.deepEqual(await s.rejoin(), { ok: false, error: 'offline', again: true });
  // another page played the character before the home let this one in
  home.text = stampedText(saveOf({ level: 5 }), OTHER, 1);
  await clk.run(HOME_AGAIN_MS);
  assert.deepEqual(lost, ['seq']);
  assert.equal(s.lost, 'seq');
  assert.equal(home.last().closed?.reason, 'moved');
  assert.equal(ownsUnsent(storage, ID, MARK), false, "the other page's copy is not this page's to claim");
});

test("a page that goes into the cache again before its hello again says nothing, and its next rejoin is let in", async () => {
  const { home, s, clk, lost } = await booted();
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  await flush();
  home.again = ['lent'];
  assert.deepEqual(await s.rejoin(), { ok: false, error: 'offline', again: true });
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  assert.equal(s.lost, 'left');
  await clk.run(60_000);
  assert.equal(home.sockets.length, 2, 'no hello while the page is away');
  assert.deepEqual(await s.rejoin(), { ok: true, seq: 3 });
  assert.equal(home.sockets.length, 3);
  assert.deepEqual(lost, []);
});

test("a rejoin's hello again starts its backoff afresh, however long the drop before the leave had backed off", async () => {
  const { home, s, clk, lost } = await booted();
  home.again = ['lent', 'lent', 'lent', 'lent'];
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS + 2 * HOME_AGAIN_MS + 4 * HOME_AGAIN_MS + 8 * HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 5, 'four hellos refused, the backoff now at its most');
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  home.again = ['lent'];
  assert.deepEqual(await s.rejoin(), { ok: false, error: 'offline', again: true });
  assert.equal(home.sockets.length, 6);
  await clk.run(HOME_AGAIN_MS);
  assert.equal(home.sockets.length, 7, 'about a second on, as after a first drop');
  assert.equal(home.last().closed, null);
  assert.deepEqual(lost, []);
  assert.equal(s.lost, null);
});

test("a rejoin the home never answers, or whose socket never opens, still ends the session", async () => {
  {
    const { home, s, clk, lost } = await booted();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    await flush();
    home.hold.add('hello');
    const back = s.rejoin();
    await flush();
    await clk.run(HOME_ANSWER_MS);
    assert.deepEqual(await settled(back), { ok: false, error: 'offline' });
    assert.deepEqual(lost, ['offline']);
  }
  {
    const { home, s, clk, lost } = await booted();
    assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
    await flush();
    home.holdOpen = true;
    const back = s.rejoin();
    await flush();
    await clk.run(HOME_ANSWER_MS);
    assert.deepEqual(await settled(back), { ok: false, error: 'offline' });
    assert.equal(home.last().closed?.reason, 'late');
    assert.deepEqual(lost, ['offline']);
  }
});

test("a checkpoint of the save just written reads its idle key off the save, not its text, and skips as it did", async () => {
  const { home, s } = await booted();
  const snapOf = (/** @type {number} */ minutes, /** @type {number} */ yaw, /** @type {number} */ gold) => ({
    name: 'Ada', level: 2, goldPieces: gold, classicMinutes: minutes, worldMinutes: minutes * 2,
    pose: { yaw, pitch: 0.1, camera: { d: 1 }, crouching: false },
    survival: { lastMinute: minutes, rotMinutes: 1, thirst: 0.5, fed: 0.5, hunger: 3 },
    quest: { machine: { quests: [{ uid: 1, questName: 'Q', ownSecondsAt: minutes * 60 }] } },
    automap: { 'dungeon:1': { revealed: ['0:0'], lastVisited: minutes } },
  });
  const realParse = JSON.parse;
  let parsed = 0;
  // the sink's own order: the save written, then handed to the checkpoint in the same turn
  const checkpointOf = (/** @type {any} */ snap) => {
    const text = realmSaveWithHeld(snap, ['spoil.1']);
    JSON.parse = (/** @type {string} */ t, /** @type {any} */ r) => { if (t === text) parsed++; return realParse(t, r); };
    try { return s.checkpoint(text, { level: 2 }); } finally { JSON.parse = realParse; }
  };
  const sent = () => home.got.filter((f) => f.t === 'ck').length;
  assert.equal((await checkpointOf(snapOf(1, 0, 10))).ok, true);
  await flush();
  const before = sent();
  const idle = await s.idle(() => checkpointOf(snapOf(5, 1.5, 10)));
  assert.deepEqual([idle.ok, idle.idle], [true, true], 'the clock and the look moved, nothing else: the home keeps what it holds');
  assert.equal(sent(), before, 'and nothing is sent');
  assert.equal((await s.idle(() => checkpointOf(snapOf(6, 1.5, 11)))).ok, true);
  assert.ok(sent() > before, 'a changed save goes');
  assert.equal(JSON.parse(home.text).goldPieces, 11);
  assert.equal(parsed, 0, "no checkpoint parsed its save's text for its idle key");
});

test("through a home a checkpoint, a training and a lesson name the room the page stands in, and no other act does (mutants: the checkpoint's room; the act's)", async () => {
  setPracticeHome(true);
  setPracticeRoom(() => ({ status: 'open', room: 'world:10,20', layer: 2 }));
  try {
    const { home, s } = await booted();
    s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
    home.judge = () => ({ ok: true, set: {} });
    assert.equal((await s.act('master', { id: 3 })).ok, true);
    assert.equal((await s.act('lesson', { k: 3 })).ok, true);
    const frames = home.got.filter((f) => f.t !== 'hello');
    assert.deepEqual(frames.map((f) => [f.t, f.wr, f.ly]), [['ck', 'world:10,20', 2], ['do', undefined, undefined], ['ck', 'world:10,20', 2], ['do', 'world:10,20', 2]]);
  } finally {
    setPracticeRoom(null);
    setPracticeHome(false);
  }
});

test("an act the road's cell may seat says the page's place to the relay before each ask, and no other act does (mutants: the place unsaid; said once alone; said for every act)", async () => {
  let said = 0;
  setPracticeHome(true);
  setPracticeRoom(() => ({ status: 'open', room: 'world:10,20', sayWhere: () => { said++; } }));
  try {
    const { home, s, clk } = await booted();
    home.judge = () => ({ ok: true, set: {} });
    assert.equal((await s.act('master', { id: 3 })).ok, true);
    assert.equal(said, 0, 'an act with no seat on the road says nothing');
    // the home's cell trails the page: the judge asks again until the relay has told the cell the page said
    const answers = [{ ok: false, why: 'again' }, { ok: false, why: 'again' }, { ok: true, set: {} }];
    home.judge = () => answers.shift();
    const dos = () => home.got.filter((f) => f.t === 'do' && f.k === 'journey');
    const p = s.act('journey', { to: [420, 160], o: [200, 150], sp: 0, inn: 0, ship: 0, w: 0, i: '00000000000000a1' });
    await flush();
    assert.deepEqual([said, dos().length], [1, 1], 'said before the first ask');
    await clk.run(ACT_RETRY_MS);
    assert.deepEqual([said, dos().length], [2, 2], 'and before the next: a cell the relay held back is told by this pose');
    await clk.run(ACT_RETRY_MS * 2);
    assert.equal((await settled(p)).ok, true);
    assert.deepEqual([said, dos().length], [3, 3]);
    home.judge = () => ({ ok: true, set: {} });
    assert.equal((await s.act('journeyBack', { i: '00000000000000b2' })).ok, true);
    assert.equal(said, 4, 'a fare asked back is read by the cell too');
  } finally {
    setPracticeRoom(null);
    setPracticeHome(false);
  }
});

test("a realm act goes right after a checkpoint of the save as it stands, and the home's did answers it", async () => {
  const { home, s } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
  home.judge = (/** @type {any} */ f) => ({ ok: true, set: { masteredSkills: [f.a.id] } });
  assert.deepEqual(await s.act('master', { id: 3 }), { ok: true, set: { masteredSkills: [3] } });
  const frames = home.got.filter((f) => f.t !== 'hello');
  assert.deepEqual(frames.map((f) => f.t), ['ck', 'do']);
  assert.deepEqual(frames[1], { t: 'do', n: 1, k: 'master', a: { id: 3 }, m: MARK }, "the act carries the page's mark");
  assert.equal(JSON.parse(home.text).level, 9, 'the judge reads the save as it stood');
  assert.equal((await s.act('master', { id: 4 })).ok, true);
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => f.n), [1, 2], 'each act its own number');
  home.judge = () => ({ ok: false, why: 'Master Skills is off.' });
  assert.deepEqual(await settled(s.act('master', { id: 3 })), { ok: false, why: 'Master Skills is off.' });
  home.judge = () => ({ ok: true, set: [1] });
  assert.deepEqual(await s.act('master', { id: 3 }), { ok: true, set: {} }, 'a set that is no record sets nothing');
});

test("an act asked while a checkpoint waits on its answer goes right after the next checkpoint's parts", async () => {
  const { home, s } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
  home.hold.add('ck');
  const first = s.checkpoint(saveOf({ level: 8 }));
  await flush();
  const act = s.act('arcanePath', { id: 'warden' });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t !== 'hello').map((f) => f.t), ['ck'], 'the act waits for its checkpoint');
  home.hold.delete('ck');
  for (const f of home.got.filter((g) => g.t === 'ck')) home.last().send(JSON.stringify(f));
  assert.equal((await first).ok, true);
  assert.equal((await act).ok, true);
  assert.deepEqual(home.got.filter((f) => f.t !== 'hello').map((f) => `${f.t}${f.n}`), ['ck1', 'ck1', 'ck2', 'do1']);
  assert.equal(JSON.parse(home.text).level, 9);
});

test('an act held behind a checkpoint the home holds back still goes, on the save the home holds', async () => {
  const { home, s } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
  home.hold.add('ck');
  s.checkpoint(saveOf({ level: 8 }));
  await flush();
  const act = s.act('master', { id: 3 });
  await flush();
  home.hold.delete('ck');
  home.refuseOnce.push('held');
  for (const f of home.got.filter((g) => g.t === 'ck')) home.last().send(JSON.stringify(f));
  assert.equal((await act).ok, true);
  assert.deepEqual(home.got.filter((f) => f.t !== 'hello').map((f) => `${f.t}${f.n}`), ['ck1', 'ck1', 'do1']);
});

test('an act the home leaves unanswered is a timeout, and is never asked again: it may have landed; one too long is never sent (mutants: a timeout asked again)', async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  const p = s.act('master', { id: 3 });
  await flush();
  assert.equal(await settled(p), 'pending');
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
  assert.deepEqual(await s.act('master', { id: 'x'.repeat(ACT_FRAME_MAX) }), { ok: false, why: 'too-large' });
  await clk.run(HOME_ANSWER_MS + ACT_RETRY_MS * 16);
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'asked once');
});

test("an act asked with the socket away is asked again once it is back; with it away still, it is offline (mutants: offline never asked again)", async () => {
  const { home, s, clk } = await booted();
  home.last().drop();
  const p = s.act('master', { id: 3 });
  await flush();
  assert.equal(home.got.filter((f) => f.t === 'do').length, 0, 'nothing went');
  await clk.run(ACT_RETRY_MS * 3);
  assert.deepEqual(await settled(p), { ok: true, set: {} }, 'the hello again came first, and the ask went on it');
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1);
  home.holdOpen = true;
  home.last().drop();
  const q = s.act('master', { id: 4 });
  await clk.run(ACT_RETRY_MS * (2 ** ACT_RETRIES));
  assert.deepEqual(await settled(q), { ok: false, why: 'offline' });
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'still nothing sent');
});

test("no act while the lease is lent for another: it is asked again a few times, then the home's word stands", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('lend');
  s.transact(async () => ({ ok: true }));
  await flush();
  const p = s.act('master', { id: 3 });
  await clk.run(ACT_RETRY_MS * (2 ** ACT_RETRIES));
  assert.deepEqual(await settled(p), { ok: false, why: 'busy' });
  assert.equal(home.got.filter((f) => f.t === 'do').length, 0);
});

test('an act asked while another waits on its answer goes once that one is settled: the home judges one at a time', async () => {
  const { home, s } = await booted();
  home.hold.add('do');
  const first = s.act('master', { id: 3 });
  const second = s.act('master', { id: 4 });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => f.n), [1], 'the second waits for the first');
  home.last().say({ t: 'did', n: 1, m: MARK, ok: true, set: { masteredSkills: [3] } });
  assert.deepEqual(await settled(first), { ok: true, set: { masteredSkills: [3] } });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => [f.n, f.a.id]), [[1, 3], [2, 4]]);
  home.last().say({ t: 'did', n: 2, m: MARK, ok: false, why: 'Master Skills is off.' });
  assert.deepEqual(await settled(second), { ok: false, why: 'Master Skills is off.' });
});

test("THE PAID RACE: a second paid act asked before the first is answered goes on the purse the first one paid - with 300,000 gold and both paths, the arcane reset then the martial reset: the first lands and pays, the judge refuses the second (mutants: the page's half run after the next act's checkpoint)", async () => {
  const { home, s } = await booted();
  const e = {
    _online: true, career: { primarySkills: [], majorSkills: [], minorSkills: [] }, skills: Array(35).fill(30), skillUses: Array(35).fill(0),
    masteredSkills: [], arcanePath: 'warden', martialPath: 'ranger', goldPieces: 300000, items: [],
  };
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ goldPieces: e.goldPieces, arcanePath: e.arcanePath, martialPath: e.martialPath })); });
  /** @type {number[]} the purse each act's checkpoint carried to the judge */
  const seen = [];
  /** @type {unknown[]} the arcane path each act's checkpoint carried: the page's half writes it, not the change */
  const paths = [];
  // the reset's gold is the home's numbered change, which the session places on the character as it comes
  setActHome(s, e);
  s.onChange = (/** @type {any} */ ch) => { placeChange(e, ch); };
  home.judge = (/** @type {any} */ f) => {
    const purse = JSON.parse(home.text).goldPieces;
    seen.push(purse);
    paths.push(JSON.parse(home.text).arcanePath);
    if (purse < SPEC_RESET_GOLD) return { ok: false, why: `Resetting costs 200,000 gold. You have ${purse.toLocaleString('en-US')}.` };
    return { ok: true, set: f.a.family === 'arcane' ? { arcanePath: null, pathPrompted: true } : { martialPath: null, martialPrompted: true }, own: { c: -SPEC_RESET_GOLD } };
  };
  try {
    const arcane = s.act('specReset', { family: 'arcane' }, actSettle(e, 'specReset', { family: 'arcane' }));
    const martial = s.act('specReset', { family: 'martial' }, actSettle(e, 'specReset', { family: 'martial' }));
    assert.deepEqual(await settled(arcane), { ok: true, text: 'Warden is reset.' });
    assert.deepEqual(await settled(martial), { ok: false, text: 'Resetting costs 200,000 gold. You have 100,000.' });
    assert.deepEqual(seen, [300000, 100000], "the second act's checkpoint carried what the first one paid");
    assert.deepEqual(paths, ['warden', null], "the second act's checkpoint went after the first one's page half ran");
    assert.deepEqual([e.goldPieces, e.arcanePath, e.martialPath], [100000, null, 'ranger'], 'one reset, paid once');
  } finally { setActHome(null); }
});

test("THE PAID RACE past the act's clock: the arcane reset's answer comes 23.5 s on, after the act timed out; the martial reset asked meanwhile is held until it comes, so the judge reads what the first one paid - one reset lands, 200,000 paid once (mutants: the next act not waiting for a late answer)", async () => {
  const { home, s, clk } = await booted();
  const e = {
    _online: true, career: { primarySkills: [], majorSkills: [], minorSkills: [] }, skills: Array(35).fill(30), skillUses: Array(35).fill(0),
    masteredSkills: [], arcanePath: 'warden', martialPath: 'ranger', goldPieces: 300000, items: [],
  };
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ goldPieces: e.goldPieces, arcanePath: e.arcanePath, martialPath: e.martialPath })); });
  /** @type {number[]} the purse each act's checkpoint carried to the judge */
  const seen = [];
  home.judge = (/** @type {any} */ f) => {
    const purse = JSON.parse(home.text).goldPieces;
    seen.push(purse);
    if (purse < SPEC_RESET_GOLD) return { ok: false, why: `Resetting costs 200,000 gold. You have ${purse.toLocaleString('en-US')}.` };
    return { ok: true, set: f.a.family === 'arcane' ? { arcanePath: null, pathPrompted: true } : { martialPath: null, martialPrompted: true }, own: { n: 1, c: -SPEC_RESET_GOLD } };
  };
  setActHome(s, e);
  s.onChange = (/** @type {any} */ ch) => { placeChange(e, ch); };
  // the home keeps the arcane reset (its judge read 300,000), and its answer is slow
  home.hold.add('do');
  const arcane = s.act('specReset', { family: 'arcane' }, actSettle(e, 'specReset', { family: 'arcane' }));
  await flush();
  const first = home.got.find((f) => f.t === 'do');
  const kept = home.judge(first);
  home.hold.delete('do');
  await clk.run(ACT_ANSWER_MS + 500);
  assert.deepEqual(await settled(arcane), { ok: false, text: 'The realm has not answered yet. Wait before you try again.' });
  const martial = s.act('specReset', { family: 'martial' }, actSettle(e, 'specReset', { family: 'martial' }));
  await clk.run(23_500 - ACT_ANSWER_MS - 500);
  assert.equal(await settled(martial), 'pending', 'held while the first one is not answered');
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'never sent meanwhile');
  home.last().say({ t: 'did', n: first.n, m: MARK, ...kept });
  await flush();
  assert.deepEqual(await settled(martial), { ok: false, text: 'Resetting costs 200,000 gold. You have 100,000.' });
  assert.deepEqual(seen, [300000, 100000], "the second act's checkpoint carried what the first one paid");
  assert.deepEqual([e.goldPieces, e.arcanePath, e.martialPath], [100000, null, 'ranger'], 'one reset, paid once');
  setActHome(null);
});

test("an act's clock starts once nothing is ahead of its frame: a checkpoint's parts sent first are answered first, and the whole wait has its bound (mutants: the clock from the ask)", async () => {
  const { home, s, clk } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
  home.hold.add('ck');
  home.hold.add('do');
  const p = s.act('master', { id: 3 });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t !== 'hello').map((f) => f.t), ['ck', 'do'], 'the parts, then the act');
  await clk.run(ACT_ANSWER_MS + 2000);
  assert.equal(await settled(p), 'pending', 'a big save on a slow link: the act waits behind its parts');
  const ck = home.got.find((f) => f.t === 'ck');
  home.last().say({ t: 'ckd', n: ck.n });
  await clk.run(ACT_ANSWER_MS - 1000);
  assert.equal(await settled(p), 'pending', 'its own clock runs from there');
  home.last().say({ t: 'did', n: 1, m: MARK, ok: true, set: {} });
  assert.deepEqual(await settled(p), { ok: true, set: {} });
  const q = s.act('master', { id: 4 });
  await flush();
  await clk.run(ACT_WAIT_MAX_MS - 100);
  assert.equal(await settled(q), 'pending');
  await clk.run(200);
  assert.deepEqual(await settled(q), { ok: false, why: 'timeout' }, 'a checkpoint never answered: the bound');
});

test("a checkpoint ahead of the act that the home refuses starts the act's own clock, as its yes does (mutants: the clock started by a ckd alone)", async () => {
  const { home, s, clk } = await booted();
  s.saveAsItGoes(() => { s.checkpoint(saveOf({ level: 9 })); });
  home.hold.add('ck');
  home.hold.add('do');
  const p = s.act('master', { id: 3 });
  await flush();
  const ck = home.got.find((f) => f.t === 'ck');
  await clk.run(ACT_ANSWER_MS + 2000);
  assert.equal(await settled(p), 'pending');
  home.last().say({ t: 'no', why: 'held', n: ck.n });
  await clk.run(ACT_ANSWER_MS - 1000);
  assert.equal(await settled(p), 'pending', 'its own clock runs from the refusal');
  await clk.run(2000);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' }, 'well inside the whole bound');
});

test("a session that ends lets its unanswered act go: no more asks of the home, and no wait left set (mutants: the act kept past the session's end)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  const p = s.act('master', { id: 3 });
  await flush();
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
  await clk.run(ACT_RETRY_MS);
  assert.equal(home.got.filter((f) => f.t === 'last').length, 2, 'asked on its backoff');
  s.abandon('test');
  const waits = clk.set();
  await clk.run(HOME_AGAIN_MAX_MS * 4);
  assert.equal(clk.set(), waits, 'no wait set after the end');
  assert.equal(home.got.filter((f) => f.t === 'last').length, 2);
  assert.deepEqual(await settled(s.act('master', { id: 4 })), { ok: false, why: 'offline' });
});

test("an act asked while a checkpoint's parts wait on their answer goes at once, and its clock waits for that answer (mutants: the clock from the ask)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('ck');
  home.hold.add('do');
  const first = s.checkpoint(saveOf({ level: 8 }));
  await flush();
  const p = s.act('master', { id: 3 });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t !== 'hello').map((f) => f.t), ['ck', 'do'], 'no checkpoint of its own: the act goes at once');
  await clk.run(ACT_ANSWER_MS + 2000);
  assert.equal(await settled(p), 'pending', 'the parts that went first are answered first');
  home.last().say({ t: 'ckd', n: home.got.find((f) => f.t === 'ck').n });
  assert.equal((await settled(first)).ok, true);
  await clk.run(ACT_ANSWER_MS - 1000);
  assert.equal(await settled(p), 'pending', 'its own clock runs from there');
  await clk.run(2000);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
});

test("a late did is kept by its number: the page's half runs for it, and the next act waits for it; past ACT_WAIT_MAX_MS the next act is never sent, and the one after waits still (mutants: the late did dropped; the next act not waiting; the next act sent past its wait)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  /** @type {any[]} */
  const told = [];
  const settle = (/** @type {any} */ r, /** @type {boolean} */ late) => { told.push([r, late]); return r; };
  const dos = () => home.got.filter((f) => f.t === 'do').map((f) => f.n);
  const p = s.act('master', { id: 3 }, settle);
  await flush();
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
  const next = s.act('master', { id: 4 });
  await clk.run(ACT_WAIT_MAX_MS - 100);
  assert.deepEqual(dos(), [1], 'the next act waits for the late answer');
  home.last().say({ t: 'did', n: 1, m: MARK, ok: true, set: { masteredSkills: [3] } });
  await flush();
  assert.deepEqual(told, [[{ ok: false, why: 'timeout' }, false], [{ ok: true, set: { masteredSkills: [3] } }, true]]);
  assert.deepEqual(dos(), [1, 2], 'then it goes');
  home.last().say({ t: 'did', n: 2, m: MARK, ok: true, set: {} });
  assert.equal((await settled(next)).ok, true);
  // one whose late answer does not come holds the next act ACT_WAIT_MAX_MS, and that act is never sent
  const lost = s.act('master', { id: 5 }, settle);
  await flush();
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(lost), { ok: false, why: 'timeout' });
  const after = s.act('master', { id: 6 });
  await clk.run(ACT_WAIT_MAX_MS - 100);
  assert.equal(await settled(after), 'pending');
  await clk.run(200);
  assert.deepEqual(await settled(after), { ok: false, why: 'unanswered' });
  assert.deepEqual(dos(), [1, 2, 3], 'never sent');
  const third = s.act('master', { id: 7 });
  await flush();
  assert.deepEqual(dos(), [1, 2, 3], 'the one after waits still');
  home.last().say({ t: 'did', n: 3, m: MARK, ok: true, set: { masteredSkills: [5] } });
  await flush();
  assert.deepEqual(told.at(-1), [{ ok: true, set: { masteredSkills: [5] } }, true]);
  assert.deepEqual(dos(), [1, 2, 3, 4], 'then it goes');
  home.last().say({ t: 'did', n: 4, m: MARK, ok: true, set: {} });
  assert.equal((await settled(third)).ok, true);
});

test("an act whose answer does not come: the page asks the home whether it kept it, at once on the live socket and on a backoff that doubles to HOME_AGAIN_MAX_MS, until the home says; unkept ends it, and the next act goes (mutants: no ask on the live socket; the backoff not doubling; the backoff not capped)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  /** @type {any[]} */
  const told = [];
  const settle = (/** @type {any} */ r, /** @type {boolean} */ late) => { told.push([r, late]); return r; };
  const p = s.act('master', { id: 3 }, settle);
  await flush();
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
  const lasts = () => home.got.filter((f) => f.t === 'last');
  assert.deepEqual(lasts(), [{ t: 'last', m: MARK, n: 1 }], 'asked at once');
  // the judge holds the act, so the home says nothing yet; with rand at 0.5 each wait is the backoff's own
  let asks = 1;
  for (const wait of [ACT_RETRY_MS, ACT_RETRY_MS * 2, ACT_RETRY_MS * 4, ACT_RETRY_MS * 8, HOME_AGAIN_MAX_MS, HOME_AGAIN_MAX_MS]) {
    await clk.run(wait - 100);
    assert.equal(lasts().length, asks, `not before ${wait}`);
    await clk.run(100);
    assert.equal(lasts().length, ++asks, `asked again after ${wait}`);
  }
  const next = s.act('master', { id: 4 });
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => f.n), [1], 'no act goes meanwhile');
  // the home let it go unwritten: the next ask hears that it was not kept
  home.judging.delete(1);
  await clk.run(HOME_AGAIN_MAX_MS);
  assert.deepEqual(told.at(-1), [{ ok: false, why: 'unkept' }, true]);
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => f.n), [1, 2], 'then the next act goes');
  home.last().say({ t: 'did', n: 2, m: MARK, ok: true, set: {} });
  assert.equal((await settled(next)).ok, true);
  const said = lasts().length;
  await clk.run(HOME_AGAIN_MAX_MS * 3);
  assert.equal(lasts().length, said, 'answered: asked no more');
});

test("a late did reaches the window that asked, through the page's door: the window shows it and the HUD does not; every act waits for it meanwhile (mutants: the late answer kept from the window; a second act sent)", async () => {
  const { home, s, clk } = await booted();
  setActHome(s);
  try {
    home.hold.add('do');
    const skills = Array(35).fill(30);
    skills[3] = 100;
    skills[4] = 100;
    const e = { _online: true, career: { primarySkills: [3, 4], majorSkills: [], minorSkills: [] }, skills, skillUses: Array(35).fill(5), masteredSkills: [] };
    /** @type {any[]} */
    const shown = [];
    const p = doAct(e, 'master', { id: 3 }, { shown: () => true, onLate: (out) => { shown.push(out); return true; } });
    await flush();
    await clk.run(ACT_ANSWER_MS);
    assert.deepEqual(await settled(p), { ok: false, text: 'The realm has not answered yet.' });
    assert.equal(actWaiting(), true, 'every act button waits for the late answer');
    const second = await settled(doAct(e, 'master', { id: 4 }));
    assert.deepEqual(second, { ok: false, text: 'Wait for the realm to answer your last change.' });
    assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'and no act goes');
    home.last().say({ t: 'did', n: 1, m: MARK, ok: true, set: { masteredSkills: [3] } });
    await flush();
    assert.deepEqual(shown, [{ ok: true, text: `${SKILL_NAMES[3]} mastered: it can now pass 100.` }]);
    assert.deepEqual(e.masteredSkills, [3]);
    assert.equal(actWaiting(), false);
  } finally { setActHome(null); }
});

test("an act that landed while the socket was away: back on a new socket the page asks the home for its last did, and takes a did only with its own mark - a reload's numbers start again (mutants: no ask after the hello; another page's did taken)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  /** @type {any[]} */
  const late = [];
  const settle = (/** @type {any} */ r, /** @type {boolean} */ isLate) => { if (isLate) late.push(r); return r; };
  const p = s.act('master', { id: 3 }, settle);
  await flush();
  const asked = home.got.find((f) => f.t === 'do');
  // the home keeps the act, and the socket drops before its did comes
  home.lastDid = { t: 'did', n: asked.n, m: MARK, ok: true, set: { masteredSkills: [3] } };
  home.last().drop();
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' }, 'its frame went: it may have landed');
  await clk.run(HOME_AGAIN_MS * 2);
  assert.deepEqual(home.got.filter((f) => f.t === 'last'), [{ t: 'last', m: MARK, n: asked.n }], 'the hello again asks for it');
  assert.deepEqual(late, [{ ok: true, set: { masteredSkills: [3] } }]);
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'never asked twice');
  // the guard: a did for the same number under another page's mark is not this page's
  const q = s.act('master', { id: 4 }, settle);
  await flush();
  const n = home.got.filter((f) => f.t === 'do').at(-1).n;
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(q), { ok: false, why: 'timeout' });
  home.last().say({ t: 'did', n, m: OTHER, ok: true, set: { masteredSkills: [9] } });
  await flush();
  assert.equal(late.length, 1, "another page's did answers nothing here");
  home.last().say({ t: 'did', n, m: MARK, ok: true, set: { masteredSkills: [4] } });
  await flush();
  assert.deepEqual(late.at(-1), { ok: true, set: { masteredSkills: [4] } });
});

test("a page back on a new socket asks whether the home kept its act at once, not at the backoff's next turn (mutants: no ask after the hello)", async () => {
  const { home, s, clk } = await booted();
  home.hold.add('do');
  /** @type {any[]} */
  const late = [];
  const p = s.act('master', { id: 3 }, (r, isLate) => { if (isLate) late.push(r); return r; });
  await flush();
  await clk.run(ACT_ANSWER_MS);
  assert.deepEqual(await settled(p), { ok: false, why: 'timeout' });
  // asked at once and after 1, 3, 7 and 15 seconds: the next ask is 15 seconds on
  await clk.run(ACT_RETRY_MS * 15 + 100);
  assert.equal(home.got.filter((f) => f.t === 'last').length, 5);
  home.judging.delete(1);
  home.lastDid = { t: 'did', n: 1, m: MARK, ok: true, set: { masteredSkills: [3] } };
  home.last().drop();
  await clk.run(HOME_AGAIN_MS + 100);
  assert.equal(home.sockets.length, 2);
  assert.deepEqual(home.last().sent.filter((f) => f.t === 'last'), [{ t: 'last', m: MARK, n: 1 }], 'asked on the new socket at once');
  assert.deepEqual(late, [{ ok: true, set: { masteredSkills: [3] } }]);
});

test("an act the home did not keep is asked again after a backoff, a few times at most and well under the home's minute; a judge's own refusal is final (mutants: never asked again; asked again without end; words asked again)", async () => {
  const { home, s, clk } = await booted();
  assert.ok((1 + ACT_RETRIES) * 5 <= ACTS_PER_MINUTE, "an act's asks are a few of the home's minute");
  const answers = [{ ok: false, why: 'busy' }, { ok: false, why: 'judge' }, { ok: true, set: { masteredSkills: [3] } }];
  home.judge = () => answers.shift();
  const dos = () => home.got.filter((f) => f.t === 'do');
  const p = s.act('master', { id: 3 });
  await flush();
  assert.equal(dos().length, 1);
  await clk.run(ACT_RETRY_MS - 300);
  assert.equal(dos().length, 1, 'a backoff first');
  await clk.run(300);
  assert.equal(dos().length, 2);
  await clk.run(ACT_RETRY_MS * 2);
  assert.deepEqual(await settled(p), { ok: true, set: { masteredSkills: [3] } });
  assert.deepEqual(dos().map((f) => f.n), [1, 2, 3], 'each ask its own number');
  home.judge = () => ({ ok: false, why: 'busy' });
  const q = s.act('master', { id: 4 });
  await flush();
  assert.equal(dos().length, 4);
  // with rand at 0.5 each wait is the backoff's own: 1, 2 and 4 seconds
  for (const [i, wait] of [ACT_RETRY_MS, ACT_RETRY_MS * 2, ACT_RETRY_MS * 4].entries()) {
    await clk.run(wait - 100);
    assert.equal(dos().length, 4 + i, `not before ${wait}`);
    await clk.run(100);
    assert.equal(dos().length, 5 + i, `asked again after ${wait}`);
  }
  assert.deepEqual(await settled(q), { ok: false, why: 'busy' });
  assert.equal(dos().length, 3 + 1 + ACT_RETRIES);
  await clk.run(ACT_RETRY_MS * 16);
  assert.equal(dos().length, 3 + 1 + ACT_RETRIES, 'then it stops');
  home.judge = () => ({ ok: false, why: 'Master Skills is off.' });
  assert.deepEqual(await settled(s.act('master', { id: 3 })), { ok: false, why: 'Master Skills is off.' });
  await clk.run(ACT_RETRY_MS * 16);
  assert.equal(dos().length, 3 + 1 + ACT_RETRIES + 1, 'asked once');
  // a frame, a save or a size the home refused is refused again: asked once, with the save once
  for (const why of ['shape', 'size', 'save', 'error']) {
    const before = dos().length;
    home.judge = () => ({ ok: false, why });
    assert.deepEqual(await settled(s.act('master', { id: 3 })), { ok: false, why }, why);
    await clk.run(ACT_RETRY_MS * 16);
    assert.equal(dos().length, before + 1, `${why} asked once`);
  }
});

test("the server's fields a checkpoint's answer tells reach the player, and the world's session is the acts' door", async () => {
  const home = fakeHome();
  const boot = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  const skills = Array(35).fill(30);
  skills[3] = 100;
  const entity = { _online: true, arcanePath: 'nonsense', masteredSkills: [], loanAmnesty: 0, career: { primarySkills: [3], majorSkills: [], minorSkills: [] }, skills, skillUses: Array(35).fill(5) };
  const s = createRealmSession({ io: null, id: ID, lease: boot.lease, seq: boot.seq, gzip: boot.gzip, onLost: () => {} }, { entity });
  home.ckSet = { arcanePath: null, masteredSkills: [1, 'x', 2], loanAmnesty: 2, goldPieces: 9e9 };
  assert.equal((await s.checkpoint(saveOf())).ok, true);
  assert.deepEqual([entity.arcanePath, entity.masteredSkills, entity.loanAmnesty, 'goldPieces' in entity], [null, [1, 2], 2, false]);
  home.ckSet = null;
  home.judge = (/** @type {any} */ f) => ({ ok: true, set: { masteredSkills: [1, 2, f.a.id] } });
  assert.deepEqual(await doAct(entity, 'master', { id: 3 }), { ok: true, text: `${SKILL_NAMES[3]} mastered: it can now pass 100.` });
  assert.equal(home.got.find((f) => f.t === 'do')?.m, boot.lease.slice('home.'.length), "the act carries the boot's mark");
  assert.deepEqual([entity.masteredSkills, entity.skillUses[3]], [[1, 2, 3], 0]);
  assert.deepEqual(home.got.filter((f) => f.t === 'do').map((f) => [f.k, f.a]), [['master', { id: 3 }]]);
  // a join's session: the acts run on the page
  createRealmSession({ io: null, id: ID, lease: 'L9', seq: 1, gzip: false, onLost: () => {} });
  const offline = { ...entity, masteredSkills: [], skillUses: Array(35).fill(5) };
  assert.equal((await doAct(offline, 'master', { id: 3 })).ok, true);
  assert.equal(home.got.filter((f) => f.t === 'do').length, 1, 'nothing more asked of the home');
  await s.leave();
});

// a mutant that asks an act again without end stalls this test on real waits: the limit fails it instead
test('the held waits the home tells: with the ready, with each answer, and with the ready of a hello again', { timeout: 10_000 }, async () => {
  const home = fakeHome();
  home.w = { night: 300 };
  const { s, boot, clk } = await booted({ home });
  assert.deepEqual(boot.waits, { night: 300 }, "the boot's ready");
  /** @type {unknown[]} */
  const told = [];
  s.onHeldWaits = (/** @type {unknown} */ w) => { told.push(w); };
  home.w = { night: 240, train: 30 };
  assert.equal((await s.checkpoint(saveOf({ level: 3 }))).ok, true);
  home.w = null;
  assert.equal((await s.act('master', { id: 3 })).ok, true);
  home.judge = () => ({ ok: false, why: 'early', w: { train: 20 } });
  assert.equal((await s.act('master', { id: 3 })).ok, false);
  home.w = { night: 100 };
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS);
  await flush();
  assert.equal(home.sockets.length, 2);
  assert.deepEqual(told, [{ night: 240, train: 30 }, null, { train: 20 }, { night: 100 }], 'an answer that tells none opens them all');
  await s.leave();
});

test("the page's held waits: the boot's ready tells them as its session starts, each answer anew, and a new session none", async () => {
  const home = fakeHome();
  home.w = { night: 300 };
  const boot = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  const left = () => ['night', 'train'].map((k) => Math.ceil(heldWaitMs(/** @type {any} */ (k)) / 1000));
  tellHeldWaits({ train: 50 });
  const s = createRealmSession({ io: null, id: ID, lease: boot.lease, seq: boot.seq, gzip: boot.gzip, onLost: () => {} });
  assert.deepEqual(left(), [300, 0], "the ready's waits, and none from before");
  home.w = { train: 30 };
  assert.equal((await s.checkpoint(saveOf())).ok, true);
  assert.deepEqual(left(), [0, 30], "a checkpoint's answer tells them anew");
  createRealmSession({ io: null, id: ID, lease: 'L9', seq: 1, gzip: false, onLost: () => {} });
  assert.deepEqual(left(), [0, 0], "a join's session: every wait open");
  await s.leave();
});

test('the page applies each change the home tells once and in order, holds one that comes early, and skips when told to (mutants: a change applied twice; one applied out of order)', async () => {
  const home = fakeHome();
  home.tn = 4;
  const { s } = await booted({ home });
  assert.equal(s.ca, 4, "the boot's save holds each change up to the ready's");
  /** @type {number[]} */
  const got = [];
  s.onChange = (/** @type {any} */ ch) => { got.push(ch.n); };
  const say = (/** @type {any} */ f) => home.last().say(f);
  say({ t: 'own', n: 4, u: { 21: 1 } });
  say({ t: 'own', n: 6, u: { 21: 1 } });
  assert.deepEqual(got, [], 'one it holds, and one that comes early');
  say({ t: 'own', n: 5, u: { 21: 2 } });
  assert.deepEqual(got, [5, 6], 'the gap filled, in order');
  say({ t: 'own', n: 5, u: { 21: 2 } });
  assert.deepEqual(got, [5, 6], 'once');
  say({ t: 'own', n: 9, all: true });
  assert.deepEqual([s.ca, got.length], [9, 2], 'a skip applies nothing');
  say({ t: 'own', n: 10, u: { 21: 0 } });
  assert.deepEqual([s.ca, got.length], [10, 2], 'a change it cannot read moves the count and nothing else');
  say({ t: 'own', evs: [{ k: 'use', u: { 21: 1 } }] });
  assert.equal(s.ca, 10, "the game server's events, as a socket that asked hears them, are no change");
  await s.leave();
});

test('a checkpoint names the last change applied when its save was taken, though a change comes before it is sent (mutants: ca read at the send)', async () => {
  const { home, s } = await booted();
  home.hold.add('ck');
  const first = s.checkpoint(saveOf({ level: 3 }));
  await flush();
  const queued = s.checkpoint(saveOf({ level: 4 }));
  await flush();
  home.last().say({ t: 'own', n: 1, u: { 21: 1 } });
  assert.equal(s.ca, 1);
  home.hold.delete('ck');
  const held = home.got.filter((f) => f.t === 'ck');
  home.got.length = 0;
  for (const f of held) home.last().send(JSON.stringify(f));
  assert.equal((await first).ok, true);
  assert.equal((await queued).ok, true);
  assert.deepEqual([...held, ...home.got].filter((f) => f.t === 'ck').map((f) => [f.n, f.ca]), [[1, 0], [1, 0], [2, 0]]);
  home.got.length = 0;
  assert.equal((await s.checkpoint(saveOf({ level: 5 }))).ok, true);
  assert.deepEqual(home.got.filter((f) => f.t === 'ck').map((f) => f.ca), [1]);
  await s.leave();
});

test('a hello again names the last change the page applied, and the home tells it each one after', async () => {
  const { home, s, clk } = await booted();
  home.last().say({ t: 'own', n: 1, u: { 21: 1 } });
  home.last().drop(1006);
  await clk.run(HOME_AGAIN_MS);
  await flush();
  assert.deepEqual(home.got.filter((f) => f.t === 'hello').map((f) => f.ca), [undefined, 1]);
  /** @type {number[]} */
  const got = [];
  s.onChange = (/** @type {any} */ ch) => { got.push(ch.n); };
  home.last().say({ t: 'own', n: 2, u: { 21: 1 } });
  assert.deepEqual(got, [2]);
  await s.leave();
});

test("the world's session places each change the home tells on the player as the home placed it", async () => {
  const home = fakeHome();
  const boot = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  const entity = { skills: [], skillUses: [], masteredSkills: [], _online: true };
  entity.skills[21] = 40;
  entity.skillUses[21] = 2;
  const s = createRealmSession({ io: null, id: ID, lease: boot.lease, seq: boot.seq, gzip: boot.gzip, onLost: () => {} }, { entity });
  home.last().say({ t: 'own', n: 1, u: { 21: 3 } });
  home.last().say({ t: 'own', n: 2, d: { 21: -1 } });
  assert.equal(entity.skillUses[21], 4);
  await s.leave();
});

test('a sentence the home passed while its page was away lands on the player: the court\'s exit, then the home\'s standing (mutants: the sentence not heard)', async (t) => {
  const home = fakeHome();
  const boot = await openRealmBoot({ io: ioOf(fakeAccount()), id: ID }, { params: new URLSearchParams(`${CHAR_HOME_PARAM}=1&server=${RELAY}`), WS: home.WS });
  const entity = { skills: [], skillUses: [], masteredSkills: [], _online: true, health: 1, maxHealth: 30, legalRep: { 5: -20 }, regionConditions: { 5: { severePunishmentFlags: 0, banishedUntil: null } } };
  const s = createRealmSession({ io: null, id: ID, lease: boot.lease, seq: boot.seq, gzip: boot.gzip, onLost: () => {} }, { entity });
  holdGroups(['law']);
  t.after(() => holdGroups([]));
  home.last().say({ t: 'sentenced', cr: { o: 'banished', f: 0, d: 0, m: 240, rg: 5, bu: 77_777, c: 6, fr: -20 }, set: { legalRep: { 5: -26 } } });
  assert.deepEqual([entity.regionConditions[5].banishedUntil, entity.legalRep[5], entity.health], [77_777, -26, 30]);
  await s.leave();
});

test('a court act\'s record rides its answer (`cr`), a record that is no object is dropped (mutants: the record not carried)', async () => {
  const { home, s } = await booted();
  home.hold.add('do');
  const p = s.act('master', { id: 3 });
  await flush();
  home.last().say({ t: 'did', n: 1, m: MARK, ok: true, set: {}, cr: { c: 12, y: 2, f: 100, d: 4 } });
  assert.deepEqual(await settled(p), { ok: true, set: {}, cr: { c: 12, y: 2, f: 100, d: 4 } });
  await flush();
  const q = s.act('master', { id: 4 });
  await flush();
  home.last().say({ t: 'did', n: 2, m: MARK, ok: true, set: {}, cr: [1, 2] });
  assert.deepEqual(await settled(q), { ok: true, set: {} });
});

test("a roll's answer hands on the counter's terms and the searches' outcomes the home named, and the page lays the terms on the building it trades in (mutants: the terms or the outcomes dropped)", async () => {
  const { setStockHome, stockLeft, stockEnter, stockMount, stockFor } = await import('../../src/systems/stockLists.js');
  const { home, s } = await booted();
  home.hold.add('roll');
  const SEAT = 'interior:m4646.7';
  /** The home's `rolled` to the last roll the page sent. @param {any} frame */
  const rolled = async (frame) => {
    await flush();
    const f = home.got.findLast((/** @type {any} */ g) => g.t === 'roll');
    home.last().say({ t: 'rolled', q: f.q, ...frame });
  };
  let r = s.roll([{ k: 'search', i: 0, sk: 'chest' }], 'male');
  await rolled({ ok: true, seat: SEAT, ls: [[]], os: ['foe'], qy: 12, pa: 940 });
  assert.deepEqual(await r, { ok: true, seat: SEAT, ls: [[]], os: ['foe'], qy: 12, pa: 940 });
  r = s.roll([{ k: 'shelf', i: 0 }], 'male');
  await rolled({ ok: true, seat: SEAT, ls: [[]], qy: 12, pa: 9.5 });
  assert.deepEqual(await r, { ok: true, seat: SEAT, ls: [[]] }, 'terms the home did not name whole are not made up');
  r = s.roll([{ k: 'shelf', i: 0 }], 'male');
  await rolled({ ok: false, why: 'seat' });
  assert.deepEqual(await r, { ok: false, why: 'seat' });
  // the stock asks through this session, as the page does: the terms land on the building
  const building = { buildingType: 1, quality: 17, regionIndex: 17 };
  setStockHome(s, { gender: 'male' }, { later: (fn) => (fn(), () => {}) });
  try {
    stockEnter(SEAT, building);
    stockMount({ shelves: [{}] }, { shop: true });
    stockFor({ k: 'shelf', i: 0 });
    await rolled({ ok: true, seat: SEAT, ls: [[]], qy: 12, pa: 940 });
    await flush();
    assert.deepEqual([building.quality, /** @type {any} */ (building).priceIndex], [12, 940]);
  } finally {
    stockLeft(s);
  }
});

for (const [where, x, y] of /** @type {const} */ ([['in the Bay', 412, 188], ['past the Bay', -120, 640]])) {
  test(`the character's own nodes ${where}: the page asks its rolls, hears them, and asks a roll's voucher by its number (mutants: the page's session)`, async () => {
    const { home, s } = await booted();
    const heard = /** @type {any[]} */ ([]);
    s.onSpawns = (/** @type {any} */ frame) => heard.push(frame);
    s.askSpawns();
    assert.deepEqual(home.got.at(-1), { t: 'spawn' });
    const told = { t: 'spawns', at: [x, y], r: [[x, y, 20500, 8, 7]] };
    home.last().say(told);
    assert.deepEqual(heard, [told]);
    const roll = { x, y, d: 20500, w: 8 };
    const asked = s.vouch(roll);
    const ask = home.got.at(-1);
    assert.deepEqual({ ...ask, q: 0 }, { t: 'vouch', q: 0, ...roll });
    home.last().say({ t: 'vouched', q: ask.q + 1, v: 'another ask' });
    home.last().say({ t: 'vouched', q: ask.q, v: 'the voucher' });
    assert.deepEqual(await asked, { ok: true, v: 'the voucher' });
    const refused = s.vouch(roll);
    home.last().say({ t: 'vouched', q: home.got.at(-1).q, why: 'gone' });
    assert.deepEqual(await refused, { ok: false, why: 'gone' });
  });
}
