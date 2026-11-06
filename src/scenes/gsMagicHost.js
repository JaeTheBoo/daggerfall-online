// The client's half of the server's spells (game-server/src/spells.js). While a game server runs a dungeon's foes, a
// spell this player releases goes up as a `cast` frame naming it by its place in the book and its key, and no spell
// of this player's lands on a foe the server runs: the server lands it there. The cast still spends and draws here. A
// foe's spell that met this player comes down on a `harm` frame, and lands here through the player's own effects, as
// does this player's own spell that a foe reflected. A server foe's missile is drawn here and lands nothing (castOneShot).
import { setServedCasts } from '../systems/servedCasts.js';
import { spellRecordOfIndex } from '../systems/loot/loot.js';
import { spellKey, GS_BOOK_MAX, GS_CAST_N_MAX } from '../net/gsWire.js';
import { targetAimPoint } from '../characters/enemy/enemyTargets.js';
import { CAPSULE_HEIGHT } from '../player/motor.js';

/**
 * A puppet's cast this client does not land: answers true, for its sprite's one-shot. A ranged `spell` of a foe the
 * game server runs is drawn as well, by `magic`'s engine, from the foe's middle at the middle of `at`, the body the
 * stream names (this player, whose body is `playerFeet` and `playerHeight`, or a peer). It lands nothing: the server
 * flies it, and its `harm` lands it. `spell` is null for any other foe's cast, and `at` null for a body not here.
 */
export function castOneShot(f, spell, magic, at, playerFeet, playerHeight) {
  if (!spell || (spell.rangeType !== 2 && spell.rangeType !== 4) || !at) return true;
  const aim = targetAimPoint(at, playerFeet, playerHeight);
  if (!aim) return true;
  const a = f.ai;
  const from = [a.feet[0], a.feet[1] + (a.centreOffset ?? (a.height ?? CAPSULE_HEIGHT) / 2), a.feet[2]];
  const d = [aim[0] - from[0], aim[1] - from[1], aim[2] - from[2]];
  const len = Math.hypot(d[0], d[1], d[2]) || 1;
  magic?.spellVisual?.({ from, dir: [d[0] / len, d[1] / len, d[2] / len], element: spell.element, rangeType: spell.rangeType, casterFoe: f });
  return true;
}

const q2 = (v) => Math.round(v * 100) / 100;
const q4 = (v) => Math.round(v * 1e4) / 1e4;

const keys = new WeakMap();
/** A spell's key, worked out once for each spell. */
const keyOf = (spell) => {
  let k = keys.get(spell);
  if (k == null) keys.set(spell, (k = spellKey(spell)));
  return k;
};

/** A spell's place in a book: where it stands, else the first spell with its key, else -1. */
export function bookPlace(book, spell) {
  if (!Array.isArray(book) || !spell) return -1;
  const at = book.indexOf(spell);
  if (at >= 0) return at;
  const h = keyOf(spell);
  return book.findIndex((sp) => sp && keyOf(sp) === h);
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
    cast(spell, eye, dir, free) {
      if (!served() || free || !spell || !eye || !dir) return false;
      const k = bookPlace(entity.spells, spell);
      if (k < 0 || k >= GS_BOOK_MAX) return false;
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      return send({ t: 'cast', n, k, h: keyOf(spell), e: eye.map(q2), d: dir.map(q4) });
    },
  });

  return {
    /**
     * How a `harm` frame's spell lands on this player: a function `(foe, magic)` for the dungeon to call on the foe
     * that cast it, undefined for a blow that carries no spell, or null for a spell this client cannot name.
     * @param {import('../net/gsWire.js').GsHarm} harm
     */
    landing(harm) {
      if (harm.sp != null) {
        const spell = spellRecordOfIndex(harm.sp);
        return spell ? (foe, magic) => magic?.applySpellToPlayer(spell, harm.sl, { entity: foe.entity, sinks: {}, foe }) : null;
      }
      if (harm.bk == null) return undefined;
      const spell = entity.spells?.[harm.bk];
      if (!spell || keyOf(spell) !== harm.bh) return null;
      return (_foe, magic) => magic?.applySpellToPlayer(spell, harm.sl, { entity, sinks: {} }, { reflectedCount: 1 });
    },
    /** The door closes: the engine casts as it always has. */
    stop() {
      setServedCasts(null);
    },
  };
}
