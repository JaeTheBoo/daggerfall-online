// The hero fragments' registry against the Rust (crates/dfo-rulesg eg_hero_frags): egHeroFrags.js EG_HERO_FRAGS (the
// eleven law halves under src/assets/egfrags/*.law.json, as ids and kits) and egHeroFragLaws by kit.
import { EG_HERO_FRAGS, egHeroFragLaws } from '../../../src/net/eliteGates/egHeroFrags.js';
import { rulesgCases } from './cases.mjs';

const { add, write } = rulesgCases();
add('registry', [], Object.values(EG_HERO_FRAGS).map((l) => [l.id, l.kit, l.class, l.variant]));
for (const kit of ['caverns', 'stacks', 'colonnade', 'ossuary', 'mist', 'gloam', 'eclipse', 'forge', 'clanpit', 'deep', 'none'])
  add('egHeroFragLaws', [kit], egHeroFragLaws(kit).map((l) => l.id));
console.log(`rulesg d_hero: ${write('d_hero.json')} cases`);
