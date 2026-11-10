// The judge's spell records (game-server/src/actVerdict.js judgeSetup): each thread reads SPELLS.STD off the game's
// files once, so a shop's stock is the page's, and its shop reads the sky's calendar at the server's clock. A boot
// answers the book as the server keeps it (game-server/src/spellBook.js storedBook), and one with no records leaves
// the book out. A newborn's mod spells stand whole, and no book or effect list a save holds throws a boot or an act.
// A SPELLS.STD written here stands in for the game's, so no ARENA2 is needed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings, buildCustomSpell } from '../../src/systems/spell/spellMaker.js';
import { spellRecordOfIndex } from '../../src/systems/loot/loot.js';
import { shopMinutes } from '../../src/systems/spell/spellPrices.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { RRI_SPELLS } from '../../src/systems/roleplayRealismItems/rriSpells.js';
import { createVampirismCurse } from '../../src/systems/vampirism.js';
import { createLycanthropyCurse, LYCANTHROPY_SPELL_TAG } from '../../src/systems/lycanthropy.js';
import { VAMPIRE_CLANS, LYCANTHROPY_TYPES } from '../../src/systems/infection.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { restoredSheet } from '../../game-server/src/character.js';
import { heldBook } from '../../game-server/src/spellBook.js';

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
/** A paid act's own id, as the page sends it. */
const PAID = '00000000000000a1';

test('judge setup: the thread reads the stock spells off the files and sells them as the page does; an unsold one it never sells (mutants: the records not read)', () => {
  assert.equal(ctx.spellsByIndex.get(8).name, 'Shock');
  assert.equal(spellRecordOfIndex(8), ctx.spellsByIndex.get(8), 'the rules read the same records');
  const r = judged({ id: 'c', k: 'spellBuy', a: { s: 8, q: 12, f: 1, i: PAID }, save: saveOf([]) });
  assert.equal(r.body.ok, true, r.body.why);
  assert.deepEqual(r.body.set.spells, [8], 'a stock spell, kept by its index');
  const no = judged({ id: 'c', k: 'spellBuy', a: { s: 30, q: 12, f: 1, i: PAID }, save: saveOf([]) });
  assert.deepEqual([no.body.ok, no.body.why], [false, 'That spell is not for sale here.']);
});

test('judge setup: the shop\'s calendar is the sky\'s law at the server\'s clock (mutants: the sky not installed)', () => {
  const before = Math.floor(skyClassicMinutes(Date.now()));
  const read = shopMinutes();
  const after = Math.floor(skyClassicMinutes(Date.now()));
  assert.ok(read >= before && read <= after, `${read} within ${before}..${after}`);
});

test('judge boot: the book as the server keeps it - a stock spell and an honest made one as they stand, a made one past the maker\'s limits held to them; with no records the book is left out', () => {
  const honest = buildCustomSpell({ slots: [{ type: 4, subType: 0, settings: blankEffectSettings() }], rangeType: 2, element: 0, name: 'Made', icon: 2, index: -1 });
  const past = { ...structuredClone(honest), index: -2, name: 'Too Much' };
  past.effects[0].magnitudeBaseHigh = 250;
  const save = saveOf([ctx.spellsByIndex.get(8), honest, past]);
  const r = judged({ id: 'b', k: BOOT_KIND, save });
  assert.equal(r.body.ok, true);
  const [stock, kept, held] = r.body.set.spells;
  assert.equal(stock, 8);
  assert.deepEqual(kept, save.spells[1], 'as the maker made it, whole');
  assert.equal(held.effects[0].magnitudeBaseHigh, 100, 'held to the spinner\'s top');
  const none = judged({ id: 'b', k: BOOT_KIND, save }, { spellsByIndex: null });
  assert.equal(none.body.ok, true);
  assert.ok(!Object.hasOwn(none.body.set, 'spells'), 'a book read without its records is left as the home keeps it');
});

test('judge boot: a newborn\'s starting book, the mod\'s nine spells, stands whole, and the seat drops and holds none', () => {
  const rri = Object.values(RRI_SPELLS);
  const save = saveOf(rri);
  assert.equal(save.spells.length, 9);
  assert.deepEqual(judged({ id: 'b', k: BOOT_KIND, save }).body.set.spells, save.spells);
  const { book, dropped, held } = heldBook(JSON.parse(JSON.stringify(rri)), ctx.spellsByIndex);
  assert.deepEqual([book.length, dropped, held], [9, 0, 0]);
});

/** A vampire's and a werebeast's entries in a save's effect list, as each curse starts. */
const CURSES = [
  (e) => createVampirismCurse(e, VAMPIRE_CLANS.Vraseth, { now: 0 }),
  (e) => createLycanthropyCurse(e, LYCANTHROPY_TYPES.Werewolf, { now: 0, rolls: () => 0.5 }),
].flatMap((start) => {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, { spells: [], activeEffects: [] });
  start(e);
  return JSON.parse(JSON.stringify(snapshotPlayer(e, {}))).activeEffects;
});

/** The same rolls every run. */
function rollsOf(seed) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}
/** `v` as `o`'s own key `k`, "__proto__" too, as an object of a JSON text holds it. */
const own = (o, k, v) => Object.defineProperty(o, k, { value: v, enumerable: true, writable: true, configurable: true });

test('judge boot: no book or effect list a save holds throws a boot - a save the judge restores boots, any other is unread - and none throws an act or the seat\'s book', () => {
  const r = rollsOf(5);
  const pick = (list) => structuredClone(list[Math.floor(r() * list.length)]);
  const made = { name: 'Made', index: -1, icon: 2, rangeType: 2, element: 0, custom: true, effects: [{ type: 4, subType: 0, ...blankEffectSettings() }] };
  const fx = made.effects[0];
  const odd = [null, true, 0, -1, 8, 30, 999, 1e300, -0.5, 'abc', '', [], [[1]], {}, { index: 8 }, { custom: true }, { rri: true }];
  const lists = [null, 5, 'x', {}, [], [null], [{}], [{ type: 4 }], [{ ...fx, type: 'x' }], [{ ...fx, magnitudeBaseLow: null }], [null, fx], Array(12).fill(fx), [{ ...fx, type: -1 }], [{ ...fx, type: 0, subType: -1 }]];
  const marks = [
    ['name', [5, null, { x: 1 }, '', 'n'.repeat(5000), 'a\u0007b']],
    ['index', [4, 8, 30, 90, 92, 990, -1000, 2 ** 60, '8', 1.5, null]],
    ['rangeType', [-1, 5, 1.5, '2', null]],
    ['element', [-1, 5, '0', null]],
    ['icon', [-1, 1e9, 'a', null]],
    ['tag', ['vampire', LYCANTHROPY_SPELL_TAG, 'x', null, {}]],
    ['__proto__', [{}, null, 1, { tag: 'vampire' }]],
    ['constructor', [1, 'x', {}]],
    ['toString', ['x', 1]],
    ['pvpKitCost', [1, -5, 'x']],
    ['minimumCastingCost', [true, 1]],
    ['rri', [true, 1]],
    ['path', ['x', null]],
    ['noIcon', ['yes', 1, true]],
    ['custom', [false, 1, null]],
  ];
  const clans = ['constructor', 'toString', '__proto__', 'hasOwnProperty', 'valueOf', 999, -1, null, {}, [], '150', VAMPIRE_CLANS.Haarvenu, 1.5];
  const spell = () => {
    if (r() < 0.3) return pick(odd);
    const s = structuredClone(made);
    if (r() < 0.5) own(s, 'effects', pick(lists));
    for (let n = Math.floor(r() * 3); n > 0; n--) {
      const [k, values] = marks[Math.floor(r() * marks.length)];
      own(s, k, pick(values));
    }
    return s;
  };
  const curse = () => {
    const a = pick(CURSES);
    if (r() < 0.5) own(a, 'clan', pick(clans));
    if (r() < 0.3) own(a, 'racial', pick(['vampirism', 'lycanthropy', 'x', null]));
    if (r() < 0.3) own(a, 'ended', pick([true, 0, 'no', null]));
    if (r() < 0.2) own(a, 'infectionType', pick([LYCANTHROPY_TYPES.Wereboar, 9, null, 'x']));
    return a;
  };
  const acts = [
    ['spellBuy', { s: 30, q: 12, f: 1, i: PAID }],
    ['spellMake', { e: [[4, 0, ...Object.values(blankEffectSettings())]], r: 2, l: 0, m: 'M', c: 1, f: 1, i: PAID }],
    ['spellEdit', { x: 0, m: 'Y' }],
    ['curseSpells', {}],
  ];
  let booted = 0;
  for (let n = 0; n < 300; n++) {
    const save = saveOf([]);
    save.spells = Array.from({ length: Math.floor(r() * 6) }, spell);
    save.activeEffects = Array.from({ length: Math.floor(r() * 3) }, curse);
    const text = JSON.stringify(save);
    let sheet = null;
    try {
      sheet = restoredSheet(JSON.parse(text), ctx.spellsByIndex, { repairCurses: true });
    } catch {
      sheet = null;
    }
    const boot = judged({ id: 'b', k: BOOT_KIND, save: JSON.parse(text) });
    assert.equal(boot.status, sheet ? 200 : 400, `${text.slice(0, 600)}: ${boot.note ?? ''}`);
    if (sheet) assert.doesNotThrow(() => heldBook(sheet.spells, ctx.spellsByIndex, sheet), `the seat: ${text.slice(0, 600)}`);
    if (boot.status === 200) booted++;
    for (const [k, a] of acts) {
      const act = judged({ id: 'c', k, a, save: JSON.parse(text) });
      assert.notEqual(act.status, 500, `${k} ${text.slice(0, 600)}: ${act.note ?? ''}`);
    }
  }
  assert.ok(booted >= 200, `${booted} of 300 restored and booted`);
});

test("spell acts are paid and asked in their hall: the judge's spend is the record's gold, the seat's building its hall and quality, the band its chapter's (mutants: the hall's seat; the quality unread; the band unchecked)", async () => {
  const { setActPlaces } = await import('../../src/systems/actPlace.js');
  const { setChapterSheet, chapterSheetWire } = await import('../../src/systems/chapterAct.js');
  const { GUILDS } = await import('../../src/systems/guild/guilds.js');
  const { spellOfferPrice } = await import('../../src/systems/spell/spellPrices.js');
  const MG = GUILDS.MagesGuild.factionId;
  const FG = GUILDS.FightersGuild.factionId;
  const places = {
    'interior:m1.3': { regionIndex: 17, building: { type: 11, quality: 12, factionId: MG } },
    'interior:m1.1': { regionIndex: 17, building: { type: 11, quality: 12, factionId: FG } },
    'interior:m1.6': { regionIndex: 64, building: { type: 11, quality: 12, factionId: MG } },
  };
  setActPlaces((room) => (Object.hasOwn(places, room) ? { room, kind: 'interior', mapPixel: null, mapId: 1, ...places[room] } : null));
  setChapterSheet(chapterSheetWire({ week: 1, chapters: [{ f: MG, region: 64, strength: 95, band: 'ascendant', seats: [] }] }, 1));
  try {
    const buy = (at, a = {}) => judged({ id: 'c', k: 'spellBuy', a: { s: 8, q: 12, f: 1, g: 'MagesGuild', i: PAID, at, ...a }, save: saveOf([]) }).body;
    const sold = buy('interior:m1.3');
    assert.equal(sold.ok, true, sold.why);
    const price = spellOfferPrice(ctx.spellsByIndex.get(8), saveOf([]), { quality: 12, factor: 1 });
    assert.deepEqual(sold.own, { c: -price }, 'the gold the record keeps is the price');
    assert.equal(buy('interior:m1.3', { q: 0 }).ok, false, "a quality that is not the building's");
    assert.equal(buy('interior:m1.1').ok, false, "the Mages Guild's sale in another guild's hall");
    assert.equal(buy('interior:m1.6').ok, false, "the page's band where the chapter is Ascendant");
    assert.equal(buy('interior:m1.6', { f: 0.8 }).ok, true, "the chapter's band");
    assert.equal(buy('nowhere').ok, false, 'a seat no reader places');
    const make = (at, f = 1) =>
      judged({ id: 'c', k: 'spellMake', a: { e: [[4, 0, ...Object.values(blankEffectSettings())]], r: 2, l: 0, m: 'M', c: 1, f, g: 'MagesGuild', i: PAID, at }, save: saveOf([]) }).body;
    assert.equal(make('interior:m1.3').ok, true, make('interior:m1.3').why);
    assert.ok(make('interior:m1.3').own.c < 0, 'the maker is paid');
    assert.equal(make('interior:m1.6').ok, false, "the maker's band is its chapter's too");
  } finally {
    setActPlaces(null);
    setChapterSheet(null);
  }
});
