// The map and book screens' rules, run through the JS that owns them: src/ui/automap/automapChrome.js (the hit scan
// and the press-hold machine over scripted presses, both verb tables), buildMicroMap (src/ui/automap/automapWindow.js)
// and buildExteriorLayout (src/ui/exteriorAutomapWindow.js) over synthetic blocks, src/ui/travel/travelMapWindow.js's
// page and dot laws, src/systems/editDistance.js over MAPS.BSA's region names, src/ui/bookReader.js's layout over
// every book, src/ui/quest/questJournal.js's pageLines, src/ui/paperDoll.js's backdrop choice and
// src/characters/dyes.js's dye law, and the spellbook's rects. Game text is kept as FNV hashes only. The crate
// dfo-ui's tests/mapscreens.rs matches it.
import { register } from 'node:module';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { FntFile } from '../../../src/formats/fntFile.js';
import { BookFile } from '../../../src/formats/bookFile.js';
import { MapsFile } from '../../../src/formats/mapsFile.js';
import { fnv, readArena2 } from './_util.mjs';

// spellbookWindow.js reaches src/firstVisitPins.js, which `npm install` generates (the screens part's hook).
if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const text = (s) => fnv(new TextEncoder().encode(s));
const bytes = (u32) => fnv(new Uint8Array(u32.buffer, u32.byteOffset, u32.byteLength));

/** Scripted pointer events: [kind, phase|dt|dir, nx, ny, button]. */
const SCRIPT = [
  ['p', 'move', 110, 175, 0],
  ['t', 0.5],
  ['t', 0.6],
  ['p', 'down', 110, 175, 0],
  ['t', 0.016],
  ['t', 0.016],
  ['p', 'down', 196, 175, 2],
  ['p', 'down', 240, 175, 0],
  ['t', 0.016],
  ['p', 'up', 110, 175, 0],
  ['t', 0.016],
  ['p', 'up', 196, 175, 2],
  ['p', 'down', 196, 175, 2],
  ['p', 'down', 240, 175, 2],
  ['t', 0.016],
  ['p', 'up', 240, 175, 2],
  ['p', 'down', 90, 180, 0],
  ['p', 'up', 90, 180, 0],
  ['p', 'down', 90, 180, 2],
  ['p', 'up', 100, 180, 2],
  ['p', 'down', 50, 180, 2],
  ['p', 'up', 50, 180, 2],
  ['p', 'down', 290, 180, 0],
  ['p', 'up', 290, 180, 0],
  ['w', -1, 90, 180],
  ['w', 1, 90, 180],
  ['w', 1, 110, 175],
  ['p', 'down', 100, 100, 0],
  ['p', 'move', 104, 98, 0],
  ['w', -1, 90, 180],
  ['p', 'down', 110, 175, 0],
  ['p', 'up', 106, 100, 0],
  ['t', 0.1],
  ['p', 'down', 101, 101, 0],
  ['p', 'up', 101, 101, 0],
  ['p', 'down', 50, 60, 2],
  ['p', 'move', 40, 70, 2],
  ['p', 'up', 40, 70, 2],
  ['p', 'down', 50, 60, 1],
  ['p', 'move', 52, 50, 1],
  ['p', 'up', 52, 50, 1],
  ['p', 'down', 10, 60, 0],
  ['p', 'up', 10, 60, 0],
  ['t', 1.5],
  ['p', 'move', 0, 199, 0],
  ['t', 1.2],
];

function chromeRun(chrome, table) {
  const c = new chrome.AutomapChrome(table);
  return SCRIPT.map(([kind, a, nx, ny, b]) => {
    if (kind === 'p') return c.pointer(a, nx, ny, b);
    if (kind === 'w') return { wheel: c.wheel(nx, ny, a) };
    return c.tick(a);
  });
}

const MICRO_CASES = [
  { blocks: [{ x: 0, z: 0, name: 'N0000001.RDB' }], entrance: [10, 0, 10], player: [60, 0, 30] },
  {
    blocks: [
      { x: -1, z: -1, name: 'B0000001.RDB' },
      { x: 0, z: -1, name: 'N0000002.RDB' },
      { x: 1, z: 0, name: 'W0000003.RDB' },
      { x: 2, z: 3, name: 'B0000004.RDB' },
      { x: 8, z: 1, name: 'N0000005.RDB' },
    ],
    entrance: [-40, 0, -30],
    player: [400, 0, 60],
  },
  { blocks: [], entrance: null, player: null },
];

const LAYOUT_COLOURS = { temple: 0xff457dc3, shop: 0xffbe5518, tavern: 0xff557530, house: 0xff453c28 }; // ABGR

function layoutBlocks() {
  const blocks = [];
  for (let k = 0; k < 6; k++) {
    const autoMap = new Uint8Array(64 * 64);
    for (let i = 0; i < autoMap.length; i++) autoMap[i] = (i * (k + 7) + k * 13 + (i >> 6)) & 0xff;
    blocks.push({ x: k % 3, y: Math.trunc(k / 3), autoMap });
  }
  return blocks;
}

const FIND_REGIONS = [17, 5, 1, 21];
const FIND_QUERIES = ['daggerfall', 'Dagerfal', 'castle', 'the', 'wayrest', 'Glenpoint Foundry', 'xyz', 'old', 'st', ' '];

function bookFonts(arena2) {
  const f = (n) => ({ fnt: new FntFile().load(readArena2(arena2, `${n}.FNT`)), tex: n });
  return { def: f('FONT0003'), book: ['FONT0000', 'FONT0001', 'FONT0002', 'FONT0003', 'FONT0004'].map(f) };
}

export default async function (arena2) {
  const chrome = await import('../../../src/ui/automap/automapChrome.js');
  const amap = await import('../../../src/ui/automap/automapWindow.js');
  const ext = await import('../../../src/ui/exteriorAutomapWindow.js');
  const travel = await import('../../../src/ui/travel/travelMapWindow.js');
  const ed = await import('../../../src/systems/editDistance.js');
  const book = await import('../../../src/ui/bookReader.js');
  const journal = await import('../../../src/ui/quest/questJournal.js');
  const doll = await import('../../../src/ui/paperDoll.js');
  const dyes = await import('../../../src/characters/dyes.js');
  const spell = await import('../../../src/ui/spellbookWindow.js');

  const hits = [];
  for (let y = -1; y < 201; y += 3) for (let x = -1; x < 321; x += 3) hits.push(chrome.hitChrome(x, y));

  const micro = MICRO_CASES.map(({ blocks, entrance, player }) =>
    [true, false].map((qol) => {
      const m = amap.buildMicroMap(blocks, entrance, player, { qol });
      return m ? { w: m.width, h: m.height, hash: bytes(m.colors) } : null;
    }),
  );
  const blocks = layoutBlocks();
  const layout = ['original', 'extra', 'all'].map((mode) => {
    const l = ext.buildExteriorLayout(3, 2, blocks, mode, LAYOUT_COLOURS);
    return { w: l.width, h: l.height, hash: bytes(l.colors) };
  });

  const regions = [];
  for (let r = 0; r < 71; r++) {
    regions.push({ names: travel.getRegionMapNames(r), page: travel.hasRegionPage(r), scale: travel.getRegionMapScale(r) });
  }
  const filterCombos = [];
  for (let k = 0; k < 16; k++) filterCombos.push({ dungeons: !!(k & 1), temples: !!(k & 2), homes: !!(k & 4), towns: !!(k & 8) });
  const colorIndex = [];
  for (let t = 0; t < 17; t++) for (const f of filterCombos) colorIndex.push(travel.getPixelColorIndex(t, f));

  const maps = new MapsFile();
  maps.load(readArena2(arena2, 'MAPS.BSA'), readArena2(arena2, 'CLIMATE.PAK'), readArena2(arena2, 'POLITIC.PAK'));
  const find = FIND_REGIONS.map((r) => {
    const names = maps.getRegion(r).mapNames;
    const d = ed.getDaggerfallDistance();
    d.setDictionary(names);
    return {
      region: r,
      queries: FIND_QUERIES.map((q) => {
        const m = d.findBestMatches(q, 1000);
        return { count: m.length, top: m.slice(0, 25).map((x) => [text(x.text), x.relevance]) };
      }),
    };
  });

  const fonts = bookFonts(arena2);
  const fontFor = (x) => fonts.book[(x | 0) - 1] ?? fonts.def;
  const dir = readdirSync(arena2).find((n) => n.toUpperCase() === 'BOOKS');
  const books = {};
  for (const name of readdirSync(join(arena2, dir)).filter((n) => /\.TXT$/i.test(n)).sort()) {
    const b = readFileSync(join(arena2, dir, name));
    const f = new BookFile();
    try {
      f.load(new Uint8Array(b.buffer, b.byteOffset, b.byteLength), name.toUpperCase());
    } catch {
      continue;
    }
    const lines = book.layoutBookLines(f);
    const { placed, maxHeight } = book.placeBookLabels(lines, fontFor);
    const scroll = { scrollPosition: 0, maxHeight, currentPage: 0 };
    const steps = [];
    for (const a of [24, -24, -24, -24, 24, ...Array(40).fill(-24), 24, 24]) {
      book.BookReaderWindow.prototype.scrollBook.call(scroll, a);
      steps.push([scroll.scrollPosition, scroll.currentPage]);
    }
    books[name.toUpperCase()] = {
      lines: lines.length,
      linesHash: text(lines.map((l) => `${l.text}\u0001${l.center ? 1 : 0}\u0001${l.font}`).join('\u0002')),
      placedHash: text(placed.map((p) => `${p.y}|${p.h}|${p.rowH}|${p.rows.join('\u0003')}`).join('\u0002')),
      maxHeight,
      steps,
    };
  }

  const tok = (formatting, t) => ({ formatting, text: t });
  const entries = [];
  for (let i = 0; i < 9; i++) {
    const e = [tok('highlight', `Head ${i}`)];
    for (let j = 0; j < i % 5; j++) e.push(tok(j % 2 ? 'text' : 'newline', `row ${i}.${j}`));
    e.push(tok('question', 'Q?'), tok('answer', 'A.'), tok('other', 'x'));
    entries.push(e);
  }
  const notebook = { getFinishedQuests: () => entries, getNotes: () => entries, getMessages: () => entries.slice(0, 3) };
  const pages = [];
  for (const mode of journal.JOURNAL_MODES) {
    for (const current of [0, 2, 7]) {
      const w = new journal.QuestJournalWindow({ questMessages: () => entries, notebook: () => notebook, mode });
      w.currentMessageIndex = current;
      const lines = w.pageLines();
      pages.push({ mode, current, lines: lines.map((l) => [l.text, l.color]), map: w.entryLineMap });
    }
  }

  const backgrounds = [];
  for (const region of [-1, 0, 5, 17, 23, 61, 62, 63, 66, 70, 71]) {
    for (const [enabled, inTown, inDungeon, inGraveyard] of [
      [false, true, false, false], [true, false, false, false], [true, true, false, false],
      [true, false, true, false], [true, false, false, true],
    ]) {
      backgrounds.push(doll.paperDollBackground('SCBG09I0.IMG', { enabled, region, inTown, inDungeon, inGraveyard }));
    }
  }
  const dye = new Uint8Array(256 * 26 * 2);
  let k = 0;
  for (const target of [0, 1]) for (let d = 0; d < 26; d++) for (let i = 0; i < 256; i++) dye[k++] = dyes.applyDyeToIndex(i, d, target);

  return {
    chrome: {
      rects: chrome.CHROME_RECTS,
      hits,
      dungeon: chromeRun(chrome, chrome.DUNGEON_ACTIONS),
      exterior: chromeRun(chrome, chrome.EXTERIOR_ACTIONS),
      heading: [-725, -90, 0, 45, 359.5, 360, 721].map(chrome.compassHeading01),
    },
    micro,
    layout,
    travel: { regions, colorIndex, buttons: travel.BUTTON_RECTS, offsets: travel.OFFSET_LOOKUP },
    find,
    books,
    bookRects: book.BOOK_RECTS,
    journal: { rects: journal.JOURNAL_RECTS, pages },
    backgrounds,
    dyeHash: fnv(dye),
    spellbook: { rects: spell.SPELLBOOK_RECTS, layout: spell.SPELLBOOK_LAYOUT },
  };
}
