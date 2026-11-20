// The relay wire's fixtures, from the JS that rules it (src/net/wire.js, src/net/online.js, server/src/index.js).
//
// Writes fixtures/relay/:
//   kinds.json   every frame kind both ways: direction, where it is sent and read, and whether the game reaches it
//   limits.json  every scalar constant wire.js exports (crates/dfo-wire/src/relay/limits.rs holds the same values)
//   c2r.json     client -> relay frames: the text, and parseClient's verdict (its projection or its error)
//   r2c.json     relay -> client frames: the text, and whether the client's reader takes it
//
// Frames come from the JS's own builders where they exist: the game's OnlineSession senders (over a fake socket) and
// the relay's Room (over test/fakeRoom.mjs). The rest are hand frames from relay.samples.mjs, each checked by the
// JS validator that rules its kind. Every fixture is checked here before it is written: a frame the JS disagrees
// with fails the run instead of landing in a fixture.
import { mkdirSync, writeFileSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join, relative } from 'node:path';
import * as W0 from '../../src/net/wire.js';
import * as HUB_SHARDS from '../../src/net/hubShards.js';
import { OnlineSession } from '../../src/net/online.js';
import { fakeSocketClass } from '../../test/fakeSocket.mjs';
import { fakeRoom } from '../../test/fakeRoom.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, '../..');
const outDir = join(here, 'fixtures/relay');

/** wire.js's exports, and the hub shards' (net/hubShards.js: the relay reads the hub's bounds from there). */
const W = { ...HUB_SHARDS, ...W0 };

/** Every scalar constant wire.js and hubShards.js export, by name (SCREAMING_CASE only: the rest are functions and tables). */
export function wireLimits() {
  const out = {};
  for (const [k, v] of Object.entries(W)) {
    if (!/^[A-Z][A-Z0-9_]*$/.test(k)) continue;
    if (typeof v === 'string' || typeof v === 'boolean' || (typeof v === 'number' && Number.isFinite(v))) out[k] = v;
  }
  return out;
}

// ---------------------------------------------------------------- the kinds, read off the code

/** Every `m.t === '<kind>'` a function's own source tests. */
const kindsIn = (fn) => [...new Set([...fn.toString().matchAll(/m\.t === '([\w.]+)'/g)].map((x) => x[1]))];

/** Every .js file under `dir`. */
function jsFiles(dir) {
  const out = [];
  for (const n of readdirSync(dir)) {
    const p = join(dir, n);
    if (statSync(p).isDirectory()) out.push(...jsFiles(p));
    else if (n.endsWith('.js')) out.push(p);
  }
  return out;
}
const sources = (dirs) => dirs.flatMap((d) => jsFiles(join(repo, d))).map((p) => ({ file: relative(repo, p), lines: readFileSync(p, 'utf8').split('\n') }));

/** The first `file:line` in `files` that builds a frame of `kind`: a literal ({ t: 'kind' or "t":"kind"), or a helper
 *  that takes the kind as an argument (fanOut, _directedFrame, _foesFan, _holdGuild). The first file first (the
 *  session's or the Room's own), then a file named for the kind (yardPush.js for `yard`), then the rest. */
function builtAt(files, kind) {
  const k = kind.replace('.', '\\.');
  const literal = new RegExp(`(\\bt: ?'${k}'|\\\\?"t\\\\?": ?\\\\?"${k}\\\\?")`);
  const call = new RegExp(`\\w\\((\\w+, )*'${k}'[,)]`);
  const code = (l) => !/^\s*(\/\/|\*|\/\*\*)/.test(l);
  const rank = (f) => (f === files[0] ? 0 : f.file.split('/').pop().toLowerCase().startsWith(kind.toLowerCase()) ? 1 : 2);
  for (const { file, lines } of [...files].sort((a, b) => rank(a) - rank(b))) {
    const i = lines.findIndex((l) => (literal.test(l) || call.test(l)) && code(l));
    if (i >= 0) return `${file}:${i + 1}`;
  }
  return null;
}

function kindList() {
  const c2r = kindsIn(W.parseClient);
  // the second wire's two batches are read by `_receive` before `_frame`; `pong` is the runtime's answer to a ping
  const r2c = [...kindsIn(OnlineSession.prototype._frame), 'poses', 'fb', 'pong'];
  // the session's own senders first: a kind's word elsewhere in src/ may be another wire's (a card table's `act`)
  const game = sources(['src']).filter((f) => f.file !== 'src/net/wire.js').sort((a, b) => (b.file === 'src/net/online.js') - (a.file === 'src/net/online.js'));
  const relay = sources(['server/src']).sort((a, b) => (b.file === 'server/src/index.js') - (a.file === 'server/src/index.js'));
  const batches = sources(['src/net']).filter((f) => f.file === 'src/net/wire.js');   // the second wire's batches: wire2Batch
  const parseLine = (k) => { const at = W.parseClient.toString().split('\n').findIndex((l) => l.includes(`m.t === '${k}'`)); return at; };
  const wireLines = readFileSync(join(repo, 'src/net/wire.js'), 'utf8').split('\n');
  const parseStart = wireLines.findIndex((l) => l.startsWith('export function parseClient('));
  const onlineLines = readFileSync(join(repo, 'src/net/online.js'), 'utf8').split('\n');
  const frameStart = onlineLines.findIndex((l) => l.startsWith('  _frame(m, room'));
  const frameLine = (k) => {
    if (k === 'poses' || k === 'fb') return `src/net/online.js:${onlineLines.findIndex((l) => l.includes(`m.t === '${k}'`)) + 1}`;
    if (k === 'pong') return null;
    const i = onlineLines.findIndex((l, n) => n >= frameStart && l.includes(`m.t === '${k}'`));
    return i >= 0 ? `src/net/online.js:${i + 1}` : null;
  };
  const out = [];
  for (const k of c2r) {
    const sent = builtAt(game, k);
    out.push({ kind: k, dir: 'c2r', read: `src/net/wire.js:${parseStart + parseLine(k) + 1}`, sent, reached: !!sent });
  }
  for (const k of r2c) {
    const sent = builtAt(k === 'poses' || k === 'fb' ? batches : relay, k);
    // a relay kind the client's reader ignores is not reached; `pong` only answers the line's ping
    out.push({ kind: k, dir: 'r2c', read: frameLine(k), sent, reached: k !== 'pong' });
  }
  return out;
}

// ---------------------------------------------------------------- client -> relay

const ID = 'mac-0001', SECRET = 'secret-of-mac-0001', ACCT = 'acct-0001', ASECRET = 'asecret-of-0001';
const CELL = 'world:12,34', HUB = W.SOCIAL_ROOM, DUNGEON = 'dungeon:m123';
/** A pose in the middle of cell (12, 34). */
const POSE = { x: (12 * W.WORLD_CELL + 8) * W.PIXEL_UNITS, y: 12.5, z: (499 - (34 * W.WORLD_CELL + 8)) * W.PIXEL_UNITS, yaw: 0.5, pitch: -0.25, mv: 1 };

/** A game session over a fake socket, welcomed in `room`, every relay feature on: what its senders write. */
async function session(room, { host = true } = {}) {
  const { FakeWS, sockets } = fakeSocketClass();
  let t = 1_000_000;
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: ID, secret: SECRET, WebSocketImpl: FakeWS, now: () => t, acct: ACCT, asecret: ASECRET, wire2: true });
  s.join(room, POSE);
  sockets[0].open();
  await new Promise((r) => setTimeout(r, 5));
  sockets[0].receive({ t: 'welcome', id: ID, peers: [], host: host ? ID : 'zzzz-0001', world: null, now: t, v: W.RELAY_VERSION });
  for (const k of Object.keys(s)) if (/Ok$/.test(k) && s[k] === false) s[k] = true;
  t += 60_000;
  const ws = sockets[0];
  return { s, ws, sent: () => ws.sent.splice(0), tick: (ms) => { t += ms; } };
}

/** What one sender wrote: each frame text it sent, never the runtime's ping. */
async function sends(room, call, opts) {
  const h = await session(room, opts);
  const hello = h.sent().find((x) => x.startsWith('{"t":"hello"'));
  await call(h.s, h);
  return { hello, out: h.sent().filter((x) => x !== '{"t":"ping"}') };
}

const c2r = [];
/** A long frame kept small: its one long run of 'x' written as a count (`text_parts`: before, the run's length, after). */
function textOf(text) {
  const m = /x{2048,}/.exec(text);
  return m ? { text_parts: [text.slice(0, m.index), m[0].length, text.slice(m.index + m[0].length)] } : { text };
}
/** A client frame and the JS's verdict on it. `exact`: the JS sent this very text (JSON.stringify of its literal). */
function addC2R(name, text, { hasHello = true, source = 'hand', exact = false, layer = 'envelope', expect = null } = {}) {
  const r = W.parseClient(text, { hasHello });
  const kind = (() => { try { return JSON.parse(text)?.t ?? null; } catch { return null; } })();
  if (expect === 'ok' && r.error) throw new Error(`c2r ${name}: the JS refused a frame meant valid: ${r.error}`);
  if (expect === 'error' && !r.error) throw new Error(`c2r ${name}: the JS took a frame meant invalid`);
  if (c2r.some((e) => e.name === name)) name = `${name} #${c2r.filter((e) => e.name.startsWith(name)).length + 1}`;   // every name its own
  c2r.push({ name, kind, has_hello: hasHello, ...textOf(text), source, exact, layer, ...(r.error ? { error: r.error } : layer === 'gap' ? { js_takes: true } : { parsed: r }) });   // a gap's value is past what serde_json reads
}

async function buildC2R() {
  // the game's own senders
  const hub = await sends(HUB, async (s) => {
    s.sendChat('hello there');
    s.sendChat('to my party', { ch: 'party' });
    s.sendChat('waves', { me: true });
    s.sendChat('look at this', { items: [{ templateIndex: 113, name: 'Dwarven Mace' }] });
    s.sendRoll({ n: 2, m: 6, k: 1 });
    s.sendRoll({ n: 1, m: 20, k: 0 }, { ch: 'guild' });
    s.sendSocial({ k: 'party.leave' });
    s.sendSocial({ k: 'friend.request', target: 'Bran' });
    s.sendSocial({ k: 'friend.accept', acct: 'acct-0002' });
    s.sendFind('Bran');
    s.sendStage('dread');
    s.sendStage('');
    s.sendRed('The server speaks.');
    s.sendDm('The dungeon master speaks.');
    s.sendMuteOrder('m1.payload.signature');
    s.sendBanOrder('b1.payload.signature');
    s.sendGuildOrder('g1.payload.signature');
    s.sendGuildOut('o1.payload.signature');
    s.sendHomeOrder('h1.payload.signature');
    s.shareQuest({ questName: 'S0000999', displayName: 'A Letter', data: { stage: 1, flags: [1, 2] } });
    s.shareAutomap('dungeon:m123', ['0,1', '2,3']);
  });
  if (hub.hello) addC2R('hello hub (account, shards, staff box)', hub.hello, { hasHello: false, source: 'online.js _helloFrame', exact: true, expect: 'ok' });
  for (const text of hub.out) addC2R(`${JSON.parse(text).t} from online.js`, text, { source: 'online.js sender', exact: true, expect: 'ok' });
  const cell = await sends(CELL, async (s, h) => {
    s.sendPose({ ...POSE, x: POSE.x + 40, mv: 2, wd: 1, an: 3, as: 2 });
    h.tick(10_000);
    s.sendPose({ ...POSE, x: POSE.x + 80, rd: 1, rv: 2, lh: 1, cl: 1, cw: 0.3 });
    s.sendFoes({ f: [] });
    s.askGsPass();
  });
  if (cell.hello) addC2R('hello cell (laws)', cell.hello, { hasHello: false, source: 'online.js _helloFrame', exact: true, expect: 'ok' });
  for (const text of cell.out) addC2R(`${JSON.parse(text).t} from online.js`, text, { source: 'online.js sender', exact: true, expect: 'ok' });
  const dungeon = await sends(DUNGEON, async (s) => {
    s.sendWorld({ foes: [{ i: 0, hp: 10 }], piles: [] });
    s.sendWorld({ foes: [] }, { final: true });
    s.sendAct({ a: [{ i: 3, s: 1 }] });
  });
  if (dungeon.hello) addC2R('hello dungeon', dungeon.hello, { hasHello: false, source: 'online.js _helloFrame', exact: true, expect: 'ok' });
  for (const text of dungeon.out) addC2R(`${JSON.parse(text).t} from online.js`, text, { source: 'online.js sender', exact: true, expect: 'ok' });

  // hand frames for the kinds the senders above do not reach here, each the JS takes
  const P = JSON.stringify;
  const hand = {
    ping: '{"t":"ping"}',
    hello_min: P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', name: 'Bran', look: { race: 'Nord', gender: 'male', faceIndex: 0, items: [] }, pose: null }),
    hello_full: P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', name: 'Bran', look: { race: 'Nord', gender: 'female', faceIndex: 2, class: 'Spellsword', eo: 3, lg: 1, hc: 1, items: [{ templateIndex: 113, group: 'Weapons', equipSlot: 3, material: 2 }] }, pose: POSE, tok: 'abc.def-ghi.jkl', acct: 'acct-0002', asecret: 'asecret-of-0002', ps: 1, cl: 1, w2: 1, hs: 1, sp: 'abc.def.ghi', gl: 1, gv: 1, cv: 1, ll: 1, ls: 1, sm: 1, fv: 1 }),
    hello_w2_other: P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', name: 'Bran', look: {}, pose: null, w2: 2, hs: 'yes', gl: 0 }),
    say: P({ t: 'say', text: 'Restart in five minutes.' }),
    narrate: P({ t: 'narrate', text: 'The torches gutter.' }),
    renown: P({ t: 'renown', order: 'r1.payload.signature' }),
    ban: P({ t: 'ban', order: 'b1.payload.signature' }),
    guildout: P({ t: 'guildout', order: 'o1.payload.signature' }),
    yard: P({ t: 'yard', order: 'y1.payload.signature' }),
    lease_ask: P({ t: 'lease' }),
    lease: P({ t: 'lease', l: 'lease.payload.sig' }),
    find_guild: P({ t: 'find', g: 1 }),
    find_all: P({ t: 'find', all: 1 }),
    who: P({ t: 'who', id: 'bran-0001' }),
    hit: P({ t: 'hit', data: { i: 2, d: 5 } }),
    own: P({ t: 'own', data: { f: [] } }),
    grant: P({ t: 'grant', k: 'ask', id: 'g1', kind: 3, n: 2 }),
    gp: P({ t: 'gp' }),
    roll_ch: P({ t: 'roll', n: 3, m: 4, k: -2, ch: 'party' }),
    chat_item_legacy: P({ t: 'chat', text: 'see', item: { templateIndex: 1 } }),
    world_final: P({ t: 'world', data: {}, final: true }),
    max_mute: P({ t: 'mute', order: 'x'.repeat(1024) }),
    max_lease: P({ t: 'lease', l: 'x'.repeat(W.LEASE_WIRE_MAX) }),
    max_find: P({ t: 'find', q: 'q'.repeat(W.HUB_FIND_Q_MAX) }),
    max_chat_items: P({ t: 'chat', text: 'four', items: [{ a: 1 }, { b: 2 }, { c: 3 }, { d: 4 }] }),
    pose_bounds: P({ t: 'pose', p: { x: W.POSE_BOUND, y: -W.POSE_Y_BOUND, z: -W.POSE_BOUND, yaw: 100, pitch: 0 } }),
    extra_field_ignored: P({ t: 'ping', junk: [1, 2, 3] }),
  };
  // a frame carrying a field the JS drops does not round-trip: it is checked for its verdict alone
  const dropsFields = new Set(['hello_w2_other', 'extra_field_ignored']);
  for (const [name, text] of Object.entries(hand)) addC2R(name, text, { hasHello: !name.startsWith('hello'), expect: 'ok', exact: !dropsFields.has(name) });
  // a whole number written with a fraction is the same number to the JS
  addC2R('hello, offers written 1.0', '{"t":"hello","id":"bran-0001","secret":"secret-of-bran","name":"Bran","look":{},"pose":null,"w2":1.0,"gl":2.0}', { hasHello: false, expect: 'ok' });

  // the samples (relay.samples.mjs): every body kind, built and checked against its own validator
  const S = await import(pathToFileURL(join(here, 'relay.samples.mjs')).href);
  for (const [kind, list] of Object.entries(S.C2R)) for (const s of list) addC2R(`${kind}: ${s.name}`, P(s.frame), { hasHello: s.hasHello ?? true, expect: 'ok', exact: true, source: 'relay.samples.mjs' });
  // a grant parseClient takes whole: the cell's own law (grantLaw.js validGrantAsk) refuses it later, not the parse
  for (const [kind, list] of Object.entries(S.C2R_BAD)) for (const s of list.filter((x) => kind !== 'grant' || x.why !== 'validGrantAsk null')) addC2R(`${kind}: ${s.name}`, P(s.frame), { hasHello: s.hasHello ?? true, expect: 'error', layer: 'body', source: 'relay.samples.mjs' });

  // refusals parseClient makes before any kind's own body law: the Rust parse must make the same, word for word
  const bad = {
    'not JSON': ['{"t":', true],
    'not an object (number)': ['5', true],
    'not an object (null)': ['null', true],
    'an array is no kind': ['[1,2]', true],
    'unknown kind': [P({ t: 'teleport', x: 1 }), true],
    'no kind': [P({ x: 1 }), true],
    'too large, no prefix': [P({ t: 'pose', p: POSE, pad: 'x'.repeat(W.MAX_FRAME_BYTES) }), true],
    'too large, world dressed as pose': [`{"t":"world","data":{"pad":"${'x'.repeat(W.MAX_FRAME_BYTES)}"},"t":"pose"}`, true],
    'world past WORLD_FRAME_MAX': [`{"t":"world","data":{"pad":"${'x'.repeat(W.WORLD_FRAME_MAX)}"}}`, true],
    'foes past FOES_FRAME_MAX': [`{"t":"foes","data":{"pad":"${'x'.repeat(W.FOES_FRAME_MAX)}"}}`, true],
    'quest past QUEST_FRAME_MAX': [`{"t":"quest","quest":{"questName":"q","data":{"pad":"${'x'.repeat(W.QUEST_FRAME_MAX)}"}}}`, true],
    'trade past TRADE_FRAME_MAX': [P({ t: 'trade', data: { pad: 'x'.repeat(W.TRADE_FRAME_MAX) } }), true],
    'wed past WED_FRAME_MAX': [P({ t: 'wed', data: { pad: 'x'.repeat(W.WED_FRAME_MAX) } }), true],
    'holdem past HOLDEM_FRAME_MAX': [P({ t: 'holdem', k: 'look', pad: 'x'.repeat(W.HOLDEM_FRAME_MAX) }), true],
    'hello twice': [hand.hello_min, true],
    'bad id': [P({ t: 'hello', id: 'x', secret: 'secret-of-bran', look: {}, pose: null }), false],
    'bad secret': [P({ t: 'hello', id: 'bran-0001', secret: 'short', look: {}, pose: null }), false],
    'bad look': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: null, pose: null }), false],
    'bad token': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: {}, pose: null, tok: 'notatoken' }), false],
    'bad account (no secret)': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: {}, pose: null, acct: 'acct-0002' }), false],
    'bad account (ps 2)': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: {}, pose: null, ps: 2 }), false],
    'bad claim': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: {}, pose: null, cl: true }), false],
    'bad pass': [P({ t: 'hello', id: 'bran-0001', secret: 'secret-of-bran', look: {}, pose: null, sp: 'x' }), false],
    'bad pose (no x)': [P({ t: 'pose', p: { y: 0, z: 0, yaw: 0, pitch: 0 } }), true],
    'bad pose (past bound)': [P({ t: 'pose', p: { ...POSE, x: W.POSE_BOUND + 1 } }), true],
    'bad pose (string)': [P({ t: 'pose', p: { ...POSE, yaw: '1' } }), true],
    'bad chat (blank)': [P({ t: 'chat', text: '  \t ' }), true],
    'bad chat (me 1)': [P({ t: 'chat', text: 'hi', me: 1 }), true],
    'bad chat (channel)': [P({ t: 'chat', text: 'hi', ch: 'world' }), true],
    'bad chat (no items)': [P({ t: 'chat', text: 'hi', items: [] }), true],
    'bad chat (five items)': [P({ t: 'chat', text: 'hi', items: [{ a: 1 }, { a: 1 }, { a: 1 }, { a: 1 }, { a: 1 }] }), true],
    'bad chat (item array)': [P({ t: 'chat', text: 'hi', item: [1] }), true],
    'bad roll (no dice)': [P({ t: 'roll', n: 0, m: 6, k: 0 }), true],
    'bad roll (one side)': [P({ t: 'roll', n: 1, m: 1, k: 0 }), true],
    'bad roll (channel)': [P({ t: 'roll', n: 1, m: 6, k: 0, ch: 'world' }), true],
    'bad stage': [P({ t: 'stage', kind: 'party' }), true],
    'bad say': [P({ t: 'say', text: '' }), true],
    'bad narrate': [P({ t: 'narrate', text: 5 }), true],
    'bad mute (empty)': [P({ t: 'mute', order: '' }), true],
    'bad mute (long)': [P({ t: 'mute', order: 'x'.repeat(1025) }), true],
    'bad ban': [P({ t: 'ban', order: 7 }), true],
    'bad renown': [P({ t: 'renown' }), true],
    'bad guild': [P({ t: 'guild', order: '' }), true],
    'bad guildout': [P({ t: 'guildout', order: '' }), true],
    'bad yard': [P({ t: 'yard', order: '' }), true],
    'bad home': [P({ t: 'home', order: 'x'.repeat(1025) }), true],
    'bad lease (empty)': [P({ t: 'lease', l: '' }), true],
    'bad lease (long)': [P({ t: 'lease', l: 'x'.repeat(W.LEASE_WIRE_MAX + 1) }), true],
    'bad find (empty)': [P({ t: 'find', q: '' }), true],
    'bad find (q and g)': [P({ t: 'find', q: 'a', g: 1 }), true],
    'bad find (long)': [P({ t: 'find', q: 'q'.repeat(W.HUB_FIND_Q_MAX + 1) }), true],
    'bad quest (no name)': [P({ t: 'quest', quest: { data: {} } }), true],
    'bad quest (data array)': [P({ t: 'quest', quest: { questName: 'q', data: [] } }), true],
    'bad world (array)': [P({ t: 'world', data: [] }), true],
    'bad foes': [P({ t: 'foes' }), true],
    'bad hit': [P({ t: 'hit', data: [1] }), true],
    'bad act': [P({ t: 'act', data: null }), true],
    'bad own': [P({ t: 'own', data: 'x' }), true],
    'bad who': [P({ t: 'who', id: 'x' }), true],
    'bad look (frame)': [P({ t: 'look', look: 5 }), true],
    'bad trade (no data)': [P({ t: 'trade' }), true],
    'bad park (no data)': [P({ t: 'park' }), true],
    'bad caravan (no data)': [P({ t: 'caravan' }), true],
    'bad raid towns (no data)': [P({ t: 'raidtowns' }), true],
  };
  for (const [name, [text, hasHello]] of Object.entries(bad)) addC2R(name, text, { hasHello, expect: 'error' });
  // every kind but `hello` and `ping` before the hello: '<kind> before hello'
  for (const k of kindsIn(W.parseClient)) {
    if (k === 'hello' || k === 'ping') continue;
    const text = k === 'world' || k === 'foes' || k === 'own' || k === 'quest' ? P({ t: k, data: {} }) : P({ t: k });
    addC2R(`${k} before hello`, text, { hasHello: false, expect: 'error' });
  }
}

// ---------------------------------------------------------------- relay -> client

const r2c = [];
/** A relay frame, and whether the client's reader takes it (`takes`), with the reason when it does not. */
/** `takes` is what the frame was written to show; `judgeR2C` asks the client's own reader and fails on a difference. */
function addR2C(name, text, { source = 'hand', exact = true, takes = true, why = null, layer = 'envelope' } = {}) {
  const kind = (() => { try { return JSON.parse(text)?.t ?? null; } catch { return null; } })();
  if (r2c.some((e) => e.name === name)) name = `${name} #${r2c.filter((e) => e.name.startsWith(name)).length + 1}`;
  r2c.push({ name, kind, ...textOf(text), source, exact, takes, layer, ...(why ? { why } : {}), ...(kind === 'poses' || kind === 'fb' ? { unbatched: unbatched(JSON.parse(text)) } : {}) });
}
/** The frames a batch stands for, as the client's own `_receive` reads it (its `_frame` caught, not run). */
function unbatched(m) {
  const got = [];
  const reader = { _frame: (f) => got.push(f), _poses: OnlineSession.prototype._poses, _batch: OnlineSession.prototype._batch };
  if (m.t === 'poses') reader._poses(m, 'room'); else reader._batch(m, 'room');
  return got;
}

/** What the relay's Room said to its sockets, driven through test/fakeRoom.mjs. */
async function buildR2CFromRoom() {
  const tap = (ws) => { ws.raw = []; const o = ws.send.bind(ws); ws.send = (s) => { ws.raw.push(s); o(s); }; return ws; };
  const P0 = { x: 1, y: 0, z: 2, yaw: 0, pitch: 0 };
  const r = fakeRoom(DUNGEON);
  const a = tap(r.connect()), b = tap(r.connect()), c = tap(r.connect());
  await r.hello(a, 'aaaa-0001', P0);
  await r.hello(b, 'bbbb-0001', P0, { w2: 1 });
  await r.pose(a, { ...P0, x: 3, mv: 1 });
  await r.chat(b, 'hi all');
  await r.world(a, { foes: [] });
  await r.raw(b, JSON.stringify({ t: 'act', data: { a: [1] } }));
  await r.raw(b, JSON.stringify({ t: 'roll', n: 2, m: 6, k: 0 }));
  await r.raw(a, JSON.stringify({ t: 'foes', data: { f: [] } }));
  await r.raw(b, JSON.stringify({ t: 'hit', data: { i: 1 } }));
  await r.raw(c, '{"t":"pose","p":{}}');
  await r.drop(a);
  const seen = new Set();
  for (const ws of [a, b, c]) for (const text of ws.raw) {
    const k = JSON.parse(text).t;
    if (seen.has(k)) continue;
    seen.add(k);
    addR2C(`${k} from the Room`, text, { source: 'server/src/index.js Room' });
  }
}

function buildR2CHand() {
  const P = JSON.stringify;
  const pose = { x: 1, y: 0, z: 2, yaw: 0, pitch: 0, mv: 0, wd: 0, an: 0, as: 0, am: 0, sr: 0, cn: 0, cr: 0, ce: 4, ar: 0, fk: 0 };
  const look = { race: 'Nord', gender: 'male', faceIndex: 0, items: [] };
  const hand = {
    'welcome, full': P({ t: 'welcome', id: 'aaaa-0001', peers: [{ id: 'bbbb-0001', name: 'Bran', look, pose, title: 'Founder', glyphs: ['star'], lv: 3, gt: 'ABC', sub: 'acct-b' }], host: 'aaaa-0001', world: { foes: [] }, now: 1795132022159, v: W.RELAY_VERSION, gm: 'on', n: 2 }),
    'join, badged': P({ t: 'join', id: 'bbbb-0001', name: 'Bran', look, pose, title: 'Founder', lv: 3, n: 2 }),
    'leave, counted': P({ t: 'leave', id: 'bbbb-0001', n: 1 }),
    pose: P({ t: 'pose', id: 'bbbb-0001', p: { ...pose, x: 1.25, rd: 1, rv: 2, ts: 77 } }),
    'pose, the last (a death)': P({ t: 'pose', id: 'bbbb-0001', p: { ...pose, dd: 1 } }),
    pong: '{"t":"pong"}',
    'welcome, bare': P({ t: 'welcome' }),
    'red, at not a number': P({ t: 'red', text: 'hi', at: 'x' }),
    'fb with an array entry and an empty pose entry': P({ t: 'fb', f: [[1, 2], { t: 'poses', l: [[], ['a']] }, { t: 'pong' }] }),
    'chat, every field': P({ t: 'chat', id: 'bbbb-0001', name: 'Bran', text: 'hi', at: 5, sub: 'acct-b', ch: 'party', me: true, items: [{ a: 1 }], item: { a: 1 }, sg: 'stamp' }),
    'chat, staff nudge': P({ t: 'chat', ch: 'staff', sl: 12 }),
    red: P({ t: 'red', text: 'The server speaks.', at: 5 }),
    dm: P({ t: 'dm', text: 'The torches gutter.', at: 5 }),
    'muted until': P({ t: 'muted', until: 1795132022 }),
    'muted lifted': P({ t: 'muted', until: 0 }),
    banned: P({ t: 'banned', until: 1795132022 }),
    law: P({ t: 'law', order: 'm1.payload.signature' }),
    slowed: P({ t: 'slowed', ms: 4000 }),
    frozen: P({ t: 'frozen', until: 0 }),
    smsg: P({ t: 'smsg', mi: 'msg-1' }),
    restart: P({ t: 'restart', s: 300 }),
    event: P({ t: 'event', kind: 'dread', at: 1795132022159 }),
    'event ended': P({ t: 'event', kind: '' }),
    renown: P({ t: 'renown', id: 'bbbb-0001', lv: 4 }),
    'guild tag': P({ t: 'guild', id: 'bbbb-0001', gt: 'ABC' }),
    'guild none': P({ t: 'guild', id: 'bbbb-0001' }),
    lease: P({ t: 'lease', l: 'lease.payload.sig' }),
    ldo: P({ t: 'ldo', on: 1 }),
    rf: P({ t: 'rf', on: 1 }),
    n: P({ t: 'n', n: 40 }),
    found: P({ t: 'found', q: 'Bran', l: [{ id: 'bbbb-0001', name: 'Bran' }] }),
    'found guild': P({ t: 'found', g: 1, l: [] }),
    back: P({ t: 'back', p: pose }),
    'own': P({ t: 'own', id: 'bbbb-0001', data: { f: [] }, g: 1 }),
    park: P({ t: 'park', k: '0123456789abcdef01234567', id: 'bbbb-0001', name: 'Bran', data: null }),
    parks: P({ t: 'parks', data: [], now: 5 }),
    caravan: P({ t: 'caravan', data: null }),
    error: P({ t: 'error', m: 'bad pose' }),
    poses: P({ t: 'poses', l: [['bbbb-0001', { x: 3, y: 0, z: 2, yaw: 0, pitch: 0, mv: 1 }]] }),
    fb: W.wire2Batch(['["bbbb-0001",{"x":3,"y":0,"z":2,"yaw":0,"pitch":0}]', '{"t":"chat","id":"bbbb-0001","name":"Bran","text":"hi","at":5}', '["cccc-0001",{"x":4,"y":0,"z":2,"yaw":0,"pitch":0}]']),
    'fb past WIRE2_BATCH_MAX, junk and a nested batch': P({ t: 'fb', f: [5, { t: 'fb', f: [{ t: 'pong' }] }, { t: 'poses', l: [] }, { t: 'poses', l: [['a', {}], 7] }, ...Array.from({ length: W.WIRE2_BATCH_MAX }, () => ({ t: 'pong' }))] }),
    'poses past WIRE2_BATCH_MAX': P({ t: 'poses', l: Array.from({ length: W.WIRE2_BATCH_MAX + 3 }, (_, i) => [`p${i}`, { x: i, y: 0, z: 0, yaw: 0, pitch: 0 }]) }),
    'poses alone (wire2Batch)': W.wire2Batch(['["bbbb-0001",{"x":3,"y":0,"z":2,"yaw":0,"pitch":0}]', '["cccc-0001",{"x":4,"y":0,"z":2,"yaw":0,"pitch":0}]']),
  };
  for (const [name, text] of Object.entries(hand)) addR2C(name, text, { source: name === 'fb' || name.includes('wire2Batch') ? 'wire.js wire2Batch' : 'hand' });
  // the client's reader drops these, whatever its state: the Rust parse must too
  const drop = {
    'not JSON': ['{"t":', 'not JSON'],
    'not an object': ['5', 'not an object'],
    'unknown kind': [P({ t: 'teleport' }), 'unknown kind'],
    'oversize': [`{"t":"world","id":"a","data":{"pad":"${'x'.repeat(W.INBOUND_FRAME_MAX)}"}}`, 'past INBOUND_FRAME_MAX'],
    'chat with no words': [P({ t: 'chat', id: 'bbbb-0001', name: 'Bran', text: '   ' }), 'blank text'],
    'chat with no id': [P({ t: 'chat', name: 'Bran', text: 'hi' }), 'id not a string'],
    'red with no words': [P({ t: 'red', text: '' }), 'blank text'],
    'muted, bad until': [P({ t: 'muted', until: -1 }), 'until'],
    'banned, bad until': [P({ t: 'banned', until: 1.5 }), 'until'],
    'law, long order': [P({ t: 'law', order: 'x'.repeat(1025) }), 'order'],
    'slowed past a minute': [P({ t: 'slowed', ms: 60_001 }), 'ms'],
    'frozen, bad until': [P({ t: 'frozen', until: 'x' }), 'until'],
    'lease, long': [P({ t: 'lease', l: 'x'.repeat(W.LEASE_WIRE_MAX + 1) }), 'l'],
    'smsg, long': [P({ t: 'smsg', mi: 'x'.repeat(65) }), 'mi'],
    'rf, on 2': [P({ t: 'rf', on: 2 }), 'on'],
    'pose, bad': [P({ t: 'pose', id: 'bbbb-0001', p: { x: 'a' } }), 'validPose null'],
    'world, data array': [P({ t: 'world', id: 'aaaa-0001', data: [] }), 'data not an object'],
    'act, no id': [P({ t: 'act', data: {} }), 'id not a string'],
    'join, no id': [P({ t: 'join', name: 'x' }), 'id not a string'],
  };
  for (const [name, [text, why]] of Object.entries(drop)) addR2C(name, text, { takes: false, why, exact: false });
}

/** Every law's cases (relay.laws.mjs): its samples' parts, its own seeds, and their neighbours, with the law's output. */
async function buildLaws() {
  const S = await import(pathToFileURL(join(here, 'relay.samples.mjs')).href);
  const L = await import(pathToFileURL(join(here, 'relay.laws.mjs')).href);
  const more = {};   // each family's own seeds file (relay.laws.seeds.<family>.mjs)
  for (const fam of new Set(Object.values(L.LAWS).map((l) => l.family))) {
    const { SEEDS } = await import(pathToFileURL(join(here, `relay.laws.seeds.${fam}.mjs`)).href);
    for (const [k, v] of Object.entries(SEEDS)) more[k] = [...(more[k] ?? []), ...v];
  }
  const out = {};
  for (const [name, law] of Object.entries(L.LAWS)) {
    const frames = [
      ...(law.c2r ?? []).flatMap((k) => [...(S.C2R[k] ?? []), ...(S.C2R_BAD[k] ?? [])]),
      ...(law.r2c ?? []).flatMap((k) => [...(S.R2C[k] ?? []), ...(S.R2C_BAD[k] ?? [])]),
    ].map((s) => s.frame);
    const seeds = [...frames.map(law.arg), ...(L.EXTRA_SEEDS[name] ?? []), ...(more[name] ?? [])].filter((v) => v !== undefined);
    out[name] = { family: law.family, ...(law.note ? { note: law.note } : {}), cases: L.casesOf(law, seeds) };
  }
  return out;
}

/** Edges where JSON's own reading matters: numbers written as floats, keys that are array indices (JSON.parse puts
 *  them first, ascending), a count below any seat. */
function buildEdges() {
  addC2R('edge: find my guild, g written 1.0', '{"t":"find","g":1.0}', { expect: 'ok' });
  addC2R('edge: find everyone, all written 1.0', '{"t":"find","all":1.0}', { expect: 'ok' });
  addC2R('edge: world with index keys', '{"t":"world","data":{"b":1,"10":0,"2":0,"02":3,"4294967295":5}}', { expect: 'ok' });
  addR2C('edge: muted until written 1e3', '{"t":"muted","until":1e3}', { exact: false });
  addR2C('edge: slowed written 5.0', '{"t":"slowed","ms":5.0}', { exact: false });
  addR2C('edge: a negative count', '{"t":"n","n":-3}', { takes: false, why: 'below my seat' });
  addR2C('edge: world with index keys', '{"t":"world","id":"bbbb-0001","data":{"b":1,"10":0,"2":0}}', { exact: false });
}

/** Frames the JS reads and serde_json cannot (layer `gap`): a lone surrogate (a Rust string cannot hold one) and
 *  nesting past serde_json's 128 levels. tests/relay.rs pins that Rust refuses each as "not JSON". */
function buildGaps() {
  const deep = (n) => `${'['.repeat(n)}${']'.repeat(n)}`;
  addC2R('gap: chat with a lone surrogate', '{"t":"chat","text":"hi \\ud800 there"}', { layer: 'gap' });
  addC2R('gap: world nested 200 deep', `{"t":"world","data":{"a":${deep(200)}}}`, { layer: 'gap' });
  addR2C('gap: chat with a lone surrogate', '{"t":"chat","id":"bbbb-0001","name":"Bran","text":"hi \\udc00 there","at":5}', { layer: 'gap', exact: false });
  addR2C('gap: world nested 200 deep', `{"t":"world","id":"bbbb-0001","data":{"a":${deep(200)}}}`, { layer: 'gap', exact: false });
}

/** Every relay frame's `takes`, from the client's own reader (relay.judge.mjs), never from the hand that wrote it. */
async function judgeR2C() {
  const { judge } = await import(pathToFileURL(join(here, 'relay.judge.mjs')).href);
  const wrong = [];
  for (const e of r2c) {
    const text = e.text ?? `${e.text_parts[0]}${'x'.repeat(e.text_parts[1])}${e.text_parts[2]}`;
    const j = await judge(text);
    if (j.takes !== e.takes) wrong.push(`${e.name}: written to ${e.takes ? 'be taken' : 'be dropped'}, the client ${j.takes ? `takes it (${j.why} in ${j.room})` : 'drops it'}`);
    e.takes = j.takes;
    if (j.takes) e.heard = j.room ? `${j.why} in ${j.room}` : j.why;
  }
  if (wrong.length) throw new Error(`r2c frames the client reads otherwise than written:\n${wrong.join('\n')}`);
}

async function buildR2CSamples() {
  const S = await import(pathToFileURL(join(here, 'relay.samples.mjs')).href);
  for (const [kind, list] of Object.entries(S.R2C)) for (const s of list) addR2C(`${kind}: ${s.name}`, JSON.stringify(s.frame), { source: 'relay.samples.mjs' });
  for (const [kind, list] of Object.entries(S.R2C_BAD)) for (const s of list) addR2C(`${kind}: ${s.name}`, JSON.stringify(s.frame), { source: 'relay.samples.mjs', takes: false, why: s.why, layer: 'body', exact: false });
}

// ---------------------------------------------------------------- run

if (!process.env.RELAY_FIXTURE_NO_WRITE) {
  // the relay stamps the clock and rolls dice: both held still while the frames are made, so the fixtures are stable
  let laws;
  const realNow = Date.now, realRandom = Math.random, realFill = globalThis.crypto.getRandomValues;
  Date.now = () => 1_795_132_022_159;
  let seed = 7;
  Math.random = () => { seed = (seed * 16807) % 2147483647; return (seed - 1) / 2147483646; };
  globalThis.crypto.getRandomValues = (a) => { for (let i = 0; i < a.length; i++) a[i] = Math.floor(Math.random() * 256); return a; };   // the relay's dice
  try {
    await buildC2R();
    await buildR2CFromRoom();
    buildR2CHand();
    buildGaps();
    buildEdges();
    await buildR2CSamples();
    await judgeR2C();
    laws = await buildLaws();
  } finally { Date.now = realNow; Math.random = realRandom; globalThis.crypto.getRandomValues = realFill; }
  mkdirSync(outDir, { recursive: true });
  const write = (n, v) => writeFileSync(join(outDir, n), `${JSON.stringify(v, null, 1)}\n`);
  write('kinds.json', kindList());
  write('limits.json', wireLimits());
  write('lists.json', { LIVE_EVENTS: W.LIVE_EVENTS, CHAT_LINE_CHANNELS: W.CHAT_LINE_CHANNELS });
  writeFileSync(join(outDir, 'laws.json'), `${JSON.stringify(laws)}\n`);   // one line: the largest file, kept small
  write('c2r.json', c2r);
  write('r2c.json', r2c);
}
