// The watch's ask in a town raid (crates/dfo-rulesu raid_watch): src/scenes/raidHost.js `defendersAllowed`, the watch's own
// two refusals. The rule is an arrow inside the host's deps, so its text is read out of the source and run as written,
// over the real src/systems/lycanthropy.js isTransformedLycanthrope.
import { readFileSync } from 'node:fs';
import { isTransformedLycanthrope } from '../../../src/systems/lycanthropy.js';
import { rulesuCases } from './cases.mjs';

const src = readFileSync(new URL('../../../src/scenes/raidHost.js', import.meta.url), 'utf8');
const m = src.match(/defendersAllowed: \(\) => ([^\n]*?),\s*\/\//);
if (!m) throw new Error('raidHost.js: defendersAllowed not found');
const allowed = new Function('playerEntity', 'isTransformedLycanthrope', `return ${m[1]};`);

const { add, write } = rulesuCases();
const lyc = (o) => ({ kind: 'racialOverride', racial: 'lycanthropy', ...o });
const effects = [
  undefined,
  [],
  [lyc({ isTransformed: true })],
  [lyc({ isTransformed: false })],
  [lyc({ isTransformed: true, ended: true })],
  [lyc({ isTransformed: 1 })],
  [{ kind: 'racialOverride', racial: 'vampirism', isTransformed: true }],
  [lyc({ isTransformed: true, ended: true }), lyc({ isTransformed: true })],
  [lyc({ isTransformed: false }), lyc({ isTransformed: true })],
];
for (const crime of [undefined, false, true, 0, 1, '', 'x', null])
  for (const fx of effects) {
    const e = { ...(crime === undefined ? {} : { crimeCommitted: crime }), ...(fx ? { activeEffects: fx } : {}) };
    add('defendersAllowed', [e], allowed(e, isTransformedLycanthrope));
  }
console.log(`dfo-rulesu b_raid: ${write('b_raid.json')} cases`);
