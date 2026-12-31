// The page's half of a led foe (game-server/src/ledFoes.js). A foe of one of this page's own pools that the game
// server holds: the page still stands it, steps it and draws it, and the server holds its sheet and its health, rolls
// every melee blow on it and every blow it lands, and says when it is dead. The page asks the server to hold each
// plain foe as it stands (`stand` with `ld`), says where its held foes are (`led`), sends a swing that reached one up
// unrolled (`hit`), asks for a held foe's blow at its player when the blow comes due (`swing`), and lands what comes
// back (`blow`, `harm`, the stream's health). A foe the server does not hold is the page's own, as it always was.
import { GS_LED_MAX, GS_HIT_DMG_MAX, GS_STAND_BOSS_HP_MAX, GS_REV_RANK_MAX, readGsBlow, readGsHarm } from '../net/gsWire.js';
import { createGsTold, toldCause } from './gsToldHost.js';
import { keepServedSwing, sendServedSwing, landServedBlow } from './gsBlowHost.js';
import { servedRoll } from './gsFoesHost.js';
import { staggerAtEmptyDrains } from '../characters/enemy/foeFatigue.js';
import { tallySkill } from '../systems/skills.js';
import { ENEMY_BASICS } from '../characters/enemy/enemyBasics.js';
import { MOBILE_TEAMS } from '../characters/enemy/enemyTargets.js';
import { setLedHost, setDungeonServed, ledPools, LED_NUMBERS, ledNumberOf, ledWatchNumberOf } from '../systems/ledDoor.js';
import { isCellRoom, FOE_LEVEL_MAX } from '../net/wire.js';
import { LED_STAND_M, ledStandOff } from '../net/ledStandLaw.js';
import { createGsBodies } from './gsBodyHost.js';
import { bodyPlaceRow, bodyPlaceTold } from './gsBodyPlace.js';
import { questsFoe } from './foeKill.js';
import { bossTraitMask } from '../systems/bossTraits.js';
import { championIndex } from '../systems/champions.js';
import { setMidScreenText } from '../ui/midScreenText.js';
import { setServedLingering } from '../systems/servedSpell.js';
import { ledGrant } from '../net/standGrant.js';
import { eventAsk, eventKey, eventRetagged, eventTagAwaited } from './gsEventTag.js';
import { eventHoldKept, eventHoldMet } from './gsEventTag.js';
import { isAlly, allyKind, allyMarks } from './gsAllies.js';
import { createGsMauls } from './gsMaulHost.js';
import { createGsFoeCasts } from './gsFoeCasts.js';
import { setServedFoeCasts } from '../systems/servedCasts.js';
import { stoodRevenant, namedRevenant, revenantAsk } from '../systems/revenant/revenantSheet.js';
import { placeInRoom, placeOnPage } from '../net/roomPlace.js';
import { gemHolds } from './gsGemHolds.js';
import { countServedKill, servedTraits } from './gsLedWord.js';

export { LED_NUMBERS, ledNumberOf, ledWatchNumberOf };

/** How often the page says where its held foes stand, in milliseconds: the foes stream's own pace. */
export const LED_REPORT_MS = 200;
/** A foe the server would not hold is asked for again after this long, twice as long each time, to the most. The
 *  server refuses an ask it cannot place yet (no body told, too many asks at once), so one refusal is no last word. */
export const LED_ASK_AGAIN_MS = 2_000;
export const LED_ASK_AGAIN_MOST_MS = 30_000;
/** An ask with no answer this long is taken as refused: the frame or its answer was lost, and the foe is asked for
 *  again after the refusal's wait. No foe stays unasked for good. */
export const LED_ASK_LOST_MS = 5_000;

/**
 * Whether a foe is of a kind the server holds: an encounter's own, a quest's foe or a watchman, plain or standing
 * as an elite or a champion, and a raid's leader, the season's Colossus, a hunter's mark or a staff event's mini
 * boss. The server builds a held foe from its kind and the marks its ask names (`ledMarks`), so one whose sheet a
 * master, a feud, a bout or a zone has changed stays the page's own until the server is told those terms. A foe
 * with boss traits is held, elite or not, but a champion with them: an ask names a champion's trait or the traits.
 */
export function ledKind(f) {
  if (isAlly(f)) return allyKind(f);
  const e = f?.entity;
  if (!f || !e || f.companion != null) return false;
  // a team that is not its kind's own is an ally's (above), or a side a spawner or a quest set, which the ask names
  if (e.team != null && e.team !== kindTeam(f) && !(MOBILE_TEAMS.indexOf(e.team) >= 0)) return false;
  // a revenant is held as it was stood or as it took the name, but beside a leader's mark or a boss's, which no ask
  // names with a revenant's
  if (e.revenant && (!heldRevenantKind(f) || e.raidLeader || e.staffBoss)) return false;
  if (e.bout || e.villainHunter) return false;
  // a leader and a mini boss are elites underneath: one that is no elite is no kind an ask names
  if ((e.raidLeader || e.staffBoss) && e.eliteFoe !== true) return false;
  // a dungeon's stand at a level its page named (a revenant's band, a diver) is named by its level, a plain one alone;
  // a revenant stood there is named by its terms
  if (f.src?.level != null && !stoodRevenant(e) && (e.eliteFoe || e.champion != null)) return false;
  return e.eliteFoe === true || e.champion == null || !(Array.isArray(e.bossTraits) && e.bossTraits.length > 0);
}
/** The team a foe's kind stands on. */
const kindTeam = (f) => ENEMY_BASICS[f.mobileType]?.team ?? 'PlayerEnemy';
/** Whether a foe that carries a revenant's name is one the server holds: stood as that revenant, or named as it stood. */
const heldRevenantKind = (f) => stoodRevenant(f.entity) || namedRevenant(f.entity);
/** The fate a held revenant's page tells the server (net/gsWire.js readGsFate): it rose for a last stand, or knelt. */
const FATE_STAND = 1;
const FATE_KNEEL = 2;
/** A foe's marks as one word, to tell when they change after its ask. */
const markKey = (f) => JSON.stringify(ledMarks(f));
/** Whether my own held foe is no longer the foe the server built: crowned or taken since its ask, or the name
 *  the server's copy was told is not the one it wears, so that copy is let go and its record is not this foe's. */
const outgrown = (f) => f._gsOwn === true && !f.dead && (!ledKind(f) || markKey(f) !== f._gsMarks || (f._gsRevId != null && f.entity?.revenant?.id !== f._gsRevId));
/** Whether the server may be asked to hold this foe now: one of this page's own that stands, of a kind it holds. */
export const ledEligible = (f) => !!f && !isPuppet(f) && !f.dead && ledKind(f);
/** Whether another page stands this foe: a pool's puppet, or a dungeon's puppet of a party member's own foe. */
const isPuppet = (f) => !!f.puppet || f._ownFrom != null;
/** The marks an ask names for a foe (net/gsWire.js readGsStand): an elite and its traits, or a champion's trait,
 *  the level a dungeon's plain stand was stood at, the side a spawner set, and whether it is a quest's. A staff event's mini boss is `sb`; a raid's leader is an elite with `rl`, 2 for
 *  the season's Colossus, and `hm` where it is a hunter's mark. A mini boss's traits and a plain foe's are `bt`.
 *  One of Cyrodiil's Greater Giants names its index, `gg`. */
export function ledMarks(f) {
  if (isAlly(f)) return allyMarks(f);
  const e = f.entity;
  const cp = e.eliteFoe || e.champion == null ? -1 : championIndex(e.champion);
  const leader = e.raidLeader ? { rl: e.colossus ? 2 : 1, ...(f.huntMark != null ? { hm: 1 } : {}) } : {};
  const traits = bossTraitMask(e.bossTraits) > 0 ? { bt: bossTraitMask(e.bossTraits) } : {};
  const kind = e.staffBoss ? { sb: 1, ...traits } : e.eliteFoe ? { z: 1, bt: bossTraitMask(e.bossTraits), ...leader } : cp >= 0 ? { cp } : traits;
  // a dungeon's revenant is stood at its rank's level, which its terms name: never beside them
  const level = f.src?.level != null && !stoodRevenant(e) ? { lv: Math.max(1, Math.min(FOE_LEVEL_MAX, Math.round(f.src.level) || 1)) } : {};
  const side = e.team != null && e.team !== kindTeam(f) ? { sd: MOBILE_TEAMS.indexOf(e.team) } : {};
  const giant = e.wildGiant === true && Number.isInteger(e.zoneGiant) ? { gg: e.zoneGiant } : {};
  return { ...kind, ...level, ...side, ...giant, ...(questsFoe(f) ? { q: 1 } : {}) };
}
/** What an ask says beside a foe's marks, read as it is sent and never compared after: the health a mini boss
 *  stands on here, and the terms a revenant was stood on. The server's word of a boss's health may come back
 *  changed, and a revenant may learn as it stands: neither is a new mark. A foe named at a level of its page's
 *  is asked for at that level, and told its name once held (`named`), since no ask names both. */
const ledTerms = (f) => ({ ...(f.entity.staffBoss ? { hp: Math.max(1, Math.min(GS_STAND_BOSS_HP_MAX, Math.round(f.entity.maxHealth) || 1)) } : {}), ...(ledMarks(f).lv != null ? {} : revenantAsk(f.entity)) });

/** The mode a room's pools step in: a building's room is the interior's, a cell of the open world the exterior's,
 *  a dungeon's the dungeon's. Null for a room no pool's foes are held in. */
const modeOfRoom = (room) =>
  typeof room !== 'string' ? null : room.startsWith('interior:') ? 'interior' : isCellRoom(room) ? 'exterior' : room.startsWith('dungeon:') ? 'dungeon' : null;

/**
 * `modes` is the world's mode machine. `send` puts a frame on the game server's socket and answers whether it went.
 * `selfId` is this player's relay id, which the server's stream names an asker by. `frameOf` answers the room's
 * frame (gsShadowHost.js roomFrame): `at`, its place on the page, or `to`, a point of the page told in it. A pool
 * is its handle (systems/ledDoor.js): `list()`, `numberOf(f)`, `land(f, d)`, `blow(f, harm)`, `sync(f, record)`,
 * `puppetOf(owner, n, dead)`, `wild(f)`. `lootLane` and `entity` give a held foe's body the server's list.
 * @param {any} modes @param {{ send: (frame: object) => boolean, selfId?: () => string|null, frameOf?: () => { at?: number[], to?: (p: number[]) => number[] }|null, now?: () => number, log?: (line: string) => void, bodyTold?: () => boolean, lootLane?: () => any, entity?: any }} io
 */
export function createGsLedHost(modes, { send, selfId = () => null, frameOf = () => null, now = () => performance.now(), log = console.info, bodyTold = () => true, lootLane = () => null, entity = null, body = () => null }) {
  let live = false;
  /** The bodies of the held foes that died by the server's word, mine and my puppets of others': its list on
   *  each, and my takes claimed of it. */
  const bodies = createGsBodies({ send, lane: () => (live && entity ? lootLane() : null), entity, selfId, say: setMidScreenText, now });
  /** Each foe the server refused to hold: how often, and when it is asked for again. @type {WeakMap<object, { tries: number, at: number }>} */
  let waits = new WeakMap();
  let roomMode = null;
  /** My asks by their number, and every held foe this page knows by the server's number: mine, and my puppets of others'. */
  const asked = new Map();
  const held = new Map();
  let reportedAt = -Infinity;
  /** When each ask still unanswered was first seen so, by its number. @type {Map<number, number>} */
  const unanswered = new Map();
  /** The numbers of the asks taken for lost: a late answer to one names a copy no foe here waits on. */
  const lost = new Set();
  /** Which welcome this is: a body the room had nothing for is asked for again only in another. */
  let welcomes = 0;
  /** The room's numbers that are held foes', as its stream first named them (`ld`): a later record names none. */
  const ledIds = new Set();

  /** Whether the server holds foes in the room the player's pools are stepping in. */
  const here = () => live && roomMode != null && modes?.mode === roomMode;
  /** A point of the page in the room's frame, or null while the room has no frame yet. */
  const inRoom = (p) => placeInRoom(frameOf(), p);
  const hold = (f, i, pool, own) => {
    if (f._gs != null && f._gs !== i) held.delete(f._gs);
    // `_encId` is how a verdict names a foe among a room's encounters (gsBlowHost.js): a held foe is one. A dungeon
    // names its own shared encounters by it, so its pool's foes carry the server's number alone (`encId` false).
    f._gs = i;
    if (pool?.encId !== false) f._encId = i;
    f._gsPool = pool;
    f._gsOwn = own;
    held.set(i, f);
    eventHoldMet(f);
  };
  const letGo = (f) => {
    if (f._gs != null && held.get(f._gs) === f) held.delete(f._gs);
    if (f._gsAsk != null && asked.get(f._gsAsk) === f) asked.delete(f._gsAsk);
    if (f._gsPool?.encId !== false) f._encId = null;
    f._gs = f._gsAsk = f._gsPool = null;
    f._gsOwn = f._gsDead = false;
    f._gsDown = f._gsRevId = null;
    // held again, it takes the health the server holds whole: a copy weaker than the server's would fall first,
    // while the server's foe stood, and leave a body with no list
    f._gsHealth = false;
  };
  /** Whether `f` is a revenant of mine the server holds as one: its ask or its `named` word told the name it wears. */
  const myRevenant = (f) => f?._gsOwn === true && held.get(f._gs) === f && f._gsRevId != null && f._gsRevId === f.entity?.revenant?.id;
  /** How much of the server's blow `d` lands on `f` here: all of it, but for my revenant's last health, which the
   *  server's word of its fall takes. The server alone says when it has none. */
  const lands = (f, d) => (myRevenant(f) ? Math.min(d, Math.max(0, f.entity.health - 1)) : d);
  /**
   * The server holds my revenant down (`dn`, with `sn` its last stands so far). The page plays what comes next
   * through its pool's own door, once for each fall, and tells the server a last stand or a kneel; any other end
   * takes the foe away, which the report says (`gone`). `dn` 2 is my own whole kill, which passes the stand.
   * A page that rose where the server never heard it says so again, with no second fall. Answers whether the
   * record was a fall's: such a record gives the foe no health and no death.
   */
  const fallen = (f, r) => {
    if (!r.dn || !myRevenant(f) || !Number.isInteger(r.sn)) return false;
    if (f.dead || f._gsDown === r.sn) return true;
    if ((f._stands | 0) <= r.sn) f._gsPool.land(f, Math.max(1, f.entity.health), { fromPlayer: r.dn === 2, bypassShield: true, whole: r.dn === 2 });
    const k = (f._stands | 0) > r.sn ? FATE_STAND : f.yielded ? FATE_KNEEL : 0;
    const rank = Math.max(1, Math.min(GS_REV_RANK_MAX, f.entity.revenant.rank | 0));
    // a word that did not go is said again at the next record
    if (!k || send({ t: 'fate', i: f._gs, k, ...(k === FATE_STAND ? { rk: rank } : {}) })) f._gsDown = r.sn;
    return true;
  };

  /** What a pool calls (scenes/exteriorFoes.js, scenes/cityGuards.js). */
  const door = {
    /** Whether the server holds this foe: its blows, and the blows on it, are the server's to roll. */
    held: (f) => live && f?._gs != null && held.get(f._gs) === f,
    /** The held foe whose brain is `ai`, or null: its first meeting with the player is the server's roll (systems/tongueDoor.js). */
    ofAi(ai) {
      if (!live || !ai) return null;
      for (const f of held.values()) if (f.ai === ai && !f.dead) return f;
      return null;
    },
    /** Whether a world event's foe of mine is kept from dying here until the server holds it (gsEventTag.js). */
    eventKept: (f) => eventHoldKept(f, here() && ledEligible(f) && !door.held(f) && !waits.has(f), now()),
    /** An own foe of `pool` just stood: the server is asked to hold it. Answers whether it was asked. */
    stand(f, pool) {
      // a world event's foe is tagged just after it stands: its ask waits for the next report, and carries the tag
      if (eventTagAwaited(f)) return false;
      // a marked foe whose grant is still owed waits for it (grantOwed.js): an ask with none would be refused
      if (f._grantDue && !f._grant) return false;
      // the server places a foe by its asker's body, so no foe is asked for before the body was told
      const p = here() && pool && ledEligible(f) && f._gsAsk == null && bodyTold() && now() >= (waits.get(f)?.at ?? 0) ? inRoom(f.ai.feet) : null;
      if (!p) return false;
      // the server stands a foe near its asker's body alone: one a map square off waits, and is asked for as the
      // player nears, with no refusal's wait in between
      const me = body();
      if (me && ledStandOff(inRoom(me) ?? p, { p }).off > LED_STAND_M) return false;
      const n = pool.numberOf(f);
      if (asked.has(n)) return false;
      const frame = { t: 'stand', ...ledGrant(f), n, m: f.mobileType, p, y: f.ai.yaw ?? 0, g: f.gender === 'female' ? 1 : 0, ...(f.ai.isHostile === false ? { pc: 1 } : {}), ld: 1, ...ledMarks(f), ...ledTerms(f), ...(pool.wild?.(f) && !isAlly(f) ? { wl: 1 } : {}) };
      Object.assign(frame, eventAsk(f));
      if (!send(frame)) return false;
      f._gsEvent = eventKey(f);
      f._gsMarks = markKey(f);
      f._gsRevId = frame.rv?.id ?? null;
      f._gsAsk = n;
      f._gsPool = pool;
      asked.set(n, f);
      return true;
    },
    /** My swing reached a held foe and rolled nothing (combat/playerWeapon.js resolveHit's `served`): the swing is
     *  kept for its verdict, and the blow goes up for the server to roll. */
    struck(f, weapon, foes, forward, hitEffects, hurt, ecvT) {
      if (!door.held(f)) return false;
      keepServedSwing(f, weapon, foes, forward, hitEffects, hurt, ecvT);
      return sendServedSwing({ t: 'hit', i: f._gs, xs: 1, kind: 'melee', dmg: 0 }, send);
    },
    /** Damage this page resolved on a foe that is no blow of the server's roll (a fall, a foe's spell, a companion's
     *  swing): on a held foe it goes up as gsToldHost.js says, and its copy takes none of it, since the server's
     *  records carry its health. `how` is the damage door's word of the blow (`fromPlayer`, `peer`, `round`).
     *  Answers whether the foe is held: then the pool lands nothing of it. */
    told(f, kind, damage, striker = null, how = null) {
      const cause = how?.cause ?? toldCause(f);
      if (!door.held(f)) return false;
      // a held foe's own blow on it is the server's roll (scenes/gsMaulHost.js): the page tells no number for it
      if (mauls.rolled(f, striker)) return true;
      const dmg = Math.max(0, Math.min(GS_HIT_DMG_MAX, Math.round(Number(damage) || 0)));
      if (dmg > 0) tells.tell(f, kind, dmg, striker, how, cause);
      return true;
    },
    /** My swing reached a held foe in a dungeon, which keeps the swing itself (gsBlowHost.js servedSwings): the
     *  blow goes up for the server to roll. */
    sent: (f) => door.held(f) && sendServedSwing({ t: 'hit', i: f._gs, xs: 1, kind: 'melee', dmg: 0 }, send),
    /** My own held foe died by the server's word: its body's list is the server's (gsBodyHost.js). */
    fell: (f) => door.held(f) && f._gsOwn === true && bodies.fell(f),
    /** The doors of a body the server's list is on or waited for, my own foe's or my puppet's, or null. */
    body: (f) => bodies.of(f),
    /** A held foe's blow at my player came due: the server is asked to roll it. Answers whether it was asked. */
    swing: (f) => door.held(f) && send({ t: 'swing', i: f._gs }),
    /** My held foe's blow at another held foe came due, or its shaft met one: the server's to roll (gsMaulHost.js). */
    maul(f, target, hitEffects = null, shaft = null) {
      if (mauls.ask(f, target, hitEffects, shaft)) return true;
      // my companion's swing or shaft is asked of the server as it comes due: the pool's own roll is only shown
      foeCasts.companion(f, target, !!shaft);
      return false;
    },
    /**
     * The rules of a blow the server rolled at my player, in the shape a pool's own blow reads them: it connects
     * unless the server found it out of reach, its roll is the server's with its riders, and its weight is already
     * on it. `roll` is that roll by its own name: no call of the formula. Its dodge is tallied as a dungeon's served
     * blow tallies it: the home saves the server's count of a skill only while it holds every slot, and the tally
     * then leaves the use to the server (skills.js tallySkill).
     */
    rulesOf: (harm) => ({
      blowConnects: () => !harm.far,
      calculateAttackDamage: servedRoll(harm).calculateAttackDamage,
      roll: servedRoll(harm).calculateAttackDamage,
      partyHit: (dmg) => dmg,
      blowScaled: (_ai, dmg) => dmg,
      tallySkill,
    }),
  };

  /** One held foe's blows at another: asked of the server, and played by its verdict. */
  const mauls = createGsMauls({ send, held: door.held, heldBy: (i) => held.get(i) ?? null, now });
  /** What goes up for damage this page resolved on a held foe. */
  const tells = createGsTold({ send, inRoom, asked: (c, f) => foeCasts.asked(c, f) });
  /** The first answer `ask` gets of the pools stepping where the player is, or null. */
  const fromPools = (ask) => {
    for (const pool of pools()) {
      const answer = ask(pool) ?? null;
      if (answer != null) return answer;
    }
    return null;
  };
  /** What goes up for a spell or a companion's blow between foes where the server's is one: never a number. */
  const foeCasts = createGsFoeCasts({
    send,
    held: door.held,
    inRoom,
    now,
    serverFoe: (f) => fromPools((pool) => pool.serverFoe?.(f)),
    numberOf: (companion) => fromPools((pool) => pool.companionNumber?.(companion)),
  });

  /** The pools stepping where the player is, while the server holds foes there. A pool notes its step on the
   *  page's own clock (systems/ledDoor.js), so that clock is the one asked: never this host's, which a test sets. */
  const pools = () => (here() ? ledPools() : []);
  /** Every plain foe a pool stands that the server does not hold yet is asked for: as the pool first steps here,
   *  once the body was told, and again after a refusal's wait. */
  const askAll = (pool) => {
    for (const f of pool.list()) {
      if (isPuppet(f) || f._gs != null) continue;
      if (!f.dead) door.stand(f, pool);
      else if (f._gsCarry && f.corpse && !f.corpseDestroyed && f._gsCarryNo !== welcomes) carry(f, pool);
    }
  };
  /**
   * A body of mine the server's list was on in the room I left. The server carries it with my character
   * (game-server/src/ledCarry.js), so it is asked for here once, by the number its foe was asked with (`cy`): an
   * ask that stands nothing new. The ask is noted before it is sent, so an answer that comes at once finds it.
   * Answers whether it was asked.
   */
  const carry = (f, pool) => {
    const at = here() && pool && f._gsAsk == null && bodyTold() ? inRoom(f.corpseMarker?.pos ?? f.ai.feet) : null;
    const n = at ? pool.numberOf(f) : null;
    if (n == null || asked.has(n)) return false;
    f._gsAsk = n;
    f._gsPool = pool;
    asked.set(n, f);
    if (send({ t: 'stand', n, m: f.mobileType, p: at, ld: 1, cy: 1 })) return true;
    // the frame never left: the body is asked for again at the next report
    asked.delete(n);
    f._gsAsk = null;
    return false;
  };
  /** A foe the server would not hold stays the page's own, and is asked for again after a wait that doubles. */
  const refused = (f) => {
    const tries = (waits.get(f)?.tries ?? 0) + 1;
    waits.set(f, { tries, at: now() + Math.min(LED_ASK_AGAIN_MOST_MS, LED_ASK_AGAIN_MS * 2 ** (tries - 1)) });
  };
  /** The asks no answer came to in LED_ASK_LOST_MS are let go: a foe's as a refusal, a body's to be asked again. */
  const dropLost = (nowMs) => {
    for (const n of [...unanswered.keys()]) if (!asked.has(n)) unanswered.delete(n);
    for (const [n, f] of [...asked]) {
      // an ask that was answered waits no more
      if (f._gs != null) {
        unanswered.delete(n);
        continue;
      }
      if (!unanswered.has(n)) unanswered.set(n, nowMs);
      if (nowMs - unanswered.get(n) < LED_ASK_LOST_MS) continue;
      unanswered.delete(n);
      asked.delete(n);
      lost.add(n);
      f._gsAsk = null;
      if (!f.dead) refused(f);
    }
  };
  const forget = () => {
    bodies.stop();
    // a body that may yet get up is asked for in the room the player stands in next, as a searched one is (carry)
    for (const f of held.values()) if (f._gsOwn && f.corpsePrefab?.down) f._gsCarry = true;
    mauls.forget();
    unanswered.clear();
    lost.clear();
    for (const f of [...held.values(), ...asked.values()]) letGo(f);
    held.clear();
    asked.clear();
    ledIds.clear();
    waits = new WeakMap();
  };

  return {
    door,
    /** The welcome's word for `room`: the server holds foes in it, or it does not. A new welcome is a new room on
     *  the server, so every foe is the page's own until it is asked for again. */
    welcome(on, room = null) {
      forget();
      welcomes++;
      roomMode = modeOfRoom(room);
      live = on === true && roomMode != null;
      setDungeonServed(live && roomMode === 'dungeon');
      setLedHost(live ? { doorOf: () => (here() ? door : null) } : null);
      setServedFoeCasts(live ? foeCasts : null);
      if (live) log('[gs] the server holds this room\'s plain foes');
    },
    /** The server's answer to an ask: the foe's number among the room's encounters, or none (the foe stays the page's). */
    stood(frame) {
      const f = asked.get(frame?.n);
      // an answer to an ask this page took for lost: the server lets that copy go, or it would stand unled. An
      // answer to a number this page never asked with is another asker's on the same socket, and is left alone
      if (!f && lost.delete(frame?.n) && Number.isInteger(frame?.i) && frame.i > 0 && !held.has(frame.i)) send({ t: 'gone', i: frame.i });
      if (!f) return false;
      if (Number.isInteger(frame.i) && frame.i > 0) {
        hold(f, frame.i, f._gsPool, true);
        // a body the server carried here lies dead by the server's word: its list is laid on it again
        if (f.dead) f._gsDead = true;
        waits.delete(f);
        return true;
      }
      asked.delete(frame.n);
      f._gsAsk = null;
      // this room has no body for it: it stays set aside, and is asked for again in the next room
      if (f.dead) {
        f._gsCarryNo = welcomes;
        // over a cell's edge its body lies in the cell behind: it says so when pressed
        if (roomMode === 'exterior') bodies.away(f);
        return true;
      }
      // refused: the foe stays the page's own, and is asked for again after a wait that doubles
      refused(f);
      return true;
    },
    /**
     * The server's foes frame. An asked foe's record names its asker and its ask's number (`ao`, `an`): mine is held
     * by it, and another's is my puppet of it. Each held foe then takes the health the server holds and a death it
     * called.
     */
    foes(data) {
      if (!here() || !Array.isArray(data?.x)) return false;
      const me = selfId();
      for (const r of data.x) {
        if (r?.ld === 1) ledIds.add(r.i);
        if (r?.ld === 1 && Number.isInteger(r.an) && typeof r.ao === 'string' && r.ao) {
          const mine = r.ao === me;
          let f = mine ? (asked.get(r.an) ?? null) : null;
          let pool = f?._gsPool ?? null;
          if (!mine) {
            for (const p of pools()) {
              f = p.puppetOf?.(r.ao, r.an, r.d === 1) ?? null;
              pool = f ? p : null;
              if (f) break;
            }
          }
          if (f && pool && f._gs !== r.i) hold(f, r.i, pool, mine);
        }
        const f = held.get(r?.i);
        // a copy my foe has outgrown is on its way out: its health and its death are not this foe's
        if (!f || outgrown(f)) continue;
        // my revenant held down gives no health and no death: its page plays its fall
        if (fallen(f, r)) continue;
        // a death the server called names the seat whose blow it was: mine, another player's, or nobody's
        const slew = r.d === 1 && typeof r.v === 'string' && r.v !== '';
        // my own foe shows the server's wrath and ward before the death lands on it
        if (!isPuppet(f) && !f.dead) servedTraits(f, r);
        // a spell my foe cast on itself was landed on the server's copy: its health is taken a while, a rise too
        if (f._gsHealed > now() && !isPuppet(f) && !f.dead && Number.isFinite(r.h) && r.d !== 1) f.entity.health = Math.min(r.h, f.entity.maxHealth);
        f._gsPool?.sync(f, r, slew && r.v !== me, slew && r.v === me);
        // my blow felled another page's foe: that page counts no kill of mine, so it is counted here
        if (slew && r.v === me && isPuppet(f)) countServedKill(f, entity);
        // what the server holds on my own held foe (`fx`): its brain here is held as the list says, and freed by it
        if (!f.puppet && !f.dead && f.entity) setServedLingering(f.entity, Array.isArray(r.fx) ? r.fx : []);
        // each drain the server says left my own held foe with no fatigue (`xd`) can stagger its brain here
        if (!f.puppet && !f.dead) staggerAtEmptyDrains(f, r.xd, r.i);
        gemHolds(f, r, isPuppet(f) ? null : (place) => placeOnPage(frameOf(), place, body() ?? f.ai.feet));
        if (r.d === 1) f._gsDead = true;
        // a spell burnt its body on the server, so it never gets up (`bu`)
        if (r.bu === 1) f.corpsePrefab?.burnt?.();
        // a foe that fell on this page alone, where the server's copy stands: its body is no roll of the server's
        if (f.dead && r.d !== 1) bodies.lives(f);
      }
      return true;
    },
    /**
     * A `foes` frame without its held foes' records, for the dungeon (scenes/gsFoesHost.js): the dungeon stands a
     * puppet for every encounter the server names, and a held foe already stands here as its page's own or as a
     * party member's.
     */
    rest(data) {
      if (!here() || !ledIds.size || !Array.isArray(data?.x)) return data;
      const x = data.x.filter((r) => !ledIds.has(r?.i));
      return x.length === data.x.length ? data : { ...data, x };
    },
    /** One `blow` frame: the server's verdict on my swing at a held foe, played as its hit or its miss, and its
     *  damage landed on my own foe. */
    blow(frame) {
      const blow = readGsBlow(frame);
      const f = blow?.xs && here() ? held.get(blow.i) : null;
      if (!f?._gsPool) return false;
      const played = landServedBlow(blow, f._gsPool.list());
      // a verdict that names no swing, shaft or cast answers a number this page told: the record brings its health
      const told = blow.q == null && blow.sh == null && blow.sp == null && blow.zh == null;
      if (!told && lands(f, blow.d) > 0 && f._gsOwn && !f.dead) f._gsPool.land(f, lands(f, blow.d));
      return played || told || blow.d > 0;
    },
    /** One `maul` frame: the server's verdict on my held foe's blow at another held foe, played here. */
    maul: (frame) => here() && mauls.verdict(frame),
    /** The foe of this page that the server holds by number `i`, or null. */
    heldBy: (i) => held.get(i) ?? null,
    /** One `loot` frame as the wire read it: the words and verdicts of my held foes' bodies. */
    loot(read) {
      if (here()) bodies.loot(read);
    },
    /** One `harm` frame: a held foe's melee blow at my player, rolled by the server, landed once. */
    harm(frame) {
      const harm = readGsHarm(frame);
      const f = harm?.xs && here() ? held.get(harm.i) : null;
      if (!f?._gsPool || f.dead || harm.sp != null || harm.bk != null || harm.arrow) return false;
      f._gsPool.blow(f, harm);
      return true;
    },
    /**
     * Each frame of the page: each LED_REPORT_MS every stepping pool's foes the server does not hold yet are asked
     * for, and the server is told where my held foes stand, where their bodies lie, and which ones this page took
     * down. Answers how many it reported.
     */
    pump(nowMs = now()) {
      if (!here() || !frameOf()) return 0;
      if (nowMs - reportedAt < LED_REPORT_MS) return 0;
      reportedAt = nowMs;
      dropLost(nowMs);
      for (const pool of pools()) askAll(pool);
      bodies.pump(nowMs);
      const rows = [];
      /** My bodies' rows in this report, each with its foe, kept as told once its frame goes. */
      const bodyRows = new Map();
      for (const [i, f] of [...held]) {
        // tagged for a world event since its ask: the server's copy would tell its kill to no ledger
        if (eventRetagged(f)) {
          send({ t: 'gone', i });
          letGo(f);
          continue;
        }
        // a puppet that lies dead by the server's word: its body takes the server's list, as my own foe's did
        if (f.dead && f.corpse && f._gsDead && f._gsBody == null) bodies.fell(f);
        // a body that carries the server's list stays the server's while it lies in its pool: its box goes with
        // it. A dead puppet waits for the server's word of its death, which may come after its owner's. A body that may
        // yet get up is the server's to burn while it lies.
        const gone = !f._gsPool?.list().includes(f) || (f.dead && !bodies.holds(f) && !f.corpsePrefab?.down && (f._gsOwn || f._gsBody === false));
        if (gone) {
          // my own foe fell or was taken down here: the server forgets it; a puppet's is its owner's to say
          if (f._gsOwn) send({ t: 'gone', i });
          bodies.forget(f);
          letGo(f);
        } else if (outgrown(f)) {
          // promoted after its ask (a raid's leader, a bout's fighter, a named beast): the server's copy is not
          // this foe any more. It is let go, and asked for again where its kind is one the server holds.
          send({ t: 'gone', i });
          letGo(f);
          // the copy the server builds of what it is now is taken whole, its health with it
          f._gsHealth = false;
        } else if (f._gsOwn && !f.dead) {
          // my held foe took a revenant's name as it stood: the server's copy takes it too, and goes down as it does
          if (f._gsRevId == null && namedRevenant(f.entity) && send({ t: 'named', i, ...revenantAsk(f.entity) })) f._gsRevId = f.entity.revenant.id;
          rows.push([i, ...inRoom(f.ai.feet), f.ai.yaw ?? 0]);
        } else if (f._gsOwn) {
          // my held foe's body: where I laid it, which the server takes its reach and sight from
          const row = bodyPlaceRow(i, f, inRoom);
          if (row) {
            rows.push(row);
            bodyRows.set(row, f);
          }
        }
      }
      for (let k = 0; k < rows.length; k += GS_LED_MAX) {
        const chunk = rows.slice(k, k + GS_LED_MAX);
        if (!send({ t: 'led', f: chunk })) continue;
        for (const row of chunk) if (bodyRows.has(row)) bodyPlaceTold(bodyRows.get(row), row);
      }
      return rows.length;
    },
    /** The socket closed or left the room: every foe is the page's own again. */
    stop() {
      live = false;
      roomMode = null;
      forget();
      setLedHost(null);
      setServedFoeCasts(null);
      setDungeonServed(false);
    },
    get live() {
      return live;
    },
  };
}
