// @ts-check
// The bigger packs of a dungeon a page builds (characters/foeCompanions.js): which companions it stands beside its
// layout's own enemies, and how it follows the room when another machine stands a different number. The game server, or
// the page that runs the room, counts by the level of the party's leader or of whoever came first, which can differ from
// this page's own. Its full foes frame says how many foes its layout stands, and the companions come in one order on
// every machine, so this page builds the ones it lacks, or takes the last ones down, until it has the same.
import { companionCount, layoutCompanions, packLeaders, packsGrowAt, pairWith } from '../characters/foeCompanions.js';
import { eliteCopyRays } from '../characters/dungeonEnemies.js';
import { packSize, wearPackShare } from '../systems/packGrowth.js';

/** @typedef {import('../characters/foeCompanions.js').PackRecord} PackRecord */
/** @typedef {{ companions: () => PackRecord[], standing: number }} DungeonPacks
 * `companions` every one this dungeon could stand, `standing` how many its build does */

/** The packs of a dungeon whose packs do not grow. */
const NO_PACKS = Object.freeze({ companions: () => [], standing: 0 });

/**
 * Stands the companions of a dungeon's enemies: `enemies`, the layout's own with their marks picked, gets those that
 * stand at `packLevel` at its end, and a champion for each large pack without a leader.
 * @param {PackRecord[]} enemies
 * @param {{ location: any, seed: number | string, level: number, packLevel: number, collider: any,
 *   allows?: ((id: number) => boolean) | null }} dungeon `level` the one its foes were rolled at
 * @returns {DungeonPacks}
 */
export function standDungeonPacks(enemies, { location, seed, level, packLevel, collider, allows = null }) {
  if (!packsGrowAt(location)) return NO_PACKS;
  const own = [...enemies];
  own.forEach((record, index) => {
    record.pack = index;
  });
  /** @type {PackRecord[] | null} */
  let all = null;
  // a room may ask for more than stand now, and until one does the rest are not worked out
  const companions = () => (all ??= layoutCompanions(own, { seed, level, allows, ground: eliteCopyRays(collider) }));
  if (packSize(packLevel) === 1) return { companions, standing: 0 };
  const standing = companions().slice(0, companionCount(companions().length, packLevel));
  for (const companion of standing) pairWith(own[Number(companion.pack)], companion);
  enemies.push(...standing);
  const isMarked = (/** @type {PackRecord} */ record) => record.eliteFoe === true || Number.isInteger(record.champion);
  for (const { record, champion } of packLeaders(enemies, { seed, isMarked })) record.champion = champion;
  return { companions, standing: standing.length };
}

/**
 * What a page's dungeon hands the follower: its `foes`, the layout's first and `layoutRun` of them, its one foe build,
 * and whether it is gone.
 * @typedef {{ foes: any[], layoutRun: number, dead: () => boolean,
 *   buildFoeAt: (record: any, fallbackFlat: boolean) => Promise<any> }} PackHost
 */

/**
 * Keeps a page's companions to the count the room stands.
 * @param {DungeonPacks} packs @param {PackHost} host
 * @param {(foe: any) => void} takeDown takes a foe past the layout's run out of the dungeon
 */
export function createPackFollower(packs, host, takeDown) {
  /** How many foes of the layout are its own, which no level moves. */
  const own = host.foes.slice(0, host.layoutRun).filter((foe) => !foe?.src?.companion).length;
  let standing = host.layoutRun - own;
  let wanted = standing;
  let growing = false;
  /** Whether a companion could not be built here: this page then stands no more of them. */
  let stuck = false;

  /** The foe a companion stands beside. @param {PackRecord} companion */
  const leadOf = (companion) =>
    host.foes.slice(0, own).find((foe) => foe?.src?.pack === companion.pack && !foe.src.companion);

  /** Pairs a lead with its companion, or leaves it alone: its record and the foe that stands say the same share.
   *  @param {any} lead @param {PackRecord | null} companion */
  function pair(lead, companion) {
    pairWith(lead.src, companion);
    if (!lead.entity) return;
    delete lead.entity.packPay;
    wearPackShare(lead.entity, lead.src);
  }

  /** The last companion goes, and its lead stands alone. */
  function takeLastDown() {
    host.layoutRun--;
    standing--;
    const foe = host.foes[host.layoutRun];
    const lead = foe?.src ? leadOf(foe.src) : null;
    if (lead) pair(lead, null);
    takeDown(foe);
  }

  /** Builds the companions the room has and this page lacks, one after another, each at its own place in the layout. */
  async function grow() {
    if (growing) return;
    growing = true;
    try {
      while (standing < wanted && !host.dead()) {
        const record = packs.companions()[standing];
        const foe = await host.buildFoeAt({ ...record }, false);
        stuck = !foe;
        if (stuck) break;
        if (host.dead() || standing >= wanted) {
          takeDown(foe);
          break;
        }
        host.foes.splice(host.foes.lastIndexOf(foe), 1);
        host.foes.splice(host.layoutRun, 0, foe);
        host.layoutRun++;
        standing++;
        const lead = leadOf(record);
        if (!lead) continue;
        pair(lead, record);
        if (lead.entity) lead.entity.campId ??= record.kinGroup;
      }
    } finally {
      growing = false;
    }
  }

  return {
    /** Stands as many companions as a layout of `count` foes has. False where no number of them makes that count: the
     *  layout is another one. @param {number} count */
    follow(count) {
      const target = count - own;
      if (target === standing && !growing) return true;
      if (target < 0 || (stuck && target > standing) || target > packs.companions().length) return false;
      wanted = target;
      while (standing > wanted) takeLastDown();
      if (standing < wanted) grow().catch((e) => console.error("[foes] the room's companion could not stand here:", e));
      return true;
    },
    /** Whether the foe at `index` of the room's layout is a companion this page is about to stand. @param {number} index */
    comes: (index) => growing && index >= host.layoutRun && index < own + wanted,
    /** How many foes the layout has with no companion: what a dungeon kept from before its packs grew. */
    ownRun: () => own,
  };
}
