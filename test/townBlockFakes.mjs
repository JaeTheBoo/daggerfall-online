// @ts-check
// Two town blocks with houses on their town maps, a blocks file and a maps file over them, and isle templates made of
// them: enough for setLocationTiles to draw a town's outline and rect with no game data.

/** The side of a block's town map, in cells. */
const TOWN_MAP_SIDE = 64;
/** The side of a block's ground, in tiles. */
const GROUND_SIDE = 16;

/**
 * A town block whose town map marks a house wherever `house(row, column)` holds.
 * @param {string} name @param {(row: number, column: number) => boolean} house
 */
export function townBlock(name, house) {
  const automap = new Uint8Array(TOWN_MAP_SIDE * TOWN_MAP_SIDE);
  for (let row = 0; row < TOWN_MAP_SIDE; row++)
    for (let column = 0; column < TOWN_MAP_SIDE; column++) if (house(row, column)) automap[row * TOWN_MAP_SIDE + column] = 5;
  const groundTiles = Array.from({ length: GROUND_SIDE }, () =>
    Array.from({ length: GROUND_SIDE }, () => ({ textureRecord: 2, tileBitfield: 2 })),
  );
  return {
    name,
    rmbBlock: {
      fldHeader: { groundData: { groundTiles }, autoMapData: automap },
      misc3dObjectRecords: [],
      miscFlatObjectRecords: [],
    },
  };
}

/** A block with a long house and a block with a round one. */
export const TOWN_BLOCKS = [
  townBlock('A.RMB', (row, column) => row > 18 && row < 46 && column > 10 && column < 30),
  townBlock('B.RMB', (row, column) => (row - 32) * (row - 32) + (column - 40) * (column - 40) < 160),
];

/** A blocks file over TOWN_BLOCKS. */
export const townBlocksFile = {
  checkName: (/** @type {string} */ name) => name,
  getBlockIndex: (/** @type {string} */ name) => TOWN_BLOCKS.findIndex((block) => block.name === name),
  getBlock: (/** @type {number} */ index) => TOWN_BLOCKS[index] ?? null,
};

/** A maps file that names a location's blocks off its own grid. */
export const townMapsFile = {
  getRmbBlockName: (/** @type {any} */ location, /** @type {number} */ blockX, /** @type {number} */ blockY) =>
    location.exterior.exteriorData.blockNames[blockY * location.exterior.exteriorData.width + blockX],
};

/**
 * An isle template: a village of `width` x `height` blocks named `blockNames`, under map id `mapId`.
 * @param {number} mapId @param {string[]} blockNames @param {number} width @param {number} height
 */
export const isleTemplate = (mapId, blockNames, width, height) => ({
  name: `t${mapId}`,
  climate: 231,
  politic: 0,
  mapTableData: { mapId, locationType: 6, longitude: 0, latitude: 0 },
  exterior: { buildings: [], exteriorData: { width, height, blockNames, mapId, locationId: mapId } },
});

/** Two towns, a haven and a ruin made of TOWN_BLOCKS. */
export const ISLE_TEMPLATES = {
  towns: [isleTemplate(901, ['A.RMB', 'B.RMB'], 2, 1), isleTemplate(902, ['B.RMB', 'A.RMB'], 2, 1)],
  havens: [isleTemplate(903, ['A.RMB', 'B.RMB', 'B.RMB', 'A.RMB'], 2, 2)],
  ruins: [isleTemplate(904, ['B.RMB'], 1, 1)],
};
