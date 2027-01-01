// The client's half of the server's count of this player's health (game-server/src/seatVitals.js). While a game server
// runs a dungeon's foes and its welcome says it counts this player's health, this client reports its health, magicka
// and fatigue when they move, with the last word of the count it applied, the potions it drank and what its damage door
// kept off each blow the server rolled (characters/playerEntity.js openDoorTrace). The door's evasions and mercy roll on
// the blow's seed (systems/doorRoll.js). The server's `vit` frame cuts this player's health by what it could not account
// for, or calls this player dead, through the player's own death. A player who rises where it fell, as the starting
// dungeon's respawn does, says so in its reports for a while: the server lets the count back into the fight. A report
// goes out from the socket's frames and a timer as well as the frame loop, so a page in a background tab still answers.
import { readGsVitDown, gsDoorRoll, gsRollCode, GS_VIT_REPORT_MS, GS_GUARD_REGISTRIES, GS_DOOR_STEP, GS_VIT_CLAIMS_MAX, GS_RISE_SAY_MS } from '../net/gsWire.js';
import { DECLARE, DECLARES_PER_REPORT } from '../net/wild/pvpVitals.js';
import { forcePlayerDeath, surfacePlayer, openDoorTrace, closeDoorTrace, registerPlayerHarmWitness, servedHurtLanding } from '../characters/playerEntity.js';
import { pendingPlayerBlow } from '../systems/sigil/sigilSetPowers.js';
import { foeHarmLanding } from '../systems/harmMark.js';
import { foeThornsLanding } from '../systems/foeThorns.js';
import { pageHarmOf, addPageHarm, GS_PAGE_HARMS_MAX } from '../net/gsPageHarms.js';
import { maxFatigue } from '../systems/statMods.js';
import { setDoorRolls } from '../systems/doorRoll.js';
import { setPotionListener } from '../combat/pvpPotions.js';
import { setItemUseListener } from '../net/gsItemUses.js';
import { setPlaceUseListener } from '../net/gsPlaceUses.js';
import { setOutColdListener } from '../systems/survival/needs.js';
import { setHealthCountedProbe } from '../net/gsHealthCounted.js';

/** A potion's kind as a report declares it. */
const DECLARED = Object.freeze({ health: DECLARE.hpPotion, magicka: DECLARE.mpPotion, other: DECLARE.otherPotion });
/** A registry's code on the wire, or 0 for a door step the server does not know. */
const registryOf = (name) => GS_GUARD_REGISTRIES.indexOf(name) + 1;
/** The name this host's listeners hold at the player's damage door. */
const GS_VITALS_DOOR = 'gsVitals';
/** The foe a `harm` frame names by the server's id, or null for none. @param {any} harm @returns {{ i: number, xs?: 1 } | null} */
const frameFoeOf = (harm) => (Number.isSafeInteger(harm?.i) && harm.i >= 0 ? { i: harm.i, ...(harm.xs === 1 ? { xs: /** @type {1} */ (1) } : {}) } : null);
/** Whether `attacker` is a foe, and no player's body. @param {any} attacker */
const isFoe = (attacker) => !!attacker && !attacker.isPlayer && !attacker.peer;
/** A claim's points as the wire carries them: hundredths at most. */
const points = (n) => Math.round(n * 100) / 100;

/**
 * What the door did to the blow of word `w` (one trace entry), as the report claims it: the evasion, each registry's
 * points, the Shield's, what Long Fuse holds back for later, then a death save or the guild's mercy. A step no registry
 * names is left out, so it sticks.
 * @param {number} w @param {{ evade?: string, kept: Array<[string, number]>, shield?: number, later?: number, save?: string, mercy?: true }} seen
 */
export function doorClaims(w, seen) {
  const out = [];
  if (seen.evade) {
    if (registryOf(seen.evade)) out.push([w, GS_DOOR_STEP.evade, registryOf(seen.evade)]);
    return out;
  }
  for (const [name, n] of seen.kept) if (registryOf(name) && points(n) > 0) out.push([w, registryOf(name), points(n)]);
  if (seen.shield > 0 && points(seen.shield) > 0) out.push([w, GS_DOOR_STEP.shield, points(seen.shield)]);
  if (points(seen.later ?? 0) > 0) out.push([w, GS_DOOR_STEP.fuse, points(seen.later)]);
  if (seen.save && registryOf(seen.save)) out.push([w, GS_DOOR_STEP.save, registryOf(seen.save)]);
  else if (seen.mercy) out.push([w, GS_DOOR_STEP.mercy, 0]);
  return out;
}

/**
 * `modes` is the world's mode machine. `live` answers whether the server runs this dungeon's foes, `send` puts a frame
 * on its socket, `entity` is the player, `now` the reports' clock and `timers` their timer's (setTimeout, clearTimeout).
 * @param {any} modes
 * @param {{ live: () => boolean, send: (frame: object) => boolean, entity: any, now?: () => number, timers?: { setTimeout: Function, clearTimeout: Function }, castSeen?: () => number }} io
 * `castSeen` answers the last cast whose verdict the page applied (gsMagicHost.js): each report says it, so the server
 * settles this player's magicka only by a report made after its last cast's cost was laid on.
 */
export function createGsVitalsHost(modes, { live, send, entity, now = () => performance.now(), timers = globalThis, castSeen = () => 0 }) {
  let on = false;
  let n = 0;
  let w = 0;
  let sentAt = -Infinity;
  let last = '';
  let timer = null;
  /** Whether the player's health was last seen at nought, the mode it fell in, and when it next rose in that mode. */
  let fell = false;
  let fellIn = null;
  let roseAt = -Infinity;
  /** @type {number[]} */
  const drunk = [];
  /** The recipe of each bottle drunk since the last report: the server lands a bottle's wards itself. @type {number[]} */
  const poured = [];
  /** @type {number[][]} */
  const claims = [];
  /** The templates of the items used since the last report that gave the pools at once (gsItemUses.js). @type {number[]} */
  const used = [];
  /** The building's services used since the last report that gave the pools at once (gsPlaceUses.js). @type {number[]} */
  const placed = [];
  /** The harm the page landed itself since the last report, which the server never counted, for its balance log (gsPageHarms.js). @type {import('../net/gsPageHarms.js').GsPageHarm[]} */
  const harms = [];
  /** Whether a hurt landing now is one the server counted: a `harm` frame with its word. */
  let landingServed = false;
  /** The server's id of the foe whose `harm` frame is landing now on the page, or null. */
  let harmFrameFoe = null;
  /** The server's id of each foe whose spell or blow a frame named, so its spell's rounds and its bleed name it too. @type {WeakMap<object, { i: number, xs?: 1 }>} */
  const foeIds = new WeakMap();
  // a dungeon the server runs, a building or a cell of the open world where it holds foes: the welcome counts this
  // player's health in each
  const served = () => on && live() && (modes?.mode === 'dungeon' || modes?.mode === 'interior' || modes?.mode === 'exterior');
  // the powers the server runs on its own count of this player's health stay off the page while it counts
  setHealthCountedProbe(served);
  setPotionListener((kinds, recipe) => {
    if (!served()) return;
    for (const kind of kinds) if (DECLARED[kind] && drunk.length < DECLARES_PER_REPORT) drunk.push(DECLARED[kind]);
    if (Number.isInteger(recipe) && recipe !== 0 && poured.length < DECLARES_PER_REPORT) poured.push(recipe);
  });
  setItemUseListener((templateIndex) => {
    if (served() && used.length < DECLARES_PER_REPORT) used.push(templateIndex);
  });
  setPlaceUseListener((code) => {
    if (served() && placed.length < DECLARES_PER_REPORT) placed.push(code);
  });
  registerPlayerHarmWitness(GS_VITALS_DOOR, (e, harm) => {
    if (e !== entity || !served() || servedHurtLanding()) return;
    if (landingServed) {
      const attacker = pendingPlayerBlow()?.attacker;
      if (isFoe(attacker) && harmFrameFoe) foeIds.set(attacker, harmFrameFoe);
      return;
    }
    const source = harmSource(harm);
    // a foe's harm is told whole, as the server counts a foe's blow; any other is the health it took, since a drowning
    // comes as all the health there is
    addPageHarm(harms, pageHarmOf(source, source && 'foe' in source ? harm.dmg : harm.took));
  });

  /**
   * Whose or what the harm landing now is: a foe's spell or round the page lands, a foe's thorns, the cause the harm
   * names (a foe's bleed, a fall, a trap), else the foe whose blow it is. Null where nothing names it. A spell the
   * server sent names its foe's id, which its rounds then name as well.
   * @param {{ cause: import('../systems/harmCause.js').HarmCause | null, foe: any }} harm
   * @returns {import('../net/gsPageHarms.js').PageHarmSource | null}
   */
  function harmSource(harm) {
    const landing = foeHarmLanding();
    if (landing?.foe) {
      if (landing.kind === 'spell' && harmFrameFoe) foeIds.set(landing.foe, harmFrameFoe);
      return { kind: landing.kind, foe: landing.foe, spell: landing.spell, element: landing.element, id: foeIds.get(landing.foe) ?? null };
    }
    const thorned = foeThornsLanding();
    if (thorned) return { kind: 'thorns', foe: thorned, id: foeIds.get(thorned) ?? null };
    if (harm.cause === 'bleeding' && isFoe(harm.foe)) return { kind: 'bleed', foe: harm.foe, id: foeIds.get(harm.foe) ?? null };
    if (harm.cause) return { cause: harm.cause };
    const attacker = pendingPlayerBlow()?.attacker;
    if (!attacker) return null;
    return isFoe(attacker) ? { kind: 'blow', foe: attacker, id: foeIds.get(attacker) ?? null } : { cause: 'player' };
  }

  // a collapse from exhaustion is said at once, before its hour raises the pools: the server counts the hour's rest
  // and its Medical where its own count of fatigue stands at none (seatVitals.js collapsed)
  let outCold = false;
  setOutColdListener((e) => {
    if (e !== entity || !served()) return;
    outCold = true;
    pump(now());
  });

  /** What the player's vitals are now, as a report says them: whole numbers, never more than the player holds. */
  const vitals = () => {
    const e = entity;
    const whole = (/** @type {unknown} */ value) => (Number.isFinite(value) ? Math.max(0, Math.floor(/** @type {number} */ (value))) : 0);
    return { h: whole(e.health), hm: whole(e.maxHealth), m: whole(e.magicka), mm: whole(e.maxMagicka), f: whole(e.fatigue), fm: whole(maxFatigue(e)) };
  };

  const stopTimer = () => {
    if (timer != null) timers.clearTimeout(timer);
    timer = null;
  };

  /** A report when the vitals moved, a word came, a potion was drunk or the door kept something off, at most every GS_VIT_REPORT_MS. */
  const pump = (nowMs) => {
    if (!served()) return false;
    const vit = vitals();
    if (!(vit.h > 0)) {
      if (!fell) fellIn = modes?.mode ?? null;
      fell = true;
    } else if (fell) {
      // A respawn out of a dungeon or a building is no rise in its room, whose socket stands until the body moves.
      if ((modes?.mode ?? null) === fellIn) roseAt = nowMs;
      [fell, last] = [false, ''];
    }
    const rising = nowMs - roseAt < GS_RISE_SAY_MS;
    const cv = castSeen();
    const key = `${w},${vit.h},${vit.hm},${vit.m},${vit.mm},${vit.f},${vit.fm},${cv}`;
    if (key === last && !outCold && !drunk.length && !poured.length && !claims.length && !used.length && !placed.length && !harms.length) return false;
    // A rise no report has said yet goes at once, not at the pace's next turn: until the server hears it, it counts
    // this player dead and answers none of its swings.
    const wait = roseAt > sentAt || outCold ? 0 : GS_VIT_REPORT_MS - (nowMs - sentAt);
    if (wait > 0) {
      // Held by the pace: a timer sends it, in case no frame or motor update comes first.
      timer ??= timers.setTimeout(() => {
        timer = null;
        pump(now());
      }, wait);
      return false;
    }
    n++;
    const told = drunk.splice(0, drunk.length);
    const bottles = poured.splice(0, poured.length);
    const said = claims.splice(0, GS_VIT_CLAIMS_MAX);
    const items = used.splice(0, used.length);
    const places = placed.splice(0, placed.length);
    if (places.length) Object.assign(vit, { pl: places });
    const harmed = harms.splice(0, GS_PAGE_HARMS_MAX);
    if (harmed.length) Object.assign(vit, { ph: harmed });
    const fainted = outCold ? { x: 1 } : {};
    if (!send({ t: 'vit', n, w, ...vit, cv, ...(told.length ? { u: told } : {}), ...(bottles.length ? { p: bottles } : {}), ...(said.length ? { g: said } : {}), ...(rising ? { rz: 1 } : {}), ...(items.length ? { it: items } : {}), ...fainted })) {
      used.unshift(...items);
      placed.unshift(...places);
      drunk.unshift(...told);
      poured.unshift(...bottles);
      claims.unshift(...said);
      harms.unshift(...harmed);
      return false;
    }
    stopTimer();
    outCold = false;
    last = rising ? '' : key;
    sentAt = nowMs;
    if (claims.length || harms.length) pump(nowMs);
    return true;
  };

  /**
   * Lands a `harm` frame the server counted none of: a foe's spell. While it lands, the hurt it deals names the foe's
   * server id, so the balance log can tell which foe cast it.
   * @param {any} harm @param {() => any} land
   */
  function landOnPage(harm, land) {
    const outer = harmFrameFoe;
    harmFrameFoe = Number.isSafeInteger(harm?.sp) ? frameFoeOf(harm) : null;
    try {
      return land();
    } finally {
      harmFrameFoe = outer;
    }
  }

  return {
    /** What the hello says: this client reports its health. */
    hello: () => ({ vt: 1 }),
    /** The welcome's word: the server counts this player's health, or it does not. Each welcome starts the reports afresh. */
    welcome(counted) {
      on = counted === true;
      n = 0;
      w = 0;
      last = '';
      sentAt = -Infinity;
      fell = false;
      roseAt = -Infinity;
      drunk.length = 0;
      poured.length = 0;
      claims.length = 0;
      used.length = 0;
      placed.length = 0;
      harms.length = 0;
      outCold = false;
      stopTimer();
    },
    /**
     * A `harm` frame, landed by `land` (the foes host's): its word is applied, whether the blow landed or was dropped,
     * and what the door kept off it is claimed on the next report. The door's rolls are the blow's seed's. A frame with
     * no word is a foe's spell the page lands itself: its harm is named in the next report, with the foe's id.
     */
    saw(harm, land = () => {}) {
      if (!on) return land();
      if (!Number.isSafeInteger(harm?.w)) return landOnPage(harm, land);
      openDoorTrace();
      if (Number.isSafeInteger(harm.ev)) setDoorRolls((name) => gsDoorRoll(harm.ev, gsRollCode(name)));
      const [outer, outerFoe] = [landingServed, harmFrameFoe];
      landingServed = true;
      harmFrameFoe = frameFoeOf(harm);
      let landed;
      try {
        landed = land();
      } finally {
        [landingServed, harmFrameFoe] = [outer, outerFoe];
        setDoorRolls(null);
        const trace = closeDoorTrace();
        if (harm.w > w) w = harm.w;
        for (const seen of trace) claims.push(...doorClaims(harm.w, seen));
      }
      return landed;
    },
    /** A `vit` frame: a cut off this player's health, never to below 1, or a death the server called. */
    apply(frame) {
      const down = on ? readGsVitDown(frame) : null;
      if (!down) return false;
      w = Math.max(w, down.w);
      if (down.d) return forcePlayerDeath(entity);
      if (!(entity.health > 0)) return false;
      // the server's count of magicka and fatigue (GS_VITALS=all): what it could not account for comes off, never below none
      if (down.cm > 0) entity.magicka = Math.max(0, (entity.magicka ?? 0) - down.cm);
      if (down.cf > 0) entity.fatigue = Math.max(0, (entity.fatigue ?? 0) - down.cf);
      entity.health = Math.max(1, entity.health - down.c);
      surfacePlayer();
      return true;
    },
    pump,
    /** The socket closed or left the room: nothing is reported. */
    stop() {
      on = false;
      claims.length = 0;
      harms.length = 0;
      stopTimer();
    },
    get on() {
      return on;
    },
  };
}
