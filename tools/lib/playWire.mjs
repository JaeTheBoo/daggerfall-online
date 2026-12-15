// A play bot's character over the real wire, as a page holds it: a guest signed up at the account service, a realm
// character made and first saved, then booted through its home on the relay (src/systems/realmHome.js) and played by
// the home session the page plays it by. The bot keeps its own save, as the page keeps its player: the home's save at
// each boot, with every change and server field the home tells placed on it as the page places them
// (scenes/realmHomeHost.js). Each act it sends goes on its journal with the frame's kind, the answer and the time
// the answer took. The journal never holds a key, a token, a secret or a password (journalSafe).
import { OnlineSession } from '../../src/net/online.js';
import { accountTokenMinter, register, SESSION_KEY, SERVICE_KEY } from '../../src/net/accountClient.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { reconnectWave } from '../../src/net/reconnectWave.js';
import { realmIo, realmCreate, createRealmSession } from '../../src/systems/realmSaves.js';
import { openHomeBoot } from '../../src/systems/realmHome.js';
import { placeChange, countGold } from '../../src/net/realm/homeChange.js';
import { placePieces } from '../../src/net/realm/pieceBook.js';
import { piecesLaidIn } from '../../src/net/realm/questKeptPieces.js';
import { servedPiecesAdded } from '../../src/net/realm/servedPieceLaw.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { goldKind } from '../../src/net/realm/actKinds.js';
import { botStorage } from '../loadHarness.mjs';
import { accountWay, signUp } from './fleetBot.mjs';
import { answerVerdict, journalSafe } from './playJudge.mjs';

/** Every character a play bot makes is named with this, so its characters can be found and removed later. */
export const BOT_NAME_PREFIX = 'Playbot';
/** A bot's character's name: the prefix, its number and its persona's letter. @param {number} n @param {string} persona */
export const botName = (n, persona) => `${BOT_NAME_PREFIX} ${persona.slice(0, 1).toUpperCase()}${n}`;
const LOOK = Object.freeze({ race: 'Breton', gender: 'female', faceIndex: 1, items: [] });
/** A named bot's password: bots play only a local stack or a beta, never a realm's players' accounts. */
const BOT_PASSWORD = 'a long play-bot password';

/** A piece as one short line: what a forger changes, for the journal and the cheats' checks. @param {any} it */
export const pieceLine = (it) =>
  `${it?.uid ?? '-'}:${it?.group}/${it?.templateIndex}${it?.material != null ? ` m${it.material}` : ''}${(it?.enchantments ?? []).length ? ` e${it.enchantments.length}` : ''} c${it?.currentCondition ?? '-'}/${it?.maxCondition ?? '-'}${(it?.stackCount ?? 1) > 1 ? ` x${it.stackCount}` : ''}`;

/**
 * One bot's character on the wire. `targets` are the stack's addresses, `journal(row)` keeps a row, `ids` the bot's
 * own numbers: `n`, `tag` (the run's), `ip` (its address where the service takes a load key), `key` the load key.
 */
export class WireChar {
  constructor({ n, persona, tag, targets, journal, RelayWS, key = '', ip = '127.0.0.1' }) {
    this.n = n;
    this.persona = persona;
    this.name = botName(n, persona);
    this.targets = targets;
    this.journal = journal;
    this.RelayWS = RelayWS;
    this.way = accountWay(targets.accounts, { ip, key });
    this.tag = tag;
    this.rid = `pplay${n.toString(36).padStart(5, '0')}${tag}`;
    this.rsecret = `playsecret${n.toString(36)}x${tag}`.padEnd(24, 'q');
    this.account = null;
    this.storage = null;
    this.io = null;
    this.id = null;
    this.home = null;
    /** The save as this page holds it: the home's at each boot, with the home's changes placed. */
    this.save = null;
    this.presence = null;
    this.room = null;
    this.pose = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0, mv: 0 };
    this.claimN = 0;
    /** The gold the home's changes have told this page, summed: a gain it also tells is not added twice. */
    this.told = 0;
    this.lost = null;
    this.cheat = null;
  }

  /** A row on the journal for this bot. @param {Record<string, unknown>} row */
  note(row) {
    this.journal(
      journalSafe({
        at: Date.now(),
        bot: this.n,
        persona: this.persona,
        ch: this.id,
        ...(this.cheat ? { cheat: this.cheat } : {}),
        ...row,
      }),
    );
  }

  /** A call timed and journaled: `kind` the act's kind, `sent` what went (no secret), `call` the call. */
  async timed(kind, sent, call, quiet = false, more = {}) {
    const t0 = Date.now();
    let answer;
    try {
      answer = await call();
    } catch (e) {
      answer = { ok: false, why: 'error', error: String(/** @type {any} */ (e)?.message ?? e).slice(0, 160) };
    }
    const ms = Date.now() - t0;
    // a sign-up's or a boot's answer holds the guest's secret or the whole save: only whether it went is kept
    const said = quiet
      ? { ok: answer?.ok !== false && answer?.error == null, ...(answer?.error ? { error: answer.error } : {}) }
      : shortAnswer(answer);
    this.note({
      t: 'act',
      kind,
      sent,
      answer: said,
      verdict: answerVerdict(kind, quiet ? said : answer, sent),
      ms,
      ...more,
    });
    return answer;
  }

  /** A guest signed up, as a page signs a player up. */
  async signUp() {
    const made = await this.timed('signUp', {}, () => signUp(this.way.fetch, this.way.base), true);
    if (!made?.secret) throw new Error(`no guest (${made?.error ?? 'offline'})`);
    this.account = { id: made.id, secret: made.secret, name: made.name };
    this.storage = botStorage({ [SESSION_KEY]: JSON.stringify(this.account), [SERVICE_KEY]: this.way.base });
    this.io = realmIo({ fetch: this.way.fetch, storage: this.storage });
    this.minter = accountTokenMinter({ fetch: this.way.fetch, storage: this.storage, character: () => this.id });
  }

  /**
   * The guest named with a handle and a password, as a page's Create account names it: the professions and the market
   * are a named account's. Once; answers whether the account is named.
   */
  async register() {
    if (this.handle) return true;
    const handle = `${BOT_NAME_PREFIX}${this.n.toString(36)}x${this.tag}`;
    const secret = this.account?.secret;
    const named = await this.timed(
      'register',
      {},
      () => register({ fetch: this.way.fetch, base: this.way.base, secret }, handle, BOT_PASSWORD, ACCEPTED),
      true,
    );
    if (named?.ok !== true) return false;
    this.handle = handle;
    return true;
  }

  /** A realm character made and saved first as creation saves it: `firstSave(id)` answers the save's text. */
  async create(firstSave) {
    const c = await this.timed('realmCreate', { name: this.name }, () => realmCreate(this.io, this.name, null));
    if (!c?.ok) throw new Error(`no realm character (${c?.error})`);
    this.id = c.data.id;
    const rs = createRealmSession({
      io: this.io,
      id: c.data.id,
      lease: c.data.lease,
      seq: c.data.seq ?? 0,
      gzip: c.data.gzip === true,
      hidden: () => false,
      watchHidden: () => {},
    });
    const first = await this.timed('firstSave', {}, () => rs.checkpoint(firstSave(c.data.id)));
    if (!first?.ok) throw new Error(`the first save did not land (${first?.error})`);
  }

  /** The character booted through its home, as a page boots it: the home's save is now this page's. */
  async boot() {
    const wire = this;
    // the counter's terms ride the home's `rolled` frame; the bot reads them off the wire, so its sales price at what
    // the server pays (newer sessions also return them from `roll`: realmHome.js rollAnswer)
    const HomeWS = class extends this.RelayWS {
      constructor(/** @type {any[]} */ ...args) {
        super(...args);
        this.addEventListener('message', (/** @type {any} */ e) => {
          if (typeof e.data !== 'string' || !e.data.startsWith('{"t":"rolled"')) return;
          try {
            const f = JSON.parse(e.data);
            if (Number.isSafeInteger(f.qy) && Number.isSafeInteger(f.pa))
              wire.terms = { qy: f.qy, pa: f.pa, seat: f.seat };
          } catch {
            /* not a frame */
          }
        });
      }
    };
    const boot = await this.timed(
      'homeBoot',
      {},
      () => openHomeBoot({ io: this.io, id: this.id, relay: this.targets.relay, WS: HomeWS }),
      true,
    );
    if (!boot?.ok) throw new Error(`no home (${boot?.error})`);
    this.save = boot.snap;
    this.claims = boot.claims;
    // the quests' seed and next roll the home said at hello, which a page takes its quests on
    this.qs = boot.qs ?? null;
    // the page's character is restored from the home's save: its pools are the save's, as the server counts them
    if (this.entity)
      for (const k of ['health', 'maxHealth', 'magicka', 'maxMagicka', 'fatigue'])
        if (Number.isFinite(this.save?.[k])) this.entity[k] = this.save[k];
    this.lost = null;
    const onLost = (/** @type {any} */ why) => {
      this.lost = why;
      this.note({ t: 'lost', why });
    };
    const s = boot.home({ hidden: () => false, watchHidden: () => {}, onLost });
    s.onServerFields = (set) => applyServerFields(this.save, set);
    s.onChange = (ch) => {
      placeChange(this.save, ch);
      this.told += Number.isFinite(ch?.c) ? ch.c : 0;
      if (ch?.x || ch?.b) placePieces(this.save, ch);
      if (ch?.a) piecesLaidIn(this.save, ch);
      if (ch?.m) servedPiecesAdded(this.save, ch);
      this.note({
        t: 'told',
        kind: 'change',
        c: ch?.c ?? 0,
        p: ch?.p ?? 0,
        pieces: !!(ch?.x || ch?.b || ch?.a || ch?.m),
      });
    };
    s.onSentenced = (f) => {
      this.note({ t: 'told', kind: 'sentenced' });
      if (f?.set) applyServerFields(this.save, f.set);
    };
    s.onServed = () => this.note({ t: 'told', kind: 'served' });
    // the page's host hands the session its checkpoint (saveAsItGoes): an act whose rule reads the uses waits for it
    s.saveAsItGoes?.(() => void s.checkpoint(JSON.stringify(this.save)));
    this.home = s;
    return this.save;
  }

  /** The gold this page's save holds. */
  gold() {
    return countGold(this.save ?? {}).c;
  }

  /** Pieces in this page's save. */
  items() {
    return this.save?.items ?? [];
  }

  /** The relay's room this character stands in, as the world host joins it: the home is told the seat. */
  enter(room, pose = this.pose) {
    this.pose = { ...pose };
    if (!this.presence) {
      this.presence = new OnlineSession({
        url: this.targets.relay,
        name: this.name,
        look: LOOK,
        id: this.rid,
        secret: this.rsecret,
        mintToken: this.minter,
        WebSocketImpl: this.RelayWS,
        wave: reconnectWave(),
        wire2: true,
      });
    }
    const was = this.room;
    this.room = room;
    this.presence.join(room, this.pose);
    this.note({ t: 'move', kind: 'enter', room, from: was });
  }

  /** A tick of the page's sessions: its pose and the session's own clock. */
  tick() {
    if (!this.presence) return;
    this.presence.sendPose(this.pose);
    this.presence.tick();
  }

  /** A fresh id for a claim or an arrival, as the page mints them. */
  nextId() {
    return (++this.claimN + 0x1000 + this.n * 0x100000).toString(16).padStart(16, '0');
  }

  /** The home session's acts, each journaled. */
  /** `o.mayWait`: an honest claim the server may hold for a cause not yet come; `o.mayRefuse`: one it may refuse. */
  gain(cs, sp = 0, o = {}) {
    const claims = cs.map((x) => ({ i: x.i ?? this.nextId(), ...x }));
    return this.timed(
      'gain',
      { cs: claims.map((x) => ({ k: x.k, c: x.c, key: x.key })), sp },
      () => this.home.gain(claims, sp),
      false,
      mayOf(o),
    );
  }

  /**
   * A gold claim whose pay the page adds to its purse, as realmGains.js does: where the home also told the gold as a
   * change (a pile's, a quest's), the change placed it already and only the rest is added. Answers the gold paid.
   */
  async gainGold(cs, sp = 0, o = {}) {
    const was = this.told;
    const g = await this.gain(cs, sp, o);
    const paid = (g?.rs ?? []).reduce((s, r) => s + (r?.why ? 0 : (r?.c ?? 0)), 0);
    await new Promise((res) => setTimeout(res, 400));
    this.save.goldPieces = (this.save.goldPieces ?? 0) + Math.max(0, paid - (this.told - was));
    return paid;
  }

  pack(frame) {
    return this.timed('pack', packSummary(frame), () => this.home.pack(frame));
  }

  quest(word) {
    return this.timed(`quest:${word.k}`, { s: word.s, k: word.k }, () => this.home.quest(word));
  }

  roll(s) {
    return this.timed('roll', { s: s.map((x) => ({ k: x.k, i: x.i, bt: x.bt })) }, () => this.home.roll(s));
  }

  steal(k, ps) {
    return this.timed('steal', { k, n: ps.length }, () => this.home.steal(k, ps));
  }

  /** An act; a money act carries an id of its own, as the page's (realmActs.js doAct) does. */
  act(k, a = {}, o = {}) {
    const args = goldKind(k) && a.i == null ? { ...a, i: this.nextId() } : a;
    return this.timed(`act:${k}`, { k, a: actSummary(args) }, () => this.home.act(k, args), false, mayOf(o));
  }

  spoil(word) {
    return this.timed('spoil', { r: word.r }, () => this.home.spoil(word));
  }

  /** A checkpoint of this page's save, with `patch` laid over it first (the page's own changes). */
  checkpoint(patch = {}) {
    Object.assign(this.save, patch);
    const text = JSON.stringify(this.save);
    return this.timed('checkpoint', { gold: this.gold(), items: this.items().length, bytes: text.length }, () =>
      this.home.checkpoint(text),
    );
  }

  /** The page goes: its last save and the home's bye, and its room left, as the title's exit (world.js) goes. */
  async leave() {
    if (this.home) await this.checkpoint();
    try {
      this.presence?.leave();
    } catch {
      /* gone */
    }
    this.presence = null;
    this.room = null;
    if (!this.home) return;
    const h = this.home;
    this.home = null;
    await this.timed('leave', {}, () => h.leave());
  }

  /** The page reloads: it leaves, boots again, and the save it holds is the home's own. Answers that save. */
  async relog() {
    const gold = this.gold();
    const uids = new Set(
      this.items()
        .map((p) => p.uid)
        .filter(Boolean),
    );
    const room = this.room;
    await this.leave();
    await this.boot();
    // the reloaded page stands where it stood: its room joined again, and the home seated there before it acts
    if (room) {
      this.enter(room, this.pose);
      await new Promise((r) => setTimeout(r, 1500));
    }
    // what the page held as it went is what the home hands back: an honest page's gold and pieces all come back
    const back = new Set(
      this.items()
        .map((p) => p.uid)
        .filter(Boolean),
    );
    const missing = [...uids].filter((u) => !back.has(u));
    this.note({
      t: 'expect',
      what: 'the purse and the pieces kept through a reload',
      ok: this.gold() === gold && missing.length === 0,
      found: `gold ${gold} then ${this.gold()}; ${missing.length} of ${uids.size} pieces missing`,
    });
    return this.save;
  }
}

/** What a pack frame carries, short: counts of each list and the arrivals' kinds. @param {any} f */
function packSummary(f) {
  return {
    as: (f.as ?? []).map((a) => ({ k: a.k, at: a.at, it: pieceLine(a.it) })),
    of: (f.of ?? []).length,
    us: (f.us ?? []).length,
    ws: (f.ws ?? []).length,
  };
}

/** A row's word that the server may answer an honest ask with a refusal or a hold. @param {any} o */
const mayOf = (o) => ({ ...(o?.mayRefuse ? { mayRefuse: true } : {}), ...(o?.mayWait ? { mayWait: true } : {}) });

/** An act's arguments, short: numbers and short strings kept, lists counted. @param {any} a */
function actSummary(a) {
  const out = /** @type {Record<string, unknown>} */ ({});
  for (const [k, v] of Object.entries(a ?? {})) {
    if (typeof v === 'number' || typeof v === 'boolean') out[k] = v;
    else if (typeof v === 'string') out[k] = v.slice(0, 40);
    else if (Array.isArray(v)) out[k] = `[${v.length}]`;
    else if (v && typeof v === 'object') out[k] = '{..}';
  }
  return out;
}

/** An answer, short enough for a journal row. @param {any} a */
export function shortAnswer(a) {
  if (a == null) return null;
  if (typeof a !== 'object') return a;
  const text = JSON.stringify(a);
  if (text.length <= 400) return a;
  const out = /** @type {Record<string, unknown>} */ ({});
  for (const [k, v] of Object.entries(a)) {
    const t = JSON.stringify(v) ?? '';
    out[k] = t.length <= 120 ? v : `${t.slice(0, 117)}...`;
  }
  return out;
}
