// The page's half of one held foe's blow at another (game-server/src/heldBlows.js). Where the game server holds
// both the foe that swings and the foe it swings at, the page rolls nothing: at the swing's damage frame, or as a
// foe's shaft meets its mark, it asks the server (`swing` with `at`), and plays what the server answers (`maul`):
// the hit's sound, the blood, the shove and the cry, or the miss, with the server's number through the struck
// foe's own door. So it is for my held ally and a foe whose brain the server runs (`fo`, allyHunt.js): the ally's
// blow is asked for, and the foe's blow at the ally is told. So no fight between an ally and a foe shows a blow the
// server did not land.
import { audio } from '../systems/audio.js';
import { ENEMY_BASICS } from '../characters/enemy/enemyBasics.js';
import { chooseEnemyWeapon, dropWeaponIfTargetImmune } from '../combat/formulas.js';
import { readGsMaul } from '../net/gsWire.js';
import { applyDamageToNonPlayer, enemyMissSound, enemyAttackVoice, playFoeVoice } from './hostCombat.js';
import { isAlly } from './gsAllies.js';

/** How long an asked blow's own terms (its shaft, its blood's stage) wait for the verdict, in milliseconds. */
export const MAUL_KEPT_MS = 5000;
/** The most asked blows kept at once: past it the oldest is forgotten, and its verdict plays as a plain blow. */
export const MAULS_KEPT = 64;

/**
 * `send` puts a frame on the game server's socket. `held(f)` says whether the server holds a foe and `heldBy(i)`
 * answers the foe this page holds under the server's number. A foe's pool handle (systems/ledDoor.js) lands the
 * server's number on it (`land`).
 * @param {{ send: (frame: object) => boolean, held: (f: any) => boolean, heldBy: (i: number) => any, now?: () => number }} io
 */
export function createGsMauls({ send, held, heldBy, now = () => performance.now() }) {
  /** Each asked blow's own terms by `swinger:struck`, for its verdict. @type {Map<string, { hitEffects: any, shaft: any, at: number }>} */
  const asked = new Map();
  const keyOf = (i, at) => `${i}:${at}`;
  /** Whether a blow is the server's to roll: my own held foe's, at another held foe. */
  const serves = (f, target) => !!f && !!target && f !== target && held(f) && f._gsOwn === true && !f.dead && held(target) && !target.dead;
  /** The number of a foe whose brain the server runs, that my own held ally `f` swings at, as its pool names it
   *  (`{ i, xs }`), or null: no other blow at such a foe is the server's. */
  const serverFoe = (f, target) => (!!target && !target.dead && isAlly(f) && held(f) && f._gsOwn === true && !f.dead ? (f._gsPool?.serverFoe?.(target) ?? null) : null);
  const onKey = (i, on) => `${i}:${on.xs ? 'x' : 'f'}${on.i}`;

  return {
    /**
     * The blow of my own held foe `f` at held foe `target` came due, or its shaft `shaft` met it: the server is
     * asked to roll it. `hitEffects` is the pool's stage for the blood. Answers whether the blow is the server's:
     * where it is, the pool rolls and lands nothing, even when the frame never left.
     */
    ask(f, target, hitEffects = null, shaft = null) {
      const on = serves(f, target) ? null : serverFoe(f, target);
      if (!on && !serves(f, target)) return false;
      const nowMs = now();
      for (const [key, kept] of asked) if (nowMs - kept.at > MAUL_KEPT_MS || asked.size >= MAULS_KEPT) asked.delete(key);
      asked.set(on ? onKey(f._gs, on) : keyOf(f._gs, target._gs), { hitEffects, shaft, at: nowMs });
      const struck = on ? { fo: on.i, ...(on.xs ? { xs: 1 } : {}) } : { at: target._gs };
      send({ t: 'swing', i: f._gs, ...struck, ...(shaft ? { sh: 1 } : {}) });
      return true;
    },
    /** Whether damage a pool resolved on `target` was a blow the server rolls: a held foe of mine struck it. */
    rolled: (target, striker) => !!striker && held(striker) && striker._gsOwn === true && held(target),
    /**
     * One `maul` frame: the server's verdict on a blow I asked for, played as the pool's own blow between two foes
     * plays, with the server's number in place of the roll. The number lands on my own foe through its pool's
     * door, told to nobody; another page's foe takes its health from the server's records. Answers whether it played.
     */
    verdict(frame) {
      const maul = readGsMaul(frame);
      const on = maul?.fo != null ? { i: maul.fo, xs: maul.xs } : null;
      // a foe of the server's own is found in the pool of the held foe it fought
      const mine = maul ? heldBy(maul.i ?? maul.at) : null;
      const theirs = on ? (mine?._gsPool?.serverFoeAt?.(on.i, on.xs) ?? null) : null;
      const f = on ? (maul.i != null ? mine : theirs) : maul ? heldBy(maul.i) : null;
      const target = on ? (maul.i != null ? theirs : mine) : maul ? heldBy(maul.at) : null;
      const key = on ? (maul.i != null ? onKey(maul.i, on) : null) : maul ? keyOf(maul.i, maul.at) : null;
      const kept = key ? asked.get(key) : null;
      if (key) asked.delete(key);
      if (!f?.ai || !target?.ai || f.dead || target.dead) return false;
      const shaft = kept?.shaft ?? null;
      const weapon = shaft ? (shaft.weapon ?? null) : chooseEnemyWeapon(dropWeaponIfTargetImmune(f.entity.weapon, target.entity), ENEMY_BASICS[f.mobileType]);
      const direction = shaft?.dir ? [...shaft.dir] : [Math.sin(f.ai.yaw ?? 0), 0, Math.cos(f.ai.yaw ?? 0)];
      const chest = [f.ai.feet[0], f.ai.feet[1] + 0.9, f.ai.feet[2]];
      if (maul.far) audio.play3d(enemyMissSound(weapon), chest, 1, { maxDistance: 16 });
      else {
        applyDamageToNonPlayer(f, target, {
          weapon,
          direction,
          bowAttack: !!shaft,
          calculateAttackDamage: () => maul.d,
          // my own foe takes the server's number through its pool's one door; a puppet's health is the stream's
          dealDamage: (struck, d) => struck._gsOwn === true && struck._gsPool?.land(struck, d, { fromPlayer: false, striker: f }),
          audio,
          hitEffects: kept?.hitEffects ?? mine?._gsPool?.hitEffects ?? null,
        });
      }
      // a blow's cry goes with any blow, as the pool's own has it; a shaft was loosed with its own
      if (!shaft) playFoeVoice(audio, f, enemyAttackVoice(f), () => 1);
      return true;
    },
    /** The room was left or the socket closed: no asked blow waits. */
    forget: () => asked.clear(),
  };
}
