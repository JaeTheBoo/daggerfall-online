// src/scenes/foeTraitsHost.js strikeTraits (the striker's door: resisted, thorns, each trait's rule told once) and
// traitsFrame (the traits' clock, a wrath come due) against the Rust (crates/dfo-rulesq foe_traits).
//
// The traits' clock and the rules taught are the module's own (one a session): the cases run in order on one clock,
// and the Rust replays them so.
const src = '../../../src/';
const B = await import(`${src}systems/bossTraits.js`);
const { strikeTraits, traitsFrame } = await import(`${src}scenes/foeTraitsHost.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

let now = 1000;
Object.defineProperty(globalThis, 'performance', { value: { now: () => now }, configurable: true });
const { add, write } = rulesqCases();
const KINDS = ['melee', 'arrow', 'spell', 'touch'];
for (let c = 0; c < 40; c++) {
  const rng = mulberry32(c * 31 + 5);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const foes = Array.from({ length: 1 + Math.floor(rng() * 3) }, () => ({
    dead: rng() < 0.15,
    name: pick(['Orc', 'Lich', 'Ancient Vampire']),
    entity: { bossTraits: B.rollBossTraits(1 + Math.floor(rng() * 3), rng).concat(rng() < 0.85 ? ['wrathful'] : []), maxHealth: 100 },
  }));
  const ops = [];
  const out = [];
  for (let s = 0; s < 160; s++) {
    // a wrath comes due WRATH_AFTER_S into a fight struck at least every WRATH_COOL_S: many frames, the clock a second each
    if (rng() < 0.2) {
      const i = Math.floor(rng() * foes.length);
      const damage = Math.floor(rng() * 40);
      const kind = pick(KINDS);
      const r = rng();
      const weapon = r < 0.2 ? null : r < 0.3 ? { templateIndex: 563 } : { templateIndex: 110 + Math.floor(rng() * 25) };
      const element = rng() < 0.15 ? null : Math.floor(rng() * 6);
      const whole = rng() < 0.3;
      if (rng() < 0.8) { foes[i].entity.bossWrathFrom ??= B.bossClockS(); foes[i].entity.bossFoughtS = B.bossClockS(); }
      ops.push(['strike', i, damage, kind, weapon, element, whole, foes[i].entity.bossWrathFrom ?? null, foes[i].entity.bossFoughtS ?? null]);
      const thorns = [];
      const said = [];
      const d = strikeTraits(foes[i].entity, damage, kind, weapon, element, whole, (n) => thorns.push(n), (l) => said.push(l));
      out.push([d, thorns, said]);
    } else {
      now += pick([0, 16, 500, 1200, 1200, 1200, 5000]);
      const dt = pick([0, 0.016, 1, 1, 1]);
      const authority = rng() < 0.8;
      ops.push(['frame', now, dt, authority]);
      const said = [];
      traitsFrame(foes, authority, dt, (l) => said.push(l), (f) => f.name);
      out.push([B.bossClockS(), said, foes.map((f) => [!!f.entity.bossWrath, f.entity.bossWrathFrom ?? null])]);
    }
  }
  add('script', [foes.map((f) => [f.dead, f.name, f.entity.bossTraits]), ops], out);
}
console.log(`d_traits: ${write('d_traits.json')} cases`);
