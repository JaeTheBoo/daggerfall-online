// Part a's arcane path powers (crates/dfo-sysa arcane_powers), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_arcane.rs. Each step records what the world answered the JS (foe group, concealment, an
// effect's school, a share) so the Rust world can answer the same. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as ap from '../../../src/systems/arcanePowers.js';
import { PATH_BY_ID } from '../../../src/systems/arcanePaths.js';
import { foeGroup, elementShare } from '../../../src/systems/loot/lootPowers.js';
import { healthShare } from '../../../src/combat/healthShare.js';
import { isMagicallyConcealed } from '../../../src/systems/effects.js';
import { effectSchool } from '../../../src/systems/spellcost.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261129);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 100) / 100;
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const opt = (p, o) => (R() < p ? o : {});
const IDS = Object.keys(PATH_BY_ID);

const caster = (id) => {
  const awake = R() < 0.85;
  const max = int(50, 300);
  return {
    isPlayer: true,
    masterSkills: awake || R() < 0.5,
    arcanePath: R() < 0.95 ? id : 'nope',
    masteredSkills: awake ? [...PATH_BY_ID[id].schools] : [PATH_BY_ID[id].schools[0]],
    maxHealth: max,
    health: pick([max, int(1, max), 0]),
    maxMagicka: int(20, 200),
    ...opt(0.3, { _mentor: { powerScale: pick([0.5, 0.75]) } }),
    ...opt(id === 'battlemage' ? 0.9 : 0.4, { activeEffects: [{ kind: id === 'battlemage' ? 'shield' : pick(['shield', 'shield', 'invisibility', 'x']), shieldRemaining: int(0, 20), ...opt(0.2, { ended: true }) }] }),
  };
};
const foeEntity = () => ({
  mobileType: pick([1, 2, 18, 19, 30, 146, 260]),
  careerIndex: int(0, 42),
  ...opt(0.1, { team: 'PlayerAlly' }),
  maxHealth: 100,
  health: int(0, 100),
  ...opt(0.2, { warded: true }),
  ...opt(0.1, { isPlayer: true }),
  ...opt(0.2, { resist: { fire: int(0, 50) } }),
});
const spellOf = (id, own) => ({
  path: own ? id : pick(IDS),
  index: own ? PATH_BY_ID[own ? id : 'battlemage'].spell.index : pick([PATH_BY_ID[pick(IDS)].spell.index, 5]),
  rangeType: pick([0, 0, 2]),
  element: pick([0, 1, 2, 3, 4, 7, -1, 1.5]),
  effects: Array.from({ length: int(0, 3) }, () => ({ type: R() < 0.6 ? pick([8, 33, 39]) : pick([-1, 3, 6, 9, 13, 21, 24, 30]), subType: 0 })),
});

for (let run = 0; run < 150; run++) {
  const id = IDS[run % IDS.length];
  ap._resetArcanePowersForTests();
  let now = 100;
  ap._setArcanePowersClockForTests(() => now);
  let said = [];
  ap.setArcanePowersVoice({ say: (l) => said.push(l) });
  const me = caster(id);
  const foes = Array.from({ length: 4 }, (_, key) => ({ key, entity: foeEntity(), ai: { ...opt(0.2, { isHostile: false }) } }));
  const steps = [];
  let lastCast = null;
  for (let k = 0; k < 40; k++) {
    now += pick([0.5, 1, 2, 11, 40]);
    said = [];
    const op = pick(['power', 'power', 'pierce', 'pierce', 'cost', 'speed', 'fold', 'absorb', 'hurt', 'landed', 'landed', 'landed', 'self', 'kill', 'ward', 'damage']);
    const f = pick(foes);
    let args = [], world = {}, out = null;
    const calls = [];
    const acts = {
      near: () => foes.filter((x) => x !== f).slice(0, 3),
      hurt: (x, n) => calls.push(['hurt', x.key, n]),
      onMe: (i, m) => calls.push(['onMe', i, m ?? 0]),
      heal: (_c, n) => calls.push(['heal', n]),
      mana: (_c, n) => calls.push(['mana', n]),
    };
    if (op === 'power') {
      world = { group: foeGroup(f.entity) ?? null, concealed: isMagicallyConcealed(me) };
      out = ap.pathSpellPower(me, f.entity);
      args = [f.key];
    } else if (op === 'pierce') {
      const has = R() < 0.9;
      out = ap.pathSpellPierce(me, has ? f.entity : null);
      args = [has ? f.key : null];
    } else if (op === 'cost') {
      const sp = spellOf(id, R() < 0.5);
      const cost = int(1, 200);
      world = { schools: sp.effects.map((e) => (e.type > -1 ? effectSchool(e) : null)) };
      out = ap.pathCastCost(me, cost, sp);
      args = [cost, sp];
    } else if (op === 'speed') out = ap.pathCastSpeed(me);
    else if (op === 'fold') {
      const m = ap.pathFold(me);
      out = m.stats.personality === undefined ? null : [m.stats.personality, m.skills[1], m.skills[2]];
    } else if (op === 'absorb') out = ap.pathAbsorbChance(me);
    else if (op === 'hurt') {
      const before = int(0, me.maxHealth), after = int(-5, before);
      const saved = R() < 0.1;
      ap.pathHurt(me, { before, after, saved });
      args = [before, after, saved];
    } else if (op === 'kill') {
      // pathKill reads the player through the door, absent here: recorded for the trap rule only, never compared
      continue;
    } else if (op === 'ward') {
      const sp = spellOf(id, R() < 0.7);
      out = ap.signatureSelfWard(me, sp);
      args = [sp];
    } else if (op === 'damage') {
      out = ap.pathDamageMod(me, 12); // no blow at the door: the dmg back
    } else {
      const self = op === 'self';
      const sp = spellOf(id, R() < 0.8);
      const r = { ...opt(0.8, { damage: int(0, id === 'riftwalker' ? 400 : 40) }), ...opt(0.2, { paralyzed: 1 }), ...opt(0.2, { pacify: true }), ...opt(0.1, { chanceFailed: true }) };
      const took = pick([null, int(0, 30)]);
      // a cast is known by its object: one cast now and then lands twice (a chain's second hit), counted once
      const cast = lastCast && R() < 0.2 ? lastCast : R() < 0.7 ? { key: k, cost: int(0, 60) } : null;
      lastCast = cast;
      const target = self ? me : f.entity;
      world = {
        group: foeGroup(target) ?? null,
        share: healthShare(target) ?? 1,
        element: foes.map((x) => elementShare(x.entity, ['fire', 'frost', 'poison', 'shock', 'magic'][sp.element] ?? 'magic')),
      };
      const reflected = R() < 0.05;
      ap.pathLanded({ caster: me, target, foe: f, spell: sp, r, self, reflected, took, cast, acts });
      args = [f.key, sp, r, self, reflected, took, cast];
    }
    steps.push([op, args, world, clone(out), said, calls, now]);
  }
  add('arc.run', [clone(me), foes.map((x) => [x.key, x.entity, x.ai.isHostile !== false])], steps);
}
console.log(`sysa a_arcane: ${write('a_arcane.json')} cases`);
