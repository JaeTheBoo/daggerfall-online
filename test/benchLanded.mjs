// The forge's index as it stands once the driver's strips land (tools/sprite-forge/driving.py): each body draws the
// bench's two moves at its idle's cell, in every layer it draws mounted but the horse's own. The suites of the seated
// driver read it (test/systems/studioArt/forge_seated.test.js and the sprite's and the peers' beside it).
import LOOKS from '../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { HORSE_LAYER, forgeLayerPaths } from '../src/systems/studioArt/forgeLayers.js';
import { dressedArchive } from '../src/systems/studioArt/forgeDressed.js';
import { personDressLook } from '../src/systems/studioArt/forgePersonLook.js';

/** The index with the bench's strips landed. */
export function benchLanded(looks = LOOKS) {
  const out = structuredClone(looks);
  for (const own of Object.values(out.bodies)) {
    own.anims.benchidle = { ...own.anims.idle, frames: 1 };
    own.anims.benchdrive = { ...own.anims.idle, frames: 4 };
    for (const [layer, anims] of Object.entries(own.layers)) {
      if (anims.includes('horseidle') && layer !== HORSE_LAYER && !layer.startsWith(`${HORSE_LAYER}_`)) anims.push('benchidle', 'benchdrive');
    }
  }
  return out;
}

/** A person's standing and seated looks in `slots` on class archive `base`, registered on the landed index (nothing
 *  composed): `{ standing, seated }`, each its archive. */
export function benchArchives(slots, base = 488) {
  const looks = benchLanded(), listed = new Set(forgeLayerPaths(looks));
  const io = { strips: { listed, strip: async () => null }, register: () => 0, looks };
  return {
    standing: dressedArchive(personDressLook(base, slots, { looks, listed }), io),
    seated: dressedArchive(personDressLook(base, slots, { looks, listed, seated: true }), io),
  };
}
