// A lane past the Bay whose way crosses a cape the picture's squares hide sails round it a map pixel at a time, and the
// way is pulled taut (src/scenes/naval/worldLanes.js pixelLeg, mendLegs, tighten). Each pin fails under its own
// mutation (tools/mutants/lanemend.json).
import '../../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { pixelLeg, mendLegs, sailablePixel, tighten, MEND_PAD_PX } from '../../../src/scenes/naval/worldLanes.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { holdsLine } from '../../../src/systems/naval/seaLanes.js';
import { NATIVE_PIXEL } from '../../../src/systems/seaRaiders.js';

/** A map pixel's centre in native units. @param {number} x @param {number} y */
const centre = (x, y) => ({ x: (x + 0.5) * NATIVE_PIXEL, z: (499 - y + 0.5) * NATIVE_PIXEL });
/** The map pixel a native point stands in. @param {{ x: number, z: number }} p */
const pixelOf = (p) => [Math.floor(p.x / NATIVE_PIXEL), 499 - Math.floor(p.z / NATIVE_PIXEL)];

/**
 * A sea south of the Bay's map (rows 600 and on, so never the Bay's own water): the readers a lane's mend asks.
 * @param {(x: number, y: number) => boolean} water a map pixel's water
 */
function seaOf(water) {
  const waterNative = (/** @type {number} */ x, /** @type {number} */ z) => water(...pixelOf({ x, z }));
  return {
    wetPixel: water,
    wet: (/** @type {{ x: number, z: number }} */ p) => water(...pixelOf(p)),
    holds: (/** @type {{ x: number, z: number }} */ a, /** @type {{ x: number, z: number }} */ b) =>
      holdsLine(a, b, waterNative),
  };
}

/** Whether two native points are one. @param {{ x: number, z: number }} p @param {{ x: number, z: number }} q */
const same = (p, q) => p.x === q.x && p.z === q.z;

/** Whether every leg of `way` holds to the water and every point stands on it. */
function sails(way, sea) {
  for (let i = 0; i < way.length; i++) {
    if (!sea.wet(way[i])) return false;
    if (i && !sea.holds(way[i - 1], way[i])) return false;
  }
  return true;
}

// a cape running south from row 600 down column 130 to row `tip`, open sea all round within the box
const cape = (tip) => (x, y) => x >= 100 && x <= 160 && y >= 600 && y <= 660 && !(x === 130 && y <= tip);
const TRACE = { w: 1, h: 1, land: new Uint8Array(1) };

afterEach(() => setTamrielFit(null));

test('THE MEND (pixelLeg): a leg across a cape sails round its tip a map pixel at a time, straightened, every leg on the water; none where the way round runs past MEND_PAD_PX, nor through a corner where two dry pixels meet, nor from a dry pixel (mutants: the box unbounded; the corner cut; the ends unasked; the way unstraightened)', () => {
  const sea = seaOf(cape(615));
  const a = centre(120, 605),
    b = centre(140, 605);
  assert.equal(sea.holds(a, b), false, 'the straight leg crosses the cape');
  const way = pixelLeg(a, b, sea.wetPixel);
  assert.ok(way, 'a way round');
  assert.deepEqual(way.at(-1), b, 'to the far point');
  assert.ok(sails([a, ...way], sea), 'every leg on the water');
  assert.ok(way.slice(0, -1).every((p) => pixelOf(p)[1] > 605 && pixelOf(p)[1] <= 617), 'round the tip and no farther');
  assert.ok(way.length <= 4, `straightened: ${way.length} points`);
  // the tip past the box: its way round runs farther than MEND_PAD_PX below the leg
  assert.ok(640 - 605 > MEND_PAD_PX);
  assert.equal(pixelLeg(a, b, seaOf(cape(640)).wetPixel), null, 'no way within the box');
  // two waters that meet at a corner alone
  const corner = seaOf((x, y) => (x <= 129 && y >= 600 && y <= 619) || (x >= 130 && x <= 160 && y >= 620 && y <= 660));
  assert.equal(pixelLeg(centre(120, 610), centre(140, 630), corner.wetPixel), null, 'no corner cut past land');
  // a start on the cape's own land
  assert.equal(pixelLeg(centre(130, 605), b, sea.wetPixel), null, 'no way from dry land');
});

test('THE MEND (mendLegs): a way\'s leg across a cape is sailed round it, a point on the cape\'s land passed by on to the next a way reaches, and a leg no way mends left as it stood (mutants: a leg\'s ends unasked; the reach one point; the unmended leg dropped)', () => {
  const sea = seaOf(cape(615));
  const a = centre(120, 605),
    b = centre(140, 605),
    c = centre(150, 640);
  const round = mendLegs([a, b, c], sailablePixel(TRACE, sea.wet), null);
  assert.ok(sails(round, sea), 'every leg on the water');
  assert.deepEqual(round[0], a);
  assert.ok(round.some((p) => same(p, b)) && same(round.at(-1), c), 'the way\'s own points kept');
  // a point on the cape: each leg to it holds (holdsLine asks no leg's ends) but the point is land
  const onCape = centre(130, 605);
  assert.ok(sea.holds(a, onCape) && sea.holds(onCape, b) && !sea.wet(onCape));
  const past = mendLegs([a, onCape, b], sailablePixel(TRACE, sea.wet), null);
  assert.ok(!past.some((p) => same(p, onCape)), 'the cape\'s point passed by');
  assert.ok(sails(past, sea), 'every leg on the water');
  // the far point in a water of its own: no mend, the leg stands
  const apart = seaOf((x, y) => cape(615)(x, y) || (x === 300 && y === 605));
  const far = centre(300, 605);
  const left = mendLegs([a, far], sailablePixel(TRACE, apart.wet), null);
  assert.deepEqual(left, [a, far], 'the leg left as it stood');
});

test('THE MEND (mendLegs) keeps off the picture\'s lakes and the Bay\'s own map: round a lake that lies off the cape\'s tip, and no way round a cape whose tip only the Bay\'s water passes (mutants: the lakes sailed; the Bay\'s water sailed)', () => {
  const sea = seaOf(cape(615));
  const a = centre(120, 605),
    b = centre(140, 605);
  // a picture cell a map pixel; a lake's cells (water its border never reaches) round the cape's tip
  setTamrielFit({ ox: 0, oy: 0, ppu: 1 });
  const w = 170,
    h = 670,
    land = new Uint8Array(w * h).fill(1);
  const lake = (/** @type {number} */ x, /** @type {number} */ y) => x >= 125 && x <= 135 && y >= 616 && y <= 620;
  for (let y = 616; y <= 620; y++) for (let x = 125; x <= 135; x++) land[y * w + x] = 0;
  const round = mendLegs([a, b], sailablePixel({ w, h, land }, sea.wet), null);
  const offLake = seaOf((x, y) => cape(615)(x, y) && !lake(x, y));
  assert.ok(sails(round, offLake), 'round the lake, every leg off it');
  assert.ok(round.some((p) => pixelOf(p)[1] > 620), 'below the lake');
  setTamrielFit(null);
  // a cape whose tip meets the Bay's map edge (row 499 the Bay's): the way round it the Bay's water
  const edge = seaOf((x, y) => x >= 100 && x <= 160 && y >= 495 && y <= 540 && !(x === 130 && y >= 500));
  const p = centre(120, 515),
    q = centre(140, 515);
  assert.deepEqual(mendLegs([p, q], sailablePixel(TRACE, edge.wet), null), [p, q], 'no way through the Bay');
});

test('THE TAUT PULL (tighten): from each point on to the farthest a held leg reaches, never on to a point on the land; a leg that holds nowhere stays (mutants: a far end unasked; the pull unpulled)', () => {
  const sea = seaOf(cape(615));
  const a = centre(120, 605),
    b = centre(140, 605);
  // round the cape's tip, and a point on the cape itself that a leg reaches (holdsLine asks no leg's ends)
  const tip = centre(130, 617),
    onCape = centre(130, 610);
  assert.ok(sea.holds(a, tip) && sea.holds(tip, b) && !sea.holds(a, b));
  assert.ok(sea.holds(a, onCape) && sea.holds(onCape, b) && !sea.wet(onCape));
  assert.deepEqual(tighten([a, tip, onCape, b], sea.wetPixel, null), [a, tip, b], 'round the tip, the cape\'s point left out');
  // open water: a straight run of points is one leg
  const run = [120, 124, 128].map((y) => centre(150, y + 520));
  assert.deepEqual(tighten(run, sea.wetPixel, null), [run[0], run[2]], 'the farthest a leg reaches');
  // no leg holds: each stays
  assert.deepEqual(tighten([a, b], sea.wetPixel, null), [a, b]);
});
