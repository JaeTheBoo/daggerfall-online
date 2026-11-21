// A bundle's contents in the Aurum shop, against the Rust (crates/dfo-rulesn shop_bundle): the real shopBundleRows over
// random flows - the card's rows held or not (or no card), a wardrobe listing keys under each kind (or none, or not an
// object), and bundles' own gives lists with ids no ware has. The first case names every ware and kind word as the
// window says them (the host's text, which the Rust takes in).
const src = '../../../src/';
const S = await import(`${src}ui/enhanced/enhancedShop.js`);
const { SHOP_WARES } = await import(`${src}net/shopLaw.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8807);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const some = (xs, p) => xs.filter(() => rng() < p);

add('names', [SHOP_WARES.map((w) => w.id)], S.shopBundleRows({}, { gives: SHOP_WARES.map((w) => w.id) }).map((r) => [r.name, r.kind]));

const ids = SHOP_WARES.map((w) => w.id);
const keysOf = (kind) => SHOP_WARES.filter((w) => w.kind === kind).map((w) => w.key);
const bundles = SHOP_WARES.filter((w) => w.gives?.length);
for (let k = 0; k < 150; k++) {
  const flow = {};
  if (rng() < 0.8) flow.shop = { wares: some(ids, 0.3).map((id) => ({ id, held: pick([true, false, 1, 0, null]) })) };
  const r = rng();
  if (r < 0.1) flow.wardrobe = pick([0, '', false, null]);
  else if (r < 0.85) {
    const wd = {};
    for (const [f, kind] of [['titles', 'title'], ['glyphs', 'glyph'], ['auras', 'aura'], ['armoryHeld', 'armory'], ['icons', 'icon']])
      if (rng() < 0.7) wd[f] = rng() < 0.9 ? [...some(keysOf(kind), 0.3), 'nope'] : 'x';
    if (rng() < 0.7) wd.effectsHeld = Object.fromEntries(['kill', 'portal', 'mount'].map((kind) => [kind, some(keysOf(kind), 0.3)]));
    flow.wardrobe = wd;
  }
  const gives = rng() < 0.7 ? [...pick(bundles).gives] : [...some(ids, 0.15), ...(rng() < 0.3 ? ['title:none'] : [])];
  add('rows', [flow, gives], S.shopBundleRows(flow, { gives }));
}
console.log(`dfo-rulesn g_shop_bundle: ${write('g_shop_bundle.json')} cases`);
