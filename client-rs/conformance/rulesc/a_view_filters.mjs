// travel/travelViewFilters.js against crates/dfo-rulesc/src/systems/travel/view_filters.rs:
// fixtures/rulesc/a_view_filters.json. A scenario is the device's two stored words and a list of steps; its answer is
// each step's answer and the words stored after it.
import * as V from '../../../src/systems/travel/travelViewFilters.js';
import { rulescCases } from './cases.mjs';

const store = new Map();
globalThis.localStorage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
const { add, write } = rulescCases();

const marks = [
  { kind: 'place' }, { kind: 'place dungeon' }, { kind: 'yard stable' }, { kind: 'far' }, { kind: 'far dungeon' }, { kind: 'lair' },
  { kind: 'band' }, { kind: 'band chase' }, { kind: 'camp' }, { kind: 'raider x' }, { kind: 'traveller', kin: 'friend', lv: 3 },
  { kind: 'traveller', kin: 'guild', lv: '12' }, { kind: 'wayfarer', lv: 50 }, { kind: 'traveller' }, { kind: 'gather', dist: 0.7 },
  { kind: 'gather', dist: 5 }, { kind: 'gather', dist: '9' }, { kind: 'gather' }, { kind: 'dest' }, { kind: 'party' }, {}, { kind: null },
  { kind: ' place' }, { kind: 'placedungeon' },
];
const steps = [
  ['shown'], ['toggle', 'towns'], ['toggle', 'nope'], ['toggle', 'travellers'], ['who', 'friends'], ['who', 'x'], ['renown'],
  ['renown'], ['node'], ['node'], ['marks'], ['renown'], ['renown'], ['renown'], ['node'], ['node'], ['marks'], ['toggle', 'gathering'],
  ['toggle', 'travellers'], ['who', 'others'], ['marks'], ['players'],
];
const scenarios = [
  [null, null], ['{"towns":false,"enemies":"no","bogus":true}', '{"friends":false,"renown":10,"nodeKm":1}'], ['not json', '{"renown":7,"nodeKm":3}'],
  ['null', 'null'], ['5', '{"nodeKm":null,"renown":40,"guild":false,"others":0}'], ['', '{"renown":-0}'], ['{}', '{"nodeKm":0.5}'],
];
for (const [f, w] of scenarios) {
  store.clear();
  if (f !== null) store.set(V.TV_FILTER_STORE_KEY, f);
  if (w !== null) store.set(V.TV_WHO_STORE_KEY, w);
  V._resetTravelViewFilters();
  const out = [];
  for (const [op, a] of steps) {
    let got;
    if (op === 'shown') got = { ...V.travelViewFilters() };
    else if (op === 'toggle') got = V.toggleTravelViewFilter(a);
    else if (op === 'who') got = V.toggleTravelViewWho(a);
    else if (op === 'renown') got = V.cycleTravelViewRenown();
    else if (op === 'node') got = V.cycleTravelViewNodeKm();
    else if (op === 'players') got = V.playersOnMaps();
    else got = marks.map((m) => V.markShown(m));
    out.push([got, store.get(V.TV_FILTER_STORE_KEY) ?? null, store.get(V.TV_WHO_STORE_KEY) ?? null]);
  }
  add('scenario', [f, w, steps], out);
}
for (const m of marks) add('markGroup', [m.kind ?? null], V.markGroup(m.kind));
add('countGroups', [marks], V.countGroups(marks));
for (const m of marks) add('isYardMark', [m], V.isYardMark(m));
for (const [p, t] of [[{ friend: true }, null], [{ gt: 'abc' }, 'ABC'], [{ gt: 'abc' }, null], [{ gt: '' }, ''], [{ gt: 5 }, '5'], [null, 'x'], [{ friend: 0, gt: 'Q' }, 'q']])
  add('travellerKin', [p, t], V.travellerKin(p, t));
const T = V.TV_FILTER_TEXT, W = V.TV_WHO_TEXT;
add('text', [], [T.title, T.towns, T.distant, T.dungeons, T.enemies, T.travellers, T.gathering, T.tip('Towns', true), T.tip('Distant', false),
  W.title, W.friends, W.guild, W.others, W.renown(0), W.renown(20), W.nodeKm(null), W.nodeKm(0.5), W.tip('Guild', true), W.renownTip, W.all(true), W.all(false), W.allTip(false), W.nodeTip,
  V.TV_KIN_COLORS.friend, V.TV_KIN_COLORS.guild, V.TV_KIN_LEGEND.friend, V.TV_KIN_LEGEND.guild]);
console.log(`a_view_filters: ${write('a_view_filters.json')} cases`);
