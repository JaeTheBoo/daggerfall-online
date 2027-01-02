// Dungeon enemies - data layer (Characters C3).
// 1:1 translation of DFU RDBLayout.AddFixedEnemies / AddRandomEnemies /
// AddRandomRDBEnemyClassic / ChooseRandomEnemyType / AddEnemy (MIT,
// Daggerfall Workshop), classic selection path. Verbatim:
//   - Fixed enemies: editor flats record 16; type = factionOrMobileId
//     & 0xff ("garbage data in the 8 MSBs"), typeValue 99 skipped.
//   - Random enemies: editor flats record 15. DFRandom.srand(the
//     dungeon's LocationId), then 256 non-water picks from
//     EncounterTables[dungeonType] and 256 water picks from table 19
//     via ChooseRandomEnemyType (playerLevel banding on
//     random_range_inclusive). Per flat: usingWater when the block
//     waterLevel < raw classic YPos (greater y = lower); slot = flags,
//     slot 0 rerolls on Range(1,7) - DFU seeds that Unity stream with
//     DateTime.Now.Ticks (a TODO upstream); we seed a xorshift with
//     the LocationId for determinism (Ledger A departure).
//   - Water-species veto: Slaughterfish/Dreugh/Lamia skipped when
//     waterLevel == 10000 or waterLevel - 20 > raw YPos.
//   - Reaction: Hostile unless the raw action byte == 99 (Passive).
//   - Gender: types > 43 read flags bits (Female 1, Male 2).
//   - Placement: (X, -Y, Z) * GlobalScale.
// playerLevel comes from the live player entity at the call site
// (wired audit 2026-08-16; the classic path ignores monsterPower).

import { srand, randomRangeInclusive } from '../formats/dfRandom.js';
import { ENCOUNTER_TABLES } from './encounterTables.js';
import { encounterTable } from './encounterTableDoor.js'; // DEX3: the dungeon's tables as a mod's pick left them
import { MOBILE_TYPES } from './mobile/mobileTypes.js';
import { getBool } from '../systems/settings/settings.js'; // AUDIT 28 W3: AlternateRandomEnemySelection

const EDITOR_FLATS_ARCHIVE = 199; // TextureReader.EditorFlatsTextureArchive
const FIXED_RECORD = 16;
export const RANDOM_RECORD = 15; // AUDIT LW-II-2 D11: exported, the one home - the living world's dive stops read it (deepRoute.js STOP_FOE)
const UNDERWATER_TABLE = 19;
const PASSIVE_ACTION = 99;
const GENDER_FEMALE_FLAG = 1;
const GENDER_MALE_FLAG = 2;
/** RDBLayout.AddEnemy's water species - the one home (SLAUGHTER-BOX: a search's foe and the wild halls read it too). */
export const WATER_SPECIES = new Set([MOBILE_TYPES.Slaughterfish, MOBILE_TYPES.Dreugh, MOBILE_TYPES.Lamia]);

// Deterministic stand-in for DFU's UnityEngine.Random slot reroll
// (upstream seeds DateTime ticks - a TODO); xorshift32 over the
// LocationId. Range semantics mirror Unity: max EXCLUSIVE.
export function makeSlotRng(seed) {
  let s = seed >>> 0 || 1;
  return (min, maxExclusive) => {
    s ^= s << 13;
    s >>>= 0;
    s ^= s >>> 17;
    s ^= s << 5;
    s >>>= 0;
    return min + (s % (maxExclusive - min));
  };
}

/** Verbatim ChooseRandomEnemyType (classic level banding). */
export function chooseRandomEnemyType(table, playerLevel) {
  let minTableIndex = 0;
  let maxTableIndex = table.length;
  const random = randomRangeInclusive(1, 100);
  if (random > 95 && playerLevel <= 5) {
    maxTableIndex = playerLevel + 2;
  } else if (random > 80) {
    maxTableIndex = playerLevel + 1;
  } else {
    minTableIndex = playerLevel - 3;
    maxTableIndex = playerLevel + 3;
  }
  if (minTableIndex < 0) {
    minTableIndex = 0;
    maxTableIndex = 5;
  } else if (maxTableIndex > 19) {
    minTableIndex = 14;
    maxTableIndex = 19;
  }
  return table[randomRangeInclusive(minTableIndex, maxTableIndex)];
}

/**
 * Collect every enemy of one dungeon, classic path.
 * @param blockLayouts - [{markers, waterLevel, originX, originZ}] in
 *   dungeon block order (layoutDungeon output rows).
 * @param opts {{locationId:number, dungeonType:number, table?:number[],
 *   playerLevel?:number}} `table` stands in for the dungeon type's (dungeonPlace)
 * @returns {Array<{x,y,z,mobileType,fixed:boolean,reaction:'hostile'|'passive',
 *   gender:'unspecified'|'female'|'male',spawnDistanceType:number}>}
 */
/** DaggerfallDungeon.cs:41 - RandomMonsterVariance, the alternate
 *  arm's +/- band around the power index. */
export const RANDOM_MONSTER_VARIANCE = 4;

/**
 * AUDIT 28 W3: THE ALTERNATE ARM - AddRandomRDBEnemy (RDBLayout.cs
 * :1290-1346), behind Settings.AlternateRandomEnemySelection ("more
 * randomized"). No 256-entry classic lists: each random flat picks
 * straight from its table by the PLAYER's power. monsterPower is
 * Clamp01(level / 20) (DaggerfallDungeon.cs:302); the base index is
 * (int)(table.length * power), the band is base +/- RandomMonsterVariance
 * clamped to the table, and the pick is Random.Range(min, max + 1) -
 * Unity's stream, which the port answers with the same xorshift the
 * slot reroll uses (Ledger A: DFU seeds it with DateTime.Now.Ticks).
 * Water: :1323 `waterLevel >= YPos` takes the dungeon table, else the
 * underwater one - the classic arm's `waterLevel < rawY` inverted.
 */
export function alternateRandomEnemyType(table, playerLevel, rng, variance = RANDOM_MONSTER_VARIANCE) {
  const monsterPower = Math.min(Math.max(playerLevel / 20, 0), 1);
  const base = Math.trunc(table.length * monsterPower);
  let min = base - variance;
  if (min < 0) min = 0;
  let max = base + variance;
  if (max >= table.length) max = table.length - 1;
  return table[rng(min, max + 1)];
}

/** The facing a layout foe stands at, in degrees: a pick from its kind and place, so every machine stands it alike. */
export const layoutFoeYawDeg = (e) => ((e.mobileType * 73 + Math.round(e.x + e.z)) % 8) * 45;

/** DEX3: the dungeon as a mod's transition event sees it - its LocationId (the fill's seed) and the place a table is
 *  picked for (`dungeon`: DFLocation.Dungeon.RecordElement.Header.Unknown2 and the region, the seed Daggerfall Enemy
 *  Expansion's SelectDungeonTable draws its pick from, BestiaryMod.cs:1740-1743). A host spreads it into the options.
 *  `seed` stands in for the LocationId in a player's own copy (systems/dungeon/foeRoster.js). `table`, where a dungeon
 *  pack names its own enemies (world/dungeonPacks/packList.js), stands in for the dungeon type's. */
export const dungeonPlace = (dfLocation, seed = dfLocation.dungeon.recordElement.header.locationId) => ({
  locationId: seed,
  dungeon: { unknown2: dfLocation.dungeon.recordElement.header.unknown2, region: dfLocation.regionIndex },
  ...(dfLocation.pack?.foes ? { table: dfLocation.pack.foes } : {}),
});

/** The list a dungeon's enemies are drawn from: the place's own, else its dungeon type's.
 *  @param {number} dungeonType @param {any} place dungeonPlace's, and who reads it */
export const dungeonFoeTable = (dungeonType, place) => place?.table ?? encounterTable(dungeonType, place);

/**
 * Which creatures may stand beside a dungeon's own where a pack names who lives in it: those it names, and the water's.
 * Null for a dungeon where any may.
 * @param {any} dfLocation @returns {((mobileType: number) => boolean) | null}
 */
export function packFoesAllow(dfLocation) {
  const foes = dfLocation?.pack?.foes;
  return foes ? (mobileType) => foes.includes(mobileType) || WATER_SPECIES.has(mobileType) : null;
}

export function collectDungeonEnemies(
  blockLayouts,
  {
    locationId,
    dungeonType,
    dungeon = null,
    table = null,
    playerLevel = 1,
    alternate = getBool('Enhancements', 'AlternateRandomEnemySelection'),
  } = {},
) {
  const slotRng = makeSlotRng(locationId);
  // DEX3: the two tables as the transition left them - a mod picks on PlayerEnterExit.OnPreTransition, before the
  // dungeon is laid out (characters/encounterTableDoor.js); DFU's own where no mod writes. The player's own dungeon, so
  // read as written where no `dungeon` is handed. Read before the fill seeds its stream, as the pick came before the
  // layout there.
  const place = { dungeon, ...(table ? { table } : {}), local: true };
  const dungeonTable = dungeonFoeTable(dungeonType, place),
    underwaterTable = encounterTable(UNDERWATER_TABLE, place);
  const nonWater = new Array(256);
  const water = new Array(256);
  if (!alternate) {
    // Verbatim table fill: one classic stream per dungeon.
    srand(locationId);
    // Verbatim fill: DFU indexes EncounterTables[dungeonType] with no
    // guard here (out of range throws before any flat, same as C#); the
    // per-flat range check below mirrors AddRandomRDBEnemyClassic.
    for (let i = 0; i < 256; i++) nonWater[i] = chooseRandomEnemyType(dungeonTable, playerLevel);
    for (let i = 0; i < 256; i++) water[i] = chooseRandomEnemyType(underwaterTable, playerLevel);
  }

  const out = [];
  const emit = (marker, block, mobileType, fixed) => {
    // Verbatim water-species veto against the BLOCK water level.
    if (WATER_SPECIES.has(mobileType) && (block.waterLevel === 10000 || block.waterLevel - 20 > marker.rawY)) {
      return;
    }
    // AddEnemy's useGenderFlag is TRUE only for FIXED enemies (audit
    // 2026-08-16): on random markers the flags byte IS the slot, so
    // reading gender bits out of it was wrong data reuse.
    let gender = 'unspecified';
    if (fixed && mobileType > 43) {
      if ((marker.flags & GENDER_FEMALE_FLAG) === GENDER_FEMALE_FLAG) gender = 'female';
      if ((marker.flags & GENDER_MALE_FLAG) === GENDER_MALE_FLAG) gender = 'male';
    }
    out.push({
      x: marker.x + block.originX,
      y: marker.y,
      z: marker.z + block.originZ,
      mobileType,
      fixed,
      reaction: marker.actionByte === PASSIVE_ACTION ? 'passive' : 'hostile',
      gender,
      spawnDistanceType: marker.soundIndex,
      loadID: marker.loadID ?? 0, // OH-E: DaggerfallEnemy.LoadID (RDBLayout.cs:1351/1400 - blockData.Position + obj.Position)
      blockIndex, // AUDIT OH-F C6: the block it stands under (its Fixed Enemies / Random Enemies node's parent)
    });
  };

  let blockIndex = -1;
  for (const block of blockLayouts) {
    blockIndex++;
    for (const marker of block.markers) {
      // AUDIT 39 (#19): editorObjects is archive-199 ONLY
      // (RDBLayout.cs:352), and AddFixedEnemies/AddRandomEnemies
      // iterate nothing else - the record-alone test below is safe only
      // over that filtered list. The port's markers array also carries
      // the archive-216 fixed-treasure flats, which share the record
      // namespace (216/16 would spawn a Rat from `undefined & 0xff`,
      // 216/15 an undefined mobile type) and none of the enemy fields.
      // A marker with no archive is an editor flat, per rdbLayout.
      if ((marker.archive ?? EDITOR_FLATS_ARCHIVE) !== EDITOR_FLATS_ARCHIVE) continue;
      if (marker.record === FIXED_RECORD) {
        // AddFixedRDBEnemy (RDBLayout.cs:1459-1498): a custom marker (a world-data
        // JSON flat with IsCustomData) takes all 16 bits as its MobileType and skips
        // the 99 test; a classic one masks the garbage MSBs (WD1)
        const typeValue = marker.isCustomData ? marker.factionOrMobileId : marker.factionOrMobileId & 0xff;
        if (!marker.isCustomData && typeValue === 99) continue;
        emit(marker, block, typeValue, true);
      } else if (marker.record === RANDOM_RECORD) {
        if (dungeonType >= ENCOUNTER_TABLES.length) continue; // verbatim per-flat guard
        const usingWater = block.waterLevel < marker.rawY;
        if (alternate) {
          // AddRandomRDBEnemy: no slot, no lists - the table by water
          // and the pick by the player's power.
          const table = usingWater ? underwaterTable : dungeonTable;
          emit(marker, block, alternateRandomEnemyType(table, playerLevel, slotRng), false);
          continue;
        }
        let slot = marker.flags;
        if (slot === 0) slot = slotRng(1, 7);
        emit(marker, block, (usingWater ? water : nonWater)[slot], false);
      }
    }
  }
  return out;
}

// ---------------------------------------------------------------- ELITE DUNGEONS
//
// An elite spawned dungeon (world/spawnedDungeons.js isEliteSpawn) stands `copies` foes at every
// enemy marker instead of one. The copies are the same record - same type, gender, reaction and
// spawn band - offset a little around the marker so they do not stand inside one another. The
// offsets are fixed (no RNG) and the wall check reads the dungeon's own geometry, so every peer
// builds the SAME list in the SAME order: the online foe frame indexes the layout run by position.

/** How far (metres) an extra copy stands from its marker, before the wall check shortens it. */
export const ELITE_COPY_OFFSET = 0.9;
/** Keep this much air between a copy and the wall it was pulled back from. */
const ELITE_WALL_MARGIN = 0.45;

/** DROPS-AUDIT ELITE-LEDGE: a copy must stand on the marker's own floor - a floor found under it within this many
 *  metres of the marker's. Off a walkway's edge the floor below is metres down (or none), and the copy fell. */
export const ELITE_FLOOR_STEP = 0.6;

/** The turns, of half a circle, a copy tries from its own bearing: that one, a quarter turn either way, the far side. */
const COPY_TURNS = [0, 0.5, -0.5, 1];

/**
 * Where a second foe stands beside `marker`: `offset` metres along `bearing`, or the first quarter turn from it that
 * keeps to the marker's own floor, pulled back from a wall. On the marker itself where no turn does.
 * @param {{ x: number, y: number, z: number }} marker @param {number} bearing in radians
 * @param {{ offset?: number, clearance?: ((from: number[], dir: number[], dist: number) => number) | null,
 *   floor?: ((at: number[]) => number | null) | null }} [ground] as expandEliteEnemies takes them
 * @returns {{ x: number, z: number }}
 */
export function besideMarker(
  { x, y, z },
  bearing,
  { offset = ELITE_COPY_OFFSET, clearance = null, floor = null } = {},
) {
  const base = floor ? floor([x, y, z]) : null;
  for (const turn of COPY_TURNS) {
    const angle = bearing + turn * Math.PI;
    const dir = [Math.cos(angle), 0, Math.sin(angle)];
    let away = offset;
    if (clearance) {
      const free = clearance([x, y, z], dir, offset + ELITE_WALL_MARGIN);
      if (Number.isFinite(free)) away = Math.max(0, Math.min(offset, free - ELITE_WALL_MARGIN));
    }
    const beside = { x: x + dir[0] * away, z: z + dir[2] * away };
    if (!floor || base == null || away <= 0) return beside;
    const under = floor([beside.x, y, beside.z]);
    if (under != null && Math.abs(under - base) <= ELITE_FLOOR_STEP) return beside;
  }
  return { x, z };
}

/**
 * Expand a collectDungeonEnemies list for an elite dungeon. Original records keep their order
 * and fields; each is followed by its extra copies, marked `eliteCopy: true`. Every record in the
 * output (originals included) carries `elite: true`, which buildFoeAt reads to scale the foe.
 * @param {Array<object>} enemies collectDungeonEnemies output
 * @param {{copies?:number, offset?:number,
 *   clearance?:(from:number[], dir:number[], dist:number) => number,
 *   floor?:(at:number[]) => ?number}} o
 *   clearance: metres of free space from `from` along the unit horizontal `dir`, up to `dist`
 *   (the host answers it with a collider ray; omitted = open floor everywhere).
 *   floor: the height of the floor under `at` (null: none near) - DROPS-AUDIT ELITE-LEDGE; omitted = level floor.
 */
export function expandEliteEnemies(
  enemies,
  { copies = 3, offset = ELITE_COPY_OFFSET, clearance = null, floor = null } = {},
) {
  const n = Math.max(1, copies | 0);
  const out = [];
  for (const e of enemies) {
    out.push({ ...e, elite: true });
    for (let k = 1; k < n; k++) {
      // spread the extras evenly round the marker, starting east, then west, ...
      const bearing = ((k - 1) / (n - 1)) * 2 * Math.PI;
      out.push({ ...e, ...besideMarker(e, bearing, { offset, clearance, floor }), elite: true, eliteCopy: true });
    }
  }
  return out;
}

/**
 * The two rays an Elite's copies are placed by, cast on a dungeon's collider by the page's build
 * (scenes/dungeonContext.js `enemies`) and the game server's (game-server/src/eliteStand.js): the clearance from
 * chest height, so a step or a floor seam is no wall, and the floor from a metre over the marker, so a copy off a
 * walkway's edge or onto a crate reads as another floor and turns to the next bearing.
 * @param {{ raycast: (from: number[], dir: number[], dist: number) => number }} collider
 */
export const eliteCopyRays = (collider) => ({
  clearance: (/** @type {number[]} */ from, /** @type {number[]} */ dir, /** @type {number} */ dist) =>
    collider.raycast([from[0], from[1] + 0.9, from[2]], dir, dist),
  floor: (/** @type {number[]} */ at) => {
    const d = collider.raycast([at[0], at[1] + 1, at[2]], [0, -1, 0], 3);
    return Number.isFinite(d) ? at[1] + 1 - d : null;
  },
});

/** AUDIT OH-F C6: a dungeon's enemy pool in DaggerfallDungeon's HIERARCHY order - what GetComponentsInChildren walks:
 *  each block's "Fixed Enemies" node before its "Random Enemies" node (RDBLayout.AddFixedEnemies, then
 *  AddRandomEnemies: GameObjectHelper.cs:632-633), marker order within each, and the spawns - the dungeon's later
 *  children - after them all, in the order they came. The first `layoutCount` records are the layout's (each `src`
 *  carries its `blockIndex` and `fixed`); a copy, the pool itself untouched. */
export function enemyHierarchyOrder(pool, layoutCount) {
  return pool
    .map((f, i) => ({
      f,
      k:
        i < layoutCount && Number.isInteger(f?.src?.blockIndex)
          ? [f.src.blockIndex, f.src.fixed ? 0 : 1, i]
          : [Infinity, 2, i],
    }))
    .sort((a, b) => (a.k[0] === b.k[0] ? 0 : a.k[0] - b.k[0]) || a.k[1] - b.k[1] || a.k[2] - b.k[2])
    .map((x) => x.f);
}
