// The small sea rules' cases (crates/dfo-sysb/src/naval): cacheGold.
import { cacheGold } from '../../../src/systems/naval/cacheGold.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const seeds = [0, 1, 7, 0xca5e, 123456789, 0xffffffff, -1, 2 ** 32 + 5, 1.5, NaN];
const levels = [0, 1, 2, 10, 50, 113, -3, 7.9, NaN, 2 ** 31];
for (const s of seeds) for (const l of levels) c.add('cacheGold', [s, l], cacheGold(s, l));
console.log(`sysb naval_small: ${c.write('naval_small.json')} cases`);
