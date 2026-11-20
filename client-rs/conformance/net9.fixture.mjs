// dfo-net foe_feed and chat_safety: what the world frame's foe tells and the chat's line menus read and send, recorded
// off the real JS. Writes fixtures/net9/net9.json, read by crates/dfo-net/tests/net9_feed.rs:
// - glint: a puppet's wind-ups off its owner's records (ai/puppetBlows.js applyBlowRecord on records projected by
//   net/wire.js validFoeRecord, stepped by puppetBlowTurn) and the glint ai/tactics.js foeGlint reads off it;
// - bosses: a frame's staff event mini boss (world/raidShared.js validStaffBossTags and validRaidTags);
// - chat: the real chat log (net/chat.js ChatLog) under the real safety host (scenes/chatSafetyHost.js): a line's menu
//   for a player and for each staff glyph, the lines a report carries, and the requests each press sends through the
//   account client over a fake fetch.
// Synthetic data only.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net9');
const src = '../../src/';
await import('../../test/modsOff.js');

// ---- glint ----
const { validFoeRecord } = await import(`${src}net/wire.js`);
const { applyBlowRecord, puppetBlowTurn } = await import(`${src}ai/puppetBlows.js`);
const { foeGlint } = await import(`${src}ai/tactics.js`);

const wo = [1, 0, 2];
const W = (wk, wl, wn, extra = {}) => ({ i: 7, wk, wy: 0.25, wl, wo, wn, ...extra });
// [op, at (s), record]: `rec` applies a record as exteriorFoes.js does, `read` steps the puppet and reads its glint
const SCRIPT = [
  ['rec', 10, { i: 7, t: 5, h: 50 }],
  ['read', 10],
  ['rec', 10.1, W(0, 700, 1)],
  ['read', 10.1], ['read', 10.3], ['read', 10.75], ['read', 10.79], ['read', 10.81],
  ['rec', 11, W(2 + 8, 500, 2)], // an iron slam, late: part filled
  ['read', 11], ['read', 11.2], ['read', 11.45],
  ['rec', 11.46, W(2 + 8 + 32, 0, 2)], // its owner's landing
  ['read', 11.46],
  ['rec', 12, W(1 + 16, 800, 3)], // a feint never glints
  ['read', 12.1],
  ['rec', 12.2, { i: 7 }], // its owner cut it
  ['read', 12.2],
  ['rec', 13, W(3, 3000, 4)], // a long ring
  ['read', 13.5],
  ['rec', 13.6, { i: 7, ws: 1 }], // staggered: broken
  ['read', 13.6],
  ['rec', 14, W(4, 300, 5)], // a charge
  ['rec', 14.1, W(5, 900, 6)], // another serial: the charge landed there
  ['read', 14.1], ['read', 14.5],
  ['rec', 15, W(6, 400, 6)], // the same serial again: nothing new
  ['read', 15],
  ['rec', 16, W(6, 400, 7, { ws: 2 })], // a wind-up while overreached
  ['read', 16.1],
  ['rec', 16.2, { i: 7, ws: 2 }],
  ['read', 16.2],
  ['rec', 17, { i: 7, wk: 9, wy: 0.25, wl: 100, wo, wn: 8 }], // `wk & 7` 1 + iron 8
  ['read', 17.01],
  ['rec', 18, { i: 7, wk: 7, wy: 0.25, wl: 100, wo, wn: 9 }], // a shape no wire kind is: refused whole
  ['read', 18],
  ['rec', 19, { i: 7, d: 1 }],
  ['read', 19],
];
const ai = {};
const glint = SCRIPT.map(([op, at, raw]) => {
  if (op === 'rec') {
    const r = validFoeRecord(raw);
    if (r && r.d !== 1 && (r.wk !== undefined || r.ws !== undefined || ai._tac?.puppet)) applyBlowRecord(ai, r, { origin: r.wo ?? null, now: at });
    return { op, at, rec: raw, ok: !!r };
  }
  puppetBlowTurn(ai, null, at);
  const g = foeGlint(ai, at, false);
  return { op, at, glint: g ? [...g] : null };
});

// ---- bosses ----
const { validStaffBossTags, validRaidTags } = await import(`${src}world/raidShared.js`);
const BOSS_FRAMES = [
  { sb: [[3, 200]], rz: [[3, 's.abcdef12']] },
  { sb: [[3, 200]], rz: [[4, 's.abcdef12']] },
  { sb: [[3, 100]], rz: [[3, 's.abcdef12']] },
  { sb: [[3, 200], [4, 200]], rz: [[3, '1:20:300'], [4, '1:20:300']] },
  { sb: [[3, 200]], rz: [[3, 'nope']] },
  { sb: 'x', rz: [[3, 's.abcdef12']] },
];
const bosses = BOSS_FRAMES.map((data) => {
  const b = validStaffBossTags(data.sb), r = validRaidTags(data.rz);
  return { data, bosses: [...b.keys()].filter((i) => r.has(i)) };
});

// ---- chat ----
const ac = await import(`${src}net/accountClient.js`);
const { ChatLog } = await import(`${src}net/chat.js`);
const { createChatSafetyHost } = await import(`${src}scenes/chatSafetyHost.js`);
const BASE = 'https://acct.example';
const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };
const store = new Map([[ac.SERVICE_KEY, BASE], [ac.SESSION_KEY, JSON.stringify(SESSION)]]);
const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => { store.set(k, String(v)); }, removeItem: (k) => { store.delete(k); } };
let sent = [];
let reply = () => ({ ok: true });
const fetch = async (url, init = undefined) => {
  const req = { path: String(url).slice(BASE.length), method: init?.method ?? 'GET', body: typeof init?.body === 'string' ? JSON.parse(init.body) : null };
  sent.push(req);
  const body = reply(req);
  const h = { 'content-type': 'application/json' };
  return { ok: true, status: 200, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => body, text: async () => JSON.stringify(body) };
};
const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };

let clock = 1_000_000;
// [tab, fields, at (the log's clock)]: Bob's stamped lines among others', one stale, one unstamped, one raw
const H = 3600 * 1000;
const LINES = [
  ['local', { id: 'sockCyd1', name: 'Cyd', text: 'old', at: 5, sub: 'acctCyd', sg: 'g0' }, 1_000_000],
  ['local', { id: 'sockBob1', name: 'Bob', text: 'too old', at: 6, sub: 'acctBob', sg: 'g1' }, 1_000_000],
  ['local', { id: 'sockCyd1', name: 'Cyd', text: 'hello', at: 7, sub: 'acctCyd', sg: 'g2' }, 1_000_000 + 30 * H],
  ['local', { id: 'sockDee1', name: 'Dee', text: 'unstamped', at: 8, sub: 'acctDee' }, 1_000_000 + 30 * H],
  ['local', { id: 'sockBob1', name: 'Bob', text: 'drawn', raw: 'as stamped', at: 9, sub: 'acctBob', sg: 'g3' }, 1_000_000 + 30 * H],
  ['trade', { id: 'sockBob1', name: 'Bob', text: 'buy', at: 10, sub: 'acctBob', sg: 'g4' }, 1_000_000 + 30 * H],
  ['local', { id: 'sockEve1', name: 'Eve', text: 'x', at: 11, sub: 'acctEve', sg: 'g5' }, 1_000_000 + 30 * H],
  ['local', { id: 'sockBob1', name: 'Bob', text: 'same', raw: 'same', at: 12, sub: 'acctBob', sg: 'g6' }, 1_000_000 + 30 * H],
  ['local', { name: 'Game', text: 'a notice', system: true }, 1_000_000 + 30 * H],
];
const NOW = 1_000_000 + 30 * H + 5;

let tps = [];
function makeChat(glyphs, withFollow, peers = null) {
  clock = 0;
  const log = new ChatLog({ now: () => clock });
  for (const [tab, fields, at] of LINES) {
    clock = at;
    log.push(tab, fields);
  }
  clock = NOW;
  const win = { location: { origin: 'https://game.example' }, postMessage() {}, addEventListener() {}, removeEventListener() {} };
  const host = createChatSafetyHost({
    log: () => log,
    // a room holding `peers` ([socket, account] pairs), as tpTo reads each link's peers
    links: () => (peers ? [{ room: 'r1', status: 'open', peers: new Map(peers.map(([id, sub]) => [id, { id, sub }])) }] : []),
    glyphs: () => glyphs,
    follow: () => (withFollow ? () => true : null),
    teleport: (id) => { tps.push(id); },
    fetch,
    storage,
    now: () => clock,
    win,
    doc: null,
    register: () => {},
    touch: false,
  });
  return { log, host };
}
const menuOf = (rows) => rows.map((r) => ({ label: r.label, menu: r.menu ? menuOf(r.menu) : [] }));

const chat = { lines: LINES, now: NOW, menus: [], reports: [], presses: [] };
for (const glyphs of [[], ['mod'], ['dev'], ['shadowfang']]) {
  const { log, host } = makeChat(glyphs, true);
  const lines = log.tab('local').messages;
  for (const l of lines) chat.menus.push({ glyphs, seq: l.seq, rows: menuOf(host.lineActions(l)) });
}
{
  const { log } = makeChat([], true);
  for (const sub of ['acctBob', 'acctCyd', 'acctDee', 'acctZed'])
    for (const max of [16, 2]) chat.reports.push({ sub, max, lines: log.reportLines(sub, { max }) });
  // the line menu's own report: the pressed line and the lines before it on its tab (chatSafetyHost.js lineActions)
  for (const tab of ['local', 'trade'])
    for (const l of log.tab(tab).messages)
      if (l.sub) chat.reports.push({ sub: l.sub, seq: l.seq, lines: log.reportLines(l.sub, { seq: l.seq }) });
}
// a press: the row found by its labels' path, run, and the requests it sent
// `text` picks the line (else the account's last), `out` presses signed out, `peers` stands a room's peers
async function press(glyphs, sub, path, { text = null, out = false, peers = null } = {}) {
  const { log, host } = makeChat(glyphs, true, peers);
  const line = [...log.tab('local').messages].reverse().find((l) => l.sub === sub && (text === null || l.text === text));
  if (out) store.delete(ac.SESSION_KEY);
  tps = [];
  let rows = host.lineActions(line);
  let row = null;
  for (const label of path) {
    row = rows.find((r) => r.label === label);
    rows = row?.menu ?? [];
  }
  sent = [];
  reply = () => ({ ok: true, blocks: [] });
  row.run();
  await settle();
  store.set(ac.SESSION_KEY, JSON.stringify(SESSION));
  const said = log.tab(log.active).messages.filter((m) => m.system).map((m) => m.text);
  chat.presses.push({ glyphs, sub, path, seq: line.seq, id: line.id, out, peers, sent, said, tps });
}
await press([], 'acctBob', ['Report: Spam or scams']);
await press([], 'acctBob', ['Report: Spam or scams'], { text: 'drawn' });
await press([], 'acctBob', ['Report: Spam or scams'], { out: true });
await press([], 'acctBob', ['Block'], { out: true });
await press(['dev'], 'acctBob', ['TP']);
await press(['dev'], 'acctBob', ['TP'], { peers: [['sockBob1', 'acctBob']] });
await press(['dev'], 'acctBob', ['TP'], { peers: [['sockBob1', 'acctZed']] });
await press([], 'acctDee', ['Report: Threats']);
await press([], 'acctBob', ['Block']);
await press(['mod'], 'acctBob', ['Mute…', '30 min']);
await press(['dev'], 'acctBob', ['Mute…', '7 days']);
await press(['mod'], 'acctBob', ['Ban…', '7 days', 'Confirm: ban Bob for 7 days']);
await press(['dev'], 'acctBob', ['Ban…', 'For good', 'Confirm: ban Bob for good']);
await press(['dev'], 'acctBob', ['Freeze']);

mkdirSync(OUT, { recursive: true });
writeFileSync(join(OUT, 'net9.json'), JSON.stringify({ glint, bosses, chat }, null, 1));
console.log(`net9: ${glint.length} glint steps, ${bosses.length} boss frames, ${chat.menus.length} menus, ${chat.presses.length} presses`);
