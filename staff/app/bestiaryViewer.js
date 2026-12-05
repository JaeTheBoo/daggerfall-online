// @ts-check
// The Bestiary tab's sprite box: an enemy's frames for one animation at one angle, played at the game's speed, a strip
// of the angle's frames to step through, and the elite's look when the foe stands as one. The animations' records,
// mirrors, frame orders and speeds are the game's own (characters/mobile/mobileUnit.js stateAnims).
import { h, fill } from './dom.js';
import { stateAnims, FLY_ANIM_SPEED } from '../../src/characters/mobile/mobileUnit.js';
import { eliteFrameOf, eliteFramePixels } from './bestiaryElite.js';
import { isExpansionArchive } from './bestiarySprites.js';

const ANGLES = Object.freeze(['Front', 'Front-left', 'Left', 'Back-left', 'Back', 'Back-right', 'Right', 'Front-right']);
const ANGLE_MARKS = Object.freeze(['F', 'FL', 'L', 'BL', 'B', 'BR', 'R', 'FR']);
/** The female Thief's texture, which has an idle table of its own (mobileUnit.js stateAnims). */
const FEMALE_THIEF_TEXTURE = 483;
/** The stage's drawing size, twice its size on the page. */
const STAGE_WIDTH = 720, STAGE_HEIGHT = 600;

/** The animations an enemy plays, each a state of the game's with the page's words. */
export function animationsOf(row) {
  const sprite = row.sprite;
  const list = [{ key: 'move', words: 'Moving', state: 'move', winged: false }];
  if (sprite.hasIdle) list.push({ key: 'idle', words: 'Standing', state: 'idle', winged: false });
  list.push({ key: 'attack', words: 'Attacking', state: 'attack', winged: false }, { key: 'hurt', words: 'Hurt', state: 'hurt', winged: false });
  if (sprite.rangedFirst || sprite.rangedSecond) list.push({ key: 'ranged', words: 'Shooting', state: 'ranged', winged: false });
  if (sprite.hasSpellAnimation) list.push({ key: 'spell', words: 'Casting', state: 'spell', winged: false });
  if (row.changesForm) {
    list.push(
      { key: 'transform1', words: 'Changing form', state: 'transform1', winged: false },
      { key: 'transform2', words: 'Spreading wings', state: 'transform2', winged: false },
      { key: 'wingedMove', words: 'Winged', state: 'move', winged: true },
      { key: 'wingedAttack', words: 'Winged attack', state: 'attack', winged: true },
    );
  }
  return list;
}

/** The order a state plays its record's frames in: an attack's and a shot's sequence (its damage marks left out), a
 *  bouncing record forward and back, else frame by frame. */
export function frameOrderOf(row, animation, entry, count) {
  const listed = (frames) => (frames ?? []).filter((frame) => frame >= 0 && frame < count);
  let order = [];
  if (animation.state === 'attack' && !animation.winged) order = listed(row.sprite.attackFrames);
  else if (animation.state === 'ranged') order = listed(row.sprite.rangedFrames);
  if (!order.length) order = Array.from({ length: count }, (_, frame) => frame);
  if (entry.bounce && count > 2) order = [...order, ...order.slice(1, -1).reverse()];
  return order;
}

/** A frame turned to face the other way. */
function mirrored(frame) {
  const rgba = new Uint8ClampedArray(frame.rgba.length);
  for (let y = 0; y < frame.height; y++) {
    for (let x = 0; x < frame.width; x++) {
      const from = (y * frame.width + x) * 4, to = (y * frame.width + (frame.width - 1 - x)) * 4;
      rgba.set(frame.rgba.subarray(from, from + 4), to);
    }
  }
  return { width: frame.width, height: frame.height, rgba };
}
/** A frame as a canvas the stage can draw. */
function canvasOf(width, height, rgba) {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  canvas.getContext('2d')?.putImageData(new ImageData(new Uint8ClampedArray(rgba), width, height), 0, 0);
  return canvas;
}

/**
 * The sprite box. `source` is the page's frames (bestiarySprites.js); `elite` the game's elite size and pad;
 * `missingArt` the line to show when the player's files are not kept, and `pickFiles` the control that keeps them.
 * @param {{ source: ReturnType<typeof import('./bestiarySprites.js').createSpriteSource>, elite: { size: number, pad: number[] },
 *   missingArt: string, pickFiles?: HTMLElement | null }} deps
 */
export function createSpriteViewer({ source, elite, missingArt, pickFiles = null }) {
  const reduceMotion = globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  const state = {
    row: /** @type {any} */ (null), animationKey: 'move', angle: 0, body: 'male', playing: !reduceMotion, elite: false,
    frames: /** @type {any[]} */ ([]), canvases: /** @type {HTMLCanvasElement[]} */ ([]), order: /** @type {number[]} */ ([]), step: 0,
    framesPerSecond: 6, elapsed: 0, lastSeconds: 0, load: 0, tallest: 1, widest: 1, info: '',
    eliteReady: /** @type {Map<number, any>} */ (new Map()),
  };
  const stage = /** @type {HTMLCanvasElement} */ (h('canvas', { width: STAGE_WIDTH, height: STAGE_HEIGHT, role: 'img', 'aria-label': 'The enemy\'s sprite' }));
  const stageLine = h('div', { class: 'stageline' });
  const animationSelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Animation' }));
  const angleSlider = /** @type {HTMLInputElement} */ (h('input', { type: 'range', min: '0', max: '7', step: '1', value: '0', 'aria-label': 'Angle' }));
  const angleWords = h('b', { text: ANGLES[0] });
  const bodySelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Body' }, h('option', { value: 'male', text: 'Male' }), h('option', { value: 'female', text: 'Female' })));
  const bodyField = h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Body' }), bodySelect);
  const playButton = h('button', { class: 'btn', type: 'button' }, state.playing ? 'Pause' : 'Play');
  const strip = h('div', { class: 'framestrip', role: 'group', 'aria-label': "This angle's frames" });
  const infoLine = h('p', { class: 'dim small' });
  const el = h('section', { class: 'card spritebox' },
    h('header', null, h('h2', { text: 'Sprite' }), pickFiles),
    h('div', { class: 'body spritegrid' },
      h('div', { class: 'stage' }, stage, stageLine),
      h('div', { class: 'spritecontrols' },
        h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Animation' }), animationSelect),
        h('div', { class: 'field' }, h('span', { class: 'dim' }, 'Angle: ', angleWords), angleSlider,
          h('div', { class: 'anglemarks', 'aria-hidden': 'true' }, ...ANGLE_MARKS.map((mark) => h('span', { text: mark })))),
        bodyField, h('div', null, playButton), strip, infoLine)));

  const animations = () => (state.row ? animationsOf(state.row) : []);
  const archiveOf = (row) => (state.body === 'female' && row.sprite.female != null ? row.sprite.female : row.sprite.male);
  function setInfo() {
    infoLine.textContent = state.info + (state.elite ? ' Elite: a quarter larger, with the blue outline, the gold warmth and the embers it has in game.' : '');
  }
  function say(words) {
    stageLine.textContent = words;
    stageLine.hidden = !words;
  }

  async function load() {
    const row = state.row;
    if (!row) return;
    const ticket = ++state.load;
    const animation = animations().find((entry) => entry.key === state.animationKey) ?? animations()[0];
    const archive = archiveOf(row);
    const femaleThief = row.sprite.female === FEMALE_THIEF_TEXTURE && state.body === 'female';
    const table = stateAnims(animation.state, row.id, row.sprite.hasIdle, row.sprite.hasSpellAnimation, femaleThief,
      row.sprite.rangedFirst, row.sprite.rangedSecond, animation.winged, true, true);
    const fixed = !table || table.every((entry) => entry.record === table[0].record && !entry.flip);
    angleSlider.disabled = fixed;
    angleWords.textContent = fixed ? 'this pose faces you' : ANGLES[state.angle];
    const entry = table?.[state.angle] ?? null;
    say('Loading.');
    let frames = entry && archive != null ? await source.recordFrames(archive, entry.record) : [];
    if (ticket !== state.load) return;
    if (entry?.flip) frames = frames.map(mirrored);
    state.frames = frames;
    state.canvases = frames.map((frame) => canvasOf(frame.width, frame.height, frame.rgba));
    state.order = entry ? frameOrderOf(row, animation, entry, frames.length) : [];
    state.step = 0;
    state.eliteReady = new Map();
    state.framesPerSecond = row.behaviour === 'Flying' && (animation.state === 'move' || animation.state === 'idle') ? FLY_ANIM_SPEED : (entry?.fps ?? 6);
    state.widest = Math.max(1, ...frames.map((frame) => frame.width));
    state.tallest = Math.max(1, ...frames.map((frame) => frame.height));
    if (!frames.length) {
      const ready = await source.ready();
      say(!ready && !isExpansionArchive(archive ?? 0) ? missingArt : isExpansionArchive(archive ?? 0) ? 'Enemy Expansion has no picture for this pose here.' : 'Your ARENA2 has no picture for this pose.');
      fill(strip);
    } else {
      say('');
      drawStrip();
    }
    const from = archive == null ? 'No sprite' : isExpansionArchive(archive) ? `Enemy Expansion archive ${archive}` : `TEXTURE.${String(archive).padStart(3, '0')}`;
    state.info = entry ? `${from}, record ${entry.record}${entry.flip ? ', mirrored' : ''}: ${frames.length} frame${frames.length === 1 ? '' : 's'}, ${state.framesPerSecond} a second.` : from;
    setInfo();
    draw(globalThis.performance?.now?.() / 1000 || 0);
  }
  function drawStrip() {
    const current = state.order[state.step];
    fill(strip, ...state.canvases.map((canvas, frame) => {
      const thumbnail = canvasOf(canvas.width, canvas.height, state.frames[frame].rgba);
      return h('button', { type: 'button', 'aria-current': String(frame === current), 'aria-label': `Frame ${frame + 1}`, onclick: () => {
        state.playing = false;
        playButton.textContent = 'Play';
        state.step = Math.max(0, state.order.indexOf(frame));
        drawStrip();
        draw(0);
      } }, thumbnail);
    }));
  }
  function draw(seconds) {
    const context = stage.getContext('2d');
    if (!context) return;
    context.clearRect(0, 0, STAGE_WIDTH, STAGE_HEIGHT);
    const frameIndex = state.order[state.step] ?? 0;
    const frame = state.frames[frameIndex];
    if (!frame) return;
    // one scale for the animation, the one its elite fits at, so ticking Elite grows the sprite by its quarter
    const scale = Math.min((STAGE_WIDTH * 0.86) / (state.widest * elite.size * 1.2), (STAGE_HEIGHT * 0.86) / (state.tallest * elite.size * 1.3), 6);
    context.imageSmoothingEnabled = false;
    const floor = STAGE_HEIGHT * 0.92;
    if (state.elite) {
      if (!state.eliteReady.has(frameIndex)) {
        const ready = eliteFrameOf(frame, elite.pad);
        const pixels = new Uint8ClampedArray(ready.width * ready.height * 4);
        state.eliteReady.set(frameIndex, { ready, pixels, canvas: canvasOf(ready.width, ready.height, pixels) });
      }
      const look = state.eliteReady.get(frameIndex);
      eliteFramePixels(look.ready, reduceMotion ? 0.5 : seconds, look.pixels);
      look.canvas.getContext('2d')?.putImageData(new ImageData(look.pixels, look.ready.width, look.ready.height), 0, 0);
      const size = scale * elite.size;
      context.drawImage(look.canvas, (STAGE_WIDTH - look.ready.width * size) / 2, floor - (look.ready.height - look.ready.bottom) * size, look.ready.width * size, look.ready.height * size);
    } else {
      const canvas = state.canvases[frameIndex];
      context.drawImage(canvas, (STAGE_WIDTH - frame.width * scale) / 2, floor - frame.height * scale, frame.width * scale, frame.height * scale);
    }
  }
  let running = false;
  function tick(now) {
    if (!running) return;
    const seconds = now / 1000;
    if (el.isConnected && state.frames.length) {
      if (state.playing) {
        state.elapsed += state.lastSeconds ? seconds - state.lastSeconds : 0;
        const stepLength = 1 / state.framesPerSecond;
        let moved = false;
        while (state.elapsed >= stepLength) {
          state.elapsed -= stepLength;
          state.step = (state.step + 1) % Math.max(1, state.order.length);
          moved = true;
        }
        if (moved) [...strip.children].forEach((button, frame) => button.setAttribute('aria-current', String(frame === state.order[state.step])));
      }
      draw(seconds);
    }
    state.lastSeconds = seconds;
    globalThis.requestAnimationFrame(tick);
  }

  animationSelect.addEventListener('change', () => {
    state.animationKey = animationSelect.value;
    load();
  });
  angleSlider.addEventListener('input', () => {
    state.angle = Number(angleSlider.value);
    load();
  });
  bodySelect.addEventListener('change', () => {
    state.body = bodySelect.value;
    load();
  });
  playButton.addEventListener('click', () => {
    state.playing = !state.playing;
    playButton.textContent = state.playing ? 'Pause' : 'Play';
    if (reduceMotion && state.playing) {
      state.step = (state.step + 1) % Math.max(1, state.order.length);
      draw(0);
    }
  });

  return {
    el,
    /** Show an enemy (a stats row), as an elite or not. */
    show(row, { elite: standsElite }) {
      if (state.row !== row) {
        state.row = row;
        const list = animationsOf(row);
        if (!list.some((entry) => entry.key === state.animationKey)) state.animationKey = 'move';
        fill(animationSelect, ...list.map((entry) => h('option', { value: entry.key, selected: entry.key === state.animationKey, text: entry.words })));
        const twoBodies = row.sprite.female != null && row.sprite.female !== row.sprite.male;
        bodyField.hidden = !twoBodies;
        if (!twoBodies) state.body = 'male';
        bodySelect.value = state.body;
        load();
      }
      if (state.elite !== standsElite) {
        state.elite = standsElite;
        setInfo();
        if (reduceMotion) draw(0);
      }
    },
    start() {
      if (running || reduceMotion) return;
      running = true;
      globalThis.requestAnimationFrame(tick);
    },
    stop() {
      running = false;
    },
  };
}
