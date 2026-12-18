// @ts-check
// Stone's Throw, seen and heard: each stone torn out of the ground, rising to eye height, thrown, and broken where it
// lands. The cast engine (scenes/hostMagic.js) flies each as a missile that waits while it rises; the volley is the
// shared law (systems/spell/stoneThrow.js) the game server flies it by too. This module gives each missile its body.
// The rock is Poly Haven's Moon Rock 02 (CC0), shipped as Poly Haven made it under public/art/stone-throw/ and read
// by the POI glTF importer. Its normal and roughness maps are not shipped: the game's lit mesh draws one colour map.
import { stoneVolley, STONE_RISE_S, STONE_SIZE_DEFAULT_M } from '../systems/spell/stoneThrow.js';
import { readGltf, bakeGltf } from '../poi/gltfImport.js';
import { decodePoiImage } from '../poi/poiImageDecode.js';
import { toColor32 } from '../formats/color32Order.js';
import { trs } from '../world/mat4.js';
import { APP_ROOT } from '../systems/appRoot.js';
import { enhancedSoundsOn } from '../systems/enhancedSounds.js';
import { createClipInstaller } from '../systems/soundscape/clipInstall.js';

/** The rock's folder under the site's root, laid out as Poly Haven ships it, so its glTF reads its files unchanged. */
export const STONE_ART_FOLDER = 'art/stone-throw/';
/** The rock's glTF, its geometry and its colour map, as Poly Haven names them. */
export const STONE_ART_FILES = Object.freeze({
  gltf: 'moon_rock_02_1k.gltf',
  geometry: 'moon_rock_02.bin',
  colourMap: 'textures/moon_rock_02_diff_1k.jpg',
});
/** The maps the glTF names that are not shipped (its normal and roughness maps): read as empty. */
const UNSHIPPED_MAPS = Object.freeze(['textures/moon_rock_02_nor_gl_1k.jpg', 'textures/moon_rock_02_arm_1k.jpg']);
/** The texture key the colour map is uploaded under. */
export const STONE_TEXTURE = Object.freeze({ archive: 'stone-throw', record: 'moon-rock-02' });

/** How deep under the ground a stone starts, as a share of its width: it is torn out, not set down. */
export const STONE_BURIED_SHARE = 0.6;
/** The farthest the stone rises, in metres: over a floor further down (a bridge, a ledge) it rises from this far. */
const STONE_RISE_MAX_M = 3;
/** The stone's turn in flight, degrees a second at most on each axis; a third of it while it rises. */
const STONE_SPIN_DEG_S = 540;
const RISING_SPIN_SHARE = 1 / 3;

/** The chips thrown up where a stone of the default width is torn out, and where it breaks; a bigger stone throws more. */
const RISE_CHIPS = 5;
const BREAK_CHIPS = 9;
/** The most chips in the air at once: a full volley's stay under it, and past it no more are thrown. */
const CHIPS_MAX = 120;
/** A chip's width in metres, smallest and largest, from a stone of the default width; a bigger stone's are bigger. */
const CHIP_SIZE_MIN_M = 0.06;
const CHIP_SIZE_MAX_M = 0.16;
/** A chip's outward and upward speed in metres a second, at most, and the gravity that brings it down. */
const CHIP_OUT_M_S = 4.5;
const CHIP_UP_M_S = 4;
const CHIP_GRAVITY_M_S2 = 14;
/** The share of its fall speed a chip keeps on its one bounce. */
const CHIP_BOUNCE = 0.3;
/** Seconds a chip lies before it is gone, and the last of them it shrinks away over. */
const CHIP_LIFE_S = 1.8;
const CHIP_SHRINK_S = 0.35;
/** A frame's clock is cut to this, so a stalled frame does not throw the chips through the floor. */
const STEP_MAX_S = 0.05;

/** The sounds: recordings in public/sfx (each CC0, its source in public/sfx/SOURCES.md), under keys of their own. */
const STONE_SOUND_FILES = Object.freeze({
  'stone:rise': 'stone-rise.wav',
  'stone:throw': 'stone-throw.wav',
  'stone:crack': 'stone-crack.wav',
  'stone:crumble': 'stone-crumble.wav',
});
/** Each sound's volume (the bus's 0..1) and how far it is heard in metres. */
const STONE_SOUNDS = Object.freeze({
  rise: Object.freeze({ key: 'stone:rise', volume: 0.7, heard: 30 }),
  throw: Object.freeze({ key: 'stone:throw', volume: 0.45, heard: 20 }),
  crack: Object.freeze({ key: 'stone:crack', volume: 0.8, heard: 40 }),
  crumble: Object.freeze({ key: 'stone:crumble', volume: 0.6, heard: 30 }),
});
/** A clip's pitch is moved by up to this either way, so no two stones sound the same. */
const PITCH_JITTER = 0.08;
/** A bigger stone sounds deeper: its pitch is the default width over its own, to this power, held between these. */
const SIZE_PITCH_POWER = 0.35;
const SIZE_PITCH_LOW = 0.75;
const SIZE_PITCH_HIGH = 1.3;

/**
 * Where a file of the rock or a sound is served: the site's root, never the document's.
 * @param {string} path the path under the site's root
 * @returns {string}
 */
const servedUrl = (path) => new URL(path, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

/**
 * A file's bytes from the site.
 * @param {string} path
 * @returns {Promise<Uint8Array>}
 */
async function fetchServed(path) {
  const response = await fetch(servedUrl(path));
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * The rock's baked glTF mesh made ready to draw: centred on its middle, scaled to a width of one, its UVs turned to
 * the port's bottom-up texture rows, its indices 32-bit, on the stone's one texture.
 * @param {{ positions: Float32Array, normals: Float32Array, uvs: Float32Array, indices: ArrayLike<number> }} baked
 * @returns {{ positions: Float32Array, normals: Float32Array, uvs: Float32Array, indices: Uint32Array, subMeshes: any[] }}
 */
export function stoneMeshOf(baked) {
  const low = [Infinity, Infinity, Infinity];
  const high = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < baked.positions.length; i += 3) {
    for (let axis = 0; axis < 3; axis++) {
      low[axis] = Math.min(low[axis], baked.positions[i + axis]);
      high[axis] = Math.max(high[axis], baked.positions[i + axis]);
    }
  }
  const middle = low.map((value, axis) => (value + high[axis]) / 2);
  const width = Math.max(high[0] - low[0], high[1] - low[1], high[2] - low[2]) || 1;
  const positions = new Float32Array(baked.positions.length);
  for (let i = 0; i < positions.length; i++) positions[i] = (baked.positions[i] - middle[i % 3]) / width;
  const uvs = new Float32Array(baked.uvs.length);
  for (let i = 0; i < uvs.length; i += 2) {
    uvs[i] = baked.uvs[i];
    uvs[i + 1] = 1 - baked.uvs[i + 1];
  }
  const indices = Uint32Array.from(baked.indices);
  return {
    positions,
    normals: Float32Array.from(baked.normals),
    uvs,
    indices,
    subMeshes: [
      { textureArchive: STONE_TEXTURE.archive, textureRecord: STONE_TEXTURE.record, startIndex: 0, primitiveCount: indices.length / 3 },
    ],
  };
}

/**
 * Reads the rock: its glTF and geometry through the POI importer, and its colour map decoded to the port's rows.
 * @param {(path: string) => Promise<Uint8Array>} fetchBytes
 * @param {(bytes: Uint8Array) => Promise<{ width: number, height: number, data: Uint8Array }>} decodeImage
 * @returns {Promise<{ mesh: ReturnType<typeof stoneMeshOf>, colours: ReturnType<typeof toColor32> }>}
 */
export async function loadStoneArt(fetchBytes, decodeImage) {
  const [gltf, geometry, colourMap] = await Promise.all(
    [STONE_ART_FILES.gltf, STONE_ART_FILES.geometry, STONE_ART_FILES.colourMap].map((file) => fetchBytes(`${STONE_ART_FOLDER}${file}`)),
  );
  const files = new Map([
    [STONE_ART_FILES.geometry, geometry],
    [STONE_ART_FILES.colourMap, colourMap],
    ...UNSHIPPED_MAPS.map((file) => /** @type {[string, Uint8Array]} */ ([file, new Uint8Array(0)])),
  ]);
  const [part] = bakeGltf(readGltf(gltf, { files }), { split: 'whole' });
  if (!part?.mesh) throw new Error(`${STONE_ART_FILES.gltf}: no mesh`);
  return { mesh: stoneMeshOf(part.mesh), colours: toColor32(await decodeImage(colourMap)) };
}

/** The rock's art, read once a page; each renderer's mesh of it, made once. */
let artLoad = null;
const meshes = new WeakMap();

/**
 * A number between `low` and `high`.
 * @param {() => number} random
 * @param {number} low
 * @param {number} high
 */
const between = (random, low, high) => low + random() * (high - low);

/**
 * Stone's Throw's look and sound for one cast engine. `volleyOf(eye, aim, volley, bodies)` answers each stone's missile fields
 * (risen place, throw, hold, state); the engine calls `step` each frame, `shatter` where one lands, `draw`, `shift`, `clear`.
 * @param {{ renderer: any, audio: any, collider: any, groundUnder: (at: number[]) => number,
 *   fetchBytes?: (path: string) => Promise<Uint8Array>,
 *   decodeImage?: (bytes: Uint8Array) => Promise<{ width: number, height: number, data: Uint8Array }>,
 *   random?: () => number }} deps `groundUnder` the floor's height under a point
 */
export function createStoneThrowFx({
  renderer,
  audio,
  collider,
  groundUnder,
  fetchBytes = fetchServed,
  decodeImage = decodePoiImage,
  random = Math.random,
}) {
  /** @type {{ at: number[], velocity: number[], turn: number[], spin: number[], size: number, ground: number, age: number, bounced: boolean }[]} */
  const chips = [];
  const clips = createClipInstaller(STONE_SOUND_FILES, { urlOf: (file) => servedUrl(`sfx/${file}`) });

  /** The stone's mesh on this renderer, once the art has come; null until then, or where it will not come. */
  function stoneMesh() {
    if (!renderer?.createMesh) return null;
    if (meshes.has(renderer)) return meshes.get(renderer);
    artLoad ??= loadStoneArt(fetchBytes, decodeImage).catch((error) => {
      console.warn("[stone's throw] the stone's art would not load", error?.message ?? error);
      return null;
    });
    meshes.set(renderer, null);
    artLoad.then((art) => {
      if (!art) return;
      renderer.uploadTexture(STONE_TEXTURE.archive, STONE_TEXTURE.record, art.colours);
      meshes.set(renderer, renderer.createMesh(art.mesh));
    });
    return null;
  }

  /**
   * Plays one of the stones' sounds at `at`, deeper for a bigger stone, where the port's own sounds are on.
   * @param {keyof typeof STONE_SOUNDS} name
   * @param {number[]} at
   * @param {number} size the stone's width in metres
   */
  function play(name, at, size) {
    if (!enhancedSoundsOn() || !audio?.registerSound) return;
    void clips.install(audio);
    const sound = STONE_SOUNDS[name];
    const sizePitch = Math.min(SIZE_PITCH_HIGH, Math.max(SIZE_PITCH_LOW, (STONE_SIZE_DEFAULT_M / size) ** SIZE_PITCH_POWER));
    try {
      audio.play3d(sound.key, at, sound.volume, { maxDistance: sound.heard, pitch: sizePitch * (1 + between(random, -PITCH_JITTER, PITCH_JITTER)) });
    } catch {
      /* a sound never costs the stone */
    }
  }

  /** A random turn rate on each axis, `share` of the stone's full spin. @param {number} share */
  const spinOf = (share) => [0, 1, 2].map(() => between(random, -STONE_SPIN_DEG_S, STONE_SPIN_DEG_S) * share);

  /**
   * Throws chips of rock up and out from `at`, to fall to `ground`: `count` for a stone of the default width, more and
   * bigger for a bigger one, and none past CHIPS_MAX in the air.
   * @param {number[]} at
   * @param {number} count
   * @param {number} size the stone's width in metres
   * @param {number} [ground] the floor's height under `at`
   */
  function throwChips(at, count, size, ground = groundUnder(at)) {
    const scale = size / STONE_SIZE_DEFAULT_M;
    const thrown = Math.min(Math.round(count * scale), CHIPS_MAX - chips.length);
    for (let i = 0; i < thrown; i++) {
      const heading = random() * Math.PI * 2;
      const outward = between(random, 0.3, 1) * CHIP_OUT_M_S;
      chips.push({
        at: [at[0], Math.max(at[1], ground), at[2]],
        velocity: [Math.cos(heading) * outward, between(random, 0.4, 1) * CHIP_UP_M_S, Math.sin(heading) * outward],
        turn: spinOf(1),
        spin: spinOf(1),
        size: between(random, CHIP_SIZE_MIN_M, CHIP_SIZE_MAX_M) * scale,
        ground,
        age: 0,
        bounced: false,
      });
    }
  }

  /** The chips' flight: gravity, one bounce, then they lie until they are gone. @param {number} dt */
  function stepChips(dt) {
    for (let i = chips.length - 1; i >= 0; i--) {
      const chip = chips[i];
      chip.age += dt;
      if (chip.age >= CHIP_LIFE_S) {
        chips.splice(i, 1);
        continue;
      }
      if (chip.at[1] <= chip.ground && chip.bounced) continue;
      chip.velocity[1] -= CHIP_GRAVITY_M_S2 * dt;
      for (let axis = 0; axis < 3; axis++) {
        chip.at[axis] += chip.velocity[axis] * dt;
        chip.turn[axis] += chip.spin[axis] * dt;
      }
      if (chip.at[1] > chip.ground) continue;
      chip.at[1] = chip.ground;
      chip.velocity = chip.bounced ? [0, 0, 0] : [chip.velocity[0] / 2, -chip.velocity[1] * CHIP_BOUNCE, chip.velocity[2] / 2];
      chip.bounced = true;
    }
  }

  /**
   * Where a stone is drawn now: rising out of the ground, then waiting at eye height for its throw, then where its
   * missile flies.
   * @param {any} missile
   * @returns {number[]}
   */
  function stoneAt(missile) {
    const { ground, top, rise } = missile.stone;
    if (missile.age >= missile.hold) return missile.pos;
    const share = Math.min(1, Math.max(0, missile.age / rise));
    const eased = 1 - (1 - share) ** 3;
    return [ground[0] + (top[0] - ground[0]) * eased, ground[1] + (top[1] - ground[1]) * eased, ground[2] + (top[2] - ground[2]) * eased];
  }

  /**
   * One stone's missile fields, torn out of the ground under its risen place `from`.
   * @param {{ from: number[], dir: number[], hold: number }} launch
   * @param {number} size the stone's width in metres
   */
  function tearOut({ from, dir, hold }, size) {
    const surface = Math.max(groundUnder(from), from[1] - STONE_RISE_MAX_M);
    const ground = [from[0], surface - size * STONE_BURIED_SHARE, from[2]];
    throwChips([from[0], surface, from[2]], RISE_CHIPS, size, surface);
    const stone = { ground, top: [...from], rise: STONE_RISE_S, size, turn: spinOf(1), spin: spinOf(1), thrown: false, broken: false };
    return { pos: from, dir, hold, stone };
  }

  return {
    /**
     * Each stone's missile fields for a volley thrown from `eye` along `aim`, in the order they are thrown: `pos` its
     * risen place, `dir` its throw, `hold` the seconds it waits, `stone` its state here. The stones are torn out of
     * the ground as this is asked, and heard once.
     * @param {number[]} eye @param {number[]} aim
     * @param {import('../systems/spell/stoneThrow.js').StoneVolley} volley
     * @param {Iterable<any>} [bodies] the foes a stone may be thrown at, so the volley meets at the one aimed at
     */
    volleyOf(eye, aim, volley, bodies = []) {
      const size = volley.size > 0 ? volley.size : STONE_SIZE_DEFAULT_M;
      const launches = stoneVolley(eye, aim, collider, { count: volley.count, size }, bodies);
      stoneMesh();
      const flights = launches.map((launch) => tearOut(launch, size));
      if (flights.length) play('rise', flights[0].stone.ground, size);
      return flights;
    },
    /**
     * A frame: each stone turns, and is heard as it is thrown; the chips fly and fall.
     * @param {number} dt
     * @param {any[]} missiles the engine's missiles
     */
    step(dt, missiles) {
      const frame = Math.max(0, Math.min(STEP_MAX_S, dt || 0));
      for (const missile of missiles) {
        if (missile.dead || !missile.stone) continue;
        const { stone } = missile;
        const share = missile.age < missile.hold ? RISING_SPIN_SHARE : 1;
        for (let axis = 0; axis < 3; axis++) stone.turn[axis] += stone.spin[axis] * share * frame;
        if (stone.thrown || missile.age < missile.hold) continue;
        stone.thrown = true;
        play('throw', missile.pos, stone.size);
      }
      stepChips(frame);
    },
    /**
     * A stone that lands: it breaks into chips at `at`, with a crack and its rubble.
     * @param {any} missile
     * @param {number[]} at
     */
    shatter(missile, at) {
      if (!missile.stone || missile.stone.broken) return;
      missile.stone.broken = true;
      throwChips(at, BREAK_CHIPS, missile.stone.size);
      play('crack', at, missile.stone.size);
      play('crumble', at, missile.stone.size);
    },
    /**
     * Draws every stone in flight or rising, and every chip. Answers how many it drew.
     * @param {any[]} missiles the engine's missiles
     */
    draw(missiles) {
      const mesh = stoneMesh();
      if (!mesh) return 0;
      let drawn = 0;
      for (const missile of missiles) {
        if (missile.dead || !missile.stone || missile.stone.broken) continue;
        const at = stoneAt(missile);
        const { size, turn } = missile.stone;
        renderer.drawMesh(mesh, trs(at[0], at[1], at[2], turn[0], turn[1], turn[2], size, size, size), null, { noShadow: true });
        drawn++;
      }
      for (const chip of chips) {
        const size = chip.size * Math.min(1, (CHIP_LIFE_S - chip.age) / CHIP_SHRINK_S);
        renderer.drawMesh(mesh, trs(chip.at[0], chip.at[1] + size / 2, chip.at[2], chip.turn[0], chip.turn[1], chip.turn[2], size, size, size), null, { noShadow: true });
        drawn++;
      }
      return drawn;
    },
    /**
     * A recentre: the stones' rise and the chips move with the world. The missiles' own places are the engine's.
     * @param {number[]} offset
     * @param {any[]} missiles
     */
    shift(offset, missiles) {
      const move = (/** @type {number[]} */ point) => {
        for (let axis = 0; axis < 3; axis++) point[axis] += offset[axis];
      };
      for (const missile of missiles) {
        if (missile.dead || !missile.stone) continue;
        move(missile.stone.ground);
        move(missile.stone.top);
      }
      for (const chip of chips) {
        move(chip.at);
        chip.ground += offset[1];
      }
    },
    /** A teardown, or a load: no chip is left behind. */
    clear() {
      chips.length = 0;
    },
  };
}
