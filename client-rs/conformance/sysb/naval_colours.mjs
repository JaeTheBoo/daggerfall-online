// The sea's colours' cases (crates/dfo-sysb/src/naval/sea_colours.rs).
import * as S from '../../../src/systems/naval/seaColours.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const seed of [0, 1, 2, 3, 99, 123456789, 2 ** 32 - 1, -5, 1.5, NaN]) for (const salt of [S.HOUSE_SALT, S.CREW_SALT]) for (const n of [0, 1, 6, 8, -1])
  c.add('seaPick', [seed, salt, n], S.seaPick(seed, salt, n));
const whos = [];
for (const faction of ['navy', 'merchant', 'pirate', 'beast']) for (const hull of [0, 1, 2, 3, 4, 7]) for (const crown of [null, 'Daggerfall', 'Wayrest', 'Sentinel', 'the Isles', 'Nope'])
  for (const legend of [null, 'wake', 'regent', 'starless', 'nope']) for (const disguise of [null, 'Wayrest']) for (const seed of [7, 4242])
    whos.push({ cls: { faction, hull }, seed, crown, legend, disguise });
for (let i = 0; i < whos.length; i += 3) {
  const w = whos[i];
  const args = [w.cls.faction, w.cls.hull, w.seed, w.crown, w.legend, w.disguise];
  c.add('seaLiveryOf', args, S.seaLiveryOf(w));
  for (const col of ['hers', 'false', 'struck']) c.add('seaFlagOf', [...args, col], S.seaFlagOf(w, col));
}
const ents = [
  { boat: { GameObject: { position: [10, 0, 10] } }, ship: { seed: 3 }, colours: 'hers', w: whos[5] },
  { boat: { GameObject: { position: [100, 0, -300], activeSelf: false } }, ship: { seed: 4 }, colours: 'hers', w: whos[300] },
  { boat: {}, ship: { seed: 5, pos: [5, 0, 1] }, colours: 'hers', w: whos[900] },
  { boat: { GameObject: { position: [400, 0, 200] } }, ship: { seed: 6 }, colours: 'hers', w: whos[1500] },
  { boat: { GameObject: { position: [-30, 0, 0] } }, ship: { seed: 7 }, colours: 'struck', w: whos[1500] },
  { boat: { GameObject: { position: [-3, 0, 0] } }, ship: {}, colours: 'false', w: whos[2001] },
];
for (const at of [[0, 0, 0], [300, 0, 100]]) {
  const r = S.seaFlagsOf(ents, at, (e) => e.w);
  c.add('seaFlagsOf', [at], r.map((x) => [ents.findIndex((e) => e.boat === x.boat), x.flag, x.phase, x.d]));
}
c.add('seaFlagsEntries', [], ents.map((e) => [e.boat.GameObject?.position ?? e.ship.pos ?? null, e.boat.GameObject?.activeSelf !== false, e.colours, e.ship.seed ?? 0, [e.w.cls.faction, e.w.cls.hull, e.w.seed, e.w.crown, e.w.legend, e.w.disguise]]));
console.log(`sysb naval_colours: ${c.write('naval_colours.json')} cases`);
