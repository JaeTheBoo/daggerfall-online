// net/wire.js hitSpellFields and net/writLaw.js commissionFilledBy against the Rust (crates/dfo-rulesk hit_spell,
// commission): fixtures/dfo-rulesk/a_net.json.
const src = '../../../src/';
const { hitSpellFields } = await import(`${src}net/wire.js`);
const { commissionFilledBy } = await import(`${src}net/writLaw.js`);
const { ruleskCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleskCases();
const rng = mulberry32(44);
const pick = (a) => a[Math.floor(rng() * a.length)];

// ── hitSpellFields ──
const effect = (over = {}) => ({ type: 3, subType: -1, durationBase: 2, chanceBase: 5, magnitudeBaseLow: 4, magnitudeBaseHigh: 9, ...over });
const names = ['Fireball', '  Hand   of\tSleep  ', 'A very long spell name that goes on and on past the cap', '', 'Ünïcode', 12, null, undefined, true, 'x'.repeat(40)];
const records = [
  null, undefined, 5, 'spell', [],
  { name: 'Frost', element: 1, rangeType: 2, effects: [effect()] },
  { name: 'Self', element: 0, rangeType: 0, effects: [effect({ type: 0 })] },
  { name: 'Area', element: 4, rangeType: 4, effects: [effect(), effect({ type: 44, subType: 255 })] },
  { name: 'Bad element', element: 5, rangeType: 1, effects: [effect()] },
  { name: 'Float element', element: 1.5, rangeType: 1, effects: [effect()] },
  { name: 'Bad range', element: 1, rangeType: 5, effects: [effect()] },
  { name: 'String range', element: 1, rangeType: '1', effects: [effect()] },
  { name: 'No effects', element: 1, rangeType: 1, effects: [] },
  { name: 'Not array', element: 1, rangeType: 1, effects: 'x' },
  { name: 'Missing effects', element: 1, rangeType: 1 },
  { name: 'Four', element: 1, rangeType: 1, effects: [effect(), effect(), effect(), effect()] },
  { name: 'Four with junk', element: 1, rangeType: 1, effects: [effect(), effect(), null, { type: -1 }, { type: 1.5 }, 7, effect()] },
  { name: 'Type 45', element: 1, rangeType: 1, effects: [effect({ type: 45 })] },
  { name: 'No subtype', element: 1, rangeType: 1, effects: [{ type: 3 }] },
  { name: 'Subtype 256', element: 1, rangeType: 1, effects: [effect({ subType: 256 })] },
  { name: 'Subtype -2', element: 1, rangeType: 1, effects: [effect({ subType: -2 })] },
  { name: 'Setting 256', element: 1, rangeType: 1, effects: [effect({ chanceMod: 256 })] },
  { name: 'Setting null', element: 1, rangeType: 1, effects: [effect({ chanceMod: null, durationPerLevel: 255 })] },
  { name: 'Setting float', element: 1, rangeType: 1, effects: [effect({ magnitudePerLevel: 2.5 })] },
  { name: 'Setting string', element: 1, rangeType: 1, effects: [effect({ magnitudePerLevel: '2' })] },
  { name: 'Icon ignored', element: 2, rangeType: 3, icon: 99, effects: [effect()] },
];
const levels = [undefined, null, 0, 1, 2.9, 30, 31, -4, -0.5, NaN, Infinity, '7', 'x', true, [12]];
for (const r of records) for (const lv of levels) add('hitSpellFields', [r, lv], hitSpellFields(r, lv));
for (const n of names) {
  const r = { name: n, element: 3, rangeType: 1, effects: [effect()] };
  add('hitSpellFields', [r, 5], hitSpellFields(r, 5));
}
for (let i = 0; i < 300; i++) {
  const effects = [];
  for (let k = Math.floor(rng() * 5); k > 0; k--)
    effects.push(rng() < 0.1 ? pick([null, 3, { type: 'x' }]) : effect({ type: pick([0, 3, 12, 44, 45, -1]), subType: pick([-1, 0, 255, 256, undefined]), chanceMod: pick([0, 9, 255, 256, undefined, null]) }));
  const r = { name: pick(names), element: pick([0, 1, 2, 3, 4, 5, -1]), rangeType: pick([0, 1, 2, 3, 4, 5]), effects };
  const lv = pick(levels);
  add('hitSpellFields', [r, lv], hitSpellFields(r, lv));
}

// ── commissionFilledBy ──
const recipes = ['iron-sword', 'steel-axe', null];
const qualities = [null, undefined, 0, 2, 5, 2.5, -1];
for (const cr of recipes)
  for (const cq of qualities)
    for (const pr of recipes)
      for (const pq of qualities) {
        const c = { recipe: cr, quality: cq };
        const piece = { recipe: pr, quality: pq };
        add('commissionFilledBy', [c, piece], commissionFilledBy(c, piece));
      }
for (const cq of qualities) add('commissionFilledBy', [{ recipe: 'iron-sword', quality: cq }, null], commissionFilledBy({ recipe: 'iron-sword', quality: cq }, null));

console.log(`a_net: ${write('a_net.json')} cases`);
