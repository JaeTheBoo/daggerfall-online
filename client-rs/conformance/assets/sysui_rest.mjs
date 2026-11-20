// The rest window, the Grimoire dress and the drawn icons, run through the JS that owns each rule: restWindow.js's
// rects and hits, grimoireDress.js's colour laws, grimoireArt.js's tables and its game-grid mean (on a made-up
// picture), iconKit.js's paths, and the icons' still drawings as profileIcons.js lays them out (as JSON). The crate
// dfo-ui-systems's tests/rest.rs matches them. Numbers, owner-written strings and hashes only; no game data.
//
// `SYSUI_WRITE_ICONS=1 node conformance/assets.fixture.mjs` also rewrites crates/dfo-ui-systems/src/icons/art.json,
// the still drawings the crate renders; the fixture holds that JSON's hash so a stale copy fails the test.
import { register } from 'node:module';
import { existsSync, writeFileSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const fnv = (s) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h;
};

/** A canvas stand-in with just the calls grimoireArt's pixel work makes. */
function fakeDoc() {
  const mk = (w, h) => {
    const c = { width: w, height: h, _d: null };
    Object.defineProperty(c, 'data', {
      get() {
        if (!this._d || this._d.length !== this.width * this.height * 4) this._d = new Uint8ClampedArray(this.width * this.height * 4);
        return this._d;
      },
    });
    const g = {
      getImageData: () => ({ data: new Uint8ClampedArray(c.data) }),
      createImageData: (ww, hh) => ({ data: new Uint8ClampedArray(ww * hh * 4) }),
      putImageData: (d) => c.data.set(d.data),
    };
    c.getContext = () => g;
    return c;
  };
  return { createElement: () => mk(0, 0), mk };
}

/** profileIcons.js's drawing as a plain tree: `[tag, attrs, kids]`. */
function svgDoc() {
  const node = (tag) => ({
    tag,
    attrs: {},
    kids: [],
    setAttribute(k, v) {
      this.attrs[k] = v;
    },
    append(...n) {
      this.kids.push(...n);
    },
  });
  const plain = (n) => [n.tag, n.attrs, n.kids.map(plain)];
  return { createElementNS: (_ns, tag) => node(tag), plain };
}

async function iconArt() {
  const p = await import('../../../src/ui/profileIcons.js');
  const e = await import('../../../src/ui/effectEmblems.js');
  const doc = svgDoc();
  const out = {};
  const keep = (n) => {
    const [tag, a, kids] = doc.plain(n);
    for (const k of ['class', 'role', 'aria-label', 'width', 'height']) delete a[k];
    return [tag, a, kids];
  };
  for (const key of Object.keys(p.ICON_ART)) out[`icon:${key}`] = keep(p.profileIconNode(doc, key, 'c', 64, { still: true }));
  for (const id of Object.keys(e.EMBLEM_ART)) {
    const [slot, key] = id.split(':');
    out[`emblem:${id}`] = keep(e.effectEmblemNode(doc, slot, key, 'c', 64, { still: true }));
  }
  return JSON.stringify(out);
}

export default async function sysuiRest() {
  const rest = await import('../../../src/ui/restWindow.js');
  const rs = await import('../../../src/systems/rest/restSession.js');
  const dress = await import('../../../src/ui/grimoireDress.js');
  const art = await import('../../../src/ui/grimoireArt.js');
  const kit = await import('../../../src/ui/icons/iconKit.js');

  const hits = [];
  for (const panelW of [154, 150]) {
    for (let y = 48; y < 92; y += 3.5) for (let x = 70; x < 250; x += 4.5) hits.push([panelW, x, y, rest.restButtonAt(x, y, panelW)]);
  }
  const stops = [];
  for (let y = 70; y < 90; y += 1.5) for (let x = 135; x < 185; x += 2.5) stops.push([x, y, rest.restStopHit(x, y)]);
  const vitals = [
    { health: 40.7, maxHealth: 80, fatigue: 12, magicka: 3.9 },
    { health: 'x', maxHealth: 1e3, fatigue: -1.5, magicka: undefined },
  ].map((v) => rest.restVitalsLine(v));

  const colours = [];
  for (let r = 0; r < 256; r += 51) for (let g = 0; g < 256; g += 51) for (let b = 0; b < 256; b += 51) colours.push(`#${[r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('')}`);
  colours.push('#f4e04c', '#e9e4d9', '#c08a3e', 'rgba(255, 255, 255, 0.5)', 'rgb(10 200 30 / 40%)', '#abc', '#abcd', 'white', 'black', 'transparent', 'nope');
  const laws = colours.map((c) => [c, dress.inkColour(c), dress.woodColour(c), dress.woodWash(c), dress.washColour(c), dress.lineColour(c), dress.lineColour(c, true)]);
  const words = ['Cancel', 'E Leave', ' never mind ', 'Go back home', 'Strength', 'luck ', 'Magicka', 'Open the map', 'Items', 'mapping'];

  const doc = fakeDoc();
  const pic = doc.mk(31, 20);
  for (let i = 0; i < pic.data.length; i++) pic.data[i] = (i * 37 + (i >> 2) * 11) % 256;
  const grid = art.toGameGrid(doc, pic);

  const icons = await iconArt();
  if (process.env.SYSUI_WRITE_ICONS) writeFileSync(new URL('../../crates/dfo-ui-systems/src/icons/art.json', import.meta.url), icons + '\n');

  return {
    rest: {
      rects: rest.REST_RECTS,
      counter: rest.REST_COUNTER_RECT,
      counterText: rest.REST_COUNTER_TEXT_RECT,
      stop: rest.REST_STOP_RECT,
      counterX: rest.REST_COUNTER_X,
      panelY: rest.REST_PANEL_Y,
      hits,
      stops,
      vitals,
      loiterOffer: rest.LOITER_OFFER_LINE,
      prompts: [rs.REST_PROMPT, rs.LOITER_PROMPT, rs.ILLEGAL_REST_WARNING],
      promptMax: rs.PROMPT_MAX_CHARS,
      promptInitial: rs.PROMPT_INITIAL,
    },
    dress: {
      laws,
      snap: [1, 16, 20, 21, 40, 41, 100].map((v) => [v, dress.snapSize(v)]),
      words: words.map((w) => [w, dress.CANCEL_WORDS.test(w), dress.EXIT_WORDS.test(w), dress.ATTRIBUTE_WORD.test(w), dress.VITAL_WORD.test(w), dress.DIAL_WORD.exec(w)?.[1]?.toLowerCase() ?? null]),
      tones: dress.GRIM_TONES,
      rarity: dress.RARITY_INK,
    },
    art: {
      crops: Object.entries(art.GRIMOIRE_CROPS).map(([n, c]) => [n, c.img, c.box, c.make, c.crisp !== false, c.clarity ?? [], c.contrast ?? 1, art.nativeSize(n)]),
      dials: Object.keys(art.DIAL_ICONS).map((n) => [n, art.dialIconBox(n), art.dialIconSize(n), art.dialArtName(n), fnv(JSON.stringify(art.DIAL_ICONS[n].cells ? art.dialRows(n) : []))]),
      grids: [[1920, 1080, 1], [1280, 720, 2], [3840, 2160, 1.5], [640, 400, 1]].map(([w, h, d]) => [w, h, d, art.grimoireGrid(w, h, d), art.deskScale(w, h)]),
      grid: [grid.width, grid.height, Array.from(grid.getContext().getImageData().data)],
    },
    kit: {
      gear: kit.gearPath(32, 31, 20.4, 17.2, 12),
      star: kit.starPath(32, 32, 10, 4.5, 5),
      star2: kit.starPath(10, 12, 3, 1, 4, 0.3),
      glint: kit.glintPath(48, 15.4, 4.4),
    },
    icons: { hash: fnv(icons), keys: Object.keys(JSON.parse(icons)) },
  };
}
