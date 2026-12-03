// The red team's realm (tools/redteam.mjs): characters' homes as the PTR could run them with every switch on, over the
// real vault, account service, act judge and stock, in this process (test/homeHarness.mjs standHome). Each character
// is a home beside the realm's first, so two of them can hand each other things. What the home keeps is read off its
// own memory of the character (its held save, its gold count, its copy of the uses), never off what a page said, and
// every `gains:` line the home logs is kept by character, for the campaign's table.
import { standHome } from '../../test/homeHarness.mjs';
import { recordOf } from '../../test/realmSeat.mjs';
import { claimModeNow } from '../../server/src/characterHome.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { characterSave } from './playStage.mjs';
import { setChapterSheet, chapterSheetWire } from '../../src/systems/chapterAct.js';
import { createActPool } from '../../game-server/src/actPool.js';

/** The settings a PTR with every switch on runs: the home's, the relay's and the account service's. */
export const PTR = Object.freeze({
  claims: 'on',
  ownMode: 'skills:server,guilds:server,fleet:server,law:server,standing:server',
  moves: 'on',
  eventKills: 'server',
  stockLaw: 'all',
});
/** The same PTR whose homes keep what nothing proves (UNPROVED `keep`), with the hand-over gate that goes with it. */
export const PTR_KEEP = Object.freeze({ ...PTR, unproved: 'keep', handOver: 'on' });
/** @type {typeof PTR & { unproved?: string, handOver?: string }} the settings a realm opens on where none are said */
let standing = PTR;
/** Every realm opened from here on stands on `settings`, where its opener says none. @param {typeof standing} settings */
export const realmSettings = (settings) => {
  standing = settings;
};

/** Every `gains:` line a home logged, and the home's other words, by the character the line names. */
const said = { lines: /** @type {string[]} */ ([]), on: false };
/**
 * The homes' log is read, not printed: each `gains:` line is kept for the table, and the home's own warnings stay out
 * of a campaign's output. Once a process.
 */
function listen() {
  if (said.on) return;
  said.on = true;
  const log = console.log.bind(console);
  const warn = console.warn.bind(console);
  // a line that names a realm character is the homes' or the judge's; any other is the caller's own
  const ours = (/** @type {string} */ line) => line.startsWith('[home]') || / r[0-9a-f]{20}(?![0-9a-f])/.test(line);
  console.log = (...args) => {
    const line = args.map(String).join(' ');
    if (ours(line)) said.lines.push(line);
    else log(...args);
  };
  console.warn = (...args) => {
    const line = args.map(String).join(' ');
    if (ours(line)) said.lines.push(line);
    else warn(...args);
  };
}

/** The lines the homes logged of character `id` since mark `from` (`said.lines.length` then). */
export const gainsOf = (/** @type {string} */ id, from = 0) =>
  said.lines
    .slice(from)
    .filter((l) => l.startsWith('gains: ') && l.includes(` ${id} `))
    .map((l) => l.replace(` ${id} `, ' '));
/** Every line the homes and the judge logged of character `id` since mark `from`. */
export const saidOf = (/** @type {string} */ id, from = 0) => said.lines.slice(from).filter((l) => l.includes(id));
export const linesNow = () => said.lines.length;

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const NAMES =
  'Ada Bryn Cael Dara Eryk Fenn Gale Hale Isla Jory Kell Lira Mael Nyla Orin Pell Quin Rhea Sorn Tali Ulla Vane Wren Xara Yori Zane'.split(
    ' ',
  );

/** The judge's threads every realm of a process asks with `judge: 'thread'`, started once. */
let pool = /** @type {any} */ (null);
/** The judge's sheet as the game server pulled it: the Chapters shut, every hall at its classic price. */
const SHEET = chapterSheetWire({ error: 'chapters-closed' }, 1);
/** One judge thread on the game's files at `arena2`, as the game server's judge runs (actPool.js), loaded. */
async function judgeThread(/** @type {string} */ arena2) {
  if (!pool) {
    pool = createActPool({ count: 1, arena2, log: () => {} });
    pool.post('chapters', SHEET);
  }
  await pool.ready;
  return pool;
}
/** The judge's threads let go, so the process may end. */
export async function closeJudges() {
  const p = pool;
  pool = null;
  await p?.close();
}

/**
 * A realm for a campaign: its first home stood on the real service, the judge and the stock behind every home of it,
 * and the PTR's settings (or `settings`). `arena2` is the game's files, which the judge and a whole character read.
 * `judge` is where the judge runs: in this process, or `thread` on a thread of its own as the game server runs it.
 * @param {{ arena2: string, settings?: typeof standing, judge?: 'here' | 'thread' }} o
 */
export async function openRealm({ arena2, settings = standing, judge = 'here' }) {
  listen();
  const thread = judge === 'thread' ? await judgeThread(arena2) : null;
  const judgeCtx = thread ? null : await judgeSetup({ arena2 });
  // the judge's thread holds the sheet the game server pulled: the Chapters shut, every hall at its classic price
  setChapterSheet(SHEET);
  const stock = createStock({
    run: thread
      ? (bytes) => thread.run(bytes)
      : async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))),
  });
  /** @type {any} the first home: every later one stands beside it */
  let first = null;
  let made = 0;
  const realm = {
    arena2,
    settings,
    stock,
    /** every judge ask, by its kind, for a scenario that must know the judge was asked */
    asks: /** @type {any[]} */ ([]),
    /**
     * A character of `kind` (playKinds.mjs: fighter, ranger, mage) or a plain one, at `level`, with `gold`, `items`
     * besides its kit, and `more` laid over its save: its home, seated nowhere yet.
     * `save` is a whole save to stand it on instead, as a stage's bot holds it (playStage.mjs saveOf).
     * @param {{ kind?: string | null, level?: number, gold?: number, items?: any[], more?: Record<string, unknown>, name?: string, save?: any }} [o]
     */
    async character({
      kind = 'fighter',
      level = 10,
      gold = 10_000,
      items = [],
      more = {},
      name = NAMES[made % NAMES.length] +
        (made >= NAMES.length ? NAMES[Math.floor(made / NAMES.length) % NAMES.length].toLowerCase() : ''),
      save: given = null,
    } = {}) {
      made++;
      const save = given
        ? structuredClone(given)
        : JSON.parse(await characterSave(arena2, { name, kind, level, health: kind ? 400 : 300 }));
      const whole = {
        ...save,
        goldPieces: gold,
        items: [...(save.items ?? []), ...items.map((it) => structuredClone(it))],
        ...more,
      };
      const H = await standHome(settings.claims, whole, first ? { beside: first, name } : { name });
      if (!first) {
        first = H;
        realm.S = H.S;
        realm.env = H.env;
        Object.assign(H.env, {
          OWN_MODE: settings.ownMode,
          MOVES: settings.moves,
          EVENT_KILLS: settings.eventKills,
          STOCK_LAW: settings.stockLaw,
          GS_JUDGE_KEY: 'k'.repeat(40),
        });
        Object.assign(H.S.env, { OWN_MODE: settings.ownMode, EVENT_KILLS: settings.eventKills });
        if (settings.unproved) H.env.UNPROVED = settings.unproved;
        if (settings.handOver) H.env.HANDOVER = H.S.env.HANDOVER = settings.handOver;
        // the Lost and Found takes a floor's leftovers only from the home (server-account/src/lostSpoils.js lostByHome)
        H.S.env.LOST_SPOILS = 'home';
        H.env.JUDGE = {
          fetch: async (/** @type {Request} */ req) => {
            if (req.url.endsWith(STOCK_PATH)) {
              const a = await stock.ask(await req.json());
              return new Response(JSON.stringify(a.body), { status: a.status });
            }
            const bytes = new Uint8Array(await req.arrayBuffer());
            try {
              realm.asks.push(JSON.parse(new TextDecoder().decode(bytes)));
            } catch {
              // a body the judge reads its own way
            }
            return Response.json(thread ? (await thread.run(bytes)).body : judgeBody(bytes, judgeCtx).body);
          },
        };
      }
      // the modes as every home's next frame reads them
      claimModeNow(H.env);
      return characterOf(realm, H);
    },
    /** The process's held slots and groups put back as no setting holds them. */
    release() {
      holdAllSkills(false);
      holdGroups([]);
      setChapterSheet(null);
    },
  };
  return /** @type {any} */ (realm);
}

/**
 * One character's home as a page meets it: frames sent as the page sends them, each answer read, and what the home
 * holds now read off its own memory. `id` is the character's realm id, which the home's lines name.
 * @param {any} realm @param {any} H
 */
function characterOf(realm, H) {
  let q = 1000;
  let n = 0;
  let claim = 0;
  const mark = linesNow();
  const c = {
    H,
    realm,
    id: H.a.character,
    name: H.a.handle ?? null,
    /** A fresh claim or arrival id, as the page mints them. */
    nextId: () => U(++claim + 0x1000),
    /** The gold the home counts now: the coin its save holds, what waits with it, less what it paid out. */
    gold: () => H.home._goldHeld(H.home.held),
    /** The save the home holds now, parsed. */
    save: () => JSON.parse(H.home.held.save),
    items: () => c.save().items ?? [],
    /** The pieces the home holds now, by a print of each: its id, kind and the fields a forger changes. */
    pieces: () => c.items().map((it) => pieceLine(it)),
    /** Every `gains:` line the home logged of this character since it stood. */
    gains: (from = mark) => gainsOf(c.id, from),
    lines: linesNow,
    /** The relay tells the home its character sits in `room` (homeSeats.js). */
    seat: (/** @type {string} */ room, on = true) => H.home._seat(room, on),
    /** A gain frame of `cs` claims (`{ k, c, key? }`, an id minted for each unless it names one), and gold spent `sp`. */
    async gain(/** @type {any[]} */ cs, sp = undefined) {
      await H.send({ t: 'gain', q: ++q, cs: cs.map((x) => ({ i: x.i ?? c.nextId(), ...x })), ...(sp ? { sp } : {}) });
      return H.ws.last('gained');
    },
    /** A pack frame: arrivals `as`, pieces put down or sold `of`, changes `us`, wear `ws`. */
    async pack(/** @type {any} */ frame) {
      await H.send({ t: 'pack', q: ++q, n: 0, ...frame });
      return H.ws.last('packed');
    },
    /** A roll of the place's lists the character sits in. */
    async roll(/** @type {any[]} */ s) {
      await H.send({ t: 'roll', q: ++q, s });
      return H.ws.last('rolled');
    },
    /** A theft the page's trade window or cupboard sends (`shop` or `house`), the stock's dice at `roll`: 0.99 is
     *  never seen. Answers the home's `stole` frame. */
    async steal(/** @type {string} */ k, /** @type {any[]} */ ps, roll = 0.99) {
      const was = Math.random;
      Math.random = () => roll;
      try {
        await H.send({ t: 'steal', q: ++q, k, ps });
      } finally {
        Math.random = was;
      }
      return H.ws.last('stole');
    },
    /** A quest frame (`take`, `end`) as the quest engine's host sends it. */
    async quest(/** @type {any} */ frame) {
      await H.send({ t: 'quest', q: ++q, ...frame });
      return H.ws.last('quested');
    },
    /** An act the judge runs (actKinds.js), answered once the judge and the write are done. */
    async act(/** @type {string} */ k, /** @type {any} */ a = {}) {
      n += 1;
      await H.send({ t: 'do', n, k, a: { ...a, i: a.i ?? U(5000 + n) } });
      await settle();
      return H.ws.all('did').find((f) => f.n === n) ?? null;
    },
    /** A checkpoint of `page` (the save the page holds, laid over the home's own), told every change so far. */
    async checkpoint(/** @type {any} */ page = {}) {
      try {
        return await H.checkpoint({ ...c.save(), ...page });
      } catch (e) {
        return { refused: String(/** @type {any} */ (e)?.message ?? e) };
      }
    },
    /**
     * The game server's word for this character, as the relay's door hands it on: loot grants, uses, kills, deaths
     * and raises (ownedFields.js OWN_EVENT_KINDS), each named for this character.
     */
    async told(/** @type {any[]} */ evs, producer = 'aa00bb11cc22dd33') {
      c.seq = c.seq ?? 0;
      return H.home._events(
        producer,
        evs.map((ev) => ({ ...ev, s: ++c.seq, ci: c.id })),
      );
    },
    /**
     * The record the vault holds after the home commits it, as an act's lend does: what a trade, the market or a
     * vault reads. Answers the record and the lease the home lent, or null where the lend was refused.
     */
    async lent() {
      const ln = ++n + 9000;
      await H.home.webSocketMessage(H.ws, JSON.stringify({ t: 'lend', n: ln }));
      for (
        let k = 0;
        k < 40 && !H.ws.all('lent').some((f) => f.n === ln) && !H.ws.all('no').some((f) => f.n === ln);
        k++
      )
        await settle();
      const lent = H.ws.all('lent').find((f) => f.n === ln);
      if (!lent) return null;
      return { n: ln, lease: lent.lease, seq: lent.seq, record: recordOf(H.S.env, c.id) };
    },
    /** The lease given back after an act, and the record read again. */
    async back(/** @type {number} */ ln) {
      await H.home.webSocketMessage(H.ws, JSON.stringify({ t: 'acted', n: ln }));
      await settle();
    },
    /** What the home holds of the character, for a scenario's before and after. */
    held() {
      const s = c.save();
      return {
        gold: c.gold(),
        saveGold: countGold(s).c,
        items: (s.items ?? []).length,
        prints: (s.items ?? []).map(pieceLine),
        skills: [...(s.skills ?? [])],
        uses: [...(s.skillUses ?? [])],
        level: s.level,
        stats: { ...(s.stats ?? {}) },
        maxHealth: s.maxHealth,
        factionRep: structuredClone(s.factionRep ?? null),
        guilds: structuredClone(s.guildMemberships ?? null),
        flags: { ...(H.home.held.flags ?? {}) },
      };
    },
  };
  return c;
}

/** A piece as one line: what a forger changes (kind, material, rarity, enchantments, condition, count). */
export function pieceLine(/** @type {any} */ it) {
  const e = (it.enchantments ?? []).length;
  const a = (it.affixes ?? it.lootAffixes ?? []).length;
  return `${it.uid ?? '-'}:${it.group}/${it.templateIndex}${it.material != null ? ` m${it.material}` : ''}${it.rarity != null ? ` r${it.rarity}` : ''}${e ? ` e${e}` : ''}${a ? ` a${a}` : ''} c${it.currentCondition ?? '-'}/${it.maxCondition ?? '-'}${(it.stackCount ?? 1) > 1 ? ` x${it.stackCount}` : ''}`;
}

export { U, settle };
