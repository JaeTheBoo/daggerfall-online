// A character's home for the level-up screens' tests, judged by the server's own judge (game-server/src/actVerdict.js),
// as test/server/levelup_flows.test.js's: the boot's server fields written in, each checkpoint merged by the save's
// owners (net/realm/saveOwners.js) and each act judged after the save as it stands. `hold` keeps the answer back until
// `release()`, so a test can act while the realm has not answered; `away` answers as a realm that did not, and
// `late()` gives such an act its late answer.
import './modsOff.js';
import assert from 'node:assert/strict';
import { playerEntity } from '../src/characters/playerEntity.js';
import { snapshotPlayer, restorePlayer } from '../src/systems/save/save.js';
import { SKILLS } from '../src/systems/skills.js';
import { createBankAccounts } from '../src/systems/banking.js';
import { computeEntityMods } from '../src/systems/entityMods.js';
import { computeEnchantmentMods } from '../src/systems/enchantments.js';
import { mergeServerFields, serverFieldsOf, withServerSet } from '../src/net/realm/saveOwners.js';
import { BOOT_KIND, actSetOf } from '../src/net/realm/actKinds.js';
import { setActHome } from '../src/systems/realmActs.js';
import { realmLevelAtLoad } from '../src/systems/levelUpAct.js';
import { judgeSetup, judgeBody } from '../game-server/src/actVerdict.js';

const ID = 'r0123456789abcdef0456';
const { Destruction: DES, Restoration: RES, Alteration: ALT, Illusion: ILL, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { ShortBlade: SB, LongBlade: LB, Archery: AR, HandToHand: HH, Axe: AX, BluntWeapon: BL } = SKILLS;
export const STATS = Object.freeze({ strength: 50, intelligence: 55, willpower: 45, agility: 60, endurance: 52, personality: 40, speed: 48, luck: 50 });
/** The page's line for an act the realm has not answered. */
export const AWAY = 'The realm has not answered yet.';
/** The page's line for an act asked while the last one's answer has not come. */
export const ONE = 'Wait for the realm to answer your last change.';
/** The page's line for an act the realm did not keep. */
export const NOT_KEPT = 'The realm did not answer. Try again in a moment.';

/** A fresh sheet off the player's defaults, as a page's player and the judge's own both are. */
function blank() {
  const data = { ...playerEntity };
  delete data.equip;
  return Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(data));
}

/** A spellsword's save, all skills at 40 (a live sum of 240), from a start of `start`: 230 owes level 2, 215 owes
 *  levels 2 and 3. */
export function saveOf({ start = 230 } = {}) {
  const e = blank();
  e.skills = new Array(35).fill(40);
  e.career = { name: 'Spellsword', hitPointsPerLevel: 20, advancementMultiplier: 1, primarySkills: [DES, ALT, LB], majorSkills: [SB, RES, AR], minorSkills: [ILL, THA, MYS, HH, AX, BL] };
  Object.assign(e, { characterId: ID, level: 1, maxHealth: 40, health: 40, stats: { ...STATS }, goldPieces: 0, startingLevelUpSkillSum: start, currentLevelUpSkillSum: start });
  e.bankAccounts = createBankAccounts();
  return JSON.parse(JSON.stringify(snapshotPlayer(e)));
}

const ctx = await judgeSetup();
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), ctx);
const checkpointOf = (page) => JSON.parse(JSON.stringify(snapshotPlayer(page, {})));

function homeOf(save) {
  const boot = judged({ id: 'boot', k: BOOT_KIND, save });
  assert.equal(boot.status, 200);
  let record = withServerSet(save, actSetOf(BOOT_KIND, boot.body.set));
  /** @type {Array<() => void>} */
  const held = [];
  const home = {
    lost: null,
    away: false,
    hold: false,
    /** @type {any} */ page: null,
    /** @type {string[]} the acts asked of the home */ asked: [],
    /** @type {Array<{ k: string, a: any, settle: (r: any, late: boolean) => any }>} acts it did not answer, oldest first */
    unheard: [],
    get record() { return record; },
    /** The page's checkpoint merged: answers the fields the server kept against it. */
    checkpoint(page) {
      const m = mergeServerFields(serverFieldsOf(record), checkpointOf(page));
      record = m.save;
      return m.kept;
    },
    judge(k, a) {
      if (home.away) return { ok: false, why: 'timeout' };
      assert.deepEqual(home.checkpoint(home.page), [], `the save before ${k} agrees with its home`);
      // the home's own id for the character, which seeds the level's health roll as the page's record does
      const r = judged({ id: ID, k, a, save: record });
      assert.equal(r.status, 200, JSON.stringify(r.body));
      if (!r.body.ok) return { ok: false, why: r.body.why };
      const set = actSetOf(k, r.body.set);
      record = withServerSet(record, set);
      return { ok: true, set };
    },
    /** The held answers given, in order. */
    release() { for (const go of held.splice(0)) go(); },
    /** The answer reaches the page after the press, as the session's frames do. */
    async act(k, a, settle = (/** @type {any} */ r) => r) {
      home.asked.push(k);
      if (home.hold) await new Promise((go) => held.push(() => go(null)));
      const r = home.judge(k, a);
      await null;
      if (r.why === 'timeout') home.unheard.push({ k, a, settle });
      return settle(r, false);
    },
    /** The late answer to the oldest act the realm did not answer, as the session hands it on: `r`, or the judge's now. */
    late(r = null) {
      const { k, a, settle } = /** @type {any} */ (home.unheard.shift());
      const away = home.away;
      home.away = false;
      try { return settle(r ?? home.judge(k, a), true); } finally { home.away = away; }
    },
  };
  return home;
}

/** A realm load through a home: the record read, the level owed worked out from its sums, restored, the home set. */
export function boot(save = saveOf()) {
  const home = homeOf(save);
  const snap = JSON.parse(JSON.stringify(home.record));
  realmLevelAtLoad(snap, null, { ok: true, home: () => home });
  const page = blank();
  assert.ok(restorePlayer(page, snap));
  page._online = true;
  computeEnchantmentMods(page);
  computeEntityMods(page);
  home.page = page;
  setActHome(home);
  assert.deepEqual(home.checkpoint(page), [], 'the page at its load agrees with its home');
  return { home, page };
}
