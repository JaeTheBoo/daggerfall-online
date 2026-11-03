// A realm character as the server reads it: the record the account service holds, restored into
// an entity of its own and folded as the client folds it, so the motor's stats are the record's
// and not the client's word. A client may claim a little more than its record (a skill raised since
// its last save), up to CLAIM_ALLOWANCE; a claim past that is held to it. The welcome says what the
// body runs on, so a buff past it goes as movement the server does not replay.
import { playerEntity } from '../../src/characters/playerEntity.js';
import { restorePlayer } from '../../src/systems/save/save.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { motorStats } from '../../src/scenes/shared.js';
import { jumpSpeedMultiplier, isEnhancedJumping, JUMP_SPELL_MULTIPLIER } from '../../src/systems/skills.js';

/** The folds that register themselves on import; the client loads them all before a save is read. */
const FOLDS = ['arcanePowers', 'eliteGates/spireVestiges', 'firmamentPowers', 'legacy/heirloom', 'loot/lootPowers', 'loot/lootRarity', 'martialPowers', 'revenant/revenant', 'sigil/sigilSetPowers'];
let folds = null;
const foldsLoaded = () => (folds ??= Promise.all(FOLDS.map((m) => import(`../../src/systems/${m}.js`))));

/** How far past its record a client's claim may go before it is held there: five points of each skill. */
export const CLAIM_ALLOWANCE = Object.freeze({ speed: 5, running: 5, swimming: 5, jump: 0.025 });
const RECORDS_KEPT = 256;
/** A hello waits this long for the account service, then joins on the client's stats. */
const SEAT_WAIT_MS = 3000;

/** A fresh character's sheet, as a save restores onto it. */
const blankSheet = () => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), globalThis.structuredClone({ ...playerEntity }));

/**
 * The sheet a seat's blows are rolled from when its record does not say: a new character with bare hands. It is
 * marked as another machine's player, so no fold meant for the local player runs on the server.
 */
export function stockSheet() {
  const sheet = blankSheet();
  sheet.peer = true;
  return sheet;
}

/**
 * The motor stats of a saved realm character, its level and its restored sheet (for the server to roll its
 * blows), or null when the save does not restore.
 */
export async function recordStats(saveText) {
  await foldsLoaded();
  let snap = null;
  try {
    snap = JSON.parse(saveText);
  } catch {
    return null;
  }
  const entity = blankSheet();
  try {
    if (!restorePlayer(entity, snap)) return null;
    computeEnchantmentMods(entity);
    computeEntityMods(entity);
  } catch {
    return null;
  }
  const live = motorStats(entity);
  // A Jump spell in the save is the client's to say it moves under, as free movement.
  const jump = jumpSpeedMultiplier(entity) - (isEnhancedJumping(entity) ? JUMP_SPELL_MULTIPLIER : 0);
  entity.peer = true;
  return { speed: live.speed, running: live.running, swimming: live.swimming, jump, level: entity.level, sheet: entity };
}

/**
 * The stats a shadow runs on: the client's claim, each held to its record plus the allowance.
 * A lower claim stands, since a slowed character is slower than its record. `over` names the
 * stats the claim went past. A stat the claim does not carry is left out.
 */
export function boundStats(claim, record) {
  if (!record) return { stats: claim, over: [] };
  const stats = {};
  const over = [];
  for (const k of /** @type {const} */ (['speed', 'running', 'swimming', 'jump'])) {
    if (claim[k] == null) continue;
    if (record[k] == null) {
      stats[k] = claim[k];
      continue;
    }
    const most = record[k] + CLAIM_ALLOWANCE[k];
    stats[k] = Math.min(claim[k], most);
    if (claim[k] > most) over.push(`${k} ${claim[k]} > ${most}`);
  }
  return { stats, over };
}

/**
 * Reads a seat from the account service: `/v1/gs/seat` with the player's own token. A record is
 * restored once a save number and kept, so a player who moves room is not restored again.
 * Null when the service is not reached or has no record for the token.
 */
export function createSeatSource({ url, fetch = globalThis.fetch, log = () => {} }) {
  /** @type {Map<string, { seq: number, stats: object }>} */
  const records = new Map();
  return async (tok, ci, home = null) => {
    const kept = ci ? records.get(ci) : null;
    let answer = null;
    try {
      const res = await fetch(`${url}/v1/gs/seat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ tok, ...(kept ? { seq: kept.seq } : {}), ...(home ? { home } : {}) }),
        signal: globalThis.AbortSignal.timeout(SEAT_WAIT_MS),
      });
      answer = res.ok ? await res.json() : null;
      if (!res.ok) log(`seat: the account service answered ${res.status}`);
    } catch (e) {
      log(`seat: the account service is not reached (${e?.message ?? e})`);
    }
    if (!answer) return null;
    let record = null;
    if (ci && Number.isSafeInteger(answer.seq)) {
      if (kept?.seq === answer.seq) record = kept.stats;
      else if (typeof answer.save === 'string') {
        record = await recordStats(answer.save);
        if (record) {
          records.delete(ci);
          records.set(ci, { seq: answer.seq, stats: record });
          if (records.size > RECORDS_KEPT) records.delete(records.keys().next().value);
        }
      }
    }
    return { record, hidden: Array.isArray(answer.hidden) ? answer.hidden.filter((k) => typeof k === 'string') : null };
  };
}
