// The tavern's card faces (src/render/cardFaces.js, src/render/iliacCardFaces.js) and the atlases they paint
// (cardTableDraw.js paintAtlas, iliacTableDraw.js, gambitTableDraw.js paintGambitAtlas) against dfo_scene::card_faces
// and the atlases' Rust (crates/dfo-scene/tests/portd_cards.rs): every painter's canvas calls, the pure tables, and
// iliacTableDraw's renderer calls. measureText is half an em to a letter (dfo_scene's half_em), so a fitted word fits
// the same on both sides. Writes fixtures/portd-cards/*.json.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const H = await import('../../src/render/cardFaces.js');
const I = await import('../../src/render/iliacCardFaces.js');
const T = await import('../../src/render/cardTableDraw.js');
const IT = await import('../../src/render/iliacTableDraw.js');
const G = await import('../../src/render/gambitTableDraw.js');
const { ILIAC_CARDS, ILIAC_LOCATIONS, cardById } = await import('../../src/net/iliac/iliacCards.js');
const { FOE_CARDS } = await import('../../src/systems/card/cardSources.js');
const { KG_ROSTER } = await import('../../src/net/kingsGambit.js');

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'portd-cards');
mkdirSync(out, { recursive: true });
const write = (name, v) => writeFileSync(join(out, `${name}.json`), JSON.stringify(v));

const fontPx = (f) => {
  const m = /([0-9.e+-]+)px/.exec(f);
  return m ? Number(m[1]) : 10;
};
/** A recording context with a deterministic measureText (half an em to a letter at the font now set). */
function recorder() {
  const calls = [];
  let font = '10px sans-serif';
  const ctx = new Proxy(
    {},
    {
      get: (_, k) =>
        k === 'measureText'
          ? (t) => ({ width: 0.5 * fontPx(font) * String(t).length })
          : (...a) => (calls.push([k, ...a]), undefined),
      set: (_, k, v) => {
        if (k === 'font') font = v;
        calls.push([`=${String(k)}`, v]);
        return true;
      },
    },
  );
  return { ctx, calls, measure: (t) => 0.5 * fontPx(font) * String(t).length, setFont: (f) => (font = f) };
}
const rec = (paint) => {
  const r = recorder();
  paint(r.ctx);
  return r.calls;
};

// THE HOUSE DECK
const house = {
  titles: Array.from({ length: 54 }, (_, i) => [i - 1, H.cardTitle(i - 1)]),
  faces: Array.from({ length: 52 }, (_, c) => [c, 128, 180, rec((ctx) => H.paintFace(ctx, c, 128, 180))]),
  small: [11, 24, 37, 50, 12, 0].map((c) => [c, 64, 90, rec((ctx) => H.paintFace(ctx, c, 64, 90))]),
  backs: [
    [128, 180],
    [64, 90],
  ].map(([w, h]) => [w, h, rec((ctx) => H.paintBack(ctx, w, h))]),
  charges: ['axe', 'sun', 'rose', 'dagger'].map((k) => [k, rec((ctx) => H.paintCharge(ctx, k, 20, '#112233'))]),
};
write('house', house);

// THE ILIAC FACES
const KINDS = ['unit', 'spell', 'prince', 'location', 'nope'];
const TIERS = ['common', 'magic', 'rare', 'legendary', 'aetheric', 'artifact', 'gilded', 'nope'];
const SIZES = [
  [100, 140],
  [78, 112],
  [260, 371],
  [350, 500],
];
const layout = (L) =>
  L && {
    ...L,
    art: L.art.window,
    frame: [L.frame.band, L.frame.studs, L.frame.double, L.frame.glow],
  };
const layouts = [];
for (const kind of KINDS)
  for (const tier of TIERS)
    for (const [w, h] of SIZES)
      for (const picture of [false, true]) layouts.push([kind, tier, w, h, picture, layout(I.iliacLayout(kind, tier, w, h, { picture }))]);

const WORDS = [
  { rules: '', flavor: '' },
  { rules: 'Deal 2 damage.', flavor: 'The rats of the sewers know every road.' },
  {
    rules:
      'Summon two Skeletal Warriors. When this enters play, every enemy unit loses 1 power until your next turn. Continu : draw a card for each unit you control.',
    flavor: 'Even the dead of Daggerfall march when the King calls them home, and the bells of the city toll for them.',
  },
  { rules: 'Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa '.repeat(12), flavor: 'x' },
];
const synth = [];
for (const kind of KINDS)
  for (const tier of TIERS)
    synth.push({ name: `The ${tier} ${kind} of the Iliac Bay`, kind, cost: 3, power: kind === 'spell' ? null : 4, tier, emblem: 'nope' });
const real = [...ILIAC_CARDS.slice(0, 12), ...ILIAC_LOCATIONS.slice(0, 4)];
const cards = [];
let n = 0;
for (const card of [...synth, ...real]) {
  const [w, h] = SIZES[n % SIZES.length];
  const words = WORDS[n % WORDS.length];
  const plain = { name: card.name, kind: card.kind, cost: card.cost, power: card.power ?? null, tier: card.tier, emblem: card.emblem };
  cards.push([plain, w, h, words, false, rec((ctx) => I.paintIliacCard(ctx, card, w, h, words))]);
  if (n % 3 === 0) cards.push([plain, 64, 90, words, true, rec((ctx) => I.paintIliacCard(ctx, card, 64, 90, words, { picture: true }))]);
  n++;
}
const wrapCases = [
  ['10px x', 'ab cd\nabcdefg', 20],
  ['bold 7px x', 'The rats of the sewers know every road and every wall', 60],
  ['7px x', 'Continu : draw a card\n\nfor each', 30],
  ['12px x', '', 30],
  ['12px x', 'Supercalifragilistic', 25],
];
const wrap = wrapCases.map(([font, text, w]) => {
  const r = recorder();
  r.setFont(font);
  return [font, text, w, I.wrapCardText(r.ctx, text, w)];
});
const emblems = I.EMBLEM_KEYS.map((k) => [k, rec((ctx) => I.EMBLEM_PAINTERS[k](ctx, 10, 20, 30, '#123456'))]);
const backs = [
  [100, 140],
  [64, 90],
  [350, 500],
].map(([w, h]) => [w, h, rec((ctx) => I.paintIliacBack(ctx, w, h))]);
write('iliac', { keys: [...I.EMBLEM_KEYS], layouts, cards, wrap, emblems, backs });

// THE ATLASES
const gambit = G.GAMBIT_ATLAS_KEYS.map((key) => {
  const calls = rec((ctx) => {
    if (key === 'back') I.paintIliacBack(ctx, G.GAMBIT_CELL_W, G.GAMBIT_CELL_H);
    else if (key[0] === 'k') H.paintFace(ctx, Number(key.slice(1)) * 13 + H.RANK_KING, G.GAMBIT_CELL_W, G.GAMBIT_CELL_H);
    else {
      const u = KG_ROSTER.find((x) => `u${x.id}` === key);
      I.paintIliacCard(ctx, cardById(FOE_CARDS[u.id]), G.GAMBIT_CELL_W, G.GAMBIT_CELL_H, undefined, { picture: true });
    }
  });
  return [key, calls];
});
// the whole atlas, as the JS paints it: each cell the calls above between its save/translate and restore
const gambitAtlas = rec((ctx) => G.paintGambitAtlas(ctx));
const cloth = rec((ctx) => T.paintAtlas(ctx));
const iliacAtlas = rec((ctx) => IT.paintIliacAtlas(ctx));

// iliacTableDraw's renderer calls, as a stream
const stream = [];
let next = 0;
const renderer = {
  createMesh: (m) => {
    const id = next++;
    stream.push(['make', id, m.positions.length / 3, Array.from(m.uvs.slice(0, 8))]);
    return { id };
  },
  destroyMesh: (m) => stream.push(['destroy', m.id]),
  drawMesh: (m, mat, remap, opts) => stream.push(['draw', m.id, Array.from(mat), !!opts?.noShadow]),
  uploadTexture: (a, r, c) => stream.push(['upload', c.width, c.height]),
  releaseTexture: () => stream.push(['release']),
};
const doc = {
  createElement: () => ({
    width: 0,
    height: 0,
    getContext() {
      const r = recorder();
      return new Proxy(r.ctx, {
        get: (t, k) => (k === 'getImageData' ? (x, y, w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }) : t[k]),
      });
    },
  }),
};
const td = IT.createIliacTableDraw(renderer, { doc });
const first = ILIAC_CARDS[0].id;
const frames = [
  [
    { card: first, pos: [0.1, 0.8, -0.2], yaw: 0.4 },
    { card: null, pos: [0, 0.8, 0], yaw: 1.2, roll: Math.PI },
    { card: 'nope', pos: [0.3, 0.81, 0.1], yaw: 0 },
  ],
  [
    { card: first, pos: [0.1, 0.8, -0.2], yaw: 0.4 },
    { card: ILIAC_LOCATIONS[0].id, pos: [-0.3, 0.8, 0.2], yaw: -0.7, roll: 0.1 },
  ],
];
const draws = frames.map((f) => {
  stream.length = 0;
  td.draw(f);
  return [...stream];
});
const count = td.meshCount();
stream.length = 0;
td.destroy();
const destroyed = [...stream];
write('atlases', {
  gambit,
  gambitAtlas,
  cloth,
  iliacAtlas,
  iliac: {
    clothCards: [...IT.ILIAC_CLOTH_CARDS],
    rows: IT.ILIAC_ATLAS_ROWS,
    cells: [first, ILIAC_LOCATIONS[0].id, 'nope', null].map((id) => [id, IT.iliacAtlasCell(id), IT.iliacCellUv(IT.iliacAtlasCell(id))]),
    frames,
    draws,
    count,
    destroyed,
  },
});
