// quest/questActionsExtension.js against crates/dfo-rulesd/src/systems/quest/qae.rs: the four actions' parse over
// made lines (the glued RaiseTime alternative, leading text, zeros, huge numbers), RaiseTime's seconds by and to an
// hour, the fatigue left, and PlayerPossesses / PlayerHandsover over seeded packs and wagons.
import {
  RaiseTime,
  ReducePlayerFatigue,
  PlayerPossesses,
  PlayerHandsover,
} from '../../../src/systems/quest/questActionsExtension.js';
import { maxFatigue } from '../../../src/systems/statMods.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const TEMPLATES = [new RaiseTime(null), new ReducePlayerFatigue(null), new PlayerPossesses(null), new PlayerHandsover(null)];
const FIELDS = {
  RaiseTime: ['hours', 'minutes', 'hoursTo', 'minutesTo', 'sayingID'],
  ReducePlayerFatigue: ['percent', 'amount'],
  PlayerPossesses: ['numberOfItems', 'itemClass', 'itemSubClass'],
  PlayerHandsover: ['numberOfItems', 'itemClass', 'itemSubClass'],
};
function parse(line) {
  for (const t of TEMPLATES) {
    if (!t.test(line)) continue;
    const a = t.createNew(line, null);
    if (!a) return null;
    return [a.constructor.typeName, ...FIELDS[a.constructor.typeName].map((k) => a[k])];
  }
  return null;
}
const LINES = [
  'raise time by 1:30', 'raise time by 0:00', 'raise time by 00:05', 'raise time to 7:00 saying 1010', 'raise time to 7:00',
  'raise time to 30:99 saying 5', 'raise time to 0:0 saying 1', 'raise time to 6:15raise time by 2:10 saying 1011',
  'raise time by 2:10 saying 1011', 'x raise time by 3:4 and raise time to 5:6 saying 7', 'raise time by 3:',
  'raise time by 99999999999999999999999:1', 'Raise time by 1:00', 'raise time by  1:00', 'raise time by 1:00:00',
  'reduce player fatigue by 25', 'reduce player fatigue on 640', 'reduce player fatigue by 0', 'reduce player fatigue',
  'reduce player fatigue on 3 reduce player fatigue by 9', 'player possesses 3 items class 15 subclass 2',
  'player possesses 0 items class 0 subclass 0', 'when player possesses 12 items class 17 subclass 11 yes',
  'player handsover 5 items class 16 subclass 4', 'player handsover 5 items class 16 subclass', 'player handsover x',
  '', 'start timer _t_', 'raise time by ١:٢', 'é raise time by 1:2',
];
for (const l of LINES) add('parse', [l], parse(l));

const rnd = mulberry32(17);
for (let k = 0; k < 80; k++) {
  const a = new RaiseTime(null);
  const pick = (n) => (rnd() < 0.5 ? 0 : Math.floor(rnd() * n));
  [a.hours, a.minutes, a.hoursTo, a.minutesTo, a.sayingID] = [pick(30), pick(90), pick(24), pick(60), pick(2) ? 1010 : 0];
  const sky = rnd() < 0.1 ? undefined : Math.floor(rnd() * 1e9) - (rnd() < 0.1 ? 2e9 : 0);
  const got = { raised: [], waited: [], said: [] };
  const online = rnd() < 0.3;
  a.parentQuest = {
    hooks: {
      skySeconds: sky === undefined ? undefined : () => sky,
      sharedClock: () => online,
      waitOnline: (s) => got.waited.push(s),
      raiseTime: (s) => got.raised.push(s),
    },
    showMessagePopup: (id) => got.said.push(id),
  };
  a.setComplete = () => {};
  a.update(null);
  add('raise', [a.hours, a.minutes, a.hoursTo, a.minutesTo, sky ?? 0], got.raised[0] ?? 0);
}

for (let k = 0; k < 60; k++) {
  const a = new ReducePlayerFatigue(null);
  a.percent = rnd() < 0.5 ? Math.floor(rnd() * 120) : 0;
  a.amount = rnd() < 0.5 ? Math.floor(rnd() * 9000) : 0;
  const e = { stats: { strength: Math.floor(rnd() * 100), endurance: Math.floor(rnd() * 100) }, fatigue: Math.floor(rnd() * 13000) };
  const max = maxFatigue(e),
    current = e.fatigue;
  a.parentQuest = { hooks: { playerEntity: () => e } };
  a.setComplete = () => {};
  a.update(null);
  add('fatigue', [a.percent, a.amount, current, max], e.fatigue);
}

const GROUPS = ['PlantIngredients1', 'PlantIngredients2', 'CreatureIngredients1', 'None', 'Bogus', null];
const item = () => ({
  group: GROUPS[Math.floor(rnd() * GROUPS.length)],
  templateIndex: Math.floor(rnd() * 3),
  questItem: rnd() < 0.1,
  stackCount: rnd() < 0.2 ? undefined : Math.floor(rnd() * 6),
  timeForItemToDisappear: rnd() < 0.1 ? 5 : 0,
});
for (let k = 0; k < 120; k++) {
  const items = Array.from({ length: Math.floor(rnd() * 8) }, item);
  const wagonItems = Array.from({ length: Math.floor(rnd() * 6) }, item);
  const [n, cls, sub] = [Math.floor(rnd() * 12), [15, 16, 17, -1][Math.floor(rnd() * 4)], Math.floor(rnd() * 3)];
  const before = structuredClone({ items, wagonItems });
  const e = { items, wagonItems };
  const p = new PlayerPossesses(null);
  [p.numberOfItems, p.itemClass, p.itemSubClass] = [n, cls, sub];
  p.parentQuest = { hooks: { playerEntity: () => e } };
  const has = p.checkTrigger(null);
  const h = new PlayerHandsover(null);
  [h.numberOfItems, h.itemClass, h.itemSubClass] = [n, cls, sub];
  h.parentQuest = p.parentQuest;
  let done = false;
  h.setComplete = () => (done = true);
  h.update(null);
  add('items', [before, n, cls, sub], [has, done, e.items, e.wagonItems]);
}

console.log(`quest_qae: ${write('quest_qae.json')} cases`);
