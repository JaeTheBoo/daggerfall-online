// The spoils' item pieces (crates/dfo-loot spoils): the state and tables the Rust test needs, the shared mints (the
// set pieces, the Gilded pieces, the bosses' cards and gems, the guns, the Starfall Glass) and the gate's spoils.
// Every roll a case hands in is counted; a spoils that seeds its own dice is compared whole.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const tt = await import(`${src}systems/item/itemTemplates.js`);
const GS = await import(`${src}systems/gate/gateSpoils.js`);
const A = await import(`${src}systems/aetheric.js`);
const G = await import(`${src}systems/gilded.js`);
const BC = await import(`${src}systems/bossCards.js`);
const GM = await import(`${src}systems/gems.js`);
const TL = await import(`${src}systems/thunderlock.js`);
const PI = await import(`${src}systems/pistolet.js`);
const SG = await import(`${src}systems/starfall/starglass.js`);
const EL = await import(`${src}systems/eliteGates/egLordArms.js`);
const { cardById } = await import(`${src}net/iliac/iliacCards.js`);
const { cardWorth } = await import(`${src}net/card/cardWorthLaw.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

const c = lootCases();
const GROUPS = ['Weapons', 'Armor', 'Jewellery', 'Gems', 'MensClothing', 'WomensClothing', 'Religious', 'UselessItems2'];
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};
const clone = (x) => (x == null ? x : structuredClone(x));
/** A seed of the receipt's kind, and a few a JS number carries past 32 bits. */
const seedOf = (i) => {
  const odd = [0, 1, 0xffffffff, -1, 2 ** 40 + 5, -123456789, 0x5eed, 0x7177e];
  if (i < odd.length) return odd[i];
  return Math.floor(seededRolls(`seed ${i}`)() * 2 ** 32);
};
const LEVELS = [1, 2, 3, 5, 7, 10, 12, 15, 20, 25, 30, 40, 50, 60, 0, -4, 2.7, 'x', '9', null];
const on = (i) => i % 11 !== 5;
const setOn = (v) => setPref('lootRarity', v);

// ---- the state and the tables ---------------------------------------------------------------------------------------
const aRec = (r) => ({
  id: r.id,
  name: r.name,
  group: r.group,
  templateIndex: r.templateIndex,
  set: r.set,
  material: A.aethericMaterial(r),
  power: r.power ?? null,
  affixes: r.affixes,
});
const gRec = (r) => ({ id: r.id, name: r.name, group: r.group, templateIndex: r.templateIndex, material: r.material, affixes: r.affixes });
const cards = {};
for (const k of new Set([...Object.keys(BC.BOSS_CARDS), ...Object.keys(BC.BOSS_CARD_PER_MILLE)])) {
  const id = BC.BOSS_CARDS[k] ?? null;
  cards[k] = { id, perMille: BC.BOSS_CARD_PER_MILLE[k] ?? 0, worth: id && cardById(id) ? cardWorth(id) : null };
}
c.add('table', [], {
  regalia: A.REGALIA.map(aRec),
  raid: Object.fromEntries([0, 1, 2].map((p) => [p, A.raidSetPieces(p).map(aRec)])),
  serpent: A.SERPENT_SET_PIECES.map(aRec),
  numidium: A.NUMIDIUM_SET_PIECES.map(aRec),
  panoply: A.PANOPLY_SET_PIECES.map(aRec),
  starspun: A.STARSPUN_SET_PIECES.map(aRec),
  eltheric: A.ELTHERIC_SET_PIECES.map(aRec),
  gilded: {
    dragonfire: gRec(G.DRAGONFIRE_OATH),
    hourlock: gRec(G.HOURLOCK),
    sovereign: gRec(G.SUNKEN_SOVEREIGN),
    echo: gRec(G.VOLENDRUNGS_ECHO),
    word: gRec(G.KETCHMASTERS_WORD),
  },
  cards,
  lordArms: EL.EG_LORD_ARMS,
});
c.add('state', [], { customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])) });

// ---- the shared mints -----------------------------------------------------------------------------------------------
const rollCase = (kind, name, args, f) => {
  const rolls = counted(name);
  const out = f(rolls);
  c.add(kind, [name, ...args], { out: clone(out), n: rolls.n });
};
for (let i = 0; i < 300; i++) {
  rollCase('regalia', `regalia ${i}`, [], (r) => A.rollRegalia(r));
  rollCase('raidSet', `raidSet ${i}`, [[0, 1, 2, 3, -1][i % 5]], (r) => A.rollRaidSetPiece([0, 1, 2, 3, -1][i % 5], r));
  rollCase('serpentSet', `serpentSet ${i}`, [], (r) => A.rollSerpentSetPiece(r));
  rollCase('numidium', `numidium ${i}`, [], (r) => A.rollNumidiumPiece(r));
  rollCase('starspun', `starspun ${i}`, [i % 4 === 0], (r) => A.rollStarspunPiece(r, i % 4 === 0));
  const ch = [0, 1 / 40, 1 / 4, 1 / 2, 1, -1, NaN][i % 7];
  rollCase('eltheric', `eltheric ${i}`, [ch], (r) => A.rollElthericPiece(r, ch));
  rollCase('panoply', `panoply ${i}`, [], (r) => A.mintPanoplyPiece(r));
  rollCase('hourlock', `hourlock ${i}`, [], (r) => G.rollHourlock(r));
  rollCase('oath', `oath ${i}`, [], (r) => G.rollDragonfireOath(r));
  rollCase('sovereign', `sovereign ${i}`, [], (r) => G.rollSunkenSovereign(r));
  rollCase('ketchGilded', `ketchGilded ${i}`, [], (r) => G.rollKetchGilded(r));
  const kinds = [...Object.keys(BC.BOSS_CARDS), 'nobody'];
  const kind = kinds[i % kinds.length];
  rollCase('bossCard', `bossCard ${i}`, [kind], (r) => BC.bossCardRoll(kind, r));
  const src0 = { kind: ['corpse', 'pile', 'boss', 'chest'][i % 4], tier: (i * 7) % 30, boss: i % 3 === 0, luck: [50, 10, 90, 70][i % 4] };
  rollCase('rollGem', `rollGem ${i}`, [src0], (r) => GM.rollGem(src0, r));
  setOn(on(i));
  rollCase('gemFind', `gemFind ${i}`, [src0, on(i)], (r) => GM.rollGemFind(src0, r));
  const boss = ['gate', 'serpent', 'abyss', 'nobody'][i % 4];
  rollCase('bossGems', `bossGems ${i}`, [boss, on(i)], (r) => GM.bossGems(boss, r));
  setOn(true);
}
for (const [i, n] of [0, 1, 3, 20, 40, -2, 7.9, NaN, 'x'].entries()) {
  c.add('pellets', [n], TL.createPellets(n));
  c.add('starglass', [n], SG.starglass(n));
  c.add('welkynd', [n], GS.welkyndShards(n));
  c.add('portalStones', [n], GS.portalStones(n));
  const o = [{}, { material: 6 }, { condition: 50 }, { material: 2, condition: 99999 }, { condition: -5 }][i % 5];
  c.add('thunderlock', [o], TL.createThunderlock(o));
  c.add('pistolet', [o], PI.createPistolet(o));
}
c.add('sigilStone', [], GS.sigilStone());
c.add('portalBook', [], GS.mintPortalBook());

// ---- the gate --------------------------------------------------------------------------------------------------------
for (let i = 0; i < 400; i++) {
  const lv = LEVELS[i % LEVELS.length];
  rollCase('spoilsBase', `spoilsBase ${i}`, [lv], (r) => GS.spoilsBase(lv, r));
  const s = [undefined, { kind: 'pile', tier: 12, luck: 50 }, { boss: true, tier: 18, luck: 50 }, { kind: 'corpse', tier: 3, luck: 5 }][i % 4];
  rollCase('magicOrBetter', `magicOrBetter ${i}`, [s ?? null], (r) => GS.magicOrBetter(r, s));
}
const CLAIMS = [null, { p: 1 }, { p: 2 }, { p: 4 }, { p: 7 }, { x: 'rite' }, { r: 1 }, { p: 5, r: 1 }, { p: 8 }, {}];
for (let i = 0; i < 500; i++) {
  const seed = seedOf(i), lv = LEVELS[i % LEVELS.length], cl = CLAIMS[i % CLAIMS.length];
  setOn(on(i));
  c.add('gateList', [seed, lv, cl, on(i)], GS.gateSpoilsList(seed, lv, cl));
  setOn(true);
}
for (let i = 0; i < 200; i++) c.add('tithe', [seedOf(i), LEVELS[i % LEVELS.length]], GS.titheList(seedOf(i), LEVELS[i % LEVELS.length]));

// the pack's folds and the gifts
const stone = (o) => Object.assign(GS.sigilStone(), o);
const ruby = () => tt.mintCondition(tt.setItemFields({ group: 'Gems', templateIndex: 0 }));
const packs = [
  [],
  [stone(), stone(), stone()],
  [ruby(), stone({ name: 'Sigil Stone' }), ruby(), stone({ stackCount: 4 }), stone({ locked: true }), stone(), stone({ locked: true })],
  [stone({ stackCount: 2 }), GS.portalStones(3), stone({ name: 'Sigil Stone', stackCount: 5 })],
  [stone({ equipSlot: 3 }), stone()],
];
for (const [i, p] of packs.entries()) {
  const a = clone(p), b = clone(p);
  c.add('restack', [clone(p)], { n: GS.restackStones(a), list: a });
  c.add('nameEmbers', [clone(p)], { n: GS.nameEmbers(b), list: b });
  if (i === 0) c.add('restack', [null], { n: GS.restackStones(null), list: null });
}
const ents = [
  {},
  { portalGift: 1, items: [] },
  { portalGift: 0, items: [GS.portalStones(2)] },
  { portalGift: 1.5 },
  { portalGift: '1', items: [ruby()] },
  { portalBookGift: 1, items: [] },
  { items: [GS.mintPortalBook()] },
  { items: [GS.portalStones(1), Object.assign(GS.portalStones(4), { locked: true })] },
];
for (const e of ents) {
  const a = clone(e), b = clone(e);
  c.add('portalGift', [clone(e)], { n: GS.givePortalGift(a), entity: a });
  c.add('bookGift', [clone(e)], { n: GS.givePortalBookGift(b), entity: b });
}
GS.takePortalGiftNotice();

console.log(`loot spoils: ${c.write('spoils.json')} cases`);
