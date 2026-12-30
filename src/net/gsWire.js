// @ts-check
// The game server's own frames, shared by the client that sends them and the server that reads them.
// A movement frame is one call the client made to its PlayerMotor's update: the server replays the
// same calls, so an honest client and the server land in the same place.
import { hitPoisonOf, FOE_SEQ_MAX, FOE_LEVEL_MAX, FOE_TYPE_MAX, whoIdOf } from './wire.js';
import { DECLARE, DECLARES_PER_REPORT } from './wild/pvpVitals.js';
import { NUMBER_BODY_PARTS } from '../systems/armorMaterials.js';
import { readRestAsk } from '../systems/dungeon/roomEncounters.js';
import { validRoomWord, validRoomId, ROOM_CLAIMS_MAX } from '../systems/roomLoot.js';
import { validLootList, LOOT_LIST_MAX, LOOT_STACK_MAX } from '../systems/loot/loot.js';
import { eventTagOk, EVENT_ROLE_PACK, EVENT_ROLE_NAMED } from './eventKillLaw.js';
import { GS_VIT_ITEMS } from './gsItemUses.js';
import { isPlaceCode } from './gsPlaceUses.js';
import { GS_PAGE_HARM, GS_PAGE_HARMS_MAX } from './gsPageHarms.js';
import { HARM_CAUSE_CODE_MAX } from '../systems/harmCause.js';

/** The most frames one input batch carries; a batch goes up every 50 ms. */
export const IN_FRAMES_MAX = 64;
/** The longest frame the server will replay; the motor clamps to the same. */
export const IN_DT_MAX = 0.25;
/** No coordinate in a dungeon or an interior is anywhere near this. */
export const COORD_MAX = 1e7;
/** The most door and platform records one `act` frame carries; the server checks each one itself. */
export const ACT_RECORDS_MAX = 64;
/** The most snapped picks one `pick` frame names; the server holds them to the lockpicks the record holds. */
export const GS_PICK_SNAPS_MAX = 255;
/** A door's key in the room's action graph, or a chest's or a crate's `block:position` in a dungeon. */
const GS_PICK_DOOR = /^(?:act:\d{1,6}:\d{1,10}|door:\d{1,6})$/;
const GS_PICK_BOX = /^\d{1,6}:\d{1,10}$/;
/** The close a client gets for a room the server has no walls for: it does not ask again. */
export const CLOSE_NO_WALLS = 4004;
/** The highest jump boost a hello may claim: a full Jumping skill, the Jump spell and both athletic abilities, with room. */
export const JUMP_BOOST_MAX = 3;
/** How often a server that runs a dungeon's foes sends what changed: under the relay's own foes rate. */
export const GS_FOES_MS = 100;
/** The owner a client names the server's foes stream by. No relay id is this short, so no peer's stream is mistaken for it. */
export const GS_FOE_OWNER = 'gs';
/** No dungeon's layout holds more foes than this. */
export const GS_FOES_MAX = 4096;
/** The most damage a blow the server does not roll itself may claim, as the room host holds a peer's blow. */
export const GS_HIT_DMG_MAX = 10000;
/** The most strike spells one blow's verdict tells: above the ten enchantments a piece may carry, with room. */
export const GS_STRIKE_SPELLS_MAX = 16;
/**
 * The kinds of blow a `hit` frame names. A melee blow is rolled on the server. An arrow and a spell are read so an
 * older client's frame is no bad frame, but the server refuses both: it flies the `shot` and lands the `cast` itself.
 */
export const GS_HIT_KINDS = Object.freeze(['melee', 'arrow', 'spell']);
/** The most monster hits one foe's blow carries: a monster rolls at most three attacks a swing. */
export const GS_HARM_HITS_MAX = 3;
/** The most held foes one cast says its missile or its blast reached. */
export const GS_CAST_ON_MAX = 16;
/** A cast's number wraps past this. */
export const GS_CAST_N_MAX = 0xffff;
/** No spellbook holds this many spells. */
export const GS_BOOK_MAX = 1024;
/** The most players one `gift` frame names: a client with more sends more frames. */
export const GS_GIFT_MATES_MAX = 16;
/** No spell in SPELLS.STD or a mod's list has an index this high. */
export const GS_SPELL_INDEX_MAX = 4096;
/** The highest number a client gives its shots: it counts them from 1 and wraps here. */
export const GS_SHOT_ID_MAX = 0xffff;
/** The longest draw a shot may claim, in ms. The server holds it to what its own clock saw since the seat's last shot. */
export const GS_SHOT_DRAW_MS_MAX = 60_000;
/** The highest weapon template a shot names. */
const SHOT_TEMPLATE_MAX = 1000;
/** The highest material a shot's bow names. */
const SHOT_MATERIAL_MAX = 15;
/** How far an aim may stand from a unit length and still be read: it is normalised. */
const AIM_LENGTH_SLACK = 0.25;
/** The longest technique id a shot names. The server judges the id against the seat's bow. */
const SHOT_TECHNIQUE_ID_MAX = 32;
/** The most shafts one loose may carry: a Volley's, which the server holds to its technique's own count. */
export const GS_SHOT_SHAFTS_MAX = 12;
/** The least time between two of a client's `vit` reports. */
export const GS_VIT_REPORT_MS = 250;
/** How long a page that rose where it fell goes on saying so in its reports: past the server's wait after the death. */
export const GS_RISE_SAY_MS = 5000;
/** No health, magicka or fatigue a report carries reaches this. */
export const GS_VIT_MOST = 1_000_000;
/**
 * The client's damage door (characters/playerEntity.js hurtPlayer) as a report claims it. Each registry of guards is
 * named by its damage modifier's name and has the code of its place here, from 1. A claim is `[w, code, n]`: the word
 * of the blow, then a registry and the points it kept off, Shield and the points its pool took, an evasion and the
 * registry that evaded, a death save and its registry, the guild's mercy (n 0), or the points Long Fuse holds back.
 */
export const GS_GUARD_REGISTRIES = Object.freeze(['lootPowers', 'sigilSets', 'martialPowers', 'firmament', 'arcanePowers']);
export const GS_DOOR_STEP = Object.freeze({ shield: 6, evade: 7, save: 8, mercy: 9, fuse: 10 });
/** The most claims one report carries. */
export const GS_VIT_CLAIMS_MAX = 32;

/** The code a power that rolls at a blow (systems/doorRoll.js) rolls under: its registry's, or the mercy's. */
export const gsRollCode = (/** @type {string} */ name) => (name === 'mercy' ? GS_DOOR_STEP.mercy : GS_GUARD_REGISTRIES.indexOf(name) + 1);

/**
 * The roll in [0, 1) a blow's seed `ev` (a `harm` frame's) gives the power of code `code`. The client rolls it and the
 * server checks it, so an evasion or a mercy the report claims is the one the seed gave. A 32-bit mix (murmur3's).
 */
export function gsDoorRoll(/** @type {number} */ seed, /** @type {number} */ code) {
  let x = (seed ^ Math.imul(code + 1, 0x9e3779b9)) >>> 0;
  x = Math.imul(x ^ (x >>> 16), 0x85ebca6b) >>> 0;
  x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35) >>> 0;
  return ((x ^ (x >>> 16)) >>> 0) / 0x100000000;
}
/** A report's number and a count's word wrap at no point a session reaches. */
const VIT_WORD_MAX = 2 ** 31;

const BITS = Object.freeze(['run', 'autoRun', 'back', 'sneak', 'jump', 'up', 'down', 'crouch']);

/**
 * One motor update as `[dt, yaw, pitch, forward, strafe, bits]`.
 * @param {number} dt @param {Record<string, any>} input @param {number} yaw @param {number} pitch
 * @returns {number[]}
 */
export function encodeFrame(dt, input, yaw, pitch) {
  let bits = 0;
  for (let i = 0; i < BITS.length; i++) if (input[BITS[i]]) bits |= 1 << i;
  return [dt, yaw, pitch, Number(input.forward) || 0, Number(input.strafe) || 0, bits];
}

/** The input object PlayerMotor.update takes, back out of a frame's fields. */
export function inputOf(/** @type {number} */ forward, /** @type {number} */ strafe, /** @type {number} */ bits) {
  /** @type {Record<string, any>} */
  const input = { forward, strafe };
  for (let i = 0; i < BITS.length; i++) input[BITS[i]] = (bits & (1 << i)) !== 0;
  return input;
}

const finite = (/** @type {unknown} */ value) => typeof value === 'number' && Number.isFinite(value);
const clamp = (/** @type {number} */ value, /** @type {number} */ lo, /** @type {number} */ hi) => Math.min(hi, Math.max(lo, value));

/**
 * @typedef {{ frames: number[][], pos: number[], water: number|null, free: boolean, anchor: boolean, turn: number[]|null, fix: number, jumps: number[]|null, phase: number|null, sheathed: boolean, crouched: boolean|null }} InputBatch
 * `free`: the client moved in a way the server does not model yet (climbing, flying, riding, a speed mod).
 * `anchor`: the client was placed (a spawn, a teleport, a platform's carry) during the batch. `turn`: on an anchoring
 * batch in a building, how the client stands it ([m0, m2, m8, m10]), for the server to check. `fix`: the last fix
 * the client obeyed (a `fix` frame's `n`), 0 before any. `jumps`: the frames its body jumped on, and `crouched` (`c`)
 * whether it ended crouched, each null from a client that does not say. `phase`: a free or anchored batch's step clock.
 */

const count = (/** @type {unknown} */ value) => Number.isSafeInteger(value) && /** @type {number} */ (value) >= 0;

/** An `in` frame's batch, or null for anything malformed. @returns {InputBatch|null} */
export function readInputBatch(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.f) || frame.f.length > IN_FRAMES_MAX || !Array.isArray(frame.p) || frame.p.length !== 3) return null;
  if (!frame.p.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX)) return null;
  if (frame.w != null && !finite(frame.w)) return null;
  if (frame.n != null && !count(frame.n)) return null;
  const frames = [];
  for (const entry of frame.f) {
    if (!Array.isArray(entry) || entry.length !== 6 || !entry.every(finite)) return null;
    const [dt, yaw, pitch, forward, strafe, bits] = entry;
    if (dt < 0 || !Number.isInteger(bits) || bits < 0 || bits >= 1 << BITS.length) return null;
    frames.push([Math.min(dt, IN_DT_MAX), yaw, pitch, clamp(forward, -1, 1), clamp(strafe, -1, 1), bits]);
  }
  if (frame.o != null && !(Array.isArray(frame.o) && frame.o.length === 4 && frame.o.every((part) => finite(part) && Math.abs(part) <= 1.001))) return null;
  if (frame.j != null && !(Array.isArray(frame.j) && frame.j.length <= frames.length && frame.j.every((i) => count(i) && i < frames.length))) return null;
  if (frame.a != null && !(finite(frame.a) && frame.a >= 0 && frame.a < 1)) return null;
  if (frame.h != null && frame.h !== 0 && frame.h !== 1) return null;   // `sheathed`: h 1, the weapon was sheathed
  if (frame.c != null && frame.c !== 0 && frame.c !== 1) return null;   // `crouched`: c 1, the body ended the batch crouched
  const jumps = frame.j ? frame.j.slice() : null;
  const crouched = frame.c == null ? null : frame.c === 1;
  return { frames, pos: frame.p.slice(), water: frame.w ?? null, free: !!frame.free, anchor: !!frame.anchor, turn: frame.o ?? null, fix: frame.n ?? 0, jumps, phase: frame.a ?? null, sheathed: frame.h === 1, crouched };
}

/**
 * A `fix` frame as the client takes it: the correction's number and where the server last believed the body,
 * in the room's frame. Null for anything malformed.
 * @returns {{ n: number, p: number[], why: string }|null}
 */
export function readFix(/** @type {any} */ frame) {
  if (!frame || !count(frame.n) || frame.n < 1 || !Array.isArray(frame.p) || frame.p.length !== 3) return null;
  if (!frame.p.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX)) return null;
  return { n: frame.n, p: frame.p.slice(), why: typeof frame.why === 'string' ? frame.why.slice(0, 16) : '' };
}

/**
 * Whether a frame names one of the server's foes: a layout foe by its index, or with `xs` 1 a rest's encounter by the
 * room's number for it, which counts from 1 as a room host's does.
 */
const servedFoe = (/** @type {any} */ frame) =>
  (frame.xs == null || frame.xs === 1) && count(frame.i) && (frame.xs === 1 ? frame.i >= 1 && frame.i <= FOE_SEQ_MAX : frame.i < GS_FOES_MAX);

/**
 * A blow on one of the server's foes, as a client's `hit` frame carries it: the foe `i` (with `xs` a rest's
 * encounter), the blow's `kind` and the client's own number `dmg`. The server rolls a melee blow itself and reads
 * `dmg` only for the kinds it does not judge yet. Null for anything malformed.
 * A melee swing names the piece it struck with (`hand`, readHitHand), so a blade drawn since the record was read rolls.
 * @returns {{ i: number, kind: 'melee'|'arrow'|'spell', dmg: number, xs?: true, q?: number }|null}
 */
export function readGsHit(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !swingNumber(frame.q)) return null;
  if (frame.kind != null && !GS_HIT_KINDS.includes(frame.kind)) return null;
  if (frame.dmg != null && !(finite(frame.dmg) && frame.dmg >= 0)) return null;
  const kind = /** @type {'melee'|'arrow'|'spell'} */ (frame.kind ?? 'melee');
  const number = frame.q != null ? { q: /** @type {number} */ (frame.q) } : {};
  // the piece the swing struck with (readHitHand) rides beside its number; a malformed one refuses the frame
  const hand = readHitHand(frame);
  if (hand === null) return null;
  if (hand) Object.assign(number, { hand });
  // the swing's own terms ride beside its number: the server judges each against the record
  const terms = readGsSwingTerms(frame);
  if (!terms) return null;
  Object.assign(number, terms);
  // why the page tells its own number, where it names a reason (GS_TOLD_WHY)
  if (frame.wy != null && !(count(frame.wy) && frame.wy < GS_TOLD_WHY.length)) return null;
  if (frame.wy != null) Object.assign(number, { wy: GS_TOLD_WHY[frame.wy] });
  // the proof a told number names, which the server checks it by (game-server/src/ledTold.js): a fall, a quest's kill
  if ([frame.fl, frame.qk].some((v) => v != null && v !== 1)) return null;
  if (frame.fl === 1) Object.assign(number, { fl: /** @type {1} */ (1) });
  if (frame.qk === 1) Object.assign(number, { qk: /** @type {1} */ (1) });
  return { i: frame.i, kind, dmg: Math.min(GS_HIT_DMG_MAX, frame.dmg ?? 0), ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}), ...number };
}

/**
 * @typedef {{ w: [number, number], u?: string } | { bare: true }} GsHand
 * The piece a melee swing struck with, as the page holds it at the blow: `w` its `[template, material]` and `u` its
 * id where it has one, or `bh` 1 for the bare hand (a fist, the wraps, the beast's claws). The server rolls the blow
 * with that piece where the record's pack holds it (game-server/src/seatHand.js).
 */

/** A hit's hand part: undefined where it names none, null where it is malformed. @returns {GsHand|null|undefined} */
export function readHitHand(/** @type {any} */ frame) {
  if (frame.w == null && frame.u == null && frame.bh == null) return undefined;
  if (frame.bh != null) return frame.bh === 1 && frame.w == null && frame.u == null ? { bare: true } : null;
  const w = frame.w;
  if (!Array.isArray(w) || w.length !== 2 || !count(w[0]) || w[0] > SHOT_TEMPLATE_MAX || !count(w[1]) || w[1] > SHOT_MATERIAL_MAX) return null;
  if (frame.u != null && !(typeof frame.u === 'string' && ITEM_ID.test(frame.u))) return null;
  return frame.u != null ? { w: [w[0], w[1]], u: frame.u } : { w: [w[0], w[1]] };
}

/** A melee `hit` frame's hand part for the piece `blade` the page's swing struck with (readHitHand): none for a piece
 *  the wire cannot name, which the server then rolls on the record's own hand. */
export function hitHand(/** @type {any} */ blade) {
  if (!blade) return { bh: 1 };
  if (!count(blade.templateIndex) || blade.templateIndex > SHOT_TEMPLATE_MAX || !count(blade.material ?? 0) || (blade.material ?? 0) > SHOT_MATERIAL_MAX) return {};
  return { w: [blade.templateIndex, blade.material ?? 0], ...(typeof blade.uid === 'string' && ITEM_ID.test(blade.uid) ? { u: blade.uid } : {}) };
}

/** The ways a swing strikes (combat/playerWeapon.js SWING_MODS), each by its place here: a `hit` frame's `sw`. */
export const GS_SWING_WAYS = Object.freeze(['StrikeLeft', 'StrikeRight', 'StrikeDown', 'StrikeUp', 'StrikeDownLeft', 'StrikeDownRight']);
/** A technique's press is numbered from 1 and wraps here: every blow of one press carries its number (`tu`). */
export const GS_PRESS_MAX = 0xffff;

/**
 * A melee `hit` frame's terms of its swing: the way it struck (`sw`), the off hand of a pair (`oh` 1), and the
 * technique it was (`tc`, its id) with its press's number (`tu`). Each is the page's word of what it did, which the
 * server holds to the record before it rolls with it. Answers the terms read, `{}` for none, or null for a malformed one.
 * @returns {{ sw?: number, oh?: 1, tc?: string, tu?: number }|null}
 */
export function readGsSwingTerms(/** @type {any} */ frame) {
  if (frame.sw != null && !(count(frame.sw) && frame.sw < GS_SWING_WAYS.length)) return null;
  if (frame.oh != null && frame.oh !== 1) return null;
  if (frame.tc != null && !(typeof frame.tc === 'string' && frame.tc && frame.tc.length <= SHOT_TECHNIQUE_ID_MAX)) return null;
  if (frame.tu != null && !(frame.tc != null && count(frame.tu) && frame.tu >= 1 && frame.tu <= GS_PRESS_MAX)) return null;
  return { ...(frame.sw != null ? { sw: frame.sw } : {}), ...(frame.oh === 1 ? { oh: /** @type {1} */ (1) } : {}), ...(frame.tc != null ? { tc: frame.tc } : {}), ...(frame.tu != null ? { tu: frame.tu } : {}) };
}

/**
 * Why a page tells its own number for a held foe (`wy`, by its place here): a spell's later round, a party mate's
 * blow relayed, another foe's or a companion's blow, no one's blow (a fall, a turned spell, a kill the page judged),
 * or the player's own blow of another kind than a shaft or a spell. A number that names none is the player's own
 * shaft or spell, which the server rolls itself from its `shot` and its `cast`.
 */
export const GS_TOLD_WHY = Object.freeze(['round', 'mate', 'foe', 'world', 'other']);

/**
 * The reason a page's damage door names for the number it tells of a held foe, from the door's own word of the blow
 * (`how`: `fromPlayer`, `peer`, `round`) and its striker; null for the player's own shaft or spell. A door that says
 * nothing of the blow tells no blow of the player's.
 * @param {string} kind the door's kind @param {any} how @param {any} [striker] @returns {string|null}
 */
export function gsToldWhy(kind, how, striker = null) {
  if (how?.round) return 'round';
  if (how?.peer) return 'mate';
  if (!how?.fromPlayer) return striker ? 'foe' : 'world';
  return kind === 'arrow' || kind === 'spell' ? null : 'other';
}

/** The `wy` a told number carries, as a frame's part: none for the player's own shaft or spell. */
export const gsToldWhyPart = (/** @type {string} */ kind, /** @type {any} */ how, /** @type {any} */ striker = null) => {
  const why = gsToldWhy(kind, how, striker);
  return why ? { wy: GS_TOLD_WHY.indexOf(why) } : {};
};

/** The highest number an ask to stand a foe carries, and the highest species it names. */
export const GS_STAND_NUMBER_MAX = 0xffff;
export const GS_STAND_SPECIES_MAX = 0xffff;
/** The highest champion's trait and the highest mask of an elite's traits an ask names. The server's own rules
 *  (systems/champions.js, systems/bossTraits.js) drop a trait they do not know. */
export const GS_STAND_MARK_MAX = 0xffff;
/** How many sides an ask may name a foe on (`sd`), by their index among the teams (enemyTargets.js MOBILE_TEAMS),
 *  and the index of the players' ally's, which only an ally's ask names (`al`). */
export const GS_STAND_SIDES = 22;
export const GS_STAND_SIDE_ALLY = 1;
/** The most health an ask names for a staff event's mini boss: the most its page stands one on. */
export const GS_STAND_BOSS_HP_MAX = 1_000_000;
/** How many Greater Giants an ask may name (`gg`, systems/wild/wildGiants.js WILD_GIANT_COUNT), and the one species
 *  a Greater Giant is (WILD_GIANT, Daggerfall's Giant). */
export const GS_STAND_GIANTS = 8;
export const GS_STAND_GIANT_SPECIES = 16;
/**
 * A page's ask that the server stand a foe of its own in a room the server runs (`stand`): the ask's number `n`,
 * which the answer carries, the species `m`, the feet `p` in the room's frame, a facing `y`, a gender `g` (1 female,
 * 0 male) and `pc` 1 for one that stands passive. The page says what stands and where, as a quest or a script of
 * its own decides it; what the foe is worth, and every blow on it and by it, is the server's. With `ld` 1 the page
 * leads it: the page moves it and says when its blow is due (`led`, `swing`). Null for any other shape.
 */
export function readGsStand(/** @type {any} */ frame) {
  if (!frame || !count(frame.n) || frame.n < 1 || frame.n > GS_STAND_NUMBER_MAX) return null;
  if (!count(frame.m) || frame.m > GS_STAND_SPECIES_MAX) return null;
  if (!Array.isArray(frame.p) || frame.p.length !== 3 || !frame.p.every((c) => finite(c) && Math.abs(c) < COORD_MAX)) return null;
  if (frame.y != null && !finite(frame.y)) return null;
  if (frame.g != null && frame.g !== 0 && frame.g !== 1) return null;
  if (frame.pc != null && frame.pc !== 1) return null;
  if (frame.ld != null && frame.ld !== 1) return null;
  if (frame.al != null) return readGsStandAlly(frame);
  // The marks the page stood it with: `z` 1 an elite and `bt` the mask of its traits, or `cp` a champion's trait;
  // `q` 1 a quest's foe, whose body is its asker's alone. A foe is an elite or a champion, never both. `wl` 1: its
  // page built it as a foe of the wilds, which the server reads only where it holds no map of the ground.
  // `cy` 1: an ask for a body the character carries from the room it left, which stands nothing new.
  if ([frame.z, frame.q, frame.wl, frame.cy].some((v) => v != null && v !== 1)) return null;
  // `bt` without `z`: the traits a foe that is no elite stood with (a hold's captain, a mini boss), never beside a
  // champion's trait. They are read here, and the rest of the frame is read as a plain foe's.
  const plainTraits = frame.z !== 1 && frame.bt != null ? frame.bt : null;
  if (plainTraits != null && !(count(plainTraits) && plainTraits <= GS_STAND_MARK_MAX && frame.cp == null)) return null;
  if (plainTraits != null) frame = { ...frame, bt: undefined };
  if ([frame.cp, frame.bt].some((v) => v != null && !(count(v) && v <= GS_STAND_MARK_MAX))) return null;
  if (frame.z === 1 ? frame.cp != null : frame.bt != null) return null;
  // `rl` 1 a raid's leader and 2 the season's Colossus, an elite's alone; `hm` 1 a hunter's mark, a leader whose
  // body carries its kind's own drop. `sb` 1 a staff event's mini boss with `hp`, the health its page stood it
  // on: never with an elite's mark or a champion's.
  if (frame.rl != null && !((frame.rl === 1 || frame.rl === 2) && frame.z === 1)) return null;
  if (frame.hm != null && !(frame.hm === 1 && frame.rl === 1)) return null;
  if ((frame.sb != null || frame.hp != null) && !(frame.sb === 1 && frame.z == null && frame.cp == null && count(frame.hp) && frame.hp >= 1 && frame.hp <= GS_STAND_BOSS_HP_MAX)) return null;
  // `rv`: a revenant's terms (readGsRevenant), beside an elite's mark or a champion's and never a leader's or a boss's.
  const revenant = readGsRevenant(frame);
  if (revenant === null) return null;
  const special = { ...(frame.rl != null ? { leader: frame.rl } : {}), ...(frame.hm === 1 ? { ownDrop: true } : {}), ...(frame.sb === 1 ? { boss: { hp: frame.hp } } : {}) };
  const marks = { ...(frame.z === 1 ? { elite: true, traits: frame.bt ?? 0 } : frame.cp != null ? { champion: frame.cp } : {}), ...special };
  if (plainTraits > 0) Object.assign(marks, { traits: plainTraits });
  // `ek` the world event the foe is of, by the key its page holds it under, and `er` 1 where its page calls it the
  // event's chief. The server tells the event's ledger each such foe it kills (net/eventKillLaw.js).
  if (frame.ek != null && !eventTagOk(frame.ek)) return null;
  if (frame.er != null && !(frame.er === 1 && frame.ek != null)) return null;
  if (frame.ek != null) Object.assign(marks, { event: { k: frame.ek, r: frame.er === 1 ? EVENT_ROLE_NAMED : EVENT_ROLE_PACK } });
  if (revenant) Object.assign(marks, { revenant });
  // `lv` the level a dungeon's plain foe was stood at by its page (a revenant's band, a diver): never beside an
  // elite's, a champion's, a leader's, a boss's or a revenant's mark. The server holds it near its asker's own.
  if (frame.lv != null && !(count(frame.lv) && frame.lv >= 1 && frame.lv <= FOE_LEVEL_MAX && [frame.z, frame.cp, frame.rl, frame.sb, frame.rv].every((v) => v == null))) return null;
  if (frame.lv != null) Object.assign(marks, { level: frame.lv });
  // `sd` the side a spawner or a quest set its foe on, a team that is not its kind's own: never the players' ally's.
  // It changes whom the foe fights, never what it is worth.
  if (frame.sd != null && !(count(frame.sd) && frame.sd < GS_STAND_SIDES && frame.sd !== GS_STAND_SIDE_ALLY)) return null;
  if (frame.sd != null) Object.assign(marks, { side: frame.sd });
  // `gg` the index of the Greater Giant a led Giant is: beside an elite's or a champion's mark and a side, never a
  // leader's, a boss's, a revenant's, a named level, a quest's or a world event's. The server checks it (tierFoes.js).
  const giantOk = frame.ld === 1 && frame.m === GS_STAND_GIANT_SPECIES && [frame.rl, frame.sb, frame.rv, frame.lv, frame.q, frame.ek, frame.cy].every((v) => v == null);
  if (frame.gg != null && !(count(frame.gg) && frame.gg < GS_STAND_GIANTS && giantOk)) return null;
  if (frame.gg != null) Object.assign(marks, { giant: frame.gg });
  const gender = frame.g === 1 ? 'female' : frame.g === 0 ? 'male' : 'unspecified';
  return { n: frame.n, t: frame.m, p: [frame.p[0], frame.p[1], frame.p[2]], y: frame.y ?? null, gender, passive: frame.pc === 1, led: frame.ld === 1, ...marks, ...(frame.q === 1 ? { quest: true } : {}), ...(frame.wl === 1 ? { wild: true } : {}), ...(frame.cy === 1 ? { carry: true } : {}) };
}

/** The marks an ally's ask never carries: an ally is no elite, champion, leader, mini boss or Greater Giant, no foe
 *  of the wilds and no body carried. */
const NOT_AN_ALLYS = Object.freeze(['z', 'bt', 'cp', 'rl', 'hm', 'sb', 'hp', 'wl', 'cy', 'gg']);
/**
 * An ask whose foe fights for its asker (`al` 1): an ally, a summon, a town's defender. It is always led. `lv`
 * names the level its maker stood it at, 1 to FOE_LEVEL_MAX, which the server holds to its asker's own; `q` 1 a
 * quest's. The frame's shape was read by readGsStand. Null for any other mark beside it.
 */
function readGsStandAlly(/** @type {any} */ frame) {
  if (frame.al !== 1 || frame.ld !== 1 || NOT_AN_ALLYS.some((mark) => frame[mark] != null)) return null;
  // an ally's side is its asker's, so it names no other
  if (frame.sd != null) return null;
  if (frame.q != null && frame.q !== 1) return null;
  if (frame.lv != null && !(count(frame.lv) && frame.lv >= 1 && frame.lv <= FOE_LEVEL_MAX)) return null;
  const gender = frame.g === 1 ? 'female' : frame.g === 0 ? 'male' : 'unspecified';
  const named = { ...(frame.lv != null ? { level: frame.lv } : {}), ...(frame.q === 1 ? { quest: true } : {}) };
  return { n: frame.n, t: frame.m, p: [frame.p[0], frame.p[1], frame.p[2]], y: frame.y ?? null, gender, passive: frame.pc === 1, led: true, ally: true, ...named };
}

/** A revenant's terms on an ask: the longest id of its record, its highest rank and wrath, the bits its wounds and
 *  its lessons are told in and the most of each it carries, and the highest weakness. */
export const GS_REV_ID_MAX = 64;
export const GS_REV_RANK_MAX = 5;
export const GS_REV_WRATH_MAX = 3;
export const GS_REV_WOUNDS_MASK = 0x1ff;
export const GS_REV_LESSONS_MASK = 0xffff;
export const GS_REV_KEPT_MAX = 3;
export const GS_REV_WEAK_MAX = 13;
/** Whether `id` can name a revenant's record on the wire: some text, no longer than the most, with no control characters. */
export const revenantIdOk = (/** @type {unknown} */ id) => typeof id === 'string' && id.length > 0 && id.length <= GS_REV_ID_MAX && !/[\u0000-\u001f\u007f]/.test(id);
/** How many bits of `v` are set. */
const bitsSet = (/** @type {number} */ v) => v.toString(2).split('1').length - 1;
/** Whether `v` is a mask inside `most` with 1 to `kept` bits set. */
const maskOf = (/** @type {unknown} */ v, /** @type {number} */ most, /** @type {number} */ kept) =>
  count(v) && /** @type {number} */ (v) >= 1 && /** @type {number} */ (v) <= most && bitsSet(/** @type {number} */ (v)) <= kept;
/**
 * The terms of a revenant on an ask to stand it (`rv`): `id` its record's id, `rk` its rank, and where it stood
 * with any, `wr` its wrath, `wd` its wounds and `ad` its lessons as masks (no more lessons than its rank), `wq` its
 * weakness and `dr` 1 the Dread, at the highest rank alone. Each is its page's word, held to its bound. Answers the
 * terms, undefined for an ask that names no revenant, and null for any other shape.
 */
export function readGsRevenant(/** @type {any} */ frame) {
  const rv = frame?.rv;
  if (rv == null) return undefined;
  if (typeof rv !== 'object' || Array.isArray(rv) || frame.rl != null || frame.sb != null) return null;
  if (!revenantIdOk(rv.id)) return null;
  if (!count(rv.rk) || rv.rk < 1 || rv.rk > GS_REV_RANK_MAX) return null;
  if (rv.wr != null && !(count(rv.wr) && rv.wr >= 1 && rv.wr <= GS_REV_WRATH_MAX)) return null;
  if (rv.wd != null && !maskOf(rv.wd, GS_REV_WOUNDS_MASK, GS_REV_KEPT_MAX)) return null;
  if (rv.ad != null && !maskOf(rv.ad, GS_REV_LESSONS_MASK, Math.min(rv.rk, GS_REV_KEPT_MAX))) return null;
  if (rv.wq != null && !(count(rv.wq) && rv.wq <= GS_REV_WEAK_MAX)) return null;
  if (rv.dr != null && !(rv.dr === 1 && rv.rk === GS_REV_RANK_MAX)) return null;
  // `nm` 1: a body that took the name as it stood, on its kind's own sheet: no wrath, wound or Dread, which a stand wears
  if (rv.nm != null && !(rv.nm === 1 && rv.wr == null && rv.wd == null && rv.dr == null)) return null;
  if (rv.nm === 1) return { id: rv.id, rank: rv.rk, wrath: 0, wounds: 0, lessons: rv.ad ?? 0, weak: rv.wq ?? -1, dread: false, named: true };
  return { id: rv.id, rank: rv.rk, wrath: rv.wr ?? 0, wounds: rv.wd ?? 0, lessons: rv.ad ?? 0, weak: rv.wq ?? -1, dread: rv.dr === 1 };
}

/**
 * A page's word of what its held revenant `i` did at no health (`fate`): `k` 1 it rose for a last stand, with `rk`
 * its rank as it is now, or `k` 2 it knelt. Null for any other shape.
 * @returns {{ i: number, k: 1|2, rank?: number }|null}
 */
export function readGsFate(/** @type {any} */ frame) {
  if (!frame || !encounterNumber(frame.i) || (frame.k !== 1 && frame.k !== 2)) return null;
  if (frame.rk != null && !(count(frame.rk) && frame.rk >= 1 && frame.rk <= GS_REV_RANK_MAX)) return null;
  return { i: frame.i, k: frame.k, ...(frame.rk != null ? { rank: frame.rk } : {}) };
}

/**
 * A page's word that its held foe `i` took a revenant's name as it stood (`named`): `rv` the name's terms, as an
 * ask names them with `nm` 1 (readGsRevenant). Null for any other shape.
 * @returns {{ i: number, revenant: any }|null}
 */
export function readGsNamed(/** @type {any} */ frame) {
  if (!frame || !encounterNumber(frame.i)) return null;
  const revenant = readGsRevenant(frame);
  return revenant?.named === true ? { i: frame.i, revenant } : null;
}

/** Whether `n` numbers one of a room's encounters. */
const encounterNumber = (/** @type {unknown} */ n) => count(n) && /** @type {number} */ (n) >= 1 && /** @type {number} */ (n) <= FOE_SEQ_MAX;
/** The most led foes one `led` report names. */
export const GS_LED_MAX = 16;
/**
 * A page's report of where the led foes it asked for stand (`led`): `f` lists each as [its number among the room's
 * encounters, x, y, z, facing]. A led foe stands in a room the server has no walls for, so its page moves it. Null
 * for any other shape.
 * @returns {{ i: number, p: number[], y: number }[]|null}
 */
export function readGsLed(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.f) || frame.f.length < 1 || frame.f.length > GS_LED_MAX) return null;
  const out = [];
  for (const r of frame.f) {
    if (!Array.isArray(r) || r.length !== 5 || !encounterNumber(r[0])) return null;
    if (!r.slice(1).every((c) => finite(c) && Math.abs(c) < COORD_MAX)) return null;
    out.push({ i: r[0], p: [r[1], r[2], r[3]], y: r[4] });
  }
  return out;
}

/**
 * A staff member's word to the server that counts its health: `heal` (its /heal ran) or `god`, on or off. Null for
 * any other shape. The server takes it only from a seat whose token names it staff.
 * @returns {{ k: 'heal' } | { k: 'god', on: boolean } | null}
 */
export function readGsStaff(/** @type {any} */ frame) {
  if (frame?.k === 'heal') return { k: 'heal' };
  if (frame?.k === 'god' && (frame.on === 0 || frame.on === 1)) return { k: 'god', on: frame.on === 1 };
  return null;
}

/** The longest name a staff pull names its player by: a character's name as the relay reads one. */
export const GS_PULL_NAME_MAX = 64;
/**
 * A staff member's word that it brings a player to where it stands (`pull`), as its page asks the relay to: the player
 * by its relay id `id`, its account `a` or its name `nm`, one of the three. Null for any other shape.
 */
export function readGsPull(/** @type {any} */ frame) {
  const named = ['id', 'a', 'nm'].filter((k) => frame?.[k] != null);
  if (named.length !== 1) return null;
  const v = frame[named[0]];
  if (typeof v !== 'string' || !v.trim() || v.length > GS_PULL_NAME_MAX || /[\x00-\x1f\x7f]/.test(v)) return null;
  return { [named[0]]: v };
}

/** A page's word that it took down led foe `i`, which it had asked for (`gone`), or null for any other shape. */
export function readGsGone(/** @type {any} */ frame) {
  return frame && encounterNumber(frame.i) ? { i: frame.i } : null;
}

/** A page's word that led foe `i`'s blow at its player came due (`swing`), or null for any other shape. */
export function readGsSwing(/** @type {any} */ frame) {
  if (frame?.fo != null) return readGsSwingOn(frame);
  if (frame?.at != null) return readGsSwingAt(frame);
  return frame && encounterNumber(frame.i) ? { i: frame.i } : null;
}

/** A `swing` that names its target (`at`): led foe `i`'s blow at another held foe of the room came due, or with
 *  `sh` 1 its shaft met that foe. A foe swings at no copy of itself. Null for any other shape. */
function readGsSwingAt(/** @type {any} */ frame) {
  if (!encounterNumber(frame.i) || !encounterNumber(frame.at) || frame.at === frame.i) return null;
  if (frame.sh != null && frame.sh !== 1) return null;
  return { i: frame.i, at: frame.at, ...(frame.sh === 1 ? { shaft: /** @type {true} */ (true) } : {}) };
}

/** Whether `frame.fo` names one of the server's own foes, as a `hit` names one by `i` (`xs` a rest's encounter). */
const servedFoeOn = (/** @type {any} */ frame) => servedFoe({ i: frame.fo, xs: frame.xs });

/** A `swing` at one of the server's own foes (`fo`, with `xs` a rest's encounter): led foe `i`'s blow at it came
 *  due, or with `sh` 1 its shaft met it. It names no `at`. Null for any other shape. */
function readGsSwingOn(/** @type {any} */ frame) {
  if (!encounterNumber(frame.i) || frame.at != null || !servedFoeOn(frame)) return null;
  if (frame.sh != null && frame.sh !== 1) return null;
  return { i: frame.i, fo: frame.fo, ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}), ...(frame.sh === 1 ? { shaft: /** @type {true} */ (true) } : {}) };
}

/**
 * The server's verdict on a held foe's blow at another held foe, as the page that asked for it takes it (`maul`):
 * the swinger `i`, the struck foe `at`, `d` the damage that reached its health (0 a miss) and `far` a blow that did
 * not reach. Null for anything malformed.
 * @returns {{ i: number, at: number, d: number, far: boolean }|null}
 */
export function readGsMaul(/** @type {any} */ frame) {
  // one between a held foe and one of the server's own names the held one once (readGsMaulOn)
  if (frame?.fo != null) return /** @type {any} */ (readGsMaulOn(frame));
  if (!frame || !encounterNumber(frame.i) || !encounterNumber(frame.at) || frame.at === frame.i) return null;
  if (!(finite(frame.d) && frame.d >= 0)) return null;
  return { i: frame.i, at: frame.at, d: Math.min(GS_HIT_DMG_MAX, frame.d), far: frame.far === 1 };
}

/**
 * A `maul` between a held foe and one of the server's own (`fo`, with `xs` a rest's encounter): with `i` the held
 * foe struck it, with `at` it struck the held foe. The frame names one of the two, never both.
 * @returns {{ i?: number, at?: number, fo: number, xs: boolean, d: number, far: boolean }|null}
 */
function readGsMaulOn(/** @type {any} */ frame) {
  if (!servedFoeOn(frame) || (frame.i == null) === (frame.at == null)) return null;
  const held = frame.i != null ? { i: frame.i } : { at: frame.at };
  if (!encounterNumber(held.i ?? held.at) || !(finite(frame.d) && frame.d >= 0)) return null;
  return { ...held, fo: frame.fo, xs: frame.xs === 1, d: Math.min(GS_HIT_DMG_MAX, frame.d), far: frame.far === 1 };
}

/** A cast's number on a `cast` and on its verdicts: none, or 0 to GS_CAST_N_MAX. */
const castNumber = (/** @type {unknown} */ n) => n == null || (count(n) && /** @type {number} */ (n) <= GS_CAST_N_MAX);
/** A swing's number on a `hit` and on its verdict: none, or 1 to 65535. */
const swingNumber = (/** @type {unknown} */ q) => q == null || (count(q) && /** @type {number} */ (q) >= 1 && /** @type {number} */ (q) <= 0xffff);
/** A verdict's strike spells' damage (`ss`): none, or up to GS_STRIKE_SPELLS_MAX numbers, each above 0 and at most GS_HIT_DMG_MAX. */
const strikeDamages = (/** @type {unknown} */ ss) =>
  ss == null || (Array.isArray(ss) && ss.length >= 1 && ss.length <= GS_STRIKE_SPELLS_MAX && ss.every((damage) => finite(damage) && damage > 0 && damage <= GS_HIT_DMG_MAX));

/**
 * The server's verdict on this player's blow: the foe `i` (`xs`: a rest's encounter), `d` the damage that reached its
 * health (0 a miss; the damage rolled where the blow's own strike spell felled the foe), `no` a blow refused, `pz` the
 * blade's dose spent, and `q` the `hit`'s number, `sh` the `shot`'s or `sp` the `cast`'s. The roll may say `cr`, its
 * critical strike, `bs`, its backstab, and `ss` what each of the weapon's strike spells took. A hit of a technique that
 * acts by itself names no number: `zh` 1 is its first on that foe, and 2 a later one. Null for anything malformed.
 * @returns {{ i: number, d: number, no: boolean, pz: boolean, q: number|null, sh: number|null, sp: number|null, zh?: 1|2, xs?: true, cr?: true, bs?: true, ss?: number[] }|null}
 */
export function readGsBlow(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !swingNumber(frame.q) || !swingNumber(frame.sh) || !castNumber(frame.sp) || !(finite(frame.d) && frame.d >= 0)) return null;
  if (!strikeDamages(frame.ss) || !(frame.zh == null || frame.zh === 1 || frame.zh === 2)) return null;
  const said = { ...(frame.cr === 1 ? { cr: /** @type {true} */ (true) } : {}), ...(frame.bs === 1 ? { bs: /** @type {true} */ (true) } : {}), ...(frame.ss != null ? { ss: [...frame.ss] } : {}) };
  return { i: frame.i, d: frame.d, no: frame.no === 1, pz: frame.pz === 1, q: frame.q ?? null, sh: frame.sh ?? null, sp: frame.sp ?? null, ...(frame.zh != null ? { zh: frame.zh } : {}), ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}), ...said };
}

/** The longest power name a follow-up's number is told with. */
export const GS_FOLLOW_UP_WORD_MAX = 40;

/**
 * A power's own blow of this player's that the server rolled on its foe `i` (`fu`): `d` what it took, shown as the
 * page's own follow-up is, tagged with the power's name `w`. Null for anything malformed.
 * @returns {{ i: number, d: number, w: string, xs?: true }|null}
 */
export function readGsFollowUp(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !(finite(frame.d) && frame.d > 0 && frame.d <= GS_HIT_DMG_MAX)) return null;
  if (typeof frame.w !== 'string' || !frame.w || frame.w.length > GS_FOLLOW_UP_WORD_MAX) return null;
  return { i: frame.i, d: frame.d, w: frame.w, ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}) };
}

/**
 * The server's word on this player's cast `n`, as the client takes it: `c` the magicka it took off its count for the
 * cast (0 for an item's, and for one refused), `m` its count after where it keeps one, and `no` a cast it refused,
 * which lands nothing. Null for anything malformed.
 * @returns {{ n: number, c: number, m: number|null, no: boolean }|null}
 */
export function readGsSpell(/** @type {any} */ frame) {
  const amount = (/** @type {unknown} */ v) => finite(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) < GS_VIT_MOST;
  if (!frame || frame.n == null || !castNumber(frame.n) || !amount(frame.c) || !(frame.m == null || amount(frame.m))) return null;
  return { n: frame.n, c: frame.c, m: frame.m ?? null, no: frame.no === 1 };
}

/** The game files a dungeon's shape and its loot are read from. The server marks its copy of each for a page to check. */
export const GS_MARKED_FILES = Object.freeze(['MAPS.BSA', 'BLOCKS.BSA', 'ARCH3D.BSA', 'MAGIC.DEF', 'SPELLS.STD']);
/** A file's mark: the first sixteen hex digits of its bytes' SHA-256. */
const GS_FILE_MARK = /^[0-9a-f]{16}$/;

/**
 * The server's `files` frame as the client takes it: `gf`, each marked file's name and the mark of the server's copy.
 * Null for anything malformed.
 * @returns {[string, string][]|null}
 */
export function readGsFiles(/** @type {any} */ frame) {
  const list = frame?.gf;
  if (!Array.isArray(list) || list.length > GS_MARKED_FILES.length) return null;
  /** @type {[string, string][]} */
  const out = [];
  for (const pair of list) {
    if (!Array.isArray(pair) || pair.length !== 2 || !GS_MARKED_FILES.includes(pair[0]) || typeof pair[1] !== 'string' || !GS_FILE_MARK.test(pair[1])) return null;
    out.push([pair[0], pair[1]]);
  }
  return out;
}

/**
 * A client's `gfx` frame as the server takes it: `f`, the marked files whose copy on the page is not the server's.
 * Null for anything malformed.
 * @returns {string[]|null}
 */
export function readGsFilesDiffer(/** @type {any} */ frame) {
  const list = frame?.f;
  if (!Array.isArray(list) || !list.length || list.length > GS_MARKED_FILES.length) return null;
  return list.every((name) => GS_MARKED_FILES.includes(name)) && new Set(list).size === list.length ? list.slice() : null;
}

/** The skills' ids run below this (skills.js SKILL_COUNT). */
export const GS_SKILL_IDS = 35;

/**
 * A foe a language check calmed, as the server's `calm` frame tells the seat that talked it down: the foe `i` (with
 * `xs` a rest's encounter), its kind `m` and the language skill `s`. Null for anything malformed.
 * @returns {{ i: number, m: number, s: number, xs?: true }|null}
 */
export function readGsCalm(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !count(frame.m) || frame.m > FOE_TYPE_MAX || !count(frame.s) || frame.s >= GS_SKILL_IDS) return null;
  return { i: frame.i, m: frame.m, s: frame.s, ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}) };
}

/**
 * A companion's swing at one of the server's foes, as a client's `ally` frame carries it: the foe `i` (with `xs` a
 * rest's encounter), the companion's number on its owner's own lane `n`, its species `m` and its feet `f`. It carries
 * no damage: the server rolls the blow from the species. Null for anything malformed.
 * @returns {{ i: number, n: number, m: number, f: number[], xs?: true }|null}
 */
export function readGsAlly(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !count(frame.n) || frame.n < 1 || frame.n > FOE_SEQ_MAX) return null;
  if (!count(frame.m) || frame.m > FOE_TYPE_MAX) return null;
  if (!Array.isArray(frame.f) || frame.f.length !== 3 || !frame.f.every((axis) => finite(axis) && Math.abs(axis) < COORD_MAX)) return null;
  return { i: frame.i, n: frame.n, m: frame.m, f: frame.f.slice(), ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}) };
}

/**
 * An `ally` frame as the server reads it: a swing (readGsAlly), or with `sh` 1 the companion's shaft that met the
 * foe, or with `sp` a spell of its kind's (its index in SPELLS.STD) whose area met it. Never both. `rv` is the id of a
 * sworn revenant's record, which the server reads its strength from; a crew hand has none. Still no damage.
 * @returns {{ i: number, n: number, m: number, f: number[], xs?: true, sh?: true, sp?: number, rv?: string }|null}
 */
export function readGsAllyBlow(/** @type {any} */ frame) {
  const blow = readGsAlly(frame);
  if (!blow || (frame.sh != null && frame.sh !== 1) || (frame.sh != null && frame.sp != null)) return null;
  if (frame.sp != null && !(count(frame.sp) && frame.sp < GS_SPELL_INDEX_MAX)) return null;
  if (frame.rv != null && !revenantIdOk(frame.rv)) return null;
  return { ...blow, ...(frame.sh === 1 ? { sh: /** @type {true} */ (true) } : {}), ...(frame.sp != null ? { sp: frame.sp } : {}), ...(frame.rv != null ? { rv: frame.rv } : {}) };
}

/** The most held foes one held foe's spell names (`fcast` `on`): an area's sphere, crowded. */
export const GS_FOE_CAST_ON_MAX = 16;

/**
 * A held foe's spell, as the page that leads it tells it (`fcast`): caster `i`, its spell `sp` by its index in
 * SPELLS.STD, and the held foes `on` its area met. With `rf` the spell turned back onto its caster, 1 off this
 * player's Spell Reflection and 2 off the gem of Reflect, and it names none. With `ab` 1 this player's Spell Absorption drank it, and it names the
 * held foes its area met besides, if any. With `me` 1 the caster cast it on itself, and it names none. The server
 * lands it from its own copy's spells. Null when malformed.
 * @returns {{ i: number, sp: number, on: number[], rf?: 1|2, ab?: true, me?: true }|null}
 */
export function readGsFoeCast(/** @type {any} */ frame) {
  if (!frame || !encounterNumber(frame.i) || !(count(frame.sp) && frame.sp < GS_SPELL_INDEX_MAX)) return null;
  if (frame.rf != null && frame.rf !== 1 && frame.rf !== 2) return null;
  const on = frame.on ?? [];
  if (!Array.isArray(on) || on.length > GS_FOE_CAST_ON_MAX || !on.every((i) => encounterNumber(i) && i !== frame.i) || new Set(on).size !== on.length) return null;
  if (frame.rf != null && on.length) return null;
  // `me` 1: a spell the caster cast on itself, a heal among them, which names no other foe, turned off nobody and
  // was drunk by nobody
  if (frame.me != null && !(frame.me === 1 && !on.length && frame.rf == null && frame.ab == null)) return null;
  if (frame.me === 1) return { i: frame.i, sp: frame.sp, on: [], me: /** @type {true} */ (true) };
  if (frame.ab != null && (frame.ab !== 1 || frame.rf != null)) return null;
  if (frame.ab === 1) return { i: frame.i, sp: frame.sp, on: on.slice(), ab: /** @type {true} */ (true) };
  return { i: frame.i, sp: frame.sp, on: on.slice(), ...(frame.rf ? { rf: /** @type {1|2} */ (frame.rf) } : {}) };
}

/** A rider's charge into held foe `i` (`charge`): the page names the foe its mount ran into, and the server rolls the blow. Null when malformed. */
export const readGsCharge = (/** @type {any} */ frame) => (frame && encounterNumber(frame.i) ? { i: frame.i } : null);

const uint32 = (/** @type {unknown} */ value) => Number.isInteger(value) && /** @type {number} */ (value) >= 0 && /** @type {number} */ (value) <= 0xffffffff;

/** The numbers of an effect that say what it does, which a spell's key reads, in the order a carried effect lists them. */
export const SPELL_EFFECT_KEYS = Object.freeze(['type', 'subType', 'durationBase', 'durationMod', 'durationPerLevel', 'chanceBase', 'chanceMod', 'chancePerLevel', 'magnitudeBaseLow', 'magnitudeBaseHigh', 'magnitudeLevelBase', 'magnitudeLevelHigh', 'magnitudePerLevel']);
/** The most real effects a carried spell holds: the spell maker's most. */
export const GS_CARRIED_EFFECTS_MAX = 3;
/** The most a carried effect's number may read. The server holds each to the spell maker's own limits. */
const CARRIED_NUMBER_MAX = 0xffff;
/** The most a `gain` frame gives back: past any Transfer's caster half. */
export const GS_GAIN_MAX = 1_000_000;
/** The highest round of Titan's Mending a `gain` frame may name: past the power's own rounds, so a record may grow them. */
export const GS_MENDING_ROUND_MAX = 8;
/** What a foe's spell leaves on a seat that its page is told of: the code a frame carries, by the effect's kind. */
export const GS_LINGER = Object.freeze({ paralyze: 1, silenced: 2, continuousDamageFatigue: 3 });
/** The bits of a landed spell's word (`sv.o`), for the line the page says. `held`: the seat is paralysed. */
export const GS_SPELL_WORD = Object.freeze({ saved: 1, resisted: 2, absorbed: 4, reflected: 8, failed: 16, held: 32 });
/** The most rounds a frame says an effect has left, and the most magicka or fatigue one landing or round takes. */
export const GS_FX_ROUNDS_MAX = 100_000;
export const GS_FX_POOL_MAX = 1_000_000;

/**
 * A spell's key: an FNV-1a hash of what it does (its range, its element and each real effect's numbers), the same
 * on the client and on the server for the same spell. A cast names its spell by its place in the book and this key,
 * so a book that changed since its record was saved still finds the spell, or refuses it.
 * @param {any} spell @returns {number}
 */
export function spellKey(spell) {
  let hash = 0x811c9dc5;
  const mix = (/** @type {unknown} */ value) => {
    const text = `${value ?? ''};`;
    for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  };
  mix(spell?.rangeType);
  mix(spell?.element);
  for (const e of Array.isArray(spell?.effects) ? spell.effects : []) {
    if (!e || !(e.type >= 0)) continue;
    for (const k of SPELL_EFFECT_KEYS) mix(e[k]);
  }
  return hash >>> 0;
}

/**
 * A spell's name in `book` as a cast on a body the server rolls says it: its place (the first with its key, where the
 * very spell is not there) and its key. Null when the book holds none with its key.
 * @param {any} sp @param {any} book @returns {[number, number] | null}
 */
export function bookSpellName(sp, book) {
  if (!sp || !Array.isArray(book)) return null;
  const key = spellKey(sp);
  let at = book.indexOf(sp);
  if (at < 0) at = book.findIndex((o) => o && spellKey(o) === key);
  return at >= 0 ? [at, key] : null;
}

/**
 * @typedef {{ rangeType: number, element: number, effects: object[] }} GsCarried
 * A made spell a cast carries: its range, its element and its real effects.
 */

/** A cast's `m` part (`{ r, e, f }`: the range, the element, each real effect's numbers in SPELL_EFFECT_KEYS order), or null. */
function readCarried(/** @type {any} */ part) {
  if (!part || typeof part !== 'object' || !(count(part.r) && part.r <= 4) || !(count(part.e) && part.e <= 4)) return null;
  if (!Array.isArray(part.f) || part.f.length < 1 || part.f.length > GS_CARRIED_EFFECTS_MAX) return null;
  const effects = [];
  for (const row of part.f) {
    if (!Array.isArray(row) || row.length !== SPELL_EFFECT_KEYS.length || !row.every((n) => Number.isInteger(n) && Math.abs(n) <= CARRIED_NUMBER_MAX)) return null;
    effects.push(Object.fromEntries(SPELL_EFFECT_KEYS.map((key, i) => [key, row[i]])));
  }
  return /** @type {GsCarried} */ ({ rangeType: part.r, element: part.e, effects });
}

/**
 * What a cast frame carries of its spell, for a server whose record may not hold it yet: a stock spell's index `s`,
 * else a made spell's numbers `m`. Empty for a spell the frame cannot carry.
 * @returns {{ s?: number, m?: { r: number, e: number, f: number[][] } }}
 */
export function carriedPart(/** @type {any} */ spell) {
  if (!spell) return {};
  if (count(spell.index) && spell.index < GS_SPELL_INDEX_MAX && !spell.custom) return { s: spell.index };
  const effects = Array.isArray(spell.effects) ? spell.effects.filter((e) => e && e.type >= 0) : [];
  const made = { r: spell.rangeType, e: spell.element, f: effects.map((e) => SPELL_EFFECT_KEYS.map((key) => e[key])) };
  return readCarried(made) ? { m: made } : {};
}

/** No pack holds this many pieces. */
export const GS_PACK_MAX = 0xffff;
/** A valuable piece's id (itemLaw.js ITEM_UID_RE). */
const ITEM_ID = /^[0-9a-f]{16}$/;

/**
 * @typedef {{ u: string, s: number } | { p: number, s: number }} GsUsed
 * The piece an item's cast came from: `u` its id, or `p` its place in the pack when it has none, and `s` the spell its
 * Cast When Used enchantment casts.
 */

/** A used item's `it` part: its id, else its place in `items`, and its spell's index. Null for a piece not in the pack. */
export function usedPart(/** @type {any[]|null|undefined} */ items, /** @type {any} */ item, /** @type {any} */ spell) {
  if (!item || !(count(spell?.index) && spell.index < GS_SPELL_INDEX_MAX)) return null;
  if (typeof item.uid === 'string' && ITEM_ID.test(item.uid)) return { u: item.uid, s: spell.index };
  const place = Array.isArray(items) ? items.indexOf(item) : -1;
  return place >= 0 && place < GS_PACK_MAX ? { p: place, s: spell.index } : null;
}

/** A cast's `it` part as the server takes it, or null: an id or a place, never both, and the spell's index. @returns {GsUsed|null} */
function readUsed(/** @type {any} */ part) {
  if (!part || typeof part !== 'object' || !(count(part.s) && part.s < GS_SPELL_INDEX_MAX) || (part.u == null) === (part.p == null)) return null;
  if (part.u != null) return typeof part.u === 'string' && ITEM_ID.test(part.u) ? { u: part.u, s: part.s } : null;
  return count(part.p) && part.p < GS_PACK_MAX ? { p: part.p, s: part.s } : null;
}

/**
 * @typedef {{ n: number, k?: number, h: number, e: number[]|null, d: number[], o?: true, s?: number, m?: GsCarried, it?: GsUsed, a?: string, rz?: true, on?: number[] }} GsCast
 * A spell this player released, as its `cast` frame carries it: its number `n`, its place `k` in the book and its key
 * `h` (spellKey), the eye `e` and the aim `d`, made a unit here. `o`: a touch met a body the server does not run. A
 * spell newer than the record rides the frame (carriedPart): `s` a stock spell's index, or `m` a made spell. An
 * item's spell names its piece, `it`, in their place. `a`: the party mate a gift went to, which lands on no foe.
 */

/** A `cast` frame as the server takes it, or null for anything malformed. @returns {GsCast|null} */
export function readGsCast(/** @type {any} */ frame) {
  // an item's missile its page flew where the server has no ground names the held foes it reached, as a book's does
  if (frame?.it != null && frame.on != null) return readItemReached(frame);
  if (!frame || !count(frame.n) || frame.n > GS_CAST_N_MAX || !uint32(frame.h)) return null;
  const it = frame.it == null ? null : readUsed(frame.it);
  if (frame.it != null && (!it || frame.k != null || frame.s != null || frame.m != null)) return null;
  if (!it && !(count(frame.k) && frame.k < GS_BOOK_MAX)) return null;
  const aim = frame.d;
  if (!Array.isArray(aim) || aim.length !== 3 || !aim.every(finite)) return null;
  const len = Math.hypot(aim[0], aim[1], aim[2]);
  if (!(len > 0.5 && len < 1.5)) return null;
  const e = frame.e;
  if (e != null && !(Array.isArray(e) && e.length === 3 && e.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX))) return null;
  if (frame.o != null && frame.o !== 1) return null;
  if (frame.s != null && (frame.m != null || !(count(frame.s) && frame.s < GS_SPELL_INDEX_MAX))) return null;
  const made = frame.m == null ? null : readCarried(frame.m);
  if (frame.m != null && !made) return null;
  if (frame.a != null && !whoIdOf({ id: frame.a })) return null;
  // `rz`: a Resurrect cast at a fallen mate's body, so the server knows who may rise beside its caster
  if (frame.rz != null && frame.rz !== 1) return null;
  // `on`: the held foes a missile reached where the server has no ground to fly it over, each once
  const on = frame.on;
  const reached = on == null || (Array.isArray(on) && on.length >= 1 && on.length <= GS_CAST_ON_MAX && on.every((i) => count(i) && i <= GS_LOOT_NUMBER_MAX) && new Set(on).size === on.length);
  if (!reached || (on != null && (frame.a != null || frame.o != null || it))) return null;
  /** @type {GsCast} */
  const cast = { n: frame.n, ...(it ? { it } : { k: frame.k }), h: frame.h, e: e ? e.slice() : null, d: [aim[0] / len, aim[1] / len, aim[2] / len] };
  if (frame.o === 1) cast.o = true;
  if (frame.s != null) cast.s = frame.s;
  if (made) cast.m = made;
  if (frame.a != null) cast.a = frame.a;
  if (frame.rz === 1) cast.rz = true;
  if (on != null) cast.on = on.slice();
  return cast;
}

/**
 * A `cast` frame of an item's missile that reached held foes (`it` with `on`), or null. It is read as a book's cast
 * is, then names its piece in the book place's stead: the server finds the spell on the piece, never in the book.
 * @returns {GsCast|null}
 */
function readItemReached(/** @type {any} */ frame) {
  const it = readUsed(frame.it);
  if (!it || frame.k != null || frame.s != null || frame.m != null) return null;
  const read = readGsCast({ ...frame, it: undefined, k: 0 });
  if (!read) return null;
  const { k: _place, ...cast } = read;
  return { ...cast, it };
}

/** The paths whose signature rider lands a bundle on its caster (arcanePowers.js riderBundle), as a `gain` names one. */
export const GS_RIDERS = Object.freeze(['battlemage', 'trickster', 'shadowcaster']);

/**
 * A `gain` frame as the client takes it: what this player's spell gave back, or a vampiric blade's blow healed, `h`
 * health, `f` fatigue and `m` magicka, and `r` the path whose rider lands its bundle on this player, `rn` its
 * magnitude. `mr` names the round of Titan's Mending whose heal `h` is (0 for none). Null for anything malformed.
 * @returns {{ h: number, f: number, m: number, r: string|null, rn: number, mr: number }|null}
 */
export function readGsGain(/** @type {any} */ frame) {
  const amount = (/** @type {unknown} */ value) => value == null || (count(value) && /** @type {number} */ (value) <= GS_GAIN_MAX);
  if (!frame || !amount(frame.h) || !amount(frame.f) || !amount(frame.m) || !amount(frame.rn)) return null;
  if (frame.r != null && !GS_RIDERS.includes(frame.r)) return null;
  if (frame.rn != null && frame.r == null) return null;
  if (frame.mr != null && !(count(frame.mr) && frame.mr >= 1 && frame.mr <= GS_MENDING_ROUND_MAX && frame.h > 0)) return null;
  if (frame.h == null && frame.f == null && frame.m == null && frame.r == null) return null;
  return { h: frame.h ?? 0, f: frame.f ?? 0, m: frame.m ?? 0, r: frame.r ?? null, rn: frame.rn ?? 0, mr: frame.mr ?? 0 };
}

/**
 * A `gift` frame as the server takes it: the release of cast `n` (a touch, an area, a missile or its blast) reached the
 * players of relay ids `as`, each named once. Null for anything malformed.
 * @returns {{ n: number, as: string[] }|null}
 */
export function readGsGift(/** @type {any} */ frame) {
  if (!frame || !count(frame.n) || frame.n > GS_CAST_N_MAX) return null;
  const mates = frame.as;
  if (!Array.isArray(mates) || !mates.length || mates.length > GS_GIFT_MATES_MAX) return null;
  if (!mates.every((id) => whoIdOf({ id })) || new Set(mates).size !== mates.length) return null;
  return { n: frame.n, as: mates.slice() };
}

/**
 * A `reflect` frame as the server takes it: this player turned the spell `sp` of foe `i` (`xs`: a rest's encounter)
 * back at it, the spell a `harm` frame named. Null for anything malformed.
 * @returns {{ i: number, sp: number, xs?: true }|null}
 */
export function readGsReflect(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame) || !(count(frame.sp) && frame.sp < GS_SPELL_INDEX_MAX)) return null;
  return { i: frame.i, sp: frame.sp, ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}) };
}

/**
 * @typedef {{ id: string, centre?: number[], shafts?: number, turn?: number, conjured?: number, volley?: number, place?: number }} GsShotTechnique
 * The technique a loose is: its id, and for a Volley the disc's centre, its shafts, the turn they fall at and which
 * of them were conjured, one bit a shaft. A Volley's shaft that met a held foe carries no disc: it names its Volley
 * by the page's number for it (`volley`) and its own place among the Volley's shafts (`place`).
 */

/** A shot's technique part as the server takes it, or null for anything malformed. @returns {GsShotTechnique|null} */
function readShotTechnique(/** @type {any} */ part) {
  if (!part || typeof part !== 'object' || typeof part.i !== 'string' || !part.i || part.i.length > SHOT_TECHNIQUE_ID_MAX) return null;
  if (part.c == null && part.v == null) return part.n == null && part.r == null && part.m == null && part.k == null ? { id: part.i } : null;
  if (!count(part.n) || part.n < 1 || part.n > GS_SHOT_SHAFTS_MAX) return null;
  if (!count(part.m) || part.m >= 2 ** part.n) return null;
  if (part.c == null) {
    if (part.r != null || !count(part.v) || part.v < 1 || part.v > GS_SHOT_ID_MAX || !count(part.k) || part.k >= part.n) return null;
    return { id: part.i, shafts: part.n, conjured: part.m, volley: part.v, place: part.k };
  }
  if (part.v != null || part.k != null) return null;
  if (!Array.isArray(part.c) || part.c.length !== 3 || !part.c.every((axis) => finite(axis) && Math.abs(axis) < COORD_MAX)) return null;
  if (!finite(part.r) || part.r < 0 || part.r > 1) return null;
  return { id: part.i, centre: part.c.slice(), shafts: part.n, turn: part.r, conjured: part.m };
}

/**
 * @typedef {{ n: number, from: number[], dir: number[], drawMs: number, weapon: [number, number], summoned: boolean, offHand?: boolean, technique?: GsShotTechnique, on?: number }} GsShot
 * A shot a client loosed while the server runs its dungeon's foes: its number `n`, the point it left from, its unit
 * aim, how long the bow was drawn, the bow as `[template, material]`, whether the arrow was conjured, whether it left
 * the off hand of a pair (`oh`), and the technique it is, if any.
 */

/** A `shot` frame as the server takes it, or null for anything malformed. The server judges every part it reads. @returns {GsShot|null} */
export function readGsShot(/** @type {any} */ frame) {
  if (!frame || !count(frame.n) || frame.n < 1 || frame.n > GS_SHOT_ID_MAX) return null;
  if (!Array.isArray(frame.o) || frame.o.length !== 3 || !frame.o.every((axis) => finite(axis) && Math.abs(axis) < COORD_MAX)) return null;
  if (!Array.isArray(frame.d) || frame.d.length !== 3 || !frame.d.every(finite)) return null;
  const len = Math.hypot(frame.d[0], frame.d[1], frame.d[2]);
  if (Math.abs(len - 1) > AIM_LENGTH_SLACK) return null;
  if (!finite(frame.dr) || frame.dr < 0) return null;
  const w = frame.w;
  if (!Array.isArray(w) || w.length !== 2 || !count(w[0]) || w[0] > SHOT_TEMPLATE_MAX || !count(w[1]) || w[1] > SHOT_MATERIAL_MAX) return null;
  const technique = frame.tc == null ? null : readShotTechnique(frame.tc);
  if (frame.tc != null && !technique) return null;
  // `on`: the held foe a shaft met, where the server has no ground to fly one over; never a Volley's fall, and
  // always with a Volley's shaft that names its place
  if (frame.on != null && (!count(frame.on) || frame.on > GS_LOOT_NUMBER_MAX || technique?.centre)) return null;
  if (frame.on == null && technique?.volley != null) return null;
  const dir = [frame.d[0] / len, frame.d[1] / len, frame.d[2] / len];
  /** @type {GsShot} */
  const shot = { n: frame.n, from: frame.o.slice(), dir, drawMs: Math.min(GS_SHOT_DRAW_MS_MAX, frame.dr), weapon: /** @type {[number, number]} */ ([w[0], w[1]]), summoned: frame.s === 1 };
  if (frame.oh === 1) shot.offHand = true;
  if (frame.on != null) shot.on = frame.on;
  return technique ? { ...shot, technique } : shot;
}

/**
 * A rest's ask for its encounter, as a client's `rest` frame carries it (`rs`, the act frame's own), read as a room's
 * host reads the same ask. Null for anything malformed; a species no table gives is the server's to refuse.
 */
export const readGsRest = (/** @type {any} */ frame) => (frame && typeof frame === 'object' ? readRestAsk(frame.rs) : null);

/** The containers whose loot a game server judges: a layout pile, a layout body, a rest encounter's body. Its number
 *  has the dungeon's own bound (dungeonContext.js LOOT_KEY_RE), five digits: GS_LOOT_NUMBER_MAX. */
const GS_LOOT_KEY = /^(loot|corpse|enc):(0|[1-9]\d{0,4})$/;
/** The most a container's number may be, so the most rest encounters a room the server runs numbers. */
export const GS_LOOT_NUMBER_MAX = 99_999;
const lootKeyOk = (/** @type {unknown} */ k) => GS_LOOT_KEY.test(String(k));
/** A bonus's signature (roomLoot.js baseSignature), and a granted piece's id (grantUid.js). */
const GS_SIGNATURE = /^[0-9a-z]{1,16}$/;
const GS_UID = /^[0-9a-f]{16}$/;
/** Why the server refused a claim, as its `loot` frame says it: one of the server's own short words. */
const GS_LOOT_WHY = /^[a-z]{2,12}$/;
/** The most words, the most bonus lists, the most pieces' ids and the most refusals one `loot` frame carries. */
export const GS_LOOT_WORDS_MAX = 64;
/** The most containers' own lists one `loot` frame carries: a list is its pieces whole, so a frame holds fewer. */
export const GS_LOOT_BASES_A_FRAME = 16;

/**
 * A client's `claim` frame: the room word `w` it would have said to the relay's host (roomLoot.js claimWord), read by
 * the room's own reader, with `bq` its claims on its own bonus (`{ id, bp, n, tm, bh? }`, `bp` the bonus's place and
 * `bh` the signature of the bonus it is a place of). A word with no claims is an open. Null for anything malformed or
 * for a container the server does not judge.
 */
export function readGsClaim(/** @type {any} */ frame) {
  const rec = frame?.w;
  if (!rec || typeof rec !== 'object' || typeof rec.k !== 'string' || !GS_LOOT_KEY.test(rec.k)) return null;
  const word = validRoomWord(rec);
  if (!word) return null;
  const bonusClaims = [];
  if (rec.bq !== undefined) {
    if (!Array.isArray(rec.bq) || rec.bq.length > ROOM_CLAIMS_MAX) return null;
    for (const claim of rec.bq) {
      if (!claim || !validRoomId(claim.id) || !count(claim.bp) || claim.bp >= LOOT_LIST_MAX) return null;
      if (!Number.isInteger(claim.n) || claim.n < 1 || claim.n > LOOT_STACK_MAX) return null;
      if (claim.bh !== undefined && (typeof claim.bh !== 'string' || !GS_SIGNATURE.test(claim.bh))) return null;
      bonusClaims.push({ id: claim.id, bp: claim.bp, n: claim.n, tm: finite(claim.tm) ? claim.tm : 0, ...(claim.bh !== undefined ? { bh: claim.bh } : {}) });
    }
  }
  return { k: rec.k, ...word, bq: bonusClaims };
}

/**
 * The server's `loot` frame as the client takes it: `l` the room's words about the containers it judges, each landed
 * as the room host's word is; `b` this player's own bonus lists (`[canon, g, pieces, h]`, `pieces` at the counts left
 * and `h` the signature the bonus was rolled with); `u` the ids of the pieces granted this player (`[claim, uid]`);
 * `s` the containers' own lists as the server rolled them (`[canon, g, pieces, h]`), which this client shows; `n` why
 * it refused this player's claims (`[claim, why]`). A malformed entry is left out. Null for parts that are not lists, or too long.
 * @returns {{ l: any[], b: GsLootRow[], u: [string, string][], s: (GsLootRow & { h: string })[], n: [string, string][] } | null}
 */
export function readGsLoot(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.l) || frame.l.length > GS_LOOT_WORDS_MAX) return null;
  const rows = frame.b ?? [];
  const uids = frame.u ?? [];
  const lists = frame.s ?? [];
  const whys = frame.n ?? [];
  if (!Array.isArray(rows) || rows.length > GS_LOOT_WORDS_MAX || !Array.isArray(uids) || uids.length > GS_LOOT_WORDS_MAX) return null;
  if (!Array.isArray(whys) || whys.length > GS_LOOT_WORDS_MAX) return null;
  if (!Array.isArray(lists) || lists.length > GS_LOOT_BASES_A_FRAME) return null;
  const words = frame.l.filter((/** @type {any} */ rec) => rec && typeof rec === 'object' && lootKeyOk(rec.k));
  const bonus = [];
  for (const row of rows) {
    const read = bonusRowOf(row);
    if (read) bonus.push(read);
  }
  const ids = uids.filter((/** @type {any} */ pair) => Array.isArray(pair) && pair.length === 2 && validRoomId(pair[0]) && typeof pair[1] === 'string' && GS_UID.test(pair[1]));
  const bases = [];
  for (const row of lists) {
    const read = row?.length === 4 ? bonusRowOf(row) : null;
    if (read?.h) bases.push({ ...read, h: read.h });
  }
  const said = whys.filter((/** @type {any} */ pair) => Array.isArray(pair) && pair.length === 2 && validRoomId(pair[0]) && typeof pair[1] === 'string' && GS_LOOT_WHY.test(pair[1]));
  const pairs = (/** @type {any[]} */ list) => list.map((pair) => /** @type {[string, string]} */ ([pair[0], pair[1]]));
  return { l: words, b: bonus, u: pairs(ids), s: bases, n: pairs(said) };
}

/** One bonus list of a `loot` frame, or one container's own list, or null for a malformed one.
 *  @typedef {{ k: string, g: number, pieces: any[], h: string | null }} GsLootRow */
function bonusRowOf(/** @type {any} */ row) {
  if (!Array.isArray(row) || (row.length !== 3 && row.length !== 4) || !lootKeyOk(row[0]) || !count(row[1])) return null;
  if (row.length === 4 && (typeof row[3] !== 'string' || !GS_SIGNATURE.test(row[3]))) return null;
  const pieces = Array.isArray(row[2]) && row[2].length <= LOOT_LIST_MAX ? validLootList(row[2]) : null;
  return pieces && pieces.length === row[2].length ? { k: row[0], g: row[1], pieces, h: row[3] ?? null } : null;
}

/** The word a `harm` frame carries for the player's Dodging (`dw`, read as GsHarm's `dodging`), by the word's name
 *  (combat/dodgeRoll.js dodgingWord): 1 a blow it dodged, 2 one that only grazed. */
export const GS_HARM_DODGING = Object.freeze({ dodge: 1, graze: 2 });
/** The most a `harm` frame's `ar` says: what the player's armour stopped for each 100 points that landed. */
export const GS_HARM_ARMOUR_MAX = 100_000;
/** Each `dw` code's word. */
const DODGING_BY_CODE = new Map(Object.entries(GS_HARM_DODGING).map(([word, code]) => [code, word]));

/**
 * @typedef {{ i: number, dmg: number, far: boolean, mh: number[], pt: number|null, bp: number, xs?: true, arrow?: true, ra?: boolean, sp?: number, rf?: 0|1|2, bk?: number, bh?: number, sl?: number, w?: number, ev?: number, sv?: { o: number, m: number, f: number, fx: number[][] }, armourTimes?: number, dodging?: string, blocked?: true }} GsHarm
 * A foe's blow at this player, rolled on the server: the foe `i` (`xs`: a rest's encounter), the damage `dmg` (0 a
 * miss) and `armourTimes` its size before armour, `blocked` (this player's shield blocked it), `far` (it did not reach), `mh` (each monster hit that set off its
 * rider), `pt` (its blade's poison) and `bp` (the body part, or -1). A shaft has `arrow`, and `ra` when it is the
 * player's. A spell has `sp` (the foe's, `rf` 1 or 0 where the server rolled this player's Spell Reflection, 2 for the gem's) or `bk` and
 * `bh` (this player's own, reflected), and `sl`, its level. `w` is its health count's word, `ev` its door's seed. */

/** A `harm` frame as the client takes it, or null for anything malformed. @returns {GsHarm|null} */
export function readGsHarm(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame)) return null;
  if (!finite(frame.dmg) || frame.dmg < 0) return null;
  const hits = frame.mh ?? [];
  if (!Array.isArray(hits) || hits.length > GS_HARM_HITS_MAX || !hits.every((hit) => finite(hit) && hit > 0)) return null;
  const poison = hitPoisonOf(frame);
  if (frame.pt != null && poison == null) return null;
  if (frame.bp != null && !(count(frame.bp) && frame.bp < NUMBER_BODY_PARTS)) return null;
  if (frame.k != null && frame.k !== 'arrow') return null;
  const bound = (/** @type {number} */ value) => Math.min(GS_HIT_DMG_MAX, value);
  const encounter = frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {};
  const spell = harmSpell(frame);
  if (!spell) return null;
  const shaft = frame.k === 'arrow' ? { arrow: /** @type {true} */ (true), ra: frame.ra === 1 } : {};
  if (frame.w != null && !(count(frame.w) && frame.w < VIT_WORD_MAX)) return null;
  if (frame.ev != null && !uint32(frame.ev)) return null;
  const word = { ...(frame.w != null ? { w: frame.w } : {}), ...(frame.ev != null ? { ev: frame.ev } : {}) };
  const said = harmSaid(frame);
  if (!said) return null;
  if (frame.dw != null && !DODGING_BY_CODE.has(frame.dw)) return null;
  const dodging = frame.dw != null ? { dodging: DODGING_BY_CODE.get(frame.dw) } : {};
  if (frame.ar != null && !(count(frame.ar) && frame.ar >= 1 && frame.ar <= GS_HARM_ARMOUR_MAX)) return null;
  const armour = frame.ar != null ? { armourTimes: 1 + frame.ar / 100 } : {};
  const blocked = frame.bl === 1 ? { blocked: /** @type {true} */ (true) } : {};
  return { i: frame.i, dmg: bound(frame.dmg), far: frame.far === 1, mh: hits.map(bound), pt: poison, bp: frame.bp ?? -1, ...encounter, ...shaft, ...spell, ...word, ...said, ...dodging, ...armour, ...blocked };
}

/** A list of what lingers as a frame carries it: `[code, rounds]`, each code once. */
function lingerList(/** @type {unknown} */ list) {
  const codes = Object.values(GS_LINGER);
  if (!Array.isArray(list) || list.length > codes.length) return false;
  const row = (/** @type {any} */ r) => Array.isArray(r) && r.length === 2 && codes.includes(r[0]) && count(r[1]) && r[1] >= 1 && r[1] <= GS_FX_ROUNDS_MAX;
  return list.every(row) && new Set(list.map((r) => r[0])).size === list.length;
}
/** What a landing or a round took from a pool: nothing said, or a number above 0. */
const poolTaken = (/** @type {unknown} */ value) => value == null || (finite(value) && /** @type {number} */ (value) > 0 && /** @type {number} */ (value) <= GS_FX_POOL_MAX);

/** A harm's `sv`, a foe's spell as the server landed it itself (its word `o`, the magicka `m` and fatigue `f` it took,
 *  what lingers `fx`): `{}` for a frame that carries none, or null for a malformed one. Only a foe's spell carries it. */
function harmSaid(/** @type {any} */ frame) {
  const sv = frame.sv;
  if (sv == null) return {};
  if (frame.sp == null || frame.rf != null || typeof sv !== 'object') return null;
  if (!(count(sv.o) && sv.o < 64) || !poolTaken(sv.m) || !poolTaken(sv.f) || !lingerList(sv.fx)) return null;
  return { sv: { o: sv.o, m: sv.m ?? 0, f: sv.f ?? 0, fx: sv.fx.map((/** @type {number[]} */ r) => [r[0], r[1]]) } };
}

/**
 * An `fx` frame as the client takes it: a round the server ran on what a foe's spell left on this player. `l` is what
 * lingers now, `f`, `m` and `dmg` the fatigue, magicka and health the round took, `w` and `ev` the health's word and
 * its door's seed. A health of nought takes none, and the list is still read. Null for anything malformed.
 * @returns {{ l: number[][], f: number, m: number, dmg: number, w?: number, ev?: number }|null}
 */
export function readGsFx(/** @type {any} */ frame) {
  if (!frame || !lingerList(frame.l) || !poolTaken(frame.f) || !poolTaken(frame.m)) return null;
  if (frame.dmg != null && !(count(frame.dmg) && frame.dmg <= GS_HIT_DMG_MAX)) return null;
  if (frame.w != null && !(count(frame.w) && frame.w < VIT_WORD_MAX)) return null;
  if (frame.ev != null && !uint32(frame.ev)) return null;
  const word = { ...(frame.w != null ? { w: frame.w } : {}), ...(frame.ev != null ? { ev: frame.ev } : {}) };
  return { l: frame.l.map((/** @type {number[]} */ r) => [r[0], r[1]]), f: frame.f ?? 0, m: frame.m ?? 0, dmg: frame.dmg ?? 0, ...word };
}

/**
 * @typedef {{ n: number, w: number, h: number, hm: number, m: number|null, mm: number|null, f: number|null, fm: number|null, u: number[], p: number[], g: number[][], cv: number|null, it?: number[], pl?: number[], x?: boolean, ph?: import('./gsPageHarms.js').GsPageHarm[] }} GsVit
 * A client's report of its player's vitals: its number `n`, the last word `w` of the server's count it applied,
 * its health `h` and maximum `hm`, its magicka `m` and fatigue `f` with their maximums, `u`, the potions it
 * drank since its last report (net/wild/pvpVitals.js DECLARE: health, magicka, other), `p`, the recipe of each
 * bottle among them, `g`, its door's claims, and `ph`, the harm it landed itself (gsPageHarms.js).
 */

/** A claim as a report carries it (GS_DOOR_STEP). */
function doorClaim(/** @type {unknown} */ claim) {
  if (!Array.isArray(claim) || claim.length !== 3 || !(count(claim[0]) && claim[0] < VIT_WORD_MAX)) return false;
  const [, code, n] = claim;
  if (!Number.isInteger(code) || code < 1 || code > GS_DOOR_STEP.fuse) return false;
  if (code === GS_DOOR_STEP.mercy) return n === 0;
  if (code === GS_DOOR_STEP.evade || code === GS_DOOR_STEP.save) return Number.isInteger(n) && n >= 1 && n <= GS_GUARD_REGISTRIES.length;
  return finite(n) && n > 0 && n < GS_VIT_MOST;
}

/** The highest kind a page harm may have (GS_PAGE_HARM). */
const PAGE_HARM_KIND_MOST = Math.max(...Object.values(GS_PAGE_HARM));
/** The most element codes a spell may name. */
const PAGE_HARM_ELEMENTS = 8;

/** A harm the page landed, as a report names it (gsPageHarms.js). */
function pageHarm(/** @type {any} */ harm) {
  if (!harm || typeof harm !== 'object' || Array.isArray(harm)) return false;
  if (!Number.isInteger(harm.k) || harm.k < 0 || harm.k > PAGE_HARM_KIND_MOST) return false;
  if (!(finite(harm.n) && harm.n > 0 && harm.n < GS_VIT_MOST)) return false;
  if (harm.t != null && !(count(harm.t) && harm.t <= FOE_TYPE_MAX)) return false;
  if (harm.l != null && !(Number.isInteger(harm.l) && harm.l >= 1 && harm.l <= FOE_LEVEL_MAX)) return false;
  if (harm.d != null && !(finite(harm.d) && harm.d > 0 && harm.d < GS_VIT_MOST)) return false;
  if (harm.sp != null && !(count(harm.sp) && harm.sp < GS_SPELL_INDEX_MAX)) return false;
  if (harm.el != null && !(count(harm.el) && harm.el < PAGE_HARM_ELEMENTS)) return false;
  if (harm.i != null && !(count(harm.i) && harm.i < VIT_WORD_MAX)) return false;
  if (harm.c != null && !(count(harm.c) && harm.c >= 1 && harm.c <= HARM_CAUSE_CODE_MAX)) return false;
  return harm.xs == null || (harm.xs === 1 && harm.i != null);
}

/** The fields a page harm may carry, copied in this order. */
const PAGE_HARM_FIELDS = Object.freeze(['k', 'n', 't', 'l', 'd', 'sp', 'el', 'i', 'xs', 'c']);

/** The page's harms a report names, each field copied: a malformed one is left out, never the report. */
function pageHarms(/** @type {unknown} */ said) {
  if (!Array.isArray(said)) return [];
  const copy = (/** @type {any} */ harm) => Object.fromEntries(PAGE_HARM_FIELDS.filter((key) => harm[key] != null).map((key) => [key, harm[key]]));
  return said.slice(0, GS_PAGE_HARMS_MAX).filter(pageHarm).map(copy);
}

/** A `vit` frame as the server takes it, or null for anything malformed. @returns {GsVit|null} */
export function readGsVit(/** @type {any} */ frame) {
  const amount = (/** @type {unknown} */ value) => finite(value) && /** @type {number} */ (value) >= 0 && /** @type {number} */ (value) < GS_VIT_MOST;
  const pair = (/** @type {unknown} */ value, /** @type {unknown} */ most) => (value == null && most == null) || (amount(value) && amount(most));
  if (!frame || !(count(frame.n) && frame.n >= 1 && frame.n < VIT_WORD_MAX) || !(count(frame.w) && frame.w < VIT_WORD_MAX)) return null;
  if (!amount(frame.h) || !amount(frame.hm) || !pair(frame.m, frame.mm) || !pair(frame.f, frame.fm)) return null;
  if (frame.rz != null && frame.rz !== 1) return null;
  // `cv`: the last cast whose verdict the page has applied, so a report from before it settles no magicka
  if (!castNumber(frame.cv)) return null;
  const drunk = frame.u ?? [];
  const kinds = [DECLARE.hpPotion, DECLARE.mpPotion, DECLARE.otherPotion];
  if (!Array.isArray(drunk) || drunk.length > DECLARES_PER_REPORT || !drunk.every((k) => kinds.includes(k))) return null;
  const poured = frame.p ?? [];
  const recipe = (/** @type {unknown} */ k) => Number.isInteger(k) && k !== 0 && /** @type {number} */ (k) >= -0x80000000 && /** @type {number} */ (k) <= 0x7fffffff;
  if (!Array.isArray(poured) || poured.length > DECLARES_PER_REPORT || !poured.every(recipe)) return null;
  const said = frame.g ?? [];
  if (!Array.isArray(said) || said.length > GS_VIT_CLAIMS_MAX || !said.every(doorClaim)) return null;
  const claims = said.map((/** @type {number[]} */ claim) => claim.slice());
  const rose = frame.rz === 1 ? { rz: true } : {};
  // `it`: the items the page used that give its pools at once, by their templates (gsItemUses.js)
  const items = frame.it ?? [];
  if (!Array.isArray(items) || items.length > DECLARES_PER_REPORT || !items.every((k) => GS_VIT_ITEMS.includes(k))) return null;
  const used = items.length ? { it: items.slice() } : {};
  // `pl`: the building's services it used that give its pools at once, by their codes (gsPlaceUses.js)
  const places = frame.pl ?? [];
  if (!Array.isArray(places) || places.length > DECLARES_PER_REPORT || !places.every(isPlaceCode)) return null;
  if (places.length) Object.assign(used, { pl: places.slice() });
  // `x`: the page collapsed from exhaustion since its last report, its fatigue at none (seatVitals.js collapsed)
  if (frame.x != null && frame.x !== 1) return null;
  if (frame.x === 1) Object.assign(used, { x: true });
  // `ph`: the harm the page landed itself since its last report, for the balance log alone (gsPageHarms.js)
  const harms = pageHarms(frame.ph);
  if (harms.length) Object.assign(used, { ph: harms });
  return { n: frame.n, w: frame.w, h: frame.h, hm: frame.hm, m: frame.m ?? null, mm: frame.mm ?? null, f: frame.f ?? null, fm: frame.fm ?? null, u: drunk.slice(), p: poured.slice(), g: claims, cv: frame.cv ?? null, ...rose, ...used };
}

/**
 * A `vit` frame as the client takes it: the server cut its count of this player's health by `c` at word `w`, or
 * called this player dead (`d`). Under GS_VITALS=all a cut may be of its magicka (`cm`) or its fatigue (`cf`).
 * Null for anything malformed.
 * @returns {{ w: number, c: number, d: boolean, cm?: number, cf?: number }|null}
 */
export function readGsVitDown(/** @type {any} */ frame) {
  if (!frame || !(count(frame.w) && frame.w < VIT_WORD_MAX)) return null;
  if (frame.d != null) return frame.d === 1 && frame.c == null ? { w: frame.w, c: 0, d: true } : null;
  const cut = (/** @type {unknown} */ n) => n == null || (finite(n) && /** @type {number} */ (n) > 0 && /** @type {number} */ (n) < GS_VIT_MOST);
  if ((frame.cm != null || frame.cf != null) && cut(frame.c) && cut(frame.cm) && cut(frame.cf)) return { w: frame.w, c: frame.c ?? 0, d: false, cm: frame.cm ?? 0, cf: frame.cf ?? 0 };
  return finite(frame.c) && frame.c > 0 && frame.c < GS_VIT_MOST ? { w: frame.w, c: frame.c, d: false } : null;
}

/**
 * The `pick` frame for a lock the page opened in its window (scenes/lockpickHost.js names it): a door of a dungeon's or a
 * building's graph by its key, or a dungeon's chest or crate by its place (`b`). Null for a lock the server does not
 * count: a front door, or a chest in a zone hall, whose lock turns with the hall's reset.
 * @returns {{ t: 'pick', k: string, sn: number, b?: 1 }|null}
 */
export function pickFrameOf(/** @type {string} */ key, /** @type {number} */ snaps) {
  const sn = clamp(Math.trunc(Number(snaps)) || 0, 0, GS_PICK_SNAPS_MAX);
  const door = /^(?:door|inner):-?\d+:(.+)$/.exec(String(key));
  if (door && GS_PICK_DOOR.test(door[1])) return { t: 'pick', k: door[1], sn };
  const box = /^d-?\d+\|(.+)$/.exec(String(key));
  return box && GS_PICK_BOX.test(box[1]) ? { t: 'pick', k: box[1], sn, b: 1 } : null;
}

/** A `pick` frame as the server takes it, or null for anything malformed. @returns {{ k: string, sn: number, b: boolean }|null} */
export function readGsPick(/** @type {any} */ frame) {
  if (!frame || typeof frame.k !== 'string' || !(count(frame.sn) && frame.sn <= GS_PICK_SNAPS_MAX)) return null;
  if (frame.b !== undefined && frame.b !== 1) return null;
  const box = frame.b === 1;
  return (box ? GS_PICK_BOX : GS_PICK_DOOR).test(frame.k) ? { k: frame.k, sn: frame.sn, b: box } : null;
}

/** A harm's spell fields, `{}` for a blow that carries none, or null for a malformed one. */
function harmSpell(/** @type {any} */ frame) {
  const own = frame.bk != null || frame.bh != null;
  if (frame.rf != null && (frame.sp == null || ![0, 1, 2].includes(frame.rf))) return null;
  if (frame.sp == null && !own) return {};
  if (frame.sp != null && own) return null;
  if (!(count(frame.sl) && frame.sl >= 1 && frame.sl <= FOE_LEVEL_MAX)) return null;
  const rf = frame.rf != null ? { rf: /** @type {0|1|2} */ (frame.rf) } : {};
  if (frame.sp != null) return count(frame.sp) && frame.sp < GS_SPELL_INDEX_MAX ? { sp: frame.sp, sl: frame.sl, ...rf } : null;
  return count(frame.bk) && frame.bk < GS_BOOK_MAX && uint32(frame.bh) ? { bk: frame.bk, bh: frame.bh, sl: frame.sl } : null;
}

/**
 * Motor stats as a hello carries them, each held to a sane range. `jump` is the jump boost without a Jump
 * spell, read only when the hello carries it.
 */
export function readStats(/** @type {any} */ stats) {
  const stat = (/** @type {unknown} */ value, /** @type {number} */ fallback) => (finite(value) ? clamp(/** @type {number} */ (value), 0, 1000) : fallback);
  const jump = finite(stats?.jump) ? { jump: clamp(stats.jump, 1, JUMP_BOOST_MAX) } : {};
  return { speed: stat(stats?.speed, 50), running: stat(stats?.running, 30), swimming: stat(stats?.swimming, 30), ...jump };
}

/** The file a room's walls are kept in: the key with anything a file name cannot hold made `_`. */
export const placeFileName = (/** @type {string} */ room) => `${String(room).replace(/[^A-Za-z0-9._-]/g, '_')}.json`;

const round4 = (/** @type {number} */ value) => Math.round(value * 1e4) / 1e4;

/**
 * The fixed walls of a collider as a place file: every bucket that does not move, its triangles in
 * world space. Doors and platforms move, so they are left out.
 * @param {string} room @param {{ _buckets: Map<string, any> }} collider
 */
export function placeOfCollider(room, collider) {
  const buckets = [];
  for (const [key, b] of collider._buckets) {
    if (b.moves) continue;
    const tris = [];
    const sight = [];
    for (let i = 0; i < b.tris.length; i++) {
      for (const corner of b.tris[i]) tris.push(round4(corner[0]), round4(corner[1]), round4(corner[2]));
      if (b.sight?.[i]) sight.push(i);
    }
    buckets.push(sight.length ? { key, tris, sight } : { key, tris });
  }
  return { v: 1, room, buckets };
}
