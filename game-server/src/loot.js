// A dungeon's loot on the game server that runs its foes. The server mints each container's terms: a body's when it
// dies, a pile's when the layout stands. It judges every take: a client sends its claims up the server's socket, and
// the server rolls the container's base once, on the dice and terms every client uses (scenes/roomBaseRoll.js). It
// judges each claim by the room's own rule (systems/roomLoot.js judgeRoomClaim) and answers with the room's word,
// which each client lands as the host's word. The list a client shows is the server's own: a seat hears of a
// container with its base and its own bonus, a few rolls a flush, and no client's roll of it is asked.
import {
  answerRoomClaim,
  baseSignature,
  judgeRoomClaim,
  pieceCount,
  roomBaseLevel,
  packLootRoll,
  roomContainerName,
  roomEmptied,
  roomState,
  roomWord,
  sameRoomTerms,
  seededRolls,
  ROOM_ANSWERS_KEPT,
  ROOM_LEVEL_MAX,
} from '../../src/systems/roomLoot.js';
import { lootPileMarkers, lootPlace, rollContainerBase } from '../../src/scenes/roomBaseRoll.js';
import { hallTier } from './tierFoes.js';
import { rollRoomBonus } from '../../src/scenes/hostCombat.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { isDeepPileKey } from '../../src/systems/rest/restItems.js';
import { neverPeerHanded } from '../../src/systems/peerWord.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { isPotion } from '../../src/systems/item/itemKinds.js';
import { foeFighters } from '../../src/systems/party/partyScale.js';
import { markDungeonChampions } from '../../src/systems/champions.js';
import { pickDungeonElites } from '../../src/systems/eliteFoes.js';
import { isArenaUndercroft } from '../../src/world/arena/arenaCity.js';
import { withRollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { entitySupport } from '../../src/systems/entityMods.js';
import { unknownGemsFound } from '../../src/net/specialGemSwitch.js';
import { grantUid } from '../../src/systems/loot/grantUid.js';
import { lifeAddsOf } from '../../src/systems/loot/lifeAdds.js';
import { bodyCarriesLoot } from '../../src/systems/foeLootCap.js';
import { apartOnGround } from '../../src/systems/loot/foeReach.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { CORPSE_ACTIVATION_DISTANCE, TREASURE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { dungeonRespawnDue } from '../../src/systems/dungeon/dungeonRespawn.js';
import { GS_LOOT_BASES_A_FRAME, GS_LOOT_WORDS_MAX } from '../../src/net/gsWire.js';
import { LOOT_LIST_MAX } from '../../src/systems/loot/loot.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { asOnlinePage, lootReady } from './lootRolls.js';
import { containerGround, lootTablesAt } from './lootGround.js';
import { inAbyss } from './abyssLoot.js';
import { stockSheet } from './character.js';
import { isRealRound } from './shots.js';
import { castsOnUse } from './itemSpells.js';
import { CHEST_M, bodySees, marksAcross } from './sight.js';
import { LED_NUMBERS } from '../../src/systems/ledDoor.js';
import { count, tell as tellStaff, tellError, tookLoot } from './measure.js';
import { noteLooted } from './balanceLog.js';
import { gemWorn } from './seatGems.js';
import { LootCarry } from './lootCarry.js';
import { LOOT_CARRY_WHY } from '../../src/systems/loot/lootCarry.js';

/** How far past the activation distance a claim may stand: the shadow trails the client by an input batch or two. */
export const LOOT_REACH_SLACK_M = 1.5;
/** How far above or below a container a claimer may stand. */
export const LOOT_UP_M = 3;
/** The height over a container's feet that its line of sight is drawn to. */
const LOOT_SIGHT_M = 0.5;
/** The height over a claimer's feet that its line of sight starts from: its chest, as a foe's blow reads it. */
const LOOT_EYE_M = CHEST_M;
/** The other marks of a container: a point this far under its sight point, and points this far to each side of
 *  both, a pile's width and a body's. A page takes what its eyes see any part of, so a container over a kerb or
 *  past a post is seen by one of the lines to them (sight.js). */
const LOOT_LOW_UNDER_M = 0.35;
const LOOT_SIDES_M = Object.freeze([0.3, 0.5]);
/** How far over a random pile's marker the ray that finds its floor starts, as the page's does. */
const LOOT_MARKER_UP_M = 0.2;
/** A wall this close to the end of the line stands behind the container, not between. */
const LOOT_SIGHT_SLACK_M = 0.05;
/** Claim frames a seat may send a second, and the most it may bank: a Take all over a few containers fits. */
export const LOOT_CLAIMS_HZ = 10;
export const LOOT_CLAIMS_BURST = 40;
/** The bases and bonuses one flush rolls to tell seats of containers: a pile's base is under a tenth of a millisecond.
 *  The rest wait a tick, so a crowd that joins at once stalls no room. */
export const LOOT_INTRO_ROLLS = 64;
/** The answers a container keeps for each seat, and the seats it keeps them for. */
export const LOOT_LEDGER_KEPT = ROOM_ANSWERS_KEPT * 4;
export const LOOT_LEDGER_SEATS = 32;
/** Why a claim was refused, as the leave line counts them. */
export const LOOT_REFUSALS = Object.freeze(['unborn', 'rate', 'stale', 'skew', 'dead', 'placed', 'far', 'wall', 'put', 'bonus', 'unread', LOOT_CARRY_WHY]);
/** The refusals an honest page meets in the ordinary way: the staff's measure counts them and tells no event of one. */
const LOOT_ROUTINE = Object.freeze(['rate', 'stale', 'skew', 'unread', LOOT_CARRY_WHY]);
/** The refusals that turn on where the claimer stands: the log says where the server holds it and the container. */
const LOOT_PLACE_REFUSALS = Object.freeze(['placed', 'far', 'wall']);
/** A word, a flush or a sweep's roll that throws is logged at most once this often, with the count since the last line. */
export const LOOT_FAULT_LOG_MS = 10_000;
/** How long the body of an encounter the room let go for its count keeps its container: its page may show the
 *  body that long, and what it shows is there to take. */
export const LOOT_SHED_KEPT_MS = 10 * 60_000;

/** The fighters a body's sigils are rolled for, as the room's terms carry them. */
const fightCount = (count) => Math.max(1, Math.min(8, Math.trunc(count) || 1));
/** The container of a foe's body: an encounter's by its number, a layout foe's by its own. */
const bodyCanon = (foe) => (foe.enc ? `enc:${foe.i}` : `corpse:${foe.i}`);
/** Whether a led foe is a watchman: his page asked for him in the watch's own numbers (systems/ledDoor.js). */
export const isWatchman = (foe) => foe.led === true && foe.askN > LED_NUMBERS;
/** Whether a container is a seat's to hear of and take from: every seat's, or its one account's (`only`). */
const boxIsFor = (box, seat) => box.only == null || box.only === (seat.account ?? seat);
/** Whose a ledger's answers are: the seat's account and its realm character. A claim's id names nobody here. */
const ledgerWho = (seat) => `${seat.account}|${seat.ci ?? ''}`;
/** A container with nothing rolled and nothing taken. `stock` is each stored piece's count at the body's birth, and
 *  `carriedOff` whether its body went on to another room, so nothing more is taken here (carryOut). */
const newBox = (canon, holder, terms) => ({ canon, holder, terms, state: roomState(terms), base: null, bonus: new Map(), kept: null, takenAt: null, ledger: new Map(), alive: null, stock: new Map(), finds: new Map(), only: null, bare: false, carriedOff: false });
/** Stored pieces into a container's state, each named by its place among them, as a host's birth names them. */
const store = (box, pieces, ids = pieces.map((_, i) => `s:${i}`)) => {
  box.state.stored = pieces;
  box.state.ids = ids;
  for (const [i, id] of ids.entries()) box.stock.set(id, pieceCount(pieces[i]));
};
/** One `loot` frame. */
const lootFrame = (l, b, u, s = [], n = []) => ({ t: 'loot', l, ...(b.length ? { b } : {}), ...(u.length ? { u } : {}), ...(s.length ? { s } : {}), ...(n.length ? { n } : {}) });
/** Appends `item` to a seat's list in `map`. */
const tell = (map, seat, item) => {
  const list = map.get(seat);
  if (list) list.push(item);
  else map.set(seat, [item]);
};

/**
 * A seat's loot from its token and its read (character.js createSeatSource). Its character is the token's realm
 * character, whether a record came or not. The places its bonus spent are its record's, so its bonus waits until the
 * read has answered: a read handed in late (`read.late`) answers when it comes, and a refused one never does. With no
 * account service (`asked` false) there is no record to wait for.
 * @param {any} seat @param {{ who: any, read: any, asked: boolean }} deps
 */
export function standLootSeat(seat, { who, read, asked }) {
  seat.ci = who?.rc === 1 && typeof who.ci === 'string' && REALM_CHARACTER_RE.test(who.ci) ? who.ci : null;
  seat.renown = Number.isInteger(who?.lv) ? who.lv : null;
  seat.lootSpent = read?.record?.lootSpent ?? null;
  seat.lootRead = !asked || (!!read && !read.refused && !read.late);
  /** Whether the welcome tells the client it rolls this seat a bonus: a character whose read answered or may yet. */
  seat.lootServed = !!seat.ci && (seat.lootRead || !!read?.late);
  read?.late?.then((answer) => {
    if (!answer || answer.refused || seat.left) return;
    seat.lootSpent = answer.record?.lootSpent ?? null;
    if (Number.isInteger(answer.record?.level)) seat.level = answer.record.level;
    seat.lootRead = true;
  });
}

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
    /** canon -> the container: its holder and where it stands, its terms and state, its base once rolled, each character's bonus, each seat's answers. */
    this.boxes = new Map();
    /** Per layout record, the champion and elite marks the server picked for the room. */
    this.marks = new Map();
    /** The room's seats, as the room last stepped them. */
    this.players = new Map();
    /** The containers whose word changed since the last flush. */
    this.pending = new Set();
    /** Per seat: the verdicts on its own claims, by container; the ids of the pieces granted it; the bonus lists it is owed. */
    this.told = new Map();
    this.uids = new Map();
    /** Per seat, why each of its claims was refused since the last flush: `[claim, why]`, which its page says. */
    this.whys = new Map();
    this.bonusRows = new Map();
    /** Seats welcomed since the last flush, which are owed every container's word. */
    this.owed = new Set();
    /** Per seat whose read has not answered, the containers it was told of, whose bonus it gets once it has. */
    this.waiting = new Map();
    /** Per seat, the containers it has not been told the list of, each with the verdicts that wait for it. */
    this.intro = new Map();
    /** Per seat, its bank of claim frames. */
    this.banks = new WeakMap();
    /** How many bases and bonuses were rolled, and why claims were refused: the room's, and each seat's. */
    this.rolled = 0;
    this.refused = Object.fromEntries(LOOT_REFUSALS.map((why) => [why, 0]));
    this.seatRefused = new WeakMap();
    /** What each seat was granted since its record was read, and the reads a take refused for its weight asks. */
    this.carry = new LootCarry();
    /** Throws in a word, a flush or a sweep's roll: when the log last heard, and how many since. */
    this.faultAt = -Infinity;
    this.faults = 0;
  }

  /** The room's champion and elite marks over the layout's records, picked once on the server for every client. */
  mark(records, far = null) {
    const { location } = this.foes.level;
    const marked = records.map((record) => ({ ...record }));
    const id = this.foes.rosterSeed;
    // no champion among the arena's undercroft's foes, as its page marks none there
    if (!isArenaUndercroft(location)) markDungeonChampions(marked, id, far?.championPerMille);
    pickDungeonElites(marked, id, { elite: location.elite === true, count: null, classLevel: Infinity, extra: far?.elites });
    records.forEach((record, i) => {
      const { champion, eliteFoe, eliteSeed } = marked[i];
      this.marks.set(record, { champion, eliteFoe, eliteSeed });
    });
  }

  /** Whether a layout record stands as an elite or a champion. @param {any} record */
  isMarked(record) {
    const marks = this.marks.get(record);
    return !!marks?.eliteFoe || Number.isInteger(marks?.champion);
  }

  /** Stands a companion of a grown pack among the marks, with none of its own. @param {any} record */
  standCompanion(record) {
    this.marks.set(record, {});
  }

  /** Marks one of the layout's own foes a champion after the room's pick: a large pack's leader.
   *  @param {any} record @param {number} champion its trait's index */
  markChampion(record, champion) {
    Object.assign(this.marks.get(record), { champion });
  }

  /** A layout record with the room's marks on it, for its foe to wear (systems/dungeon/foeMarks.js), or null. */
  wornBy(record) {
    const marks = this.marks.get(record);
    return marks ? { ...record, ...marks } : null;
  }

  /**
   * A layout foe's marks as its entity wears them: its champion's trait index or null, and whether it stands as an
   * elite. A mark its kind refuses (the watch's, a champion under its level) is none.
   */
  markOf(foe) {
    const marks = foe.enc ? null : this.marks.get(foe.src);
    const elite = !!marks?.eliteFoe && foe.entity.eliteFoe === true;
    return { champion: Number.isInteger(marks?.champion) && foe.entity.champion != null ? marks.champion : null, elite };
  }

  /** The layout stands: each pile's terms. */
  async laidOut() {
    await lootReady();
    const { location, dungeon } = this.foes.level;
    // a Cyrodiil hall's piles and bodies roll at its tier's share, as its page's place does
    const tier = hallTier(this.foes.level);
    this.place = lootPlace({ location, superTier: location.superTier === true, wild: tier !== null, ring: tier?.ring ?? 0, farGrade: this.foes.farGrade ?? 0 });
    lootPileMarkers(dungeon.blocks).forEach((pile, i) => this._mint(`loot:${i}`, { pile, pos: this._pileFeet(pile) }, 1));
  }

  /** Where a pile stands, as every page stands it: a random pile on the floor under its marker, which hangs over
   *  it, and a fixed pile at its marker. Reach and sight are measured to here. */
  _pileFeet(pile) {
    if (pile.isFixed) return pile.pos;
    return floorLanding(this.foes.level.collider, [pile.pos[0], pile.pos[1] + LOOT_MARKER_UP_M, pile.pos[2]]) ?? pile.pos;
  }

  /**
   * A foe fell: its body's terms, minted on the wall clock at the room's level and the fight's count. What reached it
   * alive is read when its word is first said, so the arrow that killed it, lodged after the blow, is in its list.
   */
  fell(foe, nowMs) {
    if (!this.place) return;
    const canon = bodyCanon(foe);
    this._mint(canon, { foe, pos: this._bodyPlace(foe.ai.feet) }, fightCount(foeFighters(foe, nowMs)));
    this.boxes.get(canon).alive = foe;
    // each seat's Magic Find is what it wears now, whenever it opens the body
    this.boxes.get(canon).finds = new Map([...this.players.values()].map((seat) => [seat.ci, entitySupport(seat.sheet, 'magicFind')]));
    // A watchman's body is his asker's alone, as his page's is, and carries his kit only for an asker who felled
    // him: a body another hand felled, or none, carries nothing.
    if (isWatchman(foe)) Object.assign(this.boxes.get(canon), { only: foe.asker, bare: (foe.killedBy?.account ?? foe.killedBy ?? null) !== foe.asker });
    // A Troll's body that may yet get up is never searched (killPay.js): it carries nothing, burnt or not.
    if (foe.down) this.boxes.get(canon).bare = true;
    // A kill no player's work is proved for, past its character's allowance, pays nothing (unprovedKills.js).
    if (foe.unpaid) this.boxes.get(canon).bare = true;
    // A plain foe of a grown pack leaves its loot as often as the pack's share of the rewards says.
    const name = roomContainerName(this.foes.key, canon, this.boxes.get(canon).terms.g);
    if (!bodyCarriesLoot(foe.entity, packLootRoll(name))) this.boxes.get(canon).bare = true;
    // A quest's foe is its quest's: its body is its asker's alone, as its page keeps it.
    if (foe.quest === true) this.boxes.get(canon).only = foe.asker;
  }

  /**
   * A led foe's body laid again where its feet are now, which its page named once it laid the corpse (ledFoes.js
   * ledBodyLaid). Reach and sight are measured to there from then on. Answers whether the room holds its body.
   * @param {any} foe
   */
  laid(foe) {
    const box = this.boxes.get(bodyCanon(foe));
    if (box?.holder.foe !== foe) return false;
    box.holder.pos = this._bodyPlace(foe.ai.feet);
    return true;
  }

  /**
   * Where a body whose foe's feet are at `feet` lies: where the client lays its corpse, on the floor below
   * (dungeonContext.js spawnCorpseNow), so a flyer killed in the air is looted from the ground under it. A room with
   * no floor (a cell of the open world) lays it at the feet its page led the foe to.
   * @param {ArrayLike<number>} feet
   */
  _bodyPlace(feet) {
    const [x, y, z] = feet;
    return floorLanding(this.foes.level.collider, [x, y + 0.1, z]) ?? [x, y, z];
  }

  /** A body's stored pieces: what reached its foe alive (lifeAdds.js), the rule a client host's birth says them by. */
  _settle(box) {
    if (!box.alive) return;
    store(box, lifeAddsOf(box.alive));
    box.alive = null;
  }

  /**
   * A body's box as plain data, to lie again in the next room its seat stands in (ledCarry.js): its terms, its list
   * as rolled, what is taken of it, what reached the foe alive, each character's bonus and whose it is. The list
   * is rolled here where no seat was told it yet, so the body holds the same list wherever it lies. The box left here
   * gives nothing more from now on, or the same piece would be taken in both rooms. Null for none.
   */
  carryOut(canon) {
    const box = this.boxes.get(canon);
    if (!box) return null;
    box.carriedOff = true;
    const copy = (/** @type {any} */ v) => globalThis.structuredClone(v);
    let base = null;
    try {
      this._settle(box);
      const b = this._base(box);
      base = { name: b.name, terms: { ...b.terms }, items: copy(b.items), full: [...b.full], rejects: copy(b.rejects ?? []), lootCap: b.lootCap ?? null, champion: b.champion ?? null, h: b.h };
    } catch (e) {
      this._fault(`the carry of ${canon}`, e);
    }
    const { taken, counts, stored, ids } = box.state;
    const bonus = [...box.bonus].map(([who, own]) => [who, { pieces: copy(own.pieces), h: own.h, spent: [...own.spent], left: [...own.left] }]);
    return { terms: { ...box.terms }, pos: [...box.holder.pos], base, taken: [...taken], counts: [...counts], stored: copy(stored), ids: [...ids], stock: ids.map((id) => box.stock.get(id) ?? 1), takenAt: box.takenAt, bonus, only: box.only, bare: box.bare, finds: [...box.finds] };
  }

  /** A carried body's box lies again here, as `canon`, on its foe stood dead again (`foe`). */
  carryIn(canon, foe, d) {
    const box = newBox(canon, { foe, pos: [...d.pos] }, { ...d.terms });
    for (const place of d.taken ?? []) box.state.taken.add(place);
    for (const [place, n] of d.counts ?? []) box.state.counts.set(place, n);
    store(box, (d.stored ?? []).map((/** @type {any} */ it) => ({ ...it })), [...(d.ids ?? [])]);
    (d.ids ?? []).forEach((/** @type {string} */ id, /** @type {number} */ i) => box.stock.set(id, d.stock?.[i] ?? box.stock.get(id)));
    box.takenAt = d.takenAt ?? null;
    if (d.base) box.base = d.base;
    for (const [who, own] of d.bonus ?? []) box.bonus.set(who, { pieces: own.pieces, h: own.h, spent: new Set(own.spent), left: new Map(own.left), sentTo: new WeakSet() });
    box.only = d.only ?? null;
    box.finds = new Map(d.finds ?? []);
    box.bare = d.bare === true;
    this.boxes.set(canon, box);
    this.pending.add(canon);
    return box;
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
    this.boxes.set(canon, newBox(canon, holder, terms));
    this.pending.add(canon);
  }

  /**
   * The level the room's terms carry: the reference level over every seat in the room. A player's own copy of a dungeon
   * pays no more than the level its foes stand at, so weak foes stood for a new character pay a strong friend as weak ones.
   */
  level() {
    const stood = this.foes.playerLevel ?? 1;
    const levels = [...this.players.values()].map((seat) => seat.level ?? 1);
    const level = levels.length ? roomBaseLevel(levels[0], levels.slice(1)) : roomBaseLevel(stood);
    return this.foes.group?.place ? Math.min(level, roomBaseLevel(stood)) : level;
  }

  /** The container's base, rolled once for its terms. A body's marks are the room's, which every client takes. */
  _base(box) {
    if (box.base) return box.base;
    const name = roomContainerName(this.foes.key, box.canon, box.terms.g);
    const foe = box.holder.foe;
    let holder = { pile: box.holder.pile };
    if (foe) {
      const mark = foe.enc ? (foe.marks ?? null) : this.markOf(foe);
      const marked = mark ? { ...foe.src, champion: mark.champion ?? undefined, eliteFoe: mark.elite } : foe.src;
      // a foe of a tiered ground rolls at its tier's share, and a Greater Giant takes its two drops (roomBaseRoll.js)
      const tier = foe.rec?.street?.tier;
      const src = tier ? { ...marked, tierRing: tier.ring, greaterGiant: Number.isInteger(tier.giant) } : marked;
      holder = { foe: { entity: foe.entity, mobileType: foe.t, src, eliteFoe: !!mark?.elite } };
    }
    // its herbs are the ground's it lies on, by the tables in force (lootGround.js)
    // and its elites and champions may hold an Unknown Gem, while an Admin's switch lets them be found
    const place = { ...this.place, ground: containerGround(this.foes.level, box.holder.pos ?? null), tablesAt: lootTablesAt, unknownGems: unknownGemsFound() };
    // an Ocean Hole's abyss's lists take its upgrade, as its page's do
    box.base = asOnlinePage(() => inAbyss(!!this.foes.level?.abyss, () => rollContainerBase(/** @type {any} */ (place), holder, name, box.terms)));
    this.rolled++;
    // a bare body's list is rolled as any other's, and every place of it is gone
    if (box.bare) box.base.items.forEach((_, p) => box.state.taken.add(p));
    return box.base;
  }

  /**
   * A seat's own bonus over a container's base, or null for a seat with no realm character. It uses the dice of the
   * base's name and the character, at the seat's Luck, Renown and level. The places the character's record spent are
   * spent, and so are the ones taken here.
   */
  _bonus(box, seat) {
    const who = seat.ci;
    if (!who) return null;
    if (box.bare) return null;
    const base = this._base(box);
    const key = `${base.name}|${who}`;
    let own = box.bonus.get(who);
    if (!own) {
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
          magicFind: box.finds.get(who) ?? 0,
        });
      const level = Math.max(1, Math.min(ROOM_LEVEL_MAX, Math.trunc(Number(seat.level)) || 1));
      const pieces = asOnlinePage(() => withRollerLevel(level, roll), seat.renown ?? null);
      const kept = box.kept?.get(who);
      own = { pieces, h: baseSignature(pieces), spent: new Set(kept?.spent ?? []), left: new Map(kept?.left ?? []), sentTo: new WeakSet() };
      box.bonus.set(who, own);
      this.rolled++;
    }
    for (const place of seat.lootSpent?.get(key) ?? []) own.spent.add(place);
    return own;
  }

  /**
   * Why a seat may not take from a container now, or null. It must stand where the server trusts it stands (not just
   * jumped there: shadow.js SETTLE_MS), within reach, with a clear line to it, and be in the fight (seatVitals.js).
   */
  refusal(seat, box) {
    const motor = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!motor || this.foes.vitals?.refuses(seat, 'take')) return 'dead';
    if (seat.shadow.unsettled) return 'placed';
    const at = box.holder.pos;
    const reach = box.holder.pile ? TREASURE_ACTIVATION_DISTANCE : CORPSE_ACTIVATION_DISTANCE;
    const ground = Math.hypot(at[0] - motor.pos[0], at[2] - motor.pos[2]);
    if (ground > reach + LOOT_REACH_SLACK_M || Math.abs(at[1] - motor.pos[1]) > LOOT_UP_M) return 'far';
    const eye = [motor.pos[0], motor.pos[1] + LOOT_EYE_M, motor.pos[2]];
    return this._sight(eye, [at[0], at[1] + LOOT_SIGHT_M, at[2]]) ? null : 'wall';
  }

  /** Whether the claimer, its chest at `from`, sees the container: no wall on a line from its chest or its eyes
   *  to one of the container's marks (sight.js bodySees). The marks are its sight point and a point under it,
   *  each with points to each side across the line. A wall between the two stands on every line. */
  _sight(from, to) {
    const feet = [from[0], from[1] - LOOT_EYE_M, from[2]];
    const low = [to[0], to[1] - LOOT_LOW_UNDER_M, to[2]];
    const marks = [to, low].flatMap((at) => [at, ...LOOT_SIDES_M.flatMap((side) => marksAcross(feet, at, side).slice(1))]);
    return bodySees((p, q) => this._clear(p, q), feet, marks);
  }

  /** Whether no wall stands on the line from `from` to `to`, the line aimed from its own start. */
  _clear(from, to) {
    const d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    const len = Math.hypot(d[0], d[1], d[2]);
    if (len < 1e-6) return true;
    return !(this.foes.level.collider.raycast(from, [d[0] / len, d[1] / len, d[2] / len], len) < len - LOOT_SIGHT_SLACK_M);
  }

  /** Whether a seat's bank holds a claim frame, refilled at LOOT_CLAIMS_HZ. */
  _admit(seat) {
    const now = this.clock();
    let bank = this.banks.get(seat);
    if (!bank) this.banks.set(seat, (bank = { n: LOOT_CLAIMS_BURST, at: now }));
    bank.n = Math.min(LOOT_CLAIMS_BURST, bank.n + (Math.max(0, now - bank.at) / 1000) * LOOT_CLAIMS_HZ);
    bank.at = now;
    if (bank.n < 1) return false;
    bank.n -= 1;
    return true;
  }

  /** A seat's answers on a container, the most recently used seat's kept last. */
  _ledger(box, seat) {
    const who = ledgerWho(seat);
    const ledger = box.ledger.get(who) ?? new Map();
    box.ledger.delete(who);
    box.ledger.set(who, ledger);
    if (box.ledger.size > LOOT_LEDGER_SEATS) box.ledger.delete(box.ledger.keys().next().value);
    return ledger;
  }

  /**
   * A seat's claim frame (gsWire.js readGsClaim). Its takes are judged in the order they came, its puts are refused,
   * and its bonus claims are judged against its own bonus alone. Every claim is keyed by the seat's account and
   * character, so one seat's ids never reach another's answers. A claim answered before is answered again from the
   * ledger, once. A frame with no claims is an open, which rolls the seat's bonus and sends it when the seat stands
   * at the container. A body carried off answers what it was asked before, and holds nothing new. Answers the verdicts.
   * @returns {[string, number][]}
   */
  claim(seat, read) {
    if (!this._admit(seat)) return this._refuse('rate', seat, read.k, null) ?? [];
    const box = this.boxes.get(read.k);
    if (!box || !boxIsFor(box, seat)) return this._unborn(seat, read);
    this._settle(box);
    const claims = [...read.q, ...read.a, ...read.bq];
    if (!claims.length) return box.carriedOff ? this._unborn(seat, read) : (this._open(box, seat) ?? []);
    const who = ledgerWho(seat);
    const ledger = this._ledger(box, seat);
    /** @type {[string, number][]} */
    const verdicts = [];
    const fresh = [];
    const seen = new Set();
    for (const claim of claims) {
      if (seen.has(claim.id)) continue;
      seen.add(claim.id);
      const id = `${who}|${claim.id}`;
      const had = ledger.get(claim.id) ?? (box.state.answers.has(id) ? { g: box.state.answers.get(id), asked: false } : null);
      if (!had) fresh.push({ ...claim, id });
      else if (!had.asked) {
        had.asked = true;
        ledger.set(claim.id, had);
        verdicts.push([claim.id, had.g]);
      }
    }
    const base = fresh.length ? this._base(box) : box.base;
    const why = !fresh.length ? null : box.carriedOff ? 'unborn' : !sameRoomTerms(read, box.terms) ? 'stale' : read.h !== undefined && read.h !== base.h ? 'skew' : this.refusal(seat, box);
    for (const keyed of fresh) {
      const own = keyed.id.slice(who.length + 1);
      const drawn = (why === 'far' || why === 'wall') && this._drawsCoin(seat, box, this._pieceOf(box, base, seat, keyed));
      const refused = (drawn ? null : why) ?? ('it' in keyed ? 'put' : null);
      let g = 0;
      if (refused) {
        answerRoomClaim(box.state, keyed.id, 0);
        this._refuse(refused, seat, box.canon, own);
      } else if ('bp' in keyed) g = this._takeBonus(box, seat, keyed, own);
      else g = this._take(box, base, seat, keyed, own);
      ledger.set(own, { g, asked: false });
      while (ledger.size > LOOT_LEDGER_KEPT) ledger.delete(ledger.keys().next().value);
      verdicts.push([own, g]);
    }
    if (fresh.length) this.pending.add(box.canon);
    for (const verdict of verdicts) tell(this.told, seat, [box.canon, verdict]);
    return verdicts;
  }

  /** The piece a claim names: a place of the seat's own bonus, a stored piece by its id, or a place of the base. */
  _pieceOf(box, base, seat, keyed) {
    if ('bp' in keyed) return box.bonus.get(seat.ci)?.pieces[keyed.bp] ?? null;
    if (keyed.sp !== undefined) return box.state.stored[box.state.ids.indexOf(keyed.sp)] ?? null;
    return keyed.p !== undefined ? (base.items[keyed.p] ?? null) : null;
  }

  /** Whether the gem of Coin Draw brings a piece past the seat's own reach: the gold of an enemy it killed, near enough. */
  _drawsCoin(seat, box, piece) {
    const foe = box.holder.foe;
    if (!foe || foe.killedBy !== seat || !piece || !isGoldPieces(piece) || !gemWorn(seat, 'coinDraw')) return false;
    return apartOnGround(box.holder.pos, seat.shadow.motor.pos) <= GEM_EFFECTS.coinDraw.range + LOOT_REACH_SLACK_M;
  }

  /** A frame on a container the room does not hold, or holds for another: each of its claims is told why at the
   *  next flush, so its page settles the take at once and never says it again. An open is owed no answer. */
  _unborn(seat, read) {
    this._refuse('unborn', seat, read.k, null);
    for (const id of new Set([...read.q, ...read.a, ...read.bq].map((claim) => claim.id))) tell(this.whys, seat, [id, 'unborn']);
    return [];
  }

  /** An open: the seat's bonus, once it stands at the container and its read has answered. */
  _open(box, seat) {
    const far = this.refusal(seat, box);
    if (far) return this._refuse(far, seat, box.canon, null);
    if (!seat.ci) return null;
    if (!seat.lootRead) {
      const canons = this.waiting.get(seat) ?? new Set();
      this.waiting.set(seat, canons.add(box.canon));
      return null;
    }
    this._bonus(box, seat);
    this._row(box, seat);
    return null;
  }

  /**
   * A base place, or a stored piece by its id (`sp`), judged by the room's rule. A stored piece is one that reached a
   * body alive, such as a lodged arrow; it is granted as a base piece is.
   */
  _take(box, base, seat, keyed, id) {
    const stored = keyed.sp !== undefined;
    const at = stored ? box.state.ids.indexOf(keyed.sp) : -1;
    const piece = stored ? (box.state.stored[at] ?? null) : keyed.p !== undefined ? base.items[keyed.p] : null;
    if (!piece) {
      answerRoomClaim(box.state, keyed.id, 0);
      return 0;
    }
    const full = stored ? (box.stock.get(keyed.sp) ?? pieceCount(piece)) : Number.isInteger(base.full[keyed.p]) ? base.full[keyed.p] : 1;
    const have = stored ? pieceCount(piece) : box.state.taken.has(keyed.p) ? 0 : (box.state.counts.get(keyed.p) ?? full);
    // a place another took is the room's refusal; one still here is held to what the seat can carry
    const carried = have > 0 ? this._carried(box, seat, piece, Math.min(keyed.n, have), keyed.id, id) : keyed.n;
    if (carried === 0) return 0;
    const granted = judgeRoomClaim(box.state, base.items.length, base.full, { ...keyed, n: carried }, (item) => !neverPeerHanded(item));
    const place = stored ? keyed.sp : keyed.p;
    if (granted > 0) this._grant(box, seat, { place, bonus: false, piece, granted, before: full - have, id });
    return granted;
  }

  /** A place of the seat's own bonus, when the claim names the bonus the server rolled. A stack is spent once its
   *  count is gone, and the count left stays the seat's. Another seat's claim reads its own bonus, never this one. */
  _takeBonus(box, seat, keyed, id) {
    const own = seat.lootRead ? this._bonus(box, seat) : null;
    const piece = own?.pieces[keyed.bp];
    const why = !seat.lootRead ? 'unread' : !piece || own.spent.has(keyed.bp) || (keyed.bh !== undefined && keyed.bh !== own.h) ? 'bonus' : null;
    if (why) {
      answerRoomClaim(box.state, keyed.id, 0);
      this._refuse(why, seat, box.canon, id);
      return 0;
    }
    const full = pieceCount(piece);
    const have = own.left.get(keyed.bp) ?? full;
    const granted = this._carried(box, seat, piece, Math.min(keyed.n, have), keyed.id, id);
    if (granted === 0) return 0;
    if (granted >= have) {
      own.spent.add(keyed.bp);
      own.left.delete(keyed.bp);
    } else own.left.set(keyed.bp, have - granted);
    answerRoomClaim(box.state, keyed.id, granted);
    this._grant(box, seat, { place: keyed.bp, bonus: true, piece, granted, before: full - have, id });
    return granted;
  }

  /**
   * How many of `wanted` units of `piece` the seat can carry (lootCarry.js). None refuses the claim for its weight: the
   * claim is answered nought, its page is told why, and the seat's record is read again a moment later.
   * @param {any} box @param {any} seat @param {any} piece @param {number} wanted
   * @param {string} answerId the claim's id in the room's answers @param {string} claimId the seat's own id for it
   * @returns {number}
   */
  _carried(box, seat, piece, wanted, answerId, claimId) {
    const room = this.carry.room(seat, piece, wanted);
    if (room > 0) return room;
    answerRoomClaim(box.state, answerId, 0);
    this._refuse(LOOT_CARRY_WHY, seat, box.canon, claimId);
    this.carry.refused(seat, this.clock());
    return 0;
  }

  /**
   * A granted take: its id goes to the claimer, and the grant to the grant feed at once. The id hashes where the piece
   * came from, and for a stack or gold the count that place granted before, so each grant has its own. A real round
   * counts among the seat's rounds at once (shots.js gained), a piece that casts when used is the seat's to cast
   * from (tookPiece), and a potion counts among those it may drink (seatVitals.js). The record is a copy that nothing
   * here holds, so the feed may keep it as it is.
   */
  _grant(box, seat, { place, bonus, piece, granted, before, id }) {
    box.takenAt = Math.trunc(this.clock());
    const ci = seat.ci ?? null;
    const room = this.foes.key;
    const stack = isGoldPieces(piece) || Number.isInteger(piece.stackCount);
    const uid = grantUid({ room, canon: box.canon, g: box.terms.g, bonus, p: place, ci, ...(stack ? { before } : {}) });
    tell(this.uids, seat, [id, uid]);
    this.carry.took(seat, piece, granted);
    if (isRealRound(piece)) this.foes.shots?.gained(seat, granted);
    if (castsOnUse(piece)) this.foes.shots?.tookPiece(seat, globalThis.structuredClone({ ...piece, uid }));
    if (isPotion(piece)) this.foes.vitals?.granted(seat, granted);
    const gold = isGoldPieces(piece) ? granted : 0;
    tookLoot(gold);
    const item = gold ? null : globalThis.structuredClone({ ...piece, ...(Number.isInteger(piece.stackCount) ? { stackCount: granted } : {}), uid });
    const worth = gold || pieceWealth(item);
    // the balance log sums what the seat took, by the body or pile it came from
    noteLooted(seat, box.holder?.foe ?? null, { gold, item, worth });
    if (!this.onGrant) return;
    this.onGrant({ uid, account: seat.account, ci, room, canon: box.canon, g: box.terms.g, p: place, bonus, item, gold, worth, at: box.takenAt });
  }

  /** A refusal, counted. A refused claim's seat is told why, and the log says where the server holds the body and
   *  the container when the refusal turns on where they stand. */
  _refuse(why, seat, canon, id) {
    this.refused[why]++;
    if (LOOT_ROUTINE.includes(why)) count(`cheat.loot-${why}`);
    else tellStaff('cheat', `loot-${why}`, seat);
    if (id) tell(this.whys, seat, [id, why]);
    let mine = this.seatRefused.get(seat);
    if (!mine) this.seatRefused.set(seat, (mine = new Map()));
    mine.set(why, (mine.get(why) ?? 0) + 1);
    if (why !== 'rate') this.log(`loot: ${seat.name ?? '?'} in ${this.foes.key} refused ${id ?? 'a claim'} on ${canon}: ${why}${this._where(why, seat, canon)}`);
    return null;
  }

  /** Where the server holds a claimer's body and a container, for the log line of a refusal that turns on them. */
  _where(why, seat, canon) {
    const it = this.boxes.get(canon)?.holder.pos;
    const body = seat.shadow?.motor?.pos;
    if (!it || !body || !LOOT_PLACE_REFUSALS.includes(why)) return '';
    const said = (/** @type {ArrayLike<number>} */ p) => `${p[0].toFixed(2)} ${p[1].toFixed(2)} ${p[2].toFixed(2)}`;
    return ` (body at ${said(body)}, it at ${said(it)})`;
  }

  /** The seat's own bonus goes to it alone, once a seat: its places at the counts left, and the signature it was rolled with. */
  _row(box, seat) {
    const own = seat.ci ? box.bonus.get(seat.ci) : null;
    if (!own || own.sentTo.has(seat)) return;
    own.sentTo.add(seat);
    const pieces = own.pieces.map((piece, i) => (own.left.has(i) ? { ...piece, stackCount: own.left.get(i) } : piece));
    tell(this.bonusRows, seat, [box.canon, box.terms.g, pieces, own.h]);
  }

  /** The room's word about a container, as its host says it, with what reached a body alive as its stored pieces. */
  word(box) {
    this._settle(box);
    return roomWord(box.canon, box.state, box.base?.h, { s: box.state.stored, si: box.state.ids }, null, []);
  }

  /** A container's word, or null where saying it throws: that container goes unsaid, and the rest of the room's do not. */
  _said(box) {
    try {
      return this.word(box);
    } catch (e) {
      this._fault(`the word of ${box.canon}`, e);
      return null;
    }
  }

  /** A throw in a word, a flush or a sweep's roll, told the log once a while. */
  _fault(where, e) {
    this.faults++;
    tellError('loot', e, this.foes.key);
    const now = this.clock();
    if (now - this.faultAt < LOOT_FAULT_LOG_MS) return;
    this.log(`loot: ${this.foes.key} threw in ${where} (${this.faults} since it last said): ${String(e?.stack ?? e).split('\n').slice(0, 3).join(' | ')}`);
    this.faultAt = now;
    this.faults = 0;
  }

  /** A seat was welcomed: it is owed every container's word at the next flush, and every bonus its character has here. */
  welcome(seat) {
    this.owed.add(seat);
    if (seat.ci) for (const box of this.boxes.values()) this._row(box, seat);
  }

  /**
   * Once a tick. The words that changed go to every welcomed seat, a seat's verdicts and its pieces' ids to it alone,
   * and so does its bonus. A seat that joined gets every container's word. With nothing waiting, this is six size
   * checks. A throw here is the loot's own: what the tick owed goes unsent, so the next starts clean, the log hears of
   * it, and the room's foes stream goes on. Answers frames sent.
   * @param {Map<string, any>} players
   */
  flush(players) {
    this.players = players;
    try {
      return this._flush(players);
    } catch (e) {
      this.pending.clear();
      this.told.clear();
      this.bonusRows.clear();
      this.uids.clear();
      this.whys.clear();
      this.waiting.clear();
      this._fault('its flush', e);
      return 0;
    }
  }

  /** @param {Map<string, any>} players */
  _flush(players) {
    if (this.carry.rereads.size) this.carry.due(this.clock());
    if (this.waiting.size) this._serveWaiting();
    const idle = !this.pending.size && !this.owed.size && !this.told.size && !this.bonusRows.size && !this.uids.size && !this.whys.size;
    if (idle && !this.intro.size) return 0;
    const words = new Map();
    for (const canon of this.pending) {
      const w = this.boxes.has(canon) ? this._said(this.boxes.get(canon)) : null;
      if (w) words.set(canon, w);
    }
    this.pending.clear();
    // A seat that left before it stood is owed nothing.
    for (const seat of this.owed) if (players.get(seat.account) !== seat) this.owed.delete(seat);
    /** @type {Map<string, any> | null} */
    let whole = null;
    let sent = 0;
    const budget = { left: LOOT_INTRO_ROLLS };
    for (const seat of players.values()) {
      if (!seat.shadow) continue;
      const list = this._wordsFor(seat, this.owed.delete(seat) ? (whole ??= this._whole()) : words);
      const told = this._introduce(seat, list, budget);
      sent += this._send(seat, told.words, this.bonusRows.get(seat) ?? [], this.uids.get(seat) ?? [], told.bases, this.whys.get(seat) ?? []);
    }
    for (const seat of this.intro.keys()) if (players.get(seat.account) !== seat) this.intro.delete(seat);
    this.told.clear();
    this.bonusRows.clear();
    this.uids.clear();
    this.whys.clear();
    return sent;
  }

  /** Whether a body's foe is the room's encounter no more: taken down, carried off, or let go for the room's count. */
  _letGo(box) {
    const foe = box.holder.foe;
    return !!foe && !this.foes.rest.holds(foe);
  }

  /** Every container's word, for a seat that joined. A body the room let go stands on no frame a joiner gets. */
  _whole() {
    const whole = new Map();
    for (const box of this.boxes.values()) {
      if (this._letGo(box)) continue;
      const w = this._said(box);
      if (w) whole.set(box.canon, w);
    }
    return whole;
  }

  /** A seat's words: the room's, each container it has verdicts on carrying them, ROOM_ANSWERS_KEPT a word. */
  _wordsFor(seat, words) {
    const told = new Map();
    for (const [canon, verdict] of this.told.get(seat) ?? []) told.set(canon, [...(told.get(canon) ?? []), verdict]);
    const list = [];
    for (const [canon, w] of words) if (!told.has(canon) && boxIsFor(this.boxes.get(canon) ?? {}, seat)) list.push(w);
    for (const [canon, verdicts] of told) {
      const box = this.boxes.get(canon);
      const w = box ? (words.get(canon) ?? this._said(box)) : null;
      if (!w) continue;
      for (let at = 0; at < verdicts.length; at += ROOM_ANSWERS_KEPT) list.push({ ...w, y: verdicts.slice(at, at + ROOM_ANSWERS_KEPT) });
    }
    return list;
  }

  /** A seat's frames, GS_LOOT_WORDS_MAX of each part a frame. Its pieces' ids, its bonus and why its claims were
   *  refused ride ahead of the words when they do not fit the first frame, so no verdict lands before them. */
  _send(seat, list, rows, uids, bases = [], whys = []) {
    const most = GS_LOOT_WORDS_MAX;
    const frames = [];
    // A container's list goes ahead of its word or beside it, so no word lands on a client that has yet to hear what
    // it holds: the last few ride the first frame of words, and the rest go before it.
    const ahead = bases.length ? Math.floor((bases.length - 1) / GS_LOOT_BASES_A_FRAME) * GS_LOOT_BASES_A_FRAME : 0;
    for (let at = 0; at < ahead; at += GS_LOOT_BASES_A_FRAME) frames.push(lootFrame([], [], [], bases.slice(at, at + GS_LOOT_BASES_A_FRAME)));
    const beside = bases.slice(ahead);
    let lead = { rows, uids, whys };
    if (rows.length > most || uids.length > most || whys.length > most) {
      for (let at = 0; at < Math.max(rows.length, uids.length, whys.length); at += most) {
        frames.push(lootFrame([], rows.slice(at, at + most), uids.slice(at, at + most), [], whys.slice(at, at + most)));
      }
      lead = { rows: [], uids: [], whys: [] };
    }
    for (let at = 0; at < list.length || (at === 0 && (lead.rows.length || lead.uids.length || lead.whys.length || beside.length)); at += most) {
      frames.push(lootFrame(list.slice(at, at + most), at ? [] : lead.rows, at ? [] : lead.uids, at ? [] : beside, at ? [] : lead.whys));
    }
    for (const frame of frames) seat.send(frame);
    return frames.length;
  }

  /**
   * The words a seat gets now, and the lists that go ahead of them. A container the seat has not been told the list
   * of at its terms is held back until it is: its base, rolled here once, then its word, and the seat's own bonus
   * where its record is read. A flush rolls LOOT_INTRO_ROLLS at most, and what is left waits its turn.
   * @returns {{ words: any[], bases: any[] }}
   */
  _introduce(seat, list, budget) {
    const known = (seat.lootKnown ??= new Map());
    let waits = this.intro.get(seat);
    const words = [];
    for (const w of list) {
      const box = this.boxes.get(w.k);
      if (!box || known.get(w.k) === box.terms.g) {
        words.push(w);
        continue;
      }
      if (!waits) this.intro.set(seat, (waits = new Map()));
      const verdicts = waits.get(w.k) ?? [];
      if (w.y) verdicts.push(w.y);
      waits.set(w.k, verdicts);
    }
    const bases = [];
    for (const [canon, verdicts] of waits ?? []) {
      const box = this.boxes.get(canon);
      const bonus = !!box && !!seat.ci && seat.lootRead && !box.bonus.has(seat.ci);
      if (box && budget.left <= 0 && (!box.base || bonus)) break;
      waits.delete(canon);
      if (!box) continue;
      budget.left -= (box.base ? 0 : 1) + (bonus ? 1 : 0);
      known.set(canon, box.terms.g);
      const row = this._told(box, seat);
      if (row) bases.push(row);
      const w = this._said(box);
      if (!w) continue;
      if (!verdicts.length) words.push(w);
      for (const y of verdicts) words.push({ ...w, y });
    }
    if (waits && !waits.size) this.intro.delete(seat);
    return { words, bases };
  }

  /**
   * A container's list for a seat: its base as the server rolled it, and the seat's bonus beside it, or its place
   * among those that wait for the seat's record. Null where the base will not roll or is past what a frame carries:
   * that container's word goes alone.
   */
  _told(box, seat) {
    let base = null;
    try {
      base = this._base(box);
    } catch (e) {
      this._fault(`the list of ${box.canon}`, e);
      return null;
    }
    try {
      if (seat.ci && seat.lootRead) {
        this._bonus(box, seat);
        this._row(box, seat);
      } else if (seat.ci) this.waiting.set(seat, (this.waiting.get(seat) ?? new Set()).add(box.canon));
    } catch (e) {
      this._fault(`the bonus of ${box.canon}`, e);
    }
    return base.items.length > LOOT_LIST_MAX ? null : [box.canon, box.terms.g, base.items, base.h];
  }

  /** The bonus of each container a seat was told of before its read answered, once it has. */
  _serveWaiting() {
    for (const [seat, canons] of this.waiting) {
      if (seat.left || this.players.get(seat.account) !== seat) this.waiting.delete(seat);
      else if (seat.lootRead) {
        this.waiting.delete(seat);
        for (const canon of canons) {
          const box = this.boxes.get(canon);
          if (box && this._bonus(box, seat)) this._row(box, seat);
        }
      }
    }
  }

  /** Once a respawn sweep: a pile left empty past the dungeon's respawn time since its last take is minted again, and
   *  the body of an encounter the room let go goes with it: at once where its page took it down or carried it off,
   *  and LOOT_SHED_KEPT_MS after the room's count let it go (restEncounters.js _shed). A pile its room's keep brought
   *  back has no base rolled, so one taken from that long ago is rolled here, once, to see whether it is empty. */
  sweep() {
    const wall = Math.trunc(this.clock());
    for (const box of this.boxes.values()) {
      if (this._letGo(box) && !(wall - box.holder.foe.shedWall < LOOT_SHED_KEPT_MS)) this.rose(box.canon);
      if (!box.holder.pile || box.takenAt === null || !dungeonRespawnDue(box.takenAt, wall, this.foes.respawnMs)) continue;
      if (this._emptied(box)) this._mint(box.canon, box.holder, 1);
    }
  }

  /** Whether a pile is empty, its base rolled if it has none. A roll that throws is a fault, and the sweep goes on. */
  _emptied(box) {
    try {
      return roomEmptied(box.state, this._base(box).items.length);
    } catch (e) {
      this._fault(`the base of ${box.canon}`, e);
      return false;
    }
  }

  /** What the loot keeps when its room is dropped: each pile's and layout body's terms and takes, where the body lies,
   *  and each character's bonus places spent and the counts left. An encounter's body goes with its room. */
  keep() {
    const out = [];
    for (const box of this.boxes.values()) {
      if (box.holder.foe?.enc) continue;
      this._settle(box);
      const bonus = new Map([...(box.kept ?? [])].map(([who, b]) => [who, [b.spent, b.left]]));
      for (const [who, own] of box.bonus) bonus.set(who, [[...own.spent], [...own.left]]);
      const { taken, counts, stored, ids } = box.state;
      const stock = ids.map((id) => box.stock.get(id) ?? 1);
      out.push({ canon: box.canon, pos: [...box.holder.pos], terms: { ...box.terms }, taken: [...taken], counts: [...counts], stored: stored.map((it) => ({ ...it })), ids: [...ids], stock, takenAt: box.takenAt, bonus: [...bonus].map(([who, [spent, left]]) => [who, spent, left]), finds: [...box.finds] });
    }
    return out;
  }

  /** One container as keep() keeps it, the body left unsettled: what reached its foe alive is read and not stored,
   *  so an arrow lodged after the blow still joins its list. Null for an encounter's body, which goes with its room.
   *  The pieces are not copied: the room's memory writes the entry at once (roomMemory.js). */
  keptBox(box) {
    if (box.holder.foe?.enc) return null;
    const bonus = new Map([...(box.kept ?? [])].map(([who, b]) => [who, [b.spent, b.left]]));
    for (const [who, own] of box.bonus) bonus.set(who, [[...own.spent], [...own.left]]);
    const stored = box.alive ? lifeAddsOf(box.alive) : box.state.stored;
    const ids = box.alive ? stored.map((_, i) => `s:${i}`) : box.state.ids;
    const stock = box.alive ? stored.map((it) => pieceCount(it)) : ids.map((id) => box.stock.get(id) ?? 1);
    return { canon: box.canon, pos: [...box.holder.pos], terms: { ...box.terms }, taken: [...box.state.taken], counts: [...box.state.counts], stored, ids: [...ids], stock, takenAt: box.takenAt, bonus: [...bonus].map(([who, [spent, left]]) => [who, spent, left]), finds: [...box.finds] };
  }

  /** The containers a dropped room kept, back over the new build's: a pile's in its place, a body's on its foe, which
   *  the room stood dead again first. */
  restore(kept) {
    for (const k of kept) {
      const [kind, at] = String(k.canon).split(':');
      const foe = kind === 'corpse' ? this.foes.foes[Number(at)] : null;
      const holder = kind === 'loot' ? this.boxes.get(k.canon)?.holder : foe?.dead ? { foe, pos: k.pos } : null;
      if (!holder) continue;
      const box = newBox(k.canon, holder, k.terms);
      for (const place of k.taken) box.state.taken.add(place);
      for (const [place, n] of k.counts) box.state.counts.set(place, n);
      if (Array.isArray(k.stored) && Array.isArray(k.ids) && k.ids.length === k.stored.length) {
        store(box, k.stored.map((it) => ({ ...it })), [...k.ids]);
        k.ids.forEach((id, i) => box.stock.set(id, k.stock?.[i] ?? box.stock.get(id)));
      }
      box.takenAt = k.takenAt;
      box.kept = new Map(k.bonus.map(([who, spent, left]) => [who, { spent, left }]));
      box.finds = new Map(k.finds ?? []);
      this.boxes.set(k.canon, box);
      this.pending.add(k.canon);
    }
  }

  /** A seat's loot claims refused, by reason in LOOT_REFUSALS' order, for its leave line; '' for a seat refused none. */
  summary(seat) {
    const mine = this.seatRefused.get(seat);
    if (!mine) return '';
    const refused = LOOT_REFUSALS.filter((why) => mine.has(why)).map((why) => `${mine.get(why)} ${why}`);
    return `loot claims refused: ${refused.join(', ')}`;
  }
}
