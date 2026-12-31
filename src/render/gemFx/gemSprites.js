// @ts-check
// The pictures of the gem effects, cut from the player's own Daggerfall files as the game loads: the spells' flights and
// bursts, a dagger, coins, stones and plants. They stay palette indices, so one picture can wear any colour table
// (gemColours.js). The dragon's head alone is not the game's. Pure but for the reads it is handed.
import dragonHead from './dragonHead.json' with { type: 'json' };

/** A picture's metres a pixel, before the scale its record gives it. */
const METRES_A_PIXEL = 1 / 40;
/** What a record's scale counts in: 256 is one picture's own size again. */
const SCALE_ONE = 256;
/** The atlas's width in pixels. It grows downwards. */
const ATLAS_WIDTH = 1024;
/** How many frames of the shock ball hold strands worth cutting out. */
const STRAND_FRAMES = 7;
/** Around the shock ball's middle, how far its own colours are cut away, in pixels. */
const BALL_RADIUS = 24;
/** The widest single star, in pixels. */
const STAR_MOST = 16;

/** Each picture's archive and record, and whether the scene's light falls on it.
 *  @type {Readonly<Record<string, readonly [number, number, 'lit'?]>>} */
const RECORDS = Object.freeze({
  fire: [375, 0],
  blaze: [375, 1],
  crystal: [376, 0],
  frost: [376, 1],
  poison: [377, 0],
  puff: [377, 1],
  ball: [378, 0],
  spark: [378, 1],
  magic: [379, 0],
  burst: [379, 1],
  blood: [380, 0, 'lit'],
  dust: [380, 2],
  stars: [380, 3],
  dagger: [207, 5],
  coin: [216, 4, 'lit'],
  bottle: [205, 13, 'lit'],
  twigA: [254, 9, 'lit'],
  twigB: [254, 13, 'lit'],
  leafA: [254, 10, 'lit'],
  leafB: [254, 19, 'lit'],
  leafC: [254, 20, 'lit'],
  rock1: [510, 1, 'lit'],
  rock4: [510, 4, 'lit'],
  rock6: [510, 6, 'lit'],
  rock14: [510, 14, 'lit'],
  rock17: [510, 17, 'lit'],
  rock18: [510, 18, 'lit'],
  rock27: [510, 27, 'lit'],
  rock28: [510, 28, 'lit'],
  stoneA: [504, 5, 'lit'],
  stoneB: [504, 6, 'lit'],
  kelp: [106, 3, 'lit'],
  tendril: [510, 23, 'lit'],
  sprout: [510, 26, 'lit'],
  fern: [510, 29, 'lit'],
});
/** The archives the pictures come from. */
export const GEM_SPRITE_ARCHIVES = Object.freeze([...new Set(Object.values(RECORDS).map(([archive]) => archive))]);

/** @typedef {{ width: number, height: number, data: Uint8Array }} Indexed a picture of palette indices, 0 see-through */
/** @typedef {{ x: number, y: number, width: number, height: number }} Frame where a picture lies in the atlas */
/** @typedef {{ frames: Frame[], metres: number, isLit: boolean }} GemSprite `metres` a pixel's side in the world */
/** @typedef {{ width: number, height: number, pixels: Uint8Array }} Sheet pictures laid out, a palette index a pixel */
/** @typedef {Sheet & { sprites: Record<string, GemSprite> }} GemAtlas */

/** Cuts a box out of a picture. @param {Indexed} from @param {number} x0 @param {number} y0 @param {number} width
 *  @param {number} height @param {(at: number) => boolean} [keeps] @returns {Indexed} */
function cutBox(from, x0, y0, width, height, keeps = () => true) {
  const data = new Uint8Array(width * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const at = (y0 + y) * from.width + x0 + x;
      if (keeps(at)) data[y * width + x] = from.data[at];
    }
  return { width, height, data };
}

/** The pixels of a picture that hang together, in groups. @param {Indexed} picture @returns {number[][]} */
function islandsOf({ width, height, data }) {
  const seen = new Uint8Array(width * height);
  const islands = [];
  for (let start = 0; start < width * height; start++) {
    if (seen[start] || !data[start]) continue;
    const island = [];
    const open = [start];
    seen[start] = 1;
    for (let at = open.pop(); at !== undefined; at = open.pop()) {
      island.push(at);
      const [x0, y0] = [at % width, Math.floor(at / width)];
      for (let y = Math.max(0, y0 - 1); y <= Math.min(height - 1, y0 + 1); y++)
        for (let x = Math.max(0, x0 - 1); x <= Math.min(width - 1, x0 + 1); x++) {
          const next = y * width + x;
          if (seen[next] || !data[next]) continue;
          seen[next] = 1;
          open.push(next);
        }
    }
    islands.push(island);
  }
  return islands;
}

/** Which of the four single stars a cut-out is, or null. The crossed ones stand in for a star that twinkles.
 *  @param {Indexed} star @param {readonly number[]} mean its mean colour */
function starKind({ width, height, data }, [red, green, blue]) {
  if (width !== height) return null;
  const isCrossed = data[0] > 0 || data[data.length - 1] > 0;
  if (blue > red) return isCrossed ? 'starCross' : 'starBlue';
  if (blue > 60 || green > red) return null;
  if (width !== (isCrossed ? 7 : 9)) return null;
  return isCrossed ? 'starYellow' : 'starGold';
}

/** The biggest single star of each colour in the spell stars. @param {Indexed[]} frames @param {Uint8Array} palette
 *  @returns {Record<string, Indexed[]>} */
function cutStars(frames, palette) {
  /** @type {Record<string, { size: number, cut: Indexed }>} */
  const best = {};
  for (const frame of frames)
    for (const island of islandsOf(frame)) {
      const columns = island.map((at) => at % frame.width);
      const rows = island.map((at) => Math.floor(at / frame.width));
      const [x0, y0] = [Math.min(...columns), Math.min(...rows)];
      const [width, height] = [Math.max(...columns) - x0 + 1, Math.max(...rows) - y0 + 1];
      if (width > STAR_MOST || height > STAR_MOST) continue;
      const own = new Set(island);
      const cut = cutBox(frame, x0, y0, width, height, (at) => own.has(at));
      const mean = [0, 1, 2].map(
        (part) => island.reduce((sum, at) => sum + palette[frame.data[at] * 3 + part], 0) / island.length,
      );
      const kind = starKind(cut, mean);
      if (kind && island.length > (best[kind]?.size ?? 0)) best[kind] = { size: island.length, cut };
    }
  return Object.fromEntries(Object.entries(best).map(([kind, { cut }]) => [kind, [cut]]));
}

/** Whether a colour of the shock spell is its ball's, and not its strands'. @param {number} index */
const isBallColour = (index) =>
  (index > 131 && index < 143) || (index > 106 && index < 111) || index === 126 || index === 205;

/** The strands of one frame of the shock spell, the ball behind them cut away. @param {Indexed} frame @returns {Indexed} */
function cutStrand({ width, height, data }) {
  const left = Uint8Array.from(data);
  const ball = [...left.keys()].filter((at) => left[at] > 131 && left[at] < 139);
  const middleX = ball.reduce((sum, at) => sum + (at % width), 0) / ball.length;
  const middleY = ball.reduce((sum, at) => sum + Math.floor(at / width), 0) / ball.length;
  let [x0, x1] = [width - 1, 0];
  left.forEach((index, at) => {
    const [x, y] = [at % width, Math.floor(at / width)];
    if (isBallColour(index) && Math.hypot(x - middleX, y - middleY) < BALL_RADIUS) left[at] = 0;
    if (left[at]) [x0, x1] = [Math.min(x0, x), Math.max(x1, x)];
  });
  if (x1 < x0) [x0, x1] = [0, width - 1];
  return cutBox({ width, height, data: left }, x0, 0, x1 - x0 + 1, height);
}

/** The dragon's head, as palette indices. @returns {Indexed} */
const dragonPicture = () => ({
  width: dragonHead.width,
  height: dragonHead.height,
  data: Uint8Array.from(globalThis.atob(dragonHead.pixels), (letter) => letter.charCodeAt(0)),
});

/** Lays pictures in rows from row `top` on, the tallest first. Answers the rows and where each picture lies.
 *  @param {Indexed[]} pictures @param {number} [top] @returns {Sheet & { places: Map<Indexed, Frame> }} */
function layOut(pictures, top = 0) {
  /** @type {Map<Indexed, Frame>} */
  const places = new Map();
  let [x, y, rowHeight] = [0, top, 0];
  for (const picture of [...pictures].sort((one, other) => other.height - one.height)) {
    if (x + picture.width > ATLAS_WIDTH) [x, y, rowHeight] = [0, y + rowHeight, 0];
    places.set(picture, { x, y, width: picture.width, height: picture.height });
    x += picture.width;
    rowHeight = Math.max(rowHeight, picture.height);
  }
  const height = y + rowHeight - top;
  const pixels = new Uint8Array(ATLAS_WIDTH * height);
  for (const [picture, place] of places)
    for (let row = 0; row < place.height; row++)
      pixels.set(
        picture.data.subarray(row * place.width, (row + 1) * place.width),
        (place.y - top + row) * ATLAS_WIDTH + place.x,
      );
  return { width: ATLAS_WIDTH, height, pixels, places };
}

/** Every frame of one record. @param {any} file a TEXTURE file @param {number} record @returns {Indexed[]} */
const framesOf = (file, record) =>
  Array.from({ length: file.getFrameCount(record) }, (_, frame) => {
    const { width, height, data } = file.getDFBitmap(record, frame);
    return { width, height, data: data.subarray(0, width * height) };
  });

/** Pictures as sprites, once they are laid out. @param {Record<string, { pictures: Indexed[], metres: number, isLit: boolean }>} kept
 *  @param {Map<Indexed, Frame>} places @returns {Record<string, GemSprite>} */
const spritesOf = (kept, places) =>
  Object.fromEntries(
    Object.entries(kept).map(([name, { pictures, ...how }]) => [
      name,
      { ...how, frames: pictures.map((picture) => /** @type {Frame} */ (places.get(picture))) },
    ]),
  );

/**
 * An atlas with a moving body's pictures under it, by the names `<prefix>/<record>`.
 * @param {GemAtlas} atlas @param {string} prefix @param {any} file the body's TEXTURE file
 * @param {readonly number[]} records @param {(record: number) => number} highOf a record's height in metres
 * @returns {GemAtlas}
 */
export function withBody(atlas, prefix, file, records, highOf) {
  const kept = Object.fromEntries(
    records.map((record) => {
      const pictures = framesOf(file, record);
      return [`${prefix}/${record}`, { pictures, metres: highOf(record) / pictures[0].height, isLit: true }];
    }),
  );
  const { places, height, pixels } = layOut(
    Object.values(kept).flatMap(({ pictures }) => pictures),
    atlas.height,
  );
  const joined = new Uint8Array(ATLAS_WIDTH * (atlas.height + height));
  joined.set(atlas.pixels);
  joined.set(pixels, ATLAS_WIDTH * atlas.height);
  const sprites = { ...atlas.sprites, ...spritesOf(kept, places) };
  return { width: ATLAS_WIDTH, height: atlas.height + height, pixels: joined, sprites };
}

/**
 * Every picture of the gem effects in one atlas of palette indices.
 * @param {(archive: number) => any} archiveOf the game's own TEXTURE file by its number (formats/textureFile.js)
 * @param {Uint8Array} palette 256 colours of three bytes @returns {GemAtlas}
 */
export function buildGemAtlas(archiveOf, palette) {
  /** @type {Record<string, { pictures: Indexed[], metres: number, isLit: boolean }>} */
  const kept = {};
  for (const [name, [archive, record, lit]] of Object.entries(RECORDS)) {
    const file = archiveOf(archive);
    const pictures = framesOf(file, record);
    const metres = METRES_A_PIXEL * (1 + file.getScale(record).height / SCALE_ONE);
    kept[name] = { pictures, metres, isLit: lit === 'lit' };
  }
  const own = (/** @type {Indexed[]} */ pictures) => ({ pictures, metres: METRES_A_PIXEL, isLit: false });
  for (const [kind, pictures] of Object.entries(cutStars(kept.stars.pictures, palette))) kept[kind] = own(pictures);
  kept.strand = own(kept.ball.pictures.slice(0, STRAND_FRAMES).map(cutStrand));
  kept.dragon = own([dragonPicture()]);
  const { places, ...atlas } = layOut(Object.values(kept).flatMap(({ pictures }) => pictures));
  return { ...atlas, sprites: spritesOf(kept, places) };
}
