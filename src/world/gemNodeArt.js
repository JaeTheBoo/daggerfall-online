// @ts-check
// How a gem vein and an Amber Tree look: one free 3D rock in seven gems' colours, and four sizes of amber drop for a
// tree's trunk. The rock stands on the model door and the pictures on the texture door, as a mod's do, so the renderer
// draws them as it draws Daggerfall's own. gemNodePictures.json names each picture, its author and its licence.
import ROCK from '../assets/gemvein/gemRock.json' with { type: 'json' };
import { registerCustomModel } from './customModels.js';
import { addVendorTextures } from '../systems/textureReplacement.js';
import { APP_ROOT } from '../systems/appRoot.js';
import { VEIN_GEM_KINDS } from '../net/gemTables.js';

/** The archive of the nodes' pictures (world/eliteGates/pseudoArchives.js registers it). */
export const GEM_NODE_ARCHIVE = 38392;
/** The folder under the site's root the pictures are served from. */
export const GEM_NODE_ART_DIR = 'art/gem-nodes';

/** The first of the rocks' model ids, one a gem in VEIN_GEM_KINDS' order, as the rocks' records are. */
const FIRST_ROCK_MODEL = 864340;
/** A gem's rock on the model door. @param {string} gem */
export const gemRockModel = (gem) => FIRST_ROCK_MODEL + VEIN_GEM_KINDS.indexOf(gem);

/** The amber drops' records, smallest first, after the rocks'. */
export const AMBER_DROP_RECORDS = Object.freeze([0, 1, 2, 3].map((size) => VEIN_GEM_KINDS.length + size));

/** Every picture: its file and its record. */
export const GEM_NODE_ART = Object.freeze([
  ...VEIN_GEM_KINDS.map((gem, record) => Object.freeze({ file: `vein-${gem}.png`, record })),
  ...AMBER_DROP_RECORDS.map((record, size) => Object.freeze({ file: `amber-drop-${size + 1}.png`, record })),
]);

/** The rock's own box at its natural size, `[least x, y, z, most x, y, z]` in metres, its foot on the ground. */
export const GEM_ROCK_BOX = Object.freeze(
  [Math.min, Math.max].flatMap((edge) =>
    [0, 1, 2].map((axis) => edge(...ROCK.positions.filter((_, i) => i % 3 === axis))),
  ),
);

/** One gem's rock, as the model door builds one. @param {number} record */
function rockModel(record) {
  return {
    positions: new Float32Array(ROCK.positions),
    normals: new Float32Array(ROCK.normals),
    uvs: new Float32Array(ROCK.uvs),
    indices: new Uint32Array(ROCK.indices),
    subMeshes: [
      {
        textureArchive: GEM_NODE_ARCHIVE,
        textureRecord: record,
        startIndex: 0,
        primitiveCount: ROCK.indices.length / 3,
      },
    ],
    doors: [],
  };
}

/** A picture's bytes off the site's root, never the document's. @param {string} file */
async function fetchPicture(file) {
  const base = APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/';
  const response = await fetch(new URL(`${GEM_NODE_ART_DIR}/${file}`, base).href);
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

let registered = false;
/**
 * The seven rocks on the model door and the pictures on the texture door, once. A picture is fetched when something
 * first draws it.
 * @param {{ fetchBytes?: (file: string) => Promise<Uint8Array> }} [options] `fetchBytes` a test's door
 */
export function registerGemNodeArt({ fetchBytes = fetchPicture } = {}) {
  if (registered) return;
  registered = true;
  VEIN_GEM_KINDS.forEach((gem, record) =>
    registerCustomModel(
      gemRockModel(gem),
      () => rockModel(record),
      () => true,
      { climateFree: true },
    ),
  );
  addVendorTextures(
    GEM_NODE_ART.map(({ file, record }) => ({
      archive: GEM_NODE_ARCHIVE,
      record,
      frame: 0,
      fileName: file,
      standIn: true,
      load: () => fetchBytes(file),
    })),
  );
}
