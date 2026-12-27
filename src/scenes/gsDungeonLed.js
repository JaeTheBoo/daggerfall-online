// The dungeon's own foes as a pool of the held-foe door (systems/ledDoor.js, scenes/gsLedHost.js). A dungeon the
// game server runs has two kinds of foe. The layout's and a rest's encounters are the server's own: it runs their
// brains and every page shows its puppets. A foe the page stands loose past them (a quest's, a searched crate's
// ambush, a bounty's pack, a vault's guards, a body that rises, a summon) is its page's to step, because a quest
// drives its own foe. This module has the server hold those too, as it holds a foe of the street: its sheet, its
// health, every blow on it and every blow it lands, and its body's list. The dungeon wires a few doors to it.
import { ledDoorOf, LED_NUMBERS, ledDeathBlow } from '../systems/ledDoor.js';
import { ledKind } from './gsLedHost.js';
import { unservedBody } from '../systems/loot/serverBodies.js';
import { toldCause } from './gsToldHost.js';
import { landTransferGain } from './gsFoeCasts.js';
import { servedFoeCasts } from '../systems/servedCasts.js';

/** A foe's ask number from its number on the dungeon's own lane: the same on its owner's page and on a puppet's. */
export const dungeonLedNumber = (seq) => (seq % LED_NUMBERS) + 1;

/** A room's foe's number as a blow at it names it (`hit`, `swing` `fo`): a rest's encounter by its own, a surplus
 *  puppet by the host's, a layout foe by its place in the list. */
const roomNumber = (t, foes) => (t._encId != null ? { i: t._encId, xs: true } : { i: t._surI ?? foes.indexOf(t), xs: false });

/** Whether `f` is one of the dungeon's loose stands, this page's own: a quest's foe or a loose one, never the
 *  layout's, a rest's encounter, a bout's fighter or another page's. */
export const looseStand = (f) => !!f && f._loose != null && f._ownFrom == null;

/**
 * `foes` is the dungeon's list. `numberOf(f)` numbers a foe on the dungeon's own lane, `damageFoe` and
 * `resolveFoeMelee` are the dungeon's own doors for a blow on a foe and a foe's blow. `isRoomFoe(t)` says whether a
 * foe is the room's: the layout's, a surplus puppet past my layout (`_surI`) or a rest's encounter (`_encId`). Where
 * the server holds my foes here it runs those brains. `hitEffects` is the stage a blow's blood is drawn on.
 * @param {any[]} foes @param {(f: any) => number} numberOf @param {Function} damageFoe @param {Function} resolveFoeMelee
 * @param {(t: any) => boolean} [isRoomFoe] @param {any} [hitEffects]
 */
export function createDungeonLed(foes, numberOf, damageFoe, resolveFoeMelee, isRoomFoe = () => false, hitEffects = null) {
  /** The held foes' door while the server holds foes in this dungeon, the player's feet, and the foe a blow of the
   *  server's is landing on. */
  let door = null;
  let feet = null;
  let landing = null;

  /** Whether `f` is my own foe that the server holds, and no blow of the server's is landing on it now. */
  const mine = (f) => landing !== f && f?._ownFrom == null && door?.held(f) === true;

  const pool = {
    // the dungeon names a room's encounter by `_encId`, so a held foe of its own carries only the server's number
    encId: false,
    /** My loose stands, and my puppets of a party member's. */
    list: () => foes.filter((f) => f && (f._loose != null || f._ownFrom != null)),
    numberOf: (f) => dungeonLedNumber(numberOf(f)),
    /** My companion's own number on the dungeon's lane, given now where it has none; null for a body not of this dungeon. */
    companionNumber: (companion) => (foes.includes(companion) ? numberOf(companion) : null),
    /** A blow the server rolled lands on my own foe, and tells the server nothing. */
    land(f, d, how = {}) {
      landing = f;
      try {
        // the server's number is whole: no trait, shield or party weight of this page's takes a share of it again
        damageFoe(f, d, feet, null, { ...how, bypassShield: true });
      } finally {
        landing = null;
      }
    },
    /** A held foe's blow at my player, rolled by the server. */
    blow: (f, harm) => resolveFoeMelee(f, feet ?? f.ai.feet, { vsPlayer: true, served: harm }),
    /** The health the server holds for my own held foe: taken whole as it is first held, never raised after, and
     *  a death the server called, this player's kill where its record names this player (`mine`) and a peer's
     *  where it names another (`byOther`). A puppet's health is its owner's stream's. */
    sync(f, r, byOther = false, mine = false) {
      if (f._ownFrom != null || f.dead || !f.entity) return;
      if (Number.isFinite(r.k) && r.k >= 1) f.entity.maxHealth = r.k;
      if (Number.isFinite(r.h) && (!f._gsHealth || r.h < f.entity.health)) f.entity.health = Math.min(r.h, f.entity.maxHealth);
      f._gsHealth = true;
      if (r.d === 1) pool.land(f, Math.max(1, f.entity.health), ledDeathBlow(byOther, mine));
    },
    puppetOf: (owner, n, dead = false) =>
      foes.find((f) => f && f._ownFrom === owner && Number.isInteger(f._ownI) && dungeonLedNumber(f._ownI) === n && !!f.dead === dead) ?? null,
    /** The number of a foe whose brain the server runs, as a blow names it (`{ i, xs }`, gsMaulHost.js, gsFoeCasts.js), or null. */
    serverFoe: (t) => (door && t && isRoomFoe(t) ? roomNumber(t, foes) : null),
    /** The foe whose brain the server runs under number `i` (`xs` a rest's encounter), or null. */
    serverFoeAt(i, xs) {
      const at = !xs ? foes[i] : null;
      if (at && isRoomFoe(at) && at._encId == null && at._surI == null) return at;
      return foes.find((t) => t && isRoomFoe(t) && (xs ? t._encId === i : t._surI === i)) ?? null;
    },
    /** The stage a blow's blood is drawn on, for a blow the server told of. */
    hitEffects,
  };

  /** Whether damage on `f` is the server's to land: a player's shaft or spell on my own held foe. The server
   *  flies every shaft and lands every cast of a dungeon it runs, so this page's own landing takes no health. */
  const flown = (f, fromPlayer, kind) => !!fromPlayer && (kind === 'arrow' || kind === 'spell') && mine(f);
  /** Any other damage this page resolved on my own held foe (a fall, another foe's blow, a companion's swing, a
   *  quest's kill): it goes up as gsToldHost.js says, with the door's word of the blow (`how`), and this page lands
   *  none of it. Answers whether the foe is my held one, so lands nothing here. */
  const told = (f, taken, kind, striker = null, how = null, cause = null) => taken > 0 && mine(f) && door.told(f, kind, taken, striker, { ...how, cause }) === true;

  return {
    pool,
    /** The damage this page's copy of `f` takes of a blow it resolved, by the door's own words of it: none on my
     *  held foe, whose numbers are all the server's. */
    kept(f, damage, kind, striker = null, fromPlayer = true, peer = false, round = false) {
      const cause = toldCause(f);
      // a power's own blow is the player's, though no shaft or cast the server flies
      return (cause !== 'power' && flown(f, fromPlayer, kind)) || told(f, damage, kind, striker, { fromPlayer, peer, round }, cause) ? 0 : damage;
    },
    /** Each frame of the dungeon: its pool is stepping, and this is where the player stands. */
    step(playerFeet = null) {
      if (playerFeet) feet = playerFeet;
      door = ledDoorOf(pool);
    },
    /** Whether the server holds `f`. */
    held: (f) => door?.held(f) === true,
    flown,
    told,
    /** A held foe's blow at my player came due: the server is asked to roll it. Answers whether it was asked. */
    swing: (f) => door?.swing(f) === true,
    /** My held foe's blow at foe `t` came due, or its shaft `shaft` met it: the server's to roll where it holds both,
     *  or where my held ally strikes a foe of the server's own (gsMaulHost.js). Answers whether this page rolls none. */
    maul: (f, t, shaft = null) => door?.maul(f, t, hitEffects, shaft) === true,
    /**
     * A foe's bolt or touch met foe `target`: my companion's is the server's to land where the target is the
     * server's (gsFoeCasts.js spell), and what a Transfer drew is the companion's here. `caster` is the caster's
     * entity, its sinks and its foe, as the cast engine carries them. Answers whether the page lands none of it.
     */
    spell(caster, target, spell, casterLevel) {
      if (servedFoeCasts()?.spell(caster?.foe, target, spell) !== true) return false;
      landTransferGain(spell, casterLevel, target.entity, caster);
      return true;
    },
    /**
     * My loose stand fell. A held one's body takes the server's list (scenes/gsBodyHost.js). One of a kind the
     * server holds that fell unheld keeps its quest's pieces and nothing this page rolled, while a realm character
     * plays in a dungeon the server runs (systems/loot/serverBodies.js).
     */
    fell(f) {
      if (!looseStand(f)) return;
      if (door?.fell(f) !== true && ledKind(f)) unservedBody(f.entity);
    },
    /** The hooks of a window over `f`'s body, with the server's own added while its list is on the body: nothing
     *  is written under an open window, and its takes are read as it closes. Null for a body of the page's own. */
    windowOf(f, hooks = null) {
      const body = door?.body(f) ?? null;
      let own = null;
      body?.window((h) => void (own = h))(hooks ?? {});
      return own;
    },
  };
}
