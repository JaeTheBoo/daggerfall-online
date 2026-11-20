// The glass's cases (crates/dfo-sysb/src/naval/ship_knowledge.rs).
import * as K from '../../../src/systems/naval/shipKnowledge.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const h of [0, 1, 2, 3, 4, 5, -1, 1.5]) {
  c.add('hullWord', [h], K.hullWord(h)); c.add('aHull', [h], K.aHull(h)); c.add('unknownName', [h], K.unknownName(h));
  c.add('merchantOfHull', [h], K.merchantOfHull(h)?.id ?? null); c.add('gunsWords', [h], K.gunsWords(h));
}
for (const [f, fl, h] of [['pirate', false, 1], ['pirate', false, 2], ['pirate', false, 3], ['pirate', true, 4], ['merchant', false, 1], ['pirate', false, 4]])
  for (const temper of ['wary', 'bold']) for (const plain of [false, true]) for (let s = 0; s < 25; s++)
    c.add('falseFlagOf', [f, fl, h, s * 31337, temper, plain], K.falseFlagOf({ faction: f, flagship: fl, hull: h }, s * 31337, temper, { plain }));
for (const night of [false, true]) for (const lit of [false, true]) for (const sight of [1, 0, 0.5, 1.4, NaN, 3]) for (const lookout of [false, true])
  c.add('glassReach', [night, lit, sight, lookout], K.glassReach({ night, lit, sight, lookout }));
const reaches = [K.glassReach({}), K.glassReach({ night: true, lookout: true }), K.glassReach({ night: true, lit: true, sight: 1.5, lookout: true })];
for (const r of reaches) for (const known of [0, 1, 2, 3, -1, 1.7, NaN]) for (const dist of [50, 150, 250, 400, 700, 1000, 2000]) for (const held of [0, 0.6, 1.4])
  for (const [rev, st] of [[false, false], [true, false], [false, true]])
    c.add('knowledgeOf', [known, dist, r, held, rev, st], K.knowledgeOf(known, { dist, reach: r, held, revealed: rev, struck: st }));
for (const ang of [0, 0.01, 0.05, 0.2, 1]) for (const dist of [0, 10, 500]) for (const half of [0, 8, 40]) for (const zoom of [0, 2, 8]) for (const field of [undefined, 0.03])
  c.add('glassHolds', [ang, dist, half, zoom, field ?? Math.PI], K.glassHolds(ang, dist, half, zoom, field));
for (const f of ['pirate', 'navy', 'merchant', null]) for (const flag of [null, 'Wayrest', 'the Isles', '']) c.add('coloursWords', [f, flag], K.coloursWords(f, flag));
for (const x of [0, -1, NaN, 0.5, 1, 2, 3, 4, 5, 2.9]) c.add('cargoWords', [x], K.cargoWords(x));
for (const x of [0, -2, 1, 1.4, 1.5, 2.4, 2.5, 7, 12.5, 40, 2.6]) c.add('handsWords', [x], K.handsWords(x));
for (const hostile of [false, true]) for (const faction of [null, 'pirate', 'navy', 'merchant']) for (const temper of [null, 'bold']) for (const mode of [null, 'board']) for (const bound of ['', 'bound for Wayrest'])
  c.add('mindWords', [hostile, faction, temper, mode, bound], K.mindWords({ hostile, faction, temper, mode, bound }));
const facts = [
  { hull: 2, name: 'The Gull', classLine: 'Merchant Galleon', faction: 'merchant', flag: 'Wayrest', temper: null, mode: 'cruise', hostile: false, friendly: true, bound: 'bound for Sentinel', distance: 412.6, speed: 3.3, crew: 14, hullShare: 0.82, sailShare: 0.5, fire: false, cargo: 3, bounty: null, lore: null },
  { hull: 1, name: 'Red Jack', classLine: 'Pirate Sloop', faction: 'pirate', flag: null, falseFlag: 'Daggerfall', temper: 'wary', mode: 'fight', hostile: false, friendly: false, bound: '', distance: 99.4, speed: 0.2, crew: 9.6, hullShare: 0.333, sailShare: null, fire: true, cargo: 0, bounty: '500 gold', lore: 'An old wreck' },
  { hull: 1, name: 'Red Jack', classLine: 'Pirate Sloop', faction: 'pirate', flag: null, falseFlag: 'Daggerfall', falseName: 'The Dove', falseLine: 'Coaster', temper: 'bold', mode: 'board', hostile: true, distance: 30, speed: 6, crew: 2, hullShare: 1, sailShare: 1, cargo: 1 },
  { hull: 3, name: 'Iron Oar', classLine: 'Navy Galley', faction: 'navy', flag: 'Sentinel', distance: 1200, speed: 5.1, crew: 60, hullShare: 0.5, sailShare: 0.2, cargo: 2, bound: '' },
];
for (const f of facts) for (const known of [0, 1, 2]) for (const [study, within] of [[0, null], [0.4, 700], [0.9, 199.5]])
  c.add('glassCard', [f, known, study, within], K.glassCard(f, known, { study, within }));
console.log(`sysb naval_glass: ${c.write('naval_glass.json')} cases`);
