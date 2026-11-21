// The quest lens's words and news (crates/dfo-scenerules src/ui/quest/quest_lens.rs). The news runs the real
// QuestLens._diff; the memory between looks is look()'s own tail, copied here because look() needs the quest engine's
// message objects.
import { targetWords, locationInRegionText, currentObjective, QuestLens } from '../../../src/ui/quest/questLens.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const targets = [
  null, {}, { locationName: 'Daggerfall', regionName: 'Daggerfall', onMap: true, here: false, find: { regionIndex: 17 } },
  { locationName: 'Wayrest', onMap: false }, { locationName: 'Riften', regionName: 'Skyrim', onMap: false, pastBay: true },
  { regionName: 'Sentinel' }, { buildingName: 'The Rusty Nail' }, { buildingName: 'Bank', locationName: 'Aldcart', regionName: 'Kambria', here: true, onMap: false },
  { locationName: 'X', onMap: null }, { locationName: '', regionName: '' },
];
for (const tg of targets) c.add('targetWords', [tg], targetWords(tg));
c.add('locationInRegionText', ['A', 'B'], locationInRegionText('A', 'B'));
for (const ql of [null, {}, { objectives: [] }, { objectives: [{ state: 'open', optional: true, text: 'opt' }, { state: 'open', text: 'main' }] },
  { objectives: [{ state: 'done', text: 'd' }, { state: 'open', optional: true, text: 'opt' }] }, { objectives: [{ state: 'open' }] }])
  c.add('currentObjective', [ql], currentObjective(ql));

const lens = new QuestLens();
const look = (quests, ended, shelved) => {
  const events = lens._last ? lens._diff(quests, ended) : [];
  for (const q of quests) lens._known.add(q.id);
  const away = new Set(shelved);
  const last = new Map(quests.map((q) => [q.id, { title: q.title, main: q.main, clockSeconds: q.clockSeconds,
    newsKeys: q.entries.map((e) => (e.stepID != null ? `${q.id}|${e.stepID}|${e.messageID}` : `${q.id}|m${e.messageID}`)), done: q.objectivesDone.map((o) => o.id) }]));
  for (const [id, was] of lens._last ?? []) if (away.has(id) && !last.has(id)) last.set(id, was);
  lens._last = last;
  return events;
};
const q = (id, entries, o = {}) => ({ id, title: `Q${id}`, main: id === 1, clockSeconds: o.clock ?? null, urgent: o.clock != null && o.clock < 86400,
  entries: entries.map(([s, m]) => ({ key: `${id}|${s}|${m}`, stepID: s, messageID: m })), objectivesDone: o.done ?? [] });
const looks = [
  [[q(1, [[1, 10]]), q('b', [[null, 5]])], [], []],
  [[q(1, [[1, 10]]), q('b', [[null, 5]])], [], []],
  [[q(1, [[1, 10], [2, 11]], { clock: 90000 }), q('b', [[null, 5], [null, 6]], { done: [{ id: 'o1', text: 'Found it' }] })], [], []],
  [[q(1, [[1, 10], [2, 11]], { clock: 500, done: [{ id: 'a', text: 'A' }, { id: 'b', text: 'B' }] }), q(3, [[1, 1]])], [{ id: 'b', success: true }], ['b']],
  [[q(1, [[2, 11]], { clock: 400 }), q(3, [[1, 1]])], [{ id: 'b', success: true }], ['b']],
  [[q('b', [[null, 5], [null, 6], [null, 7]])], [{ id: 1, success: false }, { id: 3, success: true }], []],
  [[q(1, [[9, 9]])], [], []],
];
for (const [quests, ended, shelved] of looks) c.add('look', [quests, ended, shelved], look(quests, ended, shelved));
console.log(`scenerules ui_quest: ${c.write('ui_quest.json')} cases`);
