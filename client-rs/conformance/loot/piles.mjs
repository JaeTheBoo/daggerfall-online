// Pile rolls (crates/dfo-loot piles): a town's treasure pile and a camp's, on counted dice, online and offline, at many
// levels, lucks and location kinds; and treasureHall. The client's boot finds stay registered (their params and the
// Ayleid stones are written for the Rust test's stand-ins); the other systems' pile handlers are unregistered.
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const tt = await import(`${src}systems/item/itemTemplates.js`);
const loot = await import(`${src}systems/loot/loot.js`);
const R = await import(`${src}systems/loot/lootRarity.js`);
const P = await import(`${src}systems/loot/pileRolls.js`);
await import(`${src}systems/gems.js`);
const { welkyndStone, varlaStone } = await import(`${src}systems/ayleidStones.js`);
const { setSigilOnline } = await import(`${src}systems/sigil/sigil.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { sigilOnline } = await import(`${src}systems/sigil/sigil.js`);
const { isOnlinePage } = await import(`${src}systems/online/onlineLane.js`);
const setOnlinePage = (v) => { globalThis.location = { search: v ? '?online=1' : '' }; if (isOnlinePage() !== v) throw new Error('online switch'); };
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const books = await import(`${src}systems/books.js`);
const { readMagicDef } = await import(`${src}formats/magicDef.js`);
const { standardSpellsByIndex } = await import(`${src}systems/spell/standardSpells.js`);
const arena = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
const read = (n) => new Uint8Array(readFileSync(join(arena, n)));
if (!existsSync(join(arena, 'MAGIC.DEF'))) throw new Error(`piles: no ARENA2 at ${arena} (sh tools/fetch-data.sh)`);
const magic = readMagicDef(read('MAGIC.DEF'));
const spells = standardSpellsByIndex(read('SPELLS.STD'));
loot.setMagicItemTemplates(magic);
loot.setSpellRecordsByIndex(spells);
books.clearBookPrices();
const classicIds = books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT);
const prices = classicIds.filter((_, i) => i % 3 === 0).map((id) => [id, 300 + ((id * 37) % 501)]);
for (const [id, p] of prices) books.setBookPrice(id, p);
const { FORAGING_VENDOR } = await import(`${src}systems/foraging/foragingInstall.js`).catch(() => ({}));
for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'foraging']) loot.registerTabledLootHandler(n, null);
if (FORAGING_VENDOR) loot.registerTabledLootHandler(FORAGING_VENDOR, null);

const c = lootCases();
const GROUPS = ['Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Books', 'ReligiousItems', 'Gems', 'Jewellery', 'UselessItems2'];
c.add('state', [], {
  customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])),
  magic,
  spells: [...spells.entries()],
  bookIds: classicIds,
  bookPrices: prices,
  finds: R.uniqueFinds().map(({ mint, ...f }) => f),
  welkynd: welkyndStone(),
  varla: varlaStone(),
});
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};
const LEVELS = [1, 2, 4, 6, 9, 12, 16, 20, 25, 30, 40, 60];
for (let i = 0; i < 900; i++) {
  const online = i % 3 === 0;
  setOnlinePage(online);
  setSigilOnline(i % 2 === 0);
  setPref('lootRarity', i % 13 !== 4);
  const sigil = sigilOnline(), on = R.lootRarityOn();
  const level = LEVELS[i % LEVELS.length], gender = i % 2 ? 'female' : 'male', luck = [50, 10, 90, 65][i % 4];
  const name = `pile ${i}`;
  const r = counted(name);
  if (i % 5 === 2) {
    const bounty = i % 2 === 0;
    const out = P.campPileItems({ level, gender, luck, bounty, rolls: r });
    c.add('camp', [name, level, gender, luck, bounty, online, sigil, on], { out, n: r.n });
  } else {
    const type = [0, 1, 2, 3, 5, 7, 9, 12, 14, 16, 17, 20, 40, -1][i % 14];
    const out = P.treasurePileItems(type, { level, gender, luck, rolls: r });
    c.add('treasure', [name, type, level, gender, luck, online, sigil, on], { out, n: r.n });
  }
}
setPref('lootRarity', true);
for (const t of [15, 14, 0, NaN]) for (const f of [42, 108, 0, -1]) c.add('hall', [t, f], P.treasureHall(t, f));
console.log(`loot piles: ${c.write('piles.json')} cases`);
