// passiveSpecials.js against the Rust (crates/dfo-rulesf systems::passive_specials): the place's flags with and
// without a host, the career's bits and the per-round pass (heal, burns, the magery's modifier).
import * as P from '../../../src/systems/passiveSpecials.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(6060);
const flip = (p = 0.5) => rng() < p;

const randomHost = () => {
  if (flip(0.15)) return null;
  const h = { now: flip(0.8) ? Math.floor(rng() * 20000) : null, inside: flip(0.3), inPrison: flip(0.1), holy: flip(0.3), swimming: flip(0.3), dungeon: flip(0.3) };
  const host = {};
  if (h.now != null) host.now = () => h.now;
  if (flip(0.9)) host.isInside = () => h.inside; else h.inside = false;
  if (flip(0.9)) host.inPrison = () => h.inPrison; else h.inPrison = false;
  if (flip(0.9)) host.isHolyPlace = () => h.holy; else h.holy = false;
  if (flip(0.9)) host.isSwimming = () => h.swimming; else h.swimming = false;
  if (flip(0.9)) host.inDungeon = () => h.dungeon; else h.dungeon = false;
  return [h, host];
};

for (let i = 0; i < 150; i++) {
  const hh = randomHost();
  P.setPassiveSpecialsHost(hh ? hh[1] : null);
  const now = flip(0.3) ? null : Math.floor(rng() * 20000);
  add('flags', [hh ? hh[0] : null, now], [P.playerInSunlight(now), P.playerInDarkness(now), P.playerInHolyPlace()]);
}
for (let i = 0; i < 80; i++) {
  const b = i === 0 ? null : Math.floor(rng() * 1024) | (flip(0.3) ? 1 << 31 : 0);
  const career = b == null ? null : { abilityFlagsAndSpellPointsBitfield: b };
  add('bits', [b ?? 0], [P.careerSunDamage(career), P.careerHolyDamage(career), P.careerLightMagery(career), P.careerDarknessMagery(career)]);
}

const REGEN = [0, 8, 2, 1, 4, 3];
for (let i = 0; i < 400; i++) {
  const hh = randomHost();
  P.setPassiveSpecialsHost(hh ? hh[1] : null);
  const base = Math.floor(rng() * 300) - 20;
  const e = {
    isPlayer: true,
    career: { regeneration: REGEN[Math.floor(rng() * REGEN.length)], abilityFlagsAndSpellPointsBitfield: (Math.floor(rng() * 4) << 6) | (Math.floor(rng() * 4) << 8) | (flip() ? 16 : 0) | (flip() ? 32 : 0) },
    racialOverride: flip(0.2) ? { holyDamage: flip(), ended: flip(0.3) } : null,
    renownMp: flip(0.3) ? rng() * 40 : 0,
    maxMagickaModifier: Math.floor(rng() * 50),
    _enchantMods: flip() ? { maxMagicka: Math.floor(rng() * 30) } : undefined,
    magicka: Math.floor(rng() * 400),
    get maxMagicka() { return Math.max(0, base + this.maxMagickaModifier) + Math.trunc(this.renownMp); },
  };
  const nowMinutes = Math.floor(rng() * 20000);
  const clockMinutes = flip(0.7) ? nowMinutes : Math.floor(rng() * 20000);
  const bare = Math.max(0, base) + Math.trunc(e.renownMp);
  const sunAverse = P.careerSunAverse(e);
  const heals = [], hurts = [];
  P.passiveSpecialsMagicRound(e, { nowMinutes, clockMinutes, sinks: { heal: (n) => heals.push(n), hurt: (n) => hurts.push(n) } });
  const live = e.racialOverride && !e.racialOverride.ended ? e.racialOverride : null;
  add('round', [hh ? hh[0] : null, { nowMinutes, clockMinutes, regeneration: e.career.regeneration, bitfield: e.career.abilityFlagsAndSpellPointsBitfield, sunAverse, overrideHoly: !!live?.holyDamage, bare, onlineMp: Math.trunc(e.renownMp), enchant: e._enchantMods?.maxMagicka ?? 0 }],
    { heal: heals[0] ?? 0, heals: heals.length, hurts, modifier: e.maxMagickaModifier });
}
P.setPassiveSpecialsHost(null);
console.log(`c_passive_specials: ${write('c_passive_specials.json')} cases`);
