// @ts-check
// The special gems' looks in one scene (render/gemFx/): their pictures cut from the player's own Daggerfall files the
// first time a gem needs them, the engine that plays the looks, the pass that draws them, and the colours of the enemies
// that a gem holds. The scene's magic engine steps it, shifts it and draws it with its own effects (hostMagic.js).
import { mwViewThirdPerson } from '../player/mwView.js';
import { classMobileType, careerName } from '../net/remotePlayers.js';
import { startPrograms } from '../render/glProgram.js';
import { warmPrograms } from '../render/warmPrograms.js';
import { GemBodies } from '../render/gemFx/gemBodies.js';
import { gemColourPicture, PALETTE_COLOURS } from '../render/gemFx/gemColours.js';
import { GemFxEngine } from '../render/gemFx/gemFxEngine.js';
import { GemFxSounds } from '../render/gemFx/gemFxSounds.js';
import { GEM_FX_PROGRAMS, GemFxPass } from '../render/gemFx/gemFxPass.js';
import { GemPainter } from '../render/gemFx/gemPainter.js';
import { buildGemAtlas, GEM_SPRITE_ARCHIVES } from '../render/gemFx/gemSprites.js';
import { prefersReducedMotion } from '../systems/hitFlash.js';
import { workingEffects } from '../systems/specialGems/workingGems.js';
import { createGemFoeColours } from './gemFoeColours.js';

/** @typedef {{ atlas: import('../render/gemFx/gemSprites.js').GemAtlas, colours: import('../render/gemFx/gemSprites.js').Sheet }} Pictures */

/** How often the player's gems are read for a look that stands by itself, in seconds. */
const READS_GEMS_EVERY_S = 0.5;
/** What a flat gets of the light where the scene cannot say. */
const FULL_LIGHT = Object.freeze([1, 1, 1]);

/** The pictures, once for each pipeline of game files. @type {WeakMap<Function, Promise<Pictures>>} */
const picturesOf = new WeakMap();

/** @param {(archive: number) => Promise<any>} getTexture @returns {Promise<Pictures>} */
async function makePictures(getTexture) {
  const files = await Promise.all(GEM_SPRITE_ARCHIVES.map((archive) => getTexture(archive)));
  const { paletteBuffer, headerLength } = files[0].palette;
  const palette = paletteBuffer.subarray(headerLength, headerLength + PALETTE_COLOURS * 3);
  const archiveOf = (/** @type {number} */ archive) => files[GEM_SPRITE_ARCHIVES.indexOf(archive)];
  return { atlas: buildGemAtlas(archiveOf, palette), colours: gemColourPicture(palette) };
}
/** @param {(archive: number) => Promise<any>} getTexture */
function loadPictures(getTexture) {
  let made = picturesOf.get(getTexture);
  if (!made) picturesOf.set(getTexture, (made = makePictures(getTexture)));
  return made;
}

/**
 * @param {{ renderer: any, audio: any, getTexture: (archive: number) => Promise<any>, player: any, foes: () => any[],
 *   impacts: { play: (kind: string, at: number[], how: any) => boolean } }} scene `player` is the player's entity, `foes`
 *   the enemies that a gem of theirs can hold, and `impacts` the sounds of spells that land
 */
export function createGemFxHost({ renderer, audio, getTexture, player, foes, impacts }) {
  /** @type {Pictures | null} */
  let pictures = null;
  /** @type {GemFxPass | null} */
  let pass = null;
  let isAsked = false;
  let isBroken = false;
  let sinceRead = Infinity;
  const bodies = new GemBodies(getTexture, () => pictures?.atlas ?? null);
  const painter = new GemPainter({});
  const sounds = new GemFxSounds(audio, { impacts, player: () => engine.player() });
  const engine = new GemFxEngine({
    hear: sounds.hear,
    bodies,
    ownBody: () => ({ mobileType: classMobileType(careerName(player)), gender: player.gender }),
    isReduced: prefersReducedMotion,
  });
  const colours = createGemFoeColours({ foes, turnsToStone: (foe) => show('turnsToStone', { foe }) });

  /** No looks here from now on: the fights go on without. @param {any} error */
  const giveUp = (error) => {
    isBroken = true;
    console.warn('[magic] the special gems have no looks here', error?.message ?? error);
  };
  const buildPass = () => {
    if (pass || isBroken || !pictures) return;
    try {
      pass = new GemFxPass(renderer.gl, pictures.atlas, pictures.colours);
    } catch (error) {
      giveUp(error);
    }
  };
  /** Makes everything ready for a first look. */
  const prepare = () => {
    if (isAsked) return;
    isAsked = true;
    sounds.install();
    if (isBroken || !renderer?.gl || !getTexture) return;
    loadPictures(getTexture).then((made) => {
      pictures = made;
      const start = () => startPrograms(renderer.gl, GEM_FX_PROGRAMS);
      const isWaiting = () => !pass && !isBroken;
      if (globalThis.requestIdleCallback)
        void warmPrograms([{ start, run: buildPass, need: isWaiting }], { alive: () => !isBroken });
    }, giveUp);
  };

  /** Has an effect or a technique show itself. @param {string} name
   *  @param {import('../render/gemFx/gemLooks.js').Show} [how] */
  function show(name, how) {
    prepare();
    engine.play(name, how);
  }

  /** Reads which gems work: their pictures get ready, and a Guardian Flame stands while its gem works. */
  const readGems = () => {
    const effects = workingEffects(player);
    if (effects.size) prepare();
    const stands = effects.has('guardianFlame');
    const flames = engine.live('guardianFlame');
    if (stands && !flames.length) engine.play('guardianFlame');
    if (!stands) flames.forEach(engine.end);
  };

  return {
    show,
    /** @param {number} dt @param {import('../render/gemFx/gemFxEngine.js').Standing} standing */
    step(dt, standing) {
      sinceRead += dt;
      if (sinceRead >= READS_GEMS_EVERY_S) {
        sinceRead = 0;
        readGems();
      }
      engine.step(dt, standing);
      sounds.step(dt);
      colours.step(dt);
    },
    /** The scene's middle moved. @param {import('../render/gemFx/gemPainter.js').Place} offset */
    shift(offset) {
      engine.shift(offset);
      sounds.shift(offset);
    },
    clear() {
      engine.clear();
      sounds.clear();
      colours.clear();
    },
    /** What the looks light, as the hosts take a lamp, or null. */
    light: () => (engine.shown.length ? painter.light() : null),
    /** Draws the looks over the world. Answers whether there was one. */
    draw() {
      if (isBroken || !pictures || !engine.shown.length || !renderer._proj || !renderer._view) return false;
      buildPass();
      const atlas = bodies.current();
      if (!pass || !atlas) return false;
      const eye = renderer._camPos;
      painter.sprites = atlas.sprites;
      painter.begin(eye, renderer._view);
      engine.paint(painter, !mwViewThirdPerson());
      if (painter.isEmpty) return false;
      renderer.endUiRun?.();
      pass.useAtlas(atlas);
      pass.draw(painter, {
        ...{ proj: renderer._proj, view: renderer._view, eye, light: renderer.flatLightAt?.() ?? FULL_LIGHT },
        fog: {
          ...{ mode: renderer._fogMode, density: renderer._fogDensity, range: renderer._fogRange, camPos: eye },
          ...{ focus: renderer._focus, haze: renderer._haze },
        },
      });
      renderer.markForeignPass?.();
      return true;
    },
    /** Lets go of everything, for good. */
    destroy() {
      isBroken = true;
      this.clear();
      pass?.destroy();
      pass = null;
    },
  };
}
