// @ts-check
// The crossbow carried at a run, as a gun is (gun/gunSprint.js): the forge's own frames (tools/sprite-forge/fpcrossbow.py,
// specs/CROSSBOW.json), the owner's crossbow low across the chest in both hands, six frames a stride. Each frame is
// two of the forge's held layers, the metal's crossbow (`_CrossbowIron`, never dyed: each metal is its own model) and
// the hands over it in the gauntlets worn (`_Hands`, `_HandsDaedric`). Without them the shipped strip in the bare
// glove stands. Drawn only with the forge's art on; a pair keeps its own frames at a run.

import { forgeHeldStrip } from './gun/gunForge.js';
import { sprintOfStrip } from './gun/gunSprint.js';
import { crossbowMetalName } from './crossbowFeel.js';
import { decodePng } from '../systems/textureReplacement.js';
import { APP_ROOT } from '../systems/appRoot.js';

/** The carry's strip: six frames a stride, each the forge's 320 x 170 canvas on the screen's foot (the spec's record
 *  0), one a metal under `art/crossbow/`. */
export const CROSSBOW_SPRINT = Object.freeze({ frames: 6, cellW: 320, cellH: 170, archive: 'CROSSBOW', record: 0 });

/** The forge's own layer of a metal's crossbow (`CrossbowIron`). @param {number} material */
export const crossbowSprintLayer = (material) => {
  const metal = crossbowMetalName(material);
  return `Crossbow${metal[0].toUpperCase()}${metal.slice(1)}`;
};

/** The shipped strip of a metal's carry, in the bare glove. @param {number} material */
export const crossbowSprintFile = (material) => `art/crossbow/crossbow-${crossbowMetalName(material)}-sprint.png`;

/**
 * A crossbow's carry at a run: the forge's layers in the gauntlets worn, else the shipped strip; cut at half alpha and
 * uploaded, in gunSprint.js's shape (`sprintArt` reads it). Null when neither is in.
 * @param {any} renderer
 * @param {{ material?: number, tint?: ((img: any) => any) | null, key?: string, hand?: string | null,
 *   handDye?: number | null, palette?: any, ask?: any, fetch?: ((file: string) => Promise<Uint8Array>) | null,
 *   decode?: (bytes: Uint8Array) => Promise<any> }} [opts]
 */
export async function loadCrossbowSprint(
  renderer,
  {
    material = 1,
    tint = null,
    key = '',
    hand = null,
    handDye = null,
    palette = null,
    ask = undefined,
    fetch: fetchStrip = null,
    decode = decodePng,
  } = {},
) {
  const spec = CROSSBOW_SPRINT;
  const file = crossbowSprintFile(material);
  let strip = await forgeHeldStrip(spec.archive, crossbowSprintLayer(material), spec, {
    hand,
    handDye,
    palette,
    ask,
    record: spec.record,
  });
  if (!strip) {
    try {
      const bytes = fetchStrip
        ? await fetchStrip(file)
        : await (async () => {
            const response = await fetch(
              new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href,
            );
            if (!response.ok) throw new Error(`${file}: ${response.status}`);
            return new Uint8Array(await response.arrayBuffer());
          })();
      strip = await decode(bytes);
    } catch {
      return null; // no carry drawn: the crossbow keeps its own hold at a run
    }
  }
  return sprintOfStrip(renderer, strip, spec, `crossbow:${file}:sprint${key}`, tint);
}
