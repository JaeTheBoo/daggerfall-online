// A death's toll is the server's word. The game server calls a death and tells the character's home; the home takes a
// tenth of the purse it holds at once, as a numbered change, and the page places that change and says it, taking none
// of its own. A second death pays again, a rise the server refuses is a fresh death, a Resurrect the server heard gives
// the toll back, and a death the server did not hear costs nothing. Over the real game server's count, the real home
// on the real vault, and the page's real session, death screen and respawn.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';
import { RoomVitals, VIT_RISE_MS, VIT_UNRISEN_MS } from '../../game-server/src/seatVitals.js';
import { stockSheet } from '../../game-server/src/character.js';
import { openRealmBoot as hostBoot, createRealmSession as hostSession } from '../../src/scenes/realmHomeHost.js';
import { applyDeathPenalty, deathChangeTold, deathHomeHeld, setDeathHome, stateDeathLoss, statedDeathLoss, DEATH_TOLL_LATE_MS } from '../../src/systems/deathPenalty.js';
import { deathGoldLoss, deathTollOf, heldPurse, tollTold, refundTold } from '../../src/net/realm/deathToll.js';
import { GOLD_CHANGE_MOST } from '../../src/net/realm/homeChange.js';
import { DeathScreen } from '../../src/ui/deathScreen.js';
import { RESURRECT_TEXT } from '../../src/systems/resurrect.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { standHome } from '../homeHarness.mjs';
import { standService } from '../accountDb.mjs';
import { REALM_HOSTS } from '../../src/net/realmHosts.js';
import { freshSave } from '../realmSeat.mjs';

const P = '0011223344556677';
const RELAY = `wss://${REALM_HOSTS.beta.relay}`;   // the page joins only a realm's own relay (net/realmHosts.js)
const ticks = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
const until = async (/** @type {() => boolean} */ done) => {
  for (let i = 0; i < 200 && !done(); i++) await ticks();
};

/** The lines the page says on its HUD, while a test listens. */
function listen(t) {
  /** @type {string[]} */
  const said = [];
  const off = registerPresenter({ hudText: (text) => (said.push(String(text)), true) });
  t.after(() => off?.());
  return said;
}

// ---- the game server's count -------------------------------------------------------------------------------------

/** A room's count with no level: a rise there has no reason the server knows, as in an ordinary dungeon. */
function countOf(mode = 'enforce', rise = 'log') {
  const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode, rise });
  return room.vitals;
}
/** A seat on a realm character, whose events its home would hear. */
function seatOf(name = 'acct-a') {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100, items: [] });
  /** @type {any[]} */
  const sent = [];
  /** @type {any[]} */
  const heard = [];
  return { account: name, ci: 'r1', name, rid: 'relay0001', sheet, sheetFrom: 'record', level: 5, sent, heard, send: (f) => sent.push(f), events: { onEvent: (ev) => heard.push(ev.k) }, shadow: { anchored: true, motor: { pos: [4, 0.4, 3] } } };
}
const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });
const deaths = (seat) => seat.heard.filter((k) => k === 'death').length;

test('the game server: each death it calls is told, a second as the first; a death it only measures is told nothing', () => {
  const vitals = countOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  vitals.report(seat, vit(2, 0, 0), 1000);
  assert.deepEqual(seat.heard, ['death'], 'the first death');
  vitals.report(seat, vit(3, 0, 50, { rz: true }), 1000 + VIT_RISE_MS);
  assert.equal(seat.vitals.dead, false, 'it rose, the log only saying why');
  assert.deepEqual(seat.heard, ['death'], 'a rise with no Resurrect heard gives nothing back');
  vitals.report(seat, vit(4, 0, 0), 9000);
  assert.deepEqual(seat.heard, ['death', 'death'], 'the second death is told as the first was');
  const measured = countOf('measure');
  const quiet = seatOf('acct-m');
  measured.join(quiet, { vt: true, signed: 5 }, 0);
  measured.report(quiet, vit(1, 0, 100), 0);
  measured.report(quiet, vit(2, 0, 0), 1000);
  measured.report(quiet, vit(3, 0, 50, { rz: true }), 1000 + VIT_RISE_MS);
  assert.deepEqual(quiet.heard, [], 'where health is only measured no death is the server\'s, so its home hears none');
});

test('the game server: a dead seat raised by a Resurrect it heard tells its home so, once; one raised and not risen tells nothing', () => {
  const vitals = countOf();
  const seat = seatOf();
  const healer = seatOf('acct-h');
  for (const s of [seat, healer]) {
    vitals.join(s, { vt: true, signed: 5 }, 0);
    vitals.report(s, vit(1, 0, 100), 0);
  }
  vitals.report(seat, vit(2, 0, 0), 1000);
  assert.equal(vitals.raised(healer, [4, 0.4, 3], 1500), 1);
  assert.deepEqual(seat.heard, ['death'], 'the cast alone gives nothing back: the fallen has not risen');
  vitals.report(seat, vit(3, 0, 50, { rz: true }), 2000);
  assert.equal(seat.vitals.dead, false, 'risen at once by it');
  assert.deepEqual(seat.heard, ['death', 'raised']);
  vitals.report(seat, vit(4, 0, 50, { rz: true }), 2500);
  assert.deepEqual(seat.heard, ['death', 'raised'], 'a living count saying it rose is no raise');
  assert.deepEqual(healer.heard, [], "never the caster's own");
});

test('the game server: under GS_RISE=refuse a rise refused is a fresh death: counted, told to the home once, and the page told it is dead', () => {
  const vitals = countOf('enforce', 'refuse');
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  vitals.report(seat, vit(2, 0, 0), 1000);
  const first = 1000 + VIT_RISE_MS;
  vitals.report(seat, vit(3, 0, 50, { rz: true }), first);
  assert.equal(seat.vitals.dead, true, 'refused');
  vitals.stayed(seat, first + VIT_UNRISEN_MS - 1);
  assert.equal(deaths(seat), 1, 'not before a Resurrect could have come');
  vitals.stayed(seat, first + VIT_UNRISEN_MS);
  assert.deepEqual([deaths(seat), seat.vitals.deaths, seat.sent.filter((f) => f.t === 'vit' && f.d === 1).length], [2, 2, 1]);
  vitals.stayed(seat, first + VIT_UNRISEN_MS + 500);
  vitals.report(seat, vit(4, 0, 0), first + 3000);
  assert.equal(deaths(seat), 2, 'once a refusal, and the page showing that death is the same one');
  // under log the same seat rises, and nothing more is told
  const logged = countOf('enforce', 'log');
  const other = seatOf('acct-l');
  logged.join(other, { vt: true, signed: 5 }, 0);
  logged.report(other, vit(1, 0, 100), 0);
  logged.report(other, vit(2, 0, 0), 1000);
  logged.report(other, vit(3, 0, 50, { rz: true }), first);
  logged.stayed(other, first + VIT_UNRISEN_MS);
  assert.deepEqual(other.heard, ['death']);
});

// ---- the shared rule ---------------------------------------------------------------------------------------------

test('the rule: a tenth of the purse the home holds, rounded down, none for a Casual character, never past one change', () => {
  assert.deepEqual([deathGoldLoss(9), deathGoldLoss(100), deathGoldLoss(105), deathGoldLoss(-5), deathGoldLoss(NaN), deathGoldLoss('50')], [0, 10, 10, 0, 0, 0]);
  assert.equal(heldPurse({ goldPieces: 100 }, 30, 20), 110, 'the save, the coin that waits, less the gold paid out');
  assert.equal(heldPurse({ goldPieces: 5 }, 0, 20), 0, 'never below nothing');
  assert.equal(heldPurse({ goldPieces: 100, items: [{ group: 'Currency', templateIndex: 276, stackCount: 900 }] }, 0, 0), 100, 'a pile in the pack is no purse');
  assert.equal(heldPurse(null, 'x', -3), 0);
  assert.equal(deathTollOf({}, 345), 34);
  assert.equal(deathTollOf({ legacyChoice: 'none' }, 345), 0, 'Casual');
  assert.equal(deathTollOf({}, GOLD_CHANGE_MOST * 20), GOLD_CHANGE_MOST);
  assert.deepEqual([tollTold({ c: -10, dl: 10 }), tollTold({ c: -9, dl: 10 }), tollTold({ c: 10, dl: 10 }), tollTold({ c: -10 })], [10, 0, 0, 0]);
  assert.deepEqual([refundTold({ c: 10, dr: 10 }), refundTold({ c: 9, dr: 10 }), refundTold({ c: -10, dr: 10 }), refundTold({ c: 10 })], [10, 0, 0, 0]);
});

// ---- the home ----------------------------------------------------------------------------------------------------

/** The changes the home told this socket that carry a death's toll or its give-back. */
const tolled = (ws) => ws.all('own').filter((f) => f.dl !== undefined || f.dr !== undefined).map(({ t: _t, ...ch }) => ch);

test('the home: a death takes a tenth of the purse it holds at once, a second a tenth of what is left, and an honest page that placed them agrees', async () => {
  const A = await standHome('log');
  const ci = A.a.character;
  const tn = A.home.held.owned.tn;
  await A.home._events(P, [{ s: 1, ci, k: 'death' }]);
  assert.deepEqual(tolled(A.ws), [{ n: tn + 1, c: -10, dl: 10 }], 'told as a numbered change');
  assert.equal(A.home._goldHeld(A.home.held), 90, "the home's count");
  assert.equal(A.home.held.owned.own.gold.c, 90, 'and its owned copy');
  assert.equal(A.home.held.owned.own.seen.deaths, 1);
  await A.home._events(P, [{ s: 1, ci, k: 'death' }]);
  assert.equal(tolled(A.ws).length, 1, 'an event sent twice takes once');
  await A.home._events(P, [{ s: 2, ci, k: 'loot', gold: 50 }, { s: 3, ci, k: 'death' }]);
  assert.deepEqual(tolled(A.ws).at(-1), { n: tn + 3, c: -14, dl: 14 }, 'a second death pays again, on the purse with the coin just looted');
  assert.equal(A.home._goldHeld(A.home.held), 126);
  const saved = await A.checkpoint(freshSave({ name: 'Aldric', goldPieces: 126 }));
  assert.equal(saved.goldPieces, 126, 'the page placed the changes, and its save is the purse');
  assert.equal(JSON.stringify(A.home.held.flags ?? null).includes('purse'), false, 'nothing over');
  assert.equal(A.home._goldHeld(A.home.held), 126);
});

test("the home: under claims on a page that skipped the toll keeps none of it, and under log it is flagged; with no rules held nothing is taken", async () => {
  const A = await standHome('on');
  await A.home._events(P, [{ s: 1, ci: A.a.character, k: 'death' }]);
  const saved = await A.checkpoint(freshSave({ name: 'Aldric', goldPieces: 100 }));
  assert.equal(saved.goldPieces, 90, 'the purse the page kept comes off its save');
  const L = await standHome('log');
  await L.home._events(P, [{ s: 1, ci: L.a.character, k: 'death' }]);
  await L.checkpoint(freshSave({ name: 'Aldric', goldPieces: 100 }));
  assert.ok(JSON.stringify(L.home.held.flags).includes('log-purse'), JSON.stringify(L.home.held.flags));
  const O = await standHome(null);
  await O.home._events(P, [{ s: 1, ci: O.a.character, k: 'death' }]);
  assert.deepEqual([tolled(O.ws), O.home._goldHeld(O.home.held), O.home.held.owned.own.seen.deaths], [[], 100, 1], 'the purse is the page\'s own where the home holds no rules');
});

test('the home: a Resurrect the server heard gives the last death\'s toll back, once; a Casual character pays nothing; the toll survives a restart', async () => {
  const A = await standHome('on');
  const ci = A.a.character;
  await A.home._events(P, [{ s: 1, ci, k: 'death' }, { s: 2, ci, k: 'raised' }, { s: 3, ci, k: 'raised' }]);
  assert.deepEqual(tolled(A.ws).map(({ n: _n, ...ch }) => ch), [{ c: -10, dl: 10 }, { c: 10, dr: 10 }], 'given back once');
  assert.equal(A.home._goldHeld(A.home.held), 100);
  await A.home._events(P, [{ s: 4, ci, k: 'death' }, { s: 5, ci, k: 'death' }, { s: 6, ci, k: 'raised' }]);
  assert.deepEqual(tolled(A.ws).slice(2).map(({ n: _n, ...ch }) => ch), [{ c: -10, dl: 10 }, { c: -9, dl: 9 }, { c: 9, dr: 9 }], 'the last death\'s alone');
  assert.equal(A.home._goldHeld(A.home.held), 90);
  // a feed whose mark does not ask the copy stored: a death's toll is stored all the same
  await A.home._events(P, [{ s: 7, ci, k: 'loot', gold: 1 }], ['', 6, 0]);
  await A.home._events(P, [{ s: 8, ci, k: 'death' }], [A.home.held.owned.life, 7, 0]);
  assert.equal(A.home._goldHeld(A.home.held), 82);
  const { home } = await A.restart();
  assert.equal(home._goldHeld(home.held), 82, 'the toll was stored with the copy');
  const C = await standHome('on', { legacyChoice: 'none' });
  await C.home._events(P, [{ s: 1, ci: C.a.character, k: 'death' }, { s: 2, ci: C.a.character, k: 'raised' }]);
  assert.deepEqual([tolled(C.ws), C.home._goldHeld(C.home.held)], [[], 100]);
  const N = await standHome('on');
  await N.home._events(P, [{ s: 1, ci: N.a.character, k: 'raised' }]);
  assert.deepEqual(tolled(N.ws), [], 'a raise with no death before it gives nothing');
});

// ---- the page, over the home -------------------------------------------------------------------------------------

/** A realm character's page booted through its home, as the host boots it: its session, its entity and its home. */
async function pageOver(t, claims = 'log', save = {}) {
  _resetVaultKey();
  _resetHomeKey();
  const KEY = 'vault-key-for-the-toll-pins';
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const homes = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: { fetch: async (req) => worker.fetch(req, S.env) },
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: (req, init) => homes.get(n).fetch(new Request(req, init)) }) },
    ...(claims ? { CLAIMS: claims } : {}),
  };
  const who = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', goldPieces: 100, ...save }) });
  const id = who.character;
  const store = new Map();
  const state = {
    sockets: /** @type {any[]} */ ([]),
    storage: {
      get: async (k) => (Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k))),
      put: async (k, v) => {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (k) => {
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    getWebSockets: () => state.sockets.filter((s) => !s.closed),
  };
  const home = new Character(state, env);
  homes.set(id, home);
  class PageSocket {
    constructor(url) {
      assert.equal(url, `${RELAY}${CHAR_HOME_PREFIX}${id}`);
      this.onopen = this.onmessage = this.onclose = this.onerror = null;
      this.done = false;
      this.chain = Promise.resolve();
      let att = { id, hello: false };
      const page = this;
      this.server = {
        closed: null,
        send: (s) => setImmediate(() => !page.done && page.onmessage?.({ data: s })),
        close: (code, why) => {
          page.server.closed = { code, why };
          setImmediate(() => page._closed(code, why));
        },
        serializeAttachment: (a) => {
          att = structuredClone(a);
        },
        deserializeAttachment: () => att,
      };
      state.sockets.push(this.server);
      setImmediate(() => this.onopen?.());
    }
    send(raw) {
      if (this.done) throw new Error('closed');
      this.chain = this.chain.then(() => home.webSocketMessage(this.server, raw));
    }
    close(code = 1000, reason = '') {
      if (this.server.closed) return;
      this.server.closed = { code, why: reason };
      this.chain = this.chain.then(() => home.webSocketClose(this.server));
      setImmediate(() => this._closed(code, reason));
    }
    _closed(code, reason) {
      if (this.done) return;
      this.done = true;
      this.onclose?.({ code, reason });
    }
  }
  const memStore = () => {
    const m = new Map();
    return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => void m.set(k, String(v)), removeItem: (k) => void m.delete(k), key: (i) => [...m.keys()][i] ?? null, get length() { return m.size; } };
  };
  const io = { fetch: (u, i) => worker.fetch(new Request(u, i), S.env), base: 'https://accounts.invalid', secret: who.secret, storage: memStore(), player: who.id };
  const boot = await hostBoot({ io, id }, { params: new URLSearchParams(`charhome=1&server=${RELAY}`), WS: PageSocket, tab: memStore(), words: { now: () => null, say: () => {}, back: () => {} } });
  assert.equal(boot.ok, true, JSON.stringify(boot));
  const entity = { goldPieces: 100, items: [], raceId: 1, gender: 0, ...save };
  /** @type {string[]} */
  const lost = [];
  const s = hostSession({ io, id, lease: boot.lease, seq: boot.seq, onLost: (w) => lost.push(w) }, { entity, toHome: () => {} });
  t.after(async () => {
    await s.leave({ keepalive: true });
    await ticks();
  });
  await until(() => !!home.held?.owned);
  let seq = 0;
  /** The game server tells the home what it saw, and the page hears what the home tells. */
  const told = async (/** @type {...string} */ ...kinds) => {
    await home._events(P, kinds.map((k) => ({ s: ++seq, ci: id, k })));
    await ticks();
  };
  return { home, s, entity, told, lost };
}

test('the page over its home: the purse is the home\'s count, the death screen says the home\'s toll, and the respawn takes nothing of its own', async (t) => {
  const said = listen(t);
  const { s, entity, told } = await pageOver(t);
  assert.equal(deathHomeHeld(), true, 'a home that holds the rules holds the purse');
  // the server calls the death; the toll reaches the page before its own screen goes up
  await told('death');
  assert.equal(entity.goldPieces, 90, 'the home took it, at once');
  const screen = new DeathScreen({ eyeHeight: 1.6, capsuleHeight: 1.8, entity, online: true });
  assert.equal(screen.goldLoss, 10, "the home's toll, never the page's tenth of what is left");
  assert.match(screen.goldLossLine, /10/);
  assert.equal(statedDeathLoss(), null, 'the page states nothing of its own');
  assert.equal(applyDeathPenalty(entity), 10, "the respawn's line says the home's toll");
  assert.equal(entity.goldPieces, 90, 'and takes nothing more');
  // a second death pays again: here the screen goes up first, and the home's word fills it when it comes
  const again = new DeathScreen({ eyeHeight: 1.6, capsuleHeight: 1.8, entity, online: true });
  assert.equal(again.goldLoss, 0, 'nothing said before the home speaks');
  assert.equal(again.goldLossLine, '');
  await told('death');
  assert.deepEqual([entity.goldPieces, again.goldLoss], [81, 9]);
  assert.match(again.goldLossLine, /9/, 'its line drawn again for the word that came');
  assert.equal(applyDeathPenalty(entity), 9);
  assert.equal(entity.goldPieces, 81);
  const ck = await s.checkpoint(JSON.stringify({ ...freshSave({ name: 'Aldric' }), goldPieces: entity.goldPieces }));
  assert.equal(ck.ok, true, JSON.stringify(ck));
  assert.deepEqual(said, [], 'every word was the screen\'s and the respawn\'s');
  await s.leave({ keepalive: true });
  assert.equal(deathHomeHeld(), false, "the session's end lets its home go");
});

test('the page over its home: a death the server did not hear costs nothing; a toll that comes after its respawn is said as it comes; a Resurrect\'s give-back is said', async (t) => {
  const said = listen(t);
  const { entity, told } = await pageOver(t);
  // the page fell where no server counts it: its screen and its respawn take nothing
  const unheard = new DeathScreen({ eyeHeight: 1.6, capsuleHeight: 1.8, entity, online: true });
  assert.equal(unheard.goldLoss, 0);
  assert.deepEqual([applyDeathPenalty(entity), entity.goldPieces], [0, 100], 'nothing extra');
  // the respawn came before the home's toll: the toll is said as it comes, once
  await told('death');
  assert.equal(entity.goldPieces, 90);
  assert.deepEqual(said, ['Death claimed 10 gold from your purse.']);
  assert.equal(applyDeathPenalty(entity), 0, 'and said no more');
  // a death a mate's Resurrect spares: no word from the page, the home's give-back said when the server raised it
  new DeathScreen({ eyeHeight: 1.6, capsuleHeight: 1.8, entity, online: true });
  await told('death');
  assert.equal(entity.goldPieces, 81);
  stateDeathLoss(null);
  assert.equal(statedDeathLoss(), null, 'the rescue spares nothing on the page\'s word');
  await told('raised');
  assert.equal(entity.goldPieces, 90);
  assert.deepEqual(said.slice(1), [RESURRECT_TEXT.spared(9)]);
});

test('the page with no home that holds the rules takes its own tenth at the respawn, as offline; the session ending lets the home go', async (t) => {
  const { s, entity } = await pageOver(t, null);
  assert.equal(deathHomeHeld(), false, 'a home with its rules off leaves the purse to the page');
  const screen = new DeathScreen({ eyeHeight: 1.6, capsuleHeight: 1.8, entity, online: true });
  assert.equal(screen.goldLoss, 10);
  assert.deepEqual([applyDeathPenalty(entity), entity.goldPieces], [10, 90]);
  const other = {};
  setDeathHome(other);
  await s.leave({ keepalive: true });
  assert.equal(deathHomeHeld(), true, "an older session's end leaves a later session's home in place");
  setDeathHome(null);
});

test('the page alone: a toll is held for the screen, and one past the late wait waits for the next screen', () => {
  const said = [];
  const say = (line) => said.push(line);
  const me = { goldPieces: 50 };
  setDeathHome('h');
  try {
    applyDeathPenalty(me);
    const real = globalThis.performance.now;
    let at = real.call(globalThis.performance);
    globalThis.performance.now = () => at;
    try {
      at += DEATH_TOLL_LATE_MS + 1;
      deathChangeTold({ n: 1, c: -5, dl: 5 }, say);
      assert.deepEqual(said, [], 'too late to be the respawn\'s: kept for the death it is');
      assert.equal(applyDeathPenalty(me), 5);
    } finally {
      globalThis.performance.now = real;
    }
    deathChangeTold({ n: 2, c: -3, dl: 3 }, say);
    deathChangeTold({ n: 3, c: -2, dl: 2 }, say);
    assert.equal(applyDeathPenalty(me), 5, 'two tolls before one respawn are both its');
    assert.equal(me.goldPieces, 50, 'the page never moves the purse itself');
    deathChangeTold({ n: 4, c: 7 }, say);
    assert.deepEqual(said, [], 'a change that is no toll says nothing');
    // a rescue the home never gave back: the toll stays taken, and the next respawn says nothing of it
    deathChangeTold({ n: 5, c: -4, dl: 4 }, say);
    stateDeathLoss(null);
    assert.equal(applyDeathPenalty(me), 0);
    // a session with no home in its boot holds no purse, whatever came before it
    hostSession({ io: null, id: 'r0123456789abcdef0123', lease: 'b'.repeat(32), seq: 1, later: () => () => {}, watchHidden: () => {} });
    assert.equal(deathHomeHeld(), false);
    // what a screen stated under a home is spent by its respawn: a later respawn with no home reads its own purse
    setDeathHome('h');
    stateDeathLoss(33);
    applyDeathPenalty(me);
    setDeathHome(null);
    const purse = { goldPieces: 50 };
    assert.deepEqual([applyDeathPenalty(purse), purse.goldPieces], [5, 45]);
  } finally {
    setDeathHome(null);
  }
});
