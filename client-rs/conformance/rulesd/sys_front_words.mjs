// frontWords.js frontCardLine against crates/dfo-rulesd systems::front_words.
import { frontCardLine } from '../../../src/systems/frontWords.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const r = mulberry32(17);
const nows = [NaN, 0, 1.7e12, 1.8e12];
for (let i = 0; i < 20; i++) nows.push(Math.floor(1.75e12 + r() * 3e10));
for (const now of nows) for (const lane of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 2.5]) c.add('frontCardLine', [now, lane], frontCardLine(now, lane, (ms) => `@${ms}`));
console.log(`sys_front_words: ${c.write('sys_front_words.json')} cases`);
