// The ships' painted pictures (dfo_scene::ships::{galleon_art, large_boat_art}) against src/world/ships/galleonArt.js
// and largeBoatArt.js: every picture by record, the stern gallery's glow, and each ship's stand-ins (glass cut, night
// twins) bare and in Daggerfall's colours over a made palette. Procedural: reads no ARENA2 bytes. Matched by
// crates/dfo-scene/tests/shipart.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { madePalette } from './dflook.mjs';

const pic = (p) => [p.width, p.height, fnv(p.data)];
const art = (list) => list.map(([rec, p]) => [rec, ...pic(p)]);

/** Each stand-in a ship's register hands the texture door, built: [record, picture] in the order registered. */
async function standIns(register) {
  let entries = [];
  register((e) => { entries = e; return e.length; });
  return Promise.all(entries.map(async (e) => [e.record, ...pic(await e.build())]));
}

export default async function () {
  // imported here, after _worldpins.mjs has stood in the generated pin table (the kept stand-ins reach it)
  const G = await import('../../../src/world/ships/galleonArt.js');
  const L = await import('../../../src/world/ships/largeBoatArt.js');
  const { setDfLookPalette } = await import('../../../src/world/dfLook.js');
  const out = {
    galleon: art(G.galleonArt()),
    glow: [0, 6, 21, 106, 121].map((r) => { const g = G.galleonGlow(r); return [r, g ? pic(g) : null]; }),
    largeBoat: art(L.largeBoatArt()),
  };
  // the stand-ins are kept (FIRST-VISIT) only where a store exists; under node they are painted every time
  G._resetGalleonArt(); L._resetLargeBoatArt();
  out.galleonBare = await standIns(G.registerGalleonArt);
  out.largeBoatBare = await standIns(L.registerLargeBoatArt);
  const pal = madePalette();
  setDfLookPalette({ getRed: (i) => pal[i * 3], getGreen: (i) => pal[i * 3 + 1], getBlue: (i) => pal[i * 3 + 2] });
  G._resetGalleonArt(); L._resetLargeBoatArt();
  out.galleonLook = await standIns(G.registerGalleonArt);
  out.largeBoatLook = await standIns(L.registerLargeBoatArt);
  setDfLookPalette(null);
  G._resetGalleonArt(); L._resetLargeBoatArt();
  return out;
}
