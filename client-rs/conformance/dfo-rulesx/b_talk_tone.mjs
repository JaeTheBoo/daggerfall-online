// The talk's tone for Project Legacy's rows against the Rust (crates/dfo-rulesx talk_tone): src/scenes/townTalk.js
// `_toneTaste`, `_toneHeard` and the talk window's `answer` for a legacy row, and src/scenes/world.js legacyTopicRows'
// `ctx`. Each lives inside its host's closure: its text is read from the source and run over fakes, so a change to the
// JS changes the fixture. The calls are recorded in order: the resident's tone heard, the row answered.
import { readFileSync } from 'node:fs';
import { toneTaste } from '../../../src/systems/talk/talkTopics.js';
import { rulesxCases } from './cases.mjs';

const { add, write } = rulesxCases();
const grab = (src, re, what) => {
  const m = src.match(re);
  if (!m) throw new Error(`${what} not found`);
  return m[0];
};

// ── townTalk: a legacy row's answer ──
{
  const src = readFileSync(new URL('../../../src/scenes/townTalk.js', import.meta.url), 'utf8');
  const taste = grab(src, /const _toneTaste = \(\) => [^\n]*;/, 'townTalk.js _toneTaste');
  const heard = grab(src, /const _toneHeard = \(\) => [^\n]*;/, 'townTalk.js _toneHeard');
  const answer = grab(src, /answer: \(row\) => \{\n[\s\S]*?\n {8}\},/, 'townTalk.js answer').replace(/^answer: /, 'const answer = ').replace(/,$/, ';');
  const make = new Function('tone', 'engine', '_toneTarget', 'livingTone', 'toneTaste',
    `let _questionsAsked = 0; const answerText = () => 'plain'; const eng = null; ${taste} ${heard} ${answer} return answer;`);
  for (const tone of [0, 1, 2])
    for (const group of [undefined, null, 0, 1, 2, 3, 4, 5, 9])
      for (const target of [null, 'res'])
        for (const hearsTone of [false, true])
          for (const deedHears of [0, 1, 2]) {
            const log = [];
            const engine = () => (group === undefined ? null : { session: { npcData: { socialGroup: group } } });
            const livingTone = (who, t) => log.push(['heard', who, t]);
            const row = { legacy: hearsTone
              ? { hearsTone: true, answer: (to, t, h) => { log.push(['answer', to, t]); for (let i = 0; i < deedHears; i++) h(); return 'deed'; } }
              : { answer: (to, t) => { log.push(['answer', to, t]); return 'topic'; } } };
            if (!hearsTone && deedHears) continue;
            const got = make(tone, engine, target, livingTone, toneTaste)(row);
            add('legacyAnswer', [hearsTone, tone, group ?? null, target !== null, deedHears], { got, log: log.map(([k, , t]) => [k, t]),
              heardBy: log.filter((l) => l[0] === 'heard').every((l) => l[1] === target) });
          }
}

// ── world.js legacyTopicRows: the rows' ctx ──
{
  const src = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
  const fn = grab(src, /function legacyTopicRows\(person\) \{\n[\s\S]*?\n {2}\}/, 'world.js legacyTopicRows');
  const towns = new Map([[3, { name: 'Daggerfall' }], [4294967295, { name: 'Wrapped' }], [70000, { name: 'Solitude' }], [5, {}]]);
  const make = new Function('legacyHost', 'livingRegardDay', 'livingRegardOf', 'liveStat', 'skillValue', 'SKILLS', 'playerEntity', '_townOfMapId',
    `${fn} return legacyTopicRows;`);
  for (const [regard, pers, etiq] of [[0, 50, 20], [-12.5, 71, 100], [88, 0, 3]])
    for (const town of [3, -1, 70000, 5, 6, '3', null, 3.9, 4294967299]) {
      const rows = make({ topicRows: (_res, ctx) => ctx }, () => 9, (_res, day) => (day === 9 ? regard : NaN), () => pers, () => etiq,
        { Etiquette: 'etq' }, {}, towns)({ living: { res: { id: 1, town } } });
      add('legacyCtx', [regard, pers, etiq, town, [...towns].map(([k, v]) => [k, v.name ?? null])], rows);
    }
}

console.log(`dfo-rulesx b_talk_tone: ${write('b_talk_tone.json')} cases`);
