// bossTraits.js against the Rust (crates/dfo-rulesf systems::boss_traits): the clock, the mask's reader, the ward,
// the striker's and the owner's halves, the wrath, the words and lines, the relay bosses and an elite's roll.
import * as B from '../../../src/systems/bossTraits.js';
import { rulesfCases, mulberry32, recorder } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(4411);
const pickTraits = (n) => B.rollBossTraits(n, rng);

// The clock: one sequence of ticks, the module's own state.
const ticks = [];
let ms = 1000;
for (let i = 0; i < 40; i++) {
  ms += rng() < 0.2 ? rng() * 5000 : rng() * 400;
  const paused = rng() < 0.15;
  ticks.push([ms, paused, B.tickBossClock(ms, paused)]);
}
add('tickBossClock', [ticks.map((t) => [t[0], t[1]])], ticks.map((t) => t[2]));

for (const [l, c] of [[false, false], [true, false], [true, true], [false, true]]) add('bossTraitsMost', [l, c], B.bossTraitsMost(l, c));
for (let i = 0; i < 80; i++) {
  const mask = i < 10 ? [0, -1, 1.5, NaN, 2047, 192, 64, 128, 4096, 3][i] : Math.floor(rng() * 4096);
  const most = rng() < 0.3 ? null : 1 + Math.floor(rng() * 3);
  add('bossTraitsOfMask', [mask, most], most == null ? B.bossTraitsOfMask(mask) : B.bossTraitsOfMask(mask, most));
}

const foe = (traits, extra = {}) => ({ maxHealth: Math.floor(rng() * 2000), ...extra, bossTraits: traits });
const plain = (e) => ({
  bossTraits: e.bossTraits ?? [],
  bossTitle: e.bossTitle ?? '',
  bossWard: e.bossWard ? { ...e.bossWard } : null,
  bossFoughtS: e.bossFoughtS ?? null,
  bossWrathFrom: e.bossWrathFrom ?? null,
  bossWrath: !!e.bossWrath,
  damageScale: e.damageScale ?? null,
});

// Give and stand the ward; the ward's standing over time.
for (let i = 0; i < 60; i++) {
  const traits = rng() < 0.5 ? ['warded', ...pickTraits(2)] : pickTraits(1 + Math.floor(rng() * 3));
  const shown = rng() < 0.5 ? null : rng() * 1.4 - 0.2;
  const e = { maxHealth: rng() < 0.1 ? 0 : Math.floor(rng() * 3000), bossWardShown: shown ?? undefined };
  const own = rng() < 0.7;
  const clock = B.bossClockS();
  const gave = B.giveBossTraits(e, traits, { own });
  const now = clock + rng() * 30;
  add('giveBossTraits', [e.maxHealth, shown, traits, own, clock, now],
    [gave, plain(e), B.bossWardNow(e, now), B.bossWardShare(e, now), B.giveBossTraits(e, ['curbing'])]);
}

// The striker's half.
const KINDS = ['melee', 'arrow', 'spell', 'other'];
for (let i = 0; i < 300; i++) {
  const traits = pickTraits(1 + Math.floor(rng() * 3));
  const kind = KINDS[Math.floor(rng() * 4)];
  const r = rng();
  const weapon = r < 0.2 ? null : r < 0.3 ? { templateIndex: 563 } : { templateIndex: 110 + Math.floor(rng() * 25) };
  const element = rng() < 0.15 ? null : rng() < 0.1 ? 1.5 : Math.floor(rng() * 6);
  const whole = rng() < 0.05;
  const damage = rng() < 0.05 ? 0 : Math.floor(rng() * 200) + (rng() < 0.2 ? 0.5 : 0);
  const thorns = [];
  const at = B.bossStrikeAt({ bossTraits: traits }, damage, kind, weapon, element, whole, (n) => thorns.push(n));
  add('bossStrike', [traits, damage, kind, weapon, element, whole],
    [B.bossStrike({ bossTraits: traits }, damage, { kind, weapon, element, whole }), at, thorns]);
}

// The owner's half and the wrath: a run of blows and ticks on one foe.
for (let i = 0; i < 40; i++) {
  const traits = [...new Set([...(rng() < 0.6 ? ['warded'] : []), ...(rng() < 0.5 ? ['wrathful'] : []),
    ...(rng() < 0.4 ? ['curbing'] : []), ...pickTraits(1)])];
  const e = foe([]);
  if (rng() < 0.2) e.damageScale = rng() < 0.5 ? 2 : -1;
  const scale0 = e.damageScale ?? null;
  const start = rng() * 100;
  B.giveBossTraits(e, traits, { own: false });
  B.standBossWard(e, start);
  const steps = [];
  let now = start;
  for (let k = 0; k < 30; k++) {
    now += rng() < 0.15 ? 20 + rng() * 30 : rng() * 6;
    const op = rng();
    if (op < 0.65) {
      const damage = rng() < 0.05 ? 0 : Math.floor(rng() * 300);
      const whole = rng() < 0.05, blow = rng() > 0.1, mine = rng() > 0.2, door = rng() < 0.5;
      const said = [];
      const out = door
        ? B.bossTakeAt(e, damage, whole, now, (l) => said.push(l), () => 'Orc', { blow, mine })
        : B.bossTake(e, damage, { whole, nowS: now, blow, mine });
      steps.push(['take', now, damage, whole, blow, mine, door, out, said, plain(e)]);
    } else if (op < 0.9) {
      steps.push(['tick', now, B.bossTraitsTick(e, now), plain(e)]);
    } else {
      steps.push(['share', now, B.bossWardShare(e, now), B.bossWardNow(e, now)]);
    }
  }
  if (rng() < 0.3) steps.push(['mark', now, B.markBossWrath(e), plain(e)]);
  add('bossTake', [e.maxHealth, traits, scale0, start, steps.map((s) => s.slice(0, 7))], steps);
}

// The words.
for (const id of [...B.BOSS_TRAITS, 'nope']) add('words', [id], [B.BOSS_TRAIT_WORDS[id]?.() ?? id, B.BOSS_TRAIT_RULES[id]?.() ?? '']);
for (let i = 0; i < 20; i++) {
  const traits = [...pickTraits(1 + Math.floor(rng() * 3)), ...(rng() < 0.2 ? ['nope'] : [])];
  add('bossTraitWords', [traits], [B.bossTraitWords({ bossTraits: traits }), B.bossTraitRules({ bossTraits: traits })]);
}
B._resetBossTraitsTaughtForTests();
const taught = [];
for (let i = 0; i < 12; i++) {
  const traits = pickTraits(1 + Math.floor(rng() * 3));
  taught.push([traits, B.bossTraitsTaught({ bossTraits: traits })]);
}
add('bossTraitsTaught', [taught.map((t) => t[0])], taught.map((t) => t[1]));
for (const n of ['Orc', 'the Brass Colossus', ''])
  add('lines', [n], [B.bossWardBrokeLine(n), B.bossWrathLine(n), B.bossTraitsMetLine(n, ['Warded', 'Thorned'])]);

// The relay bosses and an elite's one trait.
for (const name of ['Vaermina', 'King of Worms', 'Dragon', '', 'Ölf'])
  for (const kind of ['gate', 'world', 'raid', '']) add('relayBossTraits', [name, kind], B.relayBossTraits(name, kind));
for (let i = 0; i < 30; i++) {
  const rec = recorder(100 + i);
  const traits = B.rollBossTraits(1, rec.roll);
  add('eliteTraits', [rec.rolls], traits);
}

console.log(`c_boss_traits: ${write('c_boss_traits.json')} cases`);
