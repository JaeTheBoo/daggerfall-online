// A scene for the special gems' tests: a player who wears gems by their effects, enemies on flat ground, and a clock that
// the test moves. The player's door keeps what the gems did: the harms, the shows, the gifts, the staggers and the shoves.
import { _resetWoundsForTests } from '../src/systems/loot/damageWounds.js';
import { setPlayerDoor } from '../src/systems/playerDoor.js';
import { _resetFoeHoldsForTests } from '../src/systems/specialGems/foeHolds.js';
import { _resetGemStatesForTests } from '../src/systems/specialGems/gemState.js';
import { tickGems } from '../src/systems/specialGems/tickGems.js';
import { _resetForTests, setPref } from '../src/systems/uiPrefs.js';
import { wearGems } from './specialGemPieces.mjs';
import { plainPlayer } from './tradeoffPieces.mjs';

/** How long one step of `scene.pass` is, in seconds: a frame of the page. */
const FRAME_S = 0.05;
/** The first moment of the clock, past every wait that a fresh player has. */
const START_S = 1000;

/** An enemy of the scene. @param {number} x metres east @param {number} [z] metres north @param {any} [more] its entity's */
export const gemFoe = (x, z = 0, more = {}) => ({
  entity: {
    health: 1000,
    maxHealth: 1000,
    level: 5,
    career: {},
    activeEffects: [],
    basics: { bloodIndex: 0 },
    ...more,
  },
  ai: { feet: [x, 0, z], isHostile: true },
  dead: false,
});

/**
 * A scene with a player who wears `effects`. `givesPlayer` false makes it the page of a player whom a game server counts,
 * and an enemy with `elsewhere` one that another end runs.
 * @param {readonly string[]} effects @param {{ foes?: any[], player?: any, givesPlayer?: boolean, allies?: any[] }} [setting]
 */
export function gemScene(effects, { foes = [], player: more = {}, givesPlayer = true, allies = [] } = {}) {
  _resetForTests();
  setPref('lootRarity', true);
  const clock = { now: START_S };
  _resetFoeHoldsForTests(() => clock.now);
  _resetGemStatesForTests();
  _resetWoundsForTests(() => clock.now * 1000);
  const player = plainPlayer(more);
  const pieces = wearGems(player, ...effects);
  const told = { harms: [], shows: [], gifts: [], staggers: [], shoves: [], afflicted: [], paid: 0, cures: 0 };
  const body = { feet: [0, 0, 0], yaw: 0, maxFatigue: 200, runs: false, ill: false };
  const door = {
    foes: () => foes,
    feet: () => body.feet,
    player: () => player,
    hurtFoe(foe, points, word) {
      told.harms.push({ foe, points, word });
      foe.entity.health -= points;
      if (foe.entity.health <= 0) foe.dead = true;
    },
  };
  // in place of the page's own, as a game server's room has its own
  door.gems = {
    body: () => ({
      ...body,
      health: player.health,
      maxHealth: player.maxHealth,
      magicka: player.magicka,
      maxMagicka: player.maxMagicka,
    }),
    allies: () => allies,
    takeMagicka: (points) => void ((player.magicka -= points), (told.paid += points)),
    cure: () => void told.cures++,
    runs: (foe) => !foe.elsewhere,
    hunts: () => true,
    stagger: (foe) => void told.staggers.push(foe),
    shove: (foe, x, z) => void told.shoves.push({ foe, x, z }),
    afflict: (foe) => void told.afflicted.push(foe),
    givesPlayer: () => givesPlayer,
    give: (gift, effect) => void told.gifts.push({ ...gift, effect }),
    show: (effect, show) => void told.shows.push({ effect, ...show }),
  };
  setPlayerDoor(door);
  return {
    player,
    pieces,
    weapon: pieces[0] ?? null,
    foes,
    body,
    told,
    clock,
    door,
    /** Moves the clock, with no step of the gems. @param {number} seconds */
    wait: (seconds) => void (clock.now += seconds),
    /** Lets time pass, a frame at a time. @param {number} seconds */
    pass(seconds) {
      const until = clock.now + seconds;
      while (clock.now < until - 1e-9) {
        clock.now = Math.min(until, clock.now + FRAME_S);
        tickGems(player);
      }
    },
    /** The damage the gems did to each enemy, by the enemy's place in the scene. */
    harmTo: (foe) => told.harms.filter((harm) => harm.foe === foe).reduce((sum, { points }) => sum + points, 0),
    /** How often an effect was shown. @param {string} effect */
    shown: (effect) => told.shows.filter((show) => show.effect === effect).length,
  };
}

/** Takes the scene down. */
export function endGemScene() {
  setPlayerDoor(null);
  _resetFoeHoldsForTests();
  _resetGemStatesForTests();
  _resetWoundsForTests();
}

/** Rolls that always, and never, come up. */
export const ALWAYS = () => 0;
export const NEVER = () => 0.9999;

/** An ally of the player's that counts what it is healed and hurt. @param {number} x @param {any} [more] */
export const gemAlly = (x, more = {}) => {
  const ally = {
    feet: [x, 0, 0],
    maxHealth: 200,
    isSworn: false,
    healed: 0,
    hurtBy: 0,
    heal: (points) => void (ally.healed += points),
    hurt: (points) => void (ally.hurtBy += points),
    ...more,
  };
  return ally;
};
