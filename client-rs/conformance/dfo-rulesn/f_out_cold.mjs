// The collapse from exhaustion, against the Rust (crates/dfo-rulesn out_cold): exhaustionOutcome over bodies in the water,
// ashore with foes about and alone (careers that heal fast in light, in darkness or always, a caster that never regains
// magicka, a body with no health pool), and markOutCold over records with and without their last paid minute, a tick's
// marker or none, an earlier mark longer or shorter, a mark that is not a number, and no record at all.
const src = '../../../src/';
const Rest = await import(`${src}systems/rest/rest.js`);
const { markOutCold, newSurvival } = await import(`${src}systems/survival/needs.js`);
const { skillValue, SKILLS } = await import(`${src}systems/skills.js`);
const { liveStat, maxFatigue } = await import(`${src}systems/statMods.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8806);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));

for (let k = 0; k < 400; k++) {
  const entity = {
    stats: { strength: int(10, 100), endurance: int(1, 100) },
    skillOverrides: { [SKILLS.Medical]: int(0, 120) },
    maxHealth: pick([undefined, null, 0, 1, 9, int(10, 400), 37.5]),
    maxMagicka: pick([undefined, 0, int(1, 300)]),
    career: pick([undefined, { rapidHealing: pick([0, 1, 2, 4, 3]), abilityFlagsAndSpellPointsBitfield: pick([0, 8, 9, 0x108, 7]) }]),
  };
  const deps = { enemiesNearby: rng() < 0.4, swimming: rng() < 0.3, entity, day: rng() < 0.5, inside: rng() < 0.5 };
  const out = Rest.exhaustionOutcome(deps);
  const body = {
    maxHealth: entity.maxHealth ?? null, medical: skillValue(entity, SKILLS.Medical), endurance: liveStat(entity, 'endurance'),
    rapid: entity.career?.rapidHealing ?? 0, flags: (entity.career?.abilityFlagsAndSpellPointsBitfield ?? 0) & 0xff,
    maxMagicka: entity.maxMagicka ?? null, maxFatigue: maxFatigue(entity), online: Rest.restIgnoresNoRegen(),
  };
  add('outcome', [deps.enemiesNearby, deps.swimming, body, deps.day, deps.inside], out);
}

for (let k = 0; k < 300; k++) {
  const now = int(0, 900000);
  const s = rng() < 0.1 ? null : newSurvival(now);
  if (s) {
    s.lastMinute = pick([undefined, now, now - int(1, 30), now + 0.5, NaN, Infinity]);
    if (s.lastMinute === undefined) delete s.lastMinute;
    const oc = pick([undefined, undefined, now + int(-90, 90), 'x', NaN]);
    if (oc !== undefined) s.outColdUntil = oc;
  }
  const lgm = pick([undefined, now, now + int(0, 3) + 0.25, NaN]);
  const minutes = pick([undefined, 60, 30, 1.5]);
  const entity = { survival: s, lastGameMinutes: lgm };
  const before = s ? { lastMinute: Number.isFinite(s.lastMinute) ? s.lastMinute : null, outColdUntil: s.outColdUntil ?? null } : null;
  const ok = minutes === undefined ? markOutCold(entity) : markOutCold(entity, minutes);
  add('mark', [before, Number.isFinite(lgm) ? lgm : null, minutes ?? 60], [ok, s ? s.outColdUntil ?? null : null]);
}
console.log(`dfo-rulesn f_out_cold: ${write('f_out_cold.json')} cases`);
