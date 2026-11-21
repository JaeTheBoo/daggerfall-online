// Mora's set price on my spells, against the Rust (crates/dfo-rulesn set_cast): the real setCastCost (sigilSetPowers.js)
// on wearers of Mora's set and others - two to nine pieces at any rank, the sets asleep, a duel, a body not mine - over
// spell prices from 1 to some thousands and odd ones (a fraction, nought, NaN).
await import('../items/boot.mjs');
const src = '../../../src/';
const sigil = await import(`${src}systems/sigil/sigil.js`);
const powers = await import(`${src}systems/sigil/sigilSetPowers.js`);
const { createEquipTable } = await import(`${src}characters/equipTable.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8808);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const XPS = [0, 1, 4999, 5000, 7420, 12500, 22499, 22500, 37499, 37500];
const BODY = [[12, 107], [13, 105], [15, 104], [18, 102], [20, 106], [23, 103], [26, 108]];

for (let k = 0; k < 200; k++) {
  const ids = rng() < 0.8 ? ['mora', pick(['mora', 'dagon', 'ruhn'])] : [pick(sigil.SIGIL_SET_IDS), pick(sigil.SIGIL_SET_IDS)];
  const piece = (group, templateIndex) => ({ name: `piece ${templateIndex}`, group, templateIndex, sigil: { set: pick(ids), party: 1, xp: pick(XPS) } });
  const slots = new Array(27).fill(null);
  for (const [slot, tpl] of BODY) if (rng() < 0.8) slots[slot] = piece('Armor', tpl);
  if (rng() < 0.5) slots[21] = piece('Armor', pick([109, 110, 111, 112]));
  if (rng() < 0.6) slots[19] = piece('Weapons', pick([113, 120, 131]));
  const entity = { isPlayer: true, equip: createEquipTable() };
  slots.forEach((it, i) => (entity.equip.slots[i] = it));
  const online = rng() < 0.9, renown = pick([null, 1, 10, 20, 30, 40]), dueling = rng() < 0.05, me = rng() < 0.95;
  sigil.setSigilOnline(online);
  sigil.setSigilRenown(renown ?? 0);
  sigil.setSigilDueling(dueling);
  entity.isPlayer = me;
  const sp = pick([1, 5, 37, 120, 999, 4321, 12.5, 0, NaN]);
  add('cost', [slots.map((it) => (it ? JSON.stringify(it) : null)), online, renown, dueling, me, sp], powers.setCastCost(entity, sp));
}
console.log(`dfo-rulesn h_set_cast: ${write('h_set_cast.json')} cases`);
