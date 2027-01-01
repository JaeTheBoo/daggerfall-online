// @ts-check
// An open dungeon pack: its blocks on the world-data door, its models on the custom-model door, each under the pack's
// own numbers (packNumbers.js). The page and the game server open the same packs, so both lay the same walls. What a
// Daggerfall block cannot say about an object - its size, its animation, whether it is walked through, what using it
// switches - rides on the object as `pack`, and world/rdbLayout.js hands it on, or world/rmbLayout.js for an entrance.
import { blockFromJson, registerPortBlockOf } from '../../formats/worldData/worldDataReplacement.js';
import { emptyModel, registerCustomModel } from '../customModels.js';
import { packOpened } from './openPacks.js';
import { decodePackModel } from './packFormat.js';
import { PACK_ENTRANCES_FROM, packBlockIndex, packBlockPosition, packModelId, packPictureArchive } from './packNumbers.js';

/** @typedef {import('./packFormat.js').DungeonPack} DungeonPack */
/** @typedef {import('./packList.js').PackEntry} PackEntry */
/** @typedef {import('./openPacks.js').OpenPack} OpenPack */

/** Every model a block's JSON places, whatever record names it. @param {any} v @param {(record: any) => void} visit */
function eachModelRecord(v, visit) {
  if (Array.isArray(v)) for (const item of v) eachModelRecord(item, visit);
  else if (v && typeof v === 'object') {
    if (v.ModelIdNum !== undefined) visit(v);
    for (const item of Object.values(v)) if (item && typeof item === 'object') eachModelRecord(item, visit);
  }
}

/**
 * A pack's block as the game reads one: its JSON, its models under the pack's numbers, and what the block could not say
 * about its objects laid on them.
 * @param {any} json @param {number} index @param {number} position @param {ReadonlyMap<number, number>} modelIds
 * @param {ReadonlyMap<number, import('./packFormat.js').PackExtras>} [objects]
 */
export function packBlock(json, index, position, modelIds, objects = new Map()) {
  const own = structuredClone(json);
  eachModelRecord(own, (record) => {
    const id = modelIds.get(record.ModelIdNum);
    if (id !== undefined) Object.assign(record, { ModelIdNum: id, ModelId: String(id) });
  });
  const block = { ...blockFromJson(own, index), position };
  for (const group of objects.size ? (block.rdbBlock?.objectRootList ?? []) : [])
    for (const object of group.rdbObjects ?? []) {
      const extras = objects.get(object.position);
      if (extras) object.pack = extras;
    }
  for (const [place, extras] of objects) {
    const model = block.rmbBlock?.misc3dObjectRecords?.[place]; // an entrance's loose models have no numbers but their order
    if (model) model.pack = extras;
  }
  return block;
}

/**
 * Opens a pack: its blocks and models can be laid from now on. `blocks` is its blocks.json, `url` says where a file of
 * its folder is. The page hands no bundle and gives each to `packBundleRead` as it comes; the server has them all.
 * @param {PackEntry} entry @param {DungeonPack} pack @param {Record<string, any>} blocks
 * @param {{ url?: (file: string) => string, load?: (file: string) => Promise<Uint8Array> }} [files]
 * @returns {OpenPack}
 */
export function openPack(entry, pack, blocks, { url = (file) => file, load } = {}) {
  const { number } = entry;
  const modelIds = new Map(pack.models.map((model, i) => [model.id, packModelId(number, i)]));
  /** @type {Map<string, Set<string>>} each block's bundles */
  const bundles = new Map();
  const fileOfModel = new Map(pack.models.map((model) => [model.id, model.file]));
  const lay = (/** @type {string} */ name, /** @type {number} */ item, /** @type {any} */ objects) => {
    const json = blocks[name];
    if (!json) throw new Error(`dungeon pack: ${pack.id} has no block ${name}`);
    const files = new Set();
    eachModelRecord(json, (record) => {
      const file = fileOfModel.get(record.ModelIdNum);
      if (file) files.add(file);
    });
    bundles.set(name, files);
    registerPortBlockOf(name, () => packBlock(json, packBlockIndex(number, item), packBlockPosition(number, item), modelIds, objects), packBlockIndex(number, item));
  };
  pack.cells.forEach((cell, i) => lay(cell.block, i, cell.objects));
  pack.entrances.forEach((entrance, i) => lay(entrance.block, PACK_ENTRANCES_FROM + i, entrance.objects));
  /** @type {OpenPack} */
  const open = { entry, pack, url, filesOf: (names) => [...new Set([...names].flatMap((name) => [...(bundles.get(name) ?? [])]))] };
  packOpened(open);
  if (load) for (const file of new Set(pack.models.map((model) => model.file))) awaitBundle(open, file, load);
  return open;
}

/** The models of a bundle, with their numbers. @param {OpenPack} open @param {string} file */
const modelsIn = ({ entry, pack }, file) =>
  pack.models.map((model, i) => ({ model, id: packModelId(entry.number, i) })).filter(({ model }) => model.file === file);

/** A bundle still to come: a model of it asked for now waits for it, and stands as nothing where it does not come, to be
 *  asked again. @param {OpenPack} open @param {string} file @param {(file: string) => Promise<Uint8Array>} load */
function awaitBundle(open, file, load) {
  const missed = () => {
    awaitBundle(open, file, load);
    return emptyModel();
  };
  for (const { model, id } of modelsIn(open, file)) {
    const wait = () => load(file).then((bytes) => decodePackModel(bytes, model, pictureArchive(open)), missed);
    registerCustomModel(id, wait, undefined, { climateFree: true });
  }
}

/** @param {OpenPack} open */
const pictureArchive = ({ entry }) => (/** @type {number} */ picture) => packPictureArchive(entry.number, picture);

/**
 * A bundle's bytes are here: its models are built from them at once when asked, as a dungeon's layout and the game
 * server ask, and no longer waited for.
 * @param {OpenPack} open @param {string} file @param {Uint8Array} bytes the bundle, inflated
 */
export function packBundleRead(open, file, bytes) {
  for (const { model, id } of modelsIn(open, file)) registerCustomModel(id, () => decodePackModel(bytes, model, pictureArchive(open)), undefined, { climateFree: true });
}
