// The staff tools' flows (crates/dfo-powers/src/staff): the JS factories driven by random scripts with fake links,
// clocks and services, every call they make recorded as events; tests/staff_flows.rs replays each script on the Rust
// state machines and compares the events. Deterministic: every draw comes from a seeded mulberry32.
import { powerCases } from './cases.mjs';
import { createStaffChat } from '../../../src/net/staffChat.js';
import { createStaffMessages } from '../../../src/net/staffMessages.js';
import { createStaffMap } from '../../../src/net/staffMap.js';
import { createStaffTeleportClient, followStaffPlayer, staffDestinationKey } from '../../../src/net/staffTeleport.js';
import { staffHookDoor, createStaffHook } from '../../../src/net/staffHook.js';
import { ReportDesk } from '../../../src/net/privateReport.js';
import { accountRefusalText } from '../../../src/net/accountClient.js';

const { add, write } = powerCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261121);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const flush = async () => {
  for (let i = 0; i < 30; i++) await new Promise((r) => setImmediate(r));
};
const j = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v, (_k, x) => (x instanceof Map ? Object.fromEntries(x) : x))));
const b64 = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');

// ---- the staff chat and freeze
const refusalWords = ['server', 'auth', 'muted', 'offline', 'rate'];
add('refusals', [], Object.fromEntries(refusalWords.map((w) => [w, accountRefusalText(w)])));
const chatAnswer = () =>
  R() < 0.15
    ? pick([{ ok: false, error: 'server' }, { ok: true }, null])
    : {
        ok: true,
        data: {
          open: R() < 0.4,
          ...(R() < 0.6 ? { frozen: pick([null, { until: int(0, 3000), reason: pick(['spam', null, 4]) }, { until: 2.5 }, { until: 9e15 }]) } : {}),
          ...(R() < 0.3 ? { invite: pick(['https://discord.gg/x', 'https://discord.gg/y', 'http://no', 'https://a b', 7]) } : {}),
          lines: Array.from({ length: int(0, 3) }, () => ({ id: pick([int(1, 30), 1.5, null, '4']), text: pick(['hi', 'help', 5]), at: pick([int(1, 9), undefined]), staff: R() < 0.5 })),
        },
      };
for (let n = 0; n < 60; n++) {
  let clock = 0;
  const ev = [], reads = [], sends = [], script = [];
  const log = { push: (_t, line) => (ev.push(['push', j(line)]), true), setShown: (_t, on) => ev.push(['shown', on]), select: () => ev.push(['select']), addTab: () => {} };
  const c = createStaffChat({
    log,
    read: (after) => (ev.push(['read', after]), new Promise((r) => reads.push(r))),
    send: (text) => (ev.push(['send', text]), new Promise((r) => sends.push(r))),
    nudge: (sl) => (ev.push(['nudge', sl]), true),
    onFrozen: (s) => ev.push(['frozen', j(s)]),
    me: () => 'Me',
    now: () => clock,
  });
  for (let k = 0; k < 25; k++) {
    clock += pick([0, 500, 1000, 31000, 400000]);
    const opts = ['frozen', 'frozen', 'nudge', 'say', 'tick', 'tick', 'copied'];
    if (reads.length) opts.push('read', 'read', 'read');
    if (sends.length) opts.push('sent', 'sent');
    const op = pick(opts);
    const st = [op, clock];
    if (op === 'frozen') st.push(pick([0, int(1, 3000), int(1, 3000) + 1e3, -1, 2.5, 9e15]));
    else if (op === 'say') st.push(pick(['hello', 'please']));
    else if (op === 'read') st.push(chatAnswer());
    else if (op === 'sent') st.push(pick([{ ok: true, data: { line: { id: int(1, 40) } } }, { ok: true, data: {} }, { ok: false, error: pick(refusalWords) }, { ok: false }]));
    script.push(st);
    ev.push(['step', k]);
    if (op === 'frozen') c.heardFrozen(st[2]);
    else if (op === 'nudge') c.heardNudge();
    else if (op === 'say') c.say(st[2]);
    else if (op === 'tick') c.tick(clock);
    else if (op === 'copied') {
      const { staffCopyShown } = await import('../../../src/net/staffChat.js');
      staffCopyShown(log);
    } else if (op === 'read') reads.shift()(st[2]);
    else if (op === 'sent') sends.shift()(st[2]);
    await flush();
  }
  add('chat', [script], ev);
}

// ---- staff messages
const msgAnswer = () =>
  R() < 0.15
    ? { ok: false, error: 'server' }
    : {
        ok: true,
        data: {
          more: R() < 0.3,
          messages: Array.from({ length: int(0, 3) }, () => ({ id: pick(['m1', 'm2', 'm3', 'm4', 'm5', 7]), from: pick(['Ann', 3, undefined]), text: pick(['Stop that', '', 'Hi', 9]), at: pick([int(1, 9), 1.5, undefined]) })),
        },
      };
for (let n = 0; n < 50; n++) {
  let clock = 1_000_000, session = true;
  const ev = [], asks = [], boxes = [], waits = [], script = [];
  const resp = (a) => ({ ok: a.ok, status: a.ok ? 200 : 400, headers: { get: () => null }, json: async () => (a.ok ? a.data : { error: a.error }) });
  const m = createStaffMessages(
    { push: (_t, line) => (ev.push(['copy', j(line)]), true), setShown: (_t, on) => ev.push(['shown', on]) },
    {
      fetch: (url, init) => {
        if (url.endsWith('/v1/safety/staff-message-ok')) {
          ev.push(['sayOk', JSON.parse(init.body).id]);
          return Promise.resolve(resp({ ok: true, data: {} }));
        }
        ev.push(['ask']);
        return new Promise((r) => asks.push((a) => r(resp(a))));
      },
      storage: { getItem: () => (session ? JSON.stringify({ secret: 's3cret' }) : null), setItem() {}, removeItem() {} },
      show: ({ from, text, onOk }) => (ev.push(['show', from, text]), boxes.push(onOk)),
      now: () => clock,
      wait: (fn, ms) => (ev.push(['wait', ms]), waits.push(fn)),
    },
  );
  for (let k = 0; k < 25; k++) {
    clock += pick([0, 1000, 2500, 6000]);
    const opts = ['heard', 'heard', 'session'];
    if (asks.length) opts.push('answer', 'answer', 'answer');
    if (boxes.length) opts.push('ok', 'ok');
    if (waits.length) opts.push('fire');
    const op = pick(opts);
    const st = [op, clock];
    if (op === 'heard') st.push(pick(['m1', 'm2', 'm6', 7, null]));
    else if (op === 'session') st.push((session = R() < 0.8));
    else if (op === 'answer') st.push(msgAnswer());
    script.push(st);
    ev.push(['step', k]);
    if (op === 'heard') m.heard(st[2]);
    else if (op === 'answer') asks.shift()(st[2]);
    else if (op === 'ok') boxes.shift()();
    else if (op === 'fire') waits.shift()();
    await flush();
  }
  ev.push(['list', m.list()]);
  add('messages', [script], ev);
}

// ---- the staff region map
const hiddenTok = `v1.${b64({ hd: 1, sub: 'staff' })}.sig`, shownTok = `v1.${b64({ sub: 'staff' })}.sig`;
const travF = () => ({ id: pick(['p1', 'p2', 'p3']), sub: pick(['acct1', undefined]), name: pick(['Ann', undefined]), ag: pick([0, 5, 400, undefined]),
  p: R() < 0.85 ? { px: int(-3000, 3000), py: int(-3000, 3000), fx: int(0, 255), fy: int(0, 255), m: pick([0, 1, 2, 3, 4, 1.5]), tv: pick([0, 1]) } : undefined });
for (let n = 0; n < 50; n++) {
  let clock = 0, canOpen = true, status = 'open', link = null;
  const ev = [], script = [];
  class FakeSession {
    constructor(opts) { this.opts = opts; link = this; }
    get status() { return status; }
    join(room) { ev.push(['join', room]); }
    leave() { ev.push(['leave']); }
    tick() {}
  }
  const map = createStaffMap({
    main: () => (canOpen ? { url: 'wss://relay', mintToken: async (room) => room && mintTok } : null),
    post: (m) => ev.push(['post', j(m)]),
    Session: FakeSession,
    WS: class {},
    now: () => clock,
  });
  let mintTok = null;
  for (let k = 0; k < 30; k++) {
    clock += pick([0, 300, 1000, 5000, 11000, 200000]);
    const op = pick(['pick', 'welcome', 'trav', 'trav', 'left', 'mint', 'tick', 'tick', 'tick', 'relink', 'status']);
    const st = [op, clock];
    if (op === 'pick') st.push(pick([0, 5, 5, 61, 62, 70, 71, -1, null, '5', 2.5]), (canOpen = R() < 0.85));
    else if (op === 'relink') st.push((canOpen = R() < 0.85));
    else if (op === 'welcome') st.push(Array.from({ length: int(0, 4) }, travF));
    else if (op === 'trav') st.push(travF());
    else if (op === 'left') st.push(pick(['p1', 'p2', 'p9']));
    else if (op === 'mint') st.push(pick(['hidden', 'shown', 'none']));
    else if (op === 'status') st.push((status = pick(['open', 'connecting', 'closed'])));
    script.push(st);
    ev.push(['step', k]);
    if (op === 'pick') map.pick(st[2]);
    else if (op === 'relink') map.relink();
    else if (op === 'welcome') link?.onTravellerRoom?.(st[2]);
    else if (op === 'trav') link?.onTraveller?.(st[2]);
    else if (op === 'left') link?.onTravellerLeft?.(st[2]);
    else if (op === 'mint') {
      mintTok = st[2] === 'hidden' ? hiddenTok : st[2] === 'shown' ? shownTok : null;
      await link?.opts.mintToken('chat:region.5');
    } else if (op === 'tick') map.tick();
    await flush();
  }
  ev.push(['answer', j(map.answer())]);
  add('map', [script], ev);
}

// ---- the staff teleport client
const dests = [
  { kind: 'exterior', pixel: { x: 10, y: 20 }, pos: [1, 2, 3], yaw: 0, pitch: 0 },
  { kind: 'exterior', pixel: { x: -900, y: 4000 }, pos: [4, 5, 6], yaw: 1, pitch: 0 },
  { kind: 'dungeon', pixel: { x: 10, y: 20 }, pos: [0, 0, 0], yaw: 0, pitch: 0, mapId: 77, whole: true },
];
const tpFrame = (nonce) =>
  pick([
    { k: 'capture', ticket: pick(['t1', 't2']) },
    { k: 'pull', ticket: 't3', dest: pick(dests) },
    { k: 'result', nonce, id: 'p1', name: 'Ann', dest: pick(dests) },
    { k: 'result', nonce, id: 'p1', name: 'Ann', dest: pick(dests), fb: 'missing' },
    { k: 'result', nonce, error: pick(['offline', 'busy', 'frozen']) },
    { k: 'result', nonce: 'tp-999', error: 'offline' },
    { k: 'bogus' },
  ]);
for (let n = 0; n < 50; n++) {
  let clock = 0, sendOk = true, serial = 0;
  const ev = [], timers = [], lands = [], script = [];
  const canLand = R() < 0.8;
  const c = createStaffTeleportClient({
    send: (f) => (ev.push(['send', j(f)]), sendOk),
    capture: () => (st0.cap === 'throw' ? (() => { throw new Error('x'); })() : { dest: dests[0] }),
    pulled: canLand ? (dest) => (ev.push(['land', j(dest)]), new Promise((r, x) => lands.push([r, x]))) : null,
    setTimer: (fn, ms) => (timers.push({ fn, at: clock + ms }), timers.length),
    clearTimer: (id) => { if (timers[id - 1]) timers[id - 1].fn = null; },
  });
  let st0 = {};
  const settle = (p) => p.then((m) => ev.push(['ok', j(m)]), (e) => ev.push(['err', e.message]));
  for (let k = 0; k < 20; k++) {
    clock += pick([0, 1000, 5000, 9000, 31000]);
    const opts = ['ask', 'pull', 'recv', 'recv', 'recv', 'time', 'cancel'];
    if (lands.length) opts.push('landed', 'landed');
    const op = pick(opts);
    const st = [op, clock];
    if (op === 'ask') st.push(pick([{ name: 'Ann' }, { id: 'p1' }, { id: 'p1', cap: 1 }]), (sendOk = R() < 0.85));
    else if (op === 'pull') st.push({ acct: 'acct1' }, pick(dests), (sendOk = R() < 0.85));
    else if (op === 'recv') st.push(tpFrame(`tp-${serial}`), pick(['ok', 'throw']));
    else if (op === 'landed') st.push(pick([{}, { error: 'busy' }, { error: 'weird' }, 'throw']));
    script.push(st);
    st0 = { cap: st[3] };
    ev.push(['step', k]);
    if (op === 'ask') { serial++; settle(c.ask(st[2])); }
    else if (op === 'pull') { serial++; settle(c.pull(st[2], st[3])); }
    else if (op === 'recv') c.receive(st[2]);
    else if (op === 'cancel') c.cancel();
    else if (op === 'time') {
      for (const t of timers) if (t.fn && t.at <= clock) { const fn = t.fn; t.fn = null; fn(); }
    }
    else if (op === 'landed') { const [r, x] = lands.shift(); st[2] === 'throw' ? x(new Error('x')) : r(st[2]); }
    await flush();
  }
  add('tpClient', [canLand, script], ev);
}

// ---- following a player by /tp @player
const owner = 'a'.repeat(32), chr = 'b'.repeat(16);
const tpAnswer = () => ({
  id: pick(['p1', 'p1', 'p1', 'p2']),
  ...pick([{ dest: pick(dests) }, { note: { px: 10, py: 20, in: 0, wx: 1, wy: 2, wz: 3 } }, { note: { px: 3, py: 4, in: 1, rk: 'dungeon:m77' } },
    { note: { px: 3, py: 4, in: 2, rk: `owned:${owner}.${chr}:12.300`, bk: 300 } }, { note: { px: 3, py: 4, in: 2, rk: 'world:1,2', bk: 5 } }, {}]),
});
for (let n = 0; n < 80; n++) {
  const answers = Array.from({ length: 12 }, tpAnswer);
  const allowed = answers.map(() => R() < 0.93);
  const ev = [];
  let asked = 0;
  try {
    const out = await followStaffPlayer('Ann', {
      ask: async (t) => (ev.push(['ask', j(t)]), answers[asked++]),
      prepare: async (d) => ev.push(['prepare', staffDestinationKey(d)]),
      place: async (d) => ev.push(['place', staffDestinationKey(d)]),
      allowed: () => allowed[asked - 1],
    });
    ev.push(['done', j(out)]);
  } catch (e) {
    ev.push(['fail', e.message]);
  }
  add('followTp', [answers, allowed], ev);
}

// ---- the panel's door
for (let n = 0; n < 30; n++) {
  let clock = 0, handler = null, panel = null;
  const ev = [], timers = [], script = [];
  const win = { location: { origin: 'https://game' }, postMessage: (m) => ev.push(['post', j(m)]), addEventListener: (_t, fn) => (handler = fn) };
  const hasRelink = R() < 0.8, hasPilot = R() < 0.8, hasPull = R() < 0.8;
  const hookObj = { follow: (s) => ev.push(['follow', j(s)]), unlock: () => ev.push(['unlock']) };
  const door = staffHookDoor(win, () => hookObj, {
    setTimer: (fn, ms) => (ev.push(['wait', ms]), timers.push(fn), timers.length),
    clearTimer: () => {},
    relink: hasRelink ? () => ev.push(['relink']) : null,
    now: () => clock,
    mapOf: () => ({ pick: (r) => ev.push(['pick', j(r)]), regions: () => ['A', 'B'] }),
    placesOf: () => null,
    pilot: hasPilot ? (m) => ev.push(['pilot', j(m)]) : null,
    pull: hasPull ? (sub) => (ev.push(['pull', sub]), new Promise(() => {})) : null,
  });
  for (let k = 0; k < 25; k++) {
    clock += pick([0, 1000, 2500, 4000]);
    const m = pick([
      { dfoStaff: 'hook?' }, { dfoStaff: 'follow', sub: pick(['acct1', 5, undefined]) }, { dfoStaff: 'unlock' }, { dfoStaff: 'relink' },
      { dfoStaff: 'token', sub: 'acct1', room: 'room1', tok: pick(['tok', null, 'x'.repeat(1025), 4]) }, { dfoStaff: 'token', sub: 'acct2', room: 'room1', tok: 'tok' },
      { dfoStaff: 'token', sub: 'acct1', room: 'room1' }, { dfoStaff: 'tags', list: [{ sub: 'acct1', level: 'high', why: 'w' }], dist: 50 }, { dfoStaff: 'tags' },
      { dfoStaff: 'map?', region: pick([3, null, 'x']) }, { dfoStaff: 'regions?' }, { dfoStaff: 'places?', region: pick([3, 62, null]) }, { dfoStaff: 'here?' },
      { dfoStaff: 'pilot', on: true, ev: 'e1' }, { dfoStaff: 'pilot', on: 'yes' }, { dfoStaff: 'pilot', on: false, ev: 'e1', why: 'fell' },
      { dfoStaff: 'pull', sub: pick(['acct1', 'a', 7]) }, { dfoStaff: 7 }, { other: 1 }, 'text',
    ]);
    const fire = R() < 0.15 && timers.length;
    script.push([clock, m, fire]);
    ev.push(['step', k]);
    if (fire) { timers.shift()(); }
    let tok = 'unasked';
    if (m?.dfoStaff === 'token') door.askToken('acct1', 'room1').then((t) => (tok = t));
    handler({ source: win, origin: 'https://game', data: m });
    await flush();
    if (m?.dfoStaff === 'token') ev.push(['tok', tok === 'unasked' ? 'pending' : tok]);
    ev.push(['panel', door.panel(), j(door.tags())]);
  }
  add('door', [hasRelink, hasPilot, hasPull, script], ev);
  void panel;
}

// ---- the follow's state (createStaffHook) with fake links
const notePose = () => ({ px: int(0, 20), py: int(0, 20), in: pick([0, 1, 2]), rk: pick(['world:1,2', 'world:-3,4', 'dungeon:m77', 'interior:m5.1', `owned:${owner}.${chr}:12.300`, 'chat:world']),
  ly: pick([0, 2]), bk: pick([300, 5, undefined]), wx: pick([1.5, undefined]), wy: 2, wz: pick([3, 70000]) });
for (let n = 0; n < 50; n++) {
  let mainOn = true, eye = null;
  const ev = [], script = [];
  class FakeSession {
    constructor(opts) { this.opts = opts; this.room = null; this.peers = new Map(); if (opts.presence) eye = this; }
    get welcomed() { return !!this.room; }
    join(room, at) { if (this.opts.presence) { ev.push(['join', room, j(at), this.layerHint ?? 0]); this.room = room; } else this.room = room; }
    sendPose(at) { ev.push(['pose', j(at)]); }
    leave() { if (this.opts.presence) { ev.push(['leaveEye']); eye = null; } }
    tick() {}
    leaseFrom() {}
    sendLease() {}
    drawable() { return []; }
  }
  const h = createStaffHook({ main: () => (mainOn ? { url: 'wss://relay' } : null), askToken: async () => 'tok', Session: FakeSession, WS: class {} });
  for (let k = 0; k < 30; k++) {
    const op = pick(['follow', 'follow', 'unlock', 'on', 'note', 'note', 'in', 'gone', 'out', 'tick', 'tick', 'tick', 'see', 'main']);
    const st = [op];
    if (op === 'follow') st.push(pick(['acct1', 'acct1', 'acct2', 'a']), pick([null, { room: 'dungeon:m77', id: 'sock1', ly: 2 }, { room: 'chat:world' }, { room: 'world:1,2', ly: 2.5 }, { room: '' }]));
    else if (op === 'on' || op === 'gone' || op === 'out') st.push(pick(['acct1', 'acct2']));
    else if (op === 'note') st.push(pick(['acct1', 'acct2']), notePose());
    else if (op === 'in') st.push(pick(['acct1', 'acct2']), pick(['world:1,2', 'world:3,4', 'dungeon:m77']), pick([undefined, 3]), pick([undefined, 'sock2']));
    else if (op === 'see') st.push(R() < 0.7 ? { x: int(-5, 5) * 40000, y: 1, z: int(-5, 5) * 40000, yaw: 0.5, pitch: 0, mv: 1 } : null, pick(['acct1', 'acct2']), pick(['sock1', 'sock2', 'x']));
    else if (op === 'main') st.push((mainOn = R() < 0.8));
    script.push(st);
    ev.push(['step', k]);
    if (op === 'follow') h.follow(st[1], st[2]);
    else if (op === 'unlock') h.unlock();
    else if (op === 'on' || op === 'gone' || op === 'out') h.heard({ k: op, sub: st[1], ...(op === 'out' ? { room: 'world:1,2' } : {}) });
    else if (op === 'note') h.heard({ k: 'note', sub: st[1], p: st[2] });
    else if (op === 'in') h.heard({ k: 'in', sub: st[1], room: st[2], ...(st[3] ? { ly: st[3] } : {}), ...(st[4] ? { id: st[4] } : {}) });
    else if (op === 'see') { if (eye) eye.peers = new Map(st[1] ? [['k', { sub: st[2], id: st[3], shown: st[1] }]] : []); }
    else if (op === 'tick') h.tick();
    ev.push(['state', h.locked(), h.target(), h.room(), j(h.place())]);
  }
  add('followHook', [script], ev);
}

// ---- the report desk with a fake service
const head = (id, read = false, state = 'open') => ({ id, kind: 'bug', state, subject: `About ${id}`, sentAt: 100, read, from: 'Ann' });
const RID = (k) => `report${String(k).padStart(12, '0')}`;
const serviceAnswer = (path) => {
  if (R() < 0.12) return { ok: false, error: pick(['server', 'auth', 'not-report-reader', 'rate']) };
  if (path === '/v1/report/send') return { ok: true, data: { id: RID(int(1, 5)), repeat: R() < 0.3 } };
  if (path === '/v1/report/mine') return { ok: true, data: { reports: [head(RID(1)), head(RID(2), true), { bad: 1 }] } };
  if (path === '/v1/report/inbox') return { ok: true, data: { reports: Array.from({ length: int(0, 3) }, () => head(RID(int(1, 6)), R() < 0.5)), more: R() < 0.4, ...(R() < 0.8 ? { unread: int(0, 5), open: int(0, 9) } : {}) } };
  if (path === '/v1/report/read') return { ok: true, data: { report: { ...head(RID(int(1, 3))), body: 'The words of it', context: { app: 'desktop' } } } };
  return { ok: true, data: { ok: true } };
};
for (let n = 0; n < 40; n++) {
  let secret = 'sec1', mint = 0;
  const ev = [], script = [];
  const desk = new ReportDesk({
    ioOf: () => (secret ? { secret, storage: null, fetch: async (url, init) => {
      const path = new URL(url).pathname;
      const a = serviceAnswer(path);
      ev.push(['call', path, JSON.parse(init.body ?? 'null'), a]);
      return { ok: a.ok, status: a.ok ? 200 : 400, headers: { get: () => null }, json: async () => (a.ok ? a.data : { error: a.error }) };
    } } : null),
    rid: () => `rid${++mint}xxxxxxx`,
    context: () => ({ app: 'browser' }),
    onCounts: (c) => ev.push(['counts', c]),
  });
  for (let k = 0; k < 14; k++) {
    const op = pick(['draft', 'draft', 'send', 'send', 'mine', 'inbox', 'inbox', 'open', 'close', 'secret']);
    const st = [op];
    if (op === 'draft') st.push(pick([{ kind: 'bug' }, { subject: 'A title' }, { body: 'Some words that count' }, { kind: 'exploit', subject: 'Dupe', body: 'Steps to dupe gold here' }, { body: 'short' }]));
    else if (op === 'inbox') st.push(pick(['open', 'closed']), R() < 0.4);
    else if (op === 'open') st.push(RID(int(1, 3)));
    else if (op === 'close') st.push(RID(int(1, 3)), pick(['fixed', 'open', 'wontfix']));
    else if (op === 'secret') st.push((secret = pick(['sec1', 'sec2', null])));
    ev.push(['step', k, op]);
    let out = null;
    if (op === 'draft') desk.setDraft(st[1]);
    else if (op === 'send') out = await desk.send();
    else if (op === 'mine') out = await desk.loadMine();
    else if (op === 'inbox') out = await desk.loadInbox(st[1], { more: st[2] });
    else if (op === 'open') out = await desk.open(st[1]);
    else if (op === 'close') out = await desk.close(st[1], st[2]);
    await flush();
    // the calls' answers came from the fake: the script replays them in order
    script.push(st);
    ev.push(['out', j(out)]);
    ev.push(['desk', j({ draft: desk.draft, mine: desk.mine, mineError: desk.mineError, inbox: desk.inbox, inboxMore: desk.inboxMore, inboxError: desk.inboxError,
      counts: desk.counts, opened: [...desk.opened.entries()], lastSend: desk.lastSend, closing: [...desk.closing], sending: desk.sending })]);
  }
  add('desk', [script], ev);
}

console.log(`powers/staff_flows: ${write('staff_flows.json')} cases`);
