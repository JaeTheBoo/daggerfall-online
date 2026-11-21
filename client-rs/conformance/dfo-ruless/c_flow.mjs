// The wizard's step machine: src/ui/chargen.js ChargenFlow driven by seeded random walks of keys and presses, with
// its state written after every step. The careers, the biographies, the class questions and CLASSES.DAT are made up
// here (no ARENA2): the flow's law is what is under test, not the files. The page's hooks (TEXT.RSC's boxes, the
// backstory's prose, the seeds, the constellation animation, the clock) are stubs the Rust test copies.
import { readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { rulessCases, mulberry32, RULESS_FIXTURES } from './cases.mjs';

const { ChargenFlow } = await import('../../../src/ui/chargen.js');
const { RACE_TEMPLATES } = await import('../../../src/systems/races.js');

const STAT_KEYS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const data = mulberry32(7);
const pick = (r, a) => a[Math.floor(r() * a.length)];
const int = (r, lo, hi) => lo + Math.floor(r() * (hi + 1 - lo));

const careers = Array.from({ length: 18 }, (_, i) => {
  const ids = Array.from({ length: 35 }, (_, k) => k).sort(() => data() - 0.5).slice(0, 12);
  const career = Object.fromEntries(STAT_KEYS.map((k) => [k, int(data, 30, 60)]));
  Object.assign(career, {
    name: `Class${i}`, primarySkills: ids.slice(0, 3), majorSkills: ids.slice(3, 6), minorSkills: ids.slice(6, 12),
    abilityFlagsAndSpellPointsBitfield: pick(data, [0x1000, 0x1400, 0x0400, 0x0800]), hitPointsPerLevel: int(data, 8, 20),
  });
  return { name: i === 5 ? null : `Class${i}`, career };
});
const EFFECTS = ['5 3', '20 -2', 'GP +200', 'r1 10', 'r3 -5', 'r0 2', 'rf40 15', '#Q1 text', '!x', 'AE 3', 'TS 2', '33 4'];
const biogs = Array.from({ length: 18 }, (_, i) => i % 3 === 2 ? null : {
  backstoryId: 100 + i,
  questions: Array.from({ length: int(data, i % 4 ? 1 : 0, 3) }, (_, q) => ({
    text: [`Question ${q} of ${i}`, ''],
    answers: Array.from({ length: int(data, 2, 4) }, (_, a) => ({ text: `answer ${a}`, effects: Array.from({ length: int(data, 0, 3) }, () => pick(data, EFFECTS)) })),
  })),
});
const questionLibrary = Array.from({ length: 40 }, (_, i) => `Question ${i} begins here\nand runs on a second line ${i}\nthen a third\na) the first\nb) the second\nc) the third`);
// CLASSES.DAT: 18 class bytes, then 66 weight triples - every (warrior, rogue, mage) split of ten, two of them broken
const triples = [];
for (let a = 0; a <= 10; a++) for (let b = 0; a + b <= 10; b++) triples.push([a, b, 10 - a - b]);
triples.sort(() => data() - 0.5);
triples[3] = [11, 0, 0];
triples[40] = [0, 11, 0];
const classesData = new Uint8Array(18 + 66 * 3);
for (let h = 0; h < 18; h++) classesData[h] = int(data, 0, 17) | (h > 3 ? 0x30 : 0);
triples.forEach((t, i) => classesData.set(t, 18 + i * 3));

const parts = [];
let current = rulessCases();
current.add('data', [], { careers, biogs, questionLibrary, classesData: [...classesData] });

const rows = (r) => (r == null ? null : r.map((x) => x?.text ?? x));
const snap = (f) => {
  const c = f.custom;
  const summary = f.state === 'summary' || f.state === 'done';
  return JSON.parse(JSON.stringify({
    state: f.state, name: f.name, gender: f.gender, raceIndex: f.raceIndex, faceIndex: f.faceIndex, facePick: f.facePick,
    classIndex: f.classIndex, classListIndex: f.classListIndex, classScroll: f.classScroll,
    biogQuestionIndex: f.biogQuestionIndex, biographyEffects: f.biographyEffects, reflexes: f.reflexes, backStory: f.backStory,
    repChanges: f.repChanges, biogRepBox: rows(f.biogRepBox), raceConfirm: rows(f.raceConfirm), classConfirm: rows(f.classConfirm),
    methodCursor: f.methodCursor, bioMethodCursor: f.bioMethodCursor,
    custom: c && {
      className: c.className, hp: c.hp, skills: c.skills, stats: c.stats, statPool: c.statPool, statCursor: c.statCursor,
      reps: c.reps, repPoints: c.repPoints ?? null, advantages: c.advantages, disadvantages: c.disadvantages,
      advantageAdjust: c.advantageAdjust, disadvantageAdjust: c.disadvantageAdjust, pickList: c.pickList ?? null,
      pickPrimary: c.pickPrimary ?? null, pickItems: c.pickItems ?? null, sub: c.sub, pickSlot: c.pickSlot ?? null,
      pickCursor: c.pickCursor, pickScroll: c.pickScroll, box: rows(c.box),
    },
    career: f.career, customReps: f.customReps, isCustom: f.isCustom, qIndices: f.qIndices, qAnswered: f.qAnswered,
    qWeights: f.qWeights, qClassIndex: f.qClassIndex, qConfirm: rows(f.qConfirm), qAnimIndex: f.qAnimIndex,
    qPaintBlues: f.qPaintBlues, qLines: f.qDisplay?.lines ?? null, qLabelY: f.qLabelY, qScrollFrame: f.qScrollFrame,
    cursor: f.cursor, statCursor: f.statCursor, skillCursor: f.skillCursor, sumStatPool: f.sumStatPool,
    sumStatCursor: f.sumStatCursor, skillSel: f.skillSel, rolledStats: f.rolledStats ?? null, stats: f.stats ?? null,
    statPool: f.statPool ?? null, rolledSkills: f.rolledSkills ?? null, skills: f.skills ?? null, pools: f.pools ?? null,
    poolBox: rows(f.poolBox), skillsNeedReroll: f.skillsNeedReroll, sumName: summary ? f.sumName : null,
    sumReflexes: summary ? f.sumReflexes : null, cancelled: !!f.cancelled, derived: f.derived(),
    bar: f.pickBar ? [f.pickBar.scrollIndex, f.pickBar.draggingThumb] : null,
    result: f.done ? { ...f.result(), factionDict: undefined } : null,
  }));
};

// the ops a screen can make, by state: [kind, ...args]
const LETTERS = ['a', 'b', 'c', 'y', 'n', 'm', 'f', 'r', 'R', 'A', 'u', '-', 'x'];
function ops(f, r) {
  const keys = [['key', 'up'], ['key', 'down'], ['key', 'confirm'], ['key', 'confirm'], ['key', 'back'], ['tick', 0.4], ['wait', 400]];
  const out = [...keys];
  const s = f.state;
  const hit = (h) => out.push(['hit', h]);
  if (s === 'name' || s === 'summary') { for (let i = 0; i < 4; i++) out.push(['key', `char:${pick(r, LETTERS)}`]); out.push(['key', 'backspace']); }
  if (s === 'race') {
    out.push(['key', 'char:y'], ['key', 'char:n']);
    hit({ setRace: pick(r, RACE_TEMPLATES).key, describe: r() < 0.5 ? [{ text: 'about' }] : null });
    if (f.raceConfirm) { hit({ confirmRace: true }); hit({ cancelRace: true }); }
  }
  if (s === 'gender') { out.push(['key', 'char:m'], ['key', 'char:f']); hit({ setGender: r() < 0.5 ? 'male' : 'female' }); }
  if (s === 'classMethod') { hit({ classMethod: 'questions' }); hit({ classMethod: 'questions' }); hit({ classMethod: 'list' }); }
  if (s === 'classQuestions') {
    for (const k of ['a', 'b', 'c', 'B', 'y', 'n']) out.push(['key', `char:${k}`]);
    hit({ answerClass: int(r, 0, 2) }); hit({ answerClass: int(r, 0, 2) }); hit({ qScroll: r() < 0.5 ? 1 : -1 });
    out.push(['wheel', r() < 0.5 ? 1 : -1]);
    if (f.qConfirm) { hit({ confirmQClass: true }); hit({ cancelQClass: true }); }
  }
  if (s === 'class') {
    out.push(['key', 'char:y'], ['key', 'char:n'], ['click', int(r, 0, 18)], ['click', 18], ['wait', 100]);
    if (f.classConfirm) { hit({ confirmClass: true }); hit({ cancelClass: true }); }
    out.push(['bar', 300 + int(r, 0, 6), int(r, 20, 120)], ['hover', int(r, 20, 120), r() < 0.7], ['release']);
  }
  if (s === 'customClass') {
    for (let i = 0; i < 3; i++) out.push(['key', `char:${pick(r, LETTERS)}`]);
    out.push(['key', 'backspace'], ['ctrlU']);
    for (let i = 0; i < 4; i++) hit({ customSkill: int(r, 0, 11) });
    for (let i = 0; i < 3; i++) hit({ pickRow: int(r, 0, 14), now: 0 }), out.push(['pickRow', int(r, 0, 14)]);
    hit({ customHp: r() < 0.5 ? 1 : -1 }); hit({ customHelp: true }); hit({ customAdvantage: true }); hit({ customDisadvantage: true });
    hit({ advAdd: true }); hit({ advAdd: true }); hit({ advExit: true }); hit({ advRemove: int(r, -1, 3) }); hit({ customRep: true });
    hit({ customExit: true }); hit({ customExit: true }); hit({ pickStep: r() < 0.5 ? 1 : -1 });
    hit({ repClick: [int(r, 0, 170), int(r, 10, 140)] }); hit({ repStep: { group: pick(r, ['merchants', 'peasants', 'scholars', 'nobility', 'underworld', 'nobody']), dir: r() < 0.5 ? 1 : -1 } });
    hit({ repExit: true }); hit({ customStatCursor: int(r, 0, 7) });
    for (let i = 0; i < 6; i++) hit({ customStatStep: r() < 0.5 ? 1 : -1 });
    hit({ customBox: true });
    out.push(['bar', 300 + int(r, 0, 6), int(r, 20, 120)], ['hover', int(r, 20, 120), r() < 0.7], ['release']);
  }
  if (s === 'bioMethod') { hit({ bioMethod: 'questions' }); hit({ bioMethod: 'generate' }); }
  if (s === 'biography') { hit({ answerBiography: int(r, 0, 4) }); hit({ answerBiography: int(r, 0, 3) }); }
  if (s === 'face') { hit({ faceStep: r() < 0.5 ? 1 : -1 }); }
  if (s === 'stats' || s === 'summary') {
    for (const k of ['plus', 'plus', 'plus', 'minus', 'char:-', 'reroll', 'char:r']) out.push(['key', k]);
    hit({ saveRoll: true }); hit({ loadRoll: true }); hit({ setStatCursor: int(r, 0, 7) });
    for (let i = 0; i < 4; i++) hit({ statStep: r() < 0.7 ? 1 : -1 });
  }
  if (s === 'skills' || s === 'summary') {
    for (const k of ['plus', 'plus', 'minus', 'char:-']) out.push(['key', k]);
    hit({ setSkillCursor: int(r, 0, 11) });
    for (let i = 0; i < 6; i++) hit({ skillStep: r() < 0.8 ? 1 : -1, group: pick(r, [null, 'primary', 'major', 'minor']) });
  }
  if (s === 'reflexes' || s === 'summary') hit({ setReflexes: int(r, 0, 4) });
  if (s === 'summary') { hit({ faceStep: 1 }); if (r() < 0.05) hit({ restart: true }); }
  return out;
}

// the op that moves a screen on, so most walks reach the end
function goal(f, r) {
  const s = f.state, c = f.custom;
  if (s === 'race') return f.raceConfirm ? ['key', 'char:y'] : ['key', 'confirm'];
  if (s === 'gender') return ['key', r() < 0.5 ? 'char:m' : 'char:f'];
  if (s === 'classQuestions') return f.qConfirm ? ['key', 'char:y'] : f.qAnimIndex >= 0 ? ['wait', 1500] : ['key', `char:${pick(r, ['a', 'b', 'c'])}`];
  if (s === 'class') return f.classConfirm ? ['key', 'char:y'] : r() < 0.7 ? ['key', 'confirm'] : ['key', 'down'];
  if (s === 'customClass') {
    if (c.box) return ['key', 'confirm'];
    if (c.sub === 'skillPick') return ['pickRow2', int(r, 0, 5)];
    if (c.sub) return ['key', 'back'];
    if (!c.className) return ['key', `char:${pick(r, LETTERS)}`];
    const empty = c.skills.indexOf(null);
    if (empty >= 0) return ['hit', { customSkill: empty }];
    if (c.statPool !== 0) return ['ctrlU'];
    return ['hit', { customExit: true }];
  }
  if (s === 'name') return f.name ? ['key', 'confirm'] : ['key', `char:${pick(r, LETTERS)}`];
  if (s === 'stats') return f.poolBox ? ['key', 'confirm'] : f.statPool > 0 ? (r() < 0.8 ? ['key', 'plus'] : ['hit', { setStatCursor: int(r, 0, 7) }]) : ['key', 'confirm'];
  if (s === 'skills') {
    if (f.poolBox) return ['key', 'confirm'];
    const g = ['primary', 'major', 'minor'].find((k) => f.pools[k] > 0);
    return g ? ['hit', { skillStep: 1, group: g }] : ['key', 'confirm'];
  }
  return ['key', 'confirm'];
}

let cases = 0;
for (let walk = 0; walk < 60; walk++) {
  const r = mulberry32(1000 + walk);
  const cfg = { seed: 50 + walk, descr: walk % 3 !== 0, repBox: walk % 2 === 0, anim: walk % 4 === 1 ? 1.5 : 0, online: walk % 7 === 6, calm: walk % 5 === 4 };
  const f = new ChargenFlow(careers, mulberry32(cfg.seed));
  f.biogFor = (i) => biogs[i] ?? null;
  f.questionLibrary = questionLibrary;
  f.classesData = classesData;
  f.biographyOff = cfg.online;
  f.classCalm = cfg.calm;
  let seeds = 0, clock = 1000, animLeft = 0;
  f.seedRandom = () => ++seeds;
  f._now = () => clock;
  f.describeRace = (race) => (cfg.descr ? [{ text: race.key }] : []);
  f.describeClass = (i) => (cfg.descr ? [{ text: `class ${i}` }] : null);
  f.describeText = (id) => (cfg.descr ? [{ text: `text ${id}` }] : null);
  f.buildBackstory = (id, effects, ctx) => [`story ${id} ${effects.join('|')} ${ctx.raceKey} ${ctx.seed}`];
  f.repBoxRows = (changed) => (cfg.repBox && changed.some(Boolean) ? [{ text: changed.join(',') }] : null);
  f.constellationAnim = { start: () => (animLeft = cfg.anim), tick: (dt) => (animLeft -= dt) > 0, stop: () => {} };
  const done = [], steps = [];
  let prev = {};
  for (let step = 0; step < 170 && !f.done && !f.cancelled; step++) {
    const list = ops(f, r);
    // a third of the steps press confirm, so the walks get through
    const op = r() < 0.55 ? goal(f, r) : list[Math.floor(r() * list.length)];
    if (f.state === 'race' && op[1] === 'back' && r() < 0.9) continue;
    clock += 50;
    let answer = null;
    if (op[0] === 'key') f.input(op[1]);
    else if (op[0] === 'ctrlU') f.input('char:u', { code: 'KeyU', key: 'u', ctrlKey: true });
    else if (op[0] === 'hit') answer = f.applyHit(op[1].now === 0 ? { ...op[1], now: clock } : op[1]);
    else if (op[0] === 'tick') f.tick(op[1]);
    else if (op[0] === 'wait') clock += op[1];
    else if (op[0] === 'wheel') f.wheel(op[1]);
    else if (op[0] === 'click') answer = f.clickClassRow(op[1], clock);
    else if (op[0] === 'pickRow') answer = f.applyHit({ pickRow: op[1], now: clock });
    else if (op[0] === 'pickRow2') { f.applyHit({ pickRow: op[1], now: clock }); answer = f.applyHit({ pickRow: op[1], now: clock + 100 }); }
    else if (op[0] === 'bar') answer = f.applyHit({ pickBar: [op[1], op[2]] });
    else if (op[0] === 'hover') f.hover(0, op[1], { buttons: op[2] ? 1 : 0 });
    else if (op[0] === 'release') f.releasePickBar();
    steps.push([op, clock, answer]);
    // only what changed since the last step: the test rebuilds each whole state from these
    const now = snap(f);
    done.push(Object.fromEntries(Object.entries(now).filter(([k, v]) => JSON.stringify(v) !== JSON.stringify(prev[k]))));
    prev = now;
  }
  current.add('walk', [cfg, steps], done);
  cases++;
  if (walk % 12 === 11) { parts.push(current); current = rulessCases(); }
}
if (parts.at(-1) !== current) parts.push(current);
for (const old of readdirSync(RULESS_FIXTURES).filter((x) => x.startsWith('c_flow'))) rmSync(join(RULESS_FIXTURES, old));
let n = 0;
parts.forEach((p, i) => { n += p.write(`c_flow${i}.json`); });
console.log(`dfo-ruless c_flow: ${n} cases (${cases} walks)`);
