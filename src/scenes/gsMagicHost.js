// The client's half of the server's spells (game-server/src/spells.js). While a game server runs a dungeon's foes, a
// spell this player releases goes up as a `cast` frame naming it by its place in the book and its key, or an item's
// by its piece, and no spell of this player's lands on a foe the server runs: the server lands it there. The cast
// still spends and draws here. A foe's spell that met this player comes down on a `harm` frame and lands through the
// player's own effects, as does this player's own spell that a foe reflected. A foe's spell this player reflects goes
// back up as `reflect`, and what this player's spell gave back comes down as `gain`. A gift to a party mate goes up
// too (`a`), as do the mates a release's touch, area or missile reached (`gift`), so the server counts a heal there.
// A server foe's missile is drawn here and lands nothing (castOneShot).
import { setServedCasts } from '../systems/servedCasts.js';
import { spellRecordOfIndex } from '../systems/loot/loot.js';
import { playerDoor } from '../systems/playerDoor.js';
import { riderBundle } from '../systems/arcanePowers.js';
import { spellKey, carriedPart, usedPart, readGsGain, GS_BOOK_MAX, GS_CAST_N_MAX, GS_GIFT_MATES_MAX } from '../net/gsWire.js';
import { targetAimPoint } from '../characters/enemy/enemyTargets.js';
import { CAPSULE_HEIGHT } from '../player/motor.js';

/**
 * A puppet's cast this client does not land: answers true, for its sprite's one-shot. A ranged `spell` of a foe the
 * game server runs is drawn as well, by `magic`'s engine, from the foe's middle at the middle of `at`, the body the
 * stream names (this player, whose body is `playerFeet` and `playerHeight`, or a peer). It lands nothing: the server
 * flies it, and its `harm` lands it. `spell` is null for any other foe's cast, and `at` null for a body not here.
 */
export function castOneShot(foe, spell, magic, at, playerFeet, playerHeight) {
  if (!spell || (spell.rangeType !== 2 && spell.rangeType !== 4) || !at) return true;
  const aim = targetAimPoint(at, playerFeet, playerHeight);
  if (!aim) return true;
  const body = foe.ai;
  const from = [body.feet[0], body.feet[1] + (body.centreOffset ?? (body.height ?? CAPSULE_HEIGHT) / 2), body.feet[2]];
  const toward = [aim[0] - from[0], aim[1] - from[1], aim[2] - from[2]];
  const len = Math.hypot(toward[0], toward[1], toward[2]) || 1;
  magic?.spellVisual?.({ from, dir: [toward[0] / len, toward[1] / len, toward[2] / len], element: spell.element, rangeType: spell.rangeType, casterFoe: foe });
  return true;
}

const toCentimetres = (/** @type {number} */ value) => Math.round(value * 100) / 100;
const toTenThousandths = (/** @type {number} */ value) => Math.round(value * 1e4) / 1e4;

const keys = new WeakMap();
/** A spell's key, worked out once for each spell. */
const keyOf = (spell) => {
  let key = keys.get(spell);
  if (key == null) keys.set(spell, (key = spellKey(spell)));
  return key;
};

/** A spell's place in a book: where it stands, else the first spell with its key, else -1. */
export function bookPlace(book, spell) {
  if (!Array.isArray(book) || !spell) return -1;
  const at = book.indexOf(spell);
  if (at >= 0) return at;
  const key = keyOf(spell);
  return book.findIndex((other) => other && keyOf(other) === key);
}

/** The spell a reflected `harm` names in a book: the one at `place` when its key is `key`, else the first with that key, else null. */
function ownSpellOf(book, place, key) {
  if (!Array.isArray(book)) return null;
  const at = book[place];
  if (at && keyOf(at) === key) return at;
  return book.find((other) => other && keyOf(other) === key) ?? null;
}

/**
 * `modes` is the world's mode machine. `live` answers whether the server runs this dungeon's foes, `send` puts a
 * frame on its socket, and `entity` is the player whose book the record holds.
 * @param {any} modes @param {{ live: () => boolean, send: (frame: object) => boolean, entity: any }} io
 */
export function createGsMagicHost(modes, { live, send, entity }) {
  let n = 0;
  const served = () => live() && modes?.mode === 'dungeon';

  setServedCasts({
    // A layout foe or a rest's encounter the server streams: never a foe a party mate owns, nor a companion.
    holds: (foe, isPuppet) => served() && !!foe && foe._ownFrom == null && foe.companion == null && !!isPuppet?.(foe),
    // A free cast goes up only as an item's, naming its piece (`it`): no other free cast lands on a server foe.
    cast(spell, eye, dir, free, elsewhere = false, token = null, item = null) {
      if (!served() || !spell || !eye || !dir) return false;
      const it = free ? usedPart(entity.items, item, spell) : null;
      const k = it ? 0 : bookPlace(entity.spells, spell);
      if ((free && !it) || k < 0 || k >= GS_BOOK_MAX) return false;
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      const named = it ? { it } : { k, ...carriedPart(spell) };
      const sent = send({ t: 'cast', n, h: keyOf(spell), e: eye.map(toCentimetres), d: dir.map(toTenThousandths), ...(elsewhere ? { o: 1 } : {}), ...named });
      if (sent && token) token.served = n;
      return sent;
    },
    // The mates a told release reached: one frame names them all.
    gift(token, ids) {
      if (!served() || token?.served == null || !Array.isArray(ids)) return false;
      let sent = false;
      for (let at = 0; at < ids.length; at += GS_GIFT_MATES_MAX) sent = send({ t: 'gift', n: token.served, as: ids.slice(at, at + GS_GIFT_MATES_MAX) }) || sent;
      return sent;
    },
    ally(spell, eye, dir, id) {
      if (!served() || !spell || !eye || !dir || typeof id !== 'string') return false;
      const k = bookPlace(entity.spells, spell);
      if (k < 0 || k >= GS_BOOK_MAX) return false;
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      return send({ t: 'cast', n, k, h: keyOf(spell), e: eye.map(toCentimetres), d: dir.map(toTenThousandths), a: id, ...carriedPart(spell) });
    },
  });

  return {
    /**
     * How a `harm` frame's spell lands on this player: a function `(foe, magic)` for the dungeon to call on the foe
     * that cast it, undefined for a blow that carries no spell, or null for a spell this client cannot name. Where the
     * server rolled this player's Spell Reflection (`rf`), its verdict stands in the chain's own roll. A foe's spell the
     * server reflected goes up as `reflect` once the chain reached it, for the server to land on its foe: none lands
     * here on its puppet.
     * @param {import('../net/gsWire.js').GsHarm} harm
     */
    landing(harm) {
      if (harm.sp != null) {
        const spell = spellRecordOfIndex(harm.sp);
        if (!spell) return null;
        const verdict = harm.rf != null ? { reflectVerdict: harm.rf === 1 } : null;
        return (foe, magic) => {
          const landed = magic?.applySpellToPlayer(spell, harm.sl, { entity: foe.entity, sinks: {}, foe, served: true }, verdict);
          if (harm.rf === 1 && landed?.reflected) send({ t: 'reflect', i: harm.i, sp: harm.sp, ...(harm.xs ? { xs: 1 } : {}) });
          return landed;
        };
      }
      if (harm.bk == null) return undefined;
      const spell = ownSpellOf(entity.spells, harm.bk, harm.bh);
      if (!spell) return null;
      return (_foe, magic) => magic?.applySpellToPlayer(spell, harm.sl, { entity, sinks: {} }, { reflectedCount: 1 });
    },
    /** A `gain` frame: what this player's spell took from a foe the server runs, landed once on this player, and a
     *  path rider's bundle cast on this player as a power lands. A player who died since the landing takes none. */
    gain(frame) {
      if (!(entity?.health > 0)) return;
      const gain = readGsGain(frame);
      if (!gain) return;
      const door = playerDoor();
      door?.restore?.(gain.h, gain.f, gain.m);
      const bundle = gain.r ? riderBundle(gain.r, gain.rn) : null;
      if (bundle) door?.castOnPlayer?.(bundle, { power: true });
    },
    /** The door closes: the engine casts as it always has. */
    stop() {
      setServedCasts(null);
    },
  };
}
