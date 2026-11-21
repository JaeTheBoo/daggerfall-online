// The port towns near the player against the Rust (crates/dfo-rulesx harbour_near): src/scenes/harbourHost.js
// navalHarbourNear. It lives inside createHarbourHost's closure: its text is read from the source and run over a world
// made of tables (the isles, Arena's ports, the Bay's map directory, the world registry), with the real inEther,
// inBay, HARBOUR_TOWN_ORDER, portIdOf and portIdOfLocation. harbourOf and harbourKeep (the footprint in the scene, the
// host's wiring) are stubs that hand the town back, so the answer is the town list.
import { readFileSync } from 'node:fs';
import { ETHER_HARBOUR_REACH, inEther } from '../../../src/world/ethericSea.js';
import { inBay as onTheBay } from '../../../src/world/tamriel/tamrielFrame.js';
import { HARBOUR_TOWN_ORDER } from '../../../src/systems/naval/harbourBook.js';
import { portIdOf, portIdOfLocation } from '../../../src/world/worldWide/worldPorts.js';
import { locationSummaryAt as travelLocationSummaryAt } from '../../../src/systems/map/mapDirectory.js';
import { getMapPixelID } from '../../../src/formats/mapsFile.js';
import { rulesxCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesxCases();
const src = readFileSync(new URL('../../../src/scenes/harbourHost.js', import.meta.url), 'utf8');
const m = src.match(/ {2}const _navalHarbourAt = [\s\S]*?\n {2}const navalHarbourNear = \(\) => \{[\s\S]*?\n {2}\};/);
if (!m) throw new Error('harbourHost.js: navalHarbourNear not found');
const names = ['playerTravelPixel', 'etherSea', 'inEther', 'etherPortNear', 'etherPlaceAt', 'ETHER_HARBOUR_REACH', 'onTheBay', 'arenaPortNear',
  'capitalLocationAt', 'arenaLocationAt', 'portIdOfLocation', 'HARBOUR_TOWN_ORDER', 'csaIsPortTown', 'travelLocationSummaryAt', 'mapDict',
  'worldPlaces', 'maps', 'locationIndex', 'portIdOf', 'harbourOf', 'harbourKeep', 'state', 'csaPixelAt', 'host'];
const make = new Function(...names, `${m[0]} return navalHarbourNear;`);

const rng = mulberry32(18);
const pick = (p) => rng() < p;
const k = (x, y) => `${x},${y}`;
let tag = 0;
const mkLoc = () => ({ tag: tag++, ext: pick(0.8), mapId: pick(0.15) ? null : Math.floor(rng() * 70000), lon: Math.floor(rng() * 1e6), lat: Math.floor(rng() * 1e5) });
const asLoc = (l) => (l ? { tag: l.tag, exterior: l.ext ? { exteriorData: {} } : null, mapTableData: { mapId: l.mapId ?? undefined, longitude: l.lon, latitude: l.lat } } : null);

const probes = [[200, 300], [0, 0], [999, 499], [1000, 499], [1000, -5000], [64, -2689], [63, -5000], [2000, 1000], [-1500, 200], [5000, -3000]];
for (const [x, y] of probes)
  for (let world = 0; world < 12; world++) {
    const w = { etherSea: world % 3 !== 2, etherNear: {}, etherPlaces: {}, arenaNear: {}, capitals: {}, arenaLocs: {}, portTowns: [], summaries: {}, locations: {},
      mapNames: {}, worldPlaces: {}, locationIndex: {} };
    if (pick(0.7)) {
      const isle = { px: x + Math.floor(rng() * 5) - 2, py: y + Math.floor(rng() * 5) - 2, key: `isle${world}`, name: pick(0.8) ? `Isle ${world}` : null };
      w.etherNear[k(x, y)] = isle;
      if (pick(0.8)) w.etherPlaces[k(isle.px, isle.py)] = mkLoc();
    }
    if (pick(0.7)) {
      const aq = { bx: x + Math.floor(rng() * 3) - 1, by: y + Math.floor(rng() * 3) - 1, name: pick(0.8) ? `Arena ${world}` : null };
      w.arenaNear[k(x, y)] = aq;
      if (pick(0.4)) w.capitals[k(aq.bx, aq.by)] = mkLoc();
      if (pick(0.6)) w.arenaLocs[k(aq.bx, aq.by)] = mkLoc();
    }
    for (const [dx, dy] of HARBOUR_TOWN_ORDER) {
      const tx = x + dx, ty = y + dy;
      if (!pick(0.35)) continue;
      w.portTowns.push(k(tx, ty));
      if (onTheBay(tx, ty) && pick(0.8)) {
        const region = Math.floor(rng() * 62), mapIndex = Math.floor(rng() * 40);
        const s = { id: pick(0.1) ? NaN : Math.floor(rng() * 1e6), regionIndex: region, locationIndex: pick(0.5) ? null : Math.floor(rng() * 40), mapIndex };
        w.summaries[k(tx, ty)] = s;
        if (pick(0.85)) w.locations[k(region, s.locationIndex ?? mapIndex)] = mkLoc();
        if (pick(0.7)) (w.mapNames[region] ??= {})[mapIndex] = `Town ${region}.${mapIndex}`;
      } else if (pick(0.75)) {
        w.worldPlaces[k(tx, ty)] = { mapId: Math.floor(rng() * 9e6), px: tx, py: ty, name: pick(0.8) ? `Far ${tx}` : null };
        if (pick(0.8)) w.locationIndex[k(tx, ty)] = mkLoc();
      }
    }
    // the same summary on two pixels: one town, met once
    const sk = Object.keys(w.summaries);
    if (sk.length > 1 && world === 4) w.summaries[sk[1]] = w.summaries[sk[0]];
    const mapDict = new Map(Object.entries(w.summaries).map(([key, s]) => { const [sx, sy] = key.split(',').map(Number); return [getMapPixelID(sx, sy), s]; }));
    const ports = new Set(w.portTowns);
    const near = make(
      () => ({ x, y }), w.etherSea, inEther, (px, py) => w.etherNear[k(px, py)] ?? null, (px, py) => asLoc(w.etherPlaces[k(px, py)]), ETHER_HARBOUR_REACH, onTheBay,
      (px, py) => w.arenaNear[k(px, py)] ?? null, (bx, by) => asLoc(w.capitals[k(bx, by)]), (bx, by) => asLoc(w.arenaLocs[k(bx, by)]), portIdOfLocation,
      HARBOUR_TOWN_ORDER, (px, py) => ports.has(k(px, py)), travelLocationSummaryAt, mapDict, { at: (px, py) => w.worldPlaces[k(px, py)] ?? null },
      { getLocation: (r, i) => asLoc(w.locations[k(r, i)]), getRegion: (r) => (w.mapNames[r] ? { mapNames: w.mapNames[r] } : null) },
      { get: (key) => asLoc(w.locationIndex[key]) }, portIdOf,
      (t) => ({ id: t.id, loc: t.loc.tag, x: t.x, y: t.y, name: t.name, reach: t.reach ?? null }), () => null, {}, null, {});
    const towns = near().map(({ keep, ...t }) => t);
    if (near() .length !== towns.length) throw new Error('the held list changed');
    add('harbourTowns', [x, y, w], towns);
  }

console.log(`dfo-rulesx c_harbour: ${write('c_harbour.json')} cases`);
