// world/tamriel/skyrimAurora.js (crates/dfo-rulesv aurora_sky): the nights' rolls and swell, the dark by the sun, the
// cover's share, Skyrim's rows, a sea pixel's sky, the latitude, auroraSky and auroraTarget, on the land the page boots
// with (the authored shape: no trace installed). The land's answers the Rust reads are written beside the cases: the
// province under every half-cell of the picture (one letter each), and per pixel case its theatre, its picture point
// and every probe its sea scan makes, so the Rust answers through the same land.
const src = '../../../src/';
const A = await import(`${src}world/tamriel/skyrimAurora.js`);
const { provinceKeyAt } = await import(`${src}world/tamriel/tamrielLand.js`);
const { bayToPicture, inBay, PICTURE_W, PICTURE_H } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { theatreAt, THEATRE_KEYS } = await import(`${src}world/worldWide/worldGrid.js`);
const { rulesvCases, mulberry32 } = await import('./cases.mjs');
const c = rulesvCases();

// the land: THEATRE_KEYS' index + 1 a letter ('a' sea), on the half grid skyrimRows scans
const letter = (k) => String.fromCharCode(97 + (k === null ? 0 : THEATRE_KEYS.indexOf(k) + 1));
let grid = '';
for (let y = 0.25; y < PICTURE_H; y += 0.5) for (let x = 0.25; x < PICTURE_W; x += 0.5) grid += letter(provinceKeyAt(x, y));
c.add('land', [PICTURE_W, PICTURE_H, THEATRE_KEYS], grid);
c.add('skyrimRows', [], A.skyrimRows());

const rnd = mulberry32(0xa0a0);
for (let n = 0; n < 300; n++) {
  const m = Math.floor(rnd() * 3 * 1440 * 40) + (rnd() < 0.1 ? -5000 : 0) + (rnd() < 0.3 ? 0.5 : 0);
  c.add('night', [m], { night: A.auroraNight(m), base: A.auroraNightBase(A.auroraNight(m)), strength: A.auroraNightStrength(m), dark: A.auroraDark(m) });
}
for (const cover of [NaN, -1, 0, 0.32, 0.35, 0.45, 0.55, 0.6, 0.7, 0.9, 0.94, 1, 2]) for (const decks of [false, true]) c.add('clear', [cover, decks], A.auroraClear(cover, decks));
for (const [n, s] of [[0, 0], [1, 0x51a7], [-3, 7], [123456, 0x5e11], [2 ** 31, 1]]) c.add('roll', [n, s], A.auroraRoll(n, s));

const seaScan = (px, py) => theatreAt(px, py) < 0 && !inBay(px, py);
// the pixels: the Bay, Skyrim's edges and coast, the seas past it, far off the grid
const pixels = [];
for (let i = 0; i < 160; i++) pixels.push([Math.floor(-3000 + rnd() * 9000), Math.floor(-3000 + rnd() * 6000)]);
for (let i = 0; i < 120; i++) pixels.push([Math.floor(200 + rnd() * 1400), Math.floor(-1600 + rnd() * 1500)]);
for (let i = 0; i < 220; i++) pixels.push([Math.floor(900 + rnd() * 2600), Math.floor(-700 + rnd() * 1200)]);
pixels.push([500, 250], [0, 0], [-99999, 5], [700, -900], [1200, -1200]);
for (const [px, py] of pixels) {
  // the probes a sea scan makes in the JS's ring order, a letter each, and the last probe's point (the hit's)
  let probes = '';
  let last = null;
  const [cx, cy] = bayToPicture(px + 0.5, py + 0.5);
  let found = false;
  if (seaScan(px, py)) for (let r = 0.5; r <= A.AURORA_DIALS.seaReach && !found; r += 0.5)
    for (let i = -r; i <= r && !found; i += 0.5)
      for (const [x, y] of [[cx + i, cy - r], [cx + i, cy + r], [cx - r, cy + i], [cx + r, cy + i]]) {
        const k = provinceKeyAt(x, y);
        probes += letter(k);
        last = [x, y];
        if (k !== null) {
          found = true;
          break;
        }
      }
  const minuteOfDay = Math.floor(rnd() * 1440);
  const skyMinutes = Math.floor(rnd() * 1440 * 30);
  const cover = [0, 0.32, 0.55, 0.7, 0.94][Math.floor(rnd() * 5)];
  const nightSky = rnd() < 0.9;
  const decks = rnd() < 0.3;
  const at = { px, py, minuteOfDay, skyMinutes, cover, nightSky, decks };
  c.add('pixel', [at, theatreAt(px, py), [cx, cy], probes, last], {
    theatre: A.skyTheatreAt(px, py),
    lat: A.auroraLatitude(px, py),
    sky: A.auroraSky(at),
    target: A.auroraTarget(at),
  });
}
console.log(`c_aurora.json: ${c.write('c_aurora.json')} cases`);
