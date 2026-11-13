// The survival items' pictures on the texture door - apart from items.js, whose rules the account Worker bundles: the
// tents reach the player's classic files (systems/classicArt.js), which a Worker never holds (test/server/
// accountdeploy.test.js walks the bundle).
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';
import { rebuiltPicture } from '../rebuiltPicture.js';   // A picture that is Daggerfall's own, built from the player's files
import { forgeStandIn, fetchForgeRender } from '../studioArt/forgeRender.js';
import { VENDOR_ICON_FILES } from './food.js';
import DERIVED_ICONS from './derivedIcons.json' with { type: 'json' };

/** The tent's two reskins - records of REAL archives (TEXTURE.050 record 7, the canvas; TEXTURE.067 record
 *  10, the pole), so they register WITHOUT `standIn` and the pipeline swaps only these two records. */
export const VENDOR_TENT_FILES = Object.freeze(['50_7-0', '67_10-0']);
/** The pictures that are Daggerfall's own records alone - the tent's two (TEXTURE.050 record 7, TEXTURE.067 record 10;
 *  derivedIcons.json). Or null. */
export const derivedIconSpec = (name) => (Object.hasOwn(DERIVED_ICONS, name) ? DERIVED_ICONS[name] : null);
/** OUR OWN PICTURES, each the item forge's render (tools/sprite-forge/items/survival.py): raw meat and the waterskin,
 *  and the spoiled faces - each fresh food's own model (itemArt's row) and the raw meat's, rendered at the spoil stage
 *  its record names (record 0 mouldy, record 1 rotten; tools/sprite-forge/items/kit.py SPOIL). Each name's render
 *  stands under the forge's survival folder. */
export const OWN_ICONS = Object.freeze(
  Object.fromEntries(
    [532, 533, 534, 535, 536, 537, 538].flatMap((archive) => [`${archive}_0-0`, `${archive}_1-0`])
      .concat(['538_2-0', '539_0-0'])
      .map((name) => [name, Object.freeze({ path: `forge/survival/${name}.png` })]),
  ),
);
export const ownIconSpec = (name) => (Object.hasOwn(OWN_ICONS, name) ? OWN_ICONS[name] : null);
let _iconsInstalled = false;
/** A name's entry: our own, a forge stand-in that fetches its render; a tent's, rebuilt through the session's classic
 *  reader in its spec's own palette (the texture door's `build(ctx)` context reads ART_PAL alone). */
const vendorEntry = (f, standIn, art, fetchBytes) => {
  const m = /^(\d+)_(\d+)-(\d+)$/.exec(f), own = ownIconSpec(f);
  const at = { archive: Number(m[1]), record: Number(m[2]), frame: Number(m[3]) };
  if (own) return forgeStandIn({ ...at, path: own.path, fetchBytes });
  const spec = derivedIconSpec(f);
  return { ...at, fileName: f, standIn, selfBuilt: true, build: () => rebuiltPicture(spec, art) };
};
/** Register the survival pictures with the texture pipeline (once; a test may pass `art`, its own classic reader, and
 *  `fetchBytes`, the renders served from the tree). The icons are archives that exist ONLY as this art (`standIn`); the
 *  tent's two are records of real archives. */
export function installSurvivalIcons({ art = undefined, fetchBytes = fetchForgeRender } = {}) {
  if (_iconsInstalled && vendorTextureCount() > 0) return 0;   // once - unless the registry was cleared under it (a test's reset)
  _iconsInstalled = true;
  return addVendorTextures([
    ...VENDOR_ICON_FILES.map((f) => vendorEntry(f, true, art, fetchBytes)),
    ...VENDOR_TENT_FILES.map((f) => vendorEntry(f, false, art, fetchBytes)),
  ]);
}
