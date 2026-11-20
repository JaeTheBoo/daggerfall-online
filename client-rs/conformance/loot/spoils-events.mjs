// The other events' spoils (crates/dfo-loot spoils): the Super Dungeon, a raid's thanks, a dragon, a staff event, the
// ketch, a fallen star and a sea serpent off many receipt seeds and levels, whole lists compared; and a delve's vault
// on counted dice.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const tt = await import(`${src}systems/item/itemTemplates.js`);
const SD = await import(`${src}systems/superDungeon/sdSpoils.js`);
const RA = await import(`${src}systems/raidSpoils.js`);
const DR = await import(`${src}systems/dragon/dragonSpoils.js`);
const ST = await import(`${src}systems/staffEventSpoils.js`);
const KT = await import(`${src}systems/ketch/ketchSpoils.js`);
const SF = await import(`${src}systems/starfall/starSpoils.js`);
const SE = await import(`${src}systems/serpent/serpentSpoils.js`);
const DV = await import(`${src}systems/delve/delveVault.js`);
const { heartStar } = await import(`${src}systems/starfall/starfallNight.js`);
const { setSigilOnline } = await import(`${src}systems/sigil/sigil.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

const c = lootCases();
const GROUPS = ['Weapons', 'Armor', 'Jewellery', 'Gems', 'MensClothing', 'WomensClothing', 'Religious', 'UselessItems2'];
c.add('state', [], { customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])) });
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};
const seedOf = (k, i) => {
  const odd = [0, 1, 0xffffffff, -1, 2 ** 40 + 5, 0x5eed, 0x6b74];
  return i < odd.length ? odd[i] : Math.floor(seededRolls(`${k} seed ${i}`)() * 2 ** 32);
};
const LEVELS = [1, 2, 4, 7, 10, 13, 17, 22, 30, 40, 55, 60, 0, -2, 'x', 6.6];
const on = (i) => i % 17 !== 8;
const each = (kind, count, f) => {
  for (let i = 0; i < count; i++) {
    setPref('lootRarity', on(i));
    const [args, out] = f(seedOf(kind, i), LEVELS[i % LEVELS.length], i);
    c.add(kind, [...args, on(i)], out);
    setPref('lootRarity', true);
  }
};

each('sd', 400, (s, lv) => [[s, lv], SD.sdSpoilsList(s, lv)]);
each('raid', 400, (s, lv, i) => {
  const party = [0, 1, 2, 3, null][i % 5], held = i % 3 === 0;
  return [[s, lv, party, held], RA.raidSpoilsList(s, lv, party, held)];
});
each('dragon', 400, (s, lv, i) => {
  const earned = ['dealt', 'stood', undefined][i % 3];
  return [[s, lv, earned ?? null], DR.dragonSpoilsList(s, lv, earned)];
});
each('staff', 400, (s, lv, i) => {
  const rank = [0, 1, 2, 3, 7, -1][i % 6];
  return [[s, lv, rank], ST.staffSpoilsList(s, lv, rank)];
});
each('ketch', 400, (s, lv) => [[s, lv], KT.ketchSpoilsList(s, lv)]);
const STARS = [];
for (let n = 496800; n < 498000 && STARS.length < 6; n++) for (let k = 0; k < 9; k++) if (heartStar(n, k)) STARS.push([n, k]);
if (!STARS.length) throw new Error('no Heart-Star found');
each('star', 400, (s, lv, i) => {
  const [n, k] = i % 3 === 0 && STARS.length ? STARS[i % STARS.length] : [i % 12, i % 5];
  return [[s, lv, n, k], SF.starSpoilsList(s, lv, n, k)];
});
each('serpent', 400, (s, lv, i) => {
  const earned = ['dealt', 'stood', undefined][i % 3];
  return [[s, lv, earned ?? null], SE.serpentSpoilsList(s, lv, earned)];
});

// a delve's vault: its source by the dungeon's kind, the pile handed in, the dice counted
const pile = [{ group: 'Currency', templateIndex: 276, stackCount: 3 }, { group: 'Gems', templateIndex: 2 }];
for (let i = 0; i < 400; i++) {
  const type = [undefined, 0, 3, 7, 12, 16, 18, 40][i % 8], elite = i % 4 === 1;
  const lv = [1, 3, 8, 15, 22, 35, 60, NaN, Infinity, 2.4][i % 10];
  const online = i % 2 === 0;
  setSigilOnline(online);
  setPref('lootRarity', on(i));
  const source = DV.vaultSource(type, elite, lv);
  const name = `vault ${i}`;
  const r = counted(name);
  const out = DV.rollVault(() => (i % 5 === 0 ? 'none' : structuredClone(pile)), lv, i % 6 === 3 ? undefined : source, r);
  c.add('vault', [name, type ?? null, elite, lv, i % 6 === 3, i % 5 === 0, online, on(i)], { source, out, n: r.n });
  setPref('lootRarity', true);
}
c.add('pile', [], pile);
console.log(`loot spoils-events: ${c.write('spoils-events.json')} cases`);
