// A dungeon's loot on the game server that runs its foes. The server mints each container's terms: a body's when it
// dies, a pile's when the layout stands. It judges every take: a client sends its claims up the server's socket, and
// the server rolls the container's base once, on the dice and terms every client uses (scenes/roomBaseRoll.js). It
// judges each claim by the room's own rule (systems/roomLoot.js judgeRoomClaim) and answers with the room's word,
// which each client lands as the host's word. Nothing here runs on a tick: a container is rolled the first time a
// seat opens or claims from it, and a word goes out only when something changed.
import {
  answerRoomClaim,
  baseSignature,
  claimOf,
  judgeRoomClaim,
  pieceCount,
  roomBaseLevel,
  roomContainerName,
  roomEmptied,
  roomState,
  roomWord,
  sameRoomTerms,
  seededRolls,
  ROOM_ANSWERS_KEPT,
} from '../../src/systems/roomLoot.js';
import { lootPileMarkers, lootPlace, rollContainerBase } from '../../src/scenes/roomBaseRoll.js';
import { rollRoomBonus } from '../../src/scenes/hostCombat.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { isDeepPileKey } from '../../src/systems/rest/restItems.js';
import { neverPeerHanded } from '../../src/systems/peerWord.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { foeFighters } from '../../src/systems/party/partyScale.js';
import { markDungeonChampions } from '../../src/systems/champions.js';
import { pickDungeonElites, eliteEligible } from '../../src/systems/eliteFoes.js';
import { withRollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { grantUid } from '../../src/systems/loot/grantUid.js';
import { CORPSE_ACTIVATION_DISTANCE, TREASURE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { dungeonRespawnDue } from '../../src/systems/dungeon/dungeonRespawn.js';
import { GS_LOOT_WORDS_MAX } from '../../src/net/gsWire.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { asOnlinePage, lootReady } from './lootRolls.js';
import { stockSheet } from './character.js';

/** How far past the activation distance a claim may stand: the shadow trails the client by an input batch or two. */
export const LOOT_REACH_SLACK_M = 1.5;
/** How far above or below a container a claimer may stand. */
export const LOOT_UP_M = 3;
/** The height over a container's feet that its line of sight is drawn to. */
const LOOT_SIGHT_M = 0.5;
/** Why a claim was refused, as the leave line counts them. */
export const LOOT_REFUSALS = Object.freeze(['unborn', 'stale', 'skew', 'name', 'dead', 'far', 'wall', 'put', 'bonus']);

/** The fighters a body's sigils are rolled for, as the room's terms carry them. */
const fightCount = (count) => Math.max(1, Math.min(8, Math.trunc(count) || 1));

export class RoomLoot {
  /**
   * @param {{ foes: any, onGrant?: ((grant: any) => void) | null, log?: (line: string) => void, clock?: () => number }} deps
   *   `foes` the room's foes (foes.js), `onGrant` told of each piece granted, `clock` the wall clock in ms.
   */
  constructor({ foes, onGrant = null, log = () => {}, clock = () => Date.now() }) {
    this.foes = foes;
    this.onGrant = onGrant;
    this.log = log;
    this.clock = clock;
    /** @type {import('../../src/scenes/roomBaseRoll.js').LootPlace | null} */
    this.place = null;
    /** canon -> the container: its holder and where it stands, its terms and state, its base once rolled, each seat's bonus. */
    this.boxes = new Map();
    /** Per layout record, the champion and elite marks the client's build gives it. */
    this.marks = new Map();
    /** The room's seats, as the room last stepped them. */
    this.players = new Map();
    /** The containers whose word changed since the last flush, with the verdicts the word carries. */
    this.pending = new Map();
    /** Per seat, the bonus lists it is owed. */
    this.bonusRows = new Map();
    /** Seats welcomed since the last flush, which are owed every container's word. */
    this.owed = new Set();
    /** How many bases and bonuses were rolled, and why claims were refused. */
    this.rolled = 0;
    this.refused = Object.fromEntries(LOOT_REFUSALS.map((why) => [why, 0]));
  }

  /** The layout stands: each record's marks, as the client's build gives them, and each pile's terms. */
  async laidOut(records) {
    await lootReady();
    const { location, dungeon } = this.foes.level;
    this.place = lootPlace({ location, superTier: location.superTier === true });
    const marked = records.map((record) => ({ ...record }));
    const id = this.foes.place.locationId;
    markDungeonChampions(marked, id);
    pickDungeonElites(marked, id, { elite: location.elite === true, count: null, classLevel: Infinity });
    records.forEach((record, i) => this.marks.set(record, { champion: marked[i].champion, eliteFoe: marked[i].eliteFoe }));
    lootPileMarkers(dungeon.blocks).forEach((pile, i) => this._mint(`loot:${i}`, { pile, pos: pile.pos }, 1));
  }

  /** A foe fell: its body's terms, minted on the wall clock at the room's level and the fight's count. */
  fell(foe, nowMs) {
    if (!this.place) return;
    const canon = foe.enc ? `enc:${foe.i}` : `corpse:${foe.i}`;
    this._mint(canon, { foe, pos: [...foe.ai.feet] }, fightCount(foeFighters(foe, nowMs)));
  }

  /** A body stood again: its container goes with it. */
  rose(canon) {
    this.boxes.delete(canon);
    this.pending.delete(canon);
  }

  /** New terms: the generation and the mint are the wall clock's, so no two lives of a container share a name. */
  _mint(canon, holder, fighters) {
    const wall = Math.trunc(this.clock());
    const terms = { g: wall, lv: this.level(), n: fighters, tm: wall };
    this.boxes.set(canon, { canon, holder, terms, state: roomState(terms), base: null, bonus: new Map(), takenAt: null, asked: new Set() });
    this.pending.set(canon, []);
  }

  /** The level the room's terms carry: the reference level over every seat in the room. */
  level() {
    const levels = [...this.players.values()].map((seat) => seat.level ?? 1);
    return levels.length ? roomBaseLevel(levels[0], levels.slice(1)) : roomBaseLevel(this.foes.playerLevel ?? 1);
  }

  /** The container's base, rolled once for its terms. */
  _base(box) {
    if (box.base) return box.base;
    const name = roomContainerName(this.foes.key, box.canon, box.terms.g);
    const foe = box.holder.foe;
    let holder = { pile: box.holder.pile };
    if (foe) {
      const marks = foe.enc ? {} : (this.marks.get(foe.src) ?? {});
      const src = { ...foe.src, ...marks };
      const eliteFoe = !!marks.eliteFoe && eliteEligible(foe.entity, { checkLevel: false });
      holder = { foe: { entity: foe.entity, mobileType: foe.t, src, eliteFoe } };
    }
    box.base = asOnlinePage(() => rollContainerBase(/** @type {any} */ (this.place), holder, name, box.terms));
    this.rolled++;
    return box.base;
  }

  /**
   * A seat's own bonus over a container's base. It uses the dice of the base's name and the seat's character, at
   * the seat's Luck, Renown and level. The places its character took before are the record's; the ones it takes
   * here are added.
   */
  _bonus(box, seat) {
    const who = seat.ci ?? seat.account;
    const had = box.bonus.get(who);
    if (had) return had;
    const base = this._base(box);
    const key = `${base.name}|${who}`;
    const foe = box.holder.foe;
    const pile = !!box.holder.pile;
    const roll = () =>
      rollRoomBonus({
        rolls: seededRolls(key),
        player: seat.sheet ?? stockSheet(),
        pile,
        deepPile: pile && isDeepPileKey(/** @type {any} */ (this.place).lootKey),
        rejects: base.rejects,
        basics: foe ? ENEMY_BASICS[foe.t] : null,
        mobileType: foe?.t ?? null,
        champion: base.champion ?? null,
        level: foe && !foe.entity.isClass ? foe.entity.level : base.terms.lv,
        lootCap: base.lootCap,
        baseItems: base.items,
        fighters: base.terms.n ?? 1,
      });
    const pieces = asOnlinePage(() => withRollerLevel(seat.level ?? 1, roll), seat.renown ?? null);
    const own = { pieces, spent: new Set(seat.lootSpent?.get(key) ?? []), sent: false };
    box.bonus.set(who, own);
    this.rolled++;
    return own;
  }

  /** Why a seat may not take from a container now, or null. It must stand, within reach, with a clear line to it. */
  refusal(seat, box) {
    const motor = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!motor) return 'dead';
    const at = box.holder.pos;
    const reach = box.holder.pile ? TREASURE_ACTIVATION_DISTANCE : CORPSE_ACTIVATION_DISTANCE;
    const ground = Math.hypot(at[0] - motor.pos[0], at[2] - motor.pos[2]);
    if (ground > reach + LOOT_REACH_SLACK_M || Math.abs(at[1] - motor.pos[1]) > LOOT_UP_M) return 'far';
    return this.foes._clear(motor.pos, [at[0], at[1] + LOOT_SIGHT_M, at[2]]) ? null : 'wall';
  }

  /**
   * A seat's claim frame (gsWire.js readGsClaim). Its takes are judged in the order they came, its puts are refused,
   * and its bonus claims are judged against its own bonus alone. A claim answered before is answered again from the
   * ledger, once. A frame with no claims is an open, which rolls the seat's bonus and sends it when the seat stands
   * at the container. Answers the verdicts.
   * @returns {[string, number][]}
   */
  claim(seat, read) {
    const box = this.boxes.get(read.k);
    if (!box) return this._refuse('unborn', seat, read.k, null) ?? [];
    const claims = [...read.q, ...read.a, ...read.bq];
    if (!claims.length) {
      const far = this.refusal(seat, box);
      if (far) return this._refuse(far, seat, box.canon, null) ?? [];
      this._bonus(box, seat);
      this._say(box, seat, []);
      return [];
    }
    /** @type {[string, number][]} */
    const verdicts = [];
    const fresh = [];
    for (const claim of claims) {
      if (!box.state.answers.has(claim.id)) fresh.push(claim);
      else if (!box.asked.has(claim.id)) {
        box.asked.add(claim.id);
        verdicts.push([claim.id, /** @type {number} */ (box.state.answers.get(claim.id))]);
      }
    }
    if (box.asked.size > ROOM_ANSWERS_KEPT * 4) box.asked.delete(/** @type {string} */ (box.asked.values().next().value));
    const base = fresh.length ? this._base(box) : box.base;
    const why = !fresh.length ? null : !sameRoomTerms(read, box.terms) ? 'stale' : read.h !== undefined && read.h !== base.h ? 'skew' : this.refusal(seat, box);
    for (const claim of fresh) {
      const refused = why ?? (seat.rid != null && !claimOf(claim.id, seat.rid) ? 'name' : 'it' in claim ? 'put' : null);
      if (refused) {
        answerRoomClaim(box.state, claim.id, 0);
        verdicts.push([claim.id, 0]);
        this._refuse(refused, seat, box.canon, claim);
      } else if ('bp' in claim) verdicts.push([claim.id, this._takeBonus(box, seat, claim)]);
      else verdicts.push([claim.id, this._take(box, base, seat, claim)]);
    }
    this._say(box, seat, verdicts);
    return verdicts;
  }

  /** A base place, judged by the room's rule. The server stores no piece, so a claim on a stored one is refused. */
  _take(box, base, seat, claim) {
    const piece = claim.p !== undefined ? base.items[claim.p] : null;
    const granted = piece ? judgeRoomClaim(box.state, base.items.length, base.full, claim, (item) => !neverPeerHanded(item)) : 0;
    if (!piece) answerRoomClaim(box.state, claim.id, 0);
    if (granted > 0) this._grant(box, seat, claim.p, false, piece, granted);
    return granted;
  }

  /** A place of the seat's own bonus: granted whole, once, when the claim names the bonus the server rolled. Another
   *  seat's claim reads its own bonus, never this one. */
  _takeBonus(box, seat, claim) {
    const own = this._bonus(box, seat);
    const piece = own.pieces[claim.bp];
    const other = claim.bh !== undefined && claim.bh !== baseSignature(own.pieces);
    if (!piece || own.spent.has(claim.bp) || other) {
      answerRoomClaim(box.state, claim.id, 0);
      this._refuse('bonus', seat, box.canon, claim);
      return 0;
    }
    const granted = Math.min(claim.n, pieceCount(piece));
    own.spent.add(claim.bp);
    answerRoomClaim(box.state, claim.id, granted);
    this._grant(box, seat, claim.bp, true, piece, granted);
    return granted;
  }

  /** A granted take goes to the grant feed, at once: the piece as the claimer receives it, stamped with the grant's
   *  id. The record is a copy that nothing here holds, so the feed may keep it as it is. */
  _grant(box, seat, place, bonus, piece, granted) {
    box.takenAt = Math.trunc(this.clock());
    if (!this.onGrant) return;
    const ci = seat.ci ?? null;
    const room = this.foes.key;
    const uid = grantUid({ room, canon: box.canon, g: box.terms.g, bonus, p: place, ci });
    const gold = isGoldPieces(piece) ? granted : 0;
    const item = gold ? null : globalThis.structuredClone({ ...piece, ...(Number.isInteger(piece.stackCount) ? { stackCount: granted } : {}), uid });
    const worth = gold || pieceWealth(item);
    this.onGrant({ uid, account: seat.account, ci, room, canon: box.canon, g: box.terms.g, p: place, bonus, item, gold, worth, at: box.takenAt });
  }

  _refuse(why, seat, canon, claim) {
    this.refused[why]++;
    this.log(`loot: ${seat.name ?? '?'} in ${this.foes.key} refused ${claim?.id ?? 'a claim'} on ${canon}: ${why}`);
    return null;
  }

  /** Verdicts go into the container's next word to every seat. The claimer's own bonus goes to it alone. */
  _say(box, seat, verdicts) {
    if (verdicts.length) this.pending.set(box.canon, [...(this.pending.get(box.canon) ?? []), ...verdicts]);
    const own = box.bonus.get(seat.ci ?? seat.account);
    if (!own || own.sent) return;
    own.sent = true;
    const rows = this.bonusRows.get(seat) ?? [];
    rows.push([box.canon, box.terms.g, own.pieces]);
    this.bonusRows.set(seat, rows);
  }

  /** The room's word about a container, as its host says it. The server stores no piece, so none is said. */
  word(box, verdicts = []) {
    return roomWord(box.canon, box.state, box.base?.h, { s: [], si: [] }, null, verdicts.slice(-ROOM_ANSWERS_KEPT));
  }

  /** A seat was welcomed: it is owed every container's word at the next flush. */
  welcome(seat) {
    this.owed.add(seat);
  }

  /**
   * Once a tick. The words that changed go to every welcomed seat, and each seat's bonus goes to it alone. A seat
   * that joined gets every container's word. With nothing waiting, this is three size checks. Answers frames sent.
   * @param {Map<string, any>} players
   */
  flush(players) {
    this.players = players;
    if (!this.pending.size && !this.owed.size && !this.bonusRows.size) return 0;
    const words = [];
    for (const [canon, verdicts] of this.pending) if (this.boxes.has(canon)) words.push(this.word(this.boxes.get(canon), verdicts));
    this.pending.clear();
    // A seat that left before it stood is owed nothing.
    for (const seat of this.owed) if (players.get(seat.account) !== seat) this.owed.delete(seat);
    /** @type {any[] | null} */
    let whole = null;
    let sent = 0;
    for (const seat of players.values()) {
      if (!seat.shadow) continue;
      const list = this.owed.delete(seat) ? (whole ??= [...this.boxes.values()].map((box) => this.word(box))) : words;
      const rows = this.bonusRows.get(seat) ?? [];
      this.bonusRows.delete(seat);
      for (let at = 0; at < Math.max(list.length, rows.length); at += GS_LOOT_WORDS_MAX) {
        const bonus = rows.slice(at, at + GS_LOOT_WORDS_MAX);
        seat.send({ t: 'loot', l: list.slice(at, at + GS_LOOT_WORDS_MAX), ...(bonus.length ? { b: bonus } : {}) });
        sent++;
      }
    }
    this.bonusRows.clear();
    return sent;
  }

  /** Once a respawn sweep: a pile emptied longer ago than the dungeon's respawn time is minted again, and the body of
   *  an encounter the room let go goes with it. */
  sweep() {
    const wall = Math.trunc(this.clock());
    for (const box of this.boxes.values()) {
      if (box.holder.foe?.enc && this.foes.rest.get(box.holder.foe.i) !== box.holder.foe) this.rose(box.canon);
      if (!box.holder.pile || !box.base || box.takenAt === null || !roomEmptied(box.state, box.base.items.length)) continue;
      if (dungeonRespawnDue(box.takenAt, wall, this.foes.respawnMs)) this._mint(box.canon, box.holder, 1);
    }
  }

  /** The room's loot, for a seat's leave line. */
  summary() {
    const refused = LOOT_REFUSALS.filter((why) => this.refused[why]).map((why) => `${this.refused[why]} ${why}`);
    return `${this.rolled} loot rolls${refused.length ? `, claims refused: ${refused.join(', ')}` : ''}`;
  }
}
