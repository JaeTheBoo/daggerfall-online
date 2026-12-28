// The dungeon's own missile lane, run from its source text: scenes/dungeonContext.js's fireArrow, updateMissiles and the
// three builders of the bodies the relay runs, over the real flight, collision and piercing laws. Everything the lane
// draws, plays or sends is a stub, and each strike is written down instead of rolled.
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import * as spellcast from '../src/systems/spellcast.js';
import { flightStop } from '../src/systems/flightStop.js';
import { techniquePierces, shaftSequence } from '../src/combat/arrowFlight.js';
import { dungeonCrystals } from '../src/scenes/delve/delveBodies.js';
import { CAPSULE_HEIGHT } from '../src/player/motor.js';
import { HIT_KINDS } from '../src/net/gate/gateBrain.js';

const SOURCE = readFileSync(new URL('../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
const LANE_FUNCTIONS = ['gateBossBody', 'gateCrystalBodies', 'gateHostBodies', 'arrowMatrix', 'fireArrow', 'retireMissile', 'updateMissiles'];

/** The source text of each function named in `names`, wherever the host declares it. */
function functionTexts(names) {
  const texts = new Map();
  const visit = (node) => {
    if (!node || typeof node.type !== 'string') return;
    if (node.type === 'FunctionDeclaration' && names.includes(node.id?.name)) texts.set(node.id.name, SOURCE.slice(node.start, node.end));
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) child.forEach(visit);
      else if (child && typeof child === 'object') visit(child);
    }
  };
  visit(acorn.parse(SOURCE, { ecmaVersion: 'latest', sourceType: 'module' }));
  const missing = names.filter((name) => !texts.has(name));
  if (missing.length) throw new Error(`dungeonContext.js no longer declares ${missing.join(', ')}`);
  return names.map((name) => texts.get(name)).join('\n');
}
const LANE_TEXT = functionTexts(LANE_FUNCTIONS);

/** A room with no wall, floor or cover near. */
const OPEN_ROOM = { raycast: () => Infinity, heightAt: () => -100 };
const PLAYER_FEET = [0, 0, 0];
const MUZZLE = [0, 1.2, 0];
const FORWARD = [0, 0, 1];

/**
 * One dungeon's lane. `boss()`, `crystals()` and `host()` answer as the outer host's doors do (`opts.gateBoss`,
 * `opts.gateCrystals`, `opts.gateHost`), `remnant` stands for the Shattered Hour's driver, `foes` are the dungeon's own.
 * `strikes` fills with the name of each body a shaft strikes, in order; `turned` with each a ward turned.
 */
export function dungeonShaftLane({ boss = () => null, crystals = () => null, host = () => null, remnant = null, foes = [] } = {}) {
  const strikes = [];
  const turned = [];
  const missiles = [];
  const nothing = () => {};
  const scope = {
    ...spellcast, flightStop, techniquePierces, shaftSequence, dungeonCrystals, CAPSULE_HEIGHT, HIT_KINDS,
    opts: { gateBoss: boss, gateCrystals: crystals, gateHost: host }, sdRemnant: remnant, delve: { breakables: () => [] },
    foes, missiles, collider: OPEN_ROOM, playerEntity: {}, playerWeapon: {}, droppedLoot: [], dynamicDraws: [], billboardBatches: [],
    hudText: { add: nothing }, audio: null, hitEffects: null, _pendingCasts: [], _stuckDraws: new Map(), _arenaQ: 0, _foesFrom: null, isRoomFoe: null,
    giveBossTraits: () => false, relayBossTraits: () => [], hostLordTraits: nothing, arenaRivalBody: () => null, orbArchiveFor: () => null,
    syncStuckArrowDraws: nothing, stuckArrowMesh: nothing, ensureArrowModel: nothing, tellPlayerShot: nothing, reportPlayerAttack: nothing, nextArenaQ: nothing,
    bossServed: () => false, servedMiss: nothing, gsLandsShaft: () => false, stickable: () => false,
    landOnBoss: nothing, landOnCrystal: nothing, landOnHost: nothing,
    wardTurns: (body) => turned.push(body.entity.name),
    playerArrowHitFoe: (_shaft, body) => { strikes.push(body.entity.name); return 1; },
  };
  const names = Object.keys(scope);
  const lane = new Function('scope', `let { ${names.join(', ')} } = scope;\n${LANE_TEXT}\nreturn { fireArrow, updateMissiles };`)(scope);
  return {
    strikes,
    turned,
    /** Looses a shaft straight ahead (`technique` as the runner hands one, `speedScale` its pace) and flies it for
     *  `seconds`. Answers whether it still flies. */
    loose({ technique = null, speedScale = 1, framesPerSecond = 60, seconds = 1 } = {}) {
      lane.fireArrow(MUZZLE, FORWARD, null, true, null, null, { world: MUZZLE }, { technique, speedScale });
      const shaft = missiles.at(-1);
      for (let frame = 0; frame < seconds * framesPerSecond; frame++) lane.updateMissiles(1 / framesPerSecond, PLAYER_FEET);
      return !shaft.dead;
    },
  };
}
