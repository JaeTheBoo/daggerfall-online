// What the page sends for a blow or a spell between foes when the foe it meets is the game server's (scenes/
// gsLedHost.js): never a number. A spell of a held foe this page leads, whose area met held foes, goes up as the
// spell it cast (`fcast`), and one turned back off this player's Spell Reflection the same (`rf`): the server lands
// it from its own copy's spells (game-server/src/heldCasts.js). A companion of this page's own (a crew hand, a sworn
// revenant) that swings or looses a shaft at a held foe goes up as an `ally` frame, at the swing itself, and so does
// its spell at a held foe or one whose brain the server runs. The server rolls each from its stand-in
// (game-server/src/allyBlows.js): the page's own roll is shown and lands nothing.
import { GS_FOE_CAST_ON_MAX, GS_SPELL_INDEX_MAX } from '../net/gsWire.js';
import { applySpell, isHealHealth, isTransferAttribute, isTransferFatigue, isTransferHealth } from '../systems/effects.js';
import { allyFrame, companionNumber } from './gsAllyFrame.js';

/** How long a companion's swing asked at a held foe answers the number its page's roll then resolves, in milliseconds. */
export const COMPANION_ASKED_MS = 1000;
/** How long after a held foe's spell on itself its page takes the server's health for it, a rise too, in milliseconds:
 *  a record already on its way when the cast went up carries the health from before it. */
export const SELF_CAST_TAKEN_MS = 1000;

/** Whether `striker` is a companion of this page's own, standing: a crew hand or a sworn revenant. */
export const ownCompanion = (/** @type {any} */ striker) => !!striker && striker.companion != null && !striker.puppet && striker._ownFrom == null && !striker.dead;

/** A stock spell's index, as the wire names one, or null for a spell of no stock place. */
const stockIndex = (/** @type {any} */ spell) => (Number.isInteger(spell?.index) && spell.index >= 0 && spell.index < GS_SPELL_INDEX_MAX && !spell.custom ? spell.index : null);

/** Whether a spell is an area, about its caster or at range: the server takes a held foe's areas alone. */
const isArea = (/** @type {any} */ spell) => spell.rangeType === 3 || spell.rangeType === 4;

/**
 * What a companion's Transfer spell gives the companion, where the server lands the spell on the foe. The server holds
 * no body for a companion, so its health, fatigue and stats are the page's to raise. The foe's half is rolled on a
 * copy of it with no sinks, so nothing of it is taken here.
 * @param {any} spell @param {number} casterLevel @param {any} struck the foe's entity
 * @param {{ entity: any, sinks: any }} caster @param {() => number} [rolls]
 */
export function landTransferGain(spell, casterLevel, struck, caster, rolls = Math.random) {
  const effects = (spell.effects ?? []).filter((/** @type {any} */ effect) => effect && (isTransferHealth(effect) || isTransferFatigue(effect) || isTransferAttribute(effect)));
  if (!effects.length) return;
  const copy = { ...struck, activeEffects: [...(struck.activeEffects ?? [])] };
  applySpell({ ...spell, effects }, casterLevel, copy, {}, rolls, caster);
}

/**
 * The page's doors to the game server. `send` puts a frame on its socket, `held(f)` says whether it holds a foe, and
 * `inRoom(p)` answers a point of the page in the room's frame, or null. `serverFoe(f)` answers the room's number for a
 * foe whose brain the server runs, or null, and `numberOf(c)` numbers a companion that has no number yet, or answers
 * null. `queue` runs a function once the landing in hand is done.
 * @typedef {{ send: (frame: object) => boolean, held: (f: any) => boolean, inRoom: (p: number[]) => number[]|null, serverFoe?: (f: any) => { i: number, xs: boolean }|null, numberOf?: (c: any) => number|null, now?: () => number, queue?: (fn: () => void) => void }} FoeCastDoors
 */

/** What goes up of the blows and spells between foes, through these doors. @param {FoeCastDoors} io */
export function createGsFoeCasts({ send, held, inRoom, serverFoe = () => null, numberOf = () => null, now = () => performance.now(), queue = (fn) => void Promise.resolve().then(fn) }) {
  /** One held caster's area, gathered while it lands, by caster and spell. @type {Map<string, { i: number, sp: number, on: number[], ab?: 1 }>} */
  const areas = new Map();
  /** Each companion's last swing asked of the server, by companion: the foe and when. @type {WeakMap<object, { f: any, at: number }>} */
  const asked = new WeakMap();
  const leads = (/** @type {any} */ f) => !!f && !f.dead && held(f) && f._gsOwn === true;

  /** The room's number for held foe `f`, which it numbers among its encounters. */
  const heldNumber = (/** @type {any} */ f) => ({ i: f._gs, xs: true });

  /** My companion `c`'s `ally` frame at the foe the room numbers `on`, with its shaft or spell part; answers whether it went. */
  function ally(/** @type {any} */ c, /** @type {{ i: number, xs: boolean }} */ on, /** @type {{ sh?: 1, sp?: number }} */ part) {
    const feet = c.ai?.feet ? inRoom(c.ai.feet) : null;
    const frame = allyFrame(c, { foe: on.i, encounter: on.xs, number: companionNumber(c) ?? numberOf(c), feet, part });
    return frame != null && send(frame);
  }

  return {
    /** Whether `f` is a held foe this page leads, whose own casts it tells the server of. */
    leads,
    /**
     * A foe's spell met foe `target` (hostMagic.js applySpellToFoe, gsDungeonLed.js spell). Answers whether the server
     * lands it, and then the page lands nothing on the target: my companion's spell on a held foe or on one whose
     * brain the server runs, or my own held foe's area on a held foe. Any other spell is the page's to land.
     */
    spell(/** @type {any} */ caster, /** @type {any} */ target, /** @type {any} */ spell) {
      const sp = stockIndex(spell);
      if (sp == null || !target || target.dead) return false;
      if (ownCompanion(caster)) {
        const on = held(target) ? heldNumber(target) : serverFoe(target);
        if (on) ally(caster, on, { sp });
        return on != null;
      }
      if (!held(target) || !isArea(spell)) return false;
      if (!leads(caster) || caster === target) return false;
      const key = `${caster._gs}:${sp}`;
      const area = areas.get(key);
      if (area) {
        if (area.on.length < GS_FOE_CAST_ON_MAX && !area.on.includes(target._gs)) area.on.push(target._gs);
        return true;
      }
      areas.set(key, { i: caster._gs, sp, on: [target._gs] });
      // every foe one blast meets lands in one pass of the engine: they go up as one cast
      queue(() => {
        const cast = areas.get(key);
        areas.delete(key);
        if (cast) send({ t: 'fcast', ...cast });
      });
      return true;
    },
    /**
     * My own held foe `f` cast `spell` on itself: the server lands it on its copy, whose next health this page takes.
     * Answers whether the page lands nothing of it: a spell that only heals. One that does more lands here too, for
     * what the page shows of it.
     */
    self(/** @type {any} */ f, /** @type {any} */ spell) {
      const sp = stockIndex(spell);
      if (sp == null || !leads(f) || !send({ t: 'fcast', i: f._gs, sp, on: [], me: 1 })) return false;
      f._gsHealed = now() + SELF_CAST_TAKEN_MS;
      return (spell.effects ?? []).every((e) => e && isHealHealth(e));
    },
    /**
     * My own held foe's spell my Spell Absorption drank: it goes up with the held foes its area met in the same pass,
     * as one cast, and the server credits what it gave back at its most (game-server/src/heldAbsorb.js).
     */
    absorbed(/** @type {any} */ caster, /** @type {any} */ spell) {
      const sp = stockIndex(spell);
      if (sp == null || !leads(caster)) return false;
      const key = `${caster._gs}:${sp}`;
      const area = areas.get(key);
      if (area) {
        area.ab = 1;
        return true;
      }
      areas.set(key, { i: caster._gs, sp, on: [], ab: 1 });
      queue(() => {
        const cast = areas.get(key);
        areas.delete(key);
        if (cast) send({ t: 'fcast', ...cast });
      });
      return true;
    },
    /** My own held foe's spell turned back off my Spell Reflection, or the `whole` of it off the gem of Reflect: the
     *  server lands it on its caster. */
    turned(/** @type {any} */ caster, /** @type {any} */ spell, whole = false) {
      const sp = stockIndex(spell);
      return sp != null && leads(caster) && send({ t: 'fcast', i: caster._gs, sp, on: [], rf: whole ? 2 : 1 });
    },
    /**
     * My companion `c`'s swing came due at held foe `f`, or its shaft met it: the server is asked to roll it, whatever
     * this page's own roll shows. Answers whether it was asked.
     */
    companion(/** @type {any} */ c, /** @type {any} */ f, shaft = false) {
      if (!ownCompanion(c) || !f || f.dead || !held(f) || !ally(c, heldNumber(f), shaft ? { sh: 1 } : {})) return false;
      asked.set(c, { f, at: now() });
      return true;
    },
    /** Whether my companion `c`'s blow on held foe `f` was asked of the server at its swing, so its number goes nowhere. */
    asked(/** @type {any} */ c, /** @type {any} */ f) {
      const last = c ? asked.get(c) : null;
      return !!last && last.f === f && now() - last.at <= COMPANION_ASKED_MS;
    },
  };
}
