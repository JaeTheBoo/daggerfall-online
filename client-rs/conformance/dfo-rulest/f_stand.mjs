// src/scenes/gsLedHost.js ledKind and ledMarks, gsAllies.js and net/standGrant.js ledGrant: what an ask that the game
// server hold a page's own foe names, against the Rust (crates/dfo-rulest stand_ask).
//
// The foe is a plain object, as the JS reads it. ledTerms is not exported: its answer is read off the stand frame's
// own pieces (`hp`, then revenantAsk unless the marks name a level), as gsLedHost.js builds it.
const src = '../../../src/';
const { ledKind, ledMarks } = await import(`${src}scenes/gsLedHost.js`);
const { ledGrant } = await import(`${src}net/standGrant.js`);
const { revenantAsk } = await import(`${src}systems/revenant/revenantSheet.js`);
const { GS_STAND_BOSS_HP_MAX } = await import(`${src}net/gsWire.js`);
const { BOSS_TRAITS } = await import(`${src}systems/bossTraits.js`);
const { CHAMPION_TRAITS } = await import(`${src}systems/champions.js`);
const { MOBILE_TEAMS } = await import(`${src}characters/enemy/enemyTargets.js`);
const { ADAPTATIONS, WEAKNESSES } = await import(`${src}systems/revenant/revenantFeud.js`);
const { WOUNDS } = await import(`${src}systems/revenant/revenantUnquiet.js`);
const { rulestCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulestCases();
const rng = mulberry32(15151);
const pick = (a) => a[Math.floor(rng() * a.length)];
const some = (a, p = 0.3) => a.filter(() => rng() < p);
const maybe = (p, v) => (rng() < p ? v() : undefined);

const ledTerms = (f) => ({
  ...(f.entity.staffBoss ? { hp: Math.max(1, Math.min(GS_STAND_BOSS_HP_MAX, Math.round(f.entity.maxHealth) || 1)) } : {}),
  ...(ledMarks(f).lv != null ? {} : revenantAsk(f.entity)),
});

const TYPES = [0, 3, 7, 12, 20, 21, 24, 128, 140, 146, 999, 1.5];
const TEAMS = [...MOBILE_TEAMS, 'PlayerAlly', 'Nobody'];
const grant = () => ({
  g: 'g1', o: 'r9', q: 'dungeon:1', a: 'acct', k: pick(['wild', 'raid']), p: [3, 4], m: 7, l: 12, r: 2, n: 4, s: 99, e: 5,
  c: [-1, 2, 0], h: -1, x: 1e12, ...(rng() < 0.85 ? { sg: 'sig' } : {}), ...(rng() < 0.1 ? { _dead: true } : {}),
});
const revTerms = (id) => ({
  id, rank: pick([0, 1, 3]), ...(rng() < 0.5 ? { wrath: pick([1, 4]) } : {}), wounds: some(Object.keys(WOUNDS)),
  learned: some(ADAPTATIONS, 0.15), weak: pick([...WEAKNESSES, 'nothing']), ...(rng() < 0.3 ? { dread: true } : {}),
});

for (let n = 0; n < 1200; n++) {
  const e = {};
  const set = (k, v) => { if (v !== undefined) e[k] = v; };
  set('team', maybe(0.3, () => pick(TEAMS)));
  set('eliteFoe', maybe(0.3, () => pick([true, false, 1])));
  set('champion', maybe(0.25, () => pick([...CHAMPION_TRAITS.map((t) => t.id), 'nope', null])));
  set('bossTraits', maybe(0.25, () => pick([some(BOSS_TRAITS), [], 'x', [pick(BOSS_TRAITS), 'zz']])));
  set('raidLeader', maybe(0.15, () => true));
  set('colossus', maybe(0.3, () => true));
  set('staffBoss', maybe(0.12, () => true));
  set('maxHealth', maybe(0.8, () => pick([0, 1.4, 250.5, 5e6, -3])));
  set('zoneGiant', maybe(0.05, () => pick([0, null, 2])));
  set('wildGiant', maybe(0.05, () => true));
  set('bout', maybe(0.05, () => pick([{}, 0])));
  set('villainHunter', maybe(0.05, () => true));
  if (rng() < 0.3) {
    const id = pick(['rev1', 'rev2', '']);
    e.revenant = { id, rank: 2, learned: some(ADAPTATIONS, 0.15), weak: pick(WEAKNESSES) };
    if (rng() < 0.6) e.revStood = revTerms(pick([id, 'other']));
  }
  const f = { mobileType: pick(TYPES), entity: e };
  if (rng() < 0.05) f.companion = pick([0, 'c']);
  if (rng() < 0.3) f.src = { level: pick([null, 0, 1, 7.6, 45, 250]) };
  if (rng() < 0.1) f.huntMark = pick([0, null, 'm']);
  if (rng() < 0.08) f.isQuestFoe = true;
  if (rng() < 0.05) f._questMarker = 1;
  if (rng() < 0.05) f.questBehaviour = pick([0, null]);
  if (rng() < 0.15) f.builtLevel = pick([0, 5, 12.5, 300]);
  if (rng() < 0.3) { f._grant = grant(); f._grantI = pick([0, 2, -1, 1.5, undefined]); }
  if (rng() < 0.02) delete f.entity;
  const kind = ledKind(f);
  const marks = f.entity ? ledMarks(f) : null;
  const terms = f.entity ? ledTerms(f) : null;
  add('standAsk', [JSON.parse(JSON.stringify(f))], [kind, marks, terms, ledGrant(f)]);
}
console.log(`f_stand: ${write('f_stand.json')} cases`);
