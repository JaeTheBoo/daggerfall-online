// The rules of the files directly in src/scenes (crates/dfo-scenerules/src/scenes/top/*.rs).
import { wheelNotches, shipPassageRows, travelTripLine, travelWalkRate, routeDotClass } from '../../../src/scenes/travelView.js';
import { questMarkWords } from '../../../src/scenes/travelViewMarks.js';
import { stairRefusal, folkOf } from '../../../src/scenes/portHost.js';
import { staffTagWords, crowded } from '../../../src/scenes/staffViewHost.js';
import { travelRateOf } from '../../../src/systems/timeScale.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const dy of [0, 3, -120, 1000, NaN, '7']) for (const mode of [0, 1, 2]) for (const ph of [0, 600]) c.add('wheelNotches', [Number(dy), mode, ph], wheelNotches({ deltaY: dy, deltaMode: mode }, ph));
c.add('wheelNotches', [0, 0, 800], wheelNotches(null));
for (const name of ['', 'Sentinel']) for (const days of [0, 1, 3, 2.5]) for (const unwell of [false, true]) for (const own of [false, true])
  c.add('shipPassageRows', [name, 'Fare: 40 gold', days, unwell, own], shipPassageRows(name, 'Fare: 40 gold', days, unwell, own));
for (const spot of [false, true]) for (const sea of [false, true]) for (const share of [0, 0.49, 0.5, 1]) c.add('travelTripLine', ['Wayrest', share, spot, sea], travelTripLine({ name: 'Wayrest', share, spot, sea }));
const flags = ['viewUp', 'journey', 'moving', 'onFoot', 'paused', 'travels', 'onRoad'];
for (let m = 0; m < 128; m += 3) {
  const s = Object.fromEntries(flags.map((k, i) => [k, !!(m & (1 << i))]));
  if (m % 2 === 0) Object.assign(s, { viewUp: true, moving: true, onFoot: true, travels: true });
  c.add('travelWalkRate', [s, travelRateOf(false), travelRateOf(true)], travelWalkRate(s));
}
for (const r of [2, 1, 0.93, 0.925, 0.9, 0.785, 0.66, 0.55, 0.46, 0.4, 0, -1, NaN]) c.add('routeDotClass', [r], routeDotClass(r));
const titles = ['', 'Short', 'The Path of the Unfaithful Shepherd and Friends', 'Averyverylongtitlewithoutanyspacesatallandmorewords', 'A rather long title that runs exactly past     the end'];
for (const t of titles) for (const n of [0, 1, 3]) for (const left of ['', '2 days left']) {
  const quests = n ? Array.from({ length: n }, (_, i) => ({ title: i ? 'x' : t, left: i ? 'y' : left })) : [];
  c.add('questMarkWords', [n ? t : '', 'Label here', Math.max(0, n - 1), n ? left : '', '12 km'], questMarkWords({ quests, label: 'Label here' }, '12 km'));
}
for (const way of ['up', 'down']) for (let m = 0; m < 16; m++) {
  const now = { walking: !!(m & 1), onFoot: !!(m & 2), sailing: !!(m & 4), foes: !!(m & 8) };
  c.add('stairRefusal', [way, now.walking, now.onFoot, now.sailing, now.foes], stairRefusal(way, now));
}
for (const key of ['port:207,213', 'port:1500,300', 'x']) for (const role of ['recruit', 'sailor', 'worker']) for (const i of [0, 1, 7, 12])
  c.add('folkOf', [key, role, String(i)], folkOf(key, role, i));
for (const flag of [null, { level: 0, why: 'spam' }, { level: 2, why: 'gold for nothing', watch: true }, { watch: 1 }]) for (const mon of [0, 1, 4]) for (const con of [false, true])
  c.add('staffTagWords', [flag?.level ? flag.why : null, !!flag?.watch, mon, con], staffTagWords(flag, mon, con));
const T = [[100, 100, 'Ann', ''], [110, 105, 'Bo', 'WATCH'], [200, 100, 'Cyrus the Great', 'gold for nothing'], [260, 104, 'Di', ''], [600, 400, 'Ed', ''], [640, 400, 'Fa', 'concealed']];
for (const n of [1, 3, 4, 6]) {
  const tagged = T.slice(0, n).map(([x, y, name, line], i) => ({ p: { x, y }, m: { id: 'p' + i, name, line } }));
  c.add('crowded', [tagged.map((t) => [t.m.id, t.m.name, t.m.line, t.p.x, t.p.y])], crowded(tagged).map((g) => ({ key: g.key, x: g.x, y: g.y, members: g.members.map((m) => m.id) })));
}
console.log(`scenerules scenes_top: ${c.write('scenes_top.json')} cases`);
