// The looks of the special gems (src/render/gemFx/): every one of them drawn at many moments with no number that is
// none and no picture that does not exist, how long each stays, what a new show does to a look that is there, and how
// much of it is drawn from afar. The pictures themselves are looked at by eye.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { TextureFile } from '../../src/formats/textureFile.js';
import { GEM_COLOUR_ROWS, gemColourPicture, PALETTE_COLOURS } from '../../src/render/gemFx/gemColours.js';
import { GemFxEngine } from '../../src/render/gemFx/gemFxEngine.js';
import { GEM_LOOKS } from '../../src/render/gemFx/gemLooks.js';
import { FACE_FLOATS, GemPainter, PICTURE_FLOATS } from '../../src/render/gemFx/gemPainter.js';
import { buildGemAtlas, GEM_SPRITE_ARCHIVES } from '../../src/render/gemFx/gemSprites.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { foeAt, GEM_SHOWS } from '../gemShows.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The effects that no look or sound goes with: a chip on the screen's edge says that they work. */
const NO_LOOK = ['carryThrough', 'risingTempo', 'luckyBreak', 'clearBlood', 'wayfinder', 'twinArts', 'twoMoons'];
const EYE = [0, 1.7, -4];
/** A camera that looks north, column by column. */
const NORTH = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -1, 0, 0, 0, 0, 1];
const STANDING = { feet: [0, 0, 0], yaw: 0 };
const FRAME_S = 1 / 30;

/** Pictures that all exist, and the names that a look asked for. */
function anyPicture() {
  const asked = new Set();
  const sprite = { frames: [{ x: 0, y: 0, width: 8, height: 8 }], metres: 0.025, isLit: false };
  const sprites = new Proxy({}, { get: (_, name) => (asked.add(name), sprite) });
  return { asked, sprites };
}
const newEngine = (more = {}) =>
  new GemFxEngine({
    bodies: { make: () => null },
    ownBody: () => ({ mobileType: 128, gender: 'male' }),
    isReduced: () => false,
    hear: () => {},
    ...more,
  });
const threeFoes = () => [foeAt(0.7, 3.2), foeAt(-1.9, 4.4), foeAt(2.7, 4.8)];

/** Runs the shows of a name, painting each frame. @param {string} name @param {GemPainter} painter
 *  @param {(engine: GemFxEngine, seconds: number) => void} each */
function run(name, painter, each, seconds = 8, isInside = false) {
  const engine = newEngine();
  engine.step(0, STANDING);
  const waiting = [...GEM_SHOWS[name](threeFoes())];
  for (let time = 0; time <= seconds; time += FRAME_S) {
    while (waiting.length && waiting[0][0] <= time) engine.play(waiting[0][1], waiting.shift()[2]);
    engine.step(FRAME_S, STANDING);
    painter.begin(EYE, NORTH);
    engine.paint(painter, isInside);
    each(engine, time);
  }
}

test('GEM LOOKS: every effect has a look or a sound, or is known to have neither', () => {
  const shown = new Set([...Object.keys(GEM_SHOWS), ...NO_LOOK]);
  for (const effect of Object.keys(GEM_EFFECTS)) assert.ok(shown.has(effect), effect);
  for (const effect of NO_LOOK) assert.equal(GEM_LOOKS[effect], undefined, effect);
});

test('GEM LOOKS: every look is drawn at every moment, from outside and from the eye, with whole numbers', () => {
  const { asked, sprites } = anyPicture();
  const painter = new GemPainter(sprites);
  const drawn = new Set();
  for (const name of Object.keys(GEM_SHOWS))
    for (const isInside of [false, true]) {
      let most = 0;
      run(
        name,
        painter,
        (engine, time) => {
          for (const live of engine.shown) drawn.add(live.name);
          most = Math.max(most, painter.pictureCount + painter.clearCount + painter.faceCount);
          const parts = [
            painter.pictures.subarray(0, painter.pictureCount * PICTURE_FLOATS),
            painter.clear.subarray(0, painter.clearCount * PICTURE_FLOATS),
            painter.faces.subarray(0, painter.faceCount * 3 * FACE_FLOATS),
          ];
          for (const part of parts) assert.ok(part.every(Number.isFinite), `${name} at ${time.toFixed(2)} s`);
        },
        8,
        isInside,
      );
      if (name in GEM_LOOKS || engineShows(name)) assert.ok(most > 0, `${name} draws something`);
    }
  for (const name of Object.keys(GEM_LOOKS)) assert.ok(drawn.has(name), `${name} is shown by one of the shows`);
  assert.ok(asked.size > 20);
});
/** The effects whose looks go by names of their own. @param {string} name */
const engineShows = (name) => ['seekingWisps'].includes(name);

test('GEM LOOKS: each picture that a look asks for is in the atlas cut from the game’s files', { skip }, async () => {
  const palette = new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))).subarray(8, 8 + PALETTE_COLOURS * 3);
  const files = new Map(
    GEM_SPRITE_ARCHIVES.map((archive) => {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const file = new TextureFile();
      file.load(new Uint8Array(readFileSync(join(ARENA2, name))), name);
      return [archive, file];
    }),
  );
  const atlas = buildGemAtlas((archive) => files.get(archive), palette);
  const { asked, sprites } = anyPicture();
  const painter = new GemPainter(sprites);
  for (const name of Object.keys(GEM_SHOWS)) run(name, painter, () => {});
  for (const name of asked) assert.ok(atlas.sprites[name]?.frames.length, `the atlas has ${String(name)}`);
  assert.equal(atlas.pixels.length, atlas.width * atlas.height);
  for (const { frames } of Object.values(atlas.sprites))
    for (const { x, y, width, height } of frames)
      assert.ok(x + width <= atlas.width && y + height <= atlas.height, 'every frame lies in the atlas');
  const colours = gemColourPicture(palette);
  assert.equal(colours.width, PALETTE_COLOURS);
  assert.equal(colours.height, Object.keys(GEM_COLOUR_ROWS).length);
});

test('GEM LOOKS: a look goes when its time is up, and one that stays goes when the show says so', () => {
  const engine = newEngine();
  const [foe] = threeFoes();
  engine.play('pounce', { foe });
  engine.step(0.6, STANDING);
  assert.equal(engine.shown.length, 1);
  engine.step(0.2, STANDING);
  assert.equal(engine.shown.length, 0);
  engine.play('hailstorm', { at: [0, 0, 3], seconds: 5 });
  engine.step(5.1, STANDING);
  assert.equal(engine.shown.length, 1);
  engine.step(0.2, STANDING);
  assert.equal(engine.shown.length, 0);
  engine.play('circlingStones', { count: 1 });
  engine.step(100, STANDING);
  assert.equal(engine.live('circlingStones').length, 1);
  engine.play('circlingStones', { foe, count: 0 });
  assert.equal(engine.live('circlingStones').length, 0);
  assert.equal(engine.live('stoneFlies').length, 1);
});

test('GEM LOOKS: a new one of a look that stands alone takes the last one’s place, on that enemy or anywhere', () => {
  const engine = newEngine();
  const [first, second] = threeFoes();
  for (const foe of [first, second, first]) engine.play('frostbite', { foe, seconds: 3 });
  assert.deepEqual(
    engine.live('frostbite').map(({ show }) => show.foe),
    [second, first],
  );
  engine.play('dustVeil', { seconds: 3 });
  engine.play('dustVeil', { seconds: 3 });
  assert.equal(engine.live('dustVeil').length, 1);
  for (let index = 0; index < 100; index++) engine.play('stormArc', { foe: first, foes: [second] });
  assert.equal(engine.shown.length, 80, 'the oldest go first');
});

test('GEM LOOKS: a shield flares when struck and breaks when spent, and a taken orb flies to who took it', () => {
  const engine = newEngine();
  engine.step(0, STANDING);
  engine.play('overflow', { count: 20 });
  engine.step(1, STANDING);
  engine.play('overflow', { count: 9 });
  assert.equal(engine.live('overflow')[0].memory.struckAt, 1);
  engine.play('overflow', { count: 0 });
  assert.equal(engine.live('overflow').length, 0);
  assert.equal(engine.live('shieldBreaks')[0].show.memory.stood, 1);
  engine.play('overflow', { count: 0 });
  assert.equal(engine.live('shieldBreaks').length, 1, 'no shield, nothing to break');
  engine.play('soulLantern', { at: [5, 0, 5], seconds: 15 });
  engine.play('soulLantern', { at: [1, 0, 1], seconds: 15 });
  engine.play('soulLantern', { at: [1, 0, 1.2], seconds: 0 });
  const [far, near] = engine.live('soulLantern');
  assert.equal(far.memory.takenAt, undefined);
  assert.deepEqual(near.memory, { takenAt: near.age, isMine: true });
  engine.play('soulLantern', { at: [5, 0, 5], seconds: 0 });
  assert.equal(far.memory.isMine, false);
});

test('GEM LOOKS: half of a look past 18 metres, none past 45, and less again with the less-motion setting', () => {
  let amounts;
  const amountAt = (distance, isReduced = false) => {
    amounts = [];
    const engine = newEngine({ isReduced: () => isReduced });
    const at = [0, 0, distance];
    engine.play('emberBurst', { at });
    const { look } = engine.shown[0];
    engine.shown[0].look = { ...look, draw: (_, { amount }) => amounts.push(amount) };
    const painter = new GemPainter({});
    painter.begin([0, 0, 0], NORTH);
    engine.paint(painter, false);
    return amounts;
  };
  assert.deepEqual(amountAt(10), [1]);
  assert.deepEqual(amountAt(20), [0.5]);
  assert.deepEqual(amountAt(20, true), [0.25]);
  assert.deepEqual(amountAt(46), []);
});

test('GEM LOOKS: when the scene’s middle moves every look moves with it, each place once', () => {
  const engine = newEngine();
  const at = [10, 0, 10];
  engine.play('hailstorm', { at, seconds: 5 });
  engine.play('constellation', { count: 1, at });
  engine.shift([-4, 0, 2]);
  assert.deepEqual(engine.live('hailstorm')[0].at, [6, 0, 12]);
  assert.deepEqual(engine.live('constellation')[0].memory.lit[0].at, [6, 0, 12]);
  assert.deepEqual(at, [10, 0, 10], 'and the caller’s own place stays');
});

test('GEM LOOKS: a ghost goes to the enemy it strikes, and stops in front of it', () => {
  const engine = newEngine();
  const [foe] = threeFoes();
  engine.play('restlessDead', { at: [0, 0, 0], foe, seconds: 8 });
  engine.play('restlessDead', { foe: foeAt(0, 6), seconds: 6 });
  for (let frame = 0; frame < 60; frame++) engine.step(FRAME_S, STANDING);
  const [ghost] = engine.live('restlessDead');
  assert.ok(Math.abs(ghost.memory.stands[2] - 5.1) < 0.05, `${ghost.memory.stands[2]}`);
});

test('GEM LOOKS: a frame says the light that its strongest look throws, as a lamp', () => {
  const { sprites } = anyPicture();
  const painter = new GemPainter(sprites);
  let lit = null;
  run('emberBurst', painter, () => (lit ??= painter.light()), 0.5);
  assert.ok(lit.range > 0 && lit.color.length === 3 && lit.carried);
  painter.begin(EYE, NORTH);
  assert.equal(painter.light(), null);
});
