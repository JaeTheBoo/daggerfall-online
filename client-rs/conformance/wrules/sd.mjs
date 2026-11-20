// The Abyss's rules against the JS: world/superDungeon/sdDungeon.js, sdSteps.js and sdHall.js (their rule parts).
// Writes conformance/fixtures/wrules/sd.json.
import { wrulesCases } from './cases.mjs';
import {
  superFoeLevel,
  scaleSuperFoe,
  SUPER_LOOT_OPTS,
  SD_END_TEXT,
  SD_NO_MARK,
  SD_BORDER_BLOCK_RE,
  sdRiftWord,
  sdRiftCount,
  sdReturnStands,
  sdThroughStands,
  SD_THROUGH_TEXT,
  SD_ENTERED_KEY,
  SD_ENTERED_MAX,
  SD_FALLEN_KEY,
} from '../../../src/world/superDungeon/sdDungeon.js';
import {
  SD_CHECKPOINTS,
  SD_COURSE_END,
  SD_STEPS_FLOORS,
  SD_VOID_Y,
  SD_CAST_BACK_LOSS,
  spanAt,
  crumbleAfter,
  breathSeen,
  inBreath,
  inVoid,
  castBackTo,
} from '../../../src/world/superDungeon/sdSteps.js';
import { beforeStone, handleBox, plaqueBox, SD_HALL_FLOORS } from '../../../src/world/superDungeon/sdHall.js';
import { SD_ORRERY_MODE_B } from '../../../src/world/superDungeon/sdOrreryModel.js';
import { timerText } from '../../../src/systems/eventTimers.js';

const { add, write } = wrulesCases();
const tryOr = (f) => {
  try {
    return f();
  } catch {
    return null;
  }
};

// THE FOES AND THE LOOT
for (const l of [1, 23.9, 24, 30.7, -5, NaN, Infinity, 1e9]) add('superFoeLevel', [l], superFoeLevel(l));
for (const [mh, hm] of [[100, undefined], [0, 2], [NaN, null], [-3, 1.5], [12.375, 1], [1e-9, undefined]]) {
  const e = { maxHealth: mh, ...(hm !== undefined ? { healthMult: hm } : {}) };
  scaleSuperFoe(e);
  add('scaleSuperFoe', [mh, hm ?? null], e);
}
add('consts', [], {
  loot: SUPER_LOOT_OPTS,
  end: SD_END_TEXT,
  noMark: SD_NO_MARK,
  through: { title: SD_THROUGH_TEXT.title, to: SD_THROUGH_TEXT.to, opens: SD_THROUGH_TEXT.opens },
  keys: [SD_ENTERED_KEY, SD_ENTERED_MAX, SD_FALLEN_KEY],
  voidY: SD_VOID_Y,
  castBack: SD_CAST_BACK_LOSS,
  checkpoints: SD_CHECKPOINTS,
  end2: SD_COURSE_END,
  steps: SD_STEPS_FLOORS,
  hall: SD_HALL_FLOORS,
  modeB: SD_ORRERY_MODE_B,
});
for (const name of ['B0000001.RDB', 'blk', 'S0000004.RDB', '', 'aB']) add('border', [name], SD_BORDER_BLOCK_RE.test(name));

// THE RIFT'S WORD, COUNT AND PORTALS
const now = 1_800_000_000_000;
const recs = [
  null,
  { s: 3, ph: 'risen', until: now + 5000 },
  { s: 3, ph: 'found', until: now + 3 * 86400_000 + 7 },
  { s: 3, ph: 'found', until: now + 3700_000, inAt: now - 10 },
  { s: 3, ph: 'found', until: now - 1 },
  { s: 3, ph: 'found', until: now + 61_001, fellAt: now - 30_500 },
  { s: 3, ph: 'found', until: now + 10, fellAt: now - 200_000 },
  { s: 3, ph: 'gone', until: now + 5000 },
  { s: 0, ph: 'found', until: now + 5000 },
  { s: 4, ph: 'found', until: now + 5000, inAt: 0 },
  { s: 3, ph: 'found' },
];
for (const rec of recs)
  for (const s of [3, 4])
    for (const [entered, fallen] of [[false, false], [true, false], [false, true]]) {
      add('rift', [rec, s, now, entered, fallen], {
        word: sdRiftWord(rec, s, now, { entered, fallen }),
        count: sdRiftCount(rec, s, now),
        ret: sdReturnStands(rec, s, now),
        through: sdThroughStands(rec, s, now),
      });
    }
for (const ms of [0, 1, 999, 1000, 59_001, 3_599_999, 3_600_000, 86_399_000, 86_400_001, 9e15, -5, NaN, 1e24])
  add('timerText', [ms], timerText(ms));

// THE STEPS
for (const z of [-10, 68.99, 69, 70, 118.8, 118.81, 169.6, 175.6, 175.7, 219, 220.00000000000043, 230, NaN]) {
  add('steps', [z], { span: spanAt(z), breath: inBreath(z) });
}
for (const since of [null, -1, 0, 0.3, 0.7, 1.2, 5.69, 5.7, 100, NaN]) add('crumbleAfter', [since], { ...crumbleAfter(since) });
for (const t of [0, 0.5, 4.99, 5, 5.5, 6, 6.99, 7, 11, 11.5, 12.3, -0.5, -7, 1e6 + 0.25, NaN]) add('breathSeen', [t], { ...breathSeen(t) });
for (const y of [-29.9, -30, -30.1, NaN]) add('inVoid', [y], inVoid(y));
for (const span of [-1, 0, 1, 2, 3, 99, -0, 1.5, NaN]) add('castBackTo', [span], tryOr(() => castBackTo(span)));
add('castBackTo', [0, []], tryOr(() => castBackTo(0, { checkpoints: [] })));

// THE HALL'S PRESS BOXES
for (let i = -1; i <= 6; i++) {
  for (const side of [1, -1, 0.5]) add('handleBox', [i, side], tryOr(() => handleBox(i, side)));
  add('plaqueBox', [i], tryOr(() => plaqueBox(i)));
  for (const [x, z] of [[0, 42], [5, 51], [9.5, 47.5], [9.8, 47.6], [-9.5, 36.5], [0, 31], [0, 30.6], [11, 42], [NaN, 0]])
    add('beforeStone', [i, x, z], tryOr(() => beforeStone(i, x, z)));
}

console.log('sd.json', write('sd.json'));
