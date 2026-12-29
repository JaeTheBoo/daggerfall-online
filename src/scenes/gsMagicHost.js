// The client's half of the server's spells (game-server/src/spells.js). While a game server runs a dungeon's foes, a
// spell this player releases goes up as a `cast` frame naming it by its place in the book and its key, or an item's
// by its piece, and no spell of this player's lands on a foe the server runs: the server lands it there. The cast
// still spends and draws here. A foe's spell that met this player comes down on a `harm` frame and lands through the
// player's own effects, or as the server landed it (`sv`, `fx`); so does this player's spell a foe reflected. A foe's
// spell reflected here goes up as `reflect`; what this player's spell gave back comes down as `gain`. A gift to a
// mate goes up (`a`, and `gift` for the mates reached) wherever the server counts health, which credits the heal. A
// server foe's missile is drawn here and lands nothing.
import { setServedCasts } from '../systems/servedCasts.js';
import { spellRecordOfIndex } from '../systems/loot/loot.js';
import { playerDoor } from '../systems/playerDoor.js';
import { riderBundle } from '../systems/arcanePowers.js';
import { lootMendingHeard } from '../systems/loot/lootPowers.js';
import { clearServedLingering, setServedLingering } from '../systems/servedSpell.js';
import { ledHeld } from '../systems/ledDoor.js';
import { silenceBlocksCast, silencedText } from '../systems/mysticism.js';
import { giveCastBack } from '../systems/spell/bloodCasting.js';
import { allyCastable } from '../systems/allyCast.js';
import { spellKey, carriedPart, usedPart, readGsGain, readGsSpell, readGsFx, GS_BOOK_MAX, GS_CAST_N_MAX, GS_GIFT_MATES_MAX, GS_CAST_ON_MAX } from '../net/gsWire.js';
import { setMidScreenText } from '../ui/midScreenText.js';
import { targetAimPoint } from '../characters/enemy/enemyTargets.js';
import { t } from '../systems/textManager.js';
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

/** What a player reads when the server refused a cast: it lands nothing, and its magicka is given back. */
export const SPELL_REFUSED_TEXT = 'Your spell fizzles.';
export const spellRefusedText = () => t('gs.magic.refused', SPELL_REFUSED_TEXT);
/** The casts whose cost this page keeps until the server's word of each comes. */
export const SERVED_COSTS_KEPT = 32;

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
 * frame on its socket, and `entity` is the player whose book the record holds. `frameOf` answers the room's frame
 * in a cell and a building (gsShadowHost.js roomFrame): a cast's eye is told in it. With none, as the page has it.
 * @param {any} modes @param {{ live: () => boolean, send: (frame: object) => boolean, entity: any, frameOf?: (() => any)|null }} io
 */
export function createGsMagicHost(modes, { live, send, entity, frameOf = null }) {
  let n = 0;
  /** What each cast this page sent cost and took of the player, by the cast's number, until its verdict.
   *  @type {Map<number, { cost: number, paid: { magicka: number, health: number } }>} */
  const costs = new Map();
  /** The number of the last cast whose verdict was applied here, 0 for none: the vitals' reports say it. */
  let seen = 0;
  const paidFor = (/** @type {number} */ cast, /** @type {any} */ token, /** @type {boolean} */ free) => {
    const cost = !free && Number.isFinite(token?.cost) ? token.cost : 0;
    costs.set(cast, { cost, paid: token?.paid ?? { magicka: cost, health: 0 } });
    if (costs.size > SERVED_COSTS_KEPT) costs.delete(/** @type {number} */ (costs.keys().next().value));
  };
  const served = () => live() && modes?.mode === 'dungeon';
  // A room where the server counts this player's body and runs no foe of its own (a building, a cell): a cast that lands on
  // the caster alone goes up, so its heal is the server's to credit and its cost the server's. Any other is the page's.
  const counted = (/** @type {any} */ spell) => live() && (modes?.mode === 'interior' || modes?.mode === 'exterior') && spell?.rangeType === 0;
  // A foe of the page's own that the server holds (a cell's, a building's, a dungeon's loose stand): the server lands
  // a touch on it, and an area about its caster. A missile there is still the page's: only the page has the ground
  // it bursts on.
  const near = (/** @type {any} */ spell) => spell?.rangeType === 1 || spell?.rangeType === 3;
  const heldFor = (/** @type {any} */ foe, /** @type {any} */ spell) => live() && near(spell) && ledHeld(foe);
  const ledRoom = () => live() && (modes?.mode === 'interior' || modes?.mode === 'exterior');
  // Wherever the server counts this player's health it counts a mate's too, so a gift to a mate is told in each: with
  // no word of it the server takes the mate's heal for a rise with no cause, and cuts it.
  const counts = () => served() || ledRoom();
  // A release made only of gifts is told in a cell and a building at any range: the mates it reaches name it (`gift`).
  const given = (/** @type {any} */ spell) => ledRoom() && allyCastable(spell);
  /** The held foes each release's missile reached, by its token, until the frame that names them all goes. @type {WeakMap<object, number[]>} */
  const reached = new WeakMap();
  /** The piece each item's release came from, by its token: its missile names the piece where it reached held foes. @type {WeakMap<object, any>} */
  const items = new WeakMap();
  /** The `it` part of an item's release by its token, or null for a book's. */
  const usedOf = (/** @type {any} */ token, /** @type {any} */ spell) => (token && items.has(token) ? usedPart(entity.items, items.get(token), spell) : null);
  const landed = (/** @type {any} */ spell, /** @type {any} */ token, /** @type {number[]} */ on) => {
    const it = usedOf(token, spell);
    const k = it ? 0 : bookPlace(entity.spells, spell);
    if (!on.length || k < 0 || k >= GS_BOOK_MAX) return false;
    n = (n + 1) % (GS_CAST_N_MAX + 1);
    const sent = send({ t: 'cast', n, h: keyOf(spell), d: [0, 0, 1], on, ...(it ? { it } : { k, ...carriedPart(spell) }) });
    if (sent && token) paidFor(n, token, !!it);
    return sent;
  };
  /** A point of the page in the room's frame, or null while a cell or a building has no frame yet. */
  const inRoom = (/** @type {number[]} */ p) => {
    const frame = frameOf && modes?.mode !== 'dungeon' ? frameOf() : null;
    if (!frameOf || modes?.mode === 'dungeon') return p;
    if (frame?.to) return frame.to(p);
    return frame?.at ? [p[0] - frame.at[0], p[1] - frame.at[1], p[2] - frame.at[2]] : null;
  };

  setServedCasts({
    // A layout foe or a rest's encounter the server streams: never a foe a party mate owns, nor a companion.
    holds: (foe, isPuppet, spell = null) => !!foe && foe.companion == null && ((served() && foe._ownFrom == null && !!isPuppet?.(foe)) || heldFor(foe, spell)),
    // A free cast goes up only as an item's, naming its piece (`it`): no other free cast lands on a server foe.
    cast(spell, eye, dir, free, elsewhere = false, token = null, item = null) {
      // an item's release keeps its piece: a missile the page flies names it when it reaches a held foe
      if (token && free && item) items.set(token, item);
      if (!spell || !eye || !dir || !(served() || counted(spell) || (ledRoom() && near(spell)) || given(spell))) return false;
      const at = inRoom(eye);
      if (!at) return false;
      const it = free ? usedPart(entity.items, item, spell) : null;
      const k = it ? 0 : bookPlace(entity.spells, spell);
      if ((free && !it) || k < 0 || k >= GS_BOOK_MAX) return false;
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      const named = it ? { it } : { k, ...carriedPart(spell) };
      const sent = send({ t: 'cast', n, h: keyOf(spell), e: at.map(toCentimetres), d: dir.map(toTenThousandths), ...(elsewhere ? { o: 1 } : {}), ...named });
      if (sent && token) token.served = n;
      if (sent) paidFor(n, token, !!free);
      return sent;
    },
    // The mates a told release reached: one frame names them all.
    gift(token, ids) {
      if (!counts() || token?.served == null || !Array.isArray(ids)) return false;
      let sent = false;
      for (let at = 0; at < ids.length; at += GS_GIFT_MATES_MAX) sent = send({ t: 'gift', n: token.served, as: ids.slice(at, at + GS_GIFT_MATES_MAX) }) || sent;
      return sent;
    },
    // A missile of the player's, or its blast, reached a held foe in a cell or a building, where only the page has
    // the ground it flies over: the server lands it there. One frame names every foe a release reached. An item's
    // missile names its piece, so the server casts the piece's own spell.
    land(spell, foe, token = null) {
      const far = spell?.rangeType === 2 || spell?.rangeType === 4;
      if (!ledRoom() || !far || !ledHeld(foe) || !Number.isInteger(foe._gs) || (!usedOf(token, spell) && bookPlace(entity.spells, spell) < 0)) return false;
      // a missile of gifts was told as it left, for the mates it reaches: it is not told again, and lands on no foe
      if (token?.served != null) return true;
      if (!token) return landed(spell, null, [foe._gs]);
      let on = reached.get(token);
      if (!on) {
        reached.set(token, (on = []));
        const list = on;
        void Promise.resolve().then(() => {
          reached.delete(token);
          landed(spell, token, list);
        });
      }
      if (!on.includes(foe._gs) && on.length < GS_CAST_ON_MAX) on.push(foe._gs);
      return true;
    },
    // A missile of the player's met the body of a held foe that may yet get up: the server lands it there. A dungeon's
    // server flies the missile itself, where the release was told.
    body(spell, foe, token = null) {
      return served() ? ledHeld(foe) && token?.served != null : this.land(spell, foe, token);
    },
    // A Resurrect cast at a fallen mate's body, wherever the server counts this player: it lets the mate rise there.
    raise(spell, eye, dir) {
      const here = live() && (modes?.mode === 'dungeon' || modes?.mode === 'interior' || modes?.mode === 'exterior');
      const k = bookPlace(entity.spells, spell);
      if (!here || !eye || !dir || k < 0 || k >= GS_BOOK_MAX) return false;
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      return send({ t: 'cast', n, k, h: keyOf(spell), e: eye.map(toCentimetres), d: dir.map(toTenThousandths), o: 1, rz: 1, ...carriedPart(spell) });
    },
    // A gift to the mate under the crosshair. The server finds the mate by its id and its own body, so the eye is
    // told only where the room's frame is known.
    ally(spell, eye, dir, id) {
      if (!counts() || !spell || !eye || !dir || typeof id !== 'string') return false;
      const k = bookPlace(entity.spells, spell);
      if (k < 0 || k >= GS_BOOK_MAX) return false;
      const at = inRoom(eye);
      n = (n + 1) % (GS_CAST_N_MAX + 1);
      return send({ t: 'cast', n, k, h: keyOf(spell), ...(at ? { e: at.map(toCentimetres) } : {}), d: dir.map(toTenThousandths), a: id, ...carriedPart(spell) });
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
        // the server landed it: its numbers and what lingers are shown, and no word goes back
        const landed = harm.sv ? { landed: { dmg: harm.dmg, ...harm.sv } } : null;
        if (landed) return (foe, magic) => magic?.applySpellToPlayer(spell, harm.sl, { entity: foe.entity, sinks: {}, foe, served: true }, landed);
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
    /**
     * An `fx` frame: a round the server ran on what a foe's spell left on this player. What it took goes through the
     * player's own sinks, and the markers stand as the server's list says. With no scene running, the list alone.
     */
    rounds(frame) {
      const round = live() ? readGsFx(frame) : null;
      if (!round) return false;
      const door = playerDoor();
      if (door?.servedRound) door.servedRound(round);
      else setServedLingering(entity, round.l);
      return true;
    },
    /** A `gain` frame: what this player's spell took from a foe the server runs, or a vampiric blade's blow on one
     *  healed, landed once on this player, and a path rider's bundle cast on this player as a power lands. A round of
     *  Titan's Mending the server ran is landed the same way, and its first round said. A player who died since the
     *  landing takes none. */
    gain(frame) {
      if (!(entity?.health > 0)) return;
      const gain = readGsGain(frame);
      if (!gain) return;
      const door = playerDoor();
      door?.restore?.(gain.h, gain.f, gain.m);
      if (gain.mr) lootMendingHeard(entity, gain.mr);
      const bundle = gain.r ? riderBundle(gain.r, gain.rn) : null;
      if (bundle) door?.castOnPlayer?.(bundle, { power: true });
    },
    /**
     * A `spell` frame: the server's word on this player's cast. The magicka a cast costs is the server's, so what
     * this page took for it is set right by the difference, and a cast the server refused is given back whole and
     * said. From then this page's reports name the cast, and the server settles its magicka by them.
     */
    verdict(frame) {
      const v = readGsSpell(frame);
      if (!v) return false;
      seen = v.n;
      const told = costs.get(v.n);
      costs.delete(v.n);
      if (told && entity && v.no) giveCastBack(entity, told.paid);
      else if (told && entity) {
        const owed = v.c - told.cost;
        if (owed) entity.magicka = Math.max(0, Math.min(entity.maxMagicka ?? Infinity, (entity.magicka ?? 0) - owed));
      }
      // a cast the server refused for a silence it holds says the silence, as the page's own gate does
      if (v.no) setMidScreenText(silenceBlocksCast(entity) ? silencedText() : spellRefusedText());
      return true;
    },
    /** The last cast whose verdict this page applied, 0 for none. */
    get seen() {
      return seen;
    },
    /** A new welcome: no cast of the last room waits, and nothing the last room's server held stands. */
    welcome() {
      clearServedLingering(entity);
      costs.clear();
      seen = 0;
    },
    /** The door closes: the engine casts as it always has. */
    stop() {
      clearServedLingering(entity);
      setServedCasts(null);
      costs.clear();
    },
  };
}
