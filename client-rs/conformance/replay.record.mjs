// Recorded game traffic: the real JS client against this repo's own servers, stood up locally, no live host.
//
// - The account service: its Worker (server-account/src/index.js) over node:sqlite with every migration, as
//   test/accountDb.mjs stands it. The client's fetch reaches it in-process: `serviceBase` takes only an https address,
//   so a local http port cannot be named; any other host throws.
// - The relay: its Room (server/src/index.js) over test/fakeRoom.mjs's Durable Object state, verifying the tokens the
//   account service signs, naming the game server and sealing its pass.
// - The game server: game-server/src/gameServer.js listening on 127.0.0.1 on a free port, over a real WebSocket.
//
// Ada's page is the real client code: OnlineSession (src/net/online.js), createGsShadowHost on a real PlayerMotor
// (src/scenes/gsShadowHost.js), accountClient.js calls and its token minter. Bo is a second real OnlineSession in the
// room, so Ada hears a peer, a join and a chat. Every frame Ada's sessions send and hear is a step here, on a virtual
// clock that real time follows: sign-in, the relay's welcome, the game server's, a short walk, chat both ways, a pickup
// (the room memory a host sends) and a shop look (the region's traders). Writes fixtures/replay/session.jsonl: one
// JSON record a line, in the order they happened. Secrets, tokens, passes and account ids are scrubbed to fixed
// placeholders. crates/dfo-replay feeds the same steps to dfo-net and must match every frame and checkpoint.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'replay');
mkdirSync(OUT, { recursive: true });

const realInfo = console.info, realWarn = console.warn, realError = console.error, realLog = console.log, realNow = Date.now;
const quiet = !process.env.REPLAY_LOUD;
if (quiet) { console.info = () => {}; console.warn = () => {}; console.error = () => {}; console.log = () => {}; }

// The virtual clock: every step's `at`, ms. Date.now is the wall at its start plus it, for the client and the servers.
const W0 = Math.floor(realNow() / 1000) * 1000;
let clock = 0;
Date.now = () => W0 + clock;
const t0 = performance.now();

const { standService } = await import('../../test/accountDb.mjs');
const { seatRealm } = await import('../../test/realmSeat.mjs');
const { fakeRoom } = await import('../../test/fakeRoom.mjs');
const { ACCEPTED } = await import('../../src/net/legalLaw.js');
const ac = await import('../../src/net/accountClient.js');
// Bo's page is another page: its own copy of the account client's module state (the busy gate, the bookmark, the pass)
const acBo = await import('../../src/net/accountClient.js?bo');
const { OnlineSession } = await import('../../src/net/online.js');
const { reconnectWave } = await import('../../src/net/reconnectWave.js');
const { importPublicKeyB64, _b64url } = await import('../../src/net/identityToken.js');
const { createGameServer } = await import('../../game-server/src/gameServer.js');
const { colliderOfPlace } = await import('../../game-server/src/places.js');
const { PlayerMotor } = await import('../../src/player/motor.js');
const { createGsShadowHost, unmodelled } = await import('../../src/scenes/gsShadowHost.js');
const { WebSocket } = await import('ws');
const { stepWords, bodyPlaced } = await import('../../src/net/stepSay.js');
const { onBodyPlaced } = await import('../../src/player/motor.js');

const ROOM = 'dungeon:m123';
const BASE = 'https://accounts.replay.invalid';
const RELAY = 'wss://relay.replay.invalid';
const PASS_HEX = 'a5'.repeat(32);   // GS_PASS_KEY shared by the local relay and game server; a throwaway
const STATS = { speed: 50, running: 30, swimming: 30 };
const LOOK = { race: 'Breton', gender: 'female', faceIndex: 2, items: [] };
const flush = () => new Promise((r) => setImmediate(r));

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  return { rand: () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; }, drawn };
}

// ── the record ──
const lines = [];
const secrets = new Map();   // value -> placeholder, in the order first met
const secret = (v, kind) => { if (typeof v === 'string' && v.length >= 6 && !secrets.has(v)) secrets.set(v, `${kind}-${secrets.size + 1}`); return v; };
let step = null;   // the step being recorded: { out, hooks, told }

// ── the account service, local ──
const svc = await standService({ BOARD_OPEN: 'on', MARKS_OPEN: 'on', PROFESSIONS_OPEN: 'on' });   // the market's switches, on as live runs them
const idPubRaw = _b64url.encode(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', svc.identityPublic)));
const fetchOf = (record) => async (url, init = {}) => {
  if (!String(url).startsWith(`${BASE}/`)) throw new TypeError(`replay: no host but the local service (${url})`);
  const res = await svc.fetch(String(url).replace(BASE, 'https://accounts.invalid'), init);
  const text = await res.text();
  if (record) {
    let body = null;
    try { body = JSON.parse(text); } catch { body = null; }
    for (const b of [body, body?.data]) for (const k of ['secret', 'token', 'sessionId', 'id']) if (b && typeof b[k] === 'string') secret(b[k], k);
    for (const c of body?.recoveryCodes ?? []) secret(c, 'code');
    const pass = res.headers.get('x-session-pass');
    if (pass) secret(pass, 'pass');
    const headers = [...res.headers.entries()].filter(([k]) => k.startsWith('x-'));
    lines.push({ wire: 'account', at: clock, t: +(performance.now() - t0).toFixed(1),
      req: { url, method: init.method ?? 'GET', headers: Object.entries(init.headers ?? {}), body: init.body ?? null, keepalive: !!init.keepalive },
      res: { status: res.status, headers, body } });
  }
  return new Response(text, { status: res.status, headers: res.headers });
};
const storageOf = () => {
  const m = new Map([[ac.SERVICE_KEY, BASE]]);
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
};

/** One account call of the page's, its answer kept as the JS returned it. */
async function accountCall(name, fn, rec = true) {
  const r = await fn();
  if (!rec) return r;
  lines.push({ wire: 'account-ret', at: clock, name, ret: r });
  return r;
}

async function signIn(ac, fetch, storage, handle, rec) {
  const io = { fetch, base: BASE, now: Date.now };
  const g = await accountCall(`${handle}: guest`, () => ac.openGuest(io, null, ACCEPTED), rec);
  const reg = await accountCall(`${handle}: register`, () => ac.register({ ...io, secret: g.data?.secret }, handle, 'a good long one', ACCEPTED), rec);
  const who = await accountCall(`${handle}: sign in`, () => ac.login(io, handle, 'a good long one'), rec);
  // the other page's values are scrubbed too: its account and session stand in what Ada hears
  for (const b of [g.data, who.data]) for (const k of ['secret', 'sessionId', 'id']) secret(b?.[k], k);
  if (!g.ok || !reg.ok || !who.ok) throw new Error(`replay: ${handle} could not sign in: ${JSON.stringify([g, reg, who])}`);
  ac.keepSession(storage, who.data);
  // the character played: made and first saved the way the realm makes one (test/realmSeat.mjs), outside the record
  const R = await seatRealm(svc.env, who.data.secret, handle);
  secret(R.id, 'char');
  return { ...who.data, character: R.id };
}

const adaFetch = fetchOf(true);
const adaStore = storageOf();
const boFetch = fetchOf(false);
const boStore = storageOf();

// ── the game server, local ──
// one flat floor, the page's and the server's: the room's place as both stand it
const floorOf = (room) => colliderOfPlace({ v: 1, room, buckets: [{ key: 'floor', tris: [-600, 0, -600, 600, 0, -600, 600, 0, 600, -600, 0, -600, 600, 0, 600, -600, 0, 600] }] });
const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey: await importPublicKeyB64(idPubRaw, { subtle: globalThis.crypto.subtle }), passKey: PASS_HEX, placeOf: (key) => ({ collider: floorOf(key) }), log: () => {}, nowMs: () => Date.now(), wall: () => Date.now() });
const GS_ADDR = `ws://127.0.0.1:${gs.port}`;

// ── the relay, local ──
const rooms = new Map();
function relayRoom(key) {
  let r = rooms.get(key);
  if (!r) {
    r = fakeRoom(key, { now: () => Date.now(), vars: { GAME_SERVER_FOES: GS_ADDR, GS_PASS_KEY: PASS_HEX } });
    r.env.IDENTITY_PUBLIC_KEY = idPubRaw;
    rooms.set(key, r);
  }
  return r;
}
let relayChain = Promise.resolve();
const inbox = [];   // what the servers said, waiting to be heard: { who, sock, kind, data?, code?, reason? }

/** A page's socket class: the relay's in-process, the game server's real. `rec` records the socket's ops. */
function socketClass(who, rec) {
  let n = 0;
  return class Sock {
    constructor(url) {
      this.id = ++n;
      this.url = url;
      this.who = who;
      if (rec) step.out.push({ op: 'open', sock: this.id, url });
      if (url.startsWith(RELAY)) this._relay(url); else this._gs(url);
    }
    _relay(url) {
      const key = decodeURIComponent(new URL(url).pathname.replace(/^\/room\//, ''));
      const r = relayRoom(key);
      const me = this;
      const sws = {
        att: { key, id: null, name: null, pose: null }, closed: null,
        send(s) { if (this.closed) throw new Error('closed'); inbox.push({ who, sock: me.id, kind: 'msg', data: s }); },
        close(code, reason) { this.closed = { code, reason }; const i = r.sockets.indexOf(sws); if (i >= 0) r.sockets.splice(i, 1); inbox.push({ who, sock: me.id, kind: 'close', code, reason: reason ?? '' }); },
        serializeAttachment(a) { if (JSON.stringify(a).length > 2048) throw new Error('attachment too large'); this.att = JSON.parse(JSON.stringify(a)); },
        deserializeAttachment() { return this.att; },
      };
      r.state.acceptWebSocket(sws);
      r.room._adopt?.(sws, sws.att);
      this._sws = sws; this._r = r;
      inbox.push({ who, sock: this.id, kind: 'sopen' });
    }
    _gs(url) {
      const ws = new WebSocket(url);
      this._ws = ws;
      ws.on('open', () => inbox.push({ who, sock: this.id, kind: 'sopen' }));
      ws.on('message', (d) => inbox.push({ who, sock: this.id, kind: 'msg', data: String(d) }));
      ws.on('close', (code, why) => { if (!this._closed) inbox.push({ who, sock: this.id, kind: 'close', code, reason: String(why) }); });
      ws.on('error', () => {});
    }
    send(text) {
      if (rec) step.out.push({ op: 'send', sock: this.id, text });
      if (this._sws) {
        if (text === '{"t":"ping"}') { inbox.push({ who, sock: this.id, kind: 'msg', data: '{"t":"pong"}' }); return; }   // the runtime's own answer
        const sws = this._sws, r = this._r;
        relayChain = relayChain.then(() => (sws.closed ? null : r.room.webSocketMessage(sws, text))).catch(() => {});
      } else if (this._ws.readyState === 1) this._ws.send(text);
    }
    close(code, reason) {
      if (rec) step.out.push({ op: 'close', sock: this.id, code, reason });
      this._closed = true;
      if (this._sws) {
        const sws = this._sws, r = this._r;
        const i = r.sockets.indexOf(sws);
        if (i >= 0) r.sockets.splice(i, 1);
        relayChain = relayChain.then(() => r.room.webSocketClose(sws, code ?? 1005, reason ?? '')).catch(() => {});
      } else try { this._ws.close(code, reason); } catch { this._ws.terminate(); }
    }
  };
}

/** The page's token minter, every call it is asked kept on the step: the mint, its answer, the hooks the sessions read. */
function minterOf(ac, fetch, storage, rec, character) {
  const real = ac.accountTokenMinter({ fetch, storage, character: () => character, now: () => clock });
  const pending = new Set();
  const m = Object.assign(async (room) => {
    const p = real(room);
    pending.add(p);
    const tok = await p;
    pending.delete(p);
    m.lastWhy = real.lastWhy;
    if (tok) secret(tok, 'tok');
    if (rec) step.out.push({ op: 'mint', room, tok: tok ?? null, why: tok ? null : real.lastWhy });
    return tok;
  }, {
    lastWhy: null,
    pending,
    coolMs: () => { const v = real.coolMs(); if (rec) step.hooks.push({ h: 'cool', v }); return v; },
    holds: (room) => { const v = real.holds(room); if (rec) step.hooks.push({ h: 'holds', v }); return v; },
    opened: (room, tok) => { if (rec) step.out.push({ op: 'opened', room, tok }); real.opened(room, tok); },
    unopened: (room, tok) => { if (rec) step.out.push({ op: 'unopened', room, tok }); real.unopened(room, tok); },
  });
  return m;
}

// ── the sign-ins ──
step = { out: [], hooks: [] };
const adaWho = await signIn(ac, adaFetch, adaStore, 'Ada', true);
const boWho = await signIn(acBo, boFetch, boStore, 'Bowen', false);

// ── the pages ──
const adaRand = recordedRand(7);
const adaMint = minterOf(ac, adaFetch, adaStore, true, adaWho.character);
const ada = new OnlineSession({
  url: RELAY, name: 'Ada', id: 'peer-me-1', secret: 'secret-me-0001', look: LOOK,
  WebSocketImpl: socketClass('ada', true), now: () => clock, rand: adaRand.rand, wave: reconnectWave({ rand: adaRand.rand, online: () => true }), mintToken: adaMint,
});
const told = [];
ada.onChat = (line) => step.told.push({ ev: 'chat', line });
ada.onHost = (id, mine) => step.told.push({ ev: 'host', id, mine });
ada.onLaw = (v) => step.told.push({ ev: 'law', kind: 'law', value: v });
const boRand = recordedRand(99);
const bo = new OnlineSession({
  url: RELAY, name: 'Bo', id: 'peer-bo-2', secret: 'secret-bo-0002', look: { ...LOOK, race: 'Nord', gender: 'male' },
  WebSocketImpl: socketClass('bo', false), now: () => clock, rand: boRand.rand, wave: reconnectWave({ rand: boRand.rand, online: () => true }), mintToken: minterOf(acBo, boFetch, boStore, false, boWho.character),
});
const boHeard = [];
bo.onChat = (line) => boHeard.push(line.text);

const motor = new PlayerMotor(floorOf(ROOM), STATS);
// each time the game places the body (the motor's one hook, stepSay.js's) is a record: dfo-net's StepSay is told it
onBodyPlaced(() => { bodyPlaced(); lines.push({ wire: 'page', at: clock, op: 'placed' }); });
motor.spawn(0, 0, 0);
const gsRand = recordedRand(11);
let gsHost = null;
const gsSock = socketClass('gs', true);
const gsSession = {
  get room() { return ada.room; }, get id() { return ada.id; }, get gsPass() { return ada.gsPass; }, mintToken: adaMint,
  askGsPass: () => { step.out.push({ op: 'askGsPass' }); return ada.askGsPass(); },
};

function relayState(s) {
  return {
    status: s.status, error: s.error, terminal: s.terminal, terminalAt: s.terminalAt, room: s.room, retryAt: s._retryAt,
    backoff: s._backoff, host: s.host, roomCount: s.roomCount, superseded: s.superseded, barred: s.barred, layer: s.layer,
    peers: [...s.peers.values()].map((p) => [p.id, p.name, !!p.told]),
    sent: s.stats.sent, poses: s.stats.poses, received: s.stats.received, reconnects: s.stats.reconnects, chats: s.stats.chats,
    chatsDropped: s.stats.chatsDropped,
  };
}
const gsState = () => ({ room: gsHost.room, open: gsHost.open, enforce: gsHost.enforce, fixN: gsHost.fixN });
const gsCtx = () => ({ room: ada.room, id: ada.id, pass: ada.gsPass?.pass ? secret(ada.gsPass.pass, 'gp') && { room: ada.gsPass.room, pass: ada.gsPass.pass } : null, wallS: Date.now() / 1000 });

/** One step of Ada's: `fn` runs it, its mints are awaited, and what it sent, heard and left is recorded. */
async function record(wire, s, fn) {
  step = { out: [], hooks: [], told: [] };
  const ctx = wire === 'gs' ? gsCtx() : undefined;
  let ret = fn();
  if (ret instanceof Promise) ret = await ret;
  await flush(); await flush();
  while (adaMint.pending.size) { await Promise.all([...adaMint.pending]); await flush(); await flush(); }
  if (s.op === 'msg' && s.data.includes('"gp"')) { try { const g = JSON.parse(s.data).gp; secret(g, 'gp'); } catch { /* not JSON */ } }
  const line = { wire, t: +(performance.now() - t0).toFixed(1), step: s, ret: ret ?? null, out: step.out, hooks: step.hooks };
  if (wire === 'relay') Object.assign(line, { told: step.told, state: relayState(ada) });
  else Object.assign(line, { ctx, after: s.after ?? null, state: gsState() });
  if (s.after) delete s.after;
  lines.push(line);
}

/** Heard: what the servers said, delivered to the page that waits for it until nothing more comes. */
async function drain(waitMs = 3) {
  for (let quiet = 0; quiet < 2;) {
    await relayChain; await flush();
    if (gsHost) await sleep(waitMs);
    if (!inbox.length) { quiet++; continue; }
    quiet = 0;
    const ev = inbox.shift();
    const s = { at: clock, op: ev.kind, sock: ev.sock, ...(ev.kind === 'msg' ? { data: ev.data } : {}), ...(ev.kind === 'close' ? { code: ev.code, reason: ev.reason } : {}) };
    if (ev.who === 'bo') {
      const sk = bo._ws && bo._ws.id === ev.sock ? bo._ws : null;
      if (!sk) continue;
      if (ev.kind === 'sopen') await sk.onopen?.(); else if (ev.kind === 'msg') sk.onmessage?.({ data: ev.data }); else sk.onclose?.({ code: ev.code, reason: ev.reason });
      await flush();
      continue;
    }
    if (ev.who === 'ada') {
      const sk = adaSockets.get(ev.sock);
      if (!sk) continue;
      await record('relay', s, () => (ev.kind === 'sopen' ? sk.onopen?.() : ev.kind === 'msg' ? sk.onmessage?.({ data: ev.data }) : sk.onclose?.({ code: ev.code, reason: ev.reason })));
    } else {
      const sk = gsSockets.get(ev.sock);
      if (!sk || !gsHost) continue;
      await record('gs', s, () => (ev.kind === 'sopen' ? sk.onopen?.() : ev.kind === 'msg' ? sk.onmessage?.({ data: ev.data }) : sk.onclose?.({ code: ev.code, reason: ev.reason })));
    }
  }
}
// the sockets each page opened, by id, to hand their events to
const adaSockets = new Map();
const gsSockets = new Map();
{
  const RelaySock = ada._WS;
  ada._WS = class extends RelaySock { constructor(u) { super(u); adaSockets.set(this.id, this); } };
  const BoSock = bo._WS;
  bo._WS = class extends BoSock { constructor(u) { super(u); } };
}
if (!ada._WS) throw new Error('replay: OnlineSession keeps no _WS');

/** Moves the clock to `at`; real time follows it, so the game server's own clock reads the same pace. */
async function at(t) {
  clock = t;
  const wait = t0 + t - performance.now();
  if (wait > 0) await sleep(wait);
}

const pose = () => ({ x: motor.pos[0], y: motor.pos[1], z: motor.pos[2], yaw: 0.25, pitch: -0.125, mv: 1 });
const inputOf = (k, jump = false) => {
  const forward = (k.forward ? 1 : 0) - (k.back ? 1 : 0);
  return { forward, strafe: (k.right ? 1 : 0) - (k.left ? 1 : 0), run: !!k.run, back: forward < 0, jump, up: !!k.up, down: !!k.down, crouch: false };
};
async function update(keys, jump = false) {
  const input = inputOf(keys, jump);
  const s = { at: clock, op: 'update', keys, jump, yaw: 0.25, pitch: -0.125, dt: 1 / 60, input };
  await record('gs', s, () => {
    motor.update(s.dt, input, s.yaw, s.pitch);
    s.after = { pos: [...motor.pos], jumped: !!motor.jumped, acc: motor._acc ?? 0, water: motor.waterSurfaceY ?? null, unmodelled: unmodelled(motor, STATS), world: null };
  });
}
function checkpoint(name) {
  lines.push({ wire: 'checkpoint', at: clock, name, js: {
    relay: relayState(ada),
    gs: gsHost ? gsState() : null,
    pos: [...motor.pos],
    chat: lines.filter((l) => l.wire === 'relay').flatMap((l) => l.told.filter((e) => e.ev === 'chat').map((e) => e.line)),
    session: (() => { const s = ac.storedSession(adaStore); return s ? { id: s.id, name: s.name, kind: s.kind } : null; })(),
    boHeard: [...boHeard],
  } });
}

// ── the session ──
checkpoint('signed in');
await at(10);
await record('relay', { at: clock, op: 'join', room: ROOM, pose: pose() }, () => ada.join(ROOM, pose()));
await drain();
await at(60);
bo.join(ROOM, { x: 3, y: 0, z: 3, yaw: 0, pitch: 0, mv: 0 });
await drain();
if (ada.status !== 'open' || !ada.gsAt) throw new Error(`replay: Ada was not welcomed with a game server (${JSON.stringify(relayState(ada))}, gs ${ada.gsAt})`);
checkpoint('welcomed');

// the game server's seat, at the address the relay's welcome named
gsHost = createGsShadowHost(motor, () => gsSession, { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote: () => {} } } },
  { url: ada.gsAt, WebSocketImpl: class extends gsSock { constructor(u) { super(u); gsSockets.set(this.id, this); } }, now: () => clock, log: () => {}, rand: gsRand.rand }, null);
lines.push({ wire: 'gs-made', at: clock, url: ada.gsAt });
await at(100);
await update({});
await drain(20);
for (let i = 0; i < 40 && !gsHost.open; i++) { await at(clock + 16); await update({}); await drain(10); }
if (!gsHost.open) throw new Error('replay: the game server never welcomed Ada');
checkpoint('seated');

// a short walk: forward, a turn to the right, a jump; a pose to the relay each frame, a tick every 100 ms
const walk = [...Array(45).fill({ forward: true }), ...Array(20).fill({ forward: true, right: true }), ...Array(15).fill({ forward: true, run: true })];
for (let i = 0; i < walk.length; i++) {
  await at(clock + 16);
  await update(walk[i], i === 50);
  // the page's step words (stepSay.js: a placement's `jp`, a journey's `tv`), as sendPose lays them on the pose
  await record('relay', { at: clock, op: 'pose', pose: pose(), words: stepWords() }, () => ada.sendPose(pose()));
  if (i % 6 === 0) await record('relay', { at: clock, op: 'tick' }, () => ada.tick());
  await drain();
}
await at(clock + 16);
await update({});
await drain(20);
checkpoint('walked');

// chat both ways
await at(clock + 50);
await record('relay', { at: clock, op: 'chat', text: 'hail Bo' }, () => ada.sendChat('hail Bo', { ch: null, me: false }));
await drain();
await at(clock + 50);
bo.sendChat('well met, Ada');
await drain();
checkpoint('chatted');

// a pickup: the host's room memory, a pile taken
await at(clock + 50);
const taken = { world: { loot: [{ k: 'find:3', taken: 1 }] } };
await record('relay', { at: clock, op: 'world', data: taken }, () => ada.sendWorld(taken));
await drain();

// a shop look: the region's traders
await at(clock + 50);
const market = ac.accountMarket({ fetch: adaFetch, storage: adaStore });
await accountCall('Ada: traders of the region', () => market.vendors(17, adaWho.character));
checkpoint('looked');

// gone
for (let i = 0; i < 5; i++) { await at(clock + 100); await record('relay', { at: clock, op: 'tick' }, () => ada.tick()); await update({}); await drain(); }
await at(clock + 100);
await record('relay', { at: clock, op: 'leave' }, () => ada.leave());
await drain(20);
checkpoint('left');

lines.unshift({ wire: 'meta', wall0: W0, room: ROOM, base: BASE, relay: RELAY, gs: GS_ADDR.replace(/:\d+$/, ':PORT'), stats: STATS, look: LOOK,
  rands: { relay: adaRand.drawn, gs: gsRand.drawn } });

// ── scrub and write ──
let text = lines.map((l) => JSON.stringify(l)).join('\n') + '\n';
text = text.split(GS_ADDR).join('ws://127.0.0.1:PORT');
const scrub = [...secrets.entries()].sort((a, b) => b[0].length - a[0].length);
for (const [v, p] of scrub) text = text.split(v).join(p);
writeFileSync(join(OUT, 'session.jsonl'), text);

await gs.close?.();
bo.leave();
console.info = realInfo; console.warn = realWarn; console.error = realError; console.log = realLog; Date.now = realNow;
console.log(`replay: ${lines.length} records, ${(text.length / 1024).toFixed(0)} KiB, ${secrets.size} values scrubbed`);
process.exit(0);
