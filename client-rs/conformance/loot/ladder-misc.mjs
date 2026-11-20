// The ladder's satellites (crates/dfo-loot curse, drought, imprint, codex, scry, rarity::fold): the temple's lifting,
// the drought, the imprint, the codex page, the scrying and the worn-line fold, over pieces the ladder mints here.
// The payer's purse and shards are given as the counts the JS reads off its pack.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const R = await import(`${src}systems/loot/lootRarity.js`);
const Curse = await import(`${src}systems/loot/lootCurse.js`);
const Drought = await import(`${src}systems/loot/lootDrought.js`);
const Imprint = await import(`${src}systems/loot/lootImprint.js`);
const Codex = await import(`${src}systems/loot/lootCodex.js`);
const Scry = await import(`${src}systems/loot/lootScry.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { totalGoldAmount } = await import(`${src}systems/court.js`);
const { shardsHeld } = await import(`${src}systems/reforge.js`);
const { welkyndShards: one } = await import(`${src}systems/gate/gateSpoils.js`);
const welkyndShards = (n) => (n > 0 ? [one(n)] : []);
const { AETHERIC_RECORDS } = await import(`${src}systems/aetheric.js`);
const { GILDED_RECORDS } = await import(`${src}systems/gilded.js`);
const { restoreModSaveRecords, modSaveRecords } = await import(`${src}systems/modSaveData.js`);
const { discoverLocation } = await import(`${src}systems/discovery.js`);
const { worldMinutes } = await import(`${src}systems/worldTick.js`);

const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const corpus = [];
for (const ti of [...range(113, 130), 513]) for (const m of [0, 6]) corpus.push({ group: 'Weapons', templateIndex: ti, material: m });
for (const ti of [...range(102, 112), ...range(515, 526)]) for (const m of [0, 256]) corpus.push({ group: 'Armor', templateIndex: ti, material: m });
for (const ti of range(133, 140)) corpus.push({ group: 'Jewellery', templateIndex: ti });
for (const ti of [143, 150, 160, 190, 200]) corpus.push({ group: ti < 182 ? 'MensClothing' : 'WomensClothing', templateIndex: ti });
const clone = (x) => structuredClone(x);
const c = lootCases();

const minted = [];
corpus.forEach((it, i) => {
  for (const tier of ['magic', 'rare', 'legendary']) {
    const x = clone(it);
    R.applyRarity(x, tier, seededRolls(`misc ${i} ${tier}`));
    if (!x.rarity) continue;
    if (i % 3 === 0) R.cursePiece(x, seededRolls(`misc curse ${i} ${tier}`), { damned: i % 9 === 0 });
    if (i % 4 !== 1) x.isIdentified = true;
    if (i % 7 === 0) x.equipSlot = 3;
    if (i % 5 === 0) x.value = 37 * i;
    minted.push(x);
  }
});

// the lifting
const goldOf = (i) => [0, 299, 300, 1000, 5000, 100000][i % 6];
minted.forEach((it, i) => {
  const x = clone(it);
  const player = { goldPieces: goldOf(i), items: i % 11 === 0 ? [] : [x] };
  const gold = totalGoldAmount(player);
  const before = { price: Curse.liftPrice(x), refusal: Curse.liftRefusal(x, player) };
  const out = Curse.liftCurse(x, player);
  c.add('lift', [it, gold, player.items.includes(x)], { ...before, out, after: x });
});
c.add('cursedKnown', [minted], Curse.cursedKnown(minted).map((x) => minted.indexOf(x)));

// the drought
for (const d of [-5, 0, 1, 24, 25, 49, 50, 99, 100, 124, 125, 249, 250, 251, 1000, 1e6, NaN, Infinity, '30', null])
  c.add('droughtMult', [d], Drought.droughtMult(d));
for (const r of [null, 5, {}, { drought: 3 }, { drought: -1 }, { drought: 2.5 }, { drought: '4' }, { drought: 1e9 }, { drought: 100000 }, { drought: NaN }, [1]])
  c.add('validDrought', [r], Drought.validDroughtRecord(r));
{
  Drought._setDroughtForTests(0);
  const seq = [];
  minted.forEach((it, i) => {
    const x = clone(it);
    if (i % 3 !== 2) x.untaken = true;
    const counted = Drought.noteTaken(x);
    seq.push([x, counted, Drought.droughtOf(), Drought.droughtMult()]);
  });
  c.add('noteTaken', [minted.map((it, i) => (i % 3 !== 2 ? { ...clone(it), untaken: true } : clone(it)))], seq);
}

// the codex
const legs = R.allLegendaries().map((r) => r.id);
const codexRecords = [];
for (let i = 0; i < 60; i++) {
  const r = seededRolls(`codex ${i}`);
  const pickSome = (ids) => Object.fromEntries(ids.filter(() => r() < 0.4).map((id) => [id, Math.floor(r() * 4000)]));
  const rec = { legendary: pickSome(legs), aetheric: pickSome(AETHERIC_RECORDS.map((a) => a.id)), gilded: pickSome(GILDED_RECORDS.map((g) => g.id)) };
  if (i % 5 === 0) rec.legendary['no-such-record'] = 3;
  if (i % 6 === 0) rec.legendary[legs[0]] = 2.5;
  if (i % 7 === 0) rec.aetheric = [1, 2];
  if (i % 8 === 0) rec.fill = true;
  if (i % 9 === 0) rec.legendary['Bad Id'] = 1;
  codexRecords.push(i === 1 ? null : rec);
}
const pieces = [
  ...minted.filter((x) => x.rarity === 'legendary').slice(0, 30),
  ...AETHERIC_RECORDS.slice(0, 10).map((a) => ({ group: 'Armor', templateIndex: 102, rarity: 'aetheric', aetheric: a.id, name: 'Piece' })),
  ...GILDED_RECORDS.map((g) => ({ group: 'Weapons', templateIndex: 113, rarity: 'gilded', gilded: g.id, name: 'Gilt' })),
  { rarity: 'legendary', legendary: 'no-such-record', name: 'Nothing' },
];
codexRecords.forEach((rec, i) => {
  restoreModSaveRecords({ [Imprint.CODEX_SAVE_VENDOR]: rec });
  const page = { valid: Codex.validCodexRecord(rec), rows: Codex.codexRows(), sets: Codex.codexSets(), gilded: Codex.codexGilded(), count: Codex.codexCount() };
  const notes = pieces.map((p) => [Codex.codexKey(p), Codex.noteFind(p, { quiet: true })]);
  const saved = modSaveRecords()[Imprint.CODEX_SAVE_VENDOR];
  const found = Imprint.codexFoundIn(rec);
  const foundIds = legs.concat(['no-such-record', 'Bad Id']).filter(found);
  // the imprint, over a record's finds
  const rares = minted.filter((x) => x.rarity === 'rare').filter((_, j) => j % 60 === i % 60);
  const imprints = rares.map((x, jj) => {
    const j = i + jj * 7;
    const y = clone(x);
    const shards = welkyndShards([0, 19, 20, 40][(j >> 1) % 4]);
    const player = { goldPieces: [0, 4999, 5000, 9000][(i + j) % 4], items: [y, ...shards] };
    if (j % 5 === 0) delete y.imprint;
    if (j % 6 === 0) y.imprint = 'wyrmbane';
    const choices = Imprint.imprintChoicesOf(y, found).map((r) => r.id);
    const id = choices[j % Math.max(1, choices.length)] ?? legs[j % legs.length];
    const refusal = Imprint.imprintRefusalOf(y, id, player, found);
    const args = [clone(y), id, shardsHeld(player.items), totalGoldAmount(player)];
    const out = Imprint.imprintPieceOf(y, id, player, found);
    return { args, choices, refusal, out, after: y };
  });
  c.add('codex', [rec, pieces, Math.max(0, Math.floor((Number(worldMinutes()) || 0) / 1440))], { ...page, notes, saved, foundIds, imprints });
});
c.add('codexWords', [], [['Wyrmbane', 'legendary'], ['X', 'aetheric'], ['Y', 'gilded']].map(([n, k]) => Codex.CODEX_FIND(n, k)));

// the scrying
for (const f of [...R.FAMILY_IDS, 'nobody']) c.add('familyPlaces', [f], Scry.familyPlaces(f));
for (let i = 0; i < 300; i++) {
  const r = seededRolls(`scry ${i}`);
  const past = i % 2 === 0; // half the rows and the stand past the Bay's own frame
  const rows = Array.from({ length: Math.floor(r() * 40) }, (_, k) => ({
    mapId: 500000 + i * 100 + Math.floor(r() * 30),
    discovered: r() < 0.2,
    dungeonType: Math.floor(r() * 19),
    name: `p${k}`,
    regionName: 'R',
    x: Math.floor(r() * (past ? 6000 : 1000)) - (past ? 2000 : 0),
    y: Math.floor(r() * (past ? 4000 : 500)) - (past ? 1500 : 0),
  }));
  const known = rows.filter(() => r() < 0.15).map((row) => row.mapId);
  for (const id of known) discoverLocation(id);
  const at = i % 17 === 0 ? null : { x: Math.floor(r() * 3000) - 1000, y: Math.floor(r() * 2000) - 700 };
  const family = [...Scry.SCRY_FAMILIES, 'nobody'][i % (Scry.SCRY_FAMILIES.length + 1)];
  const player = { goldPieces: [0, 499, 500, 2000][i % 4], items: welkyndShards([0, 2, 3, 9][(i >> 2) % 4]) };
  const nearest = at ? Scry.nearestHidden(rows, family, at) : null;
  const refusal = Scry.scryRefusal(player, family, { rows, at });
  c.add('scry', [rows, family, at, known, shardsHeld(player.items), totalGoldAmount(player)], { nearest, refusal });
}
for (const [lo, la] of [[0, 0], [128, 128], [127999, 63999], [-300, 70000], [5000.5, 1234.9]])
  c.add('mapPixel', [lo, la], (await import(`${src}formats/mapsFile.js`)).longitudeLatitudeToMapPixel(lo, la));

// the fold, the compare and the card
for (let i = 0; i < 400; i++) {
  const r = seededRolls(`fold ${i}`);
  const worn = minted.filter(() => r() < 0.03).map(clone);
  const item = clone(minted[Math.floor(r() * minted.length)]);
  if (i % 2 === 0) {
    R.addTechniqueLine(item, seededRolls(`fold tech ${i}`));
    item.isIdentified = true;
  }
  const replaces = worn.filter(() => r() < 0.5);
  const entity = { equip: { slots: worn } };
  const resist = ['Fire', 'Frost', 'Shock', 'Magic', 'Poison', 'Disease'].map((e) => R.rolledResistOf(entity, e));
  c.add('fold', [worn, item, replaces], {
    fold: R.affixFold(entity),
    resist,
    compare: R.lineComparison(entity, item, replaces),
    worth: R.craftedRarityWorth(item),
    card: R.techniqueCardView(item),
    powers: R.powerIdsOf(item),
  });
}
{
  const xs = minted.map(clone);
  xs.forEach((x, i) => {
    if (i % 3 === 0) x.name = 'Wrong Name';
    if (i % 5 === 0) x.crafted = true;
    if (i % 7 === 0) delete x.rarityBase;
  });
  const a = xs.map(clone),
    b = xs.map(clone),
    d = xs.map(clone);
  c.add('repairs', [xs], { crafted: [R.repairCraftedNames(a), a], names: [R.repairRarityNames(b), b], bases: [R.repairRarityBases(d), d] });
}
for (const [w, n] of [['', ''], ['Iron Longsword', 'Steel Longsword'], ['Ebony Dagger of Fire', 'Ebony Dagger'], ['a', 'a'], ['Wyrmbane', 'Wyrmbane, Exalted']])
  c.add('rehomedPrint', [w, n], R.rehomedPrint(w, n));

console.log(`ladder-misc: ${c.write('ladder-misc.json')} cases`);
