// The item maker (src/systems/toybox/toyboxItem.js): every wearable piece listed, a spec checked and made by the game's
// own producers, the special effects each piece may carry and how it carries them, the ladder's marks, and the law's findings.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as TB from '../../src/systems/toybox/toyboxItem.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { isBound } from '../../src/systems/item/itemBound.js';
import { isAmmunition } from '../../src/systems/item/itemTemplates.js';
import * as SP from '../../src/systems/toybox/toyboxSpecial.js';
import { ENCHANTMENT_TYPES } from '../../src/formats/magicDef.js';
import { setIdOf } from '../../src/systems/sigil/sigilSets.js';
import { SIGIL_SET_IDS, SIGIL_STAGES } from '../../src/systems/sigil/sigil.js';
import { techniqueLineOf, powerOf } from '../../src/systems/loot/lootRarity.js';
import { techniquesFor } from '../../src/combat/technique/techniqueRoster.js';
import { validGildedMarks } from '../../src/systems/gilded.js';
import { AETHERIC_RECORDS } from '../../src/systems/aetheric.js';

const SWORD = { template: 120, material: 7 };

test('the catalogue: every wearable section, no ammunition, nothing a player cannot wear', () => {
  const c = TB.toyboxCatalogue();
  assert.deepEqual(c.map((s) => s.id), ['weapons', 'armor', 'shields', 'jewellery', 'mens', 'womens']);
  for (const s of c) assert.ok(s.items.length > 0, s.id);
  const all = c.flatMap((s) => s.items);
  assert.ok(all.some((i) => i.template === 120 && i.group === 'Weapons'), 'the Longsword');
  assert.ok(all.some((i) => i.template === 135 && i.group === 'Jewellery'), 'the Ring');
  assert.ok(c.find((s) => s.id === 'shields').items.every((i) => i.group === 'Armor'));
  assert.ok(!all.some((i) => i.group === 'Weapons' && isAmmunition({ templateIndex: i.template })), 'no arrows');
  assert.ok(!all.some((i) => ['Drugs', 'Books', 'Furniture'].includes(i.group)));
  for (const i of all) assert.deepEqual(TB.buildToyboxItem({ template: i.template, group: i.group }).findings, [], `${i.name} is lawful as made`);
});

test('a spec is made by the game\'s own producers, its typed fields laid on top', () => {
  const plain = TB.buildToyboxItem({ template: 120, material: 7 });
  assert.deepEqual(plain.item, weaponOfMaterial(120, 7), 'the same piece the game mints');
  const r = TB.buildToyboxItem({ template: 120, material: 7, name: '  Toy   Blade ', condition: 5, weight: 1.234, value: 9, bound: true });
  assert.deepEqual([r.item.name, r.item.currentCondition, r.item.weightInKg, r.item.value, r.item.bound], ['Toy Blade', 5, 1.23, 9, true]);
  assert.deepEqual(r.findings, [], 'a bound piece is lawful');
  assert.equal(isBound(r.item), true, 'and bound: never traded or dropped');
  assert.equal(TB.buildToyboxItem({ template: 120, material: 7, condition: 10 ** 9 }).item.currentCondition, plain.item.maxCondition, 'never past its most');
});

test('a spec out of its bounds is refused with its word', () => {
  const no = (spec) => TB.toyboxSpecOf(spec).error;
  assert.equal(no(null), 'toybox-template');
  assert.equal(no({ template: 78 }), 'toybox-template', 'a drug');
  assert.equal(no({ template: 131 }), 'toybox-template', 'an arrow');
  assert.equal(no({ template: 120, group: 'Armor' }), 'toybox-template');
  assert.equal(no({ template: 120, material: 0x0209 }), 'toybox-material', 'an armour\'s material on a weapon');
  assert.equal(no({ template: 135, material: 1 }), 'toybox-material', 'a ring takes none');
  assert.equal(no({ template: 120, weight: -1 }), 'toybox-field');
  assert.equal(no({ template: 120, value: 1.5 }), 'toybox-field');
  assert.equal(no({ template: 120, name: 'x'.repeat(TB.TOYBOX_NAME_MAX + 1) }), 'toybox-field');
  assert.equal(no({ template: 120, bound: 'yes' }), 'toybox-field');
  assert.equal(no({ template: 120, enchantments: [{ type: 'ExtraWeight', param: -1 }] }), 'toybox-enchant', 'a side effect is no power');
  assert.equal(no({ template: 120, sideEffects: [{ type: 'ExtraSpellPts', param: 0 }] }), 'toybox-enchant', 'nor a power a side effect');
  assert.equal(no({ template: 120, enchantments: [{ type: 'ExtraSpellPts', param: 999 }] }), 'toybox-enchant');
});

test('the law has the last word on the item maker\'s rows', () => {
  const one = { template: 120, material: 9, enchantments: [{ type: 'ExtraSpellPts', param: 0 }] };
  const made = TB.buildToyboxItem({ ...one, sideEffects: [{ type: 'ExtraWeight', param: -1 }] });
  assert.deepEqual(made.findings, []);
  assert.equal(made.item.enchantments.length, 2);
  assert.ok(made.cost <= made.power);
  const dagger = { template: 113, material: 0, enchantments: ['ExtraSpellPts', 'RegensHealth', 'ImprovesTalents'].map((type) => ({ type, param: 0 })) };
  const over = TB.buildToyboxItem(dagger);
  assert.ok(over.cost > over.power && over.findings.includes('enchantments'), 'past its power, the law finds it');
  assert.deepEqual(over.findings, itemFindings(over.item));
});

const piece = (templateIndex, group) => ({ group, templateIndex });
const kinds = (list) => list.map((c) => `${c.kind}:${c.id}`);

test('special effects: each list holds what the piece may carry - sets, its family\'s moves, its group\'s lines', () => {
  const sword = SP.specialChoices(piece(120, 'Weapons'));
  assert.deepEqual([...new Set(sword.map((c) => c.section))], ['sets', 'moves', 'effects'], 'in the window\'s order');
  for (const id of SIGIL_SET_IDS) assert.ok(kinds(sword).includes(`set:${id}`), `${id}: a weapon counts in every set`);
  for (const id of techniquesFor({ group: 'Weapons', templateIndex: 120 })) assert.ok(kinds(sword).includes(`technique:${id}`));
  assert.ok(kinds(sword).includes('legendary:wyrmbane') && kinds(sword).includes('line:damage') && kinds(sword).includes('blow:sigil'));
  assert.ok(!kinds(sword).includes('line:armor') && !kinds(sword).includes('line:focus'), 'no armour\'s or jewel\'s line');
  assert.ok(sword.every((c) => c.name && c.does), 'each by its name, with what it does');
  const ring = SP.specialChoices(piece(135, 'Jewellery'));
  assert.ok(!ring.some((c) => c.kind === 'set' || c.kind === 'technique' || c.kind === 'blow'), 'a ring counts in no set and takes no move');
  assert.ok(kinds(ring).includes('line:focus') && !kinds(ring).includes('line:damage'));
  const cuirass = SP.specialChoices(piece(102, 'Armor'));
  assert.ok(kinds(cuirass).includes('line:armor') && kinds(cuirass).includes('set:malacath') && !cuirass.some((c) => c.kind === 'technique'));
  assert.ok(SP.specialChoices(piece(103, 'Armor')).some((c) => c.kind === 'technique'), 'the Gauntlets take the bare hand\'s');
  assert.ok(SP.specialChoices(piece(130, 'Weapons')).some((c) => c.kind === 'gilded' && c.id === 'the-hourlock'), 'a Long Bow may be the Hourlock');
  const held = [{ kind: 'line', id: 'stat', param: 'strength', value: 3 }];
  const stat = SP.specialChoices(piece(120, 'Weapons'), held).find((c) => c.id === 'stat');
  assert.ok(!stat.params.some((p) => p.param === 'strength'), 'a param held is not offered again');
});

test('special effects: the piece carries them as the game\'s own doors lay them, and the law takes the lawful', () => {
  const magic = TB.buildToyboxItem({ ...SWORD, special: [{ kind: 'technique', id: 'leap', value: 10 }, { kind: 'line', id: 'damage', value: 8 }, { kind: 'set', id: 'malacath', param: 2 }] });
  assert.deepEqual(magic.findings, []);
  assert.equal(magic.item.rarity, 'magic');
  assert.deepEqual(magic.item.affixes.at(-1), { id: 'technique', param: 'leap', value: 10 }, 'the technique line last');
  assert.deepEqual(techniqueLineOf(magic.item), { id: 'technique', param: 'leap', value: 10 });
  assert.equal(setIdOf(magic.item), 'malacath', 'a piece of the set its wearer counts');
  assert.equal(magic.item.sigil.xp, SIGIL_STAGES[2].xp);
  const lines = [{ kind: 'line', id: 'damage', value: 12 }, { kind: 'line', id: 'leech', value: 5 }, { kind: 'line', id: 'stat', param: 'agility', value: 6 }, { kind: 'line', id: 'skill', param: 18, value: 12 }];
  const rare = TB.buildToyboxItem({ ...SWORD, tier: 'rare', flavour: 0, special: lines });
  assert.deepEqual(rare.findings, [], JSON.stringify(rare.findings));
  assert.equal(rare.item.enchantments[0].type, SP.rareFlavoursFor('Weapons')[0].type, 'a Rare\'s own enchantment first');
  const legend = TB.buildToyboxItem({ ...SWORD, special: [{ kind: 'legendary', id: 'wyrmbane' }] });
  assert.deepEqual([legend.item.rarity, legend.item.legendary, legend.item.name, legend.findings], ['legendary', 'wyrmbane', 'Wyrmbane', []]);
  assert.equal(powerOf(legend.item.legendary).name, 'Dragonsbane');
  const plate = TB.buildToyboxItem({ template: 102, material: 0, special: [{ kind: 'set', id: 'ruhn' }] });
  assert.deepEqual([plate.item.aetheric, plate.item.sigil.set, plate.findings], ['ruhn-warden-plate', 'ruhn', []], 'an Aetheric set makes its own piece');
  const gun = TB.buildToyboxItem({ template: 130, material: 0, special: [{ kind: 'gilded', id: 'the-hourlock' }] });
  assert.deepEqual([gun.item.gilded, gun.findings], ['the-hourlock', []]);
  assert.ok(validGildedMarks(gun.item));
});

test('special effects the law refuses online, and the spec bounded', () => {
  const forged = { ...SWORD, special: [{ kind: 'line', id: 'damage', value: 8 }, { kind: 'set', id: 'ruhn' }] };
  const made = TB.buildToyboxItem(forged);
  assert.ok(made.findings.includes('sigil'), 'an Aetheric set on a piece that is not its record');
  assert.equal(setIdOf(made.item), 'ruhn', 'the piece is made as asked; the law refuses it');
  const no = (spec) => TB.toyboxSpecOf(spec).error;
  assert.equal(no({ template: 135, special: [{ kind: 'line', id: 'damage', value: 5 }] }), 'toybox-special', 'a weapon\'s line on a ring');
  assert.equal(no({ template: 135, special: [{ kind: 'set', id: 'malacath' }] }), 'toybox-special');
  assert.equal(no({ ...SWORD, special: [{ kind: 'line', id: 'damage', value: 41 }] }), 'toybox-special', 'past every band');
  assert.equal(no({ ...SWORD, special: [{ kind: 'technique', id: 'volley', value: 5 }] }), 'toybox-special', 'another family\'s move');
  assert.equal(no({ ...SWORD, special: [{ kind: 'legendary', id: 'wyrmbane' }, { kind: 'set', id: 'defender' }] }), 'toybox-special', 'one record');
  assert.equal(no({ ...SWORD, tier: 'legendary', special: [{ kind: 'line', id: 'damage', value: 5 }] }), 'toybox-special');
});

test('A RARE WEAPON\'S BONUSES: the special effects offer a found Rare\'s lines at its range; its own enchantment is the first Enchantments row that a found Rare carries, or the law asks for one', () => {
  const choices = SP.specialChoices(piece(120, 'Weapons')).filter((c) => c.section === 'effects' && c.kind === 'line');
  const damage = choices.find((c) => c.id === 'damage');
  assert.match(damage.does, /10-25/, 'a found Rare\'s range');
  assert.ok(!choices.some((c) => c.id === 'armor'), 'a weapon\'s lines alone');
  const lines = [{ kind: 'line', id: 'damage', value: 12 }, { kind: 'line', id: 'leech', value: 5 }, { kind: 'line', id: 'stat', param: 'agility', value: 6 }, { kind: 'line', id: 'skill', param: 18, value: 12 }];
  const bare = TB.buildToyboxItem({ ...SWORD, tier: 'rare', special: lines });
  assert.deepEqual([bare.item.rarity, bare.findings], ['rare', ['enchantments']], 'no own enchantment: the law asks for one');
  const own = TB.buildToyboxItem({ ...SWORD, tier: 'rare', special: lines, enchantments: [{ type: 'ExtraSpellPts', param: 0 }, { type: 'PotentVs', param: 1 }] });
  assert.deepEqual(own.findings, [], JSON.stringify(own.findings));
  assert.equal(own.item.enchantments.length, 2, 'the row moved, never doubled');
  assert.deepEqual([own.item.enchantments[0].type, own.item.enchantments[0].param, own.item.enchantments[0].enchantCost], [ENCHANTMENT_TYPES.PotentVs, 1, undefined], 'Potent vs Daedra first, the Rare\'s own');
});

// ── the ladder's marks: curse, Damned, Exalted, imprint, sockets, sigil, a record's own values ──
const LEGEND = { template: 120, material: 7, special: [{ kind: 'legendary', id: 'wyrmbane' }] };
const RARE = {
  template: 120,
  material: 7,
  tier: 'rare',
  flavour: 0,
  special: [
    { kind: 'line', id: 'damage', value: 12 },
    { kind: 'line', id: 'stat', param: 'strength', value: 8 },
    { kind: 'line', id: 'skill', param: 34, value: 12 },
  ],
};
const DRAWBACK = { type: 25, param: 0 };
const lawful = (spec) => {
  const r = TB.buildToyboxItem(spec);
  assert.equal(r.error, undefined);
  assert.deepEqual(r.findings, [], JSON.stringify(spec));
  return r.item;
};

test('a curse: a Rare takes a drawback and its extra line, and the law passes it', () => {
  const item = lawful({ ...RARE, curse: DRAWBACK, extra: { id: 'stat', param: 'intelligence', value: 9 } });
  assert.deepEqual(item.cursed, DRAWBACK);
  assert.deepEqual(item.enchantments.at(-1), DRAWBACK, 'the drawback among the enchantments');
  assert.deepEqual(item.affixes.at(-1), { id: 'stat', param: 'intelligence', value: 9 });
  assert.ok(item.value > lawful(RARE).value, 'the line adds its worth');
  const legend = lawful({ ...LEGEND, curse: DRAWBACK, extra: { id: 'stat', param: 'agility', value: 14 } });
  assert.deepEqual(legend.cursed, DRAWBACK);
});

test('Damned: a Legendary weapon, its line at the top, the Health Leech drawback', () => {
  const item = lawful({ ...LEGEND, damned: true, extra: { id: 'stat', param: 'agility', value: 15 } });
  assert.equal(item.cursed.type, 21);
  assert.equal(item.affixes.at(-1).value, 15);
  const no = (spec) => TB.toyboxSpecOf({ ...LEGEND, ...spec }).error;
  assert.equal(no({ damned: true, extra: { id: 'stat', param: 'agility', value: 14 } }), 'toybox-curse', 'not at the top');
  assert.equal(no({ damned: true, curse: DRAWBACK, extra: { id: 'stat', param: 'agility', value: 15 } }), 'toybox-curse', 'never both');
  assert.equal(TB.toyboxSpecOf({ template: 135, special: [{ kind: 'legendary', id: 'wyrmbane' }], damned: true }).error, 'toybox-special', 'a ring has no such record');
});

test('Exalted: a Legendary, one extra line in the top half of its band, never a record line', () => {
  const item = lawful({ ...LEGEND, exalted: true, extra: { id: 'leech', value: 10 } });
  assert.equal(item.exalted, true);
  assert.deepEqual(item.affixes.at(-1), { id: 'leech', value: 10 });
  const no = (spec) => TB.toyboxSpecOf({ ...LEGEND, ...spec }).error;
  assert.equal(no({ exalted: true, extra: { id: 'leech', value: 7 } }), 'toybox-curse', 'the bottom half');
  assert.equal(no({ exalted: true, extra: { id: 'damage', value: 40 } }), 'toybox-curse', 'a record line again');
  assert.equal(no({ exalted: true }), 'toybox-curse', 'no extra line');
  assert.equal(no({ extra: { id: 'leech', value: 10 } }), 'toybox-curse', 'an extra line with no mark');
  assert.equal(TB.toyboxSpecOf({ ...RARE, exalted: true, extra: { id: 'leech', value: 7 } }).error, 'toybox-curse', 'a Rare is never Exalted');
  assert.equal(TB.toyboxSpecOf({ template: 120, exalted: true, extra: { id: 'leech', value: 10 } }).error, 'toybox-curse', 'a piece of no tier');
  assert.equal(no({ curse: { type: 25, param: 99 }, extra: { id: 'stat', param: 'agility', value: 14 } }), undefined);
  assert.equal(TB.buildToyboxItem({ ...LEGEND, curse: { type: 25, param: 99 }, extra: { id: 'stat', param: 'agility', value: 14 } }).error, 'toybox-curse', 'a drawback setting the game never draws');
});

test('an imprint: a Rare takes the power of a Legendary its group and kind can use', () => {
  assert.equal(lawful({ ...RARE, imprint: 'wyrmbane' }).imprint, 'wyrmbane');
  assert.equal(TB.toyboxSpecOf({ ...RARE, imprint: 'no-such-record' }).error, 'toybox-imprint');
  assert.equal(TB.toyboxSpecOf({ ...LEGEND, imprint: 'wyrmbane' }).error, 'toybox-imprint', 'Rare only');
  assert.equal(TB.toyboxSpecOf({ template: 135, tier: 'rare', special: [{ kind: 'line', id: 'resist', param: 'fire', value: 20 }], imprint: 'wyrmbane' }).error, 'toybox-imprint', 'a sword record on a ring');
});

test('sockets: up to the piece\'s size, each empty or a gem, the gem\'s line as setGem writes it', () => {
  const item = lawful({ ...RARE, sockets: ['ruby', 'empty'] });
  assert.deepEqual(item.sockets, ['ruby', 'empty']);
  assert.deepEqual(item.affixes.at(-1), { id: 'elemental', param: 'fire', value: 3, gem: 'ruby' });
  assert.ok(lawful({ ...LEGEND, sockets: ['flawless-diamond'] }).affixes.at(-1).gem);
  const no = (sockets, base = RARE) => TB.toyboxSpecOf({ ...base, sockets }).error;
  assert.equal(no(['empty', 'empty', 'empty']), 'toybox-socket', 'a longsword holds two');
  assert.equal(no(['topaz']), 'toybox-socket', 'a gem the game does not know');
  assert.equal(no('ruby'), 'toybox-socket');
  assert.equal(no(['empty', 'empty'], { template: 120, special: [{ kind: 'line', id: 'damage', value: 12 }] }), 'toybox-socket', 'a Magic weapon holds one');
  assert.equal(TB.toyboxSpecOf({ template: 120, sockets: ['empty'] }).error, 'toybox-socket', 'a piece of no tier');
});

test('a sigil\'s party and xp, inside the sigil law\'s bounds', () => {
  const spec = { template: 120, material: 7, special: [{ kind: 'line', id: 'damage', value: 8 }, { kind: 'blow', id: 'sigil', value: 5 }] };
  const item = lawful({ ...spec, sigil: { party: 3, xp: 5000 } });
  assert.deepEqual([item.sigil.party, item.sigil.xp, item.sigil.power], [3, 5000, 5]);
  const no = (sigil) => TB.toyboxSpecOf({ ...spec, sigil }).error;
  assert.equal(no({ party: 0, xp: 0 }), 'toybox-sigil');
  assert.equal(no({ party: 9, xp: 0 }), 'toybox-sigil');
  assert.equal(no({ party: 1, xp: -1 }), 'toybox-sigil');
  assert.equal(no({ party: 1, xp: SIGIL_STAGES.at(-1).xp + 1 }), 'toybox-sigil');
  assert.equal(TB.toyboxSpecOf({ template: 120, sigil: { party: 1, xp: 0 } }).error, 'toybox-sigil', 'a piece with no sigil');
});

test('an Aetheric piece takes its sigil\'s party and xp', () => {
  const rec = AETHERIC_RECORDS.find((r) => r.group === 'Armor');
  const item = lawful({ template: rec.templateIndex, special: [{ kind: 'set', id: rec.set }], sigil: { party: 4, xp: 12500 } });
  assert.deepEqual([item.rarity, item.sigil.party, item.sigil.xp], ['aetheric', 4, 12500]);
});

test('a Legendary\'s own lines can roll below their record\'s value', () => {
  const full = lawful(LEGEND);
  const item = lawful({ ...LEGEND, recordValues: [10, 5, 3] });
  assert.deepEqual(item.affixes.slice(0, 3).map((l) => l.value), [10, 5, 3]);
  assert.ok(item.value < full.value, 'a smaller line is worth less');
  const no = (recordValues, base = LEGEND) => TB.toyboxSpecOf({ ...base, recordValues }).error;
  assert.equal(no([10, 5]), 'toybox-record', 'one line short');
  assert.equal(no([36, 5, 3]), 'toybox-record', 'past the record\'s value');
  assert.equal(no([0, 5, 3]), 'toybox-record');
  assert.equal(no([1], RARE), 'toybox-record', 'a Rare has no record');
});
