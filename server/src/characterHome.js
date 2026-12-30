// A realm character's home: one Durable Object a realm character, keyed by its id. At the player's hello it checks the
// character out of the vault with the player's token, keeps the save in memory and in its own storage, and commits
// through a vault line: gold, items and the level within seconds, the rest within minutes, all before it lets go.
// Behind CHAR_HOME = "on" and VAULT_KEY: off, the path answers 404. The server's fields of the save
// (src/net/realm/saveOwners.js) move only by the game server's judge (homeActs.js): a checkpoint keeps the home's own
// values of them. An owned copy of the values (ownedFields.js) follows the game server's events (gsEvDoor) and the
// vault's acts, and is logged against the page's in each group `ownMode` measures. The game server reads a seat's
// record from the save the home holds (gsRecDoor) before it asks the vault.
import { verifyToken, importPublicKeyB64, MAX_TTL_S, SKEW_S } from '../../src/net/identityToken.js';
import { RELAY_CFG_TTL_MS, RELAY_INTERNAL_CFG, relayCfgValue } from '../../src/net/relayCfg.js';
import { SOCIAL_ROOM } from '../../src/net/wire.js';
import { OWN_GROUPS, ownOf, ownValid, applyOwn, ownShift, ownDiff, ownModesOf, ownEventValid } from '../../src/net/realm/ownedFields.js';
import { heldPurse, deathTollOf } from '../../src/net/realm/deathToll.js';
import { seatEventTakes, seatRead, seatQuiet, seatNonceOk, pupilHeld } from '../../src/net/realm/ownSeats.js';
import { ownReadOf, ownReadMoved, ownReadSeen } from '../../src/net/realm/ownRead.js';
import {
  mergeServerFields,
  serverFieldsOf,
  withServerSet,
  withActSlots,
  sameValue,
  summaryOwned,
  slotValue,
  slotField,
  SERVER_SKILL_SLOTS,
} from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS, BOOT_KIND, ACT_MARK_RE, goldKind, homeKind } from '../../src/net/realm/actKinds.js';
import { stationAnswer, stationKeptMark, stationKeptVoucher } from './stationActs.js';
import { stationSeatAnswer } from './homeStationSeat.js';
import { scrollActRefusal, scrollAnswered, scrollKeptVoucher, scrollReadKept } from './scrollActs.js';
import { journeyBackAnswer } from './journeyBack.js';
import { heldOf, newHeld, heldTicked, heldWaits, heldGateOpen, heldActed, heldJourneyed, heldJourneyKept, heldJourneyBack, HELD_GATES, KEPT_ACTS_MAX } from '../../src/net/realm/heldClock.js';
import { practiceSpent, practiceClaim, practiceRaised, practiceLost, newPractice } from '../../src/net/realm/practicePace.js';
import { claimsWorked, gainFrameOk, flagsOf, flagsLess, flagsWith, flagsAdded, claimBookOf, purseMoved, roomGiven, goldOffered, saleRoomed, claimKept, spendValid, overKept, GAINS_PER_MINUTE } from '../../src/net/realm/claimBook.js';
import { wearVerdict, wearFolded, wearSpent } from '../../src/net/realm/pieceBook.js';
import { mendsPaid, soldUnproved } from '../../src/net/realm/pieceBook.js';
import { bossRecordOf, bossRevOf, bossRoomRead, bossRevTell } from './bossRev.js';
import { arrivalVerdict, arrivalKeyOf, arrivalNamed, arrivalOrigin, powerNamed, keptWhy, gearPiece, powerVerdict, packSettled, handedOut, piecesOf, packFrameOk, giveVerdict, offerVerdict, boughtNoted, soldRoomOf, printOf as powerPrint, stacks, stackKeyOf, countOf, stampedPieces, pieceBookOf, PIECE_UID_RE, ACCEPTED_MAX } from '../../src/net/realm/pieceBook.js';
import { lawfulItem, itemWorth } from '../../src/systems/item/itemLaw.js';
import { mintItemId } from '../../src/systems/item/itemIds.js';
import {
  applyChange,
  placeChange,
  changesAfter,
  toldOf,
  weighedAlike,
  usesValid,
  shiftsValid,
  usesAfter,
  TOLD_MAX,
  CHANGE_MOST,
  GOLD_CHANGE_MOST,
  countGold,
} from '../../src/net/realm/homeChange.js';
import { VAULT_FALL_PATH, fallTotalsOf } from '../../server-account/src/fallSnap.js';
import { seatRoomOk, cellSeatOk, seatFor, actSeatOf, SEAT_ROOMS_MAX, SEAT_CELLS_MAX } from './homeSeats.js';
import { raidRegionOfKey, raidsGiven, clockRaided } from './raidRegard.js';
import { rollTell } from './homeRoll.js';
import { askJudge, actFrameOk, ActGate, judgeOn, actArgs } from './homeActs.js';
import { enchantShareOf } from './homeEnchant.js';
import { askStock, askStockWhy, unansweredTally, stockAsksOf, stockSeatsOf, soldPiece } from './homeStock.js';
import { roundsLaid } from './homeRounds.js';
import { roomsLeft, leftSeatsOf, askLeftRooms } from './homeLeftRooms.js';
import { arrivalsLaid, servedLaid } from './homeArrivals.js';
import { takenOf, servedStackOf, servedPiece, servedTold, handedKept, handedGiven, servedPut, servedTaken, servedForSave, servedRoomed } from './homeServedArrivals.js';
import { pieceMarked, markOf, markedCopy, leastPiece, provedKept, grantsMarked } from './homeServedArrivals.js';
import { claimsProved, packProved, proofAtOf, proofsWaited } from './homeProofs.js';
import { handPlaced, handPlaceRefused } from '../../src/net/realm/handPlace.js';
import { itemLog, offerNamed, pieceTold } from './homeItemLog.js';
import { unprovedKeptOf, handOverModeOf, handOverSaid, pileUnproved, goldTotalOf } from '../../src/net/realm/handOverLaw.js';
import { madeWorn } from '../../src/net/realm/madeGrant.js';
import { mendCaused, ringMended, ringWorn } from '../../src/net/realm/mendLaw.js';
import { craftOnSave, craftBooked } from './homeCrafts.js';
import { questBookHeld, clockQuested, questsReady, questAskOf, askQuestRoll, questPrints, questArrivals, questKillsSeen, questKillsWord } from './homeQuests.js';
import { questStanding, questEndAsk, questLineAsk } from './homeQuests.js';
import { questJoinTold } from './homeQuests.js';
import { questGearEnded } from './homeQuestGear.js';
import { metricsAround, metricsAnswer, metricsClaims, metricsGained, metricsPacked, metricsActed, metricsLooted, metricsDeath, metricsNote, metricsPurse } from './homeMetrics.js';
import { questGoldDue } from './homeQuestGold.js';
import { loiterTold } from './homeLoiter.js';
import { spawnStood, spawnsAsked, toolAsked, vouchAsked } from './homeSpawns.js';
import { toolsWorn } from './homeTools.js';
import { spawnPixelOk } from '../../src/net/realm/spawnLaw.js';
import { sheetsServed } from './homeSheets.js';
import { cacheClaims, cachesRefused } from './homeCaches.js';
import { seaJobsDue, seaJobsKept } from './homeSeaJobs.js';
import { questPiecesKeptIn } from './homeQuestPieces.js';
import { giftsStamped } from './homeGifts.js';
import { estateStamped, estateKeptDue } from './homeEstate.js';
import { spoilAsked, spoilsArrived, spoilsClaimed, spoilsTribute } from './homeSpoils.js';
import { errandSent } from './homeErrand.js';
import { watchedFlags, watchedArrived } from './homeWatched.js';
import { brokerOffered } from './homeBroker.js';
import { vaultAsk } from './homeVault.js';
import { spoilKillsTold } from './homeEarned.js';
import { servedPiecesLaid, servedPiecesCaught } from './homeServedPieces.js';
import { identifiedHeld } from './homeIdentified.js';
import { takesOpened, takesTold, takesWitnessed } from './packTakes.js';
import { SERVED_PIECE_KINDS } from '../../src/net/realm/servedPieceLaw.js';
import { lostAsked } from './homeLost.js';
import { questFrameOk, questBookSeeded, questTaken, questEnded, takeRefused } from '../../src/net/realm/questBook.js';
import { questStepsDone, questBookOf, questSeated, questRegarded, questTakeByScript, questTakeOf, questKeyParts, questStepsWanted } from '../../src/net/realm/questBook.js';
import { askPace } from './homePace.js';
import { skillsHeldBy, skillsSaid, relayedUses, renownKills } from './homeSkills.js';
import { nightUses, boughtUses, saleUses, soldUses, judgedCredit } from './homeSkills.js';
import { bandageUsed, bandageUses } from './homeSkills.js';
import { renownQuest } from './homeSkills.js';
import { serviceUses } from './homeSkills.js';
import { yardUses } from './homeSkills.js';
import { lessonUnowed } from './homeSkills.js';
import { killRenownOf, KILL_SHARE_WHOLE } from '../../src/net/realm/killRenown.js';
import { holdGroups, groupHeld, groupsSaid } from '../../src/net/realm/heldGroups.js';
import { heldGroupsOf } from '../../src/net/realm/ownedFields.js';
import { fleetCarryAsk, fleetCarriedBy } from './homeFleet.js';
import { theftJudged, pickpocketHeld, theftUses, stolenKept, stolenArrivals, picksUnjudged } from './homeTheft.js';
import { pocketAsked } from './homePocket.js';
import { sessionClaimMode, claimsBootNoted, claimsSessionOver, claimsReconnectRefused, claimsCheckpointKept } from './homeClaimSession.js';
import { skillPaceChecked } from './homeSkillPace.js';
import { heldRecordBooted } from './homeReload.js';
import { lawOf, lawKind, lawCaught, lawEventsKept, lawSeated, lawJourneyed, lawKept, lawDrifted } from './homeLaw.js';
import { standingDrifted } from '../../src/net/realm/standingReps.js';
import { lawNow } from './homeLaw.js';
import { lawSeized } from './homeLaw.js';
import { CHANGE_PIECES_MOST } from '../../src/net/realm/homeChange.js';
import { lawSentenceDue, lawSentenced } from './homeSentence.js';
import { lawRaided, questLawAsked, questLawDue, lawDefaulted } from './homeLegal.js';
import { theftFrameOk } from '../../src/net/realm/theftLaw.js';
import { sheetFrameOk, sheetApplied, wornApplied } from '../../src/net/realm/sheetSlice.js';
import { PACE_ASK_MS } from '../../src/net/realm/stepLaw.js';
import { landFrameOk, portalFrameOk, leapBound, leapFell } from '../../src/net/realm/leapLaw.js';
import { leapBookHeld, clockLeapt, clockJourneyed, landingPixel, landed, anchorLooked, stonesOut } from './homeLeap.js';
import { portalOpened } from './portalRing.js';
import { stockFrameOk, searchSource, stockLawOf } from '../../src/net/realm/stockBook.js';
import { stockCoinClaims, stockCoinsPaid } from './homeStockCoin.js';
import { counterHaggle, counterTermsHeard, salePricesAsked, saleHeldBack, salesTrimmed, salesPaidAtOnce, saleClaimsAnswered } from './homeCounter.js';
import { counterFloors, counterCharged, COUNTER_FLOOR_FLAG } from './homeCounterFloor.js';
import { nearAsked, nearMentor } from './pupilNear.js';
import { journeyLed, journeyRode } from './journeyRide.js';
import { openGsEvs, gsEvValid, gsEvMarkValid, GS_EV_SIG_HEADER, GS_EV_MAX_BYTES, GS_EV_PRODUCER_RE } from '../../src/net/gsEvLaw.js';
import { tellEventKills } from './eventKills.js';
import { eventKillOf } from '../../src/net/eventKillLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { openGsRec, GS_REC_SIG_HEADER } from '../../src/net/gsRecLaw.js';
import { gsPassKeyOf } from './gsPassKey.js';
import {
  VAULT_KEY_HEADER,
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_PEEK_PATH,
  homeCharacterOf,
  VAULT_FENCED,
  VAULT_TRANSIENT,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { bodyUpTo } from '../../src/net/bodyUpTo.js';
import { judgeSave } from '../../server-account/src/judge.js';
import {
  CHAR_HOME_PREFIX,
  charHomeIdOf,
  framesOf,
  partsReader,
  urgentPrintOf,
  lineOf,
  HOME_CLOSE,
  HOME_FLUSH_SOON_MS,
  HOME_FLUSH_LATER_MS,
  HOME_LINGER_MS,
  HOME_LEND_MS,
  HOME_RETRY_MS,
  HOME_RETRY_MAX_MS,
  HOME_FRAME_MAX,
  HOME_LETGO_MS,
  HOME_STAMP_FIELD,
  HOME_LAW_V,
  LINE_TICK_MS,
  GS_REC_MAX_BYTES,
  GS_REC_REV_RE,
} from '../../src/net/realm/charHome.js';
import { homeServiceMoved } from './homeServiceMove.js';

/** The storage keys: the home's record, and its save in parts under a generation, so a crash mid-write keeps the last. */
const META = 'home:meta';
/** The owned copy, with the last sequence applied from each producer and the differences last logged: its own key, so
 *  an event writes it alone. */
const OWN_KEY = 'home:own';
/** Uses heard while the home held no character, and what a let-go had not folded, by producer and sequence: the next
 *  checkout applies them. Every other key goes when the home empties. */
const LATE_PREFIX = 'late:';
const LATE_KEY = `${LATE_PREFIX}uses`;
/** The events kept for a character the home does not hold: uses, loot that grants coin, and a kill a Tribute paid on. @param {any} ev */
const lateKept = (ev) => ev.k === 'use' || (ev.k === 'loot' && ev.item == null && coinIn(ev.gold)) || coinIn(spoilsTribute(ev, 'on'));
/** The most late events a producer keeps, the newest, and the most producers. */
const LATE_EVS_MAX = 256;
const LATE_PRODUCERS_MAX = 16;
/** How long the door waits on one home's answer to its events. */
const HOME_EV_MS = 5_000;
/** The most events the relay's rooms hand a home at once (_relayed). */
export const RELAY_EVS_MAX = 64;
/** How long a home waits on the hub's answer for the relay's settings. */
const CFG_ASK_MS = 2_000;
const partKey = (/** @type {number} */ gen, /** @type {number} */ i) => `home:s${gen}:${i}`;
/** A stored part's characters, inside a stored value's bound. */
const STORE_PART_CHARS = 60_000;
/** The most keys one storage call takes. */
const STORE_KEYS_MAX = 128;
/** Try Again Later: the vault was away when the home went to check the character out. */
const CLOSE_TRY_AGAIN = 1013;
/** A checkout's refusals a later hello may clear: the vault away, or a join that came between its write and its read. */
const CHECKOUT_AGAIN = [...VAULT_TRANSIENT, 'stale'];
/** A boot the judge could not take - away, timed out, full or closing - plays the record as the vault holds it. */
const judgeAway = (/** @type {unknown} */ why) => why === 'judge' || why === 'busy';
/** What a boot answers for a record the judge refused twice: no record to play. */
const UNBOOTED = Symbol('unbooted');
/** A group's body around its entries, as the line sends it. */
const GROUP_WRAP = '{"entries":[]}'.length;

const enc = new TextEncoder();
const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const parsed = (/** @type {string | null} */ text) => {
  try {
    return text ? JSON.parse(text) : null;
  } catch {
    return null;
  }
};

/** Coin as an event or a change moves it: whole, past 0, within a change's bound. @param {unknown} v */
const coinIn = (v) => Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 && /** @type {number} */ (v) <= GOLD_CHANGE_MOST;
/** Whether `have` covers the debits of gold change `g`, coin and paper apart. @param {{ c: number, p: number }} have @param {any} g */
const covers = (have, g) => !(g.c < 0 && have.c < -g.c) && !(g.p < 0 && have.p < -g.p);

/** Two keys compared in time that does not depend on where they differ. @param {string} a @param {string} b */
const sameKey = (a, b) => {
  if (typeof a !== 'string' || typeof b !== 'string' || !a || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
};

/** The first 16 bytes of a text's SHA-256, in hex. @param {string} text */
const digest16 = async (text) => {
  const d = new Uint8Array(await crypto.subtle.digest('SHA-256', enc.encode(text)));
  return Array.from(d.subarray(0, 16), (b) => b.toString(16).padStart(2, '0')).join('');
};
/** A token as the home remembers it: a digest, so its storage holds no token that could be said again. */
const tokenKey = digest16;

/** Whether a socket said hello and holds the character. @param {any} o */
const saidHello = (o) => Boolean(o.deserializeAttachment()?.hello);
/** Whether a socket hears the character's news: it holds the character, or it said bye and waits for the last commit. */
const hears = (/** @type {any} */ o) => {
  const at = o.deserializeAttachment();
  return Boolean(at?.hello || at?.bye);
};

/**
 * What of a save the vault must hear of soon: its value (urgentPrintOf) and what the save's judge finds in it, so a
 * piece no honest page mints is held within seconds. The finding only hastens the commit: the vault judges every commit
 * itself, and a finding holds trade there, never refuses the save.
 * @param {any} save @param {any} summary
 */
export const printOf = (save, summary) => {
  const j = judgeSave(save, summary);
  return `${urgentPrintOf(save)}|${j.count}:${j.findings.map((f) => `${f.code}@${f.list ?? ''}.${f.at ?? ''}`).join(',')}`;
};

/** How long an arrival nothing proves waits for its proof: the game server's word of a grant comes within a second
 *  or two, and the page asks again each few seconds. And the most arrivals the home remembers the first ask of. */
export const ARRIVAL_LATE_MS = 8_000;
const ARRIVAL_LATE_KEPT = 256;

/** Whether the homes are on: the switch, and the vault's key to reach it with. @param {any} env */
export const charHomesOn = (env) =>
  env?.CHAR_HOME === 'on' && typeof env?.VAULT_KEY === 'string' && env.VAULT_KEY.length > 0;

/** The Worker's door: a socket for `/char/<realm id>`, handed to that character's home. @param {Request} request @param {any} env */
export function charHomeDoor(request, env) {
  if (!charHomesOn(env) || !env.CHARACTERS) return json({ error: 'no such room' }, 404);
  const id = charHomeIdOf(new URL(request.url).pathname);
  if (!id) return json({ error: 'no such room' }, 404);
  if (String(request.headers.get('Upgrade') ?? '').toLowerCase() !== 'websocket')
    return json({ error: 'websocket only' }, 426);
  return env.CHARACTERS.get(env.CHARACTERS.idFromName(id)).fetch(request);
}

// a request to the vault, its own module so a prover imports it without this one (homeVault.js)
export { vaultAsk };

let verifyFor = { raw: '', key: /** @type {any} */ (null) };

/**
 * A home token's claims when it verifies with the relay's key at `now`, else null. It is not spent here: a hello
 * spends its own (Character _claims).
 * @param {any} env @param {unknown} tok @param {number} now
 */
async function tokenClaimsOf(env, tok, now) {
  const raw = String(env?.IDENTITY_PUBLIC_KEY ?? '');
  if (!raw || typeof tok !== 'string') return null;
  if (verifyFor.raw !== raw) verifyFor = { raw, key: await importPublicKeyB64(raw, { subtle: crypto.subtle }).catch(() => null) };
  if (!verifyFor.key) return null;
  const r = await verifyToken(tok, verifyFor.key, { subtle: crypto.subtle, nowS: Math.floor(now / 1000), maxTtlS: MAX_TTL_S, aud: 'home' });
  return r.ok ? r.claims : null;
}

/** The relay's settings as the hub last said them, for every home in this isolate, and when they were last asked. */
let cfgHeld = { at: -Infinity, cfg: /** @type {any} */ (null) };
/**
 * Each value group's mode (ownedFields.js ownModesOf): the hub's `ownMode`, else the Worker's OWN_MODE. It never waits
 * on the hub: the hub is asked again in the background once RELAY_CFG_TTL_MS has passed, so a change is in force
 * everywhere within that time, and a home that has heard nothing yet reads the var.
 * @param {any} env
 */
export function ownModesNow(env) {
  const now = Date.now();
  const rooms = env?.ROOMS;
  if (now - cfgHeld.at >= RELAY_CFG_TTL_MS && rooms?.idFromName && rooms?.get) {
    cfgHeld.at = now;
    const ask = new Request(`https://relay.internal${RELAY_INTERNAL_CFG}`, { signal: AbortSignal.timeout(CFG_ASK_MS) });
    Promise.resolve()
      .then(() => rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(ask))
      .then((/** @type {any} */ res) => (res?.ok ? res.json() : null))
      .then((/** @type {any} */ v) => {
        if (v && typeof v === 'object' && !Array.isArray(v)) cfgHeld.cfg = v;
      })
      .catch((/** @type {any} */ e) => console.warn('[home] the hub did not say the settings', e?.message ?? e));
  }
  // the skill slots the server holds follow the same word, read here as every home's door reads its modes
  skillsHeldBy(ownModesOf(relayCfgValue(cfgHeld.cfg, env, 'ownMode')));
  holdGroups(heldGroupsOf(relayCfgValue(cfgHeld.cfg, env, 'ownMode')));
  return ownModesOf(relayCfgValue(cfgHeld.cfg, env, 'ownMode'));
}

/** How the homes answer gains (claimBook.js): `log`, `on`, or `off`, read as the modes are. @param {any} env */
export function claimModeNow(env) {
  ownModesNow(env);
  const v = relayCfgValue(cfgHeld.cfg, env, 'claims');
  return v === 'on' || v === 'log' ? v : 'off';
}

/** How the rooms judge steps (stepLaw.js): `log` counts them, `on` puts a body back too, else `off`; read as the
 *  modes are. @param {any} env */
export function movesModeNow(env) {
  ownModesNow(env);
  const v = relayCfgValue(cfgHeld.cfg, env, 'moves');
  return v === 'log' || v === 'on' ? v : 'off';
}
/** The words of the stock's law the homes hold (stockBook.js stockLawOf), read as the modes are. @param {any} env */
export function stockLawNow(env) {
  ownModesNow(env);
  return stockLawOf(relayCfgValue(cfgHeld.cfg, env, 'stockLaw'));
}
/** How long after a room asked a character's pace its checkpoints still send the judge the new save. */
const PACE_WANTED_MS = 120_000;
/** The fewest milliseconds between two reads of a character's sky from the vault, while a seat plays it. */
const FIRM_AGAIN_MS = 60_000;
/** Whether `v` is a sky as the vault hands it: the tree packed, a short line. @param {unknown} v */
const firmOk = (v) => typeof v === 'string' && v.length > 0 && v.length <= 4096;
/** Whether `m` is a room's tell of steps: its room, three counts, the metres over and the top speed. @param {any} m */
const stepsFrameOk = (m) =>
  seatRoomOk(m.room) &&
  [m.f, m.j, m.d, m.b ?? 0, m.o, m.v, m.lf ?? 0, m.lr ?? 0].every((n) => Number.isSafeInteger(n) && n >= 0 && n <= 1_000_000_000) &&
  m.f + m.j + m.d + (m.b ?? 0) > 0;

/** The game server's public half (GS_GRANT_PUBLIC_KEY, base64url raw), imported once a value. */
let evKeyHeld = { raw: '', key: /** @type {CryptoKey|null} */ (null) };
/** @param {any} env */
async function evKeyOf(env) {
  const raw = String(env?.GS_GRANT_PUBLIC_KEY ?? '');
  if (!raw) return null;
  if (evKeyHeld.raw !== raw)
    evKeyHeld = { raw, key: await importPublicKeyB64(raw, { subtle: crypto.subtle }).catch(() => null) };
  return evKeyHeld.key;
}

/** One home asked by the game server's doors and the relay's rooms: its answer, or null when it gave none in time. @param {any} env @param {string} ci @param {any} ask */
export async function askHome(env, ci, ask) {
  const ns = env.CHARACTERS;
  try {
    const res = await ns.get(ns.idFromName(ci)).fetch(
      new Request(`https://home${CHAR_HOME_PREFIX}${ci}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: String(env.VAULT_KEY ?? '') },
        body: JSON.stringify(ask),
        signal: AbortSignal.timeout(HOME_EV_MS),
      }),
    );
    return await res.json();
  } catch {
    return null;
  }
}

/**
 * The relay's door for the game server's events: a batch signed with its grant key for this environment
 * (src/net/gsEvLaw.js), each event handed to its character's home in the order it came. A stranger's post costs one
 * verify and wakes no home. A batch with marks is answered home by home (`r`, by character), so the game server sends
 * again only to the homes that failed. One without is answered `{ ok }` once every home named has answered, and 503
 * when one has not, so the game server sends the batch again: a home applies each event once by its sequence.
 * @param {Request} request @param {any} env
 */
export async function gsEvDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  if (!charHomesOn(env) || !env.CHARACTERS) return json({ error: 'no such room' }, 404);
  const key = await evKeyOf(env);
  const audience = gsGrantAudienceOf(env);
  if (!key || !audience) return json({ error: 'gs-closed' }, 503);
  const raw = await bodyUpTo(request, GS_EV_MAX_BYTES);
  if (!raw) return json({ error: 'gs-shape' }, 413);
  const nowMs = Date.now();
  const r = await openGsEvs(raw, request.headers.get(GS_EV_SIG_HEADER), key, { subtle: crypto.subtle, nowMs, audience });
  if (!r.ok) return json({ error: r.error, ...(r.error === 'gs-stale' ? { now: nowMs } : {}) }, r.error === 'gs-shape' ? 400 : 403);
  /** @type {Map<string, any[]>} */
  const byHome = new Map();
  let bad = 0;
  for (const ev of r.batch.evs) {
    if (!gsEvValid(ev)) {
      bad++;
      continue;
    }
    const list = byHome.get(ev.ci) ?? [];
    list.push(ev);
    byHome.set(ev.ci, list);
  }
  const marks = r.batch.hs ?? null;
  // a world event's kills go to the rooms that keep the events' ledgers as well (eventKills.js), never waited on
  // past their own deadline. A character whose kill no room took is answered as failed: the game server keeps the
  // kill and sends it again, and its home applies nothing twice
  /** @type {Set<string>} */
  const untold = new Set();
  const told = tellEventKills(env, r.batch.p, r.batch.evs.filter(gsEvValid), nowMs, untold).catch((/** @type {any} */ e) => {
    console.warn('[event kills] not told', e?.message ?? e);
    for (const ev of r.batch.evs) if (gsEvValid(ev) && eventKillOf(ev)) untold.add(ev.ci);
  });
  const answers = await Promise.all(
    [...byHome].map(([ci, evs]) => askHome(env, ci, { t: 'ev', p: r.batch.p, evs, ...(marks ? { h: marks[ci] ?? null } : {}) })),
  );
  await told;
  if (marks) {
    const each = Object.fromEntries([...byHome.keys()].map((character, i) => [character, answers[i]?.ok === true && !untold.has(character) ? answers[i] : { ok: false }]));
    return json({ ok: true, homes: byHome.size, bad, r: each });
  }
  const failed = answers.filter((a) => a?.ok !== true).length + untold.size;
  if (failed) return json({ error: 'homes', failed }, 503);
  const applied = answers.reduce((n, a) => n + (Number(a.applied) || 0), 0);
  const unheld = answers.filter((a) => a.held === false).length;
  return json({ ok: true, homes: byHome.size, applied, unheld, bad });
}

/**
 * The relay's door for the game server's read of a seat's record. Only a read the game server sealed under GS_PASS_KEY
 * (src/net/gsRecLaw.js) is answered: it names its character, its account and the seat that reads, at a time held to
 * the relay's clock. A player's token opens nothing here, so a token that leaks reads no save. The read reaches only
 * its character's home, which answers the save it holds (Character _record), or `{ held: false }`, and the game
 * server then reads the vault's. A relay without the key has no door, as one without homes.
 * @param {Request} request @param {any} env
 */
export async function gsRecDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  if (!charHomesOn(env) || !env.CHARACTERS) return json({ error: 'no such room' }, 404);
  const key = await gsPassKeyOf(env);
  if (!key) return json({ error: 'no such room' }, 404);
  const raw = await bodyUpTo(request, GS_REC_MAX_BYTES);
  if (!raw) return json({ error: 'body' }, 413);
  const m = parsed(new TextDecoder().decode(raw));
  if (!m || typeof m !== 'object') return json({ error: 'body' }, 400);
  const sealed = await openGsRec(key, m, request.headers.get(GS_REC_SIG_HEADER), Date.now());
  if (!sealed) return json({ error: 'seal' }, 401);
  const rev = typeof m.rev === 'string' && GS_REC_REV_RE.test(m.rev) ? m.rev : null;
  const answer = await askHome(env, sealed.ci, { t: 'rec', player: sealed.s, rev, seat: sealed.n, at: sealed.at });
  return answer ? json(answer) : json({ error: 'homes' }, 503);
}

/** A name for an owned copy (gsEvLaw.js GS_EV_LIFE_RE): 16 hex digits. */
const lifeOf = () => Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');
/** A stored owned copy, when it is one. @param {any} o */
const ownedValid = (o) =>
  !!o && typeof o === 'object' && ownValid(o.own) && !!o.at && typeof o.at === 'object' && !!o.said && typeof o.said === 'object';
/**
 * An owned copy freshly read off a save: nothing logged, no act lent, and the producers' sequences and the changes told
 * as the save's held clock keeps them, so a batch sent again across a checkout applies once. `pend` holds the uses
 * heard for the server's skill slots until a fold writes them into the save.
 * @param {string | null} text
 */
const ownedOf = (text) => {
  const save = parsed(text);
  const held = heldOf(save?.held);
  return {
    own: ownOf(save),
    at: /** @type {Record<string, number>} */ ({ ...(held?.at ?? {}) }),
    said: /** @type {Record<string, number>} */ ({}),
    from: /** @type {any} */ (null),
    n: { loot: 0, use: 0, kill: 0, death: 0 },
    measured: false,
    pend: /** @type {Record<string, number>} */ ({}),
    // the coin the game server's loot granted, until a fold writes it into the save
    pc: 0,
    // the place rooms the relay says the character sits in (homeSeats.js)
    rooms: /** @type {string[]} */ ([]),
    tn: held?.tn ?? 0,
    tl: /** @type {any[]} */ (held?.tl ?? []),
  };
};
/**
 * A stored copy read back beside the save stored with it. A copy from before the sequences rode the save starts them
 * from the save. A stop between a fold's save and its copy leaves the copy behind: the save holds its uses, its
 * sequences and its changes, so they are taken from the save. @param {any} o @param {string | null} text
 */
function ownedSequenced(o, text) {
  const held = heldOf(parsed(text)?.held);
  if (!usesValid(o.pend)) o.pend = {};
  if (!coinIn(o.pc)) o.pc = 0;
  if (!Array.isArray(o.rooms)) o.rooms = [];
  if (!(Number.isSafeInteger(o.tn) && o.tn >= 0)) o.tn = 0;
  o.tl = toldOf(o.tl, o.tn);
  const tn = held?.tn ?? 0;
  if (tn >= o.tn) {
    o.pend = {};
    o.pc = 0;
  }
  if (tn > o.tn) {
    o.tn = tn;
    o.tl = held?.tl ?? [];
  }
  for (const [p, n] of Object.entries(held?.at ?? {})) if (!(o.at[p] >= n)) o.at[p] = n;
  return o;
}
/** The home's sequences as a fold writes them into the held clock. @param {any} o */
const sequencesOf = (o) => ({
  ...(Object.keys(o.at).length ? { at: { ...o.at } } : {}),
  ...(o.tn > 0 ? { tn: o.tn } : {}),
  ...(o.tl.length ? { tl: o.tl.map((/** @type {any} */ c) => ({ ...c })) } : {}),
});
/** The held clock `held` with the copy's sequences in place of those it carried. @param {any} held @param {any} o */
const clockOf = (held, o) => {
  const clock = { ...(heldOf(held) ?? newHeld()) };
  delete clock.at;
  delete clock.tn;
  delete clock.tl;
  return { ...clock, ...sequencesOf(o) };
};
/** How far a page's `ca` may run ahead of the home's last change: a stop lost those it told and had not stored. */
const CA_AHEAD_MAX = 1_000_000;
/** The most room a restart gives the pace back: a checkpoint's period and the wait for a reconnect (pinned by test). */
export const RESTART_ROOM_MS = 330_000;

export class Character {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    this.state = state;
    this.env = env;
    /** @type {any} the checkout held: the vault's lease and sequence, the save, and when to commit and let go */
    this.held = null;
    /** @type {Promise<void> | null} */
    this.loaded = null;
    /** @type {Promise<unknown>} every change of `held` runs here, one at a time */
    this.work = Promise.resolve();
    /** @type {Promise<void> | null} the commit in flight, which the alarm and a lend share */
    this.flight = null;
    /** the backoff while the vault is away; a restart starts it again, at the try its record keeps */
    this.retryMs = 0;
    /** @type {Map<string, number>} tokens said once, by digest, until they would have expired; kept with the record */
    this.spent = new Map();
    /** @type {WeakMap<any, ReturnType<typeof partsReader>>} */
    this.readers = new WeakMap();
    /** @type {{ text: string, rev: string } | null} the revision of the save the game server last read, hashed once a save */
    this.rev = null;
    /** @type {Map<string, { wr: string, ly: number, rev: string }>} the boss rooms told the record's revision (bossRev.js) */
    this.bossRooms = new Map();
    /** @type {{ o: any, text: string, firm: string | null } | null} the save and sky the owned copy's read was last moved to (_readNow) */
    this.readAt = null;
    /** @type {{ text: string | null, fields: Record<string, unknown> }} the server's fields of the save held, read once a save */
    this.fields = { text: null, fields: {} };
    /** the acts of the last minute, and the act from its check until its answer is written, one at a time */
    this.acts = new ActGate();
    /** the gains of the last minute */
    this.gains = new ActGate(GAINS_PER_MINUTE);
    /** the rolls the stock did not answer, logged a line a minute at most (homeStock.js) */
    this.stockUnanswered = unansweredTally();
    /** The sales that waited once for their pieces (claimBook.js claimVerdict), by their claim's id. @type {Set<string>} */
    this.saleWaits = new Set();
    /** @type {string | null} the save text as storage last took it: a gain writes no save while this is the save held */
    this.keptText = null;
    /** @type {{ text: string | null, held: ReturnType<typeof piecesOf> | null }} the pieces of the save held, read once a save */
    this.pieces = { text: null, held: null };
    /** @type {Map<string, any>} the pieces accepted since the last save, as they arrived: a change of power is read against them */
    this.arrived = new Map();
    /** @type {Map<string, number>} when each arrival nothing proved was first asked (arrivalKeyOf): it waits a while for its proof */
    this.late = new Map();
    /** @type {Map<string, number>} the buildings the character left a moment ago, and when (homeLeftRooms.js) */
    this.leftRooms = new Map();
    /** @type {any[]} a counter's pieces the stock judged stolen, waiting for the pack frame that carries them (homeTheft.js) */
    this.stolen = [];
    /** @type {Map<string, string>} the arrivals answered `wait` after their proof held, by ask, each with its print (homeProofs.js) */
    this.proofWaits = new Map();
    /** Whether this home has logged a rise of wear yet: each is counted, the first is said. */
    this.wearSaid = false;
    /** @type {{ text: string | null, firm: string | null, mps: { foot: number, ride: number, jump?: number } | null, at: number, busy: boolean, wanted: number, firmAt: number, again?: boolean }} the character's own top speeds, the save and the sky they were read off, the last ask of the judge, the last time a room wanted them and the last read of the sky */
    this.pace = { text: null, firm: null, mps: null, at: -Infinity, busy: false, wanted: -Infinity, firmAt: -Infinity };
    /** @type {{ n: number, worn: [string, number][], fx: any[] } | null} the slice of its sheet the page told last (sheetSlice.js), with the count of the save it was told after: laid again over a save taken before it */
    this.sliceSaid = null;
    /** @type {{ h: any, worn: [string, number][] } | null} the worn set a game server judged last for the character held (`h`) */
    this.wornSaid = null;
    /** @type {Promise<unknown>} the landings the rooms told, judged one at a time in the order they came (leapLaw.js) */
    this.landing = Promise.resolve();
    /** @type {{ h: any, at: number } | null} when the home last heard where the character it holds stands */
    this.leapHeard = null;
    /** @type {{ n: number, c: number } | null} the stones portals took since the page's save numbered `n`: they leave a save taken before */
    this.stoneSaid = null;
    /** @type {string | null} the last anchor the home did not take, counted once */
    this.anchorNo = null;
    /** @type {{ text: string | null, total: number }} the gold of the save held, coin and paper, read once a save */
    this.goldAt = { text: null, total: 0 };
    /** @type {{ n: number | null, m: string | null } | null} */
    this.acting = null;
    /** @type {Promise<void>} settles as the act that holds the home is written or refused: a lend waits for it */
    this.actDone = Promise.resolve();
    /** @type {{ text: string | null, skills: number[], mastered: number[], uses: number[], held: unknown, tools: Map<number, any> }} the save held's skills, clock and equipped gathering tools, read once a save */
    this.sheet = { text: null, skills: [], mastered: [], uses: [], held: null, tools: new Map() };
  }

  /** The skills, masteries and uses of the save held: a use's weighing must match them, and its count is placed on them. @param {any} h */
  _sheetOf(h) {
    if (this.sheet.text !== h.save) this._sheetSet(h.save, parsed(h.save));
    return this.sheet;
  }
  /** The skills of a save just written, so it is not read again. @param {string | null} text @param {any} save */
  _sheetSet(text, save) {
    const list = (/** @type {unknown} */ v) => (Array.isArray(v) ? v : []);
    this.sheet = {
      text,
      skills: list(save?.skills),
      mastered: list(save?.masteredSkills),
      uses: list(save?.skillUses),
      held: save?.held ?? null,
      tools: toolsWorn(save),
    };
  }
  /** The uses the home holds: the save held's, with what waits placed in the server's slots. @param {any} h */
  _usesHeld(h) {
    const uses = [...this._sheetOf(h).uses];
    for (const i of SERVER_SKILL_SLOTS) {
      while (uses.length <= i) uses.push(0);
      uses[i] = slotValue('skillUses', uses, i) + (h.owned?.pend[i] ?? 0);
    }
    return uses;
  }
  /**
   * A use's counts for the server's skill slots, kept to fold (`o.pend`) and added to the change it tells (`u`). A slot
   * whose use was weighed at another value or mastery than the save's is left out: the weight past 100 reads both.
   * @param {any} h @param {any} o @param {any} ev @param {Record<string, number>} u
   */
  _pendUses(h, o, ev, u) {
    ownModesNow(this.env);
    const sheet = this._sheetOf(h);
    for (const [s, n] of Object.entries(ev.u ?? {})) {
      const i = Number(s);
      if (!SERVER_SKILL_SLOTS.includes(i) || !(Number.isSafeInteger(n) && n > 0)) continue;
      const value = Number.isFinite(sheet.skills[i]) ? sheet.skills[i] : 0;
      if (weighedAlike(value, sheet.mastered.includes(i), ev.w?.[s])) this._placeUses(h, o, s, n, u);
    }
  }
  /**
   * `n` uses of slot `s` kept to fold and added to the change told, as many as the tally's rule places on the save held
   * and what waits, so the page and the home move the slot alike, and a use at 200 is told as none.
   * @param {any} h @param {any} o @param {string} s @param {number} n @param {Record<string, number>} u
   */
  _placeUses(h, o, s, n, u) {
    const sheet = this._sheetOf(h);
    const i = Number(s);
    const have = (Number.isFinite(sheet.uses[i]) ? sheet.uses[i] : 0) + (o.pend[s] ?? 0);
    const placed = usesAfter(have, n, Number.isFinite(sheet.skills[i]) ? sheet.skills[i] : 0, sheet.mastered.includes(i)) - have;
    if (placed <= 0) return;
    o.pend[s] = (o.pend[s] ?? 0) + placed;
    u[s] = (u[s] ?? 0) + placed;
  }
  /** A change numbered and kept to tell again (homeChange.js), the oldest let go past TOLD_MAX. @param {any} o @param {any} ch */
  _change(o, ch) {
    const c = { n: ++o.tn, ...ch };
    o.tl.push(c);
    if (o.tl.length > TOLD_MAX) o.tl.splice(0, o.tl.length - TOLD_MAX);
    return c;
  }
  /**
   * The page holds every change up to `ca`: they are told no more. A page ahead of the home applied changes a stop lost
   * before the copy was stored, so the next change is numbered past them. @param {any} h @param {unknown} ca
   */
  _heard(h, ca) {
    const o = h.owned;
    if (!o || !Number.isSafeInteger(ca) || /** @type {number} */ (ca) < 0) return;
    const n = /** @type {number} */ (ca);
    if (n > o.tn && n - o.tn <= CA_AHEAD_MAX) o.tn = n;
    o.tl = o.tl.filter((/** @type {any} */ c) => c.n > n);
  }
  /**
   * The save as a fold writes it: the uses heard for the server's slots placed by the tally's rule, and the held clock
   * with the producers' sequences and the changes told. Null when neither moved, or with `whole` when the clock did not
   * either. @param {any} h @param {boolean} [whole]
   */
  _folded(h, whole = false) {
    const o = h.owned;
    if (!o || typeof h.save !== 'string') return null;
    const held = clockOf(h.heldClock, o);
    const pend = Object.keys(o.pend).length ? o.pend : null;
    const pc = coinIn(o.pc) ? o.pc : 0;
    // with nothing waiting, the clock the sheet read off the save says whether there is a fold at all
    const kept = this._sheetOf(h).held;
    const was = heldOf(kept);
    const seqs = sequencesOf({ at: was?.at ?? {}, tn: was?.tn ?? 0, tl: was?.tl ?? [] });
    // what waits to leave the save, or to be laid on it: a thing put down for others, or wear its page told
    const handed = this._handed(h) || !!this._pieceBook(h)?.wr?.length;
    // a quest taken, its steps or its pay since the save's clock go with every commit, as a use does: a page that goes
    // with no checkpoint finds them at its next checkout
    const quested = !sameValue(/** @type {any} */ (was)?.qb ?? null, /** @type {any} */ (held).qb ?? null);
    if (!pend && !pc && !handed && !quested && (whole ? sameValue(kept, held) : sameValue(seqs, sequencesOf(o)))) return null;
    const save = parsed(h.save);
    if (!save || typeof save !== 'object' || Array.isArray(save)) return null;
    const pupil = this._pupil(o);
    const pr = pend ? practiceSpent(held.pr ?? null, pend, this._sheetOf(h), held.seconds * 1000, { pupil }) : null;
    if (pr) held.pr = pr;
    const ch = { ...(pend ? { u: pend } : {}), ...(pc ? { c: pc } : {}) };
    const next = pend || pc ? applyChange(save, ch, SERVER_SKILL_SLOTS).save : save;
    /** @type {any[]} */
    let taken = [];
    if (handed) {
      // what the character put down for others leaves the save here, so the record an act reads never holds it;
      // and the wear told is laid on its pieces
      const out = handedOut(next, /** @type {any} */ (held).pb ?? null);
      taken = out.taken;
      const pb = wearFolded(next, out.book);
      delete (/** @type {any} */ (held).pb);
      if (pb) /** @type {any} */ (held).pb = pb;
    }
    return { held, save: { ...next, held }, taken };
  }
  /**
   * Whether the save held still holds what its character put down for others (pieceBook.js handedOut): a piece
   * given or offered, or a count of a stacking kind offered since the last save. @param {any} h
   */
  _handed(h) {
    const pb = this._pieceBook(h);
    if (!pb || typeof h.save !== 'string') return false;
    if (Object.keys(pb.on ?? {}).length) return true;
    const out = [...(pb.gv ?? []), ...(pb.of ?? []).map((/** @type {[string, string]} */ [u]) => u)];
    return out.length > 0 && out.some((u) => this._piecesOf(h).by.has(u));
  }
  /**
   * A fold: what `_folded` writes, made the save held, and the uses it took no longer pending. The caller keeps the save
   * before the copy, so a stop between them finds the uses in the save once (ownedSequenced). @param {any} h
   * @param {boolean} [whole]
   */
  _fold(h, whole = false) {
    const debited = this._debit(h);
    const f = this._folded(h, whole);
    if (!f) return debited;
    // the legal standing's drift on the world's calendar, where the home holds it (homeLaw.js)
    lawDrifted(f);
    // and every faction's regard, where it holds that (standingReps.js)
    standingDrifted(f, lawNow());
    h.heldClock = f.held;
    h.save = JSON.stringify(f.save);
    // what left the save for others is kept in the piece book as it was, for the taker's home to lay (homeServedArrivals.js)
    const kept = handedKept(this._pieceBook(h), f.taken);
    this._servedSet(h, kept.book, kept.out);
    this._sheetSet(h.save, f.save);
    h.owned.pend = {};
    h.owned.pc = 0;
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    return true;
  }
  /**
   * A court's record `cr` on save `next`: where it finds guilty, the stolen goods taken (homeLaw.js lawSeized) and the
   * ids dropped numbered as changes, the held clock and the save's with them. Answers the changes. @param {any} h
   * @param {any} next @param {any} cr
   */
  _seized(h, next, cr) {
    const ids = lawSeized(next, cr);
    if (!ids?.length || !h.owned) return [];
    const out = [];
    for (let i = 0; i < ids.length; i += CHANGE_PIECES_MOST) out.push(this._change(h.owned, { x: ids.slice(i, i + CHANGE_PIECES_MOST) }));
    next.held = h.heldClock = clockOf(h.heldClock, h.owned);
    console.log(`law: ${h.id} the court took ${ids.length} stolen piece(s)`);
    return out;
  }
  /** A fold, kept: the save first, then the copy. @param {any} h */
  async _foldKept(h) {
    if (!this._fold(h)) return false;
    await this._keep(true);
    await this._keepOwn();
    return true;
  }
  /** The save the game server reads: the save held with the uses that wait, read without a write. @param {any} h */
  _recordText(h) {
    const o = h.owned;
    const pc = coinIn(o?.pc) ? o.pc : 0;
    if (!o || (!Object.keys(o.pend).length && !pc)) return h.save;
    const save = parsed(h.save);
    if (!save || typeof save !== 'object' || Array.isArray(save)) return h.save;
    const ch = { ...(Object.keys(o.pend).length ? { u: o.pend } : {}), ...(pc ? { c: pc } : {}) };
    return JSON.stringify(applyChange(save, ch, SERVER_SKILL_SLOTS).save);
  }

  /** The server's fields of the save held. @param {any} h */
  _fieldsOf(h) {
    if (this.fields.text !== h.save) this.fields = { text: h.save, fields: serverFieldsOf(parsed(h.save)) };
    return this.fields.fields;
  }
  /** The fields a checkpoint kept against the page, logged when they change. @param {any} h @param {string[]} kept */
  _keptSaid(h, kept) {
    const now = kept.join(', ');
    if ((h.keptSaid ?? '') === now) return false;
    console.log(now ? `fields: ${h.id} kept ${now}` : `fields: ${h.id} agrees again`);
    h.keptSaid = now;
    return true;
  }

  /**
   * The held clock run to `now`, and the instant it counts to: each second a live socket holds the character, and with
   * none, up to `heldTo`, the end of the wait for a reconnect after a drop. Time no socket held is never counted.
   * @param {any} h @param {number} [now] @param {boolean} [live]
   */
  _heldNow(h, now = Date.now(), live = this._live()) {
    const from = h.heldAt ?? now;
    const to = live ? now : Math.max(from, Math.min(now, h.heldTo ?? from));
    const s = Math.floor((to - from) / 1000);
    return { clock: heldTicked(heldOf(h.heldClock) ?? newHeld(), s), at: to < now ? now : from + s * 1000 };
  }
  /** The held clock run to `now` and kept on the record. @param {any} h @param {number} [now] @param {boolean} [live] */
  _heldFold(h, now = Date.now(), live = this._live()) {
    const { clock, at } = this._heldNow(h, now, live);
    h.heldClock = clock;
    h.heldAt = at;
  }
  /**
   * Before a let-go's commit: the held clock run to now and written into the save, since the last checkpoint's save
   * holds only the time to that checkpoint, and the uses heard folded with it. A save no page stamped is left as it
   * stands: the page's next hello finds such a save by its sequence, which this commit would move, and what it did not
   * fold waits for the next checkout (_park). Answers whether the save changed; the caller keeps it, then the copy.
   * @param {any} h
   */
  _heldOut(h) {
    this._heldFold(h);
    const save = parsed(h.save);
    if (h.dead || !save || typeof save !== 'object' || Array.isArray(save)) return false;
    if (typeof save[HOME_STAMP_FIELD] !== 'string') return false;
    if (h.owned) return this._fold(h, true);
    if (sameValue(save.held, h.heldClock)) return false;
    h.save = JSON.stringify({ ...save, held: h.heldClock });
    h.dirty = true;
    h.due ??= Date.now();
    return true;
  }
  /** The held waits an answer tells (`w`, real seconds), the open ones left out. @param {any} h */
  _told(h) {
    if (!h) return {};
    const w = Object.entries(heldWaits(this._heldNow(h).clock)).filter(([, s]) => s > 0);
    // and the groups the server holds (heldGroups.js), so the page asks their acts and writes their fields as told
    const hg = groupsSaid();
    if (hg.hg) return { ...(w.length ? { w: Object.fromEntries(w) } : {}), ...skillsSaid(), ...hg };
    // and whether every skill slot is the server's, so the page tallies none of them and writes each one told
    const ss = skillsSaid();
    if (ss.ss) return w.length ? { w: Object.fromEntries(w), ...ss } : ss;
    return w.length ? { w: Object.fromEntries(w) } : {};
  }

  /** @param {() => Promise<unknown>} fn */
  _serial(fn) {
    fn = metricsAround(this, fn);
    const run = this.work.then(fn, fn);
    this.work = run.catch(() => {});
    return run;
  }
  _ready() {
    return (this.loaded ??= this._load());
  }
  async _load() {
    const meta = await this.state.storage.get(META);
    if (!meta) return;
    const { spent = [], ...rec } = meta;
    const now = Date.now();
    for (const [k, until] of spent) if (until > now) this.spent.set(k, until);
    const keys = Array.from({ length: rec.parts ?? 0 }, (_, i) => partKey(rec.gen, i));
    const got = new Map();
    for (let i = 0; i < keys.length; i += STORE_KEYS_MAX)
      for (const [k, v] of await this.state.storage.get(keys.slice(i, i + STORE_KEYS_MAX))) got.set(k, v);
    const parts = keys.map((k) => got.get(k));
    // a save that will not come back whole cannot be committed: the vault's own stands
    const whole = parts.every((p) => typeof p === 'string');
    // a commit out when the home stopped may have landed: its answer is lost, as one the line dropped
    const unsure = rec.unsure === true || rec.out === true;
    this.held = { ...rec, save: whole ? parts.join('') || null : null, dirty: whole && rec.dirty, unsure, out: false, going: false };
    this.keptText = this.held.save;
    // a copy that will not come back is read again off the save the home holds, which the page last sent
    const owned = await this.state.storage.get(OWN_KEY);
    this.held.owned = ownedValid(owned) ? ownedSequenced(owned, this.held.save) : whole ? ownedOf(this.held.save) : null;
    // late uses beside a held character were taken at its checkout, and a stop came before they were let go
    await this.state.storage.delete(LATE_KEY);
    // a lend cut off before it answered: the page asks again
    if (this.held.lent?.until == null) this.held.lent = null;
    // a restart takes the sockets with it, and no close comes: with none left that said hello, the wait starts now
    if (this.held.linger == null && !this._live()) {
      this.held.linger = now + HOME_LINGER_MS;
      // how long a socket held it before the stop is not known, so none of that time is held, only a drop's wait. The
      // pace gets the time since the last fold back as room, at most a checkpoint's period and the wait
      const lost = this.held.heldAt == null ? 0 : Math.min(now - this.held.heldAt, RESTART_ROOM_MS);
      const clock = heldOf(this.held.heldClock);
      if (clock?.pr && lost > 0) this.held.heldClock = { ...clock, pr: practiceLost(clock.pr, lost) };
      this.held.heldAt = now;
      this.held.heldTo = this.held.linger;
      await this._keep();
      await this._arm();
    }
  }

  /** The record in storage, and the save too when `withSave`: its parts written first, the record pointing at them. */
  async _keep(withSave = false) {
    const st = this.state.storage;
    const h = this.held;
    if (!h) return;
    const { save, ...rest } = h;
    // the owned copy has its own key (_keepOwn)
    delete rest.owned;
    // the tokens said here go with the record, so a restart takes none of them twice
    const meta = { ...rest, spent: [...this.spent] };
    if (!withSave) return st.put(META, meta);
    const was = { gen: h.gen ?? 0, parts: h.parts ?? 0 };
    const text = save ?? '';
    const gen = was.gen + 1;
    const parts = Math.ceil(text.length / STORE_PART_CHARS);
    const keys = Array.from({ length: parts }, (_, i) => partKey(gen, i));
    for (let i = 0; i < keys.length; i += STORE_KEYS_MAX)
      await st.put(
        Object.fromEntries(
          keys.slice(i, i + STORE_KEYS_MAX).map((k, j) => [k, text.slice((i + j) * STORE_PART_CHARS, (i + j + 1) * STORE_PART_CHARS)]),
        ),
      );
    h.gen = gen;
    h.parts = parts;
    await st.put(META, { ...meta, gen, parts });
    this.keptText = save ?? null;
    const old = Array.from({ length: was.parts }, (_, i) => partKey(was.gen, i));
    for (let i = 0; i < old.length; i += STORE_KEYS_MAX) await st.delete(old.slice(i, i + STORE_KEYS_MAX));
    void this._bossRevTold().catch(() => null);
  }
  /** The owned copy in storage. */
  async _keepOwn() {
    const o = this.held?.owned;
    if (o) await this.state.storage.put(OWN_KEY, o);
    void this._bossRevTold().catch(() => null);
  }
  /**
   * The record the game server reads, kept: its revision told to the boss rooms that read it, where it moved
   * (bossRev.js). Nothing while no boss room reads it, an act is lent or the character goes, as _record answers.
   */
  async _bossRevTold() {
    const h = this.held;
    if (!this.bossRooms.size || !h || h.lent || h.going) return;
    const text = this._spent(h, this._recordText(h));
    if (typeof text !== 'string') return;
    if (this.rev?.text !== text) this.rev = { text, rev: await digest16(text) };
    bossRevTell(this.env, this.bossRooms, h.id, await bossRevOf(this.rev.rev, h.firm));
  }
  /**
   * The record as a big boss's room `rm` reads it (bossDoor.js), by the revision such a room keeps (bossRev.js). The
   * game server runs no room there whose events would read the sky again, so this read does.
   * @param {string} player @param {string | null} rev @param {unknown} rm
   */
  async _bossRecord(player, rev, rm) {
    const answer = await bossRecordOf(await this._record(player, null), rev);
    bossRoomRead(this.bossRooms, rm, answer);
    if (answer.held && this.held) this._firmAsk(this.held);
    return answer;
  }
  /** The record and the owned copy in one write, the save left as it is stored: all a gain writes. A save that a
   *  fold moved and nothing stored yet goes whole first, so the copy never says coin is in a save that lacks it. */
  async _keepLight() {
    const h = this.held;
    if (!h) return;
    if (h.save !== this.keptText) {
      await this._keep(true);
      return this._keepOwn();
    }
    const rest = { ...h };
    delete rest.save;
    delete rest.owned;
    await this.state.storage.put({ [META]: { ...rest, spent: [...this.spent] }, ...(h.owned ? { [OWN_KEY]: h.owned } : {}) });
    void this._bossRevTold().catch(() => null);
  }

  /**
   * Where the home keeps pieces, every single piece of the save it hands a page carries an id: one that has none is
   * given one here, so what a character held before is taken as it stands. The save is stored when any was stamped.
   * @param {any} h
   */
  async _stamped(h) {
    if (sessionClaimMode(this) === 'off' || typeof h?.save !== 'string' || h.dead) return;
    const save = parsed(h.save);
    if (!save || typeof save !== 'object' || Array.isArray(save) || !stampedPieces(save, mintItemId)) return;
    h.save = JSON.stringify(save);
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    await this._keep(true);
  }
  /** The gold the page said it paid out and the save does not show yet (`o.pd`): a whole number past 0. @param {any} h */
  _paidOut(h) {
    return coinIn(h?.owned?.pd) ? h.owned.pd : 0;
  }
  /** `text`, a save, with the gold paid out taken off it, coin first: read, never kept. @param {any} h @param {string | null} text */
  _spent(h, text) {
    const pd = this._paidOut(h);
    const save = pd && typeof text === 'string' ? parsed(text) : null;
    if (!save || typeof save !== 'object' || Array.isArray(save)) return text;
    return JSON.stringify(applyChange(save, { c: -pd }).save);
  }
  /** The gold paid out written into the save held, so a fold and a commit carry it. Answers whether the save moved. @param {any} h */
  _debit(h) {
    if (!this._paidOut(h) || typeof h.save !== 'string') return false;
    h.save = /** @type {string} */ (this._spent(h, h.save));
    h.owned.pd = 0;
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    return true;
  }
  /** The gold the home holds now, coin and paper: the save's, the coin that waits, less what was paid out. @param {any} h */
  _goldHeld(h) {
    if (this.goldAt?.text !== h.save) {
      const g = countGold(parsed(h.save));
      this.goldAt = { text: h.save, total: g.c + g.p };
    }
    return this.goldAt.total + (coinIn(h.owned?.pc) ? h.owned.pc : 0) - this._paidOut(h);
  }
  /**
   * What another character's home asks this one to give up (pieceBook.js giveVerdict, claimBook.js roomGiven): a
   * piece away from this character, so many of a stack it put down, or gold that left its purse. Given once, out of
   * what the home holds as away. Answers `{ ok }`.
   * @param {any} m
   */
  _give(m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h?.owned || h.dead || sessionClaimMode(this) === 'off') return { ok: false };
      // what the home took in on the page's word goes to nobody (handOverLaw.js)
      const gate = handOverModeOf(this.env);
      const banks = gate === 'off' ? 0 : goldTotalOf({ bankAccounts: parsed(h.save)?.bankAccounts });
      const why = gate === 'off' ? null : pileUnproved(h.heldClock, m, this._piecesOf(h).counts, this._goldHeld(h) + banks);
      if (handOverSaid(why, gate, h.id)) return { ok: false };
      // a hand-over stands in a place: the taker's seat, its own home's word, where this character put it down
      const mode = sessionClaimMode(this);
      const away = handPlaceRefused((heldOf(h.heldClock) ?? newHeld()).hw, m.at);
      if (away) {
        console.log(`gains: ${h.id} ${mode} hand-over: ${away}`);
        h.flags = flagsWith(h.flags, mode === 'on' ? `hand-${away}` : `log-hand-${away}`);
        if (mode === 'on') return { ok: false };
      }
      /** @type {any} the piece or the stack's records as this home held them, for the taker's home to lay */
      let given = null;
      if (m.gold !== undefined) {
        const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
        const g = roomGiven(clock.cb ?? null, m.gold);
        if (!g.ok) return { ok: false };
        delete clock.cb;
        h.heldClock = g.book ? { ...clock, cb: g.book } : clock;
      } else {
        const v = giveVerdict(this._pieceBook(h), m);
        if (!v.ok) return { ok: false };
        this._pieceBookSet(h, v.book);
        // a save lent to an act is not the home's to write: the piece left it when it was put down
        if (!h.lent && this._handed(h)) this._fold(h);
        // what it kept of it, or the save held where it still holds it
        const g = handedGiven(this._pieceBook(h), m, this._piecesOf(h));
        this._pieceBookSet(h, g.book);
        given = g.given;
      }
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await this._keepLight();
      await this._arm();
      return { ok: true, ...(given ?? {}) };
    });
  }
  /** The pieces of the save held (pieceBook.js piecesOf), read once a save. @param {any} h */
  _piecesOf(h) {
    if (this.pieces.text !== h.save || !this.pieces.held) this.pieces = { text: h.save, held: piecesOf(parsed(h.save)) };
    return /** @type {ReturnType<typeof piecesOf>} */ (this.pieces.held);
  }
  /** The wear a big boss's casts spent laid in the piece book as told wear (pieceBook.js wearSpent), and stored. @param {any} h @param {any[]} spends */
  async _wearSpent(h, spends) {
    let book = this._pieceBook(h);
    for (const ev of spends) book = wearSpent(book, this._piecesOf(h).by.get(ev.u) ?? this.arrived.get(ev.u) ?? null, ev);
    this._pieceBookSet(h, book);
    await this._keepLight();
  }
  /** The home's piece book, as the held clock carries it. @param {any} h */
  _pieceBook(h) {
    return /** @type {any} */ (heldOf(h.heldClock) ?? newHeld()).pb ?? null;
  }
  /** The piece book kept on the held clock. @param {any} h @param {unknown} book */
  _pieceBookSet(h, book) {
    const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
    delete clock.pb;
    const pb = pieceBookOf(book);
    h.heldClock = pb ? { ...clock, pb } : clock;
  }
  /**
   * The piece book `book` kept, and the grants its bound let go (`out`) laid in the save at once: nothing the server
   * granted waits on the page past what the book holds (homeArrivals.js servedLaid). A save lent to an act is not
   * the home's to write: those are let go, and said. @param {any} h @param {any} book @param {{ it: any, n: number }[]} out
   */
  _servedSet(h, book, out) {
    const laid = out.length && !h.lent ? servedLaid(h.save, book, out) : null;
    if (out.length) console.log(`gains: ${h.id} pieces: ${out.reduce((t, r) => t + r.n, 0)} granted ${laid ? 'laid at once' : 'let go'}, past the records kept`);
    this._pieceBookSet(h, laid ? laid.book : book);
    if (!laid) return;
    h.save = laid.save;
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  }
  /**
   * Whether an arrival nothing proves may yet be proved. The game server tells the home of a grant a moment after
   * its page holds the piece, so an arrival waits from its first ask until ARRIVAL_LATE_MS have passed, and the
   * page asks again. One not asked for four times as long starts afresh. @param {{ it: any }} a
   */
  _late(a) {
    const key = arrivalKeyOf(a);
    const now = Date.now();
    const first = this.late.get(key);
    const from = first !== undefined && now - first < ARRIVAL_LATE_MS * 4 ? first : now;
    this.late.delete(key);
    this.late.set(key, from);
    if (this.late.size > ARRIVAL_LATE_KEPT) this.late.delete(this.late.keys().next().value);
    return now - from < ARRIVAL_LATE_MS;
  }

  /** A piece the game server granted, taken into the piece book: a single piece by its id, a stack as room to rise.
   *  @param {any} h @param {any} it */
  _granted(h, it) {
    const b = { ...(this._pieceBook(h) ?? {}) };
    if (stacks(it)) {
      const k = stackKeyOf(it);
      b.sk = { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + countOf(it) };
      // its record, kept in the book, is the one laid when it arrives and the one a checkpoint holds the room to
      const r = servedPut(b, 'g', [{ it, n: countOf(it) }]);
      this._servedSet(h, r.book, r.out);
      console.log(`items: ${h.id} grant of the game server: ${arrivalNamed({ it, n: countOf(it) })}; server ${pieceTold(it)}`);
      return true;
    }
    if (typeof it?.uid !== 'string' || !PIECE_UID_RE.test(it.uid)) return false;
    b.ar = [...(b.ar ?? []), [it.uid, powerPrint(it)]].slice(-ACCEPTED_MAX);
    this.arrived.set(it.uid, it);
    // and what is known of it and its wear, so a restart lays the same
    this._pieceBookSet(h, pieceMarked(b, 'g', it));
    console.log(`items: ${h.id} grant of the game server: ${arrivalNamed({ it })}; server ${pieceTold(it)}`);
    return true;
  }

  /**
   * Pieces the page asks for (pieceBook.js): arrivals, and changes of a held piece's power. Each is answered on what
   * the home holds, in memory, with no save written: accepted under an id, held already, or refused. A piece accepted
   * stays in the piece book until a save holds it. A rule that spoke is counted, as a gain's is. Answers `packed`.
   * The save held takes each piece accepted at once as well (homeArrivals.js), so the record the game server reads holds it.
   * @param {any} ws @param {any} m
   */
  _pack(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'packed', q, ok: false, why });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      const mode = sessionClaimMode(this);
      if (mode === 'off') return no('off');
      if (!packFrameOk(m)) return no('shape');
      if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      const log = mode === 'log';
      // what nothing proves is kept, marked, and its reason logged where the setting says so; gold is held either
      // way, and so is gear: a weapon, armour, anything enchanted (pieceBook.js gearPiece)
      const keep = !log && unprovedKeptOf(this.env);
      const laxOf = (/** @type {any[]} */ ...its) => log || (keep && !its.some(gearPiece));
      const tag = keep ? 'keep' : mode;
      /** @type {string[]} each piece kept on the page's word, and why the rules would refuse it */
      const whys = [];
      // and every piece the frame tells of, whatever its answer, a line of its own (homeItemLog.js)
      const seen = itemLog(h.id, tag, (h.owned.rooms ?? []).at(-1) ?? 'no room');
      const held = this._piecesOf(h);
      const was = this._pieceBook(h);
      let book = was;
      let flags = flagsOf(h.flags);
      /** @type {string[]} */
      const spoke = [];
      /** @type {string[]} */
      const named = [];
      const rs = [];
      // what the character put down for others, told as it did it: only what the home holds can be offered
      const hands = { by: new Map([...held.by, ...this.arrived]), counts: held.counts };
      let offeredGold = 0;
      // what the character sold to a counter: its no more at once, its worth the room its sale's gold is paid from
      let soldWorth = 0;
      let soldOver = 0;
      // the realism kit's bandages used up: gone for nowhere, and each a use of Medical (homeSkills.js)
      let bandaged = 0;
      const priced = await salePricesAsked(this, h, m.of ?? [], (o) => soldPiece(o, hands, lawfulItem), stockLawNow(this.env));
      // a sold piece no counter priced is not sold: it is not taken, stays the character's, and the log says why
      const atOnce = salesPaidAtOnce(mode, stockLawNow(this.env));
      const heldBack = log ? null : saleHeldBack(h, m.of ?? [], priced, (o) => soldPiece(o, hands, lawfulItem), stockLawNow(this.env));
      let unsold = 0;
      /** @type {({ uid: string } | { key: string, n: number })[]} the sold pieces not taken, for the page to put back */
      const un = [];
      for (const o of m.of ?? []) {
        if (heldBack && o.g === undefined && o.sold === 1 && !priced.has(o) && soldPiece(o, hands, lawfulItem)) {
          unsold++;
          seen.note('out', 'not sold, no counter priced it', offerNamed(o, hands.by));
          un.push(typeof o.uid === 'string' ? { uid: o.uid } : { key: o.key, n: o.n });
          continue;
        }
        if (o.g === undefined) {
          const offered = offerVerdict(book, hands, o);
          book = offered.book;
          const used = offered.ok ? bandageUsed(book, o, hands) : null;
          if (used) book = used.book;
          if (used) bandaged += used.n;
          // a piece used up to mend others: gone for nowhere, and each it mended may rise once (mendLaw.js)
          const mend = offered.ok && !used ? mendCaused(book, o, hands) : null;
          if (mend) book = mend;
          // what the Broker takes: a ware's embers, kept as her prover's credit, or a ware dismantled for its embers (homeBroker.js)
          const paid = offered.ok && !used && !mend ? brokerOffered(book, h.heldClock, hands, o) : null;
          if (paid) ({ book, held: h.heldClock } = paid);
          const sold = offered.ok && o.sold === 1 ? soldPiece(o, hands, lawfulItem) : null;
          seen.note('out', !offered.ok ? 'refused, the home does not hold it' : sold ? 'sold' : used ? 'used, a bandage' : mend ? 'used to mend' : paid ? paid.note : 'put down or used up', offerNamed(o, hands.by), { server: typeof o.uid === 'string' ? hands.by.get(o.uid) : undefined });
          if (!sold || !giveVerdict(book, sold.give).ok) continue;
          book = giveVerdict(book, sold.give).book;
          // a piece bought at a counter fetches no more than the home took for it
          const room = soldRoomOf(book, sold.give, priced.get(o) ?? itemWorth(sold.worthOf));
          // a piece the home took in on the page's word sells for gold marked so
          const marked = soldUnproved(room.book, sold.give, room.room);
          book = marked.book;
          soldWorth += room.room;
          soldOver += marked.over;
        } else {
          const n = Math.min(o.g, Math.max(0, this._goldHeld(h)));
          h.owned.pd = this._paidOut(h) + n;
          offeredGold += n;
          seen.note('out', 'gold put down', `${n} of ${o.g} gold`);
        }
      }
      // a piece another character put down for this one: that character's home gives it up, once
      /** @type {Set<string>} */
      const granted = new Set();
      /** @type {Map<string, { it: any, n: number }[]>} the server's records of each stack arrival, by its ask (homeServedArrivals.js) */
      const served = new Map();
      /** @type {Map<string, any>} the server's record of each single arrival, by its ask */
      const copies = new Map();
      for (const a of m.as ?? []) {
        if (a.k !== 'pile' || typeof a.from !== 'string' || a.from === h.id) continue;
        if (stacks(a.it)) {
          const k = stackKeyOf(a.it);
          const need = (a.n ?? countOf(a.it)) - (held.counts.get(k) ?? 0) + (book?.on?.[k] ?? 0) - (book?.sk?.[k] ?? 0);
          const gave = need > 0 ? await askHome(this.env, a.from, { t: 'give', key: k, n: need, at: seatFor(h.owned.rooms ?? [], 'any') }) : null;
          if (gave?.ok) book = pieceBookOf({ ...(book ?? {}), sk: { ...(book?.sk ?? {}), [k]: (book?.sk?.[k] ?? 0) + need } });
          // the stack goes in as the giver's home held it, never as the page says it came
          if (gave?.ok && takenOf(gave.its)) served.set(a.i, /** @type {any} */ (takenOf(gave.its)));
        } else if (typeof a.it.uid === 'string' && PIECE_UID_RE.test(a.it.uid) && (!held.by.has(a.it.uid) || (book?.gv ?? []).includes(a.it.uid))) {
          // a piece this character gave away since its last save may come back from the one who has it now
          const gave = await askHome(this.env, a.from, { t: 'give', uid: a.it.uid, print: powerPrint(a.it), at: seatFor(h.owned.rooms ?? [], 'any') });
          if (gave?.ok) granted.add(a.it.uid);
          if (gave?.ok && gave.it && typeof gave.it === 'object') copies.set(a.i, gave.it);
          // what the giver's home kept of it: what is known of it and its wear, laid on the print the giver held
          const mk = gave?.ok && Array.isArray(gave.mk) ? markedCopy(a.it, [powerPrint(a.it), gave.mk[0], gave.mk[1]]) : null;
          if (mk) copies.set(a.i, mk);
        }
      }
      // an arrival or a change of a proved kind is its prover's word first (homeProofs.js)
      const lv = this._fieldsOf(h).level;
      /** @type {Record<string, number>} the room each kind had before a proof gave any */
      const unproved = { ...(book?.sk ?? {}) };
      const atOf = proofAtOf(h, this.env, mode, Number.isSafeInteger(lv) && lv >= 1 ? lv : 1, parsed, this._heldNow(h).clock);
      // a held piece is the home's copy as it stands: a change taken since the save, else the save's
      const proofs = await packProved(heldOf(h.heldClock) ?? newHeld(), book, flags, m, (u) => this.arrived.get(u) ?? held.by.get(u), atOf, { log, again: this.proofWaits });
      ({ book, flags } = proofs);
      flags = watchedArrived(flags, m.as ?? [], proofs);
      h.heldClock = proofs.held;
      // what only a place's stock explains is asked of it, in one ask: a list gives a piece up once (homeStock.js).
      // The place is the building the character stands in, or the town whose yards stand in its streets
      const seat = seatFor(h.owned.rooms ?? [], 'town');
      // a quest's piece is proved by its take (questBook.js): the piece the judge minted for it, once
      const quested = questArrivals(questBookHeld(h), m.as ?? [], { rooms: h.owned.rooms ?? [], log });
      if (quested.proved.size) h.heldClock = clockQuested(h.heldClock, quested.book);
      // a quest's piece packed before its steps is kept on its take under the id answered (homeQuestPieces.js)
      const mostOf = (/** @type {any} */ a) => {
        const k = stackKeyOf(a.it);
        return (held.counts.get(k) ?? 0) - (book?.on?.[k] ?? 0) + (book?.sk?.[k] ?? 0);
      };
      const keptIn = log ? new Map() : questPiecesKeptIn(h, m.as ?? [], quested.waits, mostOf);
      // a counter's pieces the stock judged stolen arrive for nothing, once each (homeTheft.js)
      this.stolen = stolenArrivals(this.stolen, m.as ?? [], quested, Date.now());
      for (const [k, n] of Object.entries(quested.room)) book = pieceBookOf({ ...(book ?? {}), sk: { ...(book?.sk ?? {}), [k]: (book?.sk?.[k] ?? 0) + n } });
      // the room a proof gave is a record from here, as a grant's: what arrives of its kind is laid as that mint
      const minted = log ? { book, out: [] } : provedKept(book, unproved, m.as ?? [], new Set([...proofs.spends.keys(), ...quested.proved]));
      book = minted.book;
      const asks = stockAsksOf((m.as ?? []).filter((/** @type {any} */ a) => !quested.proved.has(a.i) && !quested.waits.has(a.i) && !proofs.stocked.has(a.i) && !proofs.no.has(a.i)), held, book, this.arrived);
      // a shelf's piece is paid for out of the gold the home holds: where the home only watches, none is refused for gold
      const funds = log ? {} : { gold: Math.max(0, this._goldHeld(h)) };
      // what a search turned up is asked where the character searched: any place it sits, a dungeon and the road too
      /** @type {{ i: string, ask: any, got: boolean | null, cost: number, ps?: unknown }[]} each ask with the stock's word: null where it did not answer */
      const wants = [];
      for (const [group, at, wide] of stockSeatsOf(asks, seat, seatFor(h.owned.rooms ?? [], 'any'))) {
        const answer = await askStock(this.env, { id: h.id, seat: at, take: group.map((w) => w.ask), ...funds, ...(wide ? { wide: true } : {}), ...counterHaggle(this, h, stockLawNow(this.env)) });
        const got = Array.isArray(answer?.got) ? answer.got : null;
        for (const [n, w] of group.entries()) wants.push({ ...w, got: got ? got[n] === true : null, cost: got && Number.isSafeInteger(answer.cost?.[n]) && answer.cost[n] > 0 ? answer.cost[n] : 0, ps: answer?.ps?.[n] });
      }
      // a piece bought just before the door is taken off the shelf of the building it was bought in (homeLeftRooms.js)
      const goldNow = log ? 0 : Math.max(0, this._goldHeld(h));
      await askLeftRooms(wants, leftSeatsOf(this.leftRooms, seat, Date.now()), (at, take, gold) => askStock(this.env, { id: h.id, seat: at, take, ...(log ? {} : { gold }), ...counterHaggle(this, h, stockLawNow(this.env)) }), goldNow);
      // a purchase told under the least any counter asks costs that least, or is refused, in either mode (homeCounterFloor.js)
      const floors = counterFloors(m.as ?? [], asks, wants, Math.max(0, this._goldHeld(h)));
      /** @type {Set<string>} */
      const stocked = new Set([...quested.proved, ...proofs.stocked]);
      // a piece a receipt's roll holds is proved by it, once (homeSpoils.js)
      ({ book } = spoilsArrived(h, m.as ?? [], held, book, this.arrived, stocked, { served, copies }));
      /** @type {Map<string, { cost: number, key?: string, n?: number, owed?: number, each?: number }>} what each arrival off a shelf costs */
      const costs = new Map();
      const short = new Set(floors.short);
      /** @type {Set<string>} the single pieces a shelf gave up: new pieces, whose ids the home mints */
      const shelved = new Set();
      for (const w of wants) {
        if (w.got === null || floors.short.has(w.i)) continue;
        if (!w.got && w.cost > 0) short.add(w.i);
        if (!w.got) continue;
        // what the list gave up is laid as the stock holds it (homeServedArrivals.js)
        const gave = takenOf(w.ps);
        if (gave && w.ask.s) served.set(w.i, gave);
        else if (gave) copies.set(w.i, gave[0].it);
        if (w.cost > 0) costs.set(w.i, { cost: w.cost, ...(w.ask.s ? { key: w.ask.s, n: w.ask.n } : {}) });
        const k = w.ask.s;
        if (k) book = pieceBookOf({ ...(book ?? {}), sk: { ...(book?.sk ?? {}), [k]: (book?.sk?.[k] ?? 0) + (w.ask.n ?? 0) } });
        else stocked.add(w.i);
        if (!k) shelved.add(w.i);
      }
      for (const [i, charge] of floors.charges) if (!short.has(i)) costs.set(i, charge);
      /** @type {Map<string, number>} the stacks a place's stock gave up, by arrival: rounds of them go in the save at once */
      const fromStock = new Map(wants.filter((w) => w.got === true && typeof w.ask.s === 'string').map((w) => [w.i, w.ask.n ?? 0]));
      /** @type {{ it: any, n: number }[]} */
      const rounds = [];
      /** @type {{ a: any, uid: string | null }[]} every arrival the home takes, with the id it answers: the save's at once */
      const accepted = [];
      // the stock did not answer: where the rules are held its arrivals stand as they are, and are asked again
      // and a quest's piece waits for its quest's steps
      const waits = new Set(log ? [] : [...wants.filter((w) => w.got === null).map((w) => w.i), ...[...quested.waits].filter((i) => !(m.as ?? []).some((/** @type {any} */ a) => a.i === i && laxOf(a.it)))]);
      let bought = 0;
      // what purchases told under the least a counter asks still owe
      let owed = 0;
      for (const a of m.as ?? []) {
        // a piece the home took already, asked again with no id because its answer was lost: the same id once more
        const takenAs = proofs.taken.get(a.i);
        if (takenAs) {
          seen.arrival(a, 'proved', { said: null, by: 'the home held it', server: held.by.get(takenAs) ?? this.arrived.get(takenAs) ?? null });
          rs.push({ i: a.i, uid: takenAs });
          continue;
        }
        // its prover refused it, or its proof may yet come
        const nay = proofs.no.get(a.i);
        if (nay && nay !== 'wait') spoke.push(`${a.k} ${nay}`);
        if (nay) {
          if (nay !== 'wait') seen.arrival(a, 'refused', { said: nay, why: 'its prover refused it' });
          rs.push({ i: a.i, no: nay });
          continue;
        }
        if (keptIn.has(a.i)) {
          const kept = keptIn.get(a.i);
          seen.arrival(a, 'kept on its quest until the quest is done', { by: 'its quest' });
          rs.push(typeof kept === 'number' ? { i: a.i, no: 'kept', most: kept } : { i: a.i, uid: kept });
          continue;
        }
        // under a take's key, yet no piece its judge minted and nobody packed: no step makes it one
        if (!laxOf(a.it) && quested.waits.has(a.i)) {
          rs.push({ i: a.i, no: 'source', ...(stacks(a.it) ? { most: Math.max(0, mostOf(a)) } : {}) });
          flags = flagsWith(flags, 'item-source');
          spoke.push(`${a.k} source`);
          seen.arrival(a, 'refused', { said: 'source', why: 'it carries the key of a quest and is not the piece the server made for that quest' });
          continue;
        }
        if (waits.has(a.i)) {
          rs.push({ i: a.i, no: 'wait' });
          continue;
        }
        // the character does not hold the gold the shelf's piece costs: the piece stays on the shelf
        if (short.has(a.i)) {
          rs.push({ i: a.i, no: 'gold', ...(stacks(a.it) ? { most: Math.max(0, mostOf(a)) } : {}) });
          seen.arrival(a, 'refused', { said: 'gold', why: 'the character does not hold the gold it costs' });
          flags = flagsWith(flags, 'item-gold');
          continue;
        }
        const late = this._late(a);
        const v = arrivalVerdict(book, a, { held, granted, stocked, fresh: shelved, lawful: lawfulItem, mint: mintItemId, log: laxOf(a.it), late });
        book = v.book;
        // rounds go in as the list gave them up: none it holds no record of
        if (!v.no && fromStock.has(a.i) && served.get(a.i)?.length) rounds.push({ it: served.get(a.i)?.[0]?.it, n: /** @type {number} */ (fromStock.get(a.i)) });
        if (!v.no) accepted.push({ a, uid: v.uid ?? (v.has && typeof a.it?.uid === 'string' ? a.it.uid : null) });
        // a stack held to the home's count keeps what it allowed: the character's own come back is laid from its records
        else if (stacks(a.it) && Number.isSafeInteger(v.most) && /** @type {number} */ (v.most) > 0) accepted.push({ a: { ...a, n: v.most }, uid: null });
        if (!v.no) this.late.delete(arrivalKeyOf(a));
        // an arrival that waits for its proof is no rule's word yet
        const said = late && v.no === 'wait' ? null : (v.no ?? v.why);
        if (said) {
          flags = flagsWith(flags, v.no ? `item-${v.no}` : `log-item-${said}`);
          spoke.push(`${a.k} ${said}`);
          named.push(`${arrivalNamed(a)} (${arrivalOrigin(a)})`);
          if (laxOf(a.it) && !v.no) whys.push(`${arrivalNamed(a)} (${arrivalOrigin(a)}): ${keptWhy(said)}`);
        }
        // a fresh piece is the home's as the server made it: what is known of it and its wear are never the page's
        // a piece no record is held for is laid as the least, but a prover's, which proved its print (homeProofs.js)
        const rec = copies.get(a.i) ?? quested.copies.get(a.i);
        const least = () => (proofs.stocked.has(a.i) && !rec ? { ...a.it, uid: v.uid } : leastPiece(a.it, /** @type {string} */ (v.uid)));
        // a piece kept on the page's word is laid as the page told it
        const own = !v.uid ? null : log || (keep && v.why) ? { ...a.it, uid: v.uid } : (servedPiece(a.it, rec, v.uid) ?? least());
        if (own) this.arrived.set(/** @type {string} */ (v.uid), own);
        const uid = typeof a.it?.uid === 'string' ? a.it.uid : '';
        const grant = v.has && uid && !held.by.has(uid) ? (this.arrived.get(uid) ?? markedCopy(a.it, /** @type {any} */ (markOf(book, 'g', uid)?.slice(2) ?? null))) : null;
        const told = servedTold(a.it, own ?? grant);
        if (told) flags = flagsWith(flags, log ? 'log-item-arrival' : 'item-arrival');
        if (v.no !== 'wait') {
          const by = v.has ? 'the home held it' : quested.proved.has(a.i) ? 'its quest' : proofs.stocked.has(a.i) ? 'its prover' : stocked.has(a.i) ? 'the stock of a place or a receipt' : granted.has(uid) ? 'the home of another player' : 'the count or grant the home held';
          seen.arrival(a, v.no ? 'refused' : v.why ? 'kept on the word of the page' : 'proved', { said: v.no ?? v.why ?? null, by: v.no || v.why ? null : by, server: own ?? grant ?? rec ?? null });
        }
        // what the home takes for a shelf's piece, and keeps beside the piece for its resale
        const due = v.no ? null : (costs.get(a.i) ?? null);
        if (due) {
          bought += due.cost - (due.owed ?? 0);
          owed += due.owed ?? 0;
          if (due.owed) flags = flagsWith(flags, COUNTER_FLOOR_FLAG);
          book = boughtNoted(book, due.key ? { key: due.key, n: due.n } : { uid: v.uid }, due.cost);
        }
        rs.push({ i: a.i, ...(v.uid ? { uid: v.uid } : {}), ...(v.most !== undefined ? { most: v.most } : {}), ...(v.has ? { has: true } : {}), ...(v.no ? { no: v.no } : {}), ...(due ? (due.owed ? { paid: due.each } : { cost: due.cost }) : {}), ...(told && !log ? { it: told } : {}) });
      }
      // a proved arrival the home answered `wait` stays proved for the page's next ask of it
      this.proofWaits = proofsWaited(this.proofWaits, proofs.spends, rs);
      const us = [];
      for (const u of m.us ?? []) {
        const mine = this.arrived.get(u.it.uid) ?? held.by.get(u.it.uid) ?? null;
        // a change its prover proved is the server's own; one it refused stands refused
        const nay = proofs.no.get(u.i);
        const proved = proofs.powered.has(u.i);
        const v = nay ? { book, ok: false, why: nay } : powerVerdict(book, mine, u.it, { lawful: lawfulItem, log: laxOf(mine, u.it) || proved });
        book = v.book;
        // a temper the service made keeps the piece's share of wear: the wear it rose to is the temper's (madeGrant.js)
        if (proved && v.ok && u.k === 'made') book = madeWorn(book, mine, u.it, m.n ?? 0);
        if (nay) spoke.push(`power ${nay}`);
        if (v.why && !nay && !(proved && v.ok)) {
          flags = flagsWith(flags, v.ok ? 'log-item-power' : `item-${v.why}`);
          spoke.push(`power ${v.why}`);
          // which piece, and what of it changed: a refusal is read against the record, not guessed
          if (!v.ok) named.push(powerNamed(mine, u.it));
          else if (laxOf(mine, u.it)) whys.push(`${powerNamed(mine, u.it)}: ${keptWhy('power')}`);
        }
        if (v.ok) this.arrived.set(u.it.uid, u.it);
        // a change refused comes back with the piece as the home holds it, for the page to put back
        us.push({ i: u.i, ok: v.ok, ...(v.ok || !mine ? {} : { it: mine }) });
        const onWord = !!v.why && !nay && !(proved && v.ok);
        seen.note('change', !v.ok ? 'refused, put back' : onWord ? 'kept on the word of the page' : 'taken', powerNamed(mine, u.it), {
          said: !v.ok || onWord ? String(v.why ?? 'power') : null,
          why: nay ? 'its prover refused it' : v.why === 'law' ? keptWhy('law') : keptWhy('power'),
          by: proved && v.ok ? 'its prover' : null,
          page: u.it,
          server: mine,
        });
      }
      // the wear of held pieces as the page has it now: kept in the book until a fold lays it on the save
      const wears = [];
      let rose = 0;
      // a worn piece that repairs objects mends the rest with no word (mendLaw.js)
      const ring = ringWorn(held.by);
      for (const w of m.ws ?? []) {
        book = ringMended(book, ring, held.by.get(w[0]) ?? this.arrived.get(w[0]) ?? null, w);
        const worn = held.by.get(w[0]) ?? this.arrived.get(w[0]) ?? null;
        const v = wearVerdict(book, worn, w, m.n ?? 0, { log: laxOf(worn) });
        book = v.book;
        if (!v.why && v.have === undefined) continue;
        rose++;
        flags = flagsWith(flags, v.ok ? 'log-item-wear' : 'item-wear');
        seen.note('wear', v.ok ? 'kept on the word of the page' : 'refused, set back', worn ? arrivalNamed({ it: worn }) : `piece ${w[0]}`, { said: 'wear', page: { uid: w[0], wearTold: w[1] }, server: worn });
        // a rise refused comes back with the wear the home holds, for the page to set
        if (!v.ok) wears.push([w[0], v.have]);
      }
      // said once a home: wear rises with every mend, so each is counted and only the first is logged
      if (rose && !this.wearSaid) console.log(`gains: ${h.id} ${tag} wear: ${rose} rose with no word of why`);
      this.wearSaid ||= rose > 0;
      if (spoke.length) console.log(`gains: ${h.id} ${tag} pieces: ${spoke.join(', ')}`);
      // what each was and where the character sat, for whoever reads which source a rule spoke of
      if (named.length) console.log(`gains: ${h.id} ${tag} these: ${named.join(', ')} in ${(h.owned.rooms ?? []).at(-1) ?? 'no room'}`);
      // the reader's line: what was kept that the rules would refuse, each with its reason in words
      if (whys.length) console.log(`gains: ${h.id} ${tag} kept unproved: ${whys.slice(0, 8).join('; ')}`);
      seen.flush();
      // the gold for what was bought comes off the home's count at once: the home's own taking, never the page's word
      if (bought > 0) h.owned.pd = this._paidOut(h) + Math.min(bought, Math.max(0, this._goldHeld(h)));
      // and what its page did not pay leaves the purse as a numbered change, told after the answer
      const charged = counterCharged(this, h, owed);
      metricsPacked(this, bought + owed, offeredGold, spoke, named);
      // a buy the home priced is a use it judged: Mercantile folds as the game server's uses do (homeSkills.js)
      const traded = judgedCredit(this, h, boughtUses(bought + owed));
      const mended = judgedCredit(this, h, bandageUses(bandaged));
      // rounds off a shelf or a cupboard are the save's at once: the seat that shoots them reads them (homeRounds.js)
      const laid = roundsLaid(h.save, book, rounds);
      if (laid) ({ save: h.save, book } = laid);
      // every other arrival the home took is the save's at once too, as the home holds it (homeArrivals.js)
      // a stack goes in as the server's records of it: its door's, else a grant's or a proof's, or what this
      // character put down and took back, as the piece book keeps them (homeServedArrivals.js). Where the home only
      // watches, the page's row stands, as all its words do
      let records = book;
      const own = (/** @type {any} */ a, /** @type {string} */ k, /** @type {number} */ n) => {
        if (log) return [{ it: a.it, n }];
        if (served.has(a.i)) return servedStackOf(served.get(a.i), n);
        const g = servedTaken(records, 'g', k, n);
        const left = n - g.recs.reduce((t, r) => t + r.n, 0);
        const put = left > 0 ? servedTaken(g.book, 'h', k, left) : { book: g.book, recs: [] };
        records = put.book;
        return [...g.recs, ...put.recs];
      };
      const before = records;
      const takenIn = arrivalsLaid(h.save, book, accepted, this.arrived, own);
      if (takenIn) ({ save: h.save, book } = takenIn);
      if (records !== before) book = pieceBookOf({ ...(book ?? {}), sr: pieceBookOf(records)?.sr ?? [] });
      const moved = !sameValue(flagsOf(h.flags), flags) || !sameValue(was, book) || offeredGold > 0 || (m.of ?? []).length > 0 || soldWorth > 0 || bought > 0 || owed > 0;
      this._pieceBookSet(h, book);
      if (minted.out.length) this._servedSet(h, book, minted.out);
      // where it was put down, for a taker's home to stand in (handPlace.js)
      if ((m.of ?? []).length) {
        const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
        const hw = handPlaced(clock.hw, seatFor(h.owned.rooms ?? [], 'any'));
        delete clock.hw;
        h.heldClock = hw ? { ...clock, hw } : clock;
      }
      if (offeredGold > 0) {
        const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
        h.heldClock = { ...clock, cb: goldOffered(clock.cb ?? null, offeredGold) };
      }
      if (unsold) console.log(`gains: ${h.id} ${mode} sale: ${unsold} sold ${unsold === 1 ? 'piece' : 'pieces'} not taken, ${heldBack === 'seat' ? 'no counter where it stood' : 'the stock did not price it'}`);
      // a sale is paid as its pieces are taken, at the counter's price: a change told now, with no room and no claim
      // to wait for it (homeCounter.js salesPaidAtOnce). Coin past what one change carries keeps the room, as it was.
      // The room lasts from the sale: the clock on the record stands at its last fold, which may be minutes ago
      let sale = null;
      if (soldWorth > 0) {
        const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
        const paysNow = atOnce && coinIn(h.owned.pc + soldWorth);
        h.heldClock = { ...clock, cb: overKept(paysNow ? (clock.cb ?? null) : saleRoomed(clock.cb ?? null, soldWorth, this._heldNow(h).clock.seconds), soldOver, Infinity) };
        if (paysNow) {
          sale = this._change(h.owned, { c: soldWorth });
          h.owned.pc += soldWorth;
        }
      }
      // a sale the home paid is a use it judged, as a buy is: Mercantile (homeSkills.js)
      const sold = sale ? judgedCredit(this, h, soldUses(sale.c)) : null;
      h.flags = flags;
      if (moved) {
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      // a cupboard's rounds cost nothing and leave the book as it was: the save they went into is still to keep
      if (laid && !moved) {
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      // a piece taken in leaves the book as it was: the save it went into is still to keep
      if (takenIn && !moved) {
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      // what was put down or sold leaves the save held at once: no act, trade or vault reads it there again
      if (this._handed(h)) this._fold(h);
      await this._keepLight();
      this._tellOne(ws, { t: 'packed', q, ok: true, rs, us, ...(wears.length ? { ws: wears } : {}), ...(un.length ? { un } : {}) });
      if (quested.proved.size) await questGoldDue(this, h, mode);
      if (quested.proved.size) await questLawDue(this, h);
      if (charged) this._tell({ t: 'own', ...charged });
      if (sale) this._tell({ t: 'own', n: sale.n, c: sale.c });
      if (traded) this._tell({ t: 'own', ...traded });
      if (traded) await this._keepOwn();
      if (sold) this._tell({ t: 'own', ...sold });
      if (sold) await this._keepOwn();
      if (mended) this._tell({ t: 'own', ...mended });
      if (mended) await this._keepOwn();
      if (moved) await this._arm();
      if (laid && !moved) await this._arm();
      if (takenIn && !moved && !laid) await this._arm();
      if (keptIn.size && !moved && !laid && !takenIn) await this._arm();
    });
  }

  /**
   * A theft the page asks judged (theftLaw.js), where the server counts every skill: the stock rolls it on the
   * character's own copies of the building's lists (game-server/src/stockTheft.js), the home earns its Pickpocket, and
   * a counter's pieces the stock gave up wait to arrive for nothing (homeTheft.js). Answers `stole`.
   * @param {any} ws @param {any} m
   */
  _steal(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'stole', q, ok: false, why });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      if (sessionClaimMode(this) === 'off' || !theftJudged()) return no('off');
      if (!theftFrameOk(m)) return no('shape');
      if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      const seat = seatFor(h.owned.rooms ?? [], 'building');
      if (!seat) return no('seat');
      const out = await askStock(this.env, { id: h.id, seat, theft: m.k, take: m.ps, pp: pickpocketHeld(this._sheetOf(h)) });
      if (typeof out?.caught !== 'boolean') return no(typeof out?.no === 'string' ? out.no : 'stock');
      if (m.k === 'shop' && !out.caught) this.stolen = stolenKept(this.stolen, m.ps, Date.now());
      const credited = judgedCredit(this, h, theftUses(m.k, out.caught));
      this._tellOne(ws, { t: 'stole', q, ok: true, caught: out.caught });
      // a theft the stock caught is a crime the home saw, where it holds the legal standing (homeLaw.js)
      if (lawCaught(h, out.caught)) await this._keep();
      if (credited) this._tell({ t: 'own', ...credited });
      if (credited) await this._keepOwn();
    });
  }

  /**
   * The stock of the building the character stands in (stockBook.js). The page names the lists; the home names the
   * seat, the character and its level; the game server's stock answers each list as it stands now. Nothing of the
   * home's changes, so it waits behind no save. Answers `rolled`.
   * @param {any} ws @param {any} m
   */
  async _roll(ws, m) {
    await this._ready();
    const h = this.held;
    const q = Number.isSafeInteger(m.q) ? m.q : null;
    const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'rolled', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (sessionClaimMode(this) === 'off') return no('off');
    if (!stockFrameOk(m)) return no('shape');
    if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!this.gains.take()) return no('busy');
    // the building is the relay's word, never the page's: until the relay told one, the page asks again. A search
    // is asked wherever the character sits: a dungeon, a building, a town or the road's cell
    const seat = seatFor(h.owned.rooms ?? [], m.s.some(searchSource) ? 'any' : 'building');
    if (!seat) return no('seat');
    const lv = this._fieldsOf(h).level;
    const { answer: out, why } = await askStockWhy(this.env, { id: h.id, seat, lv: Number.isSafeInteger(lv) && lv >= 1 ? lv : 1, g: m.g === 'female' ? 'female' : 'male', asks: m.s });
    if (!Array.isArray(out?.lists)) {
      // the page shows an empty shelf and asks again, so the fault is seen only here
      const count = this.stockUnanswered.noted(Date.now());
      if (count) console.log(`stock: ${h.id} roll at ${seat} not answered (${why ?? 'no lists'})${count > 1 ? `, ${count} since the last line` : ''}`);
      return no('stock');
    }
    // `os`: what each search came to (a foe, a find, nothing), for the page to act out
    return this._tellOne(ws, { t: 'rolled', q, ok: true, seat, ls: out.lists, ...(Array.isArray(out.outs) ? { os: out.outs } : {}), ...counterTermsHeard(out, stockLawNow(this.env)) });
  }

  /**
   * A checkpoint's save kept to the pieces the home holds (pieceBook.js packSettled), in place. Each rule that spoke
   * is counted. Where the rules are held, the ids dropped and the pieces put back go to the page as a numbered
   * change, which is answered. Answers null when the save stood as it came.
   * @param {any} h @param {any} paged @param {any} heldSave @param {string} mode @param {number} since the save's number: wear told after it is newer
   */
  _packed(h, paged, heldSave, mode, since) {
    const book = this._pieceBook(h);
    // a grant not yet laid is held to its records and marks, as the piece book keeps them (homeServedArrivals.js)
    const arrived = grantsMarked(paged, book, this.arrived);
    // where the setting keeps what nothing proves, the save is settled as where the home only watches
    const keep = mode === 'on' && unprovedKeptOf(this.env);
    if (keep) mode = 'log';
    const s = packSettled(paged, heldSave, book, { on: mode === 'on', mint: mintItemId, arrived, since, served: servedForSave(book), loose: keep ? (/** @type {any} */ it) => lawfulItem(it) && !gearPiece(it) : null });
    // a grant's records go with the room it gave: once the room is used, the save holds what it became
    this._pieceBookSet(h, servedRoomed(s.book));
    this.arrived.clear();
    const names = Object.keys(s.said);
    // wear laid over the page's save moved it, so the save kept is not the page's text
    if (!names.length) return s.laid ? { cut: null } : null;
    for (const k of names) {
      // a piece held to the rules where the rest are watched is a refusal, and counted as one
      const held = s.strict[k] ?? 0;
      if (mode !== 'log' || held > 0) h.flags = flagsWith(h.flags, `item-${k}`);
      if (mode === 'log' && s.said[k] > held) h.flags = flagsWith(h.flags, `log-item-${k}`);
    }
    console.log(`gains: ${h.id} ${keep ? 'keep' : mode} save: ${names.map((k) => `${k} ${s.said[k]}`).join(', ')}`);
    // which pieces, and for each rule that spoke why it would refuse them
    console.log(`gains: ${h.id} ${keep ? 'keep' : mode} save these: ${s.named.join(', ')}; ${names.map((k) => `${k}: ${keptWhy(k)}`).join('; ')}`);
    // and each piece whole, as the page saved it and as the home holds it (homeItemLog.js)
    const seen = itemLog(h.id, keep ? 'keep' : mode, (h.owned?.rooms ?? []).at(-1) ?? 'no room');
    for (const d of s.details) seen.note('save', d.held || d.k === 'mend' ? 'refused, dropped or put back' : 'kept on the word of the page', arrivalNamed({ it: d.it, ...(stacks(d.it) ? { n: countOf(d.it) } : {}) }), { said: d.k, page: d.it, server: d.mine });
    seen.flush();
    // where it only watches, what it set back is a counter's mend no act paid for (pieceBook.js packSettled)
    if (mode === 'log' && !keep && h.owned && s.back.length) {
      const cut = this._change(h.owned, { b: s.back.slice(0, 32) });
      h.heldClock = clockOf(h.heldClock, h.owned);
      return { cut };
    }
    if ((mode !== 'on' && !keep) || !h.owned || (!s.dropped.length && !s.back.length)) return { cut: null };
    // `xs`: a save's settle dropped them, so the page names them to the player (packWatch.js packChanged)
    const cut = this._change(h.owned, {
      ...(s.dropped.length ? { x: s.dropped.slice(0, 32), xs: 1 } : {}),
      ...(s.back.length ? { b: s.back.slice(0, 32) } : {}),
    });
    h.heldClock = clockOf(h.heldClock, h.owned);
    return { cut };
  }

  /**
   * Gains the page asks for (claimBook.js): each claim is answered on the claim book in memory, with no judge and no
   * save written. The coin they pay is one numbered change. It waits in the copy, as the game server's coin does,
   * until a fold writes it into the save. A rule that spoke is counted, and the counts go out with the next commit.
   * Answers `gained`, with one answer a claim.
   * @param {any} ws @param {any} m
   */
  _gain(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'gained', q, ok: false, why });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      const mode = sessionClaimMode(this);
      if (mode === 'off') return no('off');
      if (!gainFrameOk(m)) return no('shape');
      if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      metricsClaims(this, m.cs);
      /** @type {Map<string, string>} each claim's kind, for the line that says one waits */
      const kinds = new Map(m.cs.map((/** @type {any} */ c) => [c.i, c.k]));
      /** @type {Map<string, number>} and each claim's coin, for the line that says one was refused */
      const coinOf = new Map(m.cs.map((/** @type {any} */ c) => [c.i, c.c]));
      /** @type {Map<string, unknown>} and each claim's key, for the line that says what a quest's gold waits for */
      const keys = new Map(m.cs.map((/** @type {any} */ c) => [c.i, c.key]));
      this._heldFold(h);
      const o = h.owned;
      const lv = this._fieldsOf(h).level;
      const level = Number.isSafeInteger(lv) && /** @type {number} */ (lv) >= 1 ? /** @type {number} */ (lv) : 1;
      // where the server holds the fleet its yard and exchange sell by their acts: a trade the page claims is none of
      // them, refused, or paid and counted where the home only watches
      const unsold = groupHeld('fleet') ? m.cs.filter((/** @type {any} */ c) => c.k === 'trade') : [];
      if (unsold.length && mode === 'on') m.cs = m.cs.filter((/** @type {any} */ c) => c.k !== 'trade');
      // and where it judges a pocket, its coin is the game server's loot: a pick the page claims is refused, or counted
      const unpicked = picksUnjudged(m.cs);
      if (unpicked.length && mode === 'on') m.cs = m.cs.filter((/** @type {any} */ c) => c.k !== 'pick');
      // coin off one of the server's lists is the stock's to give up (homeStockCoin.js)
      const coins = stockCoinClaims(m, mode, stockLawNow(this.env));
      // a chart's cache is its act's, off the chart the home holds: a cache the page claims is refused, or counted
      const caches = cacheClaims(m, mode);
      // a sale the home pays as its pieces are taken has no claim to pay: each is answered at once (homeCounter.js)
      const soldOut = saleClaimsAnswered(m, mode, stockLawNow(this.env));
      salesTrimmed(m, heldOf(h.heldClock), mode, stockLawNow(this.env));
      // a receipt's gold is paid out of its roll's slot, once (homeSpoils.js)
      m.cs = spoilsClaimed(h, m.cs, mode);
      // a claim of a proved kind is its prover's word first (homeProofs.js); the rest are the claim book's
      const pf = await claimsProved(heldOf(h.heldClock) ?? newHeld(), h.flags, m.cs.filter((/** @type {any} */ c) => c.k !== 'pile'), proofAtOf(h, this.env, mode, level, parsed), { log: mode === 'log' });
      pf.flags = watchedFlags(pf.flags, m.cs, pf.rs);
      const w = claimsWorked(pf.held, pf.flags, pf.left, { level, log: mode === 'log', waited: this.saleWaits, rooms: o.rooms ?? [] });
      w.c += pf.c;
      w.rs.push(...pf.rs, ...soldOut);
      if (unsold.length && mode === 'on') for (const c of unsold) w.rs.push({ i: c.i, c: 0, why: 'kind' });
      if (unsold.length) w.flags = flagsWith(w.flags, mode === 'on' ? 'trade-held' : 'log-trade-held');
      if (unpicked.length && mode === 'on') for (const c of unpicked) w.rs.push({ i: c.i, c: 0, why: 'kind' });
      if (unpicked.length) w.flags = flagsWith(w.flags, mode === 'on' ? 'pick-held' : 'log-pick-held');
      cachesRefused(w, caches, mode);
      // a sale that waits for its sold pieces: the page asks again, and where the home only watches the next ask is paid
      if (this.saleWaits.size > 512) this.saleWaits.clear();
      for (const r of w.rs) if (r.why === 'wait') this.saleWaits.add(r.i);
      // gold another character put down for this one: that character's home gives it up, once, and it is paid whole
      for (const c of m.cs.filter((/** @type {any} */ x) => x.k === 'pile')) {
        const before = (w.held.cb?.ri ?? []).find((/** @type {any} */ e) => e[0] === c.i);
        if (before) {
          w.rs.push({ i: c.i, c: 0, again: true, was: before[1] });
          continue;
        }
        // the character's own gold, put down and not taken, comes back out of its own offer
        const own = c.key === h.id ? roomGiven(w.held.cb ?? null, c.c) : null;
        if (own?.ok) {
          const clock = /** @type {any} */ ({ ...w.held });
          delete clock.cb;
          w.held = own.book ? { ...clock, cb: own.book } : clock;
        }
        const from = typeof c.key === 'string' && c.key !== h.id ? c.key : null;
        const given = own?.ok === true || (!!from && (await askHome(this.env, from, { t: 'give', gold: c.c, at: seatFor(h.owned.rooms ?? [], 'any') }))?.ok === true);
        if (given || mode === 'log') {
          w.c += c.c;
          w.held = { ...w.held, cb: claimKept(w.held.cb ?? null, c.i, c.c) };
          if (!given) w.flags = flagsWith(w.flags, 'log-pile');
          if (!given) w.held = { ...w.held, cb: overKept(w.held.cb ?? null, c.c, Infinity) };
        }
        w.rs.push({ i: c.i, c: given || mode === 'log' ? c.c : 0, ...(given ? {} : { why: 'wait' }) });
      }
      await stockCoinsPaid(this, h, w, coins, mode);
      // gold the page paid out: off the home's count at once, and room for it to come back (purseMoved)
      const spent = spendValid(m.sp) ? Math.min(m.sp, Math.max(0, this._goldHeld(h))) : 0;
      if (spent > 0) {
        console.log(`gains: ${h.id} ${mode} spent ${spent}: gold the page said it paid out`);
        o.pd = this._paidOut(h) + spent;
        const clock = /** @type {any} */ ({ ...w.held });
        const moved = purseMoved(clock.cb ?? null, -spent);
        delete clock.cb;
        w.held = moved.book ? { ...clock, cb: moved.book } : clock;
      }
      // coin past what one change carries pays nothing, and the book stands as it was
      if (w.c > 0 && !coinIn(o.pc + w.c)) return no('busy');
      // a claim that waits is said with its kind: a sale, a pile and a server list's coin wait for different things;
      // one refused or kept is said with its kind and its coin
      const spoke = w.rs.flatMap((r) => (r.why ? [r.why === 'wait' ? `wait (${kinds.get(r.i) ?? 'unknown'})` : `${r.why} (${kinds.get(r.i) ?? 'unknown'} ${coinOf.get(r.i) ?? '?'})`] : []));
      if (spoke.length) console.log(`gains: ${h.id} ${mode} paid ${w.c}: ${spoke.join(' ')}`);
      // a quest's gold kept for its steps says which the record does not hold yet
      for (const r of w.rs) {
        if (r.why !== 'kept' || kinds.get(r.i) !== 'quest') continue;
        const qb = /** @type {any} */ (w.held)?.qb ?? null;
        console.log(`quests: ${h.id} ${mode} gold of ${String(keys.get(r.i)).slice(0, 64)} kept: waits for ${questStepsWanted(questTakeOf(qb, keys.get(r.i)), questKeyParts(keys.get(r.i))?.sym ?? '*', o.rooms ?? [])}`);
      }
      const flagged = !sameValue(flagsOf(h.flags), w.flags);
      h.heldClock = w.held;
      h.flags = w.flags;
      const told = w.c > 0 ? this._change(o, { c: w.c }) : null;
      o.pc += w.c;
      // a sale's gold paid out of its pieces' room is a trade the home judged: Mercantile (homeSkills.js)
      const traded = judgedCredit(this, h, saleUses(m.cs, w.rs));
      if (told || flagged || w.al > 0 || spent > 0) {
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      await this._keepLight();
      // the page that asked hears the change with its answer, so its own count of the coin and the home's swap at once
      const own = told ? { n: told.n, c: told.c } : null;
      metricsGained(this, w.rs, spent);
      this._tellOne(ws, { t: 'gained', q, ok: true, rs: w.rs, ...(own ? { own } : {}) });
      if (own) this._tell({ t: 'own', ...own });
      if (traded) this._tell({ t: 'own', ...traded });
      if (traded) await this._keepOwn();
      if (told || flagged) await this._arm();
    });
  }

  /** The alarm at the next thing to do: a commit due, a lent lease's time out, or the end of the wait for a reconnect. A
   *  character is let go only once its commit has landed and its lease is back. */
  async _arm() {
    const h = this.held;
    const wait = h?.dirty && !h.stuck && h.due != null ? h.due : null;
    const lent = h?.lent?.until ?? null;
    const go = h?.linger == null || h.lent ? null : wait != null ? Math.max(h.linger, wait) : h.linger;
    const next = Math.min(wait ?? Infinity, go ?? Infinity, lent ?? Infinity);
    if (Number.isFinite(next)) await this.state.storage.setAlarm(next);
    else await this.state.storage.deleteAlarm();
  }

  /** A hello's token, verified with the relay's key and said only once. @param {unknown} tok */
  async _claims(tok) {
    if (typeof tok !== 'string') return null;
    const now = Date.now();
    for (const [t, until] of this.spent) if (until <= now) this.spent.delete(t);
    const key = await tokenKey(tok);
    if (this.spent.has(key)) return null;
    const claims = await tokenClaimsOf(this.env, tok, now);
    if (!claims) return null;
    this.spent.set(key, now + (MAX_TTL_S + SKEW_S) * 1000);
    return claims;
  }

  async fetch(/** @type {Request} */ request) {
    const id = charHomeIdOf(new URL(request.url).pathname);
    if (!id) return json({ error: 'no such room' }, 404);
    if (request.method === 'POST') return this._asked(request);
    if (String(request.headers.get('Upgrade') ?? '').toLowerCase() !== 'websocket')
      return json({ error: 'websocket only' }, 426);
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.state.acceptWebSocket(server);
    server.serializeAttachment({ id, hello: false });
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(/** @type {any} */ ws, /** @type {unknown} */ raw) {
    if (typeof raw !== 'string' || raw.length > HOME_FRAME_MAX) return this._close(ws, HOME_CLOSE.refused, 'frame');
    const m = parsed(raw);
    if (!m || typeof m !== 'object') return;
    // a session the claims setting moved away from too long ago plays nothing more (homeClaimSession.js)
    if (await claimsSessionOver(this, ws, m)) return;
    if (m.t === 'lend') return this._lend(ws, m);
    if (m.t === 'acted') return this._acted(ws, m);
    if (m.t === 'do') return this._do(ws, m, raw);
    if (m.t === 'gain') return this._gain(ws, m);
    if (m.t === 'pack') return this._pack(ws, m);
    if (m.t === 'sheet') return this._slice(ws, m);
    if (m.t === 'portal') return this._portal(ws, m);
    if (m.t === 'quest') return this._quest(ws, m);
    if (m.t === 'spoil') return spoilAsked(this, ws, m, sessionClaimMode(this));
    if (m.t === 'errand') return errandSent(this, ws, m, sessionClaimMode(this));
    if (m.t === 'lost') return lostAsked(this, ws, m, sessionClaimMode(this));
    if (m.t === 'roll') return this._roll(ws, m);
    if (m.t === 'steal') return this._steal(ws, m);
    if (m.t === 'pocket') return pocketAsked(this, ws, m);
    if (m.t === 'loiter') return loiterTold(this, ws, m);
    if (m.t === 'spawn') return spawnsAsked(this, ws);
    if (m.t === 'vouch') return vouchAsked(this, ws, m);
    if (m.t === 'tool') return toolAsked(this, ws, m);
    // behind a hello, which writes back the attachment it read before its checkout
    if (m.t === 'own') return this._serial(async () => this._ownAsked(ws, m));
    return this._serial(async () => {
      await this._ready();
      if (m.t === 'hello') return this._hello(ws, m);
      if (m.t === 'ck') return this._checkpoint(ws, m);
      if (m.t === 'bye') return this._bye(ws);
      if (m.t === 'copy') return this._copy(ws, m);
      if (m.t === 'last') return this._last(ws, m);
    });
  }

  async webSocketClose(/** @type {any} */ ws) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || this._live(ws)) return;
      // the socket that held it counts to its drop, and the wait for a reconnect from there
      this._heldFold(h, Date.now(), saidHello(ws));
      if (saidHello(ws)) h.heldTo = Date.now() + HOME_LINGER_MS;
      h.linger ??= Date.now() + HOME_LINGER_MS;
      await this._keep();
      await this._arm();
    });
  }
  webSocketError(/** @type {any} */ ws) {
    return this.webSocketClose(ws);
  }

  async alarm() {
    await this._ready();
    const h = this.held;
    if (!h) return;
    const now = Date.now();
    if (h.lent?.until != null && h.lent.until <= now) await this._takeBack(h);
    const letGo = h.linger != null && h.linger <= now && !h.lent;
    // the held time to the end of the wait goes with the let-go's commit, and the uses heard
    if (letGo)
      await this._serial(async () => {
        if (this.held !== h || !this._heldOut(h)) return;
        await this._keep(true);
        await this._keepOwn();
      });
    // letting go commits first: a change waiting for later goes now, unless the vault was away and its retry is due later
    if (letGo && h.dirty && !h.stuck && !this.retryMs) h.due = Math.min(h.due ?? now, now);
    if (h.dirty && !h.stuck && h.due != null && h.due <= now) await this._flush();
    if (letGo && this.held === h && (!h.dirty || h.stuck)) await this._release(h);
    await this._serial(() => this._arm());
  }

  /** @param {any} ws @param {any} m */
  async _hello(ws, m) {
    const at = ws.deserializeAttachment() ?? {};
    const claims = await this._claims(m.tok);
    if (!claims || homeCharacterOf(claims) !== at.id) return this._close(ws, HOME_CLOSE.refused, 'token');
    if (this.held && this.held.player !== claims.s) return this._close(ws, HOME_CLOSE.refused, 'token');
    // a page older than this home's law reads gold its own way: it reloads before it plays
    if (!(Number.isSafeInteger(m.hv) && m.hv >= HOME_LAW_V)) return this._close(ws, HOME_CLOSE.refused, 'reload');
    // while the lease is lent the act may not have landed, so a new socket waits for the record to come back
    if (this.held?.lent) return this._close(ws, CLOSE_TRY_AGAIN, 'lent');
    if (this.held?.going) return this._close(ws, CLOSE_TRY_AGAIN, 'leaving');
    // a hello that names no change applied is a page's boot, which notes the claims mode its session is judged by
    const booting = !Number.isSafeInteger(m.ca);
    if (!this.held) {
      const out = await this._checkout(m.tok, at.id, claims.s);
      if (out.error) return this._close(ws, CHECKOUT_AGAIN.includes(out.error) ? CLOSE_TRY_AGAIN : HOME_CLOSE.refused, out.error);
      const save = await this._booted(out.id, out.save ?? null);
      if (save === UNBOOTED) return this._bootRefused(ws, out);
      const booted = parsed(save);
      this.held = {
        player: out.player,
        id: out.id,
        lease: out.lease,
        epoch: out.epoch,
        seq: out.seq,
        // the sequence of the service's last move: a page's copy from before it never plays over what it took
        svc: Number.isSafeInteger(out.svc) ? out.svc : null,
        save,
        // the character's sky as the service keeps it, for the judge of its pace (homePace.js)
        firm: firmOk(out.firm) ? out.firm : null,
        // the boot can lower the level, so the tile is the booted record's
        summary: booted && typeof booted === 'object' && !Array.isArray(booted) ? summaryOwned(out.summary ?? null, booted) : (out.summary ?? null),
        sent: printOf(parsed(out.save ?? null), out.summary ?? null),
        print: null,
        dirty: false,
        due: null,
        linger: null,
        stuck: null,
        unsure: false,
        out: false,
        going: false,
        gen: 0,
        parts: 0,
        owned: ownedOf(save),
        door: typeof out.door === 'string' ? out.door : null,
        // a checkout keeps the held clock the save carries, and one that finds none starts it
        heldClock: heldOf(parsed(save)?.held) ?? newHeld(),
        heldAt: null,
        heldTo: null,
      };
      // the load gifts the checked-out save has not had are owed from here (homeGifts.js)
      this.held.heldClock = giftsStamped(this.held.heldClock, booted);
      if (booting) claimsBootNoted(this);
      // and the estate its line holds for it, which its first save was paid (homeEstate.js)
      if (sessionClaimMode(this) !== 'off') this.held.heldClock = await estateStamped(this.env, this.held);
      // the uses heard while no character was held go in before the page reads the save
      const late = await this._takeLate(this.held);
      if (late) this._fold(this.held);
      await this._keep(true);
      await this._keepOwn();
      if (late) await this.state.storage.delete(LATE_KEY);
    } else if (booting) {
      claimsBootNoted(this);
      // no checkout boots a record the home still holds, so a page's load has it booted here
      await heldRecordBooted(this);
    }
    if (!booting && (await claimsReconnectRefused(this, ws))) return;
    const o = this.held.owned;
    // the save the page plays holds every change told, so what waits is folded first
    if (o) {
      this._heard(this.held, m.ca);
      await this._foldKept(this.held);
    }
    await this._stamped(this.held);
    this._heldFold(this.held);
    // a pace starts where the clock stands, so held time before it is no practice's
    const clock = heldOf(this.held.heldClock) ?? newHeld();
    if (!clock.pr) this.held.heldClock = { ...clock, pr: newPractice(clock.seconds * 1000) };
    // the newest socket holds the character, as the newest tab holds a lease; the one it replaces says nothing more
    for (const other of this._sockets()) {
      if (other === ws) continue;
      other.serializeAttachment({ ...(other.deserializeAttachment() ?? {}), hello: false, bye: false });
      this._close(other, HOME_CLOSE.replaced, 'replaced');
    }
    ws.serializeAttachment({ ...at, hello: true, bye: false });
    this.held.linger = null;
    this.held.heldTo = null;
    await this._keep();
    const h = this.held;
    // the page's waits start from the home's, so a night it sleeps before its first checkpoint is one the home takes
    const ready = { t: 'ready', seq: h.seq, svc: h.svc ?? null, summary: h.summary, door: h.door ?? null, tn: o?.tn ?? 0, ...this._told(h) };
    // a page and a bot read how the gain door stands (claimBook.js)
    if (sessionClaimMode(this) !== 'off') Object.assign(ready, { claims: sessionClaimMode(this) });
    // and the seed its quests' items are minted on, with the next roll's number (questBook.js): the book is made
    // ready here, the one time a quest's record is read with the save
    if (sessionClaimMode(this) !== 'off' && typeof h.save === 'string' && !h.dead) {
      const quests = questsReady(h, parsed(h.save), mintItemId);
      h.heldClock = clockQuested(h.heldClock, quests);
      Object.assign(ready, { qs: { sd: quests.sd, n: quests.n ?? 0 } });
    }
    for (const f of framesOf(ready, h.save ?? '')) ws.send(JSON.stringify(f));
    // a page that plays the character already hears again each change told after the last it applied
    if (o && Number.isSafeInteger(m.ca)) this._tellAgain(ws, o, m.ca);
    await this._arm();
  }

  /**
   * Each change told after `ca` sent again, in order. When the home keeps them no more, the page is told to skip to
   * the last, and its next checkpoint puts its values right. @param {any} ws @param {any} o @param {number} ca
   */
  _tellAgain(ws, o, ca) {
    if (ca >= o.tn) return;
    const after = o.tl.filter((/** @type {any} */ c) => c.n > ca);
    if (after[0]?.n === ca + 1) for (const c of after) this._tellOne(ws, { t: 'own', ...c });
    else this._tellOne(ws, { t: 'own', n: o.tn, all: true });
  }

  /**
   * At a checkout: the uses heard while no character was held, past the sequence the save holds for their producer,
   * applied as the events would have been, and what the last let-go parked (_park). They are told as one change.
   * Answers whether any waited, so the caller drops them once the save that holds them is kept. @param {any} h
   */
  async _takeLate(h) {
    const late = await this.state.storage.get(LATE_KEY);
    const o = h.owned;
    if (!late || typeof late !== 'object' || !o) return false;
    for (const [p, n] of Object.entries(late.at ?? {}))
      if (GS_EV_PRODUCER_RE.test(p) && Number.isSafeInteger(n) && n > (o.at[p] ?? 0)) o.at[p] = n;
    /** @type {Record<string, number>} */
    const u = {};
    let c = 0;
    // what the last let-go parked was weighed then, on the save the vault now holds
    if (usesValid(late.pend))
      for (const [s, n] of Object.entries(late.pend)) if (SERVER_SKILL_SLOTS.includes(Number(s))) this._placeUses(h, o, s, n, u);
    if (coinIn(late.pc)) c += late.pc;
    const cb = claimBookOf(late.cb);
    if (cb) h.heldClock = { ...(heldOf(h.heldClock) ?? newHeld()), cb };
    for (const [p, list] of Object.entries(late.evs ?? {})) {
      if (!GS_EV_PRODUCER_RE.test(p) || !Array.isArray(list)) continue;
      const last = o.at[p] ?? 0;
      const fresh = list.filter((ev) => gsEvValid(ev) && ev.ci === h.id && lateKept(ev) && ev.s > last).sort((a, b) => a.s - b.s);
      for (const ev of fresh) {
        if (seatEventTakes(o, ev)) {
          applyOwn(o.own, ev);
          if (ev.k === 'use') this._pendUses(h, o, ev, u);
          else if (ev.k === 'loot') c += ev.gold;
          // a kill's Tribute, paid as the batch would have paid it where the home holds the rules (homeSpoils.js)
          else c += spoilsTribute(ev, sessionClaimMode(this));
        }
        o.n[ev.k] = (o.n[ev.k] ?? 0) + 1;
      }
      if (fresh.length) o.at[p] = fresh[fresh.length - 1].s;
    }
    if (coinIn(c)) o.pc += c;
    const ch = { ...(Object.keys(u).length ? { u } : {}), ...(coinIn(c) ? { c } : {}) };
    if (Object.keys(ch).length) this._change(o, ch);
    return true;
  }
  /**
   * Uses for a character the home does not hold: kept by producer and sequence, the newest LATE_EVS_MAX of each, for
   * the next checkout. Only the uses of the home's own character are kept. @param {string} producer @param {any[]} evs
   * @param {string | null} id
   */
  async _keepLate(producer, evs, id) {
    const mine = id ? evs.filter((ev) => gsEvValid(ev) && ev.ci === id && lateKept(ev)) : [];
    if (!mine.length) return { ok: true, held: false, applied: 0 };
    const st = this.state.storage;
    const late = (await st.get(LATE_KEY)) ?? {};
    const by = { ...(late.evs ?? {}) };
    if (!(producer in by) && Object.keys(by).length >= LATE_PRODUCERS_MAX) return { ok: true, held: false, applied: 0 };
    const seqs = new Map((Array.isArray(by[producer]) ? by[producer] : []).map((/** @type {any} */ ev) => [ev.s, ev]));
    for (const ev of mine) seqs.set(ev.s, ev);
    by[producer] = [...seqs.values()].sort((a, b) => a.s - b.s).slice(-LATE_EVS_MAX);
    await st.put(LATE_KEY, { ...late, evs: by });
    return { ok: true, held: false, late: mine.length, applied: 0 };
  }
  /**
   * The home empties: the uses no fold took, and the producers' sequences past the save's, wait for the next checkout
   * (_takeLate), so a let-go neither loses nor repeats one. Answers whether they wait. @param {any} h
   */
  async _park(h) {
    const o = h?.owned;
    if (!o) return false;
    const pend = Object.keys(o.pend).length ? o.pend : null;
    const pc = coinIn(o.pc) ? o.pc : 0;
    const folded = heldOf(h.heldClock)?.at ?? {};
    if (!pend && !pc && Object.keys(o.at).every((p) => o.at[p] === folded[p])) return false;
    const st = this.state.storage;
    const late = (await st.get(LATE_KEY)) ?? {};
    const parked = { ...(usesValid(late.pend) ? late.pend : {}) };
    for (const [s, n] of Object.entries(pend ?? {})) parked[s] = (parked[s] ?? 0) + n;
    const coin = (coinIn(late.pc) ? late.pc : 0) + pc;
    const at = { ...(late.at ?? {}) };
    for (const [p, n] of Object.entries(o.at)) if (!(at[p] >= n)) at[p] = n;
    // the claim book that paid the coin goes with it: the vault's is older, and would pay its keys again
    const cb = claimBookOf(heldOf(h.heldClock)?.cb);
    await st.put(LATE_KEY, { ...late, pend: parked, ...(coinIn(coin) ? { pc: coin } : {}), at, ...(cb ? { cb } : {}) });
    return true;
  }

  /**
   * The checkout. While another character of the player sits in its home, the vault takes nothing, so that home is
   * asked to commit and let go first; then the checkout is forced, answered or not, since the newest character wins.
   * @param {string} tok @param {string} id @param {string} player
   */
  async _checkout(tok, id, player) {
    const out = await vaultAsk(this.env, VAULT_CHECKOUT_PATH, { tok, id });
    if (out.error !== 'others') return out;
    const others = (Array.isArray(out.others) ? out.others : []).filter((o) => typeof o === 'string' && o !== id);
    await this._askOthers(player, others);
    return vaultAsk(this.env, VAULT_CHECKOUT_PATH, { tok, id, force: true });
  }

  /**
   * A record checked out, as this build writes it: the judge restores it and saves it again, and the server fields it
   * answers stand in for the record's, so an older build's record is read on the server, never on the page. With the
   * judge away the record stays as the vault holds it. A record the judge refuses twice answers UNBOOTED.
   * @param {string} id @param {string | null} text
   */
  async _booted(id, text) {
    const save = parsed(text);
    if (!save || typeof save !== 'object' || Array.isArray(save) || !judgeOn(this.env)) return text;
    // the fleet from before is carried in on the whole save alone (homeFleet.js)
    const carry = fleetCarryAsk(relayCfgValue(cfgHeld.cfg, this.env, 'ownMode'), heldOf(save.held));
    let r = await askJudge(this.env, id, BOOT_KIND, carry, /** @type {string} */ (text));
    const carried = fleetCarriedBy(carry, r);
    // a field of the page's that the judge could not read is no veto, so the boot is asked again of the server's
    // fields alone, the page's left out as empty
    if (!r.ok && !judgeAway(r.why)) {
      console.log(`fields: ${id} boot: ${r.why}, asked again without the page's fields`);
      r = await askJudge(this.env, id, BOOT_KIND, {}, JSON.stringify(serverFieldsOf(save, { slots: false })));
      // refused again, the record itself is unreadable, so it is never played as the vault holds it
      if (!r.ok && !judgeAway(r.why)) {
        console.log(`fields: ${id} boot refused: ${r.why}`);
        return UNBOOTED;
      }
    }
    if (!r.ok) {
      console.log(`fields: ${id} boot: ${r.why}`);
      return text;
    }
    const moved = Object.keys(r.set).filter((k) => !sameValue(save[k], r.set[k]));
    if (r.report) console.log(`bank: ${id} boot ${JSON.stringify(r.report)}`);
    // the deeds cross once: the mark rides the held clock, which only the home writes
    const held = heldOf(save.held);
    const crossed = held?.dx === 1;
    if (!moved.length && !r.own && crossed && !carried) return text;
    if (moved.length) console.log(`fields: ${id} boot set ${moved.join(', ')}`);
    const next = withServerSet(save, r.set);
    // the boot's gold, the call-in's draw on the purse and its letters, goes into the save the page is handed
    const out = r.own ? applyChange(next, r.own).save : next;
    // a loan the boot defaulted is charged on the legal standing where the home holds it (homeLegal.js)
    await lawDefaulted(this.env, id, save, out);
    // a newborn's first boot starts the held clock with the mark, so a deed it buys later is never crossed
    if (!crossed) out.held = { ...(held ?? newHeld()), dx: 1 };
    if (carried) out.held = { ...out.held, fx: 1 };
    return JSON.stringify(out);
  }

  /** A checkout whose record the judge could not boot: the page refused with a word of its own, the lease given back.
   *  @param {any} ws @param {any} out */
  async _bootRefused(ws, out) {
    this._close(ws, HOME_CLOSE.refused, 'unbooted');
    await vaultAsk(this.env, VAULT_RELEASE_PATH, { player: out.player, id: out.id, lease: out.lease, epoch: out.epoch });
  }

  /** Each other home of the player asked to let go, for at most HOME_LETGO_MS. @param {string} player @param {string[]} ids */
  async _askOthers(player, ids) {
    const ns = this.env.CHARACTERS;
    if (!ns || !ids.length) return;
    const init = {
      method: 'POST',
      headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: String(this.env.VAULT_KEY ?? '') },
      body: JSON.stringify({ t: 'letgo', player }),
    };
    const ask = async (/** @type {string} */ other) => {
      try {
        const res = await ns.get(ns.idFromName(other)).fetch(new Request(`https://home${CHAR_HOME_PREFIX}${other}`, init));
        return await res.json();
      } catch {
        return null;
      }
    };
    /** @type {any} */
    let timer = null;
    const late = new Promise((resolve) => {
      timer = setTimeout(resolve, HOME_LETGO_MS);
    });
    await Promise.race([Promise.all(ids.map(ask)), late]);
    clearTimeout(timer);
  }

  /** A request from another home of the player. Only the relay makes one: the public door hands on sockets alone. @param {Request} request */
  async _asked(request) {
    const key = String(this.env.VAULT_KEY ?? '');
    if (!charHomesOn(this.env) || !sameKey(request.headers.get(VAULT_KEY_HEADER) ?? '', key))
      return json({ error: 'no such room' }, 404);
    const m = await request.json().catch(() => null);
    if (m?.t === 'ev') {
      if (typeof m.p !== 'string' || !GS_EV_PRODUCER_RE.test(m.p) || !Array.isArray(m.evs)) return json({ error: 'body' }, 400);
      if (m.h != null && !gsEvMarkValid(m.h)) return json({ error: 'body' }, 400);
      return json(await this._events(m.p, m.evs, m.h ?? null, charHomeIdOf(new URL(request.url).pathname)));
    }
    if (m?.t === 'rec') {
      if (typeof m.player !== 'string') return json({ error: 'body' }, 400);
      const rev = typeof m.rev === 'string' ? m.rev : null;
      if (m.rm !== undefined) return json(await this._bossRecord(m.player, rev, m.rm));
      const seat = seatNonceOk(m.seat) && Number.isSafeInteger(m.at) ? { n: m.seat, at: m.at } : null;
      return json(await this._record(m.player, rev, seat));
    }
    if (m?.t === 'rel') {
      if (!Array.isArray(m.evs)) return json({ error: 'body' }, 400);
      return json(await this._relayed(m.evs));
    }
    if (m?.t === 'seat') {
      if (!seatRoomOk(m.room) || typeof m.on !== 'boolean' || (m.was !== undefined && !cellSeatOk(m.was))) return json({ error: 'body' }, 400);
      return json(await this._seat(m.room, m.on, m.was ?? null));
    }
    if (m?.t === 'give') return json(await this._give(m));
    // the map pixel the character stands in on the road: its own gathering nodes rolled (homeSpawns.js)
    if (m?.t === 'stand') return spawnPixelOk(m.at) ? json(await spawnStood(this, m.at)) : json({ error: 'body' }, 400);
    if (m?.t === 'steps') {
      if (!stepsFrameOk(m)) return json({ error: 'body' }, 400);
      return json(await this._steps(m));
    }
    if (m?.t === 'pace') {
      // the room says where the pose stands beside its ask: judged behind the answer
      if (seatRoomOk(m.room) && landFrameOk(m)) this._leapTold(m);
      return json(await this._paced());
    }
    if (m?.t === 'fall') {
      if (!Number.isSafeInteger(m.i)) return json({ error: 'body' }, 400);
      return json(await this._fall(m.i));
    }
    if (m?.t === 'raid') {
      if (raidRegionOfKey(m.w) < 0) return json({ error: 'body' }, 400);
      return json(await this._raided(m.w));
    }
    // staff moved the record under this checkout: let the character go now (homeServiceMove.js)
    if (m?.t === 'svc') return json(await homeServiceMoved(this, m));
    if (m?.t !== 'letgo' || typeof m.player !== 'string') return json({ error: 'body' }, 400);
    return json(await this._letGo(m.player));
  }

  /**
   * The game server's events for this character, from the relay: each past its producer's last sequence goes into the
   * owned copy once, and to the sockets that asked (`own`). A feed that sends its mark holds each event until the home
   * stored it, so the copy is stored when the mark asks; with no mark, or a group measured, each time. A home back from
   * storage behind the mark applies nothing and answers `gap`, and the feed sends again. With no character held, its
   * uses wait for a checkout (_keepLate). Answers `{ ok, applied }`, and with a mark the copy's `life`, `at`, `kept`.
   * @param {string} producer @param {any[]} evs @param {[string, number, number] | null} [mark] @param {string | null} [id]
   */
  _events(producer, evs, mark = null, id = null) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h?.owned) return this._keepLate(producer, evs, id);
      const o = h.owned;
      // the sequences as the copy was last stored or read: only this method moves them between
      if (this.ownKept?.o !== o) this.ownKept = { o, at: { ...o.at } };
      const where = () => (mark ? { life: o.life, at: o.at[producer] ?? 0, kept: this.ownKept.at[producer] ?? 0 } : {});
      const last = o.at[producer] ?? 0;
      if (mark && mark[0] === o.life && mark[1] > last) return { ok: true, gap: true, applied: 0, ...where() };
      // a copy is named once, and stored with its name, so a feed never reads one copy's sequences as another's
      const named = !!mark && !o.life;
      if (named) o.life = lifeOf();
      const fresh = evs.filter((ev) => gsEvValid(ev) && ev.ci === h.id && ev.s > last).sort((a, b) => a.s - b.s);
      /** @type {Record<string, number>} */
      const u = {};
      let c = 0;
      let pieces = 0;
      /** the batch's coin its kills' Tributes paid, under `on` (homeSpoils.js spoilsTribute) */
      let tg = 0;
      // the levels of the foes the game server credited this character with killing, for its Renown (homeSkills.js)
      const kills = [];
      /** @type {any[]} the kills a reward may be earned by (homeEarned.js) */
      const heard = [];
      /** @type {number[]} the party each of those kills paid for (killRenown.js) */
      const parties = [];
      /** @type {number[]} the region each was earned in, where a war guild's seat counts it (killRenown.js) */
      const regions = [];
      /** @type {number[]} each kill's share of its Renown, in thousandths */
      const shares = [];
      /** @type {number[]} the kinds of foe it killed, a quest's steps where its script names them (questBook.js) */
      const killed = [];
      /** @type {number[]} each grant of loot's gold in the batch, for the log */
      const looted = [];
      /** @type {any} the last worn set a room judged, laid on the save once the batch is in */
      let wear = null;
      /** @type {any[]} the wear a big boss's casts spent, which the page's next save is held to */
      const spends = [];
      /** @type {any[]} each death's toll and each Resurrect's give-back, a change of its own */
      const tolls = [];
      /** @type {any[]} what the game server rolled that lays a piece in the save (homeServedPieces.js) */
      const made = [];
      this._readNow(h);
      // a star taken or given back since reaches the seat: found here, the next events' answer asks its reread
      this._firmAsk(h);
      for (const ev of fresh) {
        // a use from a seat that no longer reads the record, a join, a leave and a pupil state move no value
        if (seatEventTakes(o, ev)) {
          // only the seat that plays the record says what it wears: a socket left behind does not
          if (ev.k === 'wear' && (!o.seat || ev.n === o.seat.n)) wear = ev;
          if (ev.k === 'spent') spends.push(ev);
          applyOwn(o.own, ev, undefined, o.read);
          if (ev.k === 'use') this._pendUses(h, o, ev, u);
          // loot's coin waits in the copy, as the uses do, until a fold writes it into the save
          if (ev.k === 'loot' && ev.item == null && coinIn(ev.gold) && coinIn(o.pc + c + ev.gold)) c += ev.gold;
          if (ev.k === 'loot' && ev.item == null && coinIn(ev.gold)) looted.push(ev.gold);
          // a kill's Tribute is the server's gold too, paid on the kill where the home holds the rules
          const tribute = spoilsTribute(ev, sessionClaimMode(this));
          if (coinIn(tribute) && coinIn(o.pc + c + tribute)) [c, tg] = [c + tribute, tg + tribute];
          // a piece the game server granted is one the home knows, before the page asks for it
          if (ev.k === 'loot' && ev.item != null && this._granted(h, ev.item)) pieces += 1;
          // a kill the seat struck no blow of pays no Renown, as its page counts it no kill (ownedFields.js)
          if (ev.k === 'kill' && ev.nb !== 1) kills.push(ev.l);
          if (ev.k === 'kill' && ev.nb !== 1) heard.push(ev);
          if (ev.k === 'beside') heard.push(ev);
          if (ev.k === 'kill' && ev.nb !== 1) parties.push(killRenownOf(ev)?.p ?? 1);
          if (ev.k === 'kill' && ev.nb !== 1) regions.push(killRenownOf(ev)?.g ?? -1);
          if (ev.k === 'kill' && ev.nb !== 1) shares.push(killRenownOf(ev)?.s ?? KILL_SHARE_WHOLE);
          if (ev.k === 'kill' && ev.nb !== 1 && Number.isSafeInteger(ev.t)) killed.push(ev.t);
          // a mate's kill the seat stood beside is a quest's step too: a shared quest's foe falls to whoever strikes it
          if (ev.k === 'beside' && Number.isSafeInteger(ev.t)) killed.push(ev.t);
          // a death the server called costs the purse the home holds at once, and a raise it heard gives that back
          if (ev.k === 'death' || ev.k === 'raised') tolls.push(this._deathToll(h, o, ev.k, c));
          if (SERVED_PIECE_KINDS.includes(ev.k)) made.push(ev);
        }
        o.n[ev.k] = (o.n[ev.k] ?? 0) + 1;
      }
      if (fresh.length) o.at[producer] = fresh[fresh.length - 1].s;
      if (looted.length) console.log(`gains: ${h.id} granted ${looted.slice(0, 12).join(', ')} gold of loot`);
      const killsWord = killed.length ? questKillsWord(questBookHeld(h), killed) : null;
      if (killsWord) console.log(`quests: ${h.id} kills told: ${killsWord}`);
      const quests = killed.length ? questKillsSeen(questBookHeld(h), killed) : null;
      const quested = !!quests && !sameValue(quests, questBookOf(questBookHeld(h)));
      if (quested) {
        h.heldClock = clockQuested(h.heldClock, quests);
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      if (quested) await questGoldDue(this, h, sessionClaimMode(this));
      if (quested) await questLawDue(this, h);
      // a crime the game server saw goes in the law book (homeLaw.js)
      if (lawEventsKept(h, fresh)) await this._keep();
      if (wear) this._wornLaid(h, wear.worn);
      if (spends.length) await this._wearSpent(h, spends);
      spoilKillsTold(this, h, heard, sessionClaimMode(this));
      if (made.length) await servedPiecesLaid(this, h, made, sessionClaimMode(this));
      // a foe its character struck down may drop sheet music: the home's roll, laid in the pack (homeSheets.js)
      if (kills.length) await sheetsServed(this, h, kills.length, sessionClaimMode(this));
      o.pc += c;
      metricsLooted(this, c, tg);
      const ch = { ...(Object.keys(u).length ? { u } : {}), ...(c ? { c } : {}) };
      // the page says what of the coin its Tributes paid
      if (tg) Object.assign(ch, { tg });
      const told = Object.keys(ch).length ? this._change(o, ch) : null;
      const asked = !mark || mark[2] === 1 || Object.values(ownModesNow(this.env)).includes('measure');
      renownKills((path, body) => vaultAsk(this.env, path, body), h, kills, parties, regions, shares);
      const behind = Object.keys(o.at).some((source) => o.at[source] !== this.ownKept.at[source]);
      if (named || (asked && behind)) {
        await this._keepOwn();
        this.ownKept = { o, at: { ...o.at } };
      }
      // the piece book is on the record: a grant taken in is stored with it, so a stop does not lose it
      if (pieces || quested) await this._keepLight();
      if (fresh.length) this._tellOwn(fresh);
      if (told) this._tell({ t: 'own', ...told });
      for (const toll of tolls.filter(Boolean)) this._tell({ t: 'own', ...this._change(o, toll) });
      if (tolls.some(Boolean)) {
        await this._keepOwn();
        this.ownKept = { o, at: { ...o.at } };
      }
      // the seat that plays the copy reads the record again once its read moved (src/net/realm/ownRead.js)
      const rr = o.read?.rr && o.seat ? { rr: o.seat.n } : {};
      // a copy that holds no pupil state says so, and its seat has the relay tell it again (seatKin.js)
      return { ok: true, applied: fresh.length, ...where(), ...rr, ...(o.pupil ? {} : { pupil: false }) };
    });
  }

  /**
   * A death the server called, or a Resurrect it heard (`raised`), on the purse the home holds (deathToll.js). A death
   * takes its toll at once, as gold paid out; a raise gives the last death's toll back once, as coin that waits. Where
   * the home holds no rules the purse is the page's, and neither moves it. Answers the change to tell, or null.
   * @param {any} h @param {any} o @param {string} k @param {number} coin the batch's coin before this event
   */
  _deathToll(h, o, k, coin) {
    const raised = k === 'raised';
    const held = sessionClaimMode(this) !== 'off';
    const save = parsed(h.save);
    const owed = !held ? 0 : raised ? (coinIn(o.dt) ? o.dt : 0) : deathTollOf(save, heldPurse(save, o.pc + coin, this._paidOut(h)));
    o.dt = raised ? 0 : owed;
    metricsDeath(this, h, k, owed);
    if (!owed) return null;
    o.own.gold.c += raised ? owed : -owed;
    if (raised) o.pc += owed;
    else o.pd = this._paidOut(h) + owed;
    console.log(`deaths: ${h.id} ${raised ? 'raised, given back' : 'died, took'} ${owed} gold`);
    return raised ? { c: owed, dr: owed } : { c: -owed, dl: owed };
  }

  /**
   * The owned copy's read moved to the save and the sky the home holds now (src/net/realm/ownRead.js), read once for
   * each. A copy with none takes the save's as loose and asks its seat to read: that seat may stand on another save.
   * @param {any} h
   */
  _readNow(h) {
    const o = h?.owned;
    if (!o || typeof h.save !== 'string') return;
    const firm = h.firm ?? null;
    if (this.readAt?.o === o && this.readAt.text === h.save && this.readAt.firm === firm) return;
    const now = ownReadOf(ownOf(parsed(h.save)), firm);
    if (o.read) ownReadMoved(o.read, now);
    else o.read = { ...now, rr: true, loose: true };
    this.readAt = { o, text: h.save, firm };
  }
  /** The events applied, to each socket that asked for them: the page reads none yet. @param {any[]} fresh */
  _tellOwn(fresh) {
    const msg = { t: 'own', evs: fresh.map(({ ci: _ci, s: _s, ...ev }) => ev) };
    for (const socket of this._sockets()) if (hears(socket) && socket.deserializeAttachment()?.own === true) this._tellOne(socket, msg);
  }
  /** A socket asks for the game server's events (`own { on }`), or stops them. @param {any} ws @param {any} ask */
  _ownAsked(ws, ask) {
    ws.serializeAttachment({ ...(ws.deserializeAttachment() ?? {}), own: ask.on === true });
  }

  /**
   * The record the game server reads for a seat: the save this home holds for `player`, named by its revision, and the
   * save itself unless the game server holds that revision. `seq` is the vault's sequence the save stands on. None
   * while an act is lent, since the vault's record is then the newer, nor while the character goes: the game server
   * then reads the vault's. Read outside the queue, so a checkout or a commit never holds a seat's welcome. The seat that
   * reads (`seat`, src/net/realm/ownSeats.js) is the one whose uses fold from now, lent or not, and the answer names it.
   * @param {string} player @param {string | null} rev @param {{ n: string, at: number } | null} [seat]
   */
  async _record(player, rev, seat = null) {
    await this._ready();
    const h = this.held;
    const named = !!seat && !!h?.owned && h.player === player;
    if (named && seatRead(h.owned, seat.n, seat.at)) await this._keepOwn();
    const text = h ? this._spent(h, this._recordText(h)) : null;
    if (!h || h.player !== player || typeof text !== 'string' || h.lent || h.going) return { held: false };
    // the seat reads the save held now, so each move of its read stands from this read's time
    if (named) {
      this._readNow(h);
      ownReadSeen(h.owned.read, seat.at);
    }
    const seq = h.seq;
    if (this.rev?.text !== text) this.rev = { text, rev: await digest16(text) };
    const now = this.rev.rev;
    const reader = named ? { seat: seat.n } : {};
    // the character's sky as the vault handed it: the seat's sheet plays under it (game-server/src/character.js wearSky)
    if (typeof h.firm === 'string' && h.firm) reader.firm = h.firm;
    return now === rev ? { held: true, seq, rev: now, ...reader } : { held: true, seq, rev: now, save: text, ...reader };
  }

  /**
   * The relay's own events for this character: the uses its referees counted (`r`) and the pupil state it verified. The
   * relay sends each once, so they take no sequence. A pupil state the copy holds already is not stored again. Answers
   * `{ ok, applied }`.
   * @param {any[]} evs
   */
  _relayed(evs) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h?.owned) return { ok: true, held: false, applied: 0 };
      const o = h.owned;
      let applied = 0;
      // the copy's uses before the credits, whose weighed rise folds into the save while every slot is held
      const was = [...o.own.skills.uses];
      for (const ev of evs.slice(0, RELAY_EVS_MAX)) {
        if (!ownEventValid(ev) || ev.ci !== h.id || !(ev.k === 'pupil' || (ev.k === 'use' && ev.r === 1))) continue;
        if (ev.k === 'pupil' && pupilHeld(o, ev)) continue;
        if (seatEventTakes(o, ev)) applyOwn(o.own, ev);
        o.n[ev.k] = (o.n[ev.k] ?? 0) + 1;
        applied++;
      }
      ownModesNow(this.env);
      const credited = relayedUses((s, n, into) => this._placeUses(h, o, s, n, into), was, o.own.skills.uses);
      const credit = Object.keys(credited).length ? this._change(o, { u: credited }) : null;
      if (applied) await this._keepOwn();
      if (credit) this._tell({ t: 'own', ...credit });
      return { ok: true, applied };
    });
  }

  /**
   * Where the page's save differs from the owned copy, logged for each group the relay's `ownMode` measures: a
   * difference when it appears or changes, and again when it is gone, so a held difference is said once. Answers
   * whether the record of what was said changed.
   * @param {any} h @param {any} save
   */
  _measure(h, save) {
    const o = h.owned;
    if (!o) return false;
    const modes = ownModesNow(this.env);
    if (!Object.values(modes).includes('measure')) return false;
    o.measured = true;
    const { diffs, more } = ownDiff(o.own, save);
    /** @type {Record<string, number>} */
    const now = {};
    let changed = false;
    for (const d of diffs) {
      if (modes[d.g] !== 'measure') continue;
      const key = `${d.g} ${d.k}`;
      now[key] = d.page - d.own;
      if (o.said[key] === now[key]) continue;
      console.log(`own: ${h.id} ${key}: the server holds ${d.own}, the page ${d.page}`);
      changed = true;
    }
    for (const [g, n] of Object.entries(more)) {
      if (modes[g] !== 'measure') continue;
      now[`${g} +`] = n;
      if (o.said[`${g} +`] === n) continue;
      console.log(`own: ${h.id} ${g}: ${n} more differences`);
      changed = true;
    }
    for (const key of Object.keys(o.said)) {
      if (key in now || modes[key.slice(0, key.indexOf(' '))] !== 'measure') continue;
      console.log(`own: ${h.id} ${key}: agrees again`);
      changed = true;
    }
    if (changed) {
      for (const key of Object.keys(o.said)) if (modes[key.slice(0, key.indexOf(' '))] === 'measure') delete o.said[key];
      Object.assign(o.said, now);
    }
    return changed;
  }

  /**
   * Another character of the player is being checked out: what waits is committed first, as for a lend, and only then
   * is the page told and the lease given back. A commit that will not land, or a lent lease, keeps the character, and
   * the newer checkout fences it. Answers `{ ok, why }`.
   * @param {string} player
   */
  async _letGo(player) {
    /** @type {any} */
    const first = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h) return { ok: true };
      if (h.player !== player) return { ok: false, why: 'player' };
      if (h.lent) return { ok: false, why: 'lent' };
      h.going = true;
      if (this._heldOut(h)) {
        await this._keep(true);
        await this._keepOwn();
      }
      if (h.dirty && !h.stuck) h.due = Date.now();
      return { h };
    });
    if (!first.h) return first;
    await this._sendWaiting(first.h);
    const h = first.h;
    return this._serial(async () => {
      if (this.held !== h) return { ok: true };
      h.going = false;
      if (h.dirty && !h.stuck) {
        await this._keep();
        await this._arm();
        return { ok: false, why: 'unsent' };
      }
      this._tell({ t: 'lost', why: 'elsewhere' });
      for (const o of this._sockets()) this._close(o, HOME_CLOSE.lost, 'elsewhere');
      await vaultAsk(this.env, VAULT_RELEASE_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch });
      await this._empty();
      return { ok: true };
    });
  }

  /**
   * A checkpoint from the page: the server's fields merged in (saveOwners.js), kept, answered with the fields kept
   * against the page, and committed soon or later by what it changed. @param {any} ws @param {any} m
   */
  async _checkpoint(ws, m) {
    const h = this.held;
    if (!h || !ws.deserializeAttachment()?.hello) return this._tellOne(ws, { t: 'no', why: 'hello' });
    if (!Number.isSafeInteger(m.n)) return this._tellOne(ws, { t: 'no', why: 'frame' });
    // the page holds its checkpoints while an act runs, and the dead write nothing
    if (h.lent || h.dead) return this._tellOne(ws, { t: 'no', why: h.dead ? 'dead' : 'held', n: m.n });
    if (h.going) return this._tellOne(ws, { t: 'no', why: 'leaving', n: m.n });
    let reader = this.readers.get(ws);
    if (!reader) this.readers.set(ws, (reader = partsReader(REALM_TEXT_MAX_BYTES)));
    const text = reader.take(m);
    // a stream refused is answered, so the page sends it again from its first part
    if (text == null && reader.why) return this._tellOne(ws, { t: 'no', why: reader.why, n: m.n });
    if (text == null) return;
    // the reader bounds a save in characters, the vault in bytes
    if (enc.encode(text).byteLength > REALM_TEXT_MAX_BYTES) return this._tellOne(ws, { t: 'no', why: 'too-large', n: m.n });
    const paged = parsed(text);
    if (!paged || typeof paged !== 'object' || Array.isArray(paged)) return this._tellOne(ws, { t: 'no', why: 'save', n: m.n });
    await nearAsked(this.env, h, m);
    const now = Date.now();
    this._heldFold(h, now, true);
    // the gold the home holds, the coin that waits with it, before the page's save takes its place
    const mode = sessionClaimMode(this);
    const heldSave = mode === 'off' ? null : parsed(h.save);
    const kept = heldSave ? countGold(heldSave) : null;
    const had = kept ? kept.c + kept.p + (coinIn(h.owned?.pc) ? h.owned.pc : 0) - this._paidOut(h) : 0;
    // the gold paid out is in the page's save: a stored copy that still named it would take it again after a restart
    const paidOut = this._paidOut(h) > 0;
    const caught = this._caught(h, paged, m.ca);
    const cut = kept ? this._purse(h, paged, had, mode, heldSave) : null;
    if (cut) caught.moved = true;
    // a stone a portal took after the page took this save is still in it: it leaves here, as it left the page's pack
    if (this.stoneSaid && m.n <= this.stoneSaid.n) caught.moved = stonesOut(paged, this.stoneSaid.c) > 0 || caught.moved;
    else this.stoneSaid = null;
    // the put-ins into the Stores this save marks, counted against what the home held (packTakes.js)
    const takes = takesOpened(paged, () => heldSave ?? parsed(h.save), heldSave ? this._pieceBook(h) : null);
    const packed = heldSave ? this._packed(h, paged, heldSave, mode, m.n) : null;
    if (packed) caught.moved = true;
    // a piece known with no identification the server judged or rolled is known no more (homeIdentified.js)
    const unknown = heldSave ? identifiedHeld(this, h, paged, heldSave, mode) : null;
    if (unknown) caught.moved = true;
    takesWitnessed(this, h, takes, paged);
    this._anchorSeen(h, paged);
    const fields = caught.uses ? { ...this._fieldsOf(h), skillUses: caught.uses } : this._fieldsOf(h);
    const nightWas = heldOf(h.heldClock)?.night;
    const merged = mergeServerFields(fields, paged, { now, held: h.heldClock });
    h.heldClock = merged.held;
    const save = merged.save;
    h.save = save === paged && !caught.moved ? text : JSON.stringify(save);
    this.fields = { text: h.save, fields: merged.fields };
    this._sheetSet(h.save, save);
    // a night the home took is a rest it judged: its hours' Medical folds as the game server's uses do (homeSkills.js)
    const rested = judgedCredit(this, h, nightUses(nightWas, merged.held));
    // a slice the page told after it took this save is newer than the save's own worn pieces and effects
    if (this.sliceSaid && m.n <= this.sliceSaid.n) this._sliceLaid(h, this.sliceSaid);
    else this.sliceSaid = null;
    // and the worn set a game server judged last is newer than any save the page took
    if (this.wornSaid?.h === h) this._wornLaid(h, this.wornSaid.worn);
    this._keptSaid(h, merged.kept);
    // the tile's level, class and race are the kept save's, so the vault's row never takes the page's word for them
    if (m.summary && typeof m.summary === 'object') h.summary = summaryOwned(m.summary, save);
    h.print = printOf(save, h.summary);
    const measured = this._measure(h, save);
    const due = Date.now() + (h.print !== h.sent ? HOME_FLUSH_SOON_MS : HOME_FLUSH_LATER_MS);
    h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
    h.dirty = true;
    h.stuck = null;
    await this._keep(true);
    // a copy stored before its save would say a use is in the save that is not; one left behind reads right (_load)
    if (measured || cut || packed?.cut || unknown || paidOut) await this._keepOwn();
    const told = Object.keys(merged.told).length ? { set: merged.told } : {};
    this._tellOne(ws, { t: 'ckd', n: m.n, ...told, ...(caught.own ? { own: caught.own } : {}), ...(await takesTold(this.env, h)), ...this._told(h) });
    if (cut) this._tell({ t: 'own', ...cut });
    if (packed?.cut) this._tell({ t: 'own', ...packed.cut });
    if (unknown) this._tell({ t: 'own', ...unknown });
    if (rested) this._tell({ t: 'own', ...rested });
    if (rested) await this._keepOwn();
    // a room is judging this character's steps: its pace is read again off the save that just came
    if (Date.now() - this.pace.wanted < PACE_WANTED_MS) this._paceAsk(h);
    await estateKeptDue(this, h, sessionClaimMode(this));
    await this._arm();
    claimsCheckpointKept(this, ws);
  }

  /**
   * The purse held to the home's count (claimBook.js). A checkpoint's gold, coin and paper together, may fall freely
   * and may rise only by what the home paid: `had` is the home's gold before it. Gold that fell before may come back,
   * and a soft kind's claim gives room (purseMoved). Gold past that is counted as a flag. Where the rules are held it comes off the page's save
   * as a numbered change, coin first, which is answered.
   * @param {any} h @param {any} paged @param {number} had @param {string} mode @param {any} [heldSave]
   */
  _purse(h, paged, had, mode, heldSave = null) {
    const now = countGold(paged);
    const held = heldOf(h.heldClock) ?? newHeld();
    const moved = purseMoved(held.cb ?? null, now.c + now.p - had);
    const over = Math.min(moved.over, GOLD_CHANGE_MOST);
    // gold let stand past the count is marked (handOverLaw.js). The mark is held to the gold the save holds, its
    // banks as the home holds them, and the gold that may come back with no word: spent, put down, paid out
    const total = now.c + now.p + goldTotalOf({ bankAccounts: heldSave?.bankAccounts }) + (moved.book?.rf ?? 0);
    const cb = overKept(moved.book, mode === 'log' && over > 0 ? over : 0, total);
    const clock = { ...held };
    delete clock.cb;
    h.heldClock = cb ? { ...clock, cb } : clock;
    if (!(over > 0)) return null;
    h.flags = flagsWith(h.flags, mode === 'log' ? 'log-purse' : 'purse');
    console.log(`gains: ${h.id} ${mode} purse over by ${over}`);
    metricsPurse(this, mode, over);
    if (mode !== 'on' || !h.owned) return null;
    const c = Math.min(over, now.c);
    const p = Math.min(over - c, now.p);
    const cut = this._change(h.owned, { ...(c ? { c: -c } : {}), ...(p ? { p: -p } : {}) });
    placeChange(paged, cut, SERVER_SKILL_SLOTS);
    h.heldClock = clockOf(h.heldClock, h.owned);
    return cut;
  }

  /**
   * A checkpoint's save caught up with the home: it holds each change the page applied, up to its `ca`, and the changes
   * told after are placed in it as the page will place them. Its practice is taken within the pace. Where its uses of a
   * server slot still differ from the home's, the difference is a change of its own (`own`), told with the answer, so
   * what the page practised since its save stands. So the save holds the home's uses, and none waits any more. The held
   * clock takes the sequences. A slot that holds no count is set by the merge. Answers whether the save moved, the change, and the uses held.
   * @param {any} h @param {any} paged @param {unknown} ca
   */
  _caught(h, paged, ca) {
    const o = h.owned;
    if (!o) return { moved: false, own: null, uses: null };
    // a page that names none is a build from before the changes, which applied none of them
    const from = Number.isSafeInteger(ca) ? /** @type {number} */ (ca) : o.tn;
    const after = changesAfter(o.tl, from);
    for (const c of after) placeChange(paged, c, SERVER_SKILL_SLOTS);
    servedPiecesCaught(paged, after);
    this._heard(h, from);
    this._practised(h, o, paged);
    const uses = this._usesHeld(h);
    const list = Array.isArray(paged.skillUses) ? paged.skillUses : [];
    /** @type {Record<string, number>} */
    const d = {};
    for (const i of SERVER_SKILL_SLOTS) {
      const page = list[i] ?? 0;
      const n = uses[i] - page;
      if (Number.isSafeInteger(page) && page >= 0 && n !== 0 && Math.abs(n) <= CHANGE_MOST) d[i] = n;
    }
    o.pend = {};
    o.pc = 0;
    o.pd = 0;
    const own = Object.keys(d).length ? this._change(o, { d }) : null;
    if (own) placeChange(paged, own, SERVER_SKILL_SLOTS);
    h.heldClock = clockOf(h.heldClock, o);
    return { moved: after.length > 0 || own != null, own, uses };
  }

  /**
   * The page's practice taken as far as the pace allows (practicePace.js), once the game server's uses that wait have
   * spent theirs, and placed to fold with them. A pupil the relay vouched for goes at the pupil's pace.
   * @param {any} h @param {any} o @param {any} paged
   */
  _practised(h, o, paged) {
    const sheet = this._sheetOf(h);
    const held = heldOf(h.heldClock) ?? newHeld();
    const t = held.seconds * 1000;
    const pupil = this._pupil(o);
    const spent = practiceSpent(held.pr ?? newPractice(t), o.pend, sheet, t, { pupil });
    const { p, take } = practiceClaim(spent, paged.practice, t, sheet, { pupil });
    h.heldClock = { ...held, pr: p };
    for (const [s, n] of Object.entries(take)) this._placeUses(h, o, s, n, {});
    // and the page's other skills measured against paces of their own, where the setting asks (homeSkillPace.js)
    skillPaceChecked(this, h, paged, pupil);
  }

  /**
   * The level of the mentor the relay says stands by this pupil (ownSeats.js `o.pupil`), else 0. The relay writes the
   * state as it changes, and a seat's leave frees it, as a new seat's read does and its seat gone quiet (seatQuiet).
   * While no seat plays the character, the room its page names says it (pupilNear.js).
   * @param {any} o
   */
  _mentor(o) {
    seatQuiet(o);
    const p = o?.pupil;
    return p && Number.isSafeInteger(p.ml) && p.ml > 0 ? p.ml : nearMentor(o);
  }
  /** Whether a mentor stands by this pupil now. @param {any} o */
  _pupil(o) {
    return this._mentor(o) > 0;
  }

  /**
   * An act the page asks: the judge runs its rule on the save this home holds, and the server fields it answers are
   * kept and told (`did`). One act at a time, ACTS_PER_MINUTE at most. The judge is asked outside the queue, so a
   * checkpoint or an event meanwhile waits for nothing, and its answer is written into the save as it then stands.
   * @param {any} ws @param {any} m @param {string} raw
   */
  async _do(ws, m, raw) {
    const n = Number.isSafeInteger(m.n) ? m.n : null;
    // the page's mark, echoed on its answers: a page reloaded starts its numbers again under a new one
    const mark = typeof m.m === 'string' && ACT_MARK_RE.test(m.m) ? m.m : null;
    const said = mark ? { m: mark } : {};
    const no = (/** @type {string} */ why) => {
      // the waits are the player's: a socket that never said hello hears none
      this._tellOne(ws, { t: 'did', n, ...said, ok: false, why, ...(saidHello(ws) ? this._told(this.held) : {}) });
      return null;
    };
    // after the judge, the answer goes to the socket that asked and, with the page's mark, to the one that holds the
    // character now: a page back on a new socket while the judge ran hears it there, with the held waits
    const tell = (/** @type {any} */ msg) => {
      for (const o of new Set([ws, ...(mark ? this._sockets().filter(saidHello) : [])])) {
        this._tellOne(o, saidHello(o) ? { ...msg, ...this._told(this.held) } : msg);
      }
      return null;
    };
    const job = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || !ws.deserializeAttachment()?.hello) return no('hello');
      if (!actFrameOk(raw, m)) return no('shape');
      if (h.lent || h.dead || typeof h.save !== 'string') return no('held');
      if (h.going) return no('leaving');
      if (lessonUnowed(ownModesNow(this.env), m.k)) return no('lesson');
      // a money act asked again by its id is answered from what the home kept, and never runs twice
      const kept = goldKind(m.k) ? this._keptAct(h, m.k, m.a?.i) : null;
      if (kept) return void tell({ t: 'did', n, ...said, i: m.a.i, ...kept, ...(await stationKeptVoucher(this.env, h.id, h.heldClock, m.k, m.a.i)), ...(await scrollKeptVoucher(this.env, h.id, h.heldClock, m.k, m.a.i)) });
      // a Profession Scroll's read needs a voucher the home can sign, and its return the service's refusal (scrollActs.js)
      const scrollWhy = await scrollActRefusal(this.env, h.id, m.k, m.a, h.heldClock);
      if (scrollWhy) return no(scrollWhy);
      if (this.acting != null || !this.acts.take()) return no('busy');
      // an act with a place needs a seat there (homeSeats.js actSeatOf)
      const seat = actSeatOf(m.k, h.owned?.rooms ?? [], m.a?.o);
      if ('why' in seat) return no(seat.why);
      const at = seat.at;
      // the judge reads every use the home heard
      await this._foldKept(h);
      // a session the held clock holds shut is refused before the judge, on time no page can claim
      this._heldFold(h);
      const held = heldOf(h.heldClock) ?? newHeld();
      if (!heldGateOpen(held, m.k)) return no('soon');
      const sky = this._fieldsOf(h).classicMinutes;
      await nearAsked(this.env, h, m);
      const rode = await journeyRode(this.env, h, m);
      // an enchant's guild share is the account service's word on the character's Enchanting; unheard, it asks again
      const share = m.k === 'enchant' ? await enchantShareOf(this.env, h) : 0;
      if (share === null) return no('again');
      const a = await actArgs(this.env, h.id, m.k, m.a, {
        ts: held.ts ?? 0,
        owed: held.ro ?? null,
        mentor: this._mentor(h.owned),
        minutes: held.minutes,
        sky: Number.isFinite(sky) ? Math.floor(/** @type {number} */ (sky)) : 0,
        at,
        book: this._fieldsOf(h).rewardBook,
        rode,
        law: lawOf(h),
        share,
      });
      this.acting = { n, m: mark, at };
      this.actDone = new Promise((resolve) => {
        this.actEnd = resolve;
      });
      return { h, text: h.save, a, at };
    });
    if (!job) return;
    /** @type {Awaited<ReturnType<typeof askJudge>> | Awaited<ReturnType<typeof stationAnswer>>} */
    let r = { ok: false, why: 'judge' };
    try {
      if (!homeKind(m.k)) r = await askJudge(this.env, job.h.id, m.k, job.a, job.text);
    } catch (err) {
      console.warn(`acts: ${job.h.id} ${m.k} judge failed`, err);
    }
    // the act holds the home until its answer is written, so the next act is judged on a save with this one in it
    return this._serial(async () => {
      try {
        const h = job.h;
        if (this.held !== h || h.lent || h.going || h.dead) return tell({ t: 'did', n, ...said, ok: false, why: 'held' });
        // a seat left while the judge ran: the act's place is not the one its page stands in now, and it asks again
        if (job.at && !h.owned?.rooms?.includes(job.at)) return tell({ t: 'did', n, ...said, ...(goldKind(m.k) ? { i: m.a.i } : {}), ok: false, why: 'again' });
        // the home's own act, worked out on the save as it stands now, the coin heard folded in first
        if (homeKind(m.k)) {
          this._fold(h);
          r = m.k === 'journeyBack' ? journeyBackAnswer(h.heldClock, h.owned?.rooms ?? [], Date.now()) : await stationAnswer(this.env, h.id, m.k, m.a, parsed(h.save), h.heldClock);
        }
        // a station's fee asked from a seat where no such station stands (homeStationSeat.js)
        if (homeKind(m.k)) r = stationSeatAnswer(r, m.k, m.a, h.owned?.rooms ?? [], sessionClaimMode(this), h.id);
        if (!r.ok) {
          console.log(`acts: ${h.id} ${m.k} refused: ${r.why}`);
          return tell({ t: 'did', n, ...said, ok: false, why: r.why });
        }
        const slotted = Object.keys(r.set).some(slotField);
        const gold = goldKind(m.k) && r.own ? r.own : null;
        const id = goldKind(m.k) ? { i: m.a.i } : {};
        // the uses and the coin heard while the judge ran go in first, in the order the page places them
        const folded = (slotted || !!gold) && this._fold(h);
        const save = parsed(h.save);
        if (!save || typeof save !== 'object' || Array.isArray(save)) return tell({ t: 'did', n, ...said, ok: false, why: 'held' });
        // a checkpoint that spent the coin while the judge ran leaves it short: the page asks again on the save as it is
        if (gold && !covers(countGold(save), gold)) {
          console.log(`acts: ${h.id} ${m.k} again: the save no longer covers ${JSON.stringify(gold)}`);
          return tell({ t: 'did', n, ...said, ...id, ok: false, why: 'again' });
        }
        // a craft's pieces go on the save as it stands now, each new one under an id of the home's (homeCrafts.js)
        const crafted = craftOnSave(save, 'pc' in r ? r.pc : undefined);
        if (!crafted) return tell({ t: 'did', n, ...said, ...id, ok: false, why: 'again' });
        const judged = slotted ? parsed(job.text) : null;
        const { next, set, own } = this._actWrite(h, save, judged, r.set, gold);
        // a fee with no change numbered is not taken, so no voucher goes out for it
        if (homeKind(m.k) && !own) return tell({ t: 'did', n, ...said, ...id, ok: false, why: 'again' });
        if (Object.hasOwn(HELD_GATES, m.k) || slotted) next.held = this._heldMarked(h, m.k, judged, r.set);
        if (goldKind(m.k)) next.held = this._keptMark(h, m.a.i, own);
        // a repair the judge priced is a mend paid: each piece it named may rise to its whole once (pieceBook.js)
        if (m.k === 'repair') this._pieceBookSet(h, mendsPaid(this._pieceBook(h), save, m.a.u));
        if (m.k === 'repair') next.held = h.heldClock;
        // the Wagon Yard's mend the judge priced, as a repair's: the wagon may rise to its whole once
        if (m.k === 'wagonMend') this._pieceBookSet(h, mendsPaid(this._pieceBook(h), save, [m.a.u]));
        if (m.k === 'wagonMend') next.held = h.heldClock;
        // and the piece book lets go of any older word for what the craft took out or changed
        if (crafted.pc) this._pieceBookSet(h, craftBooked(this._pieceBook(h), crafted.pc, this.arrived));
        if (crafted.pc) next.held = h.heldClock;
        // a read's scroll kept against a refusal, and its voucher; a scroll given back marked so (scrollActs.js)
        const scrollTold = await scrollAnswered(this.env, h.id, m.k, m.a, h.heldClock);
        if (scrollTold) next.held = h.heldClock = scrollTold.held;
        // a journey's minutes pass on the held clock, as the trip's days pass on the traveller's own; it is kept as the
        // last journey, which a failed arrival asks back
        if (m.k === 'journey' && Number.isSafeInteger(r.hm)) next.held = h.heldClock = heldJourneyKept(heldJourneyed(next.held, /** @type {number} */ (r.hm)), m.a.i, gold, /** @type {number} */ (r.hm), String(job.at), Date.now());
        if (homeKind(m.k) && gold) next.held = h.heldClock = m.k === 'journeyBack' ? heldJourneyBack(next.held) : stationKeptMark(h.heldClock, m.k, m.a, m.a.i, gold);
        // where the journey ends is kept, so the landing there is one the home knows
        if (m.k === 'journey') next.held = h.heldClock = clockJourneyed(next.held ?? h.heldClock, job.a?.to, Date.now());
        // a journey clears the crime, and a court's act opens its trial or releases (homeLaw.js)
        if (m.k === 'journey' && lawJourneyed(h)) next.held = h.heldClock;
        if (lawKind(m.k)) next.held = lawKept(h, m.k, r.cr, r.tr);
        // a guilty verdict takes the stolen goods the save holds, told the page as numbered changes (homeLaw.js)
        const seized = lawKind(m.k) ? this._seized(h, next, r.cr) : [];
        h.save = JSON.stringify(next);
        this.fields = { text: h.save, fields: serverFieldsOf(next) };
        this._sheetSet(h.save, next);
        // an act can move the level, and a tile that claims another level than the save is a law finding at the vault
        h.summary = summaryOwned(h.summary, next);
        h.print = printOf(next, h.summary);
        const due = Date.now() + HOME_FLUSH_SOON_MS;
        h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
        h.dirty = true;
        h.stuck = null;
        const told = { set, ...(own ? { own } : {}), ...('v' in r && r.v ? { v: r.v } : {}), ...(scrollTold?.v ? { v: scrollTold.v } : {}) };
        if (crafted.pc) Object.assign(told, { pc: crafted.pc });
        if ('cr' in r && r.cr) Object.assign(told, { cr: r.cr });
        // the last act kept for a page, said again when it asks whether the home kept it (_last); kept with the record
        if (mark) h.did = { n, m: mark, ...id, ...told };
        await this._keep(true);
        if (folded || own) await this._keepOwn();
        for (const ch of seized) this._tell({ t: 'own', ...ch });
        // a leader's riders ride free: the hub hears the journey before the page tells them to set out
        if (m.k === 'journey') await journeyLed(this.env, h, job.a);
        console.log(`acts: ${h.id} ${m.k} done`);
        // a counter's service the judge priced is a trade the home judged: Mercantile (homeSkills.js)
        const served = judgedCredit(this, h, serviceUses(m.k, m.a));
        if (served) this._tell({ t: 'own', ...served });
        if (served) await this._keepOwn();
        // a ship the yard's haggle priced is a trade the home judged too
        const yard = judgedCredit(this, h, yardUses(m.k));
        if (yard) this._tell({ t: 'own', ...yard });
        if (yard) await this._keepOwn();
        metricsActed(this, m.k, gold);
        tell({ t: 'did', n, ...said, ...id, ok: true, ...told });
        await this._arm();
      } finally {
        this.acting = null;
        this.actEnd?.();
      }
    });
  }

  /**
   * The held clock after act `k` the judge kept, run to now: a gate's mark stamped, and the pace of each skill whose
   * uses the act spent (a raise, a mastery) spent up to now, so practice held back past it counts only the time after.
   * @param {any} h @param {string} k @param {any} judged the save the judge read @param {Record<string, unknown>} set
   */
  _heldMarked(h, k, judged, set) {
    this._heldFold(h);
    let held = heldActed(heldOf(h.heldClock) ?? newHeld(), k);
    const was = Array.isArray(judged?.skillUses) ? judged.skillUses : [];
    const now = Array.isArray(set.skillUses) ? set.skillUses : null;
    const spent = now ? now.flatMap((v, i) => (Number(v) < Number(was[i] ?? 0) ? [i] : [])) : [];
    const pr = practiceRaised(held.pr ?? null, spent, held.seconds * 1000);
    if (pr) held = { ...held, pr };
    h.heldClock = held;
    return held;
  }

  /**
   * A page whose act `n` timed out asks whether this home kept it: the act's `did` again when it is the last one kept
   * for the page's mark, else `unkept`. Only the page that asked it hears the set (its mark), so a reloaded page, whose
   * numbers start again, never takes another page's answer. An act still between its check and its write says
   * nothing here: its own `did` reaches this socket. A socket hears each act's answer once.
   * @param {any} ws @param {any} m
   */
  _last(ws, m) {
    const at = ws.deserializeAttachment();
    const n = Number.isSafeInteger(m.n) && m.n > 0 ? m.n : null;
    const mark = typeof m.m === 'string' && ACT_MARK_RE.test(m.m) ? m.m : null;
    if (!this.held || !at?.hello || n == null || mark == null || n <= (at.lastN ?? 0)) return;
    if (this.acting?.n === n && this.acting.m === mark) return;
    ws.serializeAttachment({ ...at, lastN: n });
    const d = this.held.did;
    // a craft's pieces are said again with its yes, so a page that lost the answer still lays them
    if (d && d.m === mark && d.n === n && d.pc) return void this._tellOne(ws, { t: 'did', n, m: mark, ...(d.i ? { i: d.i } : {}), ok: true, set: d.set, ...(d.own ? { own: d.own } : {}), ...(d.v ? { v: d.v } : {}), pc: d.pc });
    if (d && d.m === mark && d.n === n) this._tellOne(ws, { t: 'did', n, m: mark, ...(d.i ? { i: d.i } : {}), ok: true, set: d.set, ...(d.own ? { own: d.own } : {}), ...(d.v ? { v: d.v } : {}) });
    else this._tellOne(ws, { t: 'did', n, m: mark, ok: false, why: 'unkept' });
  }

  /**
   * The judge's `set` written into `save`, the save as it now stands. Its skill slots go as the act moved them from
   * `judged`, the save the judge read (saveOwners.js withActSlots), and its uses as a numbered change, told as `own`.
   * A home with no copy to number it, or a shift past a change's bound, writes the uses whole and tells them in the set.
   * @param {any} h @param {Record<string, unknown>} save @param {any} judged @param {Record<string, unknown>} r
   */
  _actWrite(h, save, judged, r, gold = null) {
    if (!judged && !gold) return { next: withServerSet(save, r), set: r, own: null };
    const w = judged ? withActSlots(save, judged, r) : { save, rest: r, told: {}, d: {} };
    /** @type {Record<string, unknown>} */
    const set = { ...w.rest, ...w.told };
    let next = w.save;
    let own = null;
    const shifted = Object.keys(w.d).length > 0;
    if ((shifted || gold) && h.owned && (!shifted || shiftsValid(w.d))) {
      // the act's gold goes as a change of its own, numbered with the uses it shifted, so the page places it once
      own = this._change(h.owned, { ...(shifted ? { d: w.d } : {}), ...(gold ?? {}) });
      next = applyChange(next, own).save;
      h.heldClock = clockOf(h.heldClock, h.owned);
      next.held = h.heldClock;
    } else if (shifted) {
      next.skillUses = r.skillUses;
      set.skillUses = r.skillUses;
    }
    return { next: withServerSet(next, w.rest), set, own };
  }

  /**
   * Money act `k`'s answer kept under id `i` (heldClock.js `ma`), or null: the fields the act may change as the home
   * holds them now, and the change it told, which a page that applied it skips by its number.
   * @param {any} h @param {string} k @param {unknown} i
   */
  _keptAct(h, k, i) {
    const e = (heldOf(h.heldClock)?.ma ?? []).find((x) => x.i === i) ?? scrollReadKept(h.heldClock, k, i);
    if (!e) return null;
    const fields = this._fieldsOf(h);
    const set = Object.fromEntries(ACT_KINDS[k].keys.filter((key) => fields[key] !== undefined).map((key) => [key, fields[key]]));
    if (h.did?.i === i && h.did.pc) return { ok: true, set, ...(e.c ? { own: e.c } : {}), pc: h.did.pc };
    return { ok: true, set, ...(e.c ? { own: e.c } : {}) };
  }
  /** The held clock with money act `i` kept, and the change it told, the oldest let go past KEPT_ACTS_MAX. @param {any} h @param {string} i @param {any} own */
  _keptMark(h, i, own) {
    const held = heldOf(h.heldClock) ?? newHeld();
    const ma = [...(held.ma ?? []).filter((e) => e.i !== i), { i, ...(own ? { c: own } : {}) }].slice(-KEPT_ACTS_MAX);
    h.heldClock = { ...held, ma };
    return h.heldClock;
  }

  /**
   * The relay's word that the character sat down in place room `room`, or left it: kept in the owned copy, the newest
   * SEAT_ROOMS_MAX, for the acts with a place. A socket that tells a new cell names the one it told before (`was`),
   * which goes. The newest SEAT_CELLS_MAX cells stay: one for each socket the page holds on the road.
   * @param {string} room @param {boolean} on @param {string | null} [was]
   */
  _seat(room, on, was = null) {
    return this._serial(async () => {
      await this._ready();
      const o = this.held?.owned;
      if (!o) return { ok: true, held: false };
      const rooms = o.rooms.filter((/** @type {string} */ r) => r !== room && r !== was);
      if (on) rooms.push(room);
      this.leftRooms = roomsLeft(this.leftRooms, room, on, Date.now());
      const cells = rooms.filter(cellSeatOk).slice(-SEAT_CELLS_MAX);
      o.rooms = rooms.filter((/** @type {string} */ r) => !cellSeatOk(r) || cells.includes(r)).slice(-SEAT_ROOMS_MAX);
      // the last building it stood in: a sale told a read after its seller walked out is still that counter's
      o.shop = seatFor(o.rooms, 'building') ?? o.shop ?? null;
      await this._keepOwn();
      // a crime done elsewhere clears once the character sits down out of its place (homeLaw.js)
      if (lawSeated(this.held, room, on)) await this._keep();
      // a trial open in the place left is sentenced by the home, as the court sentences a plea of guilty (homeSentence.js)
      if (lawSentenceDue(this.held, room, on)) void this._serial(() => lawSentenced(this, this.held)).catch((err) => console.warn('law: the sentence failed', err));
      // an open quest's steps: another building, or a dungeon, sat in since it was taken (questBook.js questSeated)
      const book = on ? questBookHeld(this.held) : null;
      const seated = book ? questSeated(book, room) : null;
      if (seated && seated !== book) {
        this.held.heldClock = clockQuested(this.held.heldClock, seated);
        await this._keepLight();
      }
      if (on) await questGoldDue(this, this.held, sessionClaimMode(this));
      if (on) await questLawDue(this, this.held);
      // a delivery handed over before the seat stood by its port is paid at the seat by it (homeSeaJobs.js)
      if (on && seaJobsKept(this, this.held)) void this._serial(() => seaJobsDue(this, this.held, room)).catch((err) => console.warn('sea: the kept delivery failed', err));
      // an estate claim kept for its line's write is paid once it has landed (homeEstate.js)
      if (on) await estateKeptDue(this, this.held, sessionClaimMode(this));
      return { ok: true };
    });
  }

  /**
   * A room's ask for the character's own top speeds, which its steps are judged by (stepLaw.js stepCeilings). The
   * home answers what it holds and never waits for the judge: a save the pace was not read off is sent to the judge
   * behind the answer (_paceAsk), and the room's next ask hears it. Answers `{ ok, foot, ride }`, or `{ ok: false }`.
   */
  async _paced() {
    await this._ready();
    const h = this.held;
    if (!h?.owned || h.dead || typeof h.save !== 'string' || movesModeNow(this.env) === 'off') return { ok: false };
    this.pace.wanted = Date.now();
    this._firmAsk(h);
    this._paceAsk(h);
    return this.pace.mps ? { ok: true, ...this.pace.mps } : { ok: false };
  }
  /**
   * The judge asked for the pace of the save held and the sky held, where the pace kept was read off others: one ask
   * at a time, and PACE_ASK_MS apart unless `now` says at once (the page just told its sheet moved). An ask wanted
   * at once while another runs goes as that one ends. An answer for a character let go meanwhile is dropped.
   * @param {any} h @param {boolean} [now]
   */
  _paceAsk(h, now = false) {
    const p = this.pace;
    const at = Date.now();
    const firm = h.firm ?? null;
    if (typeof h.save !== 'string' || (p.text === h.save && p.firm === firm)) return;
    if (p.busy) return void (p.again ||= now);
    if (!now && at - p.at < PACE_ASK_MS) return;
    const text = h.save;
    Object.assign(p, { busy: true, at, again: false });
    void askPace(this.env, h.id, text, firm).then(
      (mps) => {
        p.busy = false;
        if (this.held !== h) return;
        if (mps) Object.assign(p, { mps, text, firm });
        if (p.again) this._paceAsk(h, true);
      },
      () => (p.busy = false),
    );
  }
  /**
   * The character's sky read again from the vault, without its save, where the copy held is older than FIRM_AGAIN_MS
   * or `now` says at once: a star taken or given back since reaches the seat's sheet (_readNow), the boss rooms that
   * read the record, and the pace while a room asks it. Never while the record is lent.
   * @param {any} h @param {boolean} [now]
   */
  _firmAsk(h, now = false) {
    const p = this.pace;
    const at = Date.now();
    if (h.lent || (!now && at - p.firmAt < FIRM_AGAIN_MS)) return;
    p.firmAt = at;
    void vaultAsk(this.env, VAULT_PEEK_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch, firm: true }).then(
      (r) => {
        if (this.held !== h || !r || r.error) return;
        const firm = firmOk(r.firm) ? r.firm : null;
        if (firm === (h.firm ?? null)) return;
        h.firm = firm;
        void this._bossRevTold().catch(() => null);
        if (Date.now() - p.wanted < PACE_WANTED_MS) this._paceAsk(h, now);
      },
      () => null,
    );
  }

  /**
   * The slice of its sheet a page tells as its pace moves (sheetSlice.js): the pieces worn and the effects on the
   * character. Both are the page's own fields, which its next save brings anyway: laid on the save held at once, the
   * pace is read off a sheet that is current, so a buff just cast is in it. The slice is kept, and laid again over a
   * save taken before it (_checkpoint). The sky is read again and the judge asked at once. Answers `sheeted`.
   * @param {any} ws @param {any} m
   */
  _slice(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'sheeted', q, ok: false, why });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      if (movesModeNow(this.env) === 'off') return no('off');
      if (!sheetFrameOk(m)) return no('shape');
      if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      this.sliceSaid = { n: m.n, worn: m.worn, fx: m.fx };
      this._sliceLaid(h, this.sliceSaid);
      this.pace.wanted = Date.now();
      this._firmAsk(h, true);
      this._paceAsk(h, true);
      await this._keepLight();
      this._tellOne(ws, { t: 'sheeted', q, ok: true });
    });
  }
  /** A slice laid on the save held; answers whether the save moved. @param {any} h @param {{ worn: [string, number][], fx: any[] }} slice */
  _sliceLaid(h, slice) {
    const save = parsed(h.save);
    if (!save || typeof save !== 'object' || Array.isArray(save) || !sheetApplied(save, slice)) return false;
    // the page's slice says what it wears, but what the game server judged it wears stands
    if (this.wornSaid?.h === h) wornApplied(save, this.wornSaid.worn);
    h.save = JSON.stringify(save);
    this._sheetSet(h.save, save);
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    return true;
  }

  /**
   * The worn set a game server judged (game-server/src/seatWear.js) laid on the save held, and kept to lay again over
   * the page's saves and slices: the server's word on what is worn is newer than either. Answers whether it moved.
   * @param {any} h @param {[string, number][]} worn
   */
  _wornLaid(h, worn) {
    this.wornSaid = { h, worn };
    const save = parsed(h.save);
    if (!save || typeof save !== 'object' || Array.isArray(save) || !wornApplied(save, worn)) return false;
    h.save = JSON.stringify(save);
    this._sheetSet(h.save, save);
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    return true;
  }

  /** A landing a room told, queued behind the ones before it. @param {any} m */
  _leapTold(m) {
    this.landing = this.landing.then(() => this._leapJudged(m)).catch((err) => console.warn('moves: a landing failed', err));
  }
  /**
   * A landing judged on the leap book (leapLaw.js): the home keeps the pixel as where the character stands, and what
   * nothing it holds explains is a warp, counted as a flag and said in the log with both pixels. A landing a journey,
   * a portal, an anchor or a death explains is said in the log too. The rooms are not answered:
   * no body is put back for a warp yet. @param {any} m the room's word: `room`, `k`, and `at`, `far`, `tv`, `dd`
   */
  async _leapJudged(m) {
    const env = this.env;
    if (movesModeNow(env) === 'off') return;
    const at = await landingPixel(env, m);
    await this._serial(async () => {
      await this._ready();
      const h = this.held;
      const mode = movesModeNow(env);
      if (!h?.owned || h.dead || mode === 'off') return;
      const now = Date.now();
      // a room the files do not place: only a death its pose said is kept, where the character last stood
      if (!at) return void (m.dd === 1 && (h.heldClock = clockLeapt(h.heldClock, leapFell(leapBookHeld(h), now))));
      const r = await landed(env, h, m, at, { now, heard: this.leapHeard?.h === h ? this.leapHeard.at : null });
      if (this.held !== h) return;
      h.heldClock = clockLeapt(h.heldClock, r.book);
      this.leapHeard = { h, at: now };
      const moved = !r.from || r.from[0] !== at[0] || r.from[1] !== at[1];
      if (!['start', 'near', 'paced'].includes(r.v)) console.log(`moves: ${h.id} ${mode} landed in ${m.room} by ${r.v}: ${r.from} to ${at}, ${Math.round(r.px)} px, ${m.k}${m.far !== undefined ? `, ${m.far} m` : ''}${m.tv !== undefined ? `, pace ${m.tv}` : ''}`);
      if (r.v === 'warp') h.flags = flagsAdded(h.flags, mode === 'log' ? 'log-step-warp' : 'step-warp', 1);
      if (r.v === 'warp') metricsNote(this, { r: m.room, d: { from: r.from, to: at, px: Math.round(r.px), k: m.k } });
      if (r.v !== 'warp' && !moved) return;
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      if (r.v !== 'warp') return;
      await this._keepLight();
      await this._arm();
    });
  }
  /** The anchor of a save the home is taking, looked at (leapLaw.js leapAnchored): one laid where the character does
   *  not stand is not the book's, and is counted once. @param {any} h @param {any} paged */
  _anchorSeen(h, paged) {
    const mode = movesModeNow(this.env);
    if (mode === 'off') return;
    const r = anchorLooked(h, paged);
    h.heldClock = clockLeapt(h.heldClock, r.book);
    const no = r.refused ? r.refused.join(',') : null;
    if (no && no !== this.anchorNo) {
      h.flags = flagsAdded(h.flags, mode === 'log' ? 'log-step-anchor' : 'step-anchor', 1);
      console.log(`moves: ${h.id} ${mode} anchor at ${no} laid while it stood at ${r.book.s ?? '?'}`);
    }
    this.anchorNo = no;
  }
  /**
   * A page's word that its character opened a portal to pixel `to` (leapLaw.js portalFrameOk): the stone is spent on
   * the save the home holds, the far end is kept in the leap book, and the hub is told the portal stands open from
   * where the character stands, so another traveller's home can ask for it. A save with no stone opens none: it is
   * counted, and the landing has nothing to explain it. Answers `portaled`. @param {any} ws @param {any} m
   */
  _portal(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why) => this._tellOne(ws, { t: 'portaled', q, ok: false, why });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      const mode = movesModeNow(this.env);
      if (mode === 'off') return no('off');
      if (!portalFrameOk(m)) return no('shape');
      if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      const save = parsed(h.save);
      const from = leapBookHeld(h)?.s ?? null;
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      if (!stonesOut(save)) {
        h.flags = flagsAdded(h.flags, mode === 'log' ? 'log-step-stone' : 'step-stone', 1);
        console.log(`moves: ${h.id} ${mode} portal to ${m.to} with no stone held`);
        await this._keepLight();
        return no('stone');
      }
      h.save = JSON.stringify(save);
      this._sheetSet(h.save, save);
      this.stoneSaid = { n: m.n, c: this.stoneSaid?.n === m.n ? this.stoneSaid.c + 1 : 1 };
      h.heldClock = clockLeapt(h.heldClock, leapBound(leapBookHeld(h), 'p', m.to, Date.now()));
      await this._keepLight();
      if (from) await portalOpened(this.env, from, m.to);
      console.log(`moves: ${h.id} ${mode} portal opened from ${from ?? '?'} to ${m.to}`);
      this._tellOne(ws, { t: 'portaled', q, ok: true });
      await this._arm();
    });
  }

  /**
   * A page's word of a quest (questBook.js questFrameOk). `take`: the quest it took, which the judge mints on the
   * home's seed with the level the home holds; the take is kept in the quest book, and the answer carries what was
   * minted, which the page shows as its own. `end`: the quest is over, and what its take had not paid is gone. The
   * book is the held clock's: nothing is read from or written to a store here but the home's own record. Answers
   * `quested`. @param {any} ws @param {any} m
   */
  _quest(ws, m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const q = Number.isSafeInteger(m.q) ? m.q : null;
      const no = (/** @type {string} */ why, more = {}) => this._tellOne(ws, { t: 'quested', q, ok: false, why, ...more });
      if (!h?.owned || !saidHello(ws)) return no('hello');
      const mode = sessionClaimMode(this);
      if (mode === 'off') return no('off');
      if (!questFrameOk(m)) return no('shape');
      if (h.dead || h.going || typeof h.save !== 'string') return no('held');
      if (!this.gains.take()) return no('busy');
      this._heldFold(h);
      let book = questBookSeeded(questBookHeld(h), mintItemId);
      const kept = async (/** @type {any} */ next) => {
        h.heldClock = clockQuested(h.heldClock, next);
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
        await this._keepLight();
        await this._arm();
      };
      if (m.k === 'end') {
        // a success's regard and an ending's are the judge's where the server holds the guilds (homeQuests.js), for
        // a quest whose steps the server holds
        const take = questTakeByScript(book, m.s);
        const played = questStepsDone(take, '*', h.owned.rooms ?? []) || mode === 'log';
        const ask = groupHeld('guilds') && played ? questEndAsk(book, m, { rooms: h.owned.rooms ?? [], log: mode === 'log' }) : null;
        const stood = ask ? await questStanding(this.env, h.id, h.save, ask) : null;
        if (this.held !== h) return;
        if (stood) h.save = stood;
        // a won quest's Renown, the server's where it holds every skill (homeSkills.js renownQuest)
        if (m.ok === 1) renownQuest((path, body) => vaultAsk(this.env, path, body), h, take, this._fieldsOf(h).level);
        // a questline's ending gear: the judge's for the save's own character, held to the ending's steps (homeQuestGear.js)
        const won = await questGearEnded(this.env, h, book, take, m);
        if (this.held !== h) return;
        if (won) console.log(`quests: ${h.id} ${mode} ${m.s} ended ${m.o}: its gear minted, ${won.gear.length} to choose from`);
        // a won quest's gold that its page has not claimed yet stands through the end: a page hands the reward over
        // after its script's `end quest` ran
        // the gold a won quest does not keep, said with what its steps still wanted
        const lost = m.ok === 1 && mode === 'on' ? (take?.g ?? []).filter(([sym, , paid]) => paid === 0 && !questStepsDone(take, sym, h.owned.rooms ?? [])) : [];
        for (const [sym, base] of lost) console.log(`quests: ${h.id} ${mode} ${m.s} ended won with ${base} gold of ${sym} unproved: waited for ${questStepsWanted(take, sym, h.owned.rooms ?? [])}`);
        await kept(won?.book ?? questEnded(book, m.s, { won: m.ok === 1, rooms: h.owned.rooms ?? [] }));
        return this._tellOne(ws, { t: 'quested', q, ok: true, n: book.n, ...questJoinTold(take, m, h.save), ...(won ? { gear: won.gear } : {}) });
      }
      if (m.k === 'law') {
        // a script's `legal repute` line: the judge gives it where the home holds the standing (homeLegal.js)
        const r = await questLawAsked(this, h, book, m);
        if (!r) return;
        await kept(r.book);
        return this._tellOne(ws, { t: 'quested', q, ok: !r.why, ...(r.why ? { why: r.why } : {}), n: book.n });
      }
      if (m.k === 'rep') {
        // where the page holds the guilds its own regard stands; where the server does, the judge gives the line's
        const ask = groupHeld('guilds') ? questLineAsk(book, m) : null;
        if (!ask) return this._tellOne(ws, { t: 'quested', q, ok: !groupHeld('guilds'), n: book.n });
        const stood = await questStanding(this.env, h.id, h.save, ask);
        if (this.held !== h) return;
        if (!stood) return no('regard', { n: book.n });
        h.save = stood;
        await kept(questRegarded(book, m.s, m.p, m.v));
        return this._tellOne(ws, { t: 'quested', q, ok: true, n: book.n });
      }
      let why = takeRefused(book, m.s, m.n);
      // a script taken again (a restart, a quest removed with no word) is a new quest: its old take is over
      if (why === 'held') {
        book = /** @type {any} */ (questEnded(book, m.s));
        why = takeRefused(book, m.s, m.n);
      }
      if (why) {
        h.flags = flagsWith(h.flags, mode === 'log' ? `log-quest-${why}` : `quest-${why}`);
        console.log(`quests: ${h.id} ${mode} take of ${m.s} on roll ${m.n} refused: ${why}`);
        await kept(book);
        return no(why, { n: book.n });
      }
      const lv = this._fieldsOf(h).level;
      const level = Number.isSafeInteger(lv) && /** @type {number} */ (lv) >= 1 ? /** @type {number} */ (lv) : 1;
      const minted = await askQuestRoll(this.env, questAskOf(m, book, parsed(h.save), level));
      if (this.held !== h) return;
      if (!minted) return no('judge', { n: book.n });
      const seconds = (heldOf(h.heldClock) ?? newHeld()).seconds;
      const next = questTaken(book, { s: m.s, n: m.n, at: seconds, gold: minted.gold, prints: questPrints(minted.items), f: minted.qf, foes: minted.foes, steps: minted.steps, room: seatFor(h.owned.rooms ?? [], 'building') ?? seatFor(h.owned.rooms ?? [], 'any'), lv: level });
      await kept(next);
      console.log(`quests: ${h.id} ${mode} took ${m.s} on roll ${m.n}: gold ${JSON.stringify(minted.gold)}, pieces ${Object.keys(minted.items).length}`);
      this._tellOne(ws, { t: 'quested', q, ok: true, n: next.n, gold: minted.gold, items: minted.items });
    });
  }

  /**
   * What a room counted of this character's steps (stepWatch.js): the steps too fast (`f`), the jumps nobody declared
   * (`j`) and the jumps its page declared (`d`), kept as flags and said in the log with the metres over and the top
   * speed, and the times a room put the body back (`b`). @param {{ room: string, f: number, j: number, d: number, b?: number, o: number, v: number, lf?: number, lr?: number }} m
   */
  _steps(m) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      const mode = movesModeNow(this.env);
      if (!h?.owned || h.dead || mode === 'off') return { ok: false };
      // where the rooms only watch, each count is named so: `log-step-fast`; where they put a body back, `step-fast`
      const pre = mode === 'log' ? 'log-step-' : 'step-';
      metricsNote(this, { r: m.room, d: { o: m.o, v: m.v } });
      for (const [name, n] of /** @type {[string, number][]} */ ([['fast', m.f], ['jump', m.j], ['told', m.d], ['back', m.b ?? 0]])) h.flags = flagsAdded(h.flags, `${pre}${name}`, n);
      console.log(`moves: ${h.id} ${mode} in ${m.room}: fast ${m.f}, jumps ${m.j}, told ${m.d}, put back ${m.b ?? 0}, ${m.o} m over, top ${m.v} m/s, held to ${m.lf ?? '?'} on foot and ${m.lr ?? '?'} riding`);
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await this._keepLight();
      await this._arm();
      return { ok: true };
    });
  }

  /**
   * The Wild signed a fall of this character at `at` (seconds): what the save held then is filed with the vault, so a
   * seizure takes its last roll's share from that, never from a later record. @param {number} at
   */
  async _fall(at) {
    const body = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || h.lent || typeof h.save !== 'string') return null;
      return { id: h.id, lease: h.lease, epoch: h.epoch, at, ...fallTotalsOf(parsed(this._recordText(h))) };
    });
    if (!body) return { ok: true, held: false };
    const r = await vaultAsk(this.env, VAULT_FALL_PATH, body);
    if (r.error) console.log(`wild: ${body.id} fall not filed: ${r.error}`);
    return r.error ? { ok: false, why: r.error } : { ok: true };
  }

  /**
   * A raid's cleanse the relay's town cell credited this character with (raidRegard.js). Where the server holds the
   * guilds the judge gives what GrantReputation gives on the save this home holds, once a raid; where the page holds
   * them its own grant stands. @param {string} key the raid's key
   */
  _raided(key) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || h.lent || h.dead || h.going || typeof h.save !== 'string') return { ok: false, why: 'held' };
      // the legal standing's +5 where the home holds it, once a raid (homeLegal.js)
      if (!(await lawRaided(this, h, key, raidRegionOfKey(key)))) return { ok: false, why: 'law' };
      if (this.held !== h) return { ok: false, why: 'held' };
      if (!groupHeld('guilds')) return { ok: true, page: true };
      if (raidsGiven(h).includes(key)) return { ok: true, again: true };
      const stood = await questStanding(this.env, h.id, h.save, { rd: raidRegionOfKey(key) });
      if (this.held !== h) return { ok: false, why: 'held' };
      if (!stood) return { ok: false, why: 'regard' };
      h.save = stood;
      h.heldClock = clockRaided(h.heldClock, key);
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await this._keepLight();
      await this._arm();
      return { ok: true };
    });
  }

  /**
   * The page's boot found a copy on its device newer than the save this home handed it: `g` the value groups the copy
   * changes, `kept` false when the page set it aside rather than play it (the homes' door refuses). Logged once a
   * socket for the door's measure, as the page says it.
   * @param {any} ws @param {any} m
   */
  _copy(ws, m) {
    const at = ws.deserializeAttachment();
    if (!this.held || !at?.hello || at.copy) return;
    ws.serializeAttachment({ ...at, copy: true });
    const g = Array.isArray(m.g) ? OWN_GROUPS.filter((x) => m.g.includes(x)) : [];
    console.log(`own: ${this.held.id} device copy ${m.kept === false ? 'set aside' : 'played'}: ${g.length ? g.join(', ') : 'no values'}`);
  }

  /** The player leaves: the home commits and lets the character go now, as the alarm does after a reconnect's wait. */
  async _bye(/** @type {any} */ ws) {
    const at = ws.deserializeAttachment();
    if (!this.held || !at?.hello) return;
    // the socket held it to the bye: counted now, since with its hello gone no later count can know it
    this._heldFold(this.held, Date.now(), true);
    // the leaving socket hears the last commit and the bye, but holds the character no more
    ws.serializeAttachment({ ...at, hello: false, bye: true });
    this.held.linger = Date.now();
    await this._keep();
    await this.state.storage.setAlarm(Date.now());
  }

  /** One commit through the character's vault line, or the one already in flight; what it answers is applied in turn. */
  _flush() {
    return (this.flight ??= this._commit().finally(() => {
      this.flight = null;
    }));
  }
  /** The entry is made and marked out in the queue, and sent outside it, since its answer comes back through it. */
  async _commit() {
    const go = await this._serial(async () => {
      const h = this.held;
      if (!h?.dirty || h.save == null) return null;
      // the uses that wait go with it
      await this._foldKept(h);
      // kept before it goes: a home that stops while it is out cannot know whether it landed
      h.out = true;
      await this._keep();
      // the rules that spoke since the last commit landed go with it (claimBook.js)
      const flags = flagsOf(h.flags);
      h.flagsOut = flags;
      const entry = { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch, seq: h.seq + 1, save: h.save, summary: h.summary, ...(flags ? { flags } : {}) };
      return { h, entry, print: h.print };
    });
    if (!go) return;
    const r = await this._line(go.entry);
    await this._serial(() => this._landed(go.h, go.entry, r, go.print));
  }
  /** What waits, committed: twice at most, since the first may be one already in flight with an older save. @param {any} h */
  async _sendWaiting(h) {
    for (let i = 0; i < 2 && this.held === h && h.dirty && !h.stuck; i++) await this._flush();
  }

  /**
   * An act asks for the lease: what waits is committed first, then the lease and sequence are lent until the page says
   * `acted`. A commit that will not land leaves the record behind the page's save, so the act is refused, as the
   * page's own session refuses one over an unsent save. The commit runs outside the queue, since its answer goes in it.
   * @param {any} ws @param {any} m
   */
  async _lend(ws, m) {
    // an act between its judge and its write holds the save the lend would hand out: the lend waits for its write
    while (this.acting) await this.actDone;
    const h = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || !ws.deserializeAttachment()?.hello) return this._refuse(ws, 'hello');
      if (!Number.isSafeInteger(m.n)) return this._refuse(ws, 'frame');
      if (h.going) return this._refuse(ws, 'leaving', m.n);
      if (h.lent) {
        if (h.lent.n === m.n && h.lent.until != null) return void this._lent(ws, h);
        return this._refuse(ws, 'busy', m.n);
      }
      // the commit before the lend carries the uses that wait, so the record the act reads holds them
      await this._foldKept(h);
      h.lent = { n: m.n, until: null };
      if (h.dirty && !h.stuck) h.due = Date.now();
      return h;
    });
    if (!h) return;
    await this._sendWaiting(h);
    return this._serial(async () => {
      if (this.held !== h || h.lent?.n !== m.n) return;
      if (h.dirty) {
        h.lent = null;
        await this._keep();
        await this._arm();
        return this._refuse(ws, h.stuck ?? 'offline', m.n);
      }
      h.lent.until = Date.now() + HOME_LEND_MS;
      // the record as the vault holds it now, so what the act changes on it can be told apart when it comes back
      if (h.owned) h.owned.from = ownOf(parsed(h.save));
      await this._keep();
      await this._keepOwn();
      this._lent(ws, h);
      await this._arm();
    });
  }
  /** @param {any} ws @param {any} h */
  _lent(ws, h) {
    this._tellOne(ws, { t: 'lent', n: h.lent.n, lease: h.lease, seq: h.seq });
  }
  /** A frame refused, and nothing held for it. @param {any} ws @param {string} why @param {number} [n] @returns {null} */
  _refuse(ws, why, n) {
    this._tellOne(ws, { t: 'no', why, ...(n == null ? {} : { n }) });
    return null;
  }

  /** The act is over: the lease comes back, and the record with it. @param {any} ws @param {any} m */
  async _acted(ws, m) {
    const h = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || !ws.deserializeAttachment()?.hello) return this._refuse(ws, 'hello');
      if (h.lent?.until == null || h.lent.n !== m.n) return this._refuse(ws, 'lend', m.n);
      return h;
    });
    if (h) await this._takeBack(h);
  }

  /**
   * The lease taken back: the record read again from the vault (peek) and held, the act's change with it, and the page
   * told `back`. A death held for a Resurrect is held as such. A vault away is asked again shortly.
   * @param {any} h
   */
  async _takeBack(h) {
    const r = await vaultAsk(this.env, VAULT_PEEK_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch });
    return this._serial(async () => {
      if (this.held !== h || !h.lent) return;
      if (VAULT_TRANSIENT.includes(r.error)) {
        h.lent.until = Date.now() + HOME_RETRY_MS;
        await this._keep();
        return this._arm();
      }
      if (r.error) return this._lose(r.error === 'stale' ? 'moved' : r.error);
      const n = h.lent.n;
      const was = countGold(parsed(h.save));
      Object.assign(h, { lent: null, seq: r.seq, dead: r.dead === true, dirty: false, due: null, stuck: null, unsure: false });
      if (Number.isSafeInteger(r.svc)) h.svc = r.svc;
      if (!h.dead) {
        h.firm = firmOk(r.firm) ? r.firm : null;
        h.save = r.save ?? null;
        h.summary = r.summary ?? h.summary;
        h.sent = h.print = printOf(parsed(h.save), h.summary);
      }
      // the act's change moves the owned copy by as much, the events that came meanwhile kept
      if (h.owned) {
        if (!h.dead && h.owned.from && h.save != null) ownShift(h.owned.own, h.owned.from, ownOf(parsed(h.save)));
        h.owned.from = null;
      }
      await this._keep(!h.dead);
      await this._keepOwn();
      // the counted change the lent act made, told: the page's own wallet calls made it there already
      const now = h.dead ? was : countGold(parsed(h.save));
      const g = { ...(now.c !== was.c ? { c: now.c - was.c } : {}), ...(now.p !== was.p ? { p: now.p - was.p } : {}) };
      this._tell({ t: 'back', n, seq: h.seq, ...(g.c || g.p ? { g } : {}), ...(h.dead ? { dead: true } : {}) });
      await this._arm();
    });
  }

  /** @param {any} entry */
  async _line(entry) {
    const ns = this.env.VAULT_LINES;
    try {
      if (!ns) {
        const r = await vaultAsk(this.env, VAULT_COMMIT_PATH, { entries: [entry] });
        return r.results?.[0] ?? r;
      }
      const res = await ns.get(ns.idFromName(`line:${lineOf(entry.id)}`)).fetch('https://line/commit', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(entry),
      });
      return (await res.json().catch(() => null)) ?? { error: 'server' };
    } catch {
      return { error: 'offline' };
    }
  }

  /** The flags the last commit carried are filed: they come off the home's count. @param {any} h */
  _flagsSent(h) {
    if (h.flagsOut) h.flags = flagsLess(h.flags, h.flagsOut);
    h.flagsOut = null;
  }

  /** @param {any} h the checkout the commit was sent under @param {any} entry @param {any} r @param {string | null} print the entry's */
  async _landed(h, entry, r, print) {
    if (this.held !== h) return;
    h.out = false;
    if (r.ok) {
      this.retryMs = 0;
      h.unsure = false;
      h.seq = r.seq;
      h.sent = print ?? printOf(parsed(entry.save), entry.summary);
      this._flagsSent(h);
      if (h.save === entry.save) {
        h.dirty = false;
        h.due = null;
      }
      // a gain taken while the commit was out wrote no save: its coin and its flags go with the next one
      if (coinIn(h.owned?.pc) || this._paidOut(h) || flagsOf(h.flags)) {
        h.dirty = true;
        h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      }
      await this._keep();
      // the Roll follows the guilds' regard this commit holds, where the server holds them (homeRoll.js)
      rollTell(this, h, entry.save);
      return this._tell({ t: 'saved', seq: h.seq, held: r.tradeHeld ?? null, why: r.tradeHeldWhy ?? null, locked: r.locked ?? [] });
    }
    if (r.error === 'seq' && h.unsure && r.seq === entry.seq) {
      // an earlier commit landed and its answer was lost: the vault is one on, and the newest save goes after it
      this._flagsSent(h);
      h.unsure = false;
      h.seq = r.seq;
      h.due = Date.now();
      this.retryMs = 0;
      return this._keep();
    }
    if (r.error === 'seq' || VAULT_FENCED.includes(r.error)) return this._lose(r.error === 'seq' ? 'moved' : r.error);
    if (VAULT_TRANSIENT.includes(r.error)) {
      if (r.error === 'offline' || r.error === 'server') h.unsure = true;
      this.retryMs = Math.min(HOME_RETRY_MAX_MS, this.retryMs ? this.retryMs * 2 : HOME_RETRY_MS);
      h.due = Date.now() + this.retryMs;
      return this._keep();
    }
    // a refusal no retry clears (the first save's law, a save past the bound): it waits for the page's next checkpoint
    h.stuck = String(r.error ?? 'refused');
    h.due = null;
    this.retryMs = 0;
    await this._keep();
    this._tell({ t: 'no', why: h.stuck });
  }

  /**
   * The lease given back, and the home empty. It runs in the queue, since its answer does not come back through it: a
   * hello or a checkpoint that comes meanwhile waits, then finds the home empty, and is never kept only to be thrown
   * away. A vault away is asked again later.
   * @param {any} h
   */
  async _release(h) {
    return this._serial(async () => {
      // looked at again in the queue: a hello, a checkpoint or a lend since the alarm looked keeps the character
      if (this.held !== h || !this._mayGo(h)) return;
      const r = await vaultAsk(this.env, VAULT_RELEASE_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch });
      if (VAULT_TRANSIENT.includes(r.error)) {
        this.retryMs = Math.min(HOME_RETRY_MAX_MS, this.retryMs ? this.retryMs * 2 : HOME_RETRY_MS);
        h.linger = Date.now() + this.retryMs;
        return this._keep();
      }
      const leaving = this._sockets().filter((o) => o.deserializeAttachment()?.bye);
      await this._empty();
      for (const o of leaving) {
        this._tellOne(o, { t: 'bye' });
        this._close(o, 1000, 'left');
      }
    });
  }
  /** Whether the character may go now: its wait over, nothing lent or leaving, nothing to commit, no socket on it. @param {any} h */
  _mayGo(h) {
    return h.linger != null && h.linger <= Date.now() && !h.lent && !h.going && (!h.dirty || h.stuck) && !this._live();
  }

  /** The character lost to a newer checkout, a death or a ban: the page is told, and nothing of it is kept. @param {string} why */
  async _lose(why) {
    this._tell({ t: 'lost', why });
    for (const o of this._sockets()) this._close(o, HOME_CLOSE.lost, why);
    await this._empty();
  }

  async _empty() {
    const h = this.held;
    const o = h?.owned;
    if (o?.measured) {
      const n = o.n.loot + o.n.use + o.n.kill + o.n.death;
      const what = `loot ${o.n.loot}, use ${o.n.use}, kill ${o.n.kill}, death ${o.n.death}`;
      console.log(`own: ${h.id} left after ${n} events from the game server (${what}), ${Object.keys(o.said).length} differences open`);
    }
    const parked = h ? await this._park(h) : false;
    this.held = null;
    this.retryMs = 0;
    const st = this.state.storage;
    // the late uses stay for the next checkout, and every other key goes
    if (!parked) await st.deleteAll();
    else {
      const keys = [META, OWN_KEY, ...Array.from({ length: h.parts ?? 0 }, (_, i) => partKey(h.gen ?? 0, i))];
      for (let i = 0; i < keys.length; i += STORE_KEYS_MAX) await st.delete(keys.slice(i, i + STORE_KEYS_MAX));
    }
    await st.deleteAlarm();
  }

  _sockets() {
    return /** @type {any[]} */ (this.state.getWebSockets?.() ?? []);
  }
  /** Whether a socket other than `except` said hello and holds the character. @param {any} [except] */
  _live(except) {
    return this._sockets().some((o) => o !== except && saidHello(o));
  }
  /** @param {any} msg */
  _tell(msg) {
    for (const o of this._sockets()) if (hears(o)) this._tellOne(o, msg);
  }
  /** @param {any} ws @param {any} msg */
  _tellOne(ws, msg) {
    metricsAnswer(this, msg);
    try {
      ws.send(JSON.stringify(msg));
    } catch {
      /* a socket already gone */
    }
  }
  /** @param {any} ws @param {number} code @param {string} why */
  _close(ws, code, why) {
    this._tellOne(ws, { t: 'no', why });
    try {
      ws.close(code, why);
    } catch {
      /* a socket already gone */
    }
  }
}

/**
 * The commits waiting for one request: at most VAULT_GROUP_MAX, at most VAULT_GROUP_BYTES_MAX of body as the line sends
 * it, and one a character, the rest to the next group. An entry counts as its JSON, where a save full of quotes is near
 * twice its length, and one entry past the bound goes alone.
 * @template {{ entry: { id: string, save: string }, bytes?: number }} W @param {W[]} waiting @returns {W[][]}
 */
export function groupsOf(waiting) {
  /** @type {W[][]} */
  const groups = [];
  let rest = waiting;
  while (rest.length) {
    /** @type {W[]} */
    const group = [];
    /** @type {W[]} */
    const later = [];
    const ids = new Set();
    let bytes = GROUP_WRAP;
    for (const w of rest) {
      // an entry costs its JSON and the comma that joins it to the next
      const n = (w.bytes ?? enc.encode(JSON.stringify(w.entry)).byteLength) + 1;
      const fits = group.length < VAULT_GROUP_MAX && (!group.length || bytes + n <= VAULT_GROUP_BYTES_MAX);
      if (fits && !ids.has(w.entry.id)) {
        group.push(w);
        ids.add(w.entry.id);
        bytes += n;
      } else later.push(w);
    }
    groups.push(group);
    rest = later;
  }
  return groups;
}

/**
 * A vault line: the commits of many homes gathered for LINE_TICK_MS and sent to the vault as one request, which lands
 * them in one transaction. Each home's request is answered with its own entry's result.
 */
export class VaultLine {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    this.state = state;
    this.env = env;
    /** @type {{ entry: any, json: string, bytes: number, resolve: (r: any) => void }[]} */
    this.waiting = [];
    /** @type {any} */
    this.timer = null;
    /** @type {Map<string, Promise<void>>} the group each character's last commit went in, until it is answered */
    this.out = new Map();
  }

  async fetch(/** @type {Request} */ request) {
    const entry = await request.json().catch(() => null);
    if (!entry || typeof entry !== 'object' || typeof entry.id !== 'string' || typeof entry.save !== 'string')
      return json({ error: 'body' }, 400);
    // made JSON once: the group's body is built of these, and its bytes are counted off them
    const text = JSON.stringify(entry);
    const answer = await new Promise((resolve) => {
      this.waiting.push({ entry, json: text, bytes: enc.encode(text).byteLength, resolve });
      this.timer ??= setTimeout(() => {
        this.timer = null;
        void this.send();
      }, LINE_TICK_MS);
    });
    return json(answer);
  }

  /**
   * Every commit waiting, sent: one request a group. A group with a character whose earlier commit is still out goes
   * after that one is answered, so a character's commits land in the order they came.
   */
  async send() {
    const sent = groupsOf(this.waiting.splice(0)).map((group) => {
      const before = [...new Set(group.map((w) => this.out.get(w.entry.id)).filter((p) => p != null))];
      const p = Promise.all(before).then(() => this._sendGroup(group));
      for (const w of group) this.out.set(w.entry.id, p);
      const done = () => {
        for (const w of group) if (this.out.get(w.entry.id) === p) this.out.delete(w.entry.id);
      };
      p.then(done, done);
      return p;
    });
    await Promise.all(sent);
  }

  /**
   * One group to the vault. A refusal of the whole request that no retry clears comes of one entry in it, so each entry
   * is sent again alone and hears its own answer. The vault away is every entry's.
   * @param {{ entry: any, json: string, resolve: (r: any) => void }[]} group
   * @returns {Promise<void>}
   */
  async _sendGroup(group) {
    const r = await vaultAsk(this.env, VAULT_COMMIT_PATH, `{"entries":[${group.map((w) => w.json).join(',')}]}`);
    const results = Array.isArray(r.results) ? r.results : null;
    if (!results && group.length > 1 && !VAULT_TRANSIENT.includes(r.error)) {
      await Promise.all(group.map((w) => this._sendGroup([w])));
      return;
    }
    const by = new Map((results ?? []).map((x) => [x?.id, x]));
    for (const w of group) w.resolve(by.get(w.entry.id) ?? { id: w.entry.id, error: results ? 'server' : (r.error ?? 'server') });
  }
}

export const _resetHomeKey = () => {
  verifyFor = { raw: '', key: null };
};
