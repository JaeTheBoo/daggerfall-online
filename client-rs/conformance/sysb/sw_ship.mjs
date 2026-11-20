// The ship's travel and translation packs (crates/dfo-sysb/src/sw/ship.rs, translation_packs.rs).
import * as sh from '../../../src/systems/ship.js';
import * as tp from '../../../src/systems/translationPacks.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const players = [{}, { ownedShip: 0 }, { ownedShip: 1 }, { lentShip: 1 }, { ownedShip: -1, lentShip: 0 }, { ownedShip: 5 }];
for (const pl of players) {
  // SHIP_COORDS are the Bay's own pixels; a pixel past the Bay (x 1500) is never the ship's
  for (const px of [null, { x: 0, y: 0 }, { x: 1500, y: 700 }]) {
    const coords = sh.shipTransition(pl, {})?.go ?? null;
    const pxs = [px, coords];
    for (const mp of pxs)
      for (const boarded of [false, true]) {
        const b = boarded ? { mapPixel: { x: 3, y: 4 }, pos: [1, 2, 3], compensationFree: true } : null;
        const t = sh.shipTransition(pl, { boardShipPosition: b, mapPixel: mp, position: { here: 1 } });
        c.add('shipTransition', [pl, mp, boarded], [sh.isOnShip(pl, b, mp), t && { ...t, boardShipPosition: t.boardShipPosition ? 1 : 0 }]);
      }
  }
}
for (const can of [false, true]) for (const owns of [false, true]) c.add('isShipAvailable', [can, owns], sh.isShipAvailable({ canSail: can, ownsShip: owns }));
for (const comp of [0, 12.5, -300]) {
  const m = sh.shipMemory({ mapPixel: { x: 1, y: 2 }, pos: [1, 2, 3] }, comp);
  c.add('shipMemory', [comp], [m, sh.shipRestorePos(m, comp + 1), sh.shipRestorePos({ pos: [1, 2, 3] }, comp), sh.shipRestorePos(null, comp)]);
}
const paths = [
  'Text/Internal_Strings.csv', 'MyPack/Text/Internal_Strings.csv', 'X\\StreamingAssets\\Text\\Quests\\A0C00Y00-LOC.txt',
  'p/text/books/BOOK0001-loc.TXT', 'p/Text/NameGen.txt', 'p/Text/namegen.TXT', 'p/Text/Tables.txt', 'p/Text/bad name.csv',
  'p/Fonts/FONT0003-SDF.ttf', 'p/fonts/font0004-sdf.OTF', 'p/Fonts/FONT0005-SDF.ttf', 'p/Fonts/FONT0000-SDF.txt', 'p/Fonts/x/FONT0000-SDF.ttf',
  'Text', 'p/Text/', 'p/Text/a/b/c.csv', 'p/Text/Quests/-LOC.txt', 'p/Text/Other/X-LOC.txt', 'p//Text//a.csv', '', 'p/Text/Fonts/a.csv',
  'p/Text/Quests/ß-loc.txt', 'StreamingAssets/Text/a.csv', 'Pack/StreamingAssets/Fonts/FONT0001-SDF.txt', 'a.csv', 'p/Text/.csv',
];
for (const p of paths) c.add('classifyPackFile', [p], tp.classifyPackFile(p));
const listings = [paths, paths.slice(0, 3), ['p/Text/a.csv', 'q/Text/a.csv'], ['Fonts/FONT0001-SDF.ttf'], [], ['StreamingAssets/Text/a.csv'], ['Pack/StreamingAssets/Text/a.csv'], ['a/b']];
for (const l of listings) {
  const pc = tp.packContents(l);
  c.add('packContents', [l], [pc, tp.isTranslationPack(pc.counts), tp.packNameOf(l), tp.packNameOf(l, 'zip')]);
}
console.log(`sysb sw_ship: ${c.write('sw_ship.json')} cases`);
