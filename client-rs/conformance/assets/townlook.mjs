// The town look (dfo_scene::climate town_look_base, with_town_look) against src/world/urban/townLook.js: every
// province and zone pair, with none and unknown ones, and the swap on each climate base. Procedural: reads no ARENA2
// bytes. Matched by crates/dfo-scene/tests/townlook.rs.
import './_worldpins.mjs';

const PROVINCES = [null, 'Skyrim', 'HighRock', 'Hammerfell', 'Sumurset', 'Valenwood', 'Elsweyr', 'BlackMarsh',
  'Morrowind', 'Imperial', 'Orsinium', 'constructor'];
const ZONES = [null, 'highRockWrothgar', 'morrowindAshlands', 'morrowindRedMountain', 'morrowindVelothi',
  'cyrodiilJerall', 'cyrodiilBlackwood', 'skyrimTundra'];

export default async function () {
  const { townLookBase, withTownLook } = await import('../../../src/world/urban/townLook.js');
  const bases = PROVINCES.map((p) => ZONES.map((z) => townLookBase(p, z)));
  const swaps = [0, 100, 300, 400].map((c) =>
    [null, 0, 100, 300, 400].map((b) => {
      const s = withTownLook({ climateType: c }, b);
      return [s.climateType, s.zoneClimateType ?? null];
    }),
  );
  return { bases, swaps };
}
