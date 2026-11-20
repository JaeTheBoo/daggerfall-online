// map/mapWaypoints.js against crates/dfo-rulesc/src/systems/map/waypoints.rs: fixtures/rulesc/a_waypoints.json. A
// scenario is the device's two words and a script of steps; each step answers its own answer, the words stored, the
// lines said on the channels and the clock, and an add its new id (the Rust is handed it, as the host hands one).
import * as W from '../../../src/systems/map/mapWaypoints.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const store = new Map();
globalThis.localStorage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
let clock = 1000;
Date.now = () => clock;
Math.random = mulberry32(7); // the new ids the same on every run
const { add, write } = rulescCases();

for (const name of ['Hall  of\tthe\u0000King', '', '   ', null, 'x'.repeat(40), 'a  b', '\u{1F600}'.repeat(20), 'ok']) add('cleanWaypointName', [name, 'Fb'], W.cleanWaypointName(name, 'Fb'));
for (const line of ['[WP1] add abc1 10.5 20.25 blue My  Flag', '[WP1] add abc1 1400 700 nope', '[WP1] add abc1 9000 1 red x', '[WP1] add ABC 1 1 red x', '[WP1] add abc 1', '[WP1] ren abc   new name', '[WP1] col abc teal', '[WP1] col abc', '[WP1] del abc', '[WP1] del', '[WP1] zap abc', '[WP1]add abc 1 1', 'hello', '[WP1] add abcdefghijklmnopqrstuvwxy 1 1 red x', '[WP1] add a -8191.5 8191.9 white w'])
  add('decodeWaypointLine', [line], [W.decodeWaypointLine(line), W.isWaypointLine(line)]);
add('consts', [], [W.WAYPOINT_KINDS, W.WAYPOINT_STORE_KEY, W.WAYPOINT_SHOW_KEY, W.WAYPOINT_COLORS, W.WAYPOINT_KIND_COLOR, W.WAYPOINT_NAME_MAX, W.WAYPOINT_MAX_PER_KIND, W.WP_WIRE_PREFIX,
  ['title', 'personal', 'party', 'guild', 'follow', 'following', 'none'].map((k) => W.WAYPOINT_TEXT[k]), W.WAYPOINT_TEXT.defaultName(3), W.WAYPOINT_TEXT.tip('Party', true), W.WAYPOINT_TEXT.kindWord,
  W.waypointCss('teal'), W.waypointCss('zzz'), W.nativeToMapPoint(32768 * 3, 32768 * 495), W.mapPointToNative(1400.5, 700.25), W.encodeWaypointLine(['a', 'b'])]);

const stored0 = JSON.stringify({ list: [
  { id: 'old1', kind: 'party', name: ' Camp ', color: 'zzz', mx: 10, my: 10, by: 'Bob', src: 's1', at: '77' },
  { id: 'old2', kind: 'guild', name: 'Hall', color: 'gold', mx: 1400.5, my: 700, mine: false, src: 's2', grp: 'G1' },
  { id: 'old3', kind: 'bad', mx: 1, my: 1 }, { id: 5, kind: 'personal', mx: 1, my: 1 }, { id: 'old4', kind: 'personal', mx: 9000, my: 1 },
  { id: 'old5', kind: 'personal', mx: '3', my: 1 }, { id: 'old6xxxxxxxxxxxxxxxxxxxxxxxxxxxx', kind: 'personal', mx: 3, my: 4, at: -0 },
], follow: ['old2', 'nope', 7, 'old1'] });
const steps = [
  ['shown'], ['add', { kind: 'personal', mx: 5.25, my: 6.5 }], ['add', { kind: 'party', mx: 1400.123456, my: 700.98765, name: 'Rally', color: 'blue', by: 'Me' }],
  ['add', { kind: 'guild', mx: 20, my: 30 }], ['add', { kind: 'weird', mx: 1, my: 2, name: 'Waypoint 1' }], ['add', { mx: 99999, my: 1 }],
  ['sender', true], ['add', { kind: 'party', mx: 7, my: 8, name: 'Two' }], ['rename', 'NEW', 'Fresh'], ['rename', 'NEW', 'Fresh'], ['recolor', 'NEW', 'teal'], ['recolor', 'NEW', 'bogus'],
  ['follow', 'old1', true], ['follow', 'old1', true], ['follow', 'nope', true], ['toggle', 'party'], ['toggle', 'x'], ['shown'],
  ['receive', { ch: 'party', text: '[WP1] add zz1 3 4 red Theirs', id: 'p9', name: 'Ann' }], ['receive', { ch: 'party', text: '[WP1] add zz1 5 6 blue Moved', id: 'p9' }],
  ['receive', { ch: 'party', text: '[WP1] add zz1 5 6 blue Hijack', id: 'p8' }], ['receive', { ch: 'party', text: '[WP1] ren zz1 Renamed', id: 'p9' }],
  ['receive', { ch: 'guild', text: '[WP1] col old2 white', id: 's2' }], ['receive', { ch: 'guild', text: '[WP1] del old2', id: 'sX' }],
  ['receive', { ch: 'say', text: '[WP1] del zz1' }], ['receive', { ch: 'party', text: 'hi' }], ['receive', { ch: 'party', text: '[WP1] add zz1 1 1', mine: true }],
  ['receive', { ch: 'party', text: '[WP1] broken' }], ['share', 'NEW'], ['share', 'old1'],
  ['sync', { party: 'P1' }], ['sync', { party: 'P1' }], ['sync', { guild: null }], ['sync', { party: 'P2', guild: 'G9' }],
  ['add', { kind: 'party', mx: 1, my: 1, name: 'In P2' }], ['remove', 'NEW'], ['remove', 'NEW'], ['shown'], ['follow', 'old1', false], ['sender', false], ['share', 'NEW'],
];
for (const [s0, show0] of [[stored0, '{"party":false,"bogus":1}'], [null, null], ['not json', 'nope']]) {
  store.clear();
  if (s0) store.set(W.WAYPOINT_STORE_KEY, s0);
  if (show0) store.set(W.WAYPOINT_SHOW_KEY, show0);
  W._resetWaypoints();
  clock = 1000;
  const out = [];
  let sent = [];
  let lastNew = null;
  for (const [op, a, b] of steps) {
    clock += 7;
    sent = [];
    let got;
    if (op === 'shown') got = [W.shownWaypoints().map((w) => w.id), W.listWaypoints().map((w) => w.id), W.followedWaypointIds(), W.waypointKindsShown(), W.nextWaypointName()];
    else if (op === 'add') { got = W.addWaypoint(a); lastNew = got?.waypoint.id ?? lastNew; }
    else if (op === 'sender') { W.setWaypointSender(a ? (ch, text) => { sent.push([ch, text]); return ch === 'party'; } : null); got = W.waypointSharingLive(); }
    else if (op === 'rename') got = W.renameWaypoint(lastNew, b);
    else if (op === 'recolor') got = W.recolorWaypoint(lastNew, b);
    else if (op === 'follow') got = [W.setWaypointFollowed(a, b), W.isWaypointFollowed(a)];
    else if (op === 'toggle') got = W.toggleWaypointKind(a);
    else if (op === 'receive') got = W.receiveWaypointLine(a);
    else if (op === 'share') got = W.shareWaypoint(a === 'NEW' ? lastNew : a);
    else if (op === 'sync') got = W.syncWaypointGroups(a);
    else if (op === 'remove') got = W.removeWaypoint(lastNew);
    out.push([JSON.parse(JSON.stringify(got ?? null)), store.get(W.WAYPOINT_STORE_KEY) ?? null, store.get(W.WAYPOINT_SHOW_KEY) ?? null, sent, clock]);
  }
  add('scenario', [s0, show0, steps], out);
}
// The cap: the oldest of mine goes when a kind holds 64.
store.clear();
W._resetWaypoints();
for (let i = 0; i < 66; i++) W.addWaypoint({ kind: 'personal', mx: i, my: 1 });
add('cap', [], [W.listWaypoints().length, W.listWaypoints()[0].name, W.listWaypoints()[63].name, W.nextWaypointName()]);
console.log(`a_waypoints: ${write('a_waypoints.json')} cases`);
