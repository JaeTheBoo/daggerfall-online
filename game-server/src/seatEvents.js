// What the game server sees a seat's character do, for its home (server/src/characterHome.js, through homeFeed.js):
// the skill uses it counts as the page counts them (hostCombat.js, hostMagic.js, worldTick.js), each weighed by the
// page's rule (skills.js skillUseGain) and sent with the value and mastery it was weighed at, and each kill and death.
// Uses go at most once a USES_SEND_MS. A seat counts on its record and in the fight; uses before its record stands
// wait for it. A swing earns one credit a SWING_FLOOR_S across its foes, a jump one a JUMP_FLOOR_S of replay. A seat
// with no realm character, or a server with no home feed, counts nothing. These counts stand on served rooms only: the
// relay's GAME_SERVER_FOES must send this server's dungeons to it (server/src/gsDungeons.js).
import { SKILLS, skillUseGain } from '../../src/systems/skills.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { EFFECT_COST_TABLE, castSchool } from '../../src/systems/spellcost.js';
import { attackSkillOf } from '../../src/scenes/hostCombat.js';
import { OWN_USES_MAX } from '../../src/net/realm/ownedFields.js';
import { challengeTier } from '../../src/systems/skillSoftcap.js';
import { copyChallengeLevel, termsOf } from './seatChallenge.js';
import { backstabCounts, paceJump, JUMP_CREDIT_BANK } from '../../src/systems/skillUses.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { isMasteredSkill } from '../../src/systems/masterSkills.js';
import { SWING_CREDIT_BANK, takeSwingCredit } from '../../src/net/refereeUses.js';
import { swingFloorOf } from './seatHands.js';
import { foeStrikers } from '../../src/systems/party/partyScale.js';
import { eventKillFieldsOk, EVENT_STRIKERS_MAX, EVENT_HEALTH_MAX } from '../../src/net/eventKillLaw.js';
import { exerted } from './poolDue.js';
import { tributeOnKill } from './seatTribute.js';
import { noteSkillUse } from './balanceLog.js';
import { RENOWN_PARTY_COUNT_MAX } from '../../src/net/renown.js';
import { strikesFromSmoke } from '../../src/systems/specialGems/zones.js';
import { killShareSaid } from '../../src/net/realm/killRenown.js';
import { packPayOf } from '../../src/systems/packGrowth.js';

/** The least time between two use events of one seat. */
export const USES_SEND_MS = 1000;
/** A run counts a use each quarter second (PlayerEntity.cs:309-320). */
const RUN_USE_S = 0.25;

/**
 * What the page's tally rule reads of a seat: its sheet's skills and masteries, online, the mentor and pupil levels
 * the room's other seats give it, and the tally's own carries (the fractions, the spam counter, the last challenge,
 * the ground covered). The carries and the mentor's levels stay off the sheet, which the seat's blows are rolled on.
 */
export class SeatTally {
  constructor(/** @type {any} */ seat) {
    this.seat = seat;
    this._online = true;
    /** @type {any} */
    this._pupil = null;
    /** @type {any} */
    this._mentor = null;
    /** @type {any} */
    this._odometer = null;
  }
  get skills() {
    return this.seat?.sheet?.skills;
  }
  get masteredSkills() {
    return this.seat?.sheet?.masteredSkills;
  }
  get career() {
    return this.seat?.sheet?.career;
  }
  get level() {
    return this.seat?.level ?? this.seat?.sheet?.level ?? 1;
  }
  get stats() {
    return this.seat?.sheet?.stats;
  }
  get maxHealth() {
    return this.seat?.sheet?.maxHealth;
  }
  get rawMaxHealth() {
    return this.seat?.sheet?.rawMaxHealth;
  }
  get evenHp() {
    return this.seat?.sheet?.evenHp;
  }
}

/** The characters whose carries a room table keeps; past it the one seated least lately is let go. */
export const CARRIES_MAX = 4096;

/** The key a character's carries are kept under: its account and its realm character. */
export const carryKeyOf = (/** @type {string | null | undefined} */ account, /** @type {string} */ ci) => `${account ?? ''}\n${ci}`;

/** A character's first carries: full buckets and nothing left over. */
const freshCarry = (/** @type {any} */ seat) => ({ tally: new SeatTally(seat), runS: 0, swimMin: 0, stealthMin: null, swing: { n: SWING_CREDIT_BANK, at: 0 }, swungAt: null, jump: { n: JUMP_CREDIT_BANK }, foes: null, wards: null });

/**
 * A character's carries: its tally (the fractions, the spam counter, the last challenge), the run's and the swim's
 * remainders, the Stealth minute and the swing and jump buckets. A room table keeps one set a character (`store`), so
 * a seat that joins again goes on where its last seat left off, as the page's own entity does.
 */
function carriesOf(/** @type {any} */ seat, /** @type {Map<string, any> | null} */ store) {
  const key = carryKeyOf(seat.account, seat.ci);
  let c = store?.get(key);
  if (c) store?.delete(key);
  else {
    c = freshCarry(seat);
    if (store && store.size >= CARRIES_MAX) store.delete(store.keys().next().value);
  }
  store?.set(key, c);
  c.tally.seat = seat;
  c.tally._pupil = c.tally._mentor = c.tally._odometer = null;
  return c;
}

/** A time of the carries moved by `by` ms; one not set stays not set. */
const moved = (/** @type {any} */ at, /** @type {number} */ by) => (Number.isFinite(at) ? at + by : at);

/** The spam counters, each time on them moved by `by` ms. */
const spamMoved = (/** @type {any} */ spam, /** @type {number} */ by) => (spam ? Object.fromEntries(Object.entries(spam).map(([k, s]) => [k, s && typeof s === 'object' ? { ...s, at: moved(s.at, by) } : s])) : undefined);

/**
 * A character's carries as plain data for another thread. Each time on them is read on this thread's clock, so it
 * goes out on the wall clock, `origin` this thread's performance.timeOrigin. The seat stays behind, and so do the
 * ground marks, which rest on the seat's own odometer.
 */
export function carryOut(/** @type {any} */ c, origin = performance.timeOrigin) {
  const t = c.tally;
  const ch = t._skillChallenge;
  return {
    runS: c.runS,
    swimMin: c.swimMin,
    stealthMin: c.stealthMin,
    swing: { n: c.swing.n, at: moved(c.swing.at, origin) },
    swungAt: moved(c.swungAt, origin),
    jump: { n: c.jump.n },
    // its led foes and their bodies (ledCarry.js): plain data already, timed on the wall clock
    foes: c.foes?.length ? c.foes : undefined,
    // the wards the server judged on it (seatMagic.js park): plain data, timed on the wall clock
    wards: c.wards?.length ? c.wards : undefined,
    // where it stood in its last rooms (placeCause.js): plain data already
    stood: c.stood ?? undefined,
    // and the buffs it took (seatBuffs.js), the same way
    buffs: c.buffs?.length ? c.buffs : undefined,
    // its count, what a foe's spell left on it and its timed guards (vitalsCarry.js): plain data on the wall clock
    vit: c.vit ?? undefined,
    holds: c.holds?.length ? c.holds : undefined,
    timed: c.timed ?? undefined,
    trip: c.trip ?? undefined,
    // the journey its page named (seatTrip.js): its line, in the world's metres, and its near-enemies pace
    walk: c.walk ? { line: c.walk.line, f: c.walk.f } : undefined,
    // the gifts kept for its next join and the ones it took (giftCarry.js): plain data already
    gifts: c.gifts?.length ? c.gifts : undefined,
    giftsTaken: c.giftsTaken?.length ? c.giftsTaken : undefined,
    // the largest groups it met its dungeons with, by dungeon and day (groupStand.js): plain data already
    groups: c.groups ?? undefined,
    // what is left of its allowances (allowances.js): plain data on the wall clock
    allowances: c.allowances ?? undefined,
    tally: { skillUseFrac: t.skillUseFrac ? [...t.skillUseFrac] : undefined, _pupilFrac: t._pupilFrac ? [...t._pupilFrac] : undefined, _skillChallenge: ch ? { tier: ch.tier, at: moved(ch.at, origin) } : undefined, _skillSpam: spamMoved(t._skillSpam, origin) },
  };
}

/** The carries `carryOut` gave, on this thread's clock (`origin` its performance.timeOrigin), held by no seat yet. */
export function carryIn(/** @type {any} */ d, origin = performance.timeOrigin) {
  const c = freshCarry(null);
  c.runS = Number(d.runS) || 0;
  c.swimMin = Number(d.swimMin) || 0;
  c.stealthMin = d.stealthMin ?? null;
  c.swing = { n: Number(d.swing?.n) || 0, at: moved(d.swing?.at, -origin) ?? 0 };
  c.swungAt = moved(d.swungAt, -origin) ?? null;
  c.jump = { n: Number(d.jump?.n) || 0 };
  c.foes = Array.isArray(d.foes) ? d.foes : null;
  c.wards = Array.isArray(d.wards) ? d.wards : null;
  if (d.stood && typeof d.stood === 'object' && !Array.isArray(d.stood)) c.stood = d.stood;
  c.buffs = Array.isArray(d.buffs) ? d.buffs : null;
  c.vit = d.vit && typeof d.vit === 'object' ? d.vit : null;
  c.holds = Array.isArray(d.holds) ? d.holds : null;
  c.timed = d.timed && typeof d.timed === 'object' ? d.timed : null;
  c.trip = d.trip && typeof d.trip === 'object' ? d.trip : null;
  c.walk = Array.isArray(d.walk?.line) && Number.isInteger(d.walk?.f) ? { line: d.walk.line, f: d.walk.f } : null;
  c.gifts = Array.isArray(d.gifts) ? d.gifts : null;
  c.giftsTaken = Array.isArray(d.giftsTaken) ? d.giftsTaken : null;
  if (d.groups && typeof d.groups === 'object' && !Array.isArray(d.groups)) c.groups = d.groups;
  if (d.allowances && typeof d.allowances === 'object' && !Array.isArray(d.allowances)) c.allowances = d.allowances;
  const t = d.tally ?? {};
  if (t.skillUseFrac) c.tally.skillUseFrac = [...t.skillUseFrac];
  if (t._pupilFrac) c.tally._pupilFrac = [...t._pupilFrac];
  if (t._skillChallenge) c.tally._skillChallenge = { tier: t._skillChallenge.tier, at: moved(t._skillChallenge.at, -origin) };
  if (t._skillSpam) c.tally._skillSpam = spamMoved(t._skillSpam, -origin);
  return c;
}

/**
 * A room worker seats a character's carries come with its join from the main thread, which keeps them between seats
 * (pool.js). Null starts it afresh. Answers the key they are kept under.
 * @param {Map<string, any>} store @param {{ s?: string, ci?: string }} who @param {any} data
 */
export function carryJoin(store, who, data, origin = performance.timeOrigin) {
  const key = carryKeyOf(who.s, /** @type {string} */ (who.ci));
  if (data) store.set(key, carryIn(data, origin));
  else store.delete(key);
  return key;
}

/** The carries a seat that left hands back to the main thread, or null; its worker keeps none of them. */
export function carryLeave(/** @type {Map<string, any>} */ store, /** @type {string} */ key, /** @type {any} */ seat, origin = performance.timeOrigin) {
  const c = seat?.events?.carry;
  if (!c) return null;
  if (store.get(key) === c) store.delete(key);
  return carryOut(c, origin);
}

/**
 * Opens the seat's count when its room table sends events (`onEvent`) and the seat plays a realm character, on the
 * character's carries in the table's `store`.
 * @param {any} seat @param {((ev: object) => void) | null} onEvent @param {Map<string, any> | null} [store]
 */
export function openSeatEvents(seat, onEvent, store = null) {
  const carry = onEvent && seat.ci ? carriesOf(seat, store) : null;
  seat.events = carry ? { onEvent, uses: new Map(), at: new Map(), sw: 0, sentMs: -Infinity, carry, tally: carry.tally, held: new Map(), joined: false, out: null, declined: new Set(), reading: false } : null;
}

/** The seat earns no credit for `why`: said once a seat, and never refused. */
export function decline(/** @type {any} */ seat, /** @type {string} */ why) {
  const e = seat?.events;
  if (!e || e.declined.has(why)) return;
  e.declined.add(why);
  seat.log?.(`uses: ${seat.name ?? '?'} in ${seat.roomKey ?? '?'} earned no credit for ${why}`);
}

/** Whether the seat's uses count now: it stands on its record, and the fight holds it (seatVitals.js out). */
function counting(/** @type {any} */ seat, /** @type {any} */ e) {
  if (seat.sheetFrom !== 'record') return false;
  if (!e.out?.()) return true;
  decline(seat, 'uses out of the fight');
  return false;
}

/** Holds `n` uses of a seat whose record does not stand yet: a refused read stands it on the stock sheet. */
function hold(/** @type {any} */ e, /** @type {number} */ skill, /** @type {number} */ n, /** @type {boolean} */ movement) {
  const h = e.held.get(skill);
  if (h) h.n = Math.min(OWN_USES_MAX, h.n + n);
  else e.held.set(skill, { n: Math.min(OWN_USES_MAX, n), movement });
}

/** The value and mastery the seat's skill `skill` is weighed at. */
const weighedAt = (/** @type {any} */ e, /** @type {number} */ skill) => [Math.max(0, Math.trunc(Number(e.tally.skills?.[skill]) || 0)), isMasteredSkill(e.tally, skill) ? 1 : 0];

/**
 * `n` uses of skill `skill` by the seat, weighed as the page weighs them: a pupil's factor below 100, and past 100
 * the foe's challenge and the spam counter, or the ground covered for a `movement` use. `nowMs` is the server's clock.
 * Answers the whole uses it counted now.
 */
export function tallyUse(/** @type {any} */ seat, /** @type {number} */ skill, n = 1, movement = false, nowMs = performance.now()) {
  const e = seat?.events;
  if (!e || !(n > 0)) return 0;
  if ((seat.sheetFrom !== 'record' || e.reading) && !seat.left) {
    hold(e, skill, n, movement);
    return 0;
  }
  if (!counting(seat, e)) return 0;
  // A use gathered at another value or mastery goes first, so each event says what its uses were weighed at.
  const at = weighedAt(e, skill);
  const was = e.at.get(skill);
  if (was && (was[0] !== at[0] || was[1] !== at[1])) sendUses(seat, nowMs, true);
  const whole = skillUseGain(e.tally, skill, n, movement, nowMs);
  if (!(whole > 0)) return 0;
  e.uses.set(skill, (e.uses.get(skill) ?? 0) + whole);
  e.at.set(skill, at);
  noteSkillUse(seat, skill, whole);
  return whole;
}

/** The copy a note's tier is read off, one for every note. */
const COPY = { challengeLevel: 0 };

/**
 * The seat traded a blow or a spell with server foe `f` of `room`: its uses past 100 are weighed for a while by the
 * tier its own page copy of the foe teaches at (seatChallenge.js), noted in place as the page's note keeps it.
 */
export function noteChallenge(/** @type {any} */ seat, /** @type {any} */ f, nowMs = performance.now(), /** @type {any} */ room = null) {
  const e = seat?.events;
  if (!e || !f?.entity) return;
  COPY.challengeLevel = copyChallengeLevel(e, f, termsOf(room));
  const tier = challengeTier(COPY);
  if (!(tier > 0)) return;
  const c = e.tally._skillChallenge;
  if (c) {
    c.tier = tier;
    c.at = nowMs;
  } else e.tally._skillChallenge = { tier, at: nowMs };
}

/**
 * A blow or a loose the server took: the weapon's skill, Hand-to-Hand with none, and Critical Strike. The seat earns one
 * credit a SWING_FLOOR_S across all its foes, melee and bow alike, two banked; past it the blow lands and earns none.
 * A record holding a pair earns one a SWING_PAIR_FLOOR_S, the pace of the page's flurry (seatHands.js).
 * The hits of a swing that reaches several foes come in one step, and the page counts that swing once: so does this.
 * A swing that counted a use is one of the batch's `sw`, the credits the home draws from its own bank. A Volley's
 * loose counts `n`, a use for each round it paid, on its one credit: its cooldown and its rounds bound them.
 */
export function tallySwing(/** @type {any} */ seat, /** @type {any} */ weapon, nowMs = performance.now(), n = 1) {
  const c = seat?.events?.carry;
  if (!c || c.swungAt === nowMs) return;
  c.swungAt = nowMs;
  if (!takeSwingCredit(c.swing, nowMs, swingFloorOf(seat.sheet))) return decline(seat, 'swings past the swing floor');
  const got = tallyUse(seat, attackSkillOf(weapon), n, false, nowMs) + tallyUse(seat, SKILLS.CriticalStrike, n, false, nowMs);
  if (got > 0) seat.events.sw++;
}

/** Whether foe `f` faces away from the seat's body, by the page's test (enemyMotor.js isBackFacing), or the seat strikes
 *  from its own smoke. */
export function seatBehind(/** @type {any} */ seat, /** @type {any} */ f) {
  const feet = seat?.shadow?.motor?.pos;
  return !!feet && (isBackFacing(f.ai.yaw, f.ai.feet, feet) || strikesFromSmoke(seat.sheet));
}

/** A blow the server took on foe `f`, from behind when `behind`: Backstabbing by the page's rule (hostCombat.js). */
export function tallyBackstab(/** @type {any} */ seat, /** @type {boolean} */ behind, /** @type {any} */ f, nowMs = performance.now()) {
  if (backstabCounts(behind, f)) tallyUse(seat, SKILLS.Backstabbing, 1, false, nowMs);
}

/** A foe's blow in reach of the seat, or its shaft on the seat, hit or miss (dungeonContext.js, foeShaft.js). */
export const tallyDodge = (/** @type {any} */ seat, nowMs = performance.now()) => tallyUse(seat, SKILLS.Dodging, 1, false, nowMs);

/**
 * A cast the server took: each effect the cost table knows counts its school (hostMagic.js tallyCastSkills). An item's
 * cast past its piece's condition (`within` false, spells.js _use) lands and earns none.
 */
export function tallyCast(/** @type {any} */ seat, /** @type {any} */ spell, nowMs = performance.now(), within = true) {
  if (!seat?.events) return;
  if (!within) return decline(seat, "item casts past the piece's condition");
  for (const e of spell?.effects ?? []) {
    if (!(e?.type >= 0) || !EFFECT_COST_TABLE[`${e.type},${e.subType & 0xff}`]) continue;
    tallyUse(seat, castSchool(seat.sheet, spell, e), 1, false, nowMs);
  }
}

/**
 * One replayed step of the seat's body (shadow.js), `dt` seconds of it: a jump it started, at the page's jump pace
 * (skillUses.js paceJump), its run, its swim.
 * @param {any} seat @param {{ jumped?: boolean, isRunning?: boolean, swimming?: boolean, odometer?: any }} m @param {number} dt
 */
export function tallyMotion(seat, m, dt) {
  // the fatigue the step owes, to the room that counts the seat's pools (poolDue.js)
  exerted(seat, m, dt);
  const e = seat?.events;
  if (!e || !(dt > 0)) return;
  const c = e.carry;
  // Past 100 a motion's use counts the ground the replayed body covered, as the page's counts its own motor's.
  c.tally._odometer = m.odometer ?? null;
  if (paceJump(c.jump, dt, m.jumped === true)) tallyUse(seat, SKILLS.Jumping, 1, true);
  else if (m.jumped) decline(seat, 'jumps past the jump pace');
  if (m.isRunning) {
    c.runS += dt;
    const n = Math.floor(c.runS / RUN_USE_S);
    if (n > 0) {
      c.runS -= n * RUN_USE_S;
      for (let i = 0; i < n; i++) tallyUse(seat, SKILLS.Running, 1, true);
    }
  }
  if (m.swimming) {
    c.swimMin += dt * CLASSIC_MINUTES_PER_SECOND;
    const n = Math.floor(c.swimMin);
    if (n > 0) {
      c.swimMin -= n;
      for (let i = 0; i < n; i++) tallyUse(seat, SKILLS.Swimming, 1, true);
    }
  }
}

/** Sends the seat's uses once USES_SEND_MS passed since its last, or at once with `now` (the seat leaves). */
export function sendUses(/** @type {any} */ seat, /** @type {number} */ nowMs, now = false) {
  const e = seat?.events;
  if (!e?.uses.size || (!now && nowMs - e.sentMs < USES_SEND_MS)) return;
  /** @type {Record<string, number>} */
  const u = {};
  /** @type {Record<string, number[]>} */
  const w = {};
  for (const [skill, n] of e.uses) {
    u[skill] = Math.min(n, OWN_USES_MAX);
    const at = e.at.get(skill);
    if (at) w[skill] = at;
  }
  const sw = e.sw;
  e.uses.clear();
  e.at.clear();
  e.sw = 0;
  e.sentMs = nowMs;
  // The wall clock, shared by every thread: the home folds a seat's last uses by it once a newer seat read the record,
  // and draws the batch's swings from the character's bank on it.
  e.onEvent({ ci: seat.ci, k: 'use', u, w, n: seat.nonce, m: Date.now(), ...(sw > 0 ? { sw } : {}) });
}

/**
 * The seat stands on its record, so its home hears it plays the character, once (src/net/realm/ownSeats.js), and the
 * uses it made before are weighed on the record now.
 */
export function seatJoined(/** @type {any} */ seat, nowMs = performance.now()) {
  const e = seat?.events;
  if (!e || e.joined || seat.left || seat.sheetFrom !== 'record') return;
  e.joined = true;
  e.onEvent({ ci: seat.ci, k: 'join', n: seat.nonce });
  heldTallied(seat, nowMs);
}

/** The uses the seat held, weighed on the sheet it stands on now. */
export function heldTallied(/** @type {any} */ seat, nowMs = performance.now()) {
  const e = seat?.events;
  if (!e?.held.size) return;
  const held = [...e.held];
  e.held.clear();
  for (const [skill, h] of held) tallyUse(seat, skill, h.n, h.movement, nowMs);
}

/** The seat's carries let it go, so the carries a table keeps hold no seat, and through it no shadow or level. */
export function carryLetGo(/** @type {any} */ seat) {
  const t = seat?.events?.carry?.tally;
  if (!t || t.seat !== seat) return;
  t.seat = null;
  t._pupil = t._mentor = t._odometer = null;
}

/** The seat left: its home hears it no longer plays the character, after its last uses. Uses still held go unsent. */
export function seatLeft(/** @type {any} */ seat) {
  const e = seat?.events;
  if (e?.held.size) decline(seat, e.reading ? 'uses held while its record was read again' : 'uses held for a record that never stood');
  e?.held.clear();
  carryLetGo(seat);
  if (!e?.joined) return;
  e.joined = false;
  e.onEvent({ ci: seat.ci, k: 'leave', n: seat.nonce });
}

/**
 * What the kill of a world event's foe carries beside its kind (src/net/eventKillLaw.js): the event's tag and the
 * foe's role, the room it was stood in, the seat's account, the health the foe stood on and the other accounts that
 * struck it, and `nb` where the blow was no seat's. Nothing for any other foe, or where a field would not pass.
 */
function eventOfKill(/** @type {any} */ seat, /** @type {any} */ f, /** @type {boolean} */ unstruck, /** @type {number} */ nowMs) {
  if (!f?.evt) return {};
  // a kill that pays nobody (unprovedKills.js) names no other striker, whom the event's ledger would credit
  const strikers = f.unpaid ? [] : foeStrikers(f, nowMs, EVENT_STRIKERS_MAX + 1);
  const others = strikers.filter((who) => typeof who === 'string' && who !== seat.account);
  const h = Math.max(1, Math.min(EVENT_HEALTH_MAX, Math.round(Number(f.entity?.maxHealth) || 1)));
  const tag = { e: f.evt.k, r: f.evt.r, q: seat.roomKey, a: seat.account, h, w: others.slice(0, EVENT_STRIKERS_MAX), ...(unstruck ? { nb: 1 } : {}) };
  // the relay hands a kill to the cell its room names, where the event's ledger is: the room the foe was stood in,
  // so one chased over the cell's edge and felled in the next is still that ledger's kill (restEncounters.js)
  if (typeof f.rec?.evtRoom === 'string') tag.q = f.rec.evtRoom;
  return eventKillFieldsOk(tag) ? tag : {};
}

/**
 * The seat's blow killed foe `f`: its kind and its level. With `unstruck`, the foe is a world event's and fell to
 * no seat's blow: its death is told for the seat that asked for it, so the event's count does not miss it. `rg` the
 * room's region (killRegion.js), where a war guild's seat counts its Renown. Answers the event told, or null for a
 * seat with no home to tell.
 */
export function tellKill(/** @type {any} */ seat, /** @type {any} */ f, unstruck = false, nowMs = performance.now(), /** @type {number|null} */ rg = null) {
  const e = seat?.events;
  if (!e) return null;
  const t = Number.isInteger(f?.t) && f.t >= 0 ? f.t : 0;
  const l = Math.max(0, Math.trunc(Number(f?.entity?.level) || 0));
  // a hunter's mark's kill is said as one: the mark's purse is paid on it (server/src/homeEarned.js)
  const hm = markOf(seat, f);
  // and what the seat's worn Tributes pay on it, which the home pays (seatTribute.js)
  const tg = unstruck ? 0 : tributeOnKill(seat, f, l);
  const p = unstruck ? 1 : partyOfKill(seat, f, nowMs);
  const share = killShareSaid(packPayOf(f?.entity?.packPay));
  const event = { ci: seat.ci, k: 'kill', t, l, ...hm, ...(tg > 0 ? { tg } : {}), ...(p > 1 ? { p } : {}), ...share, ...(rg != null ? { rg } : {}), ...eventOfKill(seat, f, unstruck, nowMs) };
  e.onEvent(event);
  return event;
}

/**
 * The party a kill of foe `f` pays the seat's Renown for (net/renown.js renownPartyXp): the seat and each partymate the
 * relay last said shares its party (seatKin.js) whose blow struck the foe lately, as its page counts the partymates who
 * fought the foe.
 */
export function partyOfKill(/** @type {any} */ seat, /** @type {any} */ f, /** @type {number} */ nowMs) {
  const kin = seat?.events?.kin;
  if (!kin?.size) return 1;
  const mates = foeStrikers(f, nowMs, KILL_STRIKERS_MAX).filter((a) => a !== seat.account && kin.has(a)).length;
  return Math.min(RENOWN_PARTY_COUNT_MAX, 1 + mates);
}

/** The strikers of a foe a kill reads at most: a crowd's past any party. */
export const KILL_STRIKERS_MAX = 64;

/**
 * Foe `f` died, by `killer`'s blow or by none: each other seat of `bodies` whose blow struck it within RENOWN_ASSIST_MS
 * is told the kill for its Renown alone (`as`), as its page pays every player who fought a foe that fell (net/
 * renownTracker.js renownFoeDied). It carries no world event's tag, so no ledger counts it, and no blow's kill. A mate
 * of the killer who stood in the fight and struck none of it is told it `beside` (killBeside).
 * @param {{ seat: any, feet?: ArrayLike<number> }[]} bodies the room's seats in the fight @param {any} killer @param {any} f @param {number} nowMs
 * @param {number|null} [rg] the room's region, as tellKill's
 */
export function tellAssists(bodies, killer, f, nowMs, rg = null) {
  const strikers = foeStrikers(f, nowMs, KILL_STRIKERS_MAX);
  if (!strikers.length) return;
  const t = Number.isInteger(f?.t) && f.t >= 0 ? f.t : 0;
  const l = Math.max(0, Math.trunc(Number(f?.entity?.level) || 0));
  const share = killShareSaid(packPayOf(f?.entity?.packPay));
  for (const { seat, feet } of bodies) {
    if (seat === killer || !seat?.events) continue;
    // a mate who stood in the fight and struck none of it: its bounty's and its own mark's kill, never its Renown's
    if (!strikers.includes(seat.account)) {
      if (killBeside(seat, feet, killer, f)) seat.events.onEvent({ ci: seat.ci, k: 'beside', t, l, ...markOf(seat, f) });
      continue;
    }
    const p = partyOfKill(seat, f, nowMs);
    seat.events.onEvent({ ci: seat.ci, k: 'kill', t, l, as: 1, ...markOf(seat, f), ...(p > 1 ? { p } : {}), ...share, ...(rg != null ? { rg } : {}) });
  }
}

/**
 * Whether foe `f` is a hunter's mark stood for the seat: its own copy of the week's beast, which pays it whoever's
 * blow felled it, as its page paid the mark when its own copy fell. Another's copy pays it nothing.
 * @param {any} seat @param {any} f @returns {{ hm?: 1 }}
 */
export function markOf(seat, f) {
  const mark = f?.hunt === 1 || f?.rec?.street?.ownDrop === true;
  return mark && f.asker !== undefined && f.asker === (seat?.account ?? seat) ? { hm: 1 } : {};
}

/** How far from the felled foe a mate's body stands to have stood in its fight: the reach a cell tells a seat
 *  another's held foe, so its page showed the fight (restEncounters.js LED_TOLD_M). */
export const KILL_BESIDE_M = 300;

/**
 * Whether the seat stood in the fight that felled `f`: a mate of the killer on the relay's word, both ways, at the kill
 * (seatKin.js), with its body in the cell within KILL_BESIDE_M of the foe. A bounty held by the party paid every holder
 * on its page; a seat in no party with the killer, or far off, or in another cell, stood in none of it.
 * @param {any} seat @param {ArrayLike<number> | undefined} feet the seat's body @param {any} killer @param {any} f
 */
export function killBeside(seat, feet, killer, f) {
  if (!killer?.account || !seat?.account || !killer.events?.kin?.has(seat.account) || !seat.events?.kin?.has(killer.account)) return false;
  const at = f?.ai?.feet;
  if (!feet || !at) return false;
  return Math.hypot(feet[0] - at[0], feet[2] - at[2]) <= KILL_BESIDE_M;
}

/** The seat died: on the server's count under enforce, or by its client's own word. */
export function tellDeath(/** @type {any} */ seat) {
  const e = seat?.events;
  if (e) e.onEvent({ ci: seat.ci, k: 'death' });
}

/** The dead seat rose by a Resurrect the server heard: its home gives back what the death took. */
export function tellRaised(/** @type {any} */ seat) {
  const e = seat?.events;
  if (e) e.onEvent({ ci: seat.ci, k: 'raised' });
}

/** The seat's Soul Trap on foe `f` was rolled as it fell: `ok` a soul of its kind taken, which the home lays in a gem. */
export function tellSoul(/** @type {any} */ seat, /** @type {any} */ f, /** @type {boolean} */ ok) {
  const e = seat?.events;
  const t = Number.isInteger(f?.t) && f.t >= 0 ? f.t : -1;
  if (e && t >= 0) e.onEvent({ ci: seat.ci, k: 'soul', t, ok: ok ? 1 : 0 });
}
