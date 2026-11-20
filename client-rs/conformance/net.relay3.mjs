// The relay session's feature half, recorded off the real JS: OnlineSession (src/net/online.js) on a fake socket and
// a fake clock, in each kind of room (a cell, a dungeon, the hub, a region's channel, a battle, a Hollow, a ketch, a
// breach, a caravan), hearing every feature frame the samples hold (relay.samples.mjs R2C, good and bad) and making
// every feature send, the held renown, guild and home orders, the grant and the overworld, the siege pass. Each step
// records every frame and socket, what the session told the game (each host hook by name, with its arguments), and a
// little state. Writes fixtures/net/relay3.json; crates/dfo-net/tests/net_relay3.rs replays it against the Rust machine.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

// A day past the other net fixtures' clock: a step word an earlier module said (stepSay.js) has run out by then.
const WALL = 1_790_086_400_000;
Date.now = () => WALL;

const { OnlineSession } = await import('../../src/net/online.js');
const { reconnectWave } = await import('../../src/net/reconnectWave.js');
const yard = await import('../../src/net/yardPush.js');
const wire = await import('../../src/net/wire.js');
const { R2C, R2C_BAD, C2R } = await import('./relay.samples.mjs');

// The hooks the feature frames call; each is recorded by name with its arguments.
const HOOKS = ['onWorld', 'onFoes', 'onOwnFoes', 'onHit', 'onTrade', 'onCast', 'onCard', 'onPage', 'onDuel', 'onDuelRef', 'onWed',
  'onWild', 'onWildRoom', 'onVit', 'onWildRef', 'onArena', 'onGate', 'onSiege', 'onRaid', 'onSerpent', 'onDragon', 'onWdun',
  'onRite', 'onDelve', 'onStar', 'onSdHall', 'onSdReceipt', 'onSdFight', 'onSd', 'onKetch', 'onEg', 'onWatch', 'onGrant',
  'onOverworld', 'onPark', 'onParks', 'onParkYeet', 'onCaravan', 'onAct', 'onTraveller', 'onGuildGone', 'onHoldem', 'onIliac',
  'onGambit', 'onRoll', 'onRed', 'onDm', 'onStaffMessage', 'onEvent', 'onHome', 'onSocial', 'onQuestBusy', 'onStaffTeleport',
  'onFollow', 'onRelayCfg', 'onFound', 'onParty', 'onAmap', 'onQuestShared'];
// The frames whose JS arm calls a module of its own, not a hook: the Rust port tells them as features, untested here.
const MODULE_KINDS = new Set(['maul', 'restart', 'back']);

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  const rand = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; };
  return { rand, drawn };
}

const flush = () => new Promise((r) => setImmediate(r));
const ME = 'peer-a0001';

async function run({ name, acct = true, siege = null, seed = 7, steps }) {
  let clock = 0;
  const out = [];
  const sockets = [];
  class FakeSocket {
    constructor(url) {
      this.id = sockets.length + 1;
      sockets.push(this);
      out.push({ op: 'open', sock: this.id, url });
    }
    send(text) { out.push({ op: 'send', sock: this.id, text }); }
    close(code, reason) { out.push({ op: 'close', sock: this.id, code, reason }); }
  }
  const { rand, drawn } = recordedRand(seed);
  const wave = reconnectWave({ rand, online: () => true });
  yard._resetYardPush();
  const s = new OnlineSession({
    url: 'wss://relay.example', name: 'Ada', id: ME, secret: 'secret-me-0001', look: { race: 'Breton', gender: 'female', faceIndex: 2, items: [] },
    ...(acct ? { acct: 'acct-a0001', asecret: 'asecret-a0001' } : {}),
    WebSocketImpl: FakeSocket, now: () => clock, rand, wave, ownerTm: () => 4321,
  });
  s.hears = (sub) => sub !== 'acct-blocked';
  let passes = 0;
  if (siege) s.mintSiegePass = () => (siege[passes++] ?? null);
  const told = [];
  for (const h of HOOKS) s[h] = (...args) => told.push({ ev: 'feat', on: h, args });
  s.onEvent = (ev, o) => told.push({ ev: 'feat', on: 'onEvent', args: [ev, o] });
  s.onChat = (line) => told.push({ ev: 'chat', line });
  for (const [h, kind] of [['onLaw', 'law'], ['onBanned', 'banned'], ['onSlowed', 'slowed'], ['onFrozen', 'frozen'], ['onMuted', 'muted']]) {
    s[h] = (value) => told.push({ ev: 'law', kind, value });
  }
  const sock = (n) => { if (!sockets[n - 1]) throw new Error(`relay3 ${name}: no socket ${n}`); return sockets[n - 1]; };
  const records = [];
  for (const step of steps) {
    clock = step.at;
    out.length = 0; told.length = 0;
    let ret = null;
    switch (step.op) {
      case 'join': s.join(step.room, step.pose ?? null); break;
      case 'leave': s.leave(); break;
      case 'tick': s.tick(); break;
      case 'pose': ret = s.sendPose(step.pose); break;
      case 'halo': s.setHalo(step.rooms); break;
      case 'solo': s.solo = step.on; break;
      case 'call': ret = s[step.fn](...step.args); break;
      case 'sopen': await sock(step.sock).onopen(); break;
      case 'msg': for (const d of step.list) sock(step.sock).onmessage({ data: JSON.stringify(d) }); break;
      case 'close': sock(step.sock).onclose({ code: step.code, reason: step.reason ?? '' }); break;
      default: throw new Error(`relay3: unknown step ${step.op}`);
    }
    await flush(); await flush();
    if (ret === undefined) ret = null;
    const rec = { step, ret, out: [...out], told: JSON.parse(JSON.stringify(told)) };
    if (step.op !== 'msg' && step.op !== 'call') rec.state = snapshot(s);
    records.push(rec);
  }
  records.push({ step: { at: clock, op: 'tick' }, ret: null, out: [], told: [], state: null });
  clock = records.at(-1).step.at; out.length = 0; told.length = 0; s.tick(); await flush();
  Object.assign(records.at(-1), { out: [...out], told: JSON.parse(JSON.stringify(told)), state: snapshot(s) });
  return { name, acct, siege, rands: drawn, records };
}

function snapshot(s) {
  return {
    status: s.status, room: s.room, roomCount: s.roomCount, grantMode: s.grantMode ?? null, liveEvent: s.liveEvent ?? null,
    gt: s.gt ?? null, lv: s.lv ?? 0, held: s.heldRenown(), found: s.hubFound ? [s.hubFound.q, s.hubFound.l] : null,
    online: [...s.hubOnline.keys()], guild: [...s.guildOnline.keys()], grants: [...s.grantSenders],
    peers: [...s.peers.values()].map((p) => [p.id, p.lv ?? null, p.gt ?? null]), sent: s.stats.sent, received: s.stats.received,
    chatsDropped: s.stats.chatsDropped,
  };
}

const V = 'world350';
const pose = (x, z, extra = {}) => ({ x, y: 2, z, yaw: 0.5, pitch: 0, mv: 1, ...extra });
const peer = (id, name, extra = {}) => ({ id, name, look: { race: 'Nord', gender: 'male', faceIndex: 0, items: [] }, pose: pose(10, 10, { ts: 100 }), ...extra });
const BRAN = peer('peer-b0001', 'Bran', { sub: 'acct-b0001', lv: 5, gt: 'AB12' });
const CARL = peer('peer-c0001', 'Carl', { sub: 'acct-blocked' });
const frames = (kinds) => kinds.flatMap((k) => [...(R2C[k] ?? []), ...(R2C_BAD[k] ?? [])].map((x) => x.frame)).filter((f) => !MODULE_KINDS.has(f.t));
const KINDS = Object.keys(R2C).filter((k) => !MODULE_KINDS.has(k));
const c2r = (k, i = 0) => C2R[k][i].frame;
const word = (k, i = 0) => { const { t, ...w } = c2r(k, i); return w; };
const data = (k, i = 0) => c2r(k, i).data;

// Hears every sample frame, kind by kind, then the hand-made ones, on socket `sock` from `at`.
function hearAll(sock, at, extra = []) {
  const l = KINDS.map((k, i) => ({ at: at + i * 200, op: 'msg', sock, list: frames([k]) }));
  extra.forEach((list, i) => l.push({ at: at + (KINDS.length + i) * 200, op: 'msg', sock, list }));
  return l;
}
const ticks = (from, to, every = 500) => { const l = []; for (let t = from; t <= to; t += every) l.push({ at: t, op: 'tick' }); return l; };
const calls = (at, list) => list.map(([fn, ...args], i) => ({ at: at + i * 50, op: 'call', fn, args }));

const scenarios = [];
const CELL = 'world:100,-3';
const OWN_HAND = [
  [{ t: 'host', id: 'peer-b0001' }, { t: 'world', id: 'peer-b0001', data: { m: 1 } }, { t: 'world', id: 'peer-c0001', data: { m: 2 } }],
  [{ t: 'foes', id: 'peer-b0001', g: 1, data: { f: [] } }, { t: 'foes', id: 'peer-zz01', data: { f: [] } }, { t: 'foes', id: ME, data: {} }],
  [{ t: 'own', id: 'peer-b0001', g: 1, data: { f: [] } }, { t: 'act', id: 'peer-b0001', data: { a: 1 } }, { t: 'act', id: 'peer-b0001', data: [1] }],
  [{ t: 'hit', id: 'peer-b0001', data: { o: ME, d: 5 } }, { t: 'hit', id: 'peer-b0001', data: { own: 1, o: ME } }, { t: 'hit', id: 'peer-b0001', data: { o: 'peer-zz' } }],
  [{ t: 'trade', id: 'peer-c0001', sub: 'acct-blocked', data: { to: ME, k: 'ask', s: 'abc123' } }, { t: 'cast', id: 'peer-c0001', data: { to: ME } }],
  [{ t: 'renown', id: 'peer-b0001', lv: 9 }, { t: 'renown', id: 'peer-b0001', lv: 7 }, { t: 'renown', id: ME, lv: 12 }, { t: 'renown', id: ME, lv: 0 }],
  [{ t: 'guild', id: ME, gt: 'QQ' }, { t: 'guild', id: 'peer-b0001', gt: 'ZZ9' }, { t: 'guild', id: ME }, { t: 'guild', id: 'peer-b0001', gt: 'bad tag' }],
  [{ t: 'park', k: 'a'.repeat(24), id: 'peer-b0001', name: 'Bran the very long named one of many words', data: { s: 1 }, y: 3 }, { t: 'park', k: 'bad', id: 'peer-b0001' }],
  [{ t: 'parks', now: 5000, data: [{ k: 'b'.repeat(24), id: 'peer-b0001', name: 'B', r: { s: 2 }, at: 1000, y: 1 }, { k: 'c'.repeat(24), id: ME }, null, { k: 'd'.repeat(24), id: 'x', at: 'no' }] }],
  [{ t: 'caravan', data: null }, { t: 'roll', id: 'peer-b0001', name: 'Bran', n: 2, m: 6, k: 0, dice: [6, 6], total: 12, ch: 'party' }, { t: 'roll', id: ME, n: 1, m: 6, k: 0, dice: [9], total: 9 }],
  [{ t: 'red', text: 'the server says', at: 77 }, { t: 'dm', text: 'a voice' }, { t: 'dm', text: '' }, { t: 'smsg', mi: 'm1' }, { t: 'muted', until: 99 }],
  Array.from({ length: 20 }, (_, i) => ({ t: 'page', id: 'peer-b0001', data: { to: ME, page: { head: `${i}`, lines: ['hi'] } } })),
  [{ t: 'rf', on: 0 }, { t: 'event', kind: 'rocket', at: 5 }, { t: 'ldo', on: 1 }, { t: 'n', n: 40 }],
];
scenarios.push(await run({
  name: 'cell: every feature frame heard on my cell and on a halo, and every cell send',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, gm: 'measure', peers: [BRAN, CARL], n: 3 }] },
    { at: 30, op: 'halo', rooms: ['world:101,-3'] },
    { at: 40, op: 'sopen', sock: 2 },
    { at: 50, op: 'msg', sock: 2, list: [{ t: 'welcome', v: V, peers: [], n: 1 }] },
    ...calls(60, [['sendGrant', word('grant')], ['sendGrant', word('grant', 1)], ['sendGrant', word('grant')], ['sendOverworld', 'sp', ['r268.-7.1', 'b804.271.1', 'r1.1.1']],
      ['sendOverworld', 'gr', [[1608, -40, 3], [1, 1, 1]]]]),
    ...hearAll(1, 100, OWN_HAND),
    ...hearAll(2, 20000, OWN_HAND.slice(4, 7)),
    ...ticks(40000, 41000),
    ...calls(42000, [
      ['sendFoes', { f: [{ id: 1 }] }], ['sendFoes', { f: [{ it: 1 }] }], ['sendFoes', [1]], ['sendOwnFoes', { f: [] }],
      ['sendPark', { c: 'abc12345', a: [1] }, CELL], ['sendPark', { c: 'abc12345', a: [1] }, 'world:101,-3'], ['sendPark', { c: 'abc12345' }],
      ['sendHit', { o: 'peer-b0001', d: 3 }], ['sendHit', { o: ME }], ['sendHit', { o: 'peer-b0001', own: 1 }],
      ['sendTrade', data('trade')], ['sendTrade', data('trade', 1)], ['sendCast', data('cast')], ['sendCard', data('card')],
      ['sendCard', data('card', 1)], ['sendPage', data('page')], ['sendDuel', data('duel'), {}], ['sendDuel', data('duel', 1), { room: 'world:101,-3' }],
      ['sendWed', data('wed')], ['sendWed', data('wed', 1)], ['sendTrade', { to: ME, k: 'ask', s: 'abc123' }], ['sendTrade', { to: 'peer-zz09', k: 'ask', s: 'abc123' }],
      ['sendVit', word('vit')], ['sendWild', data('wild', 1), {}], ['sendWild', data('wild', 1), { room: 'world:101,-3' }], ['sendWild', data('wild', 0), {}],
      ['setWildZone', 1], ['setWildZone', 1, false, true], ['setWildFlag', true], ['setWildZone', 0, true],
      ['sendRaid', word('raid'), CELL], ['sendRaid', word('raid'), 'world:101,-3'], ['sendRaid', word('sev'), CELL], ['sendRaid', word('raid'), 'world:5,5'],
      ['sendSerpent', word('serpent'), CELL], ['sendSerpent', word('serpent', 1), 'world:101,-3'], ['serpentReady', CELL], ['dragonReady', 'world:101,-3'], ['starReady', 'world:7,7'],
      ['sendDragon', word('dragon'), CELL], ['sendDragon', word('dragon', 1), CELL], ['sendRite', word('rite'), CELL], ['sendRite', word('rite'), 'world:101,-3'],
      ['sendStar', word('star'), CELL], ['sendStar', { ...word('star'), k: 9 }, 'world:101,-3'], ['sendSdFound', { s: 5, px: 300, py: 200 }, CELL],
      ['sendGrant', word('grant')], ['sendGrant', word('grant', 1)], ['sendGrant', { k: 'mint', id: 1, kind: 'nope', n: 2 }],
      ['sendOverworld', 'sp', ['r268.-7.1', 'b100.-3.5', 'b12.-34.5', 'r100.-3.9', 7]], ['sendOverworld', 'dg', [[100 * 8 + 1, -3 * 8 + 2, 40, 65], [1, 2, 3, 4]]],
      ['sendOverworld', 'gr', [[801, -22, 3]]], ['sendOverworld', 'xx', []],
      ['sendAct', { a: 1 }], ['askGsPass'], ['sayWhere'], ['delveReady'], ['reachesPeer', 'peer-b0001'], ['reachesPeer', 'peer-zz09'],
      ['wildCollectAt', CELL], ['wildCollectAt', 'world:101,-3'], ['heldRooms'],
    ]),
    ...ticks(46000, 47000),
    { at: 47100, op: 'leave' },
  ],
}));

const DUNGEON = 'dungeon:m5';
scenarios.push(await run({
  name: 'dungeon: the host, its memory, owned foes and hits, acts, delves',
  steps: [
    { at: 0, op: 'join', room: DUNGEON, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, gm: 'enforce', peers: [BRAN], n: 2 }, { t: 'host', id: 'peer-b0001' }] },
    ...hearAll(1, 100, OWN_HAND.slice(0, 4)),
    ...calls(20000, [
      ['sendFoes', { f: [] }], ['sendOwnFoes', { f: [1] }], ['sendHit', { o: 'peer-b0001', d: 3 }], ['sendHit', { o: 'peer-b0001', own: 1 }],
      ['sendAct', { a: 1 }], ['sendAct', { big: 'x'.repeat(5000) }], ['sendDelve', word('dv')], ['sendDelve', word('dv', 1)], ['delveReady'],
      ['askGsPass'], ['sendGrant', word('grant')], ['sendWorld', { m: 1 }],
    ]),
    { at: 21000, op: 'msg', sock: 1, list: [{ t: 'host', id: ME }] },
    ...calls(21100, [['sendFoes', { f: [] }], ['sendHit', { o: 'peer-b0001' }], ['sendWorld', { m: 2 }]]),
    { at: 22000, op: 'leave' },
  ],
}));

const HUB = wire.SOCIAL_ROOM;
const HUB_HAND = [
  [{ t: 'event', kind: 'rocket', at: 5 }, { t: 'event', kind: 'rocket', at: 5, w: 1 }, { t: 'event', kind: 'nope', at: 1 }, { t: 'event', kind: '' }],
  [{ t: 'smsg', mi: 'm-1' }, { t: 'smsg', mi: 'x'.repeat(65) }, { t: 'ldo', on: 1 }, { t: 'ldo', on: 0 }, { t: 'muted', until: 99 }, { t: 'muted', until: -1 }],
  [{ t: 'found', all: 1, l: [{ id: 'peer-b0001', name: 'Bran', sub: 'acct-b0001', title: 'warden', ts: [1, 2] }, { id: 7 }, null] }],
  [{ t: 'found', g: 1, l: [{ id: 'peer-c0001', name: 'Carl' }] }, { t: 'found', q: 'bra', l: [{ id: 'peer-b0001', name: 'Bran' }] }, { t: 'found', q: 'zed', busy: 1, l: [] }],
  [{ t: 'renown', id: ME, lv: 30 }, { t: 'red', text: 'hello all' }, { t: 'dm', text: 'narration' }],
  [{ t: 'social', k: 'error', m: 'busy' }],
];
scenarios.push(await run({
  name: 'hub: its frames, its lists, the held orders and every hub send',
  steps: [
    { at: 0, op: 'join', room: HUB },
    ...calls(5, [['sendGuildOrder', 'g-order-1'], ['sendHomeOrder', 'h-order-1'], ['sendRenownOrder', 'r-order-1', 20], ['heldRenown']]),
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, ev: { kind: 'newera', at: 3 }, ldo: 1, peers: [BRAN], n: 600 }] },
    ...ticks(100, 2100),
    ...calls(2200, [
      ['sendGuildOrder', 'g-order-2'], ['sendGuildOut', 'g-out-1'], ['sendHomeOrder', 'h-order-2'], ['sendRenownOrder', 'r-order-2', 25],
      ['sendRenownOrder', 'r-order-0', 3], ['sendRenownOrder', '', 3], ['sendGuildOrder', ''],
    ]),
    ...ticks(2600, 9600),
    { at: 9700, op: 'msg', sock: 1, list: [{ t: 'renown', id: ME, lv: 25 }] },
    ...ticks(9800, 12800),
    ...hearAll(1, 13000, HUB_HAND),
    ...calls(30000, [
      ['sendRoll', { n: 2, m: 6, k: 1 }, {}], ['sendRoll', { n: 2, m: 6, k: 1 }, { ch: 'party' }], ['sendRoll', { n: 0, m: 6, k: 1 }, {}],
      ['sendRed', 'a red line'], ['sendRed', ''], ['sendDm', 'the DM speaks'], ['sendStage', 'rocket'], ['sendStage', 'nope'], ['sendStage', ''],
      ['sendMuteOrder', 'mute-1'], ['sendBanOrder', 'ban-1'], ['sendRelayCfg', word('cfg')], ['sendRelayCfg', word('cfg', 1)], ['sendRelayCfg', { k: 'nope', v: '1' }],
      ['sendFind', '  Bran  '], ['askFind', 'Br'], ['askFind', 'Zed'], ['askFind', ''], ['sendHubWho'], ['sendGuildWho'], ['sendGuildWho'],
      ['sendStaffTeleport', word('stp')], ['sendStaffTeleport', word('stp', 1)], ['sendSocial', word('social')], ['sendSocial', word('social', 1)],
      ['sendParty', word('party').p, {}], ['sendParty', word('party').p, {}], ['sendParty', word('party').p, { force: true }], ['sendParty', word('party').p, { urgent: true }],
      ['shareQuest', { questName: 'S0000011', displayName: 'A Rat Problem', data: { stage: 1 } }], ['shareQuest', { questName: 'S2', data: {} }],
      ['shareAutomap', '12/Privateer\'s Hold', ['3:12345']], ['sendTraveller', word('trav').p],
      ['sendWdun', word('wdun')], ['sendWdun', word('wdun', 1)], ['sendSerpentSite', 3, 1000.4, 2000.6, null], ['sendSdSpent', 5],
      ['sendKetchSpent', 2], ['sendEg', 'open', { site: { px: 300, py: 200 } }], ['sendRaidTowns', 'a'.repeat(64), '[1,2,3]'],
      ['sendGateSpent', 5], ['sendGateSite', 5, 300, 200, null], ['sendGate', word('gate')], ['sendArena', word('arena')],
    ]),
    { at: 33000, op: 'msg', sock: 1, list: [{ t: 'social', k: 'error', m: 'busy' }, { t: 'quest', acct: 'acct-b0001', name: 'Ana', quest: { questName: 'S1', displayName: '', data: {} } }] },
    { at: 33100, op: 'solo', on: true },
    ...calls(33200, [['sendParty', word('party').p, {}], ['sendParty', word('party').p, {}]]),
    { at: 34000, op: 'close', sock: 1, code: 1006 },
    ...ticks(34100, 36100),
    { at: 36200, op: 'sopen', sock: 2 },
    { at: 36300, op: 'msg', sock: 2, list: [{ t: 'welcome', v: 'world110', peers: [], n: 1 }] },
    ...ticks(36400, 38400),
    { at: 38500, op: 'leave' },
  ],
}));

const REGION = 'chat:region.7';
scenarios.push(await run({
  name: 'region: travellers, its hub frames, a hop',
  steps: [
    { at: 0, op: 'join', room: REGION },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, peers: [], n: 2, tr: [] }] },
    ...hearAll(1, 100, [[{ t: 'found', all: 1, l: [{ id: 'peer-b0001', name: 'Bran' }] }, { t: 'found', q: 'x', l: [] }]]),
    ...calls(20000, [['sendTraveller', word('trav').p], ['sendTraveller', word('trav').p], ['sendTraveller', null], ['sendHubWho'], ['sendFind', 'b']]),
    { at: 21000, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'battle: the siege pass on each hello, its frames and sends',
  siege: ['sp-one', null, 'sp-three'],
  steps: [
    { at: 0, op: 'join', room: 'siege:17:5' },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, peers: [BRAN], n: 2 }] },
    ...hearAll(1, 100).filter((s) => s.list.some((f) => ['siege', 'arena', 'gate'].includes(f.t))),
    ...calls(20000, [['sendSiege', word('siege')], ['sendSiege', word('siege', 1)], ['sendSiege', { k: 'nope' }]]),
    { at: 21000, op: 'close', sock: 1, code: 1006 },
    ...ticks(21100, 23100),
    { at: 23200, op: 'sopen', sock: 2 },
    { at: 23300, op: 'join', room: 'royal:3:1' },
    { at: 23400, op: 'sopen', sock: 3 },
    { at: 23500, op: 'msg', sock: 3, list: [{ t: 'welcome', v: V, peers: [], n: 1 }] },
    ...calls(23600, [['sendSiege', word('siege')]]),
    { at: 24000, op: 'leave' },
  ],
}));

const REALMS = [
  ['sd:5.0123456789abcdef', [['sendSdTurn', 0, 1], ['sendSdTurn', 1, 2], ['sendSdRaise', 3], ['sendSdIn', 12], ['sendSdBlow', 'vt', { v: 500 }]]],
  ['kt:0123abcd.0123456789abcdef', [['sendKetch', 'in', { lv: 10 }], ['sendKetch', 'bank', { s: 13 }], ['sendKetch', 'nope', {}]]],
  ['eg:0123456789abcdef', [['sendEg', 'in', { lv: 10 }], ['sendEg', 'hit', word('eg', 1)], ['sendEg', 'open', { site: { px: 300, py: 200 } }], ['egSiteOk', { px: 300, py: 200 }]]],
  ['caravan:' + 'a'.repeat(24), [['sendCaravan', data('caravan')], ['sendCaravan', data('caravan')], ['sendCaravan', { c: 1 }]]],
  ['arena:hall', [['sendArena', word('arena')], ['sendArena', word('arena', 1)]]],
  ['gate:5', [['sendGate', word('gate')], ['sendGate', word('gate', 1)], ['sendGate', { k: 'heal', h: 5 }]]],
];
for (const [room, sends] of REALMS) {
  scenarios.push(await run({
    name: `realm ${room}: its frames and sends`,
    steps: [
      { at: 0, op: 'join', room },
      ...calls(5, sends.slice(0, 1)),
      { at: 10, op: 'sopen', sock: 1 },
      { at: 20, op: 'msg', sock: 1, list: [{ t: 'welcome', v: V, peers: [BRAN], n: 2 }] },
      ...hearAll(1, 100).filter((s) => s.list.some((f) => ['sd', 'kt', 'eg', 'arena', 'gate', 'caravan', 'raid', 'star'].includes(f.t))),
      { at: 9000, op: 'msg', sock: 1, list: [{ t: 'caravan', data: null }, { t: 'caravan', data: { a: 1 } }, { t: 'caravan', data: [1] }, { t: 'caravan' }] },
      ...calls(10000, sends),
      { at: 11000, op: 'leave' },
    ],
  }));
}

const fixture = { wall: WALL, me: ME, scenarios };
const text = JSON.stringify(fixture);
writeFileSync(join(OUT, 'relay3.json'), text);
console.log(`relay3: ${scenarios.length} scenarios, ${scenarios.reduce((n, s) => n + s.records.length, 0)} steps, ${text.length} bytes`);
