// townSeats.js against crates/dfo-rulesd systems::town::seats: the Bay's seats off its locations, each region's power,
// the seats past the Bay laid in and taken out again (TAMRIEL-WIDE), the pixel test, the lookup and the totals.
import { hasPalace, seatOfLocation, deriveTownSeats, tamrielSeatsOf, replaceSeats, seatPixelTest, seatAtMapId, seatTotals } from '../../../src/systems/town/townSeats.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const r = mulberry32(3);
const NAMES = ['Daggerfall', 'Wayrest', 'Sentinel', 'Glenpoint', 'Anticlere', 'Shornhelm', ' daggerfall ', '', 'Northmoor'];
const locs = [];
for (let i = 0; i < 160; i++) {
  const region = [17, 23, 20, 1, 5, 9, 17, 23, 44, 60, 61][i % 11];
  const loc = {
    regionIndex: i % 37 === 0 ? 2.5 : region,
    name: NAMES[Math.floor(r() * NAMES.length)],
    mapTableData: i % 41 === 0 ? null : { mapId: Math.floor(r() * 4000) + (i % 9 === 0 ? 0 : 1000), longitude: Math.floor(r() * 128000), latitude: Math.floor(r() * 64000), locationType: Math.floor(r() * 4) },
    exterior: { buildings: r() < 0.5 ? [{ buildingType: 16 }] : [{ buildingType: 3 }], exteriorData: { width: 1 + Math.floor(r() * 8), height: 1 + Math.floor(r() * 8) } },
  };
  locs.push(loc);
}
const seatJson = (s) => s && { ...s, pixel: [...s.pixel] };
for (const l of locs.slice(0, 50)) {
  c.add('hasPalace', [l], hasPalace(l));
  c.add('seatOfLocation', [l], seatJson(seatOfLocation(l)));
}
const bookJson = (b) => ({ list: b.list.map(seatJson), powers: [...b.powers], extra: [...b.extra], version: b.version });
const book = deriveTownSeats(locs, { isHub: (k) => k % 3 === 0 });
c.add('derive', [locs, 'hub3'], bookJson(book));
c.add('derive', [locs.slice(0, 60), 'base'], bookJson(deriveTownSeats(locs.slice(0, 60), { isBase: (l) => l.name !== 'Glenpoint' })));
// past the Bay: the provinces' capitals and cities
const capitals = [{ key: 900001, name: 'Solitude', region: 64, px: 1500, py: 300 }, { key: 900002, name: 'Mournhold', region: 66, px: 3700, py: 900 }, { key: 900003, name: ' ', region: 66, px: 1, py: 1 }];
const cities = [{ key: 900010, name: 'Whiterun', region: 64, px: 1700, py: 500 }, { key: 900011, name: 'Bad', region: 999, px: 1, py: 1 }, { key: 900012, name: 'Riften', region: 64, px: 1900.5, py: 600 }, { key: 900013, name: 'Daggerfall Two', region: 17, px: 5, py: 5 }];
const tam = tamrielSeatsOf({ capitals, cities });
c.add('tamrielSeatsOf', [capitals, cities], tam.map(seatJson));
replaceSeats(book, 'world', tam);
c.add('replace', ['world', tam], bookJson(book));
replaceSeats(book, 'world', tam.slice(0, 2));
c.add('replace', ['world', tam.slice(0, 2)], bookJson(book));
replaceSeats(book, 'other', tam.slice(-1));
c.add('replace', ['other', tam.slice(-1)], bookJson(book));
replaceSeats(book, 'world', []);
c.add('replace', ['world', []], bookJson(book));
const test = seatPixelTest(book);
for (const s of book.list.slice(0, 10)) c.add('pixel', [s.pixel[0], s.pixel[1]], test(s.pixel[0], s.pixel[1]));
c.add('pixel', [1500, 300], test(1500, 300));
c.add('pixel', [-1, -1], test(-1, -1));
for (const m of [book.list[0]?.key, String(book.list[1]?.key), null, 'x', -1, 900002, NaN]) c.add('seatAtMapId', [m], seatJson(seatAtMapId(book, m)));
c.add('totals', [], seatTotals(book.list));
c.add('totals', ['tam'], seatTotals(tam));
console.log(`sys_town_seats: ${c.write('sys_town_seats.json')} cases`);
