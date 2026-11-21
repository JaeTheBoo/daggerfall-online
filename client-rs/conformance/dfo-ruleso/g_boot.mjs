// src/scenes/bootStartHost.js createBootStart's start past the Bay (farStartOf, then bayGuardOf: the Bay's city nearest
// the far place, else the boot's default) over made registries, against the Rust (crates/dfo-ruleso boot_guard).
// The address carries `load`, so no move past the Bay is started.
import '../../../test/modsOff.js';
const src = '../../../src/';
const { createBootStart } = await import(`${src}scenes/bootStartHost.js`);
const { REGION_NAMES } = await import(`${src}formats/mapsTables.js`);
const { countryPixelOfId, countryPlaceId } = await import(`${src}world/tamrielCountry.js`);
const { etherPlacePixelOfId, ETHER_PLACE_SALT, ETHER_PLACE_BASE } = await import(`${src}world/etherPlaces.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(71);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (a) => a[rint(0, a.length - 1)];

for (let run = 0; run < 220; run++) {
  const places = [];
  for (let i = rint(0, 10); i > 0; i--) {
    const bay = rng() < 0.5;
    const region = bay ? rint(0, 61) : rint(62, 70);
    places.push({
      mapId: rint(1, 400),
      px: bay ? rint(0, 999) : rint(-900, 3000),
      py: bay ? rint(0, 499) : pick([rint(-900, -1), rint(500, 2500)]),
      name: pick(['Aldmoor', 'Sentinel', 'Kvatch', 'Riften', 'Daggerfall']),
      region,
      type: pick([0, 1, 2, 3, 5, 8, 13, null]),
      dungeonType: pick([null, 0, 4]),
    });
  }
  const bayList = places.filter((p) => p.px >= 0 && p.px < 1000 && p.py >= 0 && p.py < 500);
  const index = bayList.filter(() => rng() < 0.7).map((p) => `${p.px},${p.py}`);
  const defaultOn = rng() < 0.8;
  const region = pick([pick(REGION_NAMES), REGION_NAMES[rint(62, 70)], 'Nowhere', 'Daggerfall']);
  const loc = pick(['Aldmoor', 'Sentinel', 'Kvatch', 'Daggerfall', 'Riften']);
  const seat = pick([
    undefined,
    '',
    '12a',
    String(pick(places)?.mapId ?? 7),
    String(countryPlaceId(rint(0, 2 ** 20))),
    String(((ETHER_PLACE_SALT << 20) | (ETHER_PLACE_BASE + rint(0, 4000))) >>> 0),
    String(rint(0, 2 ** 40)),
  ]);
  const id = seat !== undefined && /^\d+$/.test(seat) ? Number(seat) >>> 0 : null;
  const params = new URLSearchParams(seat === undefined ? 'load=1' : `load=1&seat=${seat}`);
  const host = {
    params,
    regionName: region,
    locationName: loc,
    locationIndex: new Map(index.map((k) => [k, { name: `at ${k}` }])),
    maps: { getLocationByName: (r, l) => (defaultOn && r === 'Daggerfall' && l === 'Daggerfall' ? { name: 'DEFAULT' } : null) },
    worldPlaces: {
      byMapId: (m) => places.find((p) => p.mapId === m) ?? null,
      at: (x, y) => places.find((p) => p.px === x && p.py === y) ?? null,
      all: () => places,
      inTheatre: (t) => (t === 0 ? bayList : []),
    },
    _worldReady: () => false,
    _teleportToPixel: async () => {},
  };
  let got;
  try {
    got = createBootStart(host).startLoc.name;
  } catch {
    got = false;
  }
  const country = id == null ? null : countryPixelOfId(id);
  const isle = id == null ? null : etherPlacePixelOfId(id);
  add('bootStart', [seat ?? null, region, loc, places, index, defaultOn, country, isle], got);
}
console.log(`dfo-ruleso g_boot: ${write('g_boot.json')} cases`);
