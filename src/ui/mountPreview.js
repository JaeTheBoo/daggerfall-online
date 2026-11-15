// @ts-check
// STOREFRONT: A MOUNT LOOK TRIED ON - the forge's horse from the side in the look, its own pieces and materials
// (systems/horse/horsePortrait.js, the composer the rider's horse is drawn by), on a canvas of its own with the look's
// beat drawn over it: embers and smoke, light wisping off a ghost, sun motes, sparks and steam. Before the studio's
// strips are up, the cart's horse's side view (systems/horse/horseArt.js) dyed on the picture stands in. With the Daggerfall
// Online art switch off, or neither of the forge's pictures there, Horse Cart and Cargo's own side view is dyed, as the
// world draws that horse. For the profile's Mount slot and the shop's panels. Still for less motion. Not a DFU member.
import { recolorHorse, withMountLook } from '../systems/horse/horseCoats.js';
import { VIEW_SIDE } from '../systems/horse/mountPaint.js';
import { prefersReducedMotion } from '../systems/hitFlash.js';   // the viewer's less motion, read live
import { ownHorsePicture, horseDyeOptions } from '../systems/horse/horseArt.js';   // The picture, ours, and how its tack is spared

/** The picture the preview dyes (the side view) and its scale on the canvas (whole pixels, the art's own). */
export const MOUNT_PREVIEW_FILE = 'horse3.png';
export const MOUNT_PREVIEW_SCALE = 2;
/** Where on the picture (shares of its width and height, from its top left) the hooves strike and the mane runs -
 *  read off the forge's side view (horseArt.js), its head to the left. */
export const MOUNT_PREVIEW_MARKS = Object.freeze({ hooves: Object.freeze([0.38, 0.42, 0.75, 0.79]), ground: 0.97, mane: Object.freeze([0.18, 0.17]), chest: Object.freeze([0.34, 0.5]) });
/** The same, read off Horse Cart and Cargo's own side view (vendor/horse-cart-and-cargo). */
export const MOUNT_PREVIEW_MOD_MARKS = Object.freeze({ hooves: Object.freeze([0.2, 0.33, 0.7, 0.83]), ground: 0.94, mane: Object.freeze([0.18, 0.2]), chest: Object.freeze([0.24, 0.5]) });
/** Each look's beat drawn over the picture: its particles' colours, how many a second, and how they move. */
export const MOUNT_PREVIEW_BEAT = Object.freeze({
  warhorse: Object.freeze({ rate: 26, from: 'hooves', c: Object.freeze(['#ff9a3c', '#d2280a', '#3a2a2a']), rise: 40, life: 1.0 }),
  spectral: Object.freeze({ rate: 16, from: 'body', c: Object.freeze(['#cfeeff', '#7fb8ff']), rise: 12, life: 1.4 }),
  dawnfire: Object.freeze({ rate: 22, from: 'mane', c: Object.freeze(['#fff2a8', '#ffb42e', '#ff6a14']), rise: 30, life: 0.8 }),
  automaton: Object.freeze({ rate: 14, from: 'chest', c: Object.freeze(['#eef2f5', '#ffd27a', '#7fd8ff']), rise: 18, life: 1.2 }),
});

/** @type {Promise<{ width: number, height: number, data: Uint8Array, spare: Uint8Array | null } | null> | null} the picture, fetched once */
let _art = null;
/** The side view, fetched once; a fetch that fails answers none and is forgotten. */
const ownArt = () => (_art ??= ownHorsePicture(MOUNT_PREVIEW_FILE).catch(() => { _art = null; return null; }));
/** The forge's horse in a look (horsePortrait.js), read when first asked; none before the studio is up. */
const forgedArt = (/** @type {number} */ code) => import('../systems/horse/horsePortrait.js').then((portrait) => portrait.forgeHorsePicture(code)).catch(() => null);
/** Whether the Daggerfall Online art switch is on, read when a look is set: off, neither of the forge's pictures is asked. */
const forgeSwitch = () => import('../systems/studioArt/studioArt.js').then((studio) => studio.forgeArtOn(), () => false);

const fileUrl = (/** @type {string} */ file) => new URL(`../../vendor/horse-cart-and-cargo/Textures/${file}`, import.meta.url).href;
/** @type {Promise<ImageData|null>|null} Horse Cart and Cargo's side view, read once */
let _modArt = null;
function modArt() {
  if (_modArt) return _modArt;
  _modArt = new Promise((resolve) => {
    const Img = /** @type {any} */ (globalThis).Image;
    if (!Img || !globalThis.document) { resolve(null); return; }
    const img = new Img();
    img.onload = () => {
      try {
        const page = document.createElement('canvas'); page.width = img.width; page.height = img.height;
        const pen = /** @type {CanvasRenderingContext2D} */ (page.getContext('2d'));
        pen.drawImage(img, 0, 0);
        resolve(pen.getImageData(0, 0, img.width, img.height));
      } catch { resolve(null); }
    };
    img.onerror = () => resolve(null);
    img.src = fileUrl(MOUNT_PREVIEW_FILE);
  });
  return _modArt;
}

/**
 * A preview: `node` its canvas, `set(key)` the look (null: the horse as drawn), `dispose()` its clock stopped.
 * @param {Document} doc @param {{ coat?: number, reduced?: boolean | (() => boolean), picture?: () => Promise<any>, forged?: (code: number) => Promise<any>, modPicture?: () => Promise<any>, forgeOn?: () => boolean | Promise<boolean> }} [o]
 * `coat` the horse's own look's code under it; `reduced` less motion - read each frame, or fixed; `picture` the side
 * view's loader (top row first, as horseArt.js builds it); `forged` the forge's horse in a look (horsePortrait.js), tried
 * first; `modPicture` Horse Cart and Cargo's side view, tried last; `forgeOn` the Daggerfall Online art switch
 */
export function mountPreview(doc, { coat = 0, reduced = () => prefersReducedMotion(), picture = ownArt, forged = forgedArt, modPicture = modArt, forgeOn = forgeSwitch } = {}) {
  // AUDIT-STOREFRONT II (lane C 6): less motion read as each frame is drawn (render/effectStage.js's way), so a player
  // who changes it with the card open is followed - read once, the preview kept the old choice for the card's life
  const still = typeof reduced === 'function' ? reduced : () => !!reduced;
  const canvas = doc.createElement('canvas');
  canvas.className = 'mountpreview';
  canvas.setAttribute?.('aria-hidden', 'true');
  const g = canvas.getContext?.('2d') ?? null;
  let key = /** @type {string|null} */ (null), pic = /** @type {HTMLCanvasElement|null} */ (null), raf = 0, alive = true, last = 0, owed = 0;
  let marks = /** @type {typeof MOUNT_PREVIEW_MARKS | typeof MOUNT_PREVIEW_MOD_MARKS} */ (MOUNT_PREVIEW_MARKS);   // the drawn picture's own
  /** the picture last drawn - under less motion, with nothing moving, it is not drawn again */
  let painted = /** @type {HTMLCanvasElement|null} */ (null);
  /** @type {{ x: number, y: number, vx: number, vy: number, age: number, life: number, c: string, s: number }[]} */
  const parts = [];
  /** `how`: 'own' the forge's horse already in its look, 'forge' the forge's side view, 'mod' Horse Cart and Cargo's. */
  function dye(/** @type {{ width: number, height: number, data: Uint8Array<ArrayBuffer> | Uint8ClampedArray<ArrayBuffer>, spare?: Uint8Array|null }} */ art, how = 'forge') {
    const colors = new Uint8Array(art.data.buffer, art.data.byteOffset, art.data.byteLength);
    const d = how === 'own' ? { colors: art.data } : recolorHorse({ width: art.width, height: art.height, colors }, withMountLook(coat, key), how === 'mod' ? { bottomFirst: false, view: VIEW_SIDE } : horseDyeOptions(art, VIEW_SIDE, false));
    marks = how === 'mod' ? MOUNT_PREVIEW_MOD_MARKS : MOUNT_PREVIEW_MARKS;
    const p = doc.createElement('canvas'); p.width = art.width; p.height = art.height;
    const pg = /** @type {CanvasRenderingContext2D} */ (p.getContext('2d'));
    pg.putImageData(new ImageData(new Uint8ClampedArray(d.colors.buffer, d.colors.byteOffset, art.width * art.height * 4), art.width, art.height), 0, 0);
    pic = p;
    canvas.width = art.width * MOUNT_PREVIEW_SCALE; canvas.height = art.height * MOUNT_PREVIEW_SCALE;
  }
  function emit(/** @type {any} */ beat, /** @type {number} */ W, /** @type {number} */ H) {
    const M = marks, r = Math.random;
    let x, y;
    if (beat.from === 'hooves') { x = M.hooves[Math.floor(r() * 4)] * W; y = M.ground * H; }
    else if (beat.from === 'mane') { x = (M.mane[0] + r() * 0.16) * W; y = (M.mane[1] + r() * 0.08) * H; if (r() < 0.4) { x = M.hooves[Math.floor(r() * 4)] * W; y = M.ground * H; } }
    else if (beat.from === 'chest') { x = M.chest[0] * W; y = M.chest[1] * H; if (r() < 0.5) { x = M.hooves[Math.floor(r() * 4)] * W; y = M.ground * H; } }
    else { x = (0.15 + r() * 0.75) * W; y = (0.2 + r() * 0.5) * H; }
    parts.push({ x, y, vx: (r() - 0.5) * 14 + (beat.from === 'body' ? 10 : 0), vy: -beat.rise * (0.5 + r()), age: 0, life: beat.life * (0.6 + 0.8 * r()), c: beat.c[Math.floor(r() * beat.c.length)], s: 1 + r() * 2.2 });
  }
  function draw(/** @type {number} */ now) {
    raf = 0;
    if (!alive || !g || canvas.isConnected === false) return;
    const dt = last ? Math.min(0.05, (now - last) / 1000) : 0;
    last = now;
    raf = globalThis.requestAnimationFrame?.(draw) ?? 0;   // the clock runs on under less motion, so its end is seen too
    const calm = still();
    if (calm && !parts.length && painted === pic) return;
    painted = pic;
    g.imageSmoothingEnabled = false;
    g.clearRect(0, 0, canvas.width, canvas.height);
    if (pic) g.drawImage(pic, 0, 0, canvas.width, canvas.height);
    const beat = key ? MOUNT_PREVIEW_BEAT[/** @type {keyof typeof MOUNT_PREVIEW_BEAT} */ (key)] : null;
    if (beat && !calm) {
      owed += dt * beat.rate;
      while (owed >= 1) { owed -= 1; emit(beat, canvas.width, canvas.height); }
    }
    g.globalCompositeOperation = 'lighter';
    for (let i = parts.length - 1; i >= 0; i--) {
      const p = parts[i];
      p.age += dt; p.x += p.vx * dt; p.y += p.vy * dt; p.vy *= 0.985;
      if (p.age >= p.life) { parts.splice(i, 1); continue; }
      g.globalAlpha = Math.max(0, 1 - p.age / p.life) * 0.9;
      g.fillStyle = p.c;
      g.fillRect(Math.round(p.x), Math.round(p.y), Math.ceil(p.s), Math.ceil(p.s));
    }
    g.globalAlpha = 1; g.globalCompositeOperation = 'source-over';
  }
  const kick = () => { if (!raf && alive) raf = globalThis.requestAnimationFrame?.(draw) ?? 0; };
  return {
    node: canvas,
    set(/** @type {string|null} */ next) {
      key = typeof next === 'string' && Object.hasOwn(MOUNT_PREVIEW_BEAT, next) ? next : null;
      parts.length = 0;
      const asked = key;
      const either = (/** @type {() => any} */ ask) => Promise.resolve().then(ask).catch(() => null);
      const forge = async () => {
        if (!(await either(forgeOn))) return null;
        const own = await either(() => forged(withMountLook(coat, asked)));
        if (own) return { art: own, how: 'own' };
        const art = await either(picture);
        return art ? { art, how: 'forge' } : null;
      };
      forge().then(async (got) => got ?? { art: await either(modPicture), how: 'mod' })
        .then(({ art, how }) => { if (alive && art && asked === key) { dye(art, how); kick(); } });
    },
    dispose() { alive = false; if (raf) globalThis.cancelAnimationFrame?.(raf); raf = 0; },
  };
}
