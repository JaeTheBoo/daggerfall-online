// The film: cut on the recording's bars, its narrator, its flight clear of the city it flies over, its last frame holding
// the whole continent, its morning; the city it draws being the game's own (the landmarks' builders, Daggerfall's arena
// where the game stands it, the streets off the baked set); the continent's field; the map's words; the build off the
// page's thread. The set itself is test/ui/intro5_set.test.js's. Mutants: tools/mutants/intro4.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync } from 'node:zlib';
import {
  CLOUD_REVEAL_TIME, THEME_ENTER_TIME, CREST_TIME, PAN_TIME, DISTRICTS_TIME, ASCENT_TIME, MAP_TIME, TITLE_IMPACT_TIME, TITLE_ENTER_TIME,
  LANDSCAPE_HOLD_TIME, INTRO_BAR_SECONDS, INTRO_NARRATION, INTRO_KEYS, introCameraAt, introFrameAt, introSunAt, introAtmosphereAt, introNarrationOpacity,
  OPENING_FADE_SECONDS, TITLE_HOLD_SECONDS, TITLE_READY_TIME,
} from '../../src/ui/intro/introCue.js';
import {
  buildIntroLandmarks, buildIntroBuildings, buildIntroTrees, buildIntroGround, introCityTransfers, buildIntroCity, introArena,
  towerProfile, INTRO_LANDMARKS, BUILDING_FLOATS, TREE_FLOATS,
} from '../../src/ui/intro/introCity.js';
import { decodeSet, setTreeAt, BLOCK_NEAR, BLOCK_COURT, GROUND_STREET, GROUND_STONE } from '../../src/ui/intro/introSet.js';
import {
  buildTamrielField, loadTamrielField, fillRing, pictureToFilm, isPictureTrace, INTRO_MAP_LABELS, IMPERIAL_CITY_AT, RELIEF_SEA, UNIT_M,
  SEA_LETTER, PROVINCE_LETTER, WORD_GAP,
} from '../../src/ui/intro/introTamriel.js';
import { PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { decodeRelief } from '../../src/world/tamriel/tamrielRelief.js';
import { RELIEF_DATA } from '../../src/world/tamriel/tamrielReliefData.js';
import { startIntroBuild } from '../../src/ui/intro/introBuild.js';
import * as CITY from '../../src/world/capitalImperial.js';
import { IMPERIAL, imperialArenaAt, imperialGeo } from '../../src/world/imperialCity.js';
import { PROVINCES, SEAS, provinceRings } from '../../src/world/tamriel/tamrielGeography.js';
import { lookAt, perspective, multiply } from '../../src/world/mat4.js';

const read = (p) => readFileSync(new URL('../../' + p, import.meta.url), 'utf8');
const RELIEF = decodeRelief(RELIEF_DATA);
const SET = decodeSet(new Uint8Array(gunzipSync(readFileSync(new URL('../../src/assets/intro/imperialSet.bin', import.meta.url)))));
const ARENA_BIN = new Uint8Array(readFileSync(new URL('../../vendor/daggerfall-arena/Models/864102.bin', import.meta.url)));

test('INTRO5: the film is cut on the owner’s phrase marks - bars 9, 17, 25 and 33 - and on the bar grid between them: the crest on bar 15, the dive on bar 21, the map’s words on bar 30; no white flash; the camera circles the crown from the crest, looking down on it', () => {
  assert.deepEqual([THEME_ENTER_TIME, PAN_TIME, ASCENT_TIME, TITLE_IMPACT_TIME], [16.941, 33.882, 50.824, 67.765]);
  assert.equal(INTRO_BAR_SECONDS, 16.941 / 8);
  for (const [at, bars] of [[THEME_ENTER_TIME, 8], [CREST_TIME, 14], [PAN_TIME, 16], [DISTRICTS_TIME, 20], [ASCENT_TIME, 24], [MAP_TIME, 29], [TITLE_IMPACT_TIME, 32]]) {
    assert.ok(Math.abs(at - bars * INTRO_BAR_SECONDS) < 0.002, `${at} starts bar ${bars + 1}`);
  }
  assert.ok(Math.abs(INTRO_BAR_SECONDS - 4 * 60 / 113.33) < 0.001, '113.33 beats a minute, four to the bar');
  // no white flash: nothing veils the opening shots, from the fade's end through the theme's entry
  for (let time = 0; time <= THEME_ENTER_TIME + 1; time += 0.1) assert.equal(introFrameAt(time).cloud, 0, `no veil at ${time.toFixed(1)} s`);
  // the keyed shots change on those landmarks, and the camera is at rest before the mark moves
  const keyTimes = INTRO_KEYS.map((k) => k[0]);
  for (const at of [CLOUD_REVEAL_TIME, CREST_TIME, PAN_TIME, DISTRICTS_TIME, ASCENT_TIME]) assert.ok(keyTimes.includes(at), `a key on ${at}`);
  // from the crest to the pan the camera circles the crown: always turning north round it, close to it, a little above
  // it and looking down on it
  const eye = (time) => introCameraAt(time).eye, apart = (a, b) => Math.hypot(...a.map((value, axis) => value - b[axis]));
  const bearingOf = (time) => { const [east, , south] = eye(time); return (Math.atan2(east, -south) * 180 / Math.PI + 360) % 360; };
  let lastBearing = bearingOf(CREST_TIME);
  for (let time = CREST_TIME + 0.25; time <= PAN_TIME; time += 0.25) {
    const bearing = bearingOf(time), [east, height, south] = eye(time);
    assert.ok(bearing > lastBearing, `still turning at ${time.toFixed(2)} s`);
    assert.ok(Math.hypot(east, south) < 800, `close to the crown at ${time.toFixed(2)} s`);
    const camera = introCameraAt(time), [aimEast, aimHeight, aimSouth] = camera.aim;
    const downDegrees = Math.atan2(height - aimHeight, Math.hypot(east - aimEast, south - aimSouth)) * 180 / Math.PI;
    assert.ok(downDegrees > 2 && downDegrees < 20, `looking down at a slight angle at ${time.toFixed(2)} s (${downDegrees.toFixed(1)} degrees)`);
    lastBearing = bearing;
  }
  assert.ok(bearingOf(PAN_TIME) - bearingOf(CREST_TIME) > 25, 'a real turn round the crown, not a drift');
  assert.ok(apart(eye(CREST_TIME + 0.05), eye(CREST_TIME - 0.05)) > 1, 'already moving as it reaches the crown');
  assert.ok(apart(eye(PAN_TIME + 3), eye(PAN_TIME)) > 300, 'then out across the city');
  assert.ok(LANDSCAPE_HOLD_TIME < TITLE_ENTER_TIME - 0.5);
  assert.deepEqual(introCameraAt(TITLE_IMPACT_TIME + 5), introCameraAt(LANDSCAPE_HOLD_TIME));
});

test('INTRO5: the narrator - nine lines in the player’s language, one at a time, readable, each over its own shot and clear of the mark (mutants: two lines at once; a line in English alone; the first line late)', () => {
  assert.equal(INTRO_NARRATION.length, 9);
  const cue = read('src/ui/intro/introCue.js');
  INTRO_NARRATION.forEach((line, index) => {
    assert.equal(line.key, `narration${index + 1}`);
    assert.match(cue, new RegExp(`t\\('menu\\.intro\\.${line.key}', '`), 'routed through the text core');
    assert.ok(line.start < line.up && line.up < line.out && line.out < line.end);
    const heldSeconds = line.out - line.up, charactersPerSecond = line.text.length / heldSeconds;
    assert.ok(heldSeconds >= 2.5, `${line.key} is up long enough to read`);
    assert.ok(charactersPerSecond <= 21, `${line.key} reads at ${charactersPerSecond.toFixed(1)} characters a second`);
    if (index > 0) assert.ok(INTRO_NARRATION[index - 1].end <= line.start, 'no two lines at once');
    assert.ok(line.end <= LANDSCAPE_HOLD_TIME, 'gone as the camera comes to rest, before the mark moves');
    const middle = introFrameAt((line.up + line.out) / 2);
    assert.deepEqual(middle.narration.filter((shown) => shown.opacity > 0).map((shown) => shown.key), [line.key]);
    assert.equal(introNarrationOpacity(line, (line.up + line.out) / 2), 1);
  });
  // each line over the shot it speaks of
  const lineNamed = (key) => INTRO_NARRATION.find((line) => line.key === key);
  assert.equal(lineNamed('narration1').start, OPENING_FADE_SECONDS, 'the first line as the fade from black ends');
  assert.equal(introFrameAt(OPENING_FADE_SECONDS).opening, 1);
  assert.ok(lineNamed('narration2').end <= CLOUD_REVEAL_TIME, 'the opening two lines over the approach on the lake');
  assert.ok(lineNamed('narration3').start > THEME_ENTER_TIME && lineNamed('narration3').end <= CREST_TIME, 'the Emperor over the climb up the Tower');
  assert.ok(Math.abs(lineNamed('narration4').start - 30) < 0.5 && lineNamed('narration4').start >= CREST_TIME && lineNamed('narration4').end <= PAN_TIME, 'peace ending at about 30 s, over the circle round the crown');
  assert.ok(Math.abs(lineNamed('narration5').start - 34) < 0.5, 'word from the west at about 34 s');
  assert.ok(lineNamed('narration7').up <= ASCENT_TIME && lineNamed('narration7').out >= ASCENT_TIME + 3, 'the power beneath the land, up as the ascent begins');
  assert.ok(lineNamed('narration9').start >= MAP_TIME, 'the last line over the map’s words');
  for (const time of [0, TITLE_IMPACT_TIME, 600]) assert.ok(introFrameAt(time).narration.every((shown) => shown.opacity === 0));
});

test('INTRO: the landed title holds alone a second before the menu, and the Imperial City’s name stands with no dot over it (mutants: the title not held; the dot back)', () => {
  assert.equal(TITLE_HOLD_SECONDS, 1);
  assert.ok(Math.abs(TITLE_READY_TIME - (TITLE_IMPACT_TIME + 1.35 + 1)) < 1e-9, 'the impact settles, then a second alone');
  assert.equal(introFrameAt(TITLE_READY_TIME - 0.5).ready, false, 'no menu while the title holds');
  assert.equal(introFrameAt(TITLE_READY_TIME).ready, true);
  assert.doesNotMatch(read('src/ui/intro/introScreen.js'), /data-kind=capital\][^{]*:before/, 'no mark drawn before the capital’s name');
});

/** How far out the Tower and the palace round its foot stand at a height (world/capitalImperial.js's measures). */
function towerRadius(y, I = IMPERIAL) {
  const T = I.tower, P = I.palace;
  if (y < P.pavilionH) return P.r1 / Math.cos(Math.PI / P.sides) + P.pavilionR + P.terrace;
  if (y < T.plinthH + T.domeH) return T.plinthR;
  if (y < T.galleryTop) return T.galleryR;
  if (y < T.crownTop) return T.crownR0;
  return y < T.spireTop ? T.crownR1 : 0;
}

test('INTRO5: every frame of the flight keeps clear of the city it flies over - the water, the Tower, the walls and their towers, the streets, the arena, the Temple', () => {
  const I = IMPERIAL, G = imperialGeo(), arena = imperialArenaAt();
  const tall = [[arena, 80, SET.arena[1] + 26], [G.temple, 160, I.temple.towerH + 30], [G.uniTower, 120, I.university.spireH], [G.prison, 160, I.prison.bastionH]];
  for (let i = 0; i <= Math.ceil(ASCENT_TIME * 60); i++) {
    const t = Math.min(ASCENT_TIME, i / 60), [x, y, z] = introCameraAt(t).eye, r = Math.hypot(x, z);
    assert.ok(y > 10, `above the water and the ground at ${t.toFixed(2)} s (${y.toFixed(1)} m)`);
    if (r < I.isle) assert.ok(y > 60, `over the isle's streets and trees at ${t.toFixed(2)} s (${y.toFixed(0)} m)`);
    assert.ok(y > I.tower.spireTop + 40 || r > towerRadius(y) + 120, `clear of the Tower at ${t.toFixed(2)} s (${r.toFixed(0)} m out at ${y.toFixed(0)} m)`);
    if (Math.abs(r - I.cityWall.r) < I.cityWall.watchR + 30) assert.ok(y > I.cityWall.watchH + 20, `over the city wall and its towers at ${t.toFixed(2)} s (${y.toFixed(0)} m)`);
    if (Math.abs(r - I.palaceWall.r) < 30) assert.ok(y > I.palaceWall.towerH + 20, `over the palace wall at ${t.toFixed(2)} s`);
    for (const [[px, pz], reach, h] of tall) if (Math.hypot(x - px, z - pz) < reach) assert.ok(y > h + 40, `over a landmark at ${t.toFixed(2)} s`);
  }
  // and the ascent never moves the eye more than a tenth of its height a frame
  let prev = introCameraAt(ASCENT_TIME).eye;
  for (let t = ASCENT_TIME + 1 / 60; t <= LANDSCAPE_HOLD_TIME; t += 1 / 60) {
    const eye = introCameraAt(t).eye;
    assert.ok(Math.hypot(...eye.map((v, k) => v - prev[k])) < Math.max(15, 0.1 * prev[1]), `a smooth climb at ${t.toFixed(2)} s`);
    prev = eye;
  }
});

test('INTRO5: the last frame holds the whole of Tamriel inside the letterbox, north up, on a wide screen and a narrow one', () => {
  for (const aspect of [16 / 9, 21 / 9, 4 / 3]) {
    const cam = introCameraAt(LANDSCAPE_HOLD_TIME, aspect);
    const vp = multiply(perspective(cam.fov, aspect, 1000, 4e7), lookAt(cam.eye, cam.aim, [0, 1, 0]));
    let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity;
    for (const p of provinceRings()) for (const ring of p.rings) for (const q of ring) {
      const [wx, wz] = pictureToFilm(q.x, q.y);
      const cx = vp[0] * wx + vp[8] * wz + vp[12], cy = vp[1] * wx + vp[9] * wz + vp[13], cw = vp[3] * wx + vp[11] * wz + vp[15];
      x0 = Math.min(x0, cx / cw); x1 = Math.max(x1, cx / cw); y0 = Math.min(y0, cy / cw); y1 = Math.max(y1, cy / cw);
    }
    assert.ok(x0 > -1 && x1 < 1 && y0 > -0.89 && y1 < 0.89, `all of the land in frame at ${aspect.toFixed(2)}: x ${x0.toFixed(2)}..${x1.toFixed(2)}, y ${y0.toFixed(2)}..${y1.toFixed(2)}`);
    assert.ok(x1 - x0 > 1.1, 'and filling it, not a speck in the middle');
    // north up: a point north of the land's middle stands higher on the screen than one south of it
    const n = pictureToFilm(170, 40), s = pictureToFilm(170, 160);
    const sy = ([wx, wz]) => (vp[1] * wx + vp[9] * wz + vp[13]) / (vp[3] * wx + vp[11] * wz + vp[15]);
    assert.ok(sy(n) > sy(s));
  }
});

test('INTRO5: the morning - night over the dark opening, the sun up as the mist breaks and climbing through the film; the windows go dark, the mist lifts, the map is inked last', () => {
  assert.ok(introSunAt(0).elevation < 0 && introSunAt(CLOUD_REVEAL_TIME - 1).elevation < 0.02);
  assert.ok(introSunAt(CLOUD_REVEAL_TIME + 0.5).elevation > 0);
  let last = -Infinity;
  for (let t = 0; t <= LANDSCAPE_HOLD_TIME; t += 0.25) { const e = introSunAt(t).elevation; assert.ok(e >= last - 1e-12, `the sun never sinks (${t})`); last = e; }
  const a0 = introAtmosphereAt(0), a1 = introAtmosphereAt(PAN_TIME), aEnd = introAtmosphereAt(LANDSCAPE_HOLD_TIME);
  assert.equal(a0.night, 1); assert.equal(a1.night, 0);
  assert.ok(a0.mist > 0.95 && a1.mist < 0.15);
  assert.ok(Math.abs(Math.hypot(...a1.sun) - 1) < 1e-9);
  assert.ok(a0.sunCol.every((v) => v < 0.05), 'no sunlight before the sun is up');
  assert.equal(introAtmosphereAt(MAP_TIME - 0.7).borders, 0); assert.equal(aEnd.borders, 1); assert.equal(aEnd.marker, 1);
  assert.ok(introAtmosphereAt(CREST_TIME).flare > 0.99 && introAtmosphereAt(CREST_TIME + 2).flare < 0.01, 'the flare is the crest’s');
  assert.ok(aEnd.clouds < a1.clouds, 'the clouds thin for the map');
});

test('INTRO5: the city in the film is the game’s own - every landmark built by the game’s builder, each vertex its own picture’s material, and Daggerfall’s arena after them', () => {
  assert.deepEqual(INTRO_LANDMARKS, [
    CITY.buildImperialTower, CITY.buildImperialPalace, CITY.buildPalaceWall, CITY.buildPalaceGardens, CITY.buildEmperorsTombs,
    CITY.buildCityWall, CITY.buildDistrictWalls, CITY.buildTempleOfTheOne, CITY.buildTalosStatue, CITY.buildNineDivines,
    CITY.buildImperialPrison, CITY.buildArcaneUniversity, CITY.buildWaterfront, CITY.buildTalosBridge,
  ]);
  const arena = introArena(ARENA_BIN, SET.arena);
  const L = buildIntroLandmarks(INTRO_LANDMARKS, [arena]);
  const meshes = [...INTRO_LANDMARKS.map((b) => b()), arena];
  assert.equal(L.positions.length, meshes.reduce((n, m) => n + m.positions.length, 0));
  assert.equal(L.indices.length, meshes.reduce((n, m) => n + m.indices.length, 0));
  let v = 0, i = 0;
  for (const m of meshes) {
    assert.deepEqual(L.positions.subarray(v * 3, v * 3 + m.positions.length), m.positions);
    for (const s of m.subMeshes) {
      for (let k = 0; k < s.primitiveCount * 3; k++) {
        const vi = m.indices[s.startIndex + k];
        assert.equal(L.indices[i + s.startIndex + k], vi + v);
        assert.equal(L.material[v + vi], s.textureRecord);
      }
    }
    v += m.positions.length / 3; i += m.indices.length;
  }
  // the arena stands in its own cell, on its ground, its bowl round the cell's middle
  const [ax, az] = imperialArenaAt();
  let lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < arena.positions.length; k += 3) for (let j = 0; j < 3; j++) { lo[j] = Math.min(lo[j], arena.positions[k + j]); hi[j] = Math.max(hi[j], arena.positions[k + j]); }
  assert.ok(Math.abs((lo[0] + hi[0]) / 2 - ax) < 12 && Math.abs((lo[2] + hi[2]) / 2 - az) < 12, `the arena's middle (${(lo[0] + hi[0]) / 2}, ${(lo[2] + hi[2]) / 2}) by its cell's (${ax}, ${az})`);
  assert.ok(lo[1] < 1 && lo[1] > -2 && hi[1] > 20 && hi[1] < 30, `the arena on its ground, ${hi[1].toFixed(1)} m tall`);
  assert.equal(introArena(null, SET.arena), null, 'no binary, no arena');
  // the lake's mirror reads the Tower's own profile
  const T = IMPERIAL.tower, prof = towerProfile();
  assert.deepEqual(prof[0], [0, T.plinthH, T.plinthR, T.plinthR]);
  assert.deepEqual(prof.at(-1), [T.crownTop, T.spireTop, T.crownR1, 0]);
  for (let k = 1; k < prof.length; k++) assert.equal(prof[k][0], prof[k - 1][1], 'the runs meet');
});

test('INTRO5: the streets - a block the flight passes low stands building by building, every other as the far view’s masses', () => {
  const { buildings, count, masses, plots } = buildIntroBuildings(SET);
  assert.equal(buildings.length, count * BUILDING_FLOATS);
  assert.equal(count, masses + plots);
  assert.equal(plots, SET.plots.count);
  let expectMasses = 0;
  for (let i = 0; i < SET.blocks.count; i++)
    if (!(SET.blocks.flags[i] & BLOCK_NEAR) && SET.blocks.h[i] > 0) expectMasses += SET.blocks.flags[i] & BLOCK_COURT ? 4 : 1;
  assert.equal(masses, expectMasses);
  assert.ok(plots > 30000 && masses > 50000, `${plots} buildings, ${masses} masses`);
  for (let k = 0; k < count; k++) {
    const b = buildings.subarray(k * BUILDING_FLOATS, (k + 1) * BUILDING_FLOATS);
    assert.ok(b[8] > 2 && b[8] < 60, `an eave of ${b[8]} m`);
    assert.ok(b[9] >= 0 && b[9] < 30 && (b[10] === 0 || b[10] === 1));
    assert.ok(b.subarray(0, 8).every((c) => Math.abs(c) < IMPERIAL.lake), 'on the isle or its quays');
  }
});

test('INTRO5: the trees stand on the set’s tiles, and the ground is its tiles one-hot with the streets’ paving marked', () => {
  const trees = buildIntroTrees(SET);
  assert.equal(trees.length % TREE_FLOATS, 0);
  let mask = 0;
  for (let j = -SET.treeR; j < SET.treeR; j++) for (let i = -SET.treeR; i < SET.treeR; i++) mask += setTreeAt(SET, i, j);
  assert.equal(trees.length / TREE_FLOATS, mask);
  assert.ok(mask > 100000, `${mask} trees`);
  // each set at most 1.5 m off its tile's centre, so it stands on its own tile
  for (let k = 0; k < trees.length; k += TREE_FLOATS * 97)
    assert.equal(setTreeAt(SET, Math.floor(trees[k] / SET.treeTile), Math.floor(trees[k + 1] / SET.treeTile)), 1, 'a tree on its tile');
  const { hot, street } = buildIntroGround(SET);
  for (let k = 0; k < SET.ground.length; k += 1013) {
    const c = SET.ground[k];
    assert.equal(street[k] > 0, c === GROUND_STREET);
    const sum = hot[k * 4] + hot[k * 4 + 1] + hot[k * 4 + 2] + hot[k * 4 + 3];
    assert.equal(sum, c === 4 ? 0 : 255, `tile ${k} (${c})`);
    if (c === GROUND_STREET || c === GROUND_STONE) assert.equal(hot[k * 4 + 3], 255);
  }
  const city = buildIntroCity({ set: SET, arenaBin: ARENA_BIN });
  assert.equal(new Set(introCityTransfers(city)).size, 8, 'every array its own buffer, all of them handed over');
  assert.equal(city.layout.groundN, SET.groundN);
  assert.deepEqual(city.layout.wall, [IMPERIAL.cityWall.r, IMPERIAL.cityWall.h]);
});

/** A trace on the picture's grid painted from the authored rings - a stand-in for the player's, which never ships. */
function ringTrace() {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  const idOf = Object.fromEntries(Object.entries(PROVINCE_OF_ID).map(([id, key]) => [key, Number(id)]));
  for (const p of provinceRings()) {
    const one = new Uint8Array(w * h);
    for (const r of p.rings) fillRing(one, w, h, r, 1, 1);
    for (let i = 0; i < one.length; i++) if (one[i]) { land[i] = 1; province[i] = idOf[p.key]; }
  }
  return { w, h, land, province };
}
/** How the field reads at each picture pixel's centre: its land against a mask, its provinces against a trace's. */
function agreement(f, land, province = null) {
  const px = f.w / 320, idOf = new Map(PROVINCES.map((p, k) => [p.key, k + 1]));
  let both = 0, either = 0, same = 0;
  for (let y = 0; y < 200; y++) for (let x = 0; x < 320; x++) {
    const i = y * 320 + x, j = Math.floor((y + 0.5) * px) * f.w + Math.floor((x + 0.5) * px);
    const a = land[i] > 0, b = f.rgba[j * 4 + 3] > 0;
    if (a || b) either++;
    if (a && b) { both++; if (province && idOf.get(PROVINCE_OF_ID[province[i]]) === f.province[j]) same++; }
  }
  return { land: both / either, province: province ? same / both : null };
}
/** The words stand right on a field: each province's on its own land, each sea's at sea, the Imperial City at its seat. */
function wordsStand(f) {
  const px = f.w / 320, at = ([ux, uy]) => Math.floor(uy * px) * f.w + Math.floor(ux * px);
  assert.deepEqual(f.labels.map((l) => [l.kind, l.name]), INTRO_MAP_LABELS.map((l) => [l.kind, l.name]), 'the same words, in the same order');
  f.labels.filter((l) => l.kind === 'province').forEach((l, k) => assert.equal(f.province[at(l.at)], k + 1, `${l.name}'s name on its own land`));
  for (const l of f.labels.filter((q) => q.kind === 'sea')) assert.equal(f.rgba[at(l.at) * 4 + 3], 0, `${l.name} at sea`);
  assert.deepEqual(f.labels.at(-1).at, [...IMPERIAL_CITY_AT]);
  assert.ok(f.rgba[at(IMPERIAL_CITY_AT) * 4 + 3] > 0, 'the Imperial City stands on land');
  // no sea's name meets a province's
  const provinces = f.labels.filter((l) => l.kind === 'province');
  for (const sea of f.labels.filter((q) => q.kind === 'sea'))
    for (const p of provinces) {
      const apart = Math.abs(sea.at[0] - p.at[0]) >= ((sea.name.length * SEA_LETTER + p.name.length * PROVINCE_LETTER) / 2) || Math.abs(sea.at[1] - p.at[1]) >= WORD_GAP;
      assert.ok(apart, `${sea.name} clear of ${p.name}`);
    }
}
/** Skyrim's highest land is white with snow. */
function snowOnSkyrim(f) {
  const k = PROVINCES.findIndex((p) => p.key === 'Skyrim') + 1;
  let top = -1;
  for (let i = 0; i < f.province.length; i++) if (f.province[i] === k && (top < 0 || f.rgba[i * 4 + 3] > f.rgba[top * 4 + 3])) top = i;
  assert.ok(f.rgba[top * 4 + 3] > 150 && [0, 1, 2].every((c) => f.rgba[top * 4 + c] > 180), `Skyrim's peak stands high and white (${f.rgba[top * 4 + 3]})`);
}

test('INTRO5: the continent from the player’s own trace - its land and its nine provinces to the trace’s pixel, smoothed between them, the heights the heightmap’s, the words where its land puts them', () => {
  const trace = ringTrace(), f = buildTamrielField({ w: 640, h: 400, trace, relief: RELIEF });
  assert.equal(f.traced, true);
  const a = agreement(f, trace.land, trace.province);
  assert.ok(a.land > 0.97, `the trace's land (${a.land.toFixed(3)})`);
  assert.ok(a.province > 0.99, `the trace's provinces (${a.province.toFixed(3)})`);
  wordsStand(f);
  snowOnSkyrim(f);
  assert.ok(f.border.some((v) => v === 255), 'the provinces’ borders are inked');
  // a trace that is not of the picture's grid is no trace
  assert.equal(isPictureTrace({ ...trace, w: 321 }), false);
  assert.equal(buildTamrielField({ w: 320, h: 200, trace: { w: 10, h: 10, land: new Uint8Array(100), province: new Uint8Array(100) }, relief: RELIEF }).traced, false);
});

test('INTRO5: the continent without a trace - the owner’s heightmap above its waterline, the rings’ provinces spread over its land, every province with land and every word where it stands; the heightmap’s data fetched as its own chunk', async () => {
  const f = buildTamrielField({ w: 640, h: 400, relief: RELIEF });
  assert.equal(f.traced, false);
  const cells = RELIEF, mask = new Uint8Array(320 * 200);
  for (let y = 0; y < 200; y++) for (let x = 0; x < 320; x++) mask[y * 320 + x] = cells[(y * 2 + 1) * 640 + x * 2 + 1] >= RELIEF_SEA ? 1 : 0;
  const a = agreement(f, mask);
  assert.ok(a.land > 0.95, `the heightmap's land (${a.land.toFixed(3)})`);
  wordsStand(f);
  snowOnSkyrim(f);
  const once = buildTamrielField({ w: 320, h: 200, relief: RELIEF }), again = buildTamrielField({ w: 320, h: 200, relief: RELIEF });
  assert.throws(() => buildTamrielField({ w: 320, h: 200 }), /heightmap/, 'no field without the heightmap’s cells');
  assert.deepEqual((await loadTamrielField()).rgba, buildTamrielField({ relief: RELIEF }).rgba, 'the loader’s continent is the shipped cells’');
  assert.deepEqual(again.rgba, once.rgba, 'the same continent every boot');
  // the scanline fill: a square ring fills exactly its texels
  const out = new Uint8Array(16);
  fillRing(out, 4, 4, [{ x: 1, y: 1 }, { x: 3, y: 1 }, { x: 3, y: 3 }, { x: 1, y: 3 }], 7, 1);
  assert.deepEqual(Array.from(out), [0, 0, 0, 0, 0, 7, 7, 0, 0, 7, 7, 0, 0, 0, 0, 0]);
});

test('INTRO5: the continent without a trace - an island is its island ring’s, all its land named, the borders settled on the ridges between the rings’ provinces, and a sea named where the game names it', async () => {
  const f = buildTamrielField({ w: 640, h: 400, relief: RELIEF }), w = 640, h = 400;
  const cell = (i) => RELIEF[Math.floor(((Math.floor(i / w) + 0.5) / 2) * 2) * 640 + Math.floor((((i % w) + 0.5) / 2) * 2)];
  for (let i = 0; i < w * h; i++) if (f.rgba[i * 4 + 3] > 0) assert.ok(f.province[i] > 0, `land texel ${i} named`);
  // the heightmap's Summerset and its eastern isles, which Valenwood's mainland ring reaches over the strait
  const sumurset = PROVINCES.findIndex((p) => p.key === 'Sumurset') + 1;
  for (const [ux, uy] of [[45, 150], [88, 150], [80, 132], [80, 172]]) assert.equal(f.province[Math.floor(uy * 2) * w + Math.floor(ux * 2)], sumurset, `Summerset at ${ux}, ${uy}`);
  // the inked borders stand higher than the rings' own lines: a front climbs slowly, so two meet on the ridge
  const ring = new Uint8Array(w * h);
  provinceRings().forEach((p, k) => p.rings.forEach((r) => fillRing(ring, w, h, r, k + 1, 2)));
  let inked = 0, inkedN = 0, ruled = 0, ruledN = 0;
  for (let i = 0; i < w * h - w - 1; i++) {
    if (f.border[i] === 255) { inked += cell(i); inkedN++; }
    const meets = ring[i] && ((ring[i + 1] && ring[i + 1] !== ring[i]) || (ring[i + w] && ring[i + w] !== ring[i]));
    if (meets && cell(i) >= RELIEF_SEA) { ruled += cell(i); ruledN++; }
  }
  assert.ok(inked / inkedN > ruled / ruledN + 2, `the borders on the ridges (${(inked / inkedN).toFixed(1)} against ${(ruled / ruledN).toFixed(1)})`);
  // a sea's name starts where the game names its water and stays near it; the loader gives the game's own
  const abecean = (field) => field.labels.find((l) => l.name === 'Abecean Sea').at;
  const moved = abecean(buildTamrielField({ w: 640, h: 400, relief: RELIEF, namedWaters: [{ name: 'Abecean Sea', at: [70, 190] }] }));
  assert.ok(Math.hypot(moved[0] - 70, moved[1] - 190) <= 15, `the Abecean named at its water (${moved})`);
  const { NAMED_WATERS } = await import('../../src/world/tamriel/tamrielWaters.js');
  const game = NAMED_WATERS.find((water) => water.name === 'Abecean Sea').at, loaded = abecean(await loadTamrielField());
  assert.ok(Math.hypot(loaded[0] - game[0], loaded[1] - game[1]) <= 15, `the loader names the Abecean where the game does (${loaded})`);
});

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_MAP = !!ARENA2 && ['TAMRIEL2.IMG', 'TMAP00I0.IMG', 'ART_PAL.COL'].every((n) => existsSync(join(ARENA2, n)));
test('INTRO5 with ARENA2: on the freeware’s own map the film’s continent is the trace’s, and the continent drawn without one stands near it', { skip: HAVE_MAP ? false : 'ARENA2_PATH not set' }, async () => {
  const bytes = (n) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), n)));
  const { DFPalette } = await import('../../src/formats/dfPalette.js');
  const { preloadTamrielTrace } = await import('../../src/ui/tamrielTrace.js');
  const pal = new DFPalette(); pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const traced = agreement(buildTamrielField({ w: 640, h: 400, trace, relief: RELIEF }), trace.land, trace.province);
  assert.ok(traced.land > 0.98 && traced.province > 0.99, `the trace's map (${traced.land.toFixed(3)}, ${traced.province.toFixed(3)})`);
  const bare = agreement(buildTamrielField({ w: 640, h: 400, relief: RELIEF }), trace.land, trace.province);
  assert.ok(bare.land > 0.86 && bare.province > 0.83, `the heightmap's coast near the map's (${bare.land.toFixed(3)}, ${bare.province.toFixed(3)})`);
});

test('INTRO4: the map’s words are the geography’s own - the nine provinces at their labels, the seas, and the Imperial City where the film’s city stands', () => {
  const provinces = INTRO_MAP_LABELS.filter((l) => l.kind === 'province'), seas = INTRO_MAP_LABELS.filter((l) => l.kind === 'sea');
  assert.deepEqual(provinces.map((l) => [l.name, ...l.at]), PROVINCES.map((p) => [p.name, ...p.label]));
  assert.deepEqual(seas.map((l) => l.name), SEAS.map((s) => s.name));
  const capital = INTRO_MAP_LABELS.filter((l) => l.kind === 'capital');
  assert.deepEqual(capital.map((l) => l.name), ['Imperial City']);
  assert.deepEqual(pictureToFilm(...capital[0].at), [0, 0], 'the film’s city is at the map’s point');
  assert.ok(Math.abs(UNIT_M - 15360) < 1e-6, 'a picture unit is 18.75 of the Bay\u2019s 819.2 m pixels');
  const screen = read('src/ui/intro/introScreen.js');
  assert.match(screen, /const map = make\(doc, 'div', 'intro-map'\); map\.setAttribute\('aria-hidden', 'true'\);/);
  assert.match(screen, /narrationLine\.textContent = INTRO_NARRATION\.find\(\(n\) => n\.key === line\.key\)\.text;/);
  assert.match(screen, /landscape\.mapLabels\?\.forEach\(\(entry, k\) => \{ if \(labels\[k\]\) labels\[k\]\.at = \[\.\.\.pictureToFilm\(entry\.at\[0\], entry\.at\[1\]\)\]; \}\);/, 'the words move to where the continent that arrived puts them');
});

/** A fake worker: what it posts, when asked. */
function fakeWorker(script) {
  const w = { terminated: false, posted: [], onmessage: null, onerror: null };
  w.postMessage = (m) => { w.posted.push(m); queueMicrotask(() => script(w)); };
  w.terminate = () => { w.terminated = true; };
  return w;
}

test('INTRO4: the build - the worker’s city then its continent; a worker that fails, errors or cannot start falls back to this thread; a disposed build answers nothing', async () => {
  let worker = null;
  const ok = startIntroBuild({ factory: () => (worker = fakeWorker((w) => { w.onmessage({ data: { t: 'city', city: 'C' } }); w.onmessage({ data: { t: 'field', field: 'F' } }); })), here: () => { throw new Error('not on this thread'); } });
  assert.equal(await ok.city, 'C'); assert.equal(await ok.field, 'F');
  assert.deepEqual(worker.posted, [{ t: 'build' }]); assert.equal(worker.terminated, true, 'let go once the continent is in');
  const here = async () => ({ loadIntroCity: async () => 'c', loadTamrielField: async () => 'f' });
  const noWorker = startIntroBuild({ factory: () => { throw new Error('no Worker'); }, here });
  assert.deepEqual([await noWorker.city, await noWorker.field], ['c', 'f']);
  const errs = startIntroBuild({ factory: () => fakeWorker((w) => w.onmessage({ data: { t: 'error', message: 'x' } })), here });
  assert.deepEqual([await errs.city, await errs.field], ['c', 'f']);
  const half = startIntroBuild({ factory: () => fakeWorker((w) => { w.onmessage({ data: { t: 'city', city: 'C' } }); w.onerror({ preventDefault() {} }); }), here });
  assert.deepEqual([await half.city, await half.field], ['C', 'f'], 'the worker’s city kept, the continent built here');
  let settled = false;
  const gone = startIntroBuild({ factory: () => fakeWorker(() => {}), here });
  gone.city.then(() => { settled = true; }); gone.dispose();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(settled, false);
});
