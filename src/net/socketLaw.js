// @ts-check
// The law of a crafted socket: how many sockets each kind of gear can have, what the try for each one asks, its odds and
// what a failed try adds to the next, and the six Socket Kits that each hold one try. The account service decides a try
// by it, the judge lays the answer on the piece by it, and the bench draws it. Pure, and a leaf: the recipes and the
// item law read it too.
import { ALL_GEM_IDS, gemGrade } from '../systems/loot/gemGrades.js';
import { GEM_PICTURE_ARCHIVE, socketKitPictureRecord } from '../systems/loot/gemPicture.js';

/** The kinds of gear a socket is made in, as a try and a kit name them. */
export const SOCKET_GEAR = Object.freeze(['weapon', 'armour', 'accessory']);
/** @typedef {'weapon'|'armour'|'accessory'} SocketGear */

/** The Stores' key of Arcane Essence, spelled here so this law stays a leaf (net/professionLaw.js ARCANE_ESSENCE). */
const ESSENCE = 'essence:arcane';
/** The Stores' key of Brass, the fittings a socket is held in. */
const BRASS = 'metal:brass';
/** The tier 6 ores. A weapon's third socket uses one of them, whichever the player picks. */
export const SOCKET_ORES = Object.freeze(['ore:adamantium', 'ore:ebony', 'ore:orichalcum']);

/**
 * What a try for one socket asks. `rank` opens it; `odds` is the first try's chance in percent and `more` what each
 * failed try adds; `xp` is paid whether it works or fails; `grade` is the ordinary gem's; `ore` says it uses one of
 * SOCKET_ORES.
 * @typedef {{ rank: number, odds: number, more: number, xp: number, grade: string,
 *   ore: boolean, metal: string, goods: readonly { key: string, n: number }[] }} SocketTry
 */
/** @returns {Readonly<SocketTry>} */
const socketTry = (
  /** @type {Omit<SocketTry, 'metal'|'goods'|'ore'> & { metal: string, metals: number, brass: number, essence?: number, ore?: boolean }} */
  { rank, odds, more, xp, grade, metal, metals, brass, essence = 0, ore = false },
) =>
  Object.freeze({
    rank,
    odds,
    more,
    xp,
    grade,
    ore,
    metal,
    goods: Object.freeze([
      Object.freeze({ key: metal, n: metals }),
      Object.freeze({ key: BRASS, n: brass }),
      ...(essence ? [Object.freeze({ key: ESSENCE, n: essence })] : []),
    ]),
  });

const FIRST = socketTry({
  rank: 10,
  odds: 40,
  more: 5,
  xp: 20,
  grade: 'chipped',
  metal: 'metal:silver',
  metals: 3,
  brass: 1,
});
const SECOND = socketTry({
  rank: 40,
  odds: 10,
  more: 2,
  xp: 60,
  grade: 'plain',
  metal: 'metal:gold',
  metals: 3,
  brass: 2,
  essence: 50,
});
const THIRD = socketTry({
  rank: 70,
  odds: 2,
  more: 0.5,
  xp: 120,
  grade: 'flawless',
  metal: 'metal:platinum',
  metals: 3,
  brass: 2,
  essence: 100,
  ore: true,
});
const JEWEL = socketTry({
  rank: 25,
  odds: 25,
  more: 3,
  xp: 60,
  grade: 'plain',
  metal: 'metal:gold',
  metals: 2,
  brass: 1,
});

/** The tries of each kind of gear, in the sockets' order: as many as the gear can have sockets.
 *  @type {Readonly<Record<SocketGear, readonly Readonly<SocketTry>[]>>} */
export const SOCKET_TRIES = Object.freeze({
  weapon: Object.freeze([FIRST, SECOND, THIRD]),
  armour: Object.freeze([FIRST, SECOND]),
  accessory: Object.freeze([JEWEL]),
});

/** The share of the odds, and of what a failed try adds, on gear that is hard to work: a Masterwork and a
 *  Master's work. */
export const HARD_SOCKET_SHARE = 0.5;
/** A chance no try can fail at, in percent. */
const CERTAIN = 100;

/**
 * The try for socket `nth` (from 1) of a kind of gear, or null where the gear has no such socket.
 * @param {unknown} gear @param {unknown} nth
 */
export const socketTryOf = (gear, nth) =>
  SOCKET_GEAR.includes(/** @type {string} */ (gear)) && Number.isSafeInteger(nth)
    ? (SOCKET_TRIES[/** @type {SocketGear} */ (gear)][/** @type {number} */ (nth) - 1] ?? null)
    : null;

/** What one failed try adds to the next, in percent. @param {Readonly<SocketTry>} attempt @param {boolean} isHard */
export const socketMore = (attempt, isHard) => attempt.more * (isHard ? HARD_SOCKET_SHARE : 1);

/**
 * A try's chance, in percent, after `fails` failed tries on that socket.
 * @param {Readonly<SocketTry>} attempt @param {number} fails @param {boolean} isHard
 */
export const socketOdds = (attempt, fails, isHard) =>
  Math.min(CERTAIN, attempt.odds * (isHard ? HARD_SOCKET_SHARE : 1) + socketMore(attempt, isHard) * fails);

/** The most failed tries a socket can have: the next try after them is certain.
 *  @param {Readonly<SocketTry>} attempt @param {boolean} isHard */
export const socketFailsMost = (attempt, isHard) =>
  Math.ceil((CERTAIN - socketOdds(attempt, 0, isHard)) / socketMore(attempt, isHard));

/**
 * How many tries the socket takes on average from here, worked out from the chance of each one.
 * @param {Readonly<SocketTry>} attempt @param {number} fails @param {boolean} isHard
 */
export function socketAverageTries(attempt, fails, isHard) {
  const certainAfter = Math.max(fails, socketFailsMost(attempt, isHard));
  let stillTrying = 1;
  let tries = 0;
  for (let failed = fails; failed <= certainAfter; failed++) {
    tries += stillTrying;
    stillTrying *= 1 - socketOdds(attempt, failed, isHard) / CERTAIN;
  }
  return tries;
}

/** The ordinary gems a try may use, one of each kind at its grade, by their ids: none for no try.
 *  @param {Readonly<SocketTry>|null|undefined} attempt */
export const socketGemIds = (attempt) => (attempt ? ALL_GEM_IDS.filter((id) => gemGrade(id) === attempt.grade) : []);

/**
 * What a try spends, each a Stores key and a count: its metal, its Brass, its Essence, the gem the player picked and, for a weapon's
 * third socket, the ore. Null where the gem or the ore is not one the try takes.
 * @param {Readonly<SocketTry>} attempt @param {unknown} gem the gem's id @param {unknown} ore the ore's key, null for a try that asks none
 * @returns {{ key: string, n: number }[] | null}
 */
export function socketGoods(attempt, gem, ore) {
  if (typeof gem !== 'string' || !socketGemIds(attempt).includes(gem)) return null;
  if (attempt.ore ? typeof ore !== 'string' || !SOCKET_ORES.includes(ore) : ore != null) return null;
  return [...attempt.goods, ...(attempt.ore ? [{ key: String(ore), n: 1 }] : []), { key: `gem:${gem}`, n: 1 }];
}

// ── The Socket Kits ──────────────────────────────────────────────────

/** The first of the six templates, after the Unknown Gems' (net/unknownGemLaw.js). */
export const SOCKET_KIT_TEMPLATE_BASE = 1936;
/** The most kits one press of the bench makes. */
export const SOCKET_KITS_A_PRESS = 10;
/** @typedef {Readonly<{ id: string, product: string, gear: SocketGear, nth: number, templateIndex: number, name: string, attempt: Readonly<SocketTry> }>} SocketKit */

/** Each kit's name, by its recipe's id. */
const KIT_NAMES = Object.freeze({
  'socket-kit-weapon:silver': 'First Socket Kit (Weapon)',
  'socket-kit-weapon:gold': 'Second Socket Kit (Weapon)',
  'socket-kit-weapon:platinum': 'Third Socket Kit (Weapon)',
  'socket-kit-armour:silver': 'First Socket Kit (Armor)',
  'socket-kit-armour:gold': 'Second Socket Kit (Armor)',
  'socket-kit-accessory:gold': 'First Socket Kit (Accessory)',
});

/** The six kits, one for each try: the recipe's id, the gear and the socket it is for, and its item's template.
 *  @type {readonly SocketKit[]} */
export const SOCKET_KITS = Object.freeze(
  SOCKET_GEAR.flatMap((gear) =>
    SOCKET_TRIES[/** @type {SocketGear} */ (gear)].map((attempt, at) => ({ gear, nth: at + 1, attempt })),
  ).map(({ gear, nth, attempt }, index) => {
    const product = `socket-kit-${gear}`;
    const id = `${product}:${attempt.metal.slice('metal:'.length)}`;
    return Object.freeze({
      id,
      product,
      gear: /** @type {SocketGear} */ (gear),
      nth,
      templateIndex: SOCKET_KIT_TEMPLATE_BASE + index,
      name: KIT_NAMES[/** @type {keyof typeof KIT_NAMES} */ (id)],
      attempt,
    });
  }),
);

/** The six kits as items: no weight, no price, no stack, and too rare for a shelf or a chest to roll. */
export const SOCKET_KIT_ROWS = Object.freeze(
  SOCKET_KITS.map(({ templateIndex, name, nth }) =>
    Object.freeze({
      index: templateIndex,
      name,
      baseWeight: 0,
      hitPoints: 1,
      basePrice: 0,
      enchantmentPoints: 0,
      rarity: 20,
      isIngredient: false,
      stackable: false,
      worldTextureArchive: GEM_PICTURE_ARCHIVE,
      worldTextureRecord: socketKitPictureRecord(nth),
    }),
  ),
);

/** A kit by its recipe's id, or null. @param {unknown} id */
export const socketKitById = (id) => SOCKET_KITS.find((kit) => kit.id === id) ?? null;
/** The kit an item is, or null for any other item. @param {any} item */
export const socketKitOf = (item) => SOCKET_KITS.find((kit) => kit.templateIndex === item?.templateIndex) ?? null;
/** The kit that holds the try for socket `nth` of a kind of gear, or null. @param {unknown} gear @param {unknown} nth */
export const socketKitFor = (gear, nth) => SOCKET_KITS.find((kit) => kit.gear === gear && kit.nth === nth) ?? null;
