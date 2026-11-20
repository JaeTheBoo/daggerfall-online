// The places past the Bay as the world host stands them (scenes/tamrielPlacesHost.js): a capital's slice
// (world/tamrielCapitals.js), an Arena place (world/arenaPlaces.js, arenaLocations.js), the countryside's roll
// (world/tamrielCountry.js), each cloned off its template and outlined (world/townOutline.js); and a Bay town by its pixel.
//
// What stands where rides the trace of Tamriel (the provinces' land, the lore's points, the fit) and the continent's
// plateau, which the Rust client does not port (dfo_terrain::continent's departure). So the WORLD'S ROLL is baked to a
// cache file OUTSIDE the repo (placesPath(), derived from ARENA2): the capitals' centre pixels, the Arena places as they
// stand, every pixel the countryside stands a place on, each with its pixel's climate and its town look
// (world/urban/townLook.js townClimateAt). The Rust crate ports everything from the roll's answer on: the template pick,
// the clone, the outline, the capitals' plans, and the layout.
//
// Recorded (fixture, hashes and names only): for sample pixels of each kind, the location the JS builds there - its grid,
// its block names, its climate - and layoutLocation's blocks (name, cell, origin), the per-block layout being scene.mjs's.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { homedir } from 'node:os';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { MapsFile, getWorldClimateSettings, longitudeLatitudeToMapPixel } from '../../../src/formats/mapsFile.js';
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, tamrielFit, tamrielFrameInBay, inBay } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundWoods, groundClimateIndex } from '../../../src/world/tamriel/tamrielGround.js';
import { isMainStoryDungeon } from '../../../src/world/dungeon/dungeonTextures.js';
import { countryTemplates, countryCounts, bayLand, countryRates, countryStandsAt, createCountryGround, synthesizeCountryLocation } from '../../../src/world/tamrielCountry.js';
import { arenaPixels } from '../../../src/world/arenaPlaces.js';
import { arenaTemplates, arenaTemplateOf, synthesizeArenaLocation } from '../../../src/world/arenaLocations.js';
import { CAPITALS, capitalCentrePixel, capitalOnPixel, capitalSpanPixels, capitalBase, cityBlockNames, synthesizeCapitalLocation, imperialOutskirts } from '../../../src/world/tamrielCapitals.js';
import { outlineTownLocation, wallBayCity } from '../../../src/world/townOutline.js';
import { townClimateAt } from '../../../src/world/urban/townLook.js';
import { layoutLocation } from '../../../src/world/locationLayout.js';
import { fnv, readArena2 } from './_util.mjs';

/** The bake's file: the Rust crate reads the same path (dfo_scene::places::default_path). */
export function placesPath() {
  if (process.env.DFO_PLACES) return process.env.DFO_PLACES;
  return join(process.env.XDG_CACHE_HOME || join(homedir(), '.cache'), 'dfo', 'places.json');
}
/** Moves when what the bake holds changes shape (a kept bake of another version is made again). */
const VERSION = 1;

const text = (v) => fnv(new TextEncoder().encode(JSON.stringify(v)));

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const bay = new WoodsFile();
  if (!bay.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const blocks = new BlocksFile();
  if (!blocks.load(bytes('BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), bay.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  try {
    const fit = { ...tamrielFit() };
    const rows = [];
    for (let r = 0; r < maps.regionCount; r++) {
      const reg = maps.getRegion(r);
      for (let i = 0; i < (reg?.locationCount ?? 0); i++) {
        const loc = maps.getLocation(r, i);
        if (loc) rows.push(loc);
      }
    }
    const ground = groundWoods(bay);
    const climateAt = groundClimateIndex(maps.getClimateIndex.bind(maps));
    // tamrielPlacesHost.js: the town look past the Bay (the Imperial City wears its pixel's own climate)
    const look = (px, py) => townClimateAt(px, py, getWorldClimateSettings(climateAt(px, py))).climateType;
    const country = countryTemplates(rows, isMainStoryDungeon);
    const roll = {
      rates: countryRates(countryCounts(country, (x, y) => maps.getClimateIndex(x, y)), bayLand((x, y) => maps.getClimateIndex(x, y), (x, y, c) => isWaterPixel(c, bay.getHeightMapValue(x, y)))),
      templates: country,
      climateAt,
      heightAt: (x, y) => ground.getHeightMapValue(x, y),
      ground: createCountryGround(ground),
    };
    const idOf = (l) => (l?.mapTableData?.mapId ?? 0) >>> 0;

    // The bake: the world's roll past the Bay.
    const path = placesPath();
    let baked = null;
    if (existsSync(path)) {
      try {
        const b = JSON.parse(readFileSync(path, 'utf8'));
        if (b.version === VERSION && b.fit.ox === fit.ox && b.fit.oy === fit.oy && b.fit.ppu === fit.ppu) baked = b;
      } catch {
        baked = null;
      }
    }
    if (!baked) {
      const capitals = CAPITALS.map((cap, k) => {
        const c = capitalCentrePixel(k);
        return c && { key: cap.key, px: c.px, py: c.py, slices: capitalSpanPixels(k).map(({ x, y }) => [x, y, climateAt(x, y), k === 0 ? -1 : look(x, y)]) };
      });
      const arena = arenaPixels().stood.map((p) => ({ bx: p.bx, by: p.by, province: p.province, provinceIndex: p.provinceIndex, id: p.id, kind: p.kind, name: p.name, port: !!p.port, climate: climateAt(p.bx, p.by), look: look(p.bx, p.by) }));
      const f = tamrielFrameInBay();
      const countryRows = [];
      for (let y = Math.floor(f.y0); y < Math.ceil(f.y0 + f.h); y++) {
        for (let x = Math.floor(f.x0); x < Math.ceil(f.x0 + f.w); x++) {
          if (inBay(x, y)) continue;
          const pick = countryStandsAt(roll, x, y);
          if (pick) countryRows.push([x, y, pick.type, idOf(pick.template), climateAt(x, y), look(x, y)]);
        }
      }
      baked = { version: VERSION, fit, capitals, arena, country: countryRows };
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, JSON.stringify(baked));
    }

    // The JS's own locations on sample pixels, laid out.
    const blockOf = { classicOf: (name) => blocks.readClassicBlock(blocks.getBlockIndex(blocks.checkName(name))), servedOf: (name) => blocks.getBlockByName(name) };
    const where = (px, py, climate, lookType) => {
      const regionIndex = maps.getRegionIndexAt(px, py);
      const settings = getWorldClimateSettings(climate);
      return { regionIndex, politic: 128 + regionIndex, climate: lookType == null ? settings : { ...settings, climateType: lookType } };
    };
    const laid = (loc) => {
      const ed = loc.exterior.exteriorData;
      // a name BLOCKS.BSA does not hold checks to '' (the port's own blocks are served by the world-data door, not
      // installed here): no block of the game's stands there
      const l = layoutLocation(loc, maps, blocks);
      l.blocks = l.blocks.filter((b) => b.blockName);
      return {
        width: ed.width,
        height: ed.height,
        blockNames: ed.blockNames,
        climate: { climateType: loc.climate.climateType, groundArchive: loc.climate.groundArchive, natureArchive: loc.climate.natureArchive },
        blocks: l.blocks.map((b) => [b.blockName, b.x, b.y, b.originX, b.originZ]),
        hash: text(l.blocks.map((b) => [b.blockName, b.originX, b.originZ])),
      };
    };
    const samples = [];
    // Capitals: every centre slice, and the Imperial City's arena slice and a slice off its centre.
    const capBase = capitalBase(rows, isMainStoryDungeon), capNames = cityBlockNames(rows);
    const capitalAt = (px, py) => {
      const at = capitalOnPixel(px, py);
      const loc = synthesizeCapitalLocation(at, { base: capBase, names: capNames, blockOf: (n) => blocks.getBlockByName(n), px, py, where: { ...where(px, py, climateAt(px, py), at.k === 0 ? null : look(px, py)) } });
      return loc && { kind: 'capital', px, py, k: at.k, s: at.s, ...laid(loc) };
    };
    for (const c of baked.capitals) if (c) samples.push(capitalAt(c.px, c.py));
    // and a shore capital's sea slice: its plan's last eight rows
    for (const k of [3, 5]) {
      const c = baked.capitals[k], sea = c?.slices.find(([x, y]) => x !== c.px || y !== c.py);
      if (sea) samples.push(capitalAt(sea[0], sea[1]));
    }
    const ic = baked.capitals[0];
    if (ic) samples.push(capitalAt(ic.px - 3, ic.py + 2));
    // Arena places: the first of each kind not on a capital, and one in the Imperial City's outskirts.
    const arenaT = arenaTemplates(rows, isMainStoryDungeon);
    const arenaAt = (p) => {
      const template = arenaTemplateOf(arenaT, p);
      if (!template) return null;
      const loc = outlineTownLocation(synthesizeArenaLocation(template, p, where(p.bx, p.by, p.climate, p.look)), blockOf, { round: imperialOutskirts(p.bx, p.by) });
      return { kind: 'arena', px: p.bx, py: p.by, template: idOf(template), ...laid(loc) };
    };
    for (const kind of ['city-state', 'town', 'village']) {
      const p = baked.arena.find((q) => q.kind === kind && !capitalOnPixel(q.bx, q.by) && arenaTemplateOf(arenaT, q));
      if (p) samples.push(arenaAt(p));
    }
    const outskirt = baked.arena.find((q) => imperialOutskirts(q.bx, q.by) && !capitalOnPixel(q.bx, q.by) && arenaTemplateOf(arenaT, q));
    if (outskirt) samples.push(arenaAt(outskirt));
    // The countryside: the first place of each kind, west of the Bay and east of it.
    const seen = new Set();
    for (const [x, y, type, , climate, lookType] of baked.country) {
      const side = x < 0 ? 'w' : 'e';
      if (seen.has(`${type}${side}`) || capitalOnPixel(x, y) || arenaPixels().byPixel.get(`${x},${y}`)) continue;
      seen.add(`${type}${side}`);
      const pick = countryStandsAt(roll, x, y);
      const made = synthesizeCountryLocation(pick.template, { px: x, py: y, type, name: '' }, where(x, y, climate, lookType));
      const loc = outlineTownLocation(made, blockOf, { round: imperialOutskirts(x, y) });
      samples.push({ kind: 'country', px: x, py: y, type, template: idOf(pick.template), ...laid(loc) });
    }
    // The Imperial City's outskirts lay a town round: the first country place there of a grid three a side or more.
    const roundAt = baked.country.find(([x, y]) => {
      if (!imperialOutskirts(x, y) || capitalOnPixel(x, y) || arenaPixels().byPixel.get(`${x},${y}`)) return false;
      const ed = countryStandsAt(roll, x, y)?.template?.exterior?.exteriorData;
      return ed && ed.width >= 3 && ed.height >= 3;
    });
    if (roundAt) {
      const [x, y, type, , climate, lookType] = roundAt;
      const pick = countryStandsAt(roll, x, y);
      const made = synthesizeCountryLocation(pick.template, { px: x, py: y, type, name: '' }, where(x, y, climate, lookType));
      samples.push({ kind: 'country', round: true, px: x, py: y, type, template: idOf(pick.template), ...laid(outlineTownLocation(made, blockOf, { round: true })) });
    }
    // A Bay town by its pixel: the MAPS.BSA row on it, as the Bay's index stands it.
    for (const [region, name] of [['Daggerfall', 'Arkbridge'], ['Wayrest', 'Wayrest']]) {
      const loc = maps.getLocationByName(region, name);
      wallBayCity(loc, maps, blocks); // the world-data door's edit of a Bay city ringed by Daggerfall's walls
      const p = longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
      samples.push({ kind: 'bay', px: p.x, py: p.y, name, ...laid(loc) });
    }
    return {
      bake: { capitals: baked.capitals.map((c) => c && [c.px, c.py, c.slices.length]), arena: baked.arena.length, country: baked.country.length, hash: text([baked.capitals, baked.arena, baked.country]) },
      samples: samples.filter(Boolean),
    };
  } finally {
    setTamrielTrace(null);
  }
}
