// @ts-check
// The acts a realm page may ask of the server, and which server fields each one may change. The home checks an act's
// shape here before it asks the judge, and keeps from the judge's answer only the fields the act names. The rule
// itself runs in src/systems/realmActRules.js, on the page and in the judge alike. The judge's `boot` is the home's
// own ask at a checkout, never the page's: the record as this build writes it.
import { SERVER_FIELDS, serverSetOf, ruleOf, lawfulSet, slotField, DECOR_PAID_MOST } from './saveOwners.js';
import { heldPageField } from './saveOwners.js';
import { JOB_ID_RE } from './saveOwners.js';
import { OWN_HELD_GROUPS } from './ownedFields.js';
import { REALM_TEXT_MAX_BYTES } from './realmSaveCodec.js';
import { worldPixelOk } from '../wire.js';
import { STATION_SIG_RE, WORK_ID_RE, stationOk } from '../stationLaw.js';
import { caravanRoomOf } from '../privateInterior.js';
import { SCROLL_READ_ID_RE, SCROLL_SIG_RE } from '../scrollVoucher.js';
import { PIECE_UID_RE } from './pieceBookShape.js';
import { lawCrimeOk, lawSeatOk, lawTrialOf, lawMapsOk } from './lawBook.js';

/** A skill's slot in the save. @param {unknown} v */
const skillSlot = (v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) < 35;
/** A save's uses as the home writes them: 35 whole counts. @param {unknown} v */
const usesList = (v) => Array.isArray(v) && v.length === 35 && v.every((n) => Number.isSafeInteger(n) && n >= 0);
/** A mentor's level as the home writes it (ownSeats.js). @param {unknown} v */
const mentorLevel = (v) =>
  v === undefined || (Number.isSafeInteger(v) && /** @type {number} */ (v) >= 1 && /** @type {number} */ (v) <= 1000);
/** A hall's key: a short word, a divine's name or a guild's, which the rule looks up. @param {unknown} v */
const hallWord = (v) => typeof v === 'string' && /^[A-Za-z]{1,24}$/.test(v);
/** A session's seed as the home writes it: a hex HMAC (server/src/characterHome.js). @param {unknown} v */
export const sessionSeed = (v) => typeof v === 'string' && /^[0-9a-f]{64}$/.test(v);
/** A path's id: a short lowercase word, which the rule looks up. @param {unknown} v */
const pathWord = (v) => typeof v === 'string' && /^[a-z]{1,24}$/.test(v);
/** Attribute points to spend: eight whole numbers from 0 to `most`, in STAT_KEYS_ORDER. @param {unknown} v @param {number} most */
const spread = (v, most) =>
  Array.isArray(v) && v.length === 8 && v.every((n) => Number.isSafeInteger(n) && n >= 0 && n <= most);
/** A whole number from `least` to `most`. @param {unknown} v @param {number} least @param {number} most */
const whole = (v, least, most) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= least && /** @type {number} */ (v) <= most;
/** The spell maker's limits the shape knows (spellMaker.js MAX_SPELL_NAME, SPELL_ICON_COUNT, MAX_EFFECTS_PER_SPELL). */
export const SPELL_NAME_MAX = 31;
export const SPELL_ICONS = 69;
const MADE_EFFECTS_MAX = 3;
/** A book entry's new name may run past the maker's 31: the book's box opens on the name in the player's language,
 *  and a translated name can be longer. */
export const SPELL_RENAME_MAX = 64;
/** A spell's name: 1 to `most` characters, none a control character. @param {unknown} v @param {number} [most] */
export const spellNameOk = (v, most = SPELL_NAME_MAX) =>
  typeof v === 'string' && v.length >= 1 && v.length <= most && !/[\u0000-\u001f\u007f]/.test(v);
/** One of the icons the pickers show. @param {unknown} v */
export const iconOk = (v) => whole(v, 0, SPELL_ICONS - 1);
/** A made effect as the wire carries it: its type, its subtype and its 11 settings (gsWire.js SPELL_EFFECT_KEYS). */
const madeRow = (/** @type {unknown} */ v) =>
  Array.isArray(v) &&
  v.length === 13 &&
  whole(v[0], 0, 255) &&
  whole(v[1], -1, 255) &&
  v.slice(2).every((n) => whole(n, 0, 255));
/** A hall's chapter band on a price (npcChapterLaw.js CHAPTER_BANDS); the rule takes only a band's own. @param {unknown} v */
const band = (v) => typeof v === 'number' && v > 0 && v <= 2;
/** The longest act frame a page may send, in characters. */
export const ACT_FRAME_MAX = 512;
/** A money act's id, which the page mints: the home answers a repeat from what it kept (heldClock.js `ma`). */
export const ACT_ID_RE = /^[0-9a-f]{16}$/;
/** A bank's region: one of Tamriel's 71 (banking.js BANK_REGION_COUNT, pinned by test). */
const BANK_REGIONS = 71;
/** The most gold one bank act moves: past any account, loan or ship. */
const BANK_GOLD_MOST = 1_000_000_000;
/** The held minutes and the sky's minutes the home hands a borrow: whole, and below 2^53. */
const MINUTES_MOST = Number.MAX_SAFE_INTEGER;
/** A bank act's frame: its id, its region and an amount. */
const BANK_FRAME_MAX = 160;
/** A bank act's region and amount. @param {any} a */
const regionOk = (a) => whole(a?.r, 0, BANK_REGIONS - 1);
const goldOk = (/** @type {unknown} */ v) => whole(v, 1, BANK_GOLD_MOST);
/** The most pieces one paid service names (systems/tradeActs.js): what fits a frame. */
export const SERVICE_PIECES_MOST = 16;
/** A service's pieces: 1 to SERVICE_PIECES_MOST ids, as the home writes them. @param {unknown} v */
const pieceIds = (v) =>
  Array.isArray(v) &&
  v.length >= 1 &&
  v.length <= SERVICE_PIECES_MOST &&
  v.every((u) => typeof u === 'string' && PIECE_UID_RE.test(u));
/** A port flag: 1 a port town, 0 or none not. @param {unknown} v */
const flag = (v) => v === undefined || v === 0 || v === 1;
/** A ship's number as Come Sail Away mints one: a whole number past 0. @param {unknown} v */
const shipNumber = (v) => whole(v, 1, Number.MAX_SAFE_INTEGER);
/** The most of a good one dealing moves, and the dearest unit an exchange asks. */
const CARGO_DEAL_MOST = 10_000;
const CARGO_PRICE_MOST = 1_000_000;
/** A dealing at the exchange: a good, its count, its price a unit, and the port's key (its map pixel). @param {any} a */
const cargoAsk = (a) =>
  pathWord(a?.g) &&
  whole(a.n, 1, CARGO_DEAL_MOST) &&
  whole(a.p, 1, CARGO_PRICE_MOST) &&
  typeof a.k === 'string' &&
  /^-?\d{1,5},-?\d{1,5}$/.test(a.k);
/** The most minutes a journey's answer may put on the held clock: the longest walk over the world (two bounds of
 *  pixels), at most 512 minutes a pixel. */
export const JOURNEY_MINUTES_MOST = 2 * 8192 * 512;
/** How a journey goes (`w`): Daggerfall's fast travel (the map's ship passage, a party's journey), a carriage driver's
 *  ride, or a seat in another's wagon. The numbers are the wire's; 2 is no way any more, and the act refuses it. */
export const JOURNEY_WAYS = Object.freeze({ fast: 0, carriage: 1, rider: 3 });
/** Whether `way` names a journey way. @param {unknown} way */
const journeyWay = (way) => Object.values(JOURNEY_WAYS).some((known) => known === way);
/** How long a leader's journey vouches for its wagon's riders: the word's own hold (wagonRiders.js GO_HOLD_MS). */
export const JOURNEY_RIDE_MS = 30_000;
/** A map pixel of the world, `[x, y]`, past the Bay too. @param {unknown} v */
const worldPair = (v) => Array.isArray(v) && v.length === 2 && worldPixelOk(v[0]) && worldPixelOk(v[1]);
/**
 * A money act: one that moves gold or the bank, which the page asks with an id of its own (`i`) and the home answers
 * once by it. Its gold goes as the home's numbered change, never as the page's own run of the rule.
 * @param {readonly string[]} keys @param {(a: any) => boolean} ok @param {number} [frame]
 */
const money = (keys, ok, frame = BANK_FRAME_MAX) =>
  Object.freeze({
    keys: Object.freeze([...keys]),
    ok: (/** @type {any} */ a) => ACT_ID_RE.test(a?.i) && ok(a),
    gold: true,
    frame,
  });
/** A money act the home works out itself: it changes no server field, and only its gold moves.
 *  @param {(a: any) => boolean} ok @param {number} [frame] */
const homeWorked = (ok, frame = BANK_FRAME_MAX) => Object.freeze({ ...money([], ok, frame), home: true });
/** A piece's id as the home writes it. @param {unknown} v */
const uidOk = (v) => typeof v === 'string' && PIECE_UID_RE.test(v);
/** A gem's id as the sockets name it (loot/gemGrades.js ALL_GEM_IDS), which the rule looks up. @param {unknown} v */
const gemWord = (v) => typeof v === 'string' && /^[a-z]{1,12}(-[a-z]{1,12})?$/.test(v);
/** A Mastery Scroll read's levels and points at most (systems/scrolls/masteryScroll.js MASTERY_LEVELS_MOST and
 *  MASTERY_GIVE_BACK_MOST, pinned by test). */
const MASTERY_LEVELS_MOST = 44;
const MASTERY_GIVE_BACK_MOST = 220;
/** The most lines a piece carries and the most sockets it has, past any the ladder rolls. */
const CRAFT_LINES_MOST = 15;
const CRAFT_SOCKETS_MOST = 7;
/** A socket a press names, or none for the first that fits. @param {unknown} v */
const socketOk = (v) => v === undefined || whole(v, 0, CRAFT_SOCKETS_MOST);
/** A craft the page once rolled (systems/item/itemActs.js): a money act on the home's seed `r`, whose pieces move in
 *  its answer (net/realm/craftBook.js), and `keys` the server fields its rule may change.
 *  @param {(a: any) => boolean} ok @param {readonly string[]} [keys] @param {number} [frame] */
const craft = (ok, keys = [], frame = ACT_FRAME_MAX) => money(keys, (a) => seedOk(a?.r) && ok(a), frame);
/** The most picks an enchant names: an Overcharged piece's bound (enchanting.js OVERCHARGED_ENCHANTMENTS_MAX). */
const ENCHANT_PICKS_MAX = 40;
/** The longest enchant frame: forty picks and the piece's word. */
const ENCHANT_FRAME_MAX = 2048;
/** An enchant's piece: a single by its id, or one of a stack by the stack's key (pieceBook.js stackKeyOf). @param {any} a */
const enchantPiece = (a) =>
  a?.k === undefined ? uidOk(a?.u) : a.u === undefined && typeof a.k === 'string' && /^[0-9a-z]{1,16}$/.test(a.k);
/** An enchant's picks as the Item Maker took them: `[effect, setting, list]`, list 0 the powers and 1 the side effects,
 *  no more than any item holds (enchanting.js: ten and the one it keeps past them, or an Overcharged piece's bound).
 *  @param {unknown} v */
const enchantPicks = (v) =>
  Array.isArray(v) &&
  v.length >= 1 &&
  v.length <= ENCHANT_PICKS_MAX &&
  v.every(
    (e) =>
      Array.isArray(e) &&
      e.length === 3 &&
      typeof e[0] === 'string' &&
      /^[A-Za-z]{1,32}$/.test(e[0]) &&
      whole(e[1], -1, 999) &&
      (e[2] === 0 || e[2] === 1),
  );
/** The name the maker gives a piece (itemMakerWindow.js MAX_ITEM_NAME), with no control letters. @param {unknown} v */
const makerName = (v) => v === undefined || (typeof v === 'string' && /^[^\u0000-\u001f\u007f]{1,31}$/.test(v));
/** An enchanter's share off the gold, as the ranks give it (net/alchemyLaw.js enchantDiscountPct). @param {unknown} v */
const enchantShare = (v) => v === undefined || v === 10 || v === 15 || v === 20 || v === 25;
/** A cauldron as the potion maker walks it: `[template, group]` a unit, no more than it holds (potions.js CAULDRON_CAPACITY). @param {unknown} v */
const cauldronOk = (v) =>
  Array.isArray(v) &&
  v.length >= 1 &&
  v.length <= 8 &&
  v.every(
    (e) =>
      Array.isArray(e) &&
      e.length === 2 &&
      whole(e[0], 0, 0xffff) &&
      typeof e[1] === 'string' &&
      /^[A-Za-z0-9]{1,32}$/.test(e[1]),
  );
/** A room whose decor the record pays back: a deed's house or the ship's cabin, a boat's cabin or the caravan
 *  (sceneCache.js interiorSceneName, sailingCabin.js cabinSceneName, caravanRoom.js CARAVAN_SCENE_NAME). */
export const DECOR_ROOM_RE =
  /^(DaggerfallInterior \[MapID=-?\d{1,10}, BuildingKey=\d{1,10}\]|SailingCabin \[UID=\d{1,16}\]|Caravan \[WAGONS1\])$/;
const decorRoom = (/** @type {unknown} */ v) => typeof v === 'string' && DECOR_ROOM_RE.test(v);
/** A piece's price at most (decorLaw.js DECOR_PRICE_MAX, pinned by test), and the pieces one decor act pays for. */
export const DECOR_PIECE_MOST = 400;
export const DECOR_ROWS_MOST = 40;
/** The pieces a decor act pays for, each `[now, was]`, its price now and before, or `[now, was, station]` with the
 *  craft it is made. Each one grows or is made a station. @param {unknown} v */
const decorRows = (v) =>
  Array.isArray(v) &&
  v.length >= 1 &&
  v.length <= DECOR_ROWS_MOST &&
  v.every(
    (r) =>
      Array.isArray(r) &&
      (r.length === 2 || (r.length === 3 && pathWord(r[2]))) &&
      whole(r[0], 0, DECOR_PIECE_MOST) &&
      whole(r[1], 0, r[0]) &&
      (r[0] > r[1] || r.length === 3),
  );
/** A building's quality: a byte, as a world-data pack may set it past DFU's 20. */
const QUALITY_MAX = 255;
/** A book's length past any a player keeps. */
const BOOK_MAX = 10_000;
/** A faction's id past any FACTION.TXT or a pack names, and the princes a summoner calls (daedraSummoning.js DAEDRA,
 *  pinned by test). */
const FACTION_ID_MOST = 1_000_000;
const PRINCES = 16;
/** A building's key under its layout's tag (interiorShared.js layoutRoomKey), and the days a room is rented at most
 *  (tavern.js MAX_RENTAL_DAYS, pinned by test). The largest key is the first building's own: block 0,0's record 0
 *  is keyed 1 << 24, since no key is 0 (talkTopics.js BUILDING_KEY_0). */
export const BUILDING_KEY_MOST = 1 << 24;
const ROOM_DAYS_MOST = 350;
/** A map id as the page holds it: MAPS.BSA's 32 bits, read signed or not, never 0. @param {unknown} v */
const mapIdOk = (v) => whole(v, -(2 ** 31), 2 ** 32 - 1) && v !== 0;
/** A seed the home wrote, or none on the page's own frame. @param {unknown} v */
const seedOk = (v) => v === undefined || sessionSeed(v);

/** The court's words the home writes on an act where it holds the legal standing (systems/courtActs.js): `lh` 1, the
 *  crime kept `c` and its seat `cs`, `w` 1 for a watchman fallen, the trial `t`, the seed `r`; and the page's `v` 1
 *  when the character yielded, `wa` 1 when the watch would warn, and `o` the map pixel it stands on in the road's cell;
 *  the book's maps by region and the world's minute `wn` (lawBook.js LAW_MAPS). @param {any} a */
const lawSaid = (a) =>
  (a.lh === undefined || a.lh === 1) &&
  (a.o === undefined || worldPair(a.o)) &&
  (a.c === undefined || lawCrimeOk(a.c)) &&
  (a.cs === undefined || lawSeatOk(a.cs)) &&
  (a.w === undefined || a.w === 1) &&
  (a.v === undefined || a.v === 1) &&
  (a.t === undefined || !!lawTrialOf(a.t)) &&
  (a.wa === undefined || a.wa === 1) &&
  lawMapsOk(a) &&
  seedOk(a.r);

/**
 * Each act: `keys` the server fields its rule may change, `ok` whether its arguments have the right shape, and
 * `landed` when its rule reads the uses: the page asks it only once the home holds the save made for it. A money act
 * (`gold`) carries an id, and `frame` bounds its frame (ACT_FRAME_MAX where none is named). The home works a `home`
 * act out itself.
 * @type {Readonly<Record<string, { keys: readonly string[], ok: (a: any) => boolean, landed?: boolean, gold?: boolean, frame?: number, home?: boolean }>>}
 */
export const ACT_KINDS = Object.freeze({
  master: Object.freeze({ keys: Object.freeze(['masteredSkills', 'skillUses']), ok: (a) => skillSlot(a?.id) }),
  arcanePath: Object.freeze({ keys: Object.freeze(['arcanePath']), ok: (a) => pathWord(a?.id) }),
  martialPath: Object.freeze({ keys: Object.freeze(['martialPath']), ok: (a) => pathWord(a?.id) }),
  // the two growth payments draw on the Empire's account once the purse and its letters run short (court.js payUndoable)
  specReset: money(
    ['arcanePath', 'martialPath', 'pathPrompted', 'martialPrompted', 'bankAccounts'],
    (a) => a?.family === 'arcane' || a?.family === 'martial',
    ACT_FRAME_MAX,
  ),
  skillSwap: money(
    ['career', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'swappedFrom', 'bankAccounts'],
    (a) => skillSlot(a?.out) && skillSlot(a?.inn) && a.out !== a.inn,
    ACT_FRAME_MAX,
  ),
  // `to` is the level asked for, so an answer for a screen left open over a level already taken is refused
  levelUp: Object.freeze({
    keys: Object.freeze(['level', 'maxHealth', 'stats', 'currentLevelUpSkillSum']),
    ok: (a) => spread(a?.s, 5) && Number.isSafeInteger(a?.to),
  }),
  oghma: Object.freeze({ keys: Object.freeze(['stats', 'oghmaRead']), ok: (a) => spread(a?.s, 30) }),
  // the spell shop's and the maker's (systems/spell/spellActs.js): `s` the spell, `c` a made spell's icon, `q` the
  // shop's quality, `f` the hall's band and `g` its hall, which the judge ties to the seat's building
  spellBuy: money(
    ['spells'],
    (a) =>
      whole(a?.s, -1_000_000, 1_000_000) &&
      whole(a.q, 0, QUALITY_MAX) &&
      band(a.f) &&
      (a.g === undefined || hallWord(a.g)),
    ACT_FRAME_MAX,
  ),
  spellMake: money(
    ['spells', 'lastMadeIndex'],
    (a) =>
      Array.isArray(a?.e) &&
      a.e.length >= 1 &&
      a.e.length <= MADE_EFFECTS_MAX &&
      a.e.every(madeRow) &&
      whole(a.r, 0, 4) &&
      whole(a.l, 0, 4) &&
      spellNameOk(a.m) &&
      iconOk(a.c) &&
      band(a.f) &&
      (a.g === undefined || hallWord(a.g)),
    ACT_FRAME_MAX,
  ),
  spellEdit: Object.freeze({
    keys: Object.freeze(['spells']),
    ok: (a) =>
      whole(a?.x, 0, BOOK_MAX) &&
      (a.m !== undefined || a.i !== undefined || a.o !== undefined) &&
      (a.m === undefined || spellNameOk(a.m, SPELL_RENAME_MAX)) &&
      (a.i === undefined || iconOk(a.i)) &&
      (a.o === undefined || a.o === 0 || a.o === 1),
  }),
  curseSpells: Object.freeze({ keys: Object.freeze(['spells']), ok: () => true }),
  // the raise and a session read the uses, so each waits for the save made for it. A raise's owed uses `o`, a session's
  // seed `r` and its mentor's level `u` are the home's: the page's own are written over
  raise: Object.freeze({
    keys: Object.freeze(['skills', 'skillUses', 'skillProgress', 'lastSkillCheckTime', 'currentLevelUpSkillSum']),
    ok: (a) => a?.o === undefined || usesList(a.o),
    landed: true,
  }),
  // a session is paid: `f` the hall's band, `x` 1 for Refined Training's intensive session, which raises the skill too
  train: Object.freeze({
    ...money(
      ['skillUses', 'timeOfLastSkillTraining', 'skills'],
      (a) =>
        skillSlot(a?.k) &&
        hallWord(a.g) &&
        (a.r === undefined || sessionSeed(a.r)) &&
        mentorLevel(a.u) &&
        (a.f === undefined || band(a.f)) &&
        flag(a.x),
      ACT_FRAME_MAX,
    ),
    landed: true,
  }),
  lesson: Object.freeze({
    keys: Object.freeze(['skillUses']),
    ok: (a) => skillSlot(a?.k) && (a.r === undefined || sessionSeed(a.r)) && mentorLevel(a.u),
    landed: true,
  }),
  // the bank (banking.js, systems/bankActs.js): a loan's held minutes `m` and sky minutes `c` are the home's
  deposit: money(['bankAccounts'], (a) => regionOk(a) && goldOk(a.g)),
  withdraw: money(['bankAccounts'], (a) => regionOk(a) && goldOk(a.g)),
  depositLetters: money(['bankAccounts'], (a) => regionOk(a)),
  letter: money(['bankAccounts'], (a) => regionOk(a) && goldOk(a.g)),
  repay: money(['bankAccounts', 'loanHeldDue'], (a) => regionOk(a) && goldOk(a.g)),
  borrow: money(
    ['bankAccounts', 'loanHeldDue'],
    (a) =>
      regionOk(a) &&
      goldOk(a.g) &&
      (a.m === undefined || whole(a.m, 0, MINUTES_MOST)) &&
      (a.c === undefined || whole(a.c, 0, MINUTES_MOST)),
  ),
  // the ship: `s` its type, `p` the port flag; the home checks the seat (`t`, a town the relay told)
  shipBuy: money(
    ['bankAccounts', 'ownedShip', 'shipCrossed'],
    (a) => regionOk(a) && (a.s === 0 || a.s === 1) && flag(a.p),
  ),
  shipSell: money(['bankAccounts', 'ownedShip', 'shipCrossed', 'sceneDecorPaid'], (a) => regionOk(a) && flag(a.p)),
  // decor in a room no online home holds (systems/decor/decorActs.js): `w` the room, `p` the pieces paid for, `g` the
  // gold asked back and `s` 1 for a sale's, which goes into the account
  decorPay: money(['bankAccounts', 'sceneDecorPaid'], (a) => decorRoom(a?.w) && decorRows(a.p), ACT_FRAME_MAX),
  decorBack: money(
    ['bankAccounts', 'sceneDecorPaid'],
    (a) => decorRoom(a?.w) && whole(a.g, 1, DECOR_PAID_MOST) && flag(a.s),
    ACT_FRAME_MAX,
  ),
  // a journey's fare (systems/travel/journeyAct.js): `to` and the page's origin `o`, the window's three toggles, the way
  // `w` and `rd` 1 when riders sit in its wagon. `rp` is the home's: the hub vouched a wagon rider's party
  journey: money(
    [],
    (a) =>
      worldPair(a?.to) &&
      worldPair(a.o) &&
      flag(a.sp) &&
      flag(a.inn) &&
      flag(a.ship) &&
      journeyWay(a.w) &&
      flag(a.rd) &&
      flag(a.rp),
    ACT_FRAME_MAX,
  ),
  // the paid services (systems/serviceActs.js), each rolled on the home's seed `r`: a summoning `t` the summoner, `d`
  // the prince, `q` the quests the page can make; a donation's `g`; a room's map `m`, building `b`, days `d`, quality
  // `q` and `k` the page's word that a knight stands in his order's region, with the home's held minutes `h`
  summon: money(
    ['daedraSummonDay', 'daedraSummonIndex', 'rewardBook'],
    (a) => whole(a?.t, 0, FACTION_ID_MOST) && whole(a.d, 0, PRINCES - 1) && whole(a.q, 0, 3) && seedOk(a.r),
  ),
  donate: money(
    ['rewardBook', 'factionRep'],
    (a) => goldOk(a?.g) && seedOk(a.r) && (a.v === undefined || whole(a.v, 0, 100_000)),
  ),
  rentRoom: money(
    ['rentedRooms', 'rewardBook'],
    (a) =>
      mapIdOk(a?.m) &&
      whole(a.b, 1, BUILDING_KEY_MOST) &&
      whole(a.d, 1, ROOM_DAYS_MOST) &&
      flag(a.k) &&
      (a.q === undefined || whole(a.q, 0, QUALITY_MAX)) &&
      (a.h === undefined || whole(a.h, 0, MINUTES_MOST)) &&
      seedOk(a.r),
  ),
  // a station's fee (net/stationLaw.js): `w` the work it is paid for, `f` the station, `own` 1 where the page reads the
  // station as the character's own, and with it `cv`, the park key of another player's caravan the page stands in; a
  // refund names the work and carries the service's signed refusal of it (`sig`). The home works both out itself
  stationFee: homeWorked(
    (a) =>
      WORK_ID_RE.test(a?.w) &&
      stationOk(a.f) &&
      (a.own === undefined || a.own === 1) &&
      (a.cv === undefined || (a.own === 1 && caravanRoomOf(a.cv) !== null)),
    ACT_FRAME_MAX,
  ),
  stationRefund: homeWorked(
    (a) => WORK_ID_RE.test(a?.w) && typeof a.sig === 'string' && STATION_SIG_RE.test(a.sig),
    ACT_FRAME_MAX,
  ),
  // a journey that never arrived asks its fare back (server/src/journeyBack.js): the home's last journey, by its seat
  journeyBack: homeWorked(() => true),
  // a counter's paid repair or identification (systems/tradeActs.js): `u` the pieces, `g` the price the counter asked,
  // `x` 1 for a lot's later part, which earns no use of its own
  repair: money([], (a) => pieceIds(a?.u) && whole(a.g, 0, BANK_GOLD_MOST) && flag(a.x), ACT_FRAME_MAX),
  identify: money([], (a) => pieceIds(a?.u) && whole(a.g, 0, BANK_GOLD_MOST) && flag(a.x), ACT_FRAME_MAX),
  // the Wagon Yard's mend (systems/wagon/wagonMendAct.js): `u` the wagon's id, `g` the price the yard asked
  wagonMend: money([], (a) => pieceIds([a?.u]) && whole(a.g, 1, BANK_GOLD_MOST)),
  // the yard's and the exchange's where the server holds the fleet (systems/yardActs.js): `h` a hull, `u` a ship's
  // number (the home's on a purchase), `s` her hull's share in thousandths, `l` a refit line; `g` a good, `n` its count,
  // `p` its price a unit and `k` the port's key
  shipyardBuy: money(['yardShips'], (a) => whole(a?.h, 0, 4) && (a.u === undefined || shipNumber(a.u))),
  shipRefit: money(['yardShips'], (a) => shipNumber(a?.u) && pathWord(a.l)),
  shipyardSell: money(['yardShips'], (a) => shipNumber(a?.u) && whole(a.s, 0, 1000)),
  // the Admiralty's carrack at a harbour office, her number the home's as at the yard
  admiraltyCarrack: money(['yardShips'], (a) => a?.u === undefined || shipNumber(a.u)),
  cargoBuy: money(['yardCargo'], (a) => cargoAsk(a)),
  cargoSell: money(['yardCargo'], (a) => cargoAsk(a)),
  // men signed on and off ship `u` of the record at an exchange: `n` of them at `p` a man, `k` the port's key
  crewBuy: money(['yardShips'], (a) => shipNumber(a?.u) && cargoAsk({ ...a, g: 'crew' })),
  crewSell: money(['yardShips'], (a) => shipNumber(a?.u) && cargoAsk({ ...a, g: 'crew' })),
  // a treasure chart read off the pack by its id `u`, and its cache raised by the chart's seed `s` (systems/naval/
  // seaActs.js): crafts on the home's seed `r`, whose pieces move in the answer
  chartRead: money(['yardCharts'], (a) => seedOk(a?.r) && uidOk(a.u), ACT_FRAME_MAX),
  cacheRaise: money(['yardCharts'], (a) => seedOk(a?.r) && whole(a.s, 0, 0xffffffff), ACT_FRAME_MAX),
  // a delivery off a harbour's board (systems/naval/seaActs.js): taken as offer `o` to port `t` for `p`, paid at that
  // port, or given up
  jobTake: money(
    ['yardJobs'],
    (a) =>
      typeof a?.o === 'string' &&
      JOB_ID_RE.test(a.o) &&
      typeof a.t === 'string' &&
      /^-?\d{1,5},-?\d{1,5}$/.test(a.t) &&
      whole(a.p, 5, 1_000_000),
  ),
  jobDone: money(['yardJobs'], (a) => typeof a?.o === 'string' && JOB_ID_RE.test(a.o)),
  jobDrop: money(['yardJobs'], (a) => typeof a?.o === 'string' && JOB_ID_RE.test(a.o)),
  // a sea fight the server counts (systems/naval/seaFight.js): ship seed `s` of class `c` met at map pixel `x`, `y` in
  // waters `w`; balls of volley `v` from ship `u`'s side `d` loaded `l`, their zones `z` and the stars `p`; her hold
  // taken, and her cask `n` hauled: the last three on the home's seed `r`
  seaMeet: money(
    ['seaFights'],
    (a) =>
      whole(a?.s, 0, 0xffffffff) && whole(a.c, 0, 63) && worldPixelOk(a.x) && worldPixelOk(a.y) && whole(a.w, 0, 15),
  ),
  seaShot: money(
    ['seaFights'],
    (a) =>
      seedOk(a?.r) &&
      whole(a.s, 0, 0xffffffff) &&
      shipNumber(a.u) &&
      whole(a.d, 0, 3) &&
      whole(a.l, 0, 3) &&
      whole(a.v, 0, 0xffffffff) &&
      Array.isArray(a.z) &&
      a.z.length >= 1 &&
      a.z.length <= 8 &&
      a.z.every((/** @type {unknown} */ z) => whole(z, 0, 2)) &&
      Array.isArray(a.p) &&
      a.p.length === 4 &&
      a.p.every((/** @type {unknown} */ n) => typeof n === 'number' && Number.isFinite(n)),
    ACT_FRAME_MAX,
  ),
  seaTake: money(['seaFights'], (a) => seedOk(a?.r) && whole(a.s, 0, 0xffffffff), ACT_FRAME_MAX),
  seaCask: money(['seaFights'], (a) => seedOk(a?.r) && whole(a.s, 0, 0xffffffff) && whole(a.n, 0, 3), ACT_FRAME_MAX),
  seaClaim: money(['seaFights', 'yardShips'], (a) => whole(a?.s, 0, 0xffffffff) && shipNumber(a.u)),
  taskTake: money(
    ['seaFights'],
    (a) =>
      typeof a?.o === 'string' &&
      JOB_ID_RE.test(a.o) &&
      whole(a.k, 0, 3) &&
      whole(a.p, 0, 1_000_000) &&
      whole(a.d, 1, 5) &&
      whole(a.x, -100_000, 100_000) &&
      whole(a.y, -100_000, 100_000) &&
      whole(a.c, -1, 63),
  ),
  taskStudy: money(['seaFights'], (a) => typeof a?.o === 'string' && JOB_ID_RE.test(a.o) && whole(a.s, 0, 0xffffffff)),
  taskHaul: money(['seaFights'], (a) => typeof a?.o === 'string' && JOB_ID_RE.test(a.o)),
  taskDrop: money(['seaFights'], (a) => typeof a?.o === 'string' && JOB_ID_RE.test(a.o)),
  // a guild's walk-in join where the server holds the guilds (systems/guildActs.js): `f` the guild's faction
  guildJoin: Object.freeze({
    keys: Object.freeze(['guildMemberships', 'factionRep']),
    ok: (/** @type {any} */ a) => whole(a?.f, 0, 100_000),
  }),
  // its rank review at the hall: `c` the page's ceiling, `w` a promotion unwaited, `o` what the Roll owes the guild
  guildReview: Object.freeze({
    keys: Object.freeze(['guildMemberships', 'factionRep']),
    ok: (/** @type {any} */ a) =>
      whole(a?.f, 0, 100_000) &&
      (a.c === undefined || whole(a.c, 0, 9)) &&
      (a.w === 0 || a.w === 1) &&
      (a.o === undefined || whole(a.o, 0, 200)),
  }),
  // the crafts the page once rolled: `u` the piece by its id (a salvage's pieces), `x` a line or a socket, `g` a gem,
  // `t` and `w` a fletching's wood by its template and the list it lies in
  hone: craft((a) => uidOk(a?.u) && whole(a.x, 0, CRAFT_LINES_MOST)),
  reforge: craft((a) => uidOk(a?.u) && whole(a.x, 0, CRAFT_LINES_MOST)),
  imbue: craft((a) => uidOk(a?.u)),
  gemSet: craft((a) => uidOk(a?.u) && gemWord(a.g) && socketOk(a.x)),
  gemUnset: craft((a) => uidOk(a?.u) && socketOk(a.x)),
  gemExtract: craft((a) => uidOk(a?.u) && socketOk(a.x)),
  curseLift: craft((a) => uidOk(a?.u)),
  salvage: craft((a) => pieceIds(a?.u)),
  fletch: craft((a) => whole(a?.t, 0, 0xffff) && (a.w === 'i' || a.w === 'w' || a.w === 'b')),
  // the Item Maker's enchant: the piece, the picks, a new name, the rank's share off and the page's classic minute
  enchant: craft(
    (a) =>
      enchantPiece(a) &&
      enchantPicks(a.e) &&
      makerName(a.nm) &&
      enchantShare(a.d) &&
      (a.m === undefined || whole(a.m, 0, 2 ** 40)),
    [],
    ENCHANT_FRAME_MAX,
  ),
  // the classic potion maker's mix, its cauldron; a raw food cooked at a fire, by its template, group, stage and list
  potionMix: craft((a) => cauldronOk(a?.c)),
  cook: craft(
    (a) =>
      whole(a?.t, 0, 0xffff) &&
      typeof a.g === 'string' &&
      /^[A-Za-z0-9]{1,32}$/.test(a.g) &&
      whole(a.s, 0, 9) &&
      (a.w === 'i' || a.w === 'b'),
  ),
  // a Legendary destroyed for one imprint of its power, by its id; the imprint: the Rare by its id, `x` the Legendary
  // record whose power it takes for one imprint held
  imprintGain: craft((a) => uidOk(a?.u), ['imprintCharges']),
  imprint: craft(
    (a) => uidOk(a?.u) && typeof a.x === 'string' && /^[a-z0-9][a-z0-9-]{0,63}$/.test(a.x),
    ['imprintCharges'],
  ),
  // a card pack bought at a tavern, `q` the counter's quality; a pack opened off a list (systems/card/cardPackActs.js)
  cardPackBuy: craft((a) => whole(a?.q, 0, 20)),
  // Portal Stones bought of a shop's keeper for Welkynd Shards: `n` how many (systems/portalActs.js)
  portalBuy: craft((a) => whole(a?.n, 1, 999)),
  cardPackOpen: craft((a) => a?.w === 'i' || a?.w === 'w' || a?.w === 'b'),
  // a Profession Scroll taken for read `w`, whose voucher the home signs, and given back on the service's refusal `sig`
  profScroll: craft((a) => SCROLL_READ_ID_RE.test(a?.w)),
  profScrollBack: craft((a) => SCROLL_READ_ID_RE.test(a?.w) && SCROLL_SIG_RE.test(a.sig)),
  // a Mastery Scroll read on mastered skill `id`: `n` the levels the page's plan takes back and `s` the attribute points
  // given back for them, which the rule checks against its own plan (systems/scrolls/masteryScroll.js)
  masteryScroll: craft(
    (a) => skillSlot(a?.id) && whole(a.n, 0, MASTERY_LEVELS_MOST) && spread(a.s, MASTERY_GIVE_BACK_MOST),
    [
      'masteredSkills',
      'skills',
      'skillUses',
      'skillProgress',
      'arcanePath',
      'martialPath',
      'level',
      'stats',
      'maxHealth',
      'currentLevelUpSkillSum',
    ],
  ),
  // the court where the server holds the legal standing (systems/courtActs.js): the arrest, and the plea `p` (0 guilty,
  // 1 debate, 2 lie); the rest is the home's word
  arrest: money(['legalRep'], (a) => lawSaid(a), ACT_FRAME_MAX),
  plea: money(['legalRep'], (a) => (a?.p === 0 || a?.p === 1 || a?.p === 2) && lawSaid(a), ACT_FRAME_MAX),
  // the law's answers outside the court (systems/lawActs.js): the watch's fine, a temple's penance and its pardon
  lawFine: money(['legalRep'], (a) => lawSaid(a), ACT_FRAME_MAX),
  penance: money(['legalRep'], (a) => lawSaid(a), ACT_FRAME_MAX),
  pardon: money(['legalRep'], (a) => lawSaid(a), ACT_FRAME_MAX),
});
/** The crafts: their pieces move in the judge's answer (`pc`), which the home lays on its save at once. */
export const CRAFT_KINDS = Object.freeze([
  'hone',
  'reforge',
  'imbue',
  'gemSet',
  'gemUnset',
  'gemExtract',
  'curseLift',
  'salvage',
  'fletch',
  'enchant',
  'chartRead',
  'cacheRaise',
  'seaShot',
  'seaTake',
  'seaCask',
  'potionMix',
  'cook',
  'imprintGain',
  'imprint',
  'cardPackBuy',
  'cardPackOpen',
  'portalBuy',
  'profScroll',
  'profScrollBack',
  'masteryScroll',
]);
/** Whether act `k` is a craft. @param {string} k */
export const craftKind = (k) => CRAFT_KINDS.includes(k);
/** Whether act `k`'s answer carries the pieces it moved: a craft's, and a counter's identification, whose pieces are
 *  known after it (tradeActs.js). @param {string} k */
export const piecesAnswered = (k) => craftKind(k) || k === 'identify';
/** The money acts: their gold goes by the home's numbered change, each asked once by its id. */
export const MONEY_KINDS = Object.freeze(Object.keys(ACT_KINDS).filter((k) => ACT_KINDS[k].gold === true));
/** Whether act `k` moves gold. @param {string} k */
export const goldKind = (k) => Object.hasOwn(ACT_KINDS, k) && ACT_KINDS[k].gold === true;
/** Whether the home works act `k` out itself (server/src/stationActs.js, journeyBack.js), with no judge. @param {string} k */
export const homeKind = (k) => Object.hasOwn(ACT_KINDS, k) && ACT_KINDS[k].home === true;
/**
 * Where each act with a place is asked, by the seats the relay told the home (server/src/homeSeats.js actSeatOf):
 * `town` a town or a building in one, `building` a building, `indoors` a building or a dungeon, `street` a town, a
 * building or the road's world cell, `any` a place or the road's world cell, `station` a building, none, or a ship's
 * cell at sea, as a home's station stands in rooms the relay never seats. The home hands the judge the seat it read
 * (`at`), never the page's word. A town's street is a world cell, so the watch's acts and a yard's mend take `street`.
 * @type {Readonly<Record<string, 'town' | 'building' | 'indoors' | 'street' | 'any' | 'station'>>}
 */
export const SEAT_OF = Object.freeze({
  shipBuy: 'town',
  shipSell: 'town',
  train: 'building',
  spellBuy: 'building',
  // the Spell Maker stands in the Mages Guild, and a home's or a caravan's spellmaking station opens it too
  spellMake: 'station',
  journey: 'any',
  journeyBack: 'any',
  summon: 'indoors',
  donate: 'building',
  repair: 'building',
  identify: 'building',
  wagonMend: 'street',
  shipyardBuy: 'any',
  shipRefit: 'any',
  shipyardSell: 'any',
  admiraltyCarrack: 'any',
  cargoBuy: 'any',
  cargoSell: 'any',
  crewBuy: 'any',
  crewSell: 'any',
  jobTake: 'any',
  jobDone: 'any',
  seaMeet: 'any',
  seaShot: 'any',
  seaTake: 'any',
  seaCask: 'any',
  seaClaim: 'any',
  taskTake: 'any',
  taskStudy: 'any',
  taskHaul: 'any',
  taskDrop: 'any',
  guildJoin: 'building',
  guildReview: 'building',
  arrest: 'street',
  plea: 'street',
  lawFine: 'street',
  penance: 'building',
  pardon: 'building',
  rentRoom: 'building',
  cardPackBuy: 'building',
  portalBuy: 'building',
  // the Reforge's paid works are the Mages Guild's, and a curse is lifted at a temple
  hone: 'building',
  reforge: 'building',
  imbue: 'building',
  gemExtract: 'building',
  curseLift: 'building',
  // the Item Maker stands in the Mages Guild, and a home's or a caravan's enchanting station opens it too
  enchant: 'station',
  imprintGain: 'building',
  imprint: 'building',
  // an account's acts are a bank's: its rule reads the building and its region (bankActs.js)
  deposit: 'building',
  withdraw: 'building',
  depositLetters: 'building',
  letter: 'building',
  repay: 'building',
  borrow: 'building',
});
/** Whether act `k` may be seated in the road's cell: the page says its place to the relay before it asks, and names
 *  the map pixel it stands on (`o`), as a cell spans many places. @param {string} k */
export const cellSeated = (k) => SEAT_OF[k] === 'any' || SEAT_OF[k] === 'street';
/** The longest frame act `k` may send. @param {string} k */
export const actFrameMax = (k) => (Object.hasOwn(ACT_KINDS, k) ? (ACT_KINDS[k].frame ?? ACT_FRAME_MAX) : ACT_FRAME_MAX);
/** The acts whose answer the page writes before it shows anything: their words are made from what the answer moved. */
export const SET_FIRST = Object.freeze(['raise', 'train', 'lesson']);
/** The acts the mentor's level goes with (`u`): the page names its room with them, as with a checkpoint. */
export const PUPIL_ACTS = Object.freeze(['train', 'lesson']);

/** The home's ask at a checkout: every server field, as this build's restore and save write them. */
export const BOOT_KIND = 'boot';
/** The home's ask of a regard it heard, never the page's: a quest's success, as `{ q }` its questor's faction. */
export const STANDING_KIND = 'standing';
/** The home's ask of the legal standing a cause the server knows moves, never the page's: a quest's line, a bounty
 *  contract, a raid's cleanse, a loan's default (game-server/src/legalStood.js). */
export const LEGAL_KIND = 'legal';
/** Acts a character may ask in a minute; past it the home answers `busy`. */
export const ACTS_PER_MINUTE = 30;
/** The home's short answers that say an act was not kept: nothing changed, and the page may ask again. A judge's own
 *  refusal is words, and final. `unkept` answers a page that lost an act's answer and asks whether the home kept it.
 *  `unlanded` is the page's own: an act that reads the uses found no checkpoint of the save it asks on. */
export const ACT_NOT_KEPT = Object.freeze([
  'hello',
  'shape',
  'held',
  'leaving',
  'busy',
  'judge',
  'error',
  'save',
  'size',
  'unkept',
  'unlanded',
  'again',
  'sheet',
]);
/** Of those, the ones the page asks again on its own, after a backoff: they can change by the next ask. A frame, a save
 *  or a size the home refused is refused again, and the save goes whole with each ask. `sheet` is a judge's thread that
 *  has held no chapter sheet yet (systems/chapterAct.js). */
export const ACT_ASK_AGAIN = Object.freeze(['hello', 'held', 'leaving', 'busy', 'judge', 'unlanded', 'again', 'sheet']);
/** The page's mark on its acts: the home answers an act again only to the page that asked it. */
export const ACT_MARK_RE = /^[0-9a-f]{16}$/;
/** How long the home waits for the judge before it refuses the act. */
export const JUDGE_WAIT_MS = 4_000;
/** The header that carries the judge's key, from the relay to the game server. */
export const JUDGE_KEY_HEADER = 'x-dfo-judge-key';
/** The judge's path on the game server's internal port. */
export const JUDGE_PATH = '/v1/judge';
/** The judge's bound on a request's body: a save at its largest, and the act around it. */
export const JUDGE_BODY_MAX = REALM_TEXT_MAX_BYTES + 4096;

/** Whether `m` is an act this file knows, with arguments of the right shape. @param {any} m */
export const actValid = (m) =>
  !!m && typeof m.k === 'string' && Object.hasOwn(ACT_KINDS, m.k) && ACT_KINDS[m.k].ok(m.a ?? {});

/** The page fields any held group may make the server's (ownedFields.js OWN_HELD_GROUPS). */
const GROUP_FIELDS = Object.freeze(Object.values(OWN_HELD_GROUPS).flat());
/** `set` without a group's page field the home holds not now: the judge's word on it is let go. @param {unknown} set */
const heldOnly = (set) =>
  set && typeof set === 'object' && !Array.isArray(set)
    ? Object.fromEntries(
        Object.entries(set).filter(
          ([key]) => heldPageField(key) || Object.hasOwn(SERVER_FIELDS, key) || !GROUP_FIELDS.includes(key),
        ),
      )
    : set;
/**
 * The fields of a judge's answer that act `k` may change, or null when the answer names another or holds a value
 * outside its field's bounds (saveOwners.js FIELD_LAWS): such a judge is not believed at all. A boot keeps the `act`
 * fields and the book. The page's restore moves the others with page fields (a gift's marker with its item), and their
 * rules take the page's word. @param {string} k @param {unknown} set
 */
export function actSetOf(k, set) {
  set = heldOnly(set);
  const s = serverSetOf(set);
  if (!s) return null;
  const kept = keptOf(k, s);
  return kept && lawfulSet(kept) ? kept : null;
}

/** The fields of `s` act `k` keeps, or null. @param {string} k @param {Record<string, unknown>} s */
function keptOf(k, s) {
  if (k === BOOT_KIND)
    return Object.fromEntries(Object.entries(s).filter(([key]) => ruleOf(key) === 'act' || ruleOf(key) === 'book'));
  // an initiation's join the home asks the judge of keeps the memberships beside the faction store (guildActs.js)
  if (k === STANDING_KIND && heldPageField('guildMemberships') && s.guildMemberships !== undefined)
    return heldPageField('factionRep') &&
      Object.keys(s).every((key) => key === 'factionRep' || key === 'guildMemberships')
      ? s
      : null;
  // a regard the home asks the judge of itself keeps the faction store alone, where the guilds are held
  if (k === STANDING_KIND)
    return heldPageField('factionRep') && Object.keys(s).every((key) => key === 'factionRep') ? s : null;
  // and one of the legal standing keeps it alone, where the law is held
  if (k === LEGAL_KIND)
    return heldPageField('legalRep') && Object.keys(s).every((key) => key === 'legalRep') ? s : null;
  if (!Object.hasOwn(ACT_KINDS, k)) return null;
  const keys = ACT_KINDS[k].keys;
  // a held group's page fields are the server's while it holds them (saveOwners.js holdPageFields)
  if (
    Object.keys(s).every(
      (key) => keys.includes(key) && (heldPageField(key) || Object.hasOwn(SERVER_FIELDS, key) || slotField(key)),
    )
  )
    return s;
  return Object.keys(s).every((key) => keys.includes(key) && (Object.hasOwn(SERVER_FIELDS, key) || slotField(key)))
    ? s
    : null;
}
