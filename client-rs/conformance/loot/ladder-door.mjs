// The loot ladder's doors (crates/dfo-loot rarity::mint, rarity::show): the host door with its registered finds, the
// corpse door, the won weapons' sigils, every pass and press alone, and the card's words. Each roll's draws are counted.
// The registries and the test seams are set here, and each case names the seams it ran under.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const R = await import(`${src}systems/loot/lootRarity.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { setSigilOnline } = await import(`${src}systems/sigil/sigil.js`);
const { ENCHANTMENT_TYPES: T } = await import(`${src}formats/magicDef.js`);
const { enchantmentName, enchantmentParamName } = await import(`${src}systems/enchantmentCatalogue.js`);

// ---- the registries, as the Rust test builds them ------------------------------------------------------------------
R.registerUniqueFind({ id: 'test-blade', minTier: 2, weight: 40, mint: (rolls) => [{ group: 'Weapons', templateIndex: 113 + Math.floor(rolls() * 18), material: 3 }] });
R.registerUniqueFind({ id: 'test-cloth', minTier: 1, weight: 60, mint: () => [{ group: 'MensClothing', templateIndex: 143 }, { group: 'Weapons', templateIndex: 131 }] });
R.registerUniqueFind({ id: 'test-late', late: true, minTier: 1, weights: { base: 100, perTier: 10, cap: 500 }, mint: () => [{ group: 'Gems', templateIndex: 3 }] });
R.registerUniqueFind({ id: 'test-final', final: true, minTier: 0, weights: { base: 200, perTier: 0, cap: 200 }, mint: () => [{ group: 'Weapons', templateIndex: 131 }] });
R.registerGemFind((source, rolls) => (rolls() * 1000 < 300 + (source.tier | 0) ? [{ group: 'Gems', templateIndex: 1900 + Math.floor(rolls() * 32) }] : []));
R.registerLegendaryFind('test', () => 1.5);
setSigilOnline(true);

const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const corpus = [];
for (const ti of [...range(113, 130), 560, 562, 513, 514]) for (const m of [0, 6]) corpus.push({ group: 'Weapons', templateIndex: ti, material: m });
for (const ti of [...range(102, 112), ...range(515, 526)]) for (const m of [0, 256, 515]) corpus.push({ group: 'Armor', templateIndex: ti, material: m });
for (const ti of range(133, 140)) corpus.push({ group: 'Jewellery', templateIndex: ti });
for (const ti of [...range(141, 181), ...range(182, 216)]) corpus.push({ group: ti < 182 ? 'MensClothing' : 'WomensClothing', templateIndex: ti });
corpus.push({ group: 'Weapons', templateIndex: 131 }, { group: 'Gems', templateIndex: 2 }, { group: 'Armor', templateIndex: 107, questItem: true }, { group: 'Books', templateIndex: 0 });
const clone = (x) => structuredClone(x);
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};
const HOT = { proc: { magic: 1000, rare: 1000 }, technique: { magic: 1000, rare: 1000, legendary: 1000 }, exalted: 500, curse: 1, socket: 1000, weaponSockets: { first: 1000, more: 600 } };
function tune(hot) {
  R._setProcForTests(hot ? HOT.proc : null);
  R._setTechniqueForTests(hot ? HOT.technique : null);
  R._setExaltedForTests(hot ? HOT.exalted : null);
  R._setCurseForTests(hot ? HOT.curse : null);
  R._setSocketForTests(hot ? HOT.socket : null);
  R._setWeaponSocketsForTests(hot ? HOT.weaponSockets : null);
}
const names = new Map();
const noteNames = (items) => {
  for (const it of items) for (const e of [...(it?.enchantments ?? []), ...(it?.cursed ? [it.cursed] : [])]) {
    const key = Object.keys(T).find((k) => T[k] === e.type);
    if (key) names.set(`${key}|${e.param}`, [enchantmentName(key), enchantmentParamName(key, e.param)]);
  }
};

const c = lootCases();
// the host door
const LEVELS = [null, 3, 10, 14, 30];
for (let i = 0; i < 1500; i++) {
  const hot = i % 3 === 0;
  tune(hot);
  const name = `door ${i}`;
  const pick = seededRolls(`list ${i}`);
  const items = Array.from({ length: 3 + Math.floor(pick() * 10) }, () => clone(corpus[Math.floor(pick() * corpus.length)]));
  const source = { kind: ['corpse', 'pile', 'boss'][i % 3], tier: Math.floor(pick() * 30), boss: i % 7 === 0, family: [null, 'undead', 'beast', 'warrior'][i % 4] };
  if (source.family == null) delete source.family;
  const luck = [50, 20, 90][i % 3];
  const level = LEVELS[i % LEVELS.length];
  const find = i % 4 === 0 ? 2 : undefined;
  const args = [name, hot, clone(items), source, luck, find ?? null, level];
  const rolls = counted(name);
  R.rollLootRarity(items, source, { rolls, luck, find, level: level ?? undefined });
  noteNames(items);
  c.add('door', args, { items, n: rolls.n });
}
// the corpse door
for (let i = 0; i < 500; i++) {
  const hot = i % 2 === 0;
  tune(hot);
  const name = `corpse ${i}`;
  const pick = seededRolls(`body ${i}`);
  const items = Array.from({ length: 2 + Math.floor(pick() * 6) }, () => clone(corpus[Math.floor(pick() * corpus.length)]));
  const worn = items.map((_, j) => j % 3 === 0);
  const entity = { items, equip: { slots: items.filter((_, j) => worn[j]) }, level: 1 + Math.floor(pick() * 25), mobileType: [0, 15, 34, 128, 141, 7, null][i % 7] };
  if (i % 5 === 0) entity.champion = 'Ironhide';
  const basics = i % 4 === 0 ? { level: 20, affinity: 'Daedra' } : i % 4 === 1 ? { level: 3 } : null;
  const opts = { luck: 30 + (i % 50), qualityMult: [1, 1.2, 1.5][i % 3], level: [undefined, 12, 4][i % 3] };
  const args = [name, hot, items.map(clone), worn, entity.level, entity.mobileType, entity.champion ?? null, basics, opts.luck, opts.qualityMult, opts.level ?? null];
  const rolls = counted(name);
  const out = R.rollCorpseLoot(entity, basics, { ...opts, rolls });
  noteNames(out);
  c.add('corpse', args, { items: out, n: rolls.n });
}
tune(false);
// the presses, alone, on minted pieces
const minted = [];
corpus.forEach((it, i) => {
  for (const tier of ['magic', 'rare', 'legendary']) {
    const x = clone(it);
    R.applyRarity(x, tier, seededRolls(`mint ${i} ${tier}`));
    if (x.rarity) minted.push(x);
  }
});
minted.forEach((it, i) => {
  const run = (op, fn) => {
    const name = `${op} ${i}`;
    const x = clone(it);
    const rolls = counted(name);
    const answer = fn(x, rolls);
    noteNames([x]);
    c.add(op, [name, it], { item: x, answer: answer ?? null, n: rolls.n });
  };
  run('addProcLine', (x, r) => R.addProcLine(x, r));
  run('exaltLegendary', (x, r) => R.exaltLegendary(x, r));
  run('cursePiece', (x, r) => R.cursePiece(x, r, { damned: i % 2 === 0 }));
  run('addTechniqueLine', (x, r) => R.addTechniqueLine(x, r));
  run('sockets', (x, r) => { R._setWeaponSocketsForTests({ first: 1000, more: 700 }); const a = R.weaponSocketPass([x], r).length; R._setWeaponSocketsForTests(null); R._setSocketForTests(1000); const b = R.socketPass([x], r).length; R._setSocketForTests(null); return [a, b]; });
  run('gems', (x, r) => {
    R._setWeaponSocketsForTests({ first: 1000, more: 1000 }); R.weaponSocketPass([x], r); R._setWeaponSocketsForTests(null);
    R._setSocketForTests(1000); R.socketPass([x], r); R._setSocketForTests(null);
    const gems = [R.ALL_GEM_IDS[i % 40], R.ALL_GEM_IDS[(i * 7) % 40], R.ALL_GEM_IDS[(i * 13) % 40]];
    const set = gems.map((g) => R.setGem(x, g));
    const lines = R.rarityLines(x);
    const read = R.readLines(x);
    const un = R.unsetGem(x, i % 2 ? 0 : null);
    return { set, lines, read, un, cap: R.gemCapLine(x), valid: R.validSocket(x) };
  });
  run('reforge', (x, r) => { const ls = R.reforgeableLines(x); const out = ls.map((l) => R.reforgeAffix(x, l, r)); return { ls, out, count: R.reforgeCount(x) }; });
  run('hone', (x, r) => { const ls = R.honeableLines(x); return { ls, out: ls.map((l) => R.honeAffix(x, l, r)) }; });
  run('passes', (x, r) => { tune(i % 2 === 0); R.lastPass([x], r); R.cursePass([x], r); R.damnPass([x], r); R.techniquePass([x], r); tune(false); return R.rarityLines(x); });
  run('stamp', (x, r) => R.stampWonWeapons([x], 1 + (i % 6), { rolls: r }));
});
// the card's words
minted.forEach((it, i) => {
  const x = clone(it);
  if (i % 3 === 0) R.cursePiece(x, seededRolls(`word ${i}`), { damned: i % 6 === 0 });
  if (i % 4 === 0) x.isIdentified = true;
  if (i % 5 === 0) x.imprint = ['nightwhisper', 'wyrmbane', 'foxglove', 'stormcaller'][i % 4];
  noteNames([x]);
  c.add('words', [x], {
    lines: R.rarityLines(x), noTech: R.rarityLines(x, { technique: false, lore: false }), label: R.tierLabel(x), curse: R.curseLine(x),
    colour: R.rarityColour(x), tint: R.rarityTint(x), attr: R.rarityAttr(x), perfect: R.isPerfect(x), imprint: R.imprintLine(x),
    bands: (x.affixes ?? []).map((_, j) => R.affixBand(x, j)), dmg: R.affixWeaponDamage(x, 37), validCurse: R.validCurse(x),
    eligible: R.rarityEligible(it), best: R.bestRarity([it, x]),
  });
});
for (const it of corpus) c.add('eligible', [it], R.rarityEligible(it));
c.add('names', [], Object.fromEntries(names));
// the boot's own finds' mints (systems/thunderlock.js, systems/ayleidStones.js), for the Rust test's registry
const { createPellets } = await import(`${src}systems/thunderlock.js`);
const { welkyndStone, varlaStone } = await import(`${src}systems/ayleidStones.js`);
c.add('mints', [], { finds: R.uniqueFinds().map(({ mint, ...f }) => f), pellets: Array.from({ length: 13 }, (_, n) => createPellets(n)), welkynd: welkyndStone(), varla: varlaStone() });
console.log(`loot ladder-door: ${c.write('ladder-door.json')} cases`);
