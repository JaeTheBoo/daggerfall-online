// AUDIT TESA II (lane G) - the zones past the Bay: Vvardenfell's lowland hearts about Red Mountain's own summit and the
// Grazelands (G6, L25); a zone's border bending through the trace's province border (J4). Where ARENA2_PATH names the data,
// on the lore land over the player's own Bay. bible/03-World/Tamriel-Biomes.md.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';
import {
  BIOMES, BIOME_WANDER, BORDER_LOOK, CITY_GROUND, biomeAtPicture, heartsAnchor, standSeeds, wanderPoint,
} from '../../src/world/tamriel/tamrielBiomes.js';
import { MOUNTAIN_RANGES } from '../../src/world/tamriel/tamrielGeography.js';
import { setTamrielTrace, provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, PICTURE_W, PICTURE_H } from '../../src/world/tamriel/tamrielFrame.js';
import { namedSummit, RELIEF_SCALE } from '../../src/world/tamriel/tamrielRelief.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';

const zone = (key) => BIOMES.find((b) => b.key === key);
const RED = MOUNTAIN_RANGES.find((m) => m.name === 'Red Mountain');
const spineMiddle = (r) => [r.pts.reduce((a, p) => a + p[0], 0) / r.pts.length, r.pts.reduce((a, p) => a + p[1], 0) / r.pts.length];

/** Morrowind as one box of land (picture 167..267 x 68..158), its relief a plain at 20 and Red Mountain's cone at (199.5, 106.5). */
function morrowind({ relief = true } = {}) {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 68; y < 158; y++) for (let x = 167; x < 267; x++) { land[y * w + x] = 1; province[y * w + x] = 4; }
  if (!relief) return { w, h, land, province };
  const s = RELIEF_SCALE, cells = new Uint8Array(w * s * h * s);
  for (let j = 0; j < h * s; j++) for (let i = 0; i < w * s; i++) {
    const px = (i + 0.5) / s, py = (j + 0.5) / s;
    if (land[Math.floor(py) * w + Math.floor(px)]) cells[j * w * s + i] = Math.max(20, Math.round(120 - 8 * Math.hypot(px - 199.5, py - 106.5)));
  }
  return { w, h, land, province, relief: cells };
}

test('AUDIT TESA II G6/L25: Vvardenfell\'s lowland hearts stand about Red Mountain\'s own summit - the relief\'s where it stands, the authored spine\'s middle else: the Ashlands north and west of it, the Grazelands north-east, the Bitter Coast south-west; the Grazelands a grass plain under a warm sky (mutants: the hearts unread; the anchor the spine\'s on the relief; the offsets dropped)', () => {
  const ash = zone('morrowindAshlands'), graze = zone('morrowindGrazelands'), bitter = zone('morrowindBitterCoast');
  assert.deepEqual([ash.hearts.range, ash.hearts.at], ['Red Mountain', [[0, -11], [-11, -1]]]);
  assert.deepEqual([graze.hearts.range, graze.hearts.at, graze.places.length, graze.seeds.length], ['Red Mountain', [[8.5, -8.5]], 1, 1]);   // its one city Firewatch, its hearts about the cone
  assert.deepEqual([bitter.hearts.range, bitter.hearts.at], ['Red Mountain', [[-8.5, 8.5], [-2.5, 11]]]);
  assert.deepEqual(ash.places, ['Ald\'ruhn', 'Gnisis'], 'Ald\'ruhn and Gnisis the Ashlands\' cities');
  assert.deepEqual([graze.province, graze.climate, graze.air, !!graze.jungle, !!graze.peaks], ['Morrowind', CLIMATES.Woodlands, CLIMATES.Subtropical, false, false], 'the Grazelands: turf and few trees under a warm sky');
  const stoodOf = (key) => [...standSeeds().get('Morrowind')].filter(([b, , , city]) => b.key === key && !city).map(([, x, y]) => [x, y]);
  try {
    // the land in one box, no relief: about the authored spine's middle
    setTamrielTrace(morrowind({ relief: false }));
    const [mx, my] = spineMiddle(RED);
    assert.deepEqual(heartsAnchor('Morrowind', 'Red Mountain'), [mx, my]);
    assert.deepEqual(stoodOf('morrowindGrazelands'), [[mx + 8.5, my - 8.5]]);
    assert.deepEqual(stoodOf('morrowindAshlands'), [[mx, my - 11], [mx - 11, my - 1]]);
    // the relief standing: about its summit (the cone at 199.5, 106.5 - south-west of the spine)
    setTamrielTrace(morrowind());
    const s = namedSummit('Morrowind', 'Red Mountain', RED.pts);
    assert.ok(Math.hypot(s[0] - 199.5, s[1] - 106.5) < 1, `the summit (${s})`);
    assert.deepEqual(heartsAnchor('Morrowind', 'Red Mountain'), s);
    assert.deepEqual(stoodOf('morrowindGrazelands'), [[s[0] + 8.5, s[1] - 8.5]]);
    assert.deepEqual(stoodOf('morrowindBitterCoast'), [[s[0] - 8.5, s[1] + 8.5], [s[0] - 2.5, s[1] + 11]]);
    assert.equal(biomeAtPicture('Morrowind', s[0] + 8.5, s[1] - 11)?.key, 'morrowindGrazelands', 'north-east of the cone, the Grazelands');
    assert.equal(biomeAtPicture('Morrowind', s[0] - 1, s[1] - 14.5)?.key, 'morrowindAshlands', 'north of it, the Ashlands');
    assert.equal(biomeAtPicture('Morrowind', s[0] - 14.5, s[1] - 1)?.key, 'morrowindAshlands', 'west of it, the Ashlands');
    assert.equal(biomeAtPicture('Morrowind', s[0] - 11, s[1] + 11)?.key, 'morrowindBitterCoast', 'south-west, the Bitter Coast');
  } finally { setTamrielTrace(null); }
});

/** Cyrodiil (x < 200) and Morrowind (x >= 200) side by side over picture 120..300 x 60..180, one straight border. */
function border() {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 60; y < 180; y++) for (let x = 120; x < 300; x++) { land[y * w + x] = 1; province[y * w + x] = x < 200 ? 9 : 4; }
  return { w, h, land, province };
}

test('AUDIT TESA II J4: near a border a point looks across - along its wander, the wander turned a quarter and reversed, as deep as BORDER_LOOK says - and the nearer country\'s heart takes it across, so the zones\' edge bends through a straight province border; never farther than the wander reaches, and never over a city\'s own ground (mutants: the border unread; the neighbour\'s seeds unread; the neighbour\'s peaks unread; the wander alone)', () => {
  const reach = BIOME_WANDER.reduce((a, o) => a + o.amp, 0);
  assert.deepEqual(BORDER_LOOK, { least: 0.35, cell: 2.5 });
  try {
    setTamrielTrace(border());
    let crossed = 0, cyrOnMw = 0, wanderHome = 0;
    const rowDepths = new Map();   // each row's deepest cross, by how many rows reach it
    for (let y = 62.5; y < 178; y += 0.5) {
      let deepest = 0;
      for (let x = 182.25; x < 218; x += 0.5) {
        const own = provinceKeyAt(x, y), z = biomeAtPicture(own, x, y);
        if (z.province === own) continue;
        crossed++;
        if (z.province === 'Imperial') cyrOnMw++;
        assert.ok(Math.abs(x - 200) <= reach, `a cross ${Math.abs(x - 200).toFixed(2)} from the border at ${x}, ${y} - past the wander's reach`);
        const [wx, wy] = wanderPoint(x, y);
        if (provinceKeyAt(wx, wy) === own) wanderHome++;
        deepest = Math.max(deepest, Math.abs(x - 200));
      }
      if (deepest) rowDepths.set(deepest, (rowDepths.get(deepest) ?? 0) + 1);
    }
    assert.ok(crossed > 20, `the border crossed (${crossed})`);
    assert.ok(wanderHome > 0, `crossed where the wander itself stays home (${wanderHome})`);
    // the depth changes along the border, so the edge is no straight line beside it: the commonest depth and the one
    // next to it hold at most three quarters of the rows crossed
    const rows = [...rowDepths.values()].reduce((a, n) => a + n, 0);
    const commonest = [...rowDepths].sort((a, b) => b[1] - a[1])[0][0];
    const rowsAt = (d) => rowDepths.get(d) ?? 0;
    const nearCommonest = rowsAt(commonest) + Math.max(rowsAt(commonest - 0.5), rowsAt(commonest + 0.5));
    assert.ok(nearCommonest <= rows * 0.75, `the cross's depth varies along the border (${[...rowDepths].sort((a, b) => a[0] - b[0]).map(([d, n]) => `${d}:${n}`)})`);
    assert.ok(cyrOnMw > 0, 'Cyrodiil\'s zones over Morrowind\'s side');
    // a city's own ground holds: within CITY_GROUND of a stood city its own zone, whatever the wander says
    for (const [p, list] of standSeeds()) {
      for (const [b, sx, sy, city] of list) {
        if (!city) continue;
        for (const [dx, dy] of [[0, 0], [CITY_GROUND * 0.7, 0], [0, -CITY_GROUND * 0.7]]) {
          if (provinceKeyAt(sx + dx, sy + dy) !== p) continue;
          assert.equal(biomeAtPicture(p, sx + dx, sy + dy), b, `${b.key}'s city ground`);
        }
      }
    }
  } finally { setTamrielTrace(null); }
});

test('AUDIT TESA II with ARENA2: on the lore land Red Mountain stands ringed by the Ashlands (where it stood ringed by the Bitter Coast\'s swamp and Stonefalls, none of the Ashlands), the Grazelands north-east of it; and the jungle\'s edge runs straight along a province border for no more than 4 picture units (it ran 7 - 89 km at x 214)', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  try {
    const s = namedSummit('Morrowind', 'Red Mountain', RED.pts);
    const red = [], ring = new Map();
    for (let y = s[1] - 14; y < s[1] + 14; y += 0.25) for (let x = s[0] - 14; x < s[0] + 14; x += 0.25) if (biomeAtPicture('Morrowind', x, y)?.key === 'morrowindRedMountain') red.push([x, y]);
    let n = 0;
    for (let y = s[1] - 18; y < s[1] + 18; y += 0.25) for (let x = s[0] - 18; x < s[0] + 18; x += 0.25) {
      if (provinceKeyAt(x, y) !== 'Morrowind') continue;
      const k = biomeAtPicture('Morrowind', x, y)?.key;
      if (k === 'morrowindRedMountain' || !red.some(([qx, qy]) => Math.hypot(qx - x, qy - y) <= 3)) continue;
      n++; ring.set(k, (ring.get(k) ?? 0) + 1);
    }
    assert.ok((ring.get('morrowindAshlands') ?? 0) / n > 0.3, `the Ashlands about Red Mountain (${[...ring].map(([k, v]) => `${k} ${(100 * v / n).toFixed(0)}%`)})`);
    assert.ok((ring.get('morrowindGrazelands') ?? 0) > 0, 'the Grazelands beside it');
    const [gx, gy] = [...standSeeds().get('Morrowind')].find(([b]) => b.key === 'morrowindGrazelands').slice(1);
    assert.ok(gx > s[0] && gy < s[1], `the Grazelands' heart north-east of the summit (${gx}, ${gy})`);
    // J4: the longest run of picture units along one straight province border with a jungle zone on one side and another
    // province's non-jungle land on the other
    const at = (x, y) => { const k = provinceKeyAt(x + 0.5, y + 0.5); return k ? { k, j: !!biomeAtPicture(k, x + 0.5, y + 0.5)?.jungle } : null; };
    let longest = 0;
    for (const vertical of [true, false]) {
      for (let a = 1; a < (vertical ? PICTURE_W : PICTURE_H); a++) {
        let run = 0;
        for (let b = 0; b < (vertical ? PICTURE_H : PICTURE_W); b++) {
          const p = vertical ? at(a - 1, b) : at(b, a - 1), q = vertical ? at(a, b) : at(b, a);
          run = p && q && p.k !== q.k && p.j !== q.j ? run + 1 : 0;
          longest = Math.max(longest, run);
        }
      }
    }
    assert.ok(longest <= 4, `the jungle's edge straight along a province border for ${longest} picture units`);
  } finally { setTamrielTrace(null); setTamrielFit(null); }
});

test('AUDIT TESA II G10: the canopy\'s field keeps its own small cap of pixels past the Bay - it reads the eye\'s 3x3 alone - where the jungle\'s keeps JUNGLE_BEYOND_MAX (the two had held up to about 90 MB between them); a drop is read again, the same (mutants: the canopy\'s cap the jungle\'s)', async () => {
  const { JUNGLE_CANOPY } = await import('../../src/world/jungle/jungleCanopy.js');
  const { JUNGLE_BEYOND_MAX, jungleField } = await import('../../src/world/jungle/jungleRegion.js');
  assert.equal(JUNGLE_CANOPY.fieldMax, 16384);
  assert.ok(JUNGLE_CANOPY.fieldMax * 64 === JUNGLE_BEYOND_MAX, 'a sixty-fourth of the jungle\'s');
  assert.match(readFileSync(new URL('../../src/scenes/jungleHost.js', import.meta.url), 'utf8'),
    /canopyField \?\?= jungleField\(\{ width: mapWidth, height: mapHeight, insideAt: \(\) => false, beyond: canopyAt, beyondMax: JUNGLE_CANOPY\.fieldMax \}\)/);
  // a capped field answers as an uncapped one
  const beyond = (x, y) => (x * 7 + y * 3) % 11 < 4;
  const small = jungleField({ width: 10, height: 10, insideAt: () => false, beyond, beyondMax: 64 }), big = jungleField({ width: 10, height: 10, insideAt: () => false, beyond });
  for (let y = 20; y < 40; y++) for (let x = 20; x < 40; x++) assert.equal(small.at(x, y), big.at(x, y));
});
