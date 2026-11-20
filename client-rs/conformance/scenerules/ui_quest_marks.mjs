// The map's quest marks (crates/dfo-scenerules src/ui/quest/quest_marks.rs): gathered by pixel, cut to size, read back.
import { questMapMarks, readQuestMarks, questMarksKey } from '../../../src/ui/quest/questMarks.js';
import { timeLeftWords } from '../../../src/ui/quest/questRail.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const s of [0, 30, 59, 61, 3600, 3660, 7200, 86400, 86400 + 3600, 2 * 86400 + 7 * 3600 + 5, 1e7]) c.add('timeLeftWords', [s], timeLeftWords(s));
const long = 'The Very Long Quest Name That Keeps Going, And Going; Past Every Edge Of A Map Mark Label / Really Far';
const pix = { Daggerfall: { x: 207, y: 213 }, Wayrest: { x: 800, y: 300 }, Riften: { x: 3100, y: 2400 }, Bad: { x: 1.5, y: 2 } };
const pixelOf = (f) => pix[f.locationName] ?? null;
const v = (id, title, loc, o = {}) => ({ id, title, clockSeconds: o.clock, target: { find: { locationName: loc }, buildingName: o.building }, words: o.words });
const views = [
  v(1, 'Rescue', 'Daggerfall', { clock: 90000, words: { town: 'Daggerfall in Daggerfall province', where: 'The Inn, Daggerfall' }, building: 'The Inn' }),
  v(2, long, 'Daggerfall', { clock: 120 }),
  v(3, '', 'Daggerfall'),
  v(4, 'Fetch', 'Daggerfall', { clock: 7300, building: 'Mages Guild' }),
  v(5, 'Deliver', 'Daggerfall'),
  v(6, 'Single', 'Wayrest', { clock: 50 }),
  v(7, 'Far north', 'Riften', { words: { where: 'Riften in Skyrim province' } }),
  v(8, 'Odd', 'Bad'),
  v(9, 'NoPlace', 'Nowhere'),
  { id: 10, title: 'No target' },
  v(11, long + long, 'Wayrest', { building: 'Hall' }),
];
for (const tracked of [null, 4, 7, '1']) c.add('questMapMarks', [views, tracked], questMapMarks(views, tracked, pixelOf));
c.add('questMapMarks', [views.slice(5, 6), 6], questMapMarks(views.slice(5, 6), 6, pixelOf));
const back = questMapMarks(views, 4, pixelOf).concat([{ px: 5.5, py: 1 }, null, { px: 9, py: 9, label: long + long, quests: Array.from({ length: 15 }, (_, i) => ({ title: `q${i}`, left: 'x'.repeat(50) })), tracked: 1 }]);
for (const box of [{ x0: 0, y0: 0, w: 1000, h: 500 }, { x0: 0, y0: 0, w: 5000, h: 5000 }, { x0: 3000, y0: 2000, w: 500, h: 500 }]) {
  const got = readQuestMarks(() => back, null, box);
  c.add('readQuestMarks', [back, box], got);
  c.add('questMarksKey', [got], questMarksKey(got));
}
console.log(`scenerules ui_quest_marks: ${c.write('ui_quest_marks.json')} cases`);
