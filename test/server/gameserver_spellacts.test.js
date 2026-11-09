// The judge's spell records (game-server/src/actVerdict.js judgeSetup): each thread reads SPELLS.STD off the game's
// files once, so a shop's stock is the page's, and its shop reads the sky's calendar at the server's clock. A boot
// answers the book as the server keeps it (game-server/src/spellBook.js storedBook), and one with no records leaves
// the book out. A SPELLS.STD written here stands in for the game's, so no ARENA2 is needed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings } from '../../src/systems/spell/spellMaker.js';
import { spellRecordOfIndex } from '../../src/systems/loot/loot.js';
import { shopMinutes } from '../../src/systems/spell/spellPrices.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';

/** One SPELLS.STD record's 89 bytes (formats/spellsStd.js): three effects, element, range, the settings, the name. */
function stdRecord(index, name, effects, { element = 4, rangeType = 0, icon = 3 } = {}) {
  const b = new Uint8Array(89);
  const v = new DataView(b.buffer);
  let o = 0;
  const fx = [...effects, null, null].slice(0, 3);
  for (const e of fx) { v.setInt8(o++, e ? e.type : -1); v.setInt8(o++, e ? e.subType : -1); }
  v.setUint8(o++, element); v.setUint8(o++, rangeType); o += 2 + 4;
  for (const key of ['d', 'c']) for (const e of fx) for (let k = 0; k < 3; k++) v.setUint8(o++, e?.[key]?.[k] ?? 0);
  for (const e of fx) for (let k = 0; k < 5; k++) v.setUint8(o++, e?.m?.[k] ?? 0);
  for (let k = 0; k < 25; k++) v.setUint8(o++, k < name.length ? name.charCodeAt(k) : 0);
  v.setUint8(o++, icon); v.setUint8(o++, index);
  return b;
}

const dir = mkdtempSync(join(tmpdir(), 'spells-std-'));
const records = [
  stdRecord(8, 'Shock', [{ type: 4, subType: 0, m: [5, 10, 1, 2, 1] }], { element: 3, rangeType: 1 }),
  stdRecord(30, '!Secret', [{ type: 4, subType: 0, m: [1, 2, 0, 0, 1] }]),
];
const bytes = new Uint8Array(records.length * 89);
records.forEach((r, i) => bytes.set(r, i * 89));
writeFileSync(join(dir, 'SPELLS.STD'), bytes);
const ctx = await judgeSetup({ arena2: dir });
test.after(() => rmSync(dir, { recursive: true, force: true }));

/** A realm character's save with `spells` in its book and a spellbook in its pack. */
function saveOf(spells, gold = 100_000) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, { goldPieces: gold, items: [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }], spells, activeEffects: [] });
  return JSON.parse(JSON.stringify(snapshotPlayer(e, {})));
}
const judged = (body, c = ctx) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), c);

test('judge setup: the thread reads the stock spells off the files and sells them as the page does; an unsold one it never sells (mutants: the records not read)', () => {
  assert.equal(ctx.spellsByIndex.get(8).name, 'Shock');
  assert.equal(spellRecordOfIndex(8), ctx.spellsByIndex.get(8), 'the rules read the same records');
  const r = judged({ id: 'c', k: 'spellBuy', a: { i: 8, q: 12, f: 1 }, save: saveOf([]) });
  assert.equal(r.body.ok, true, r.body.why);
  assert.deepEqual(r.body.set.spells, [8], 'a stock spell, kept by its index');
  const no = judged({ id: 'c', k: 'spellBuy', a: { i: 30, q: 12, f: 1 }, save: saveOf([]) });
  assert.deepEqual([no.body.ok, no.body.why], [false, 'That spell is not for sale here.']);
});

test('judge setup: the shop\'s calendar is the sky\'s law at the server\'s clock (mutants: the sky not installed)', () => {
  const before = Math.floor(skyClassicMinutes(Date.now()));
  const read = shopMinutes();
  const after = Math.floor(skyClassicMinutes(Date.now()));
  assert.ok(read >= before && read <= after, `${read} within ${before}..${after}`);
});

test('judge boot: the book as the server keeps it - a stock spell and an honest made one as they stand, a made one past the maker\'s limits held to them; with no records the book is left out', () => {
  const made = (over) => ({ name: 'Made', index: -1, icon: 2, rangeType: 2, element: 0, custom: true, effects: [{ type: 4, subType: 0, ...blankEffectSettings(), ...over }] });
  const honest = made({});
  const past = { ...made({ magnitudeBaseHigh: 250 }), index: -2, name: 'Too Much' };
  const save = saveOf([ctx.spellsByIndex.get(8), honest, past]);
  const r = judged({ id: 'b', k: BOOT_KIND, save });
  assert.equal(r.body.ok, true);
  const [stock, kept, held] = r.body.set.spells;
  assert.equal(stock, 8);
  assert.deepEqual(kept.effects, save.spells[1].effects);
  assert.equal(held.effects[0].magnitudeBaseHigh, 100, 'held to the spinner\'s top');
  const none = judged({ id: 'b', k: BOOT_KIND, save }, { spellsByIndex: null });
  assert.equal(none.body.ok, true);
  assert.ok(!Object.hasOwn(none.body.set, 'spells'), 'a book read without its records is left as the home keeps it');
});
