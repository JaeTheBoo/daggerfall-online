// @ts-check
// A big boss's room's door to the game server (src/net/bossBlowLaw.js). The room holds the fight; the game server holds
// the character. Each blow the room's referee is to judge is asked of it: its roll on the striker's own record. Each
// change the room's body count made to a fighter is told to it: its count of the character's health takes it, and that
// count's death is the fight's. One ask is in flight at a time; what comes meanwhile goes in the next, so a crowded court
// asks no more often than the server answers. With no answer a blow lands nothing: never the page's number.
import { BOSS_PATH, BOSS_WAIT_MS, BOSS_BLOWS_MAX, BOSS_HURTS_MAX, BOSS_SAVES_MAX, bossBlowsModeOf, readBossAnswer } from '../../src/net/bossBlowLaw.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { relayCfgValue } from '../../src/net/relayCfg.js';
import { judgeOn } from './homeActs.js';
import { askHome } from './characterHome.js';
import { bossRevsOf, bossSeatOf } from './bossRev.js';

/**
 * A safety net for a home's tell that was lost (bossRev.js): a record read longer ago than this is read again, by its
 * revision, though no newer revision was told. A tell that came is what reads it at once.
 */
export const BOSS_REC_FRESH_MS = 30_000;
/** Under `log`, a character's page and server sums are said after this many blows. */
export const BOSS_LOG_EVERY = 25;

/** The room's mode (BOSS_BLOWS), the hub's setting over the var. @param {any} room */
export const bossModeOf = (room) => bossBlowsModeOf(relayCfgValue(room._relayCfg, room.env, 'bossBlows'));

/** The game server's answer to one ask, read, or null for none. @param {any} env @param {string} body */
export async function postBoss(env, body) {
  if (!judgeOn(env)) return null;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body,
    signal: AbortSignal.timeout(BOSS_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res = typeof svc?.fetch === 'function' ? await svc.fetch(new Request(`https://judge${BOSS_PATH}`, init)) : await fetch(`${env.GS_JUDGE_URL}${BOSS_PATH}`, init);
    return readBossAnswer(await res.json().catch(() => null));
  } catch {
    return null;
  }
}

/**
 * The door: `blow(b)` asks one blow's roll and answers it (0 for none), `hurt(h)` tells one change to a count and
 * answers the character's count after it (`{ hp, max, dead }`, or null for no answer). `b` and `h` name the account
 * (`s`) and the character (`ci`), as bossBlowLaw.js reads them. The door of `room` reads a record again when its home
 * told the room a revision the door has not read against (bossRev.js).
 * @param {{ env: any, f: string, room?: any, post?: (env: any, body: string) => Promise<any>, home?: (env: any, ci: string, ask: any) => Promise<any>, now?: () => number, log?: (line: string) => void }} o
 */
export function createBossDoor({ env, f, room = null, post = postBoss, home = askHome, now = Date.now, log = (l) => console.log(l) }) {
  /** @type {Map<string, { s: string, rev: string | null, recAt: number, heard: string | null, owed: any, told: Set<string>, reread?: Promise<boolean> | null }>} */
  const chars = new Map();
  const revs = room ? bossRevsOf(room) : null;
  /** Whether the record must be read again: a revision told since the last read, or the safety net's time passed. */
  const moved = (/** @type {any} */ c, /** @type {string} */ ci) => (revs?.get(ci) ?? null) !== c.heard || now() - c.recAt >= BOSS_REC_FRESH_MS;
  /** One read of the record, naming the room its home tells from now. @param {any} c @param {string} ci */
  const read = (c, ci) => {
    c.heard = revs?.get(ci) ?? null;
    c.recAt = now();
    // named even where no socket plays it: `rm` is how the home knows a boss room's read
    const rm = room ? bossSeatOf(room, ci) : null;
    return home(env, ci, { t: 'rec', player: c.s, ...(c.rev ? { rev: c.rev } : {}), rm });
  };
  /** @type {{ blows: any[], hurts: any[], wait: Promise<any> | null, go: ((a: any) => void) | null } | null} */
  let next = null;
  let flying = false;
  let q = 0;
  const trips = { n: 0, ms: 0, most: 0, none: 0 };
  const once = (/** @type {any} */ c, /** @type {string} */ why, /** @type {string} */ ci) => {
    if (c.told.has(why)) return;
    c.told.add(why);
    log(`[boss] ${f}: ${ci}: ${why}`);
  };
  const charOf = (/** @type {string} */ s, /** @type {string} */ ci) => {
    let c = chars.get(ci);
    if (!c || c.s !== s) chars.set(ci, (c = { s, rev: null, recAt: -Infinity, heard: null, owed: null, told: new Set() }));
    return c;
  };

  /** The saves this ask must carry: each character the server lacks, or whose home told a revision not yet read. */
  async function savesFor(/** @type {Set<string>} */ cis) {
    const saves = [];
    for (const ci of cis) {
      const c = chars.get(ci);
      if (!c || (c.rev && !c.owed && !moved(c, ci))) continue;
      if (saves.length >= BOSS_SAVES_MAX) break;
      if (!c.owed) {
        const r = await read(c, ci);
        if (!r?.held || typeof r.rev !== 'string') {
          once(c, 'its home lends no record now', ci);
          continue;
        }
        if (typeof r.save === 'string') c.owed = { ci, rev: r.rev, save: r.save, firm: typeof r.firm === 'string' ? r.firm : null };
        c.rev = r.rev;
      }
      if (c.owed) saves.push(c.owed);
    }
    return saves;
  }

  /**
   * The record asked of its home again for a blow the server found it too old for (a spell learnt, a piece drawn, a
   * bottle drunk since the save): true when a newer save came, handed with the next ask. Read only when the home told
   * a revision since the last read: a record that has not moved holds no newer save. One read a character at a time.
   */
  function fresher(/** @type {any} */ c, /** @type {string} */ ci) {
    if (!c.reread && !moved(c, ci)) return Promise.resolve(false);
    c.reread ??= read(c, ci)
      .then(
        (/** @type {any} */ r) => {
          if (!r?.held || typeof r.rev !== 'string' || typeof r.save !== 'string' || r.rev === c.rev) return false;
          c.owed = { ci, rev: r.rev, save: r.save, firm: typeof r.firm === 'string' ? r.firm : null };
          c.rev = r.rev;
          return true;
        },
        () => false,
      )
      .finally(() => (c.reread = null));
    return c.reread;
  }

  async function fly(/** @type {{ blows: any[], hurts: any[] }} */ batch) {
    const cis = new Set([...batch.blows, ...batch.hurts].map((x) => x.ci));
    const saves = await savesFor(cis);
    const t0 = globalThis.performance.now();
    const a = await post(env, JSON.stringify({ f, saves, blows: batch.blows, hurts: batch.hurts }));
    const ms = globalThis.performance.now() - t0;
    if (!a) trips.none++;
    else {
      trips.n++;
      trips.ms += ms;
      trips.most = Math.max(trips.most, ms);
      for (const s of saves) {
        const c = chars.get(s.ci);
        if (c && !a.need.has(s.ci)) c.owed = null;
      }
      // a fold the server let go: the record is handed again with the character's next ask
      for (const ci of a.need) {
        const c = chars.get(ci);
        if (c) c.rev = null;
      }
    }
    return a;
  }

  /** Puts `blows` and `hurts` in the next ask, sent now if none is in flight; answers that ask's answer. */
  function ask(/** @type {any[]} */ blows, /** @type {any[]} */ hurts) {
    if (!next) next = { blows: [], hurts: [], wait: null, go: null };
    const n = next;
    if (n.blows.length + blows.length > BOSS_BLOWS_MAX || n.hurts.length + hurts.length > BOSS_HURTS_MAX) return Promise.resolve(null);
    n.blows.push(...blows);
    n.hurts.push(...hurts);
    n.wait ??= new Promise((go) => (n.go = go));
    if (!flying) void drain();
    return n.wait;
  }
  async function drain() {
    flying = true;
    try {
      while (next) {
        const n = next;
        next = null;
        let a = null;
        try {
          a = await fly(n);
        } catch {
          a = null;
        }
        n.go?.(a);
      }
    } finally {
      flying = false;
    }
  }

  return {
    f,
    trips,
    chars,
    /** A fight's own keeping beside the door: its fighters' counts as last told, its sums under `log`. @type {any} */
    bodies: null,
    /** @type {any} */
    sums: null,
    /** One blow: `{ s, ci, r, t, at, bk?, sp? }`. Answers its roll, 0 when the server gave none. */
    async blow(/** @type {any} */ b) {
      const c = charOf(b.s, b.ci);
      for (let tries = 0; ; tries++) {
        const mine = { ...b, q: (q = (q + 1) % 0x7fffffff) };
        const a = await ask([mine], []);
        if (!a) {
          once(c, 'no answer from the game server: its blows land nothing', b.ci);
          return 0;
        }
        if (a.need.has(b.ci)) once(c, 'the game server holds no fold of its record yet', b.ci);
        // asked once more only on a newer save: a name no record holds is read once and lands nothing
        if (tries === 0 && a.st.has(mine.q) && (await fresher(c, b.ci))) continue;
        return a.d.get(mine.q) ?? 0;
      }
    },
    /** Changes to counts, `{ s, ci, h, m? }` or `{ s, ci, l: 1 }`. Answers each character's count after them, or null. */
    async hurts(/** @type {any[]} */ hs) {
      if (!hs.length) return new Map();
      for (const h of hs) charOf(h.s, h.ci);
      const out = await ask([], hs);
      return out ? new Map(out.v.map((/** @type {any} */ v) => [v.ci, v])) : null;
    },
  };
}
