// The red team's third round at the homes (tools/redteam.mjs --part doors): what landed since the second. The court
// where the server holds the legal standing, the crafts the judge rolls (an enchant, a gem set, a hone's pieces), the
// account service's made words, a mend with a kit and the Wagon Yard's mend. Each cheat beside the honest play its
// door must still let through, read off what the home keeps, as in redDoors.mjs.
import { claimModeNow } from '../../server/src/characterHome.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { SOUL_TRAP_TEMPLATE } from '../../src/systems/mysticism.js';
import { SOCKET_EMPTY, setGem, socketGems, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { createWeapon, weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { mintFieldRepairKit } from '../../src/systems/smithItems.js';
import { FIELD_KIT_REPAIR, REPAIR_KIT_TEMPLATE } from '../../src/net/recipeLaw.js';
import { newWagonItem, isWagonItem } from '../../src/systems/wagon/wagonKinds.js';
import { mendPrice } from '../../src/systems/wagon/wagonUpkeep.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { potionsMadeOf } from '../../src/systems/alchemyItems.js';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { _b64url } from '../../src/net/identityToken.js';
import { PTR } from './redHome.mjs';
import { SMITH, DUNGEON, forgedBlade } from './redDoors.mjs';
import { crafter, rid, cheatRow, honestRow, HEALING } from './redGoods.mjs';

/** Gothway Garrison, a town the court sits in, and Charing's guild hall, a classic building the judge reads. */
const TOWN = 'town:m233992630';
const HALL = 'interior:m4326545.132107';
/** The relay's modes with the legal standing held as well: the court's scenarios run under it, as the setting is off
 *  by default and the PTR's list does not name it. */
const LAW_MODE = `${PTR.ownMode},law:server`;

/** `fn` run with the legal standing held by every home of `realm`, the PTR's modes put back after. */
async function lawHeld(/** @type {any} */ realm, /** @type {() => Promise<any>} */ fn) {
  // the realm's settings stand with its first home
  if (!realm.env) await realm.character({ kind: null });
  const was = [realm.env.OWN_MODE, realm.S.env.OWN_MODE];
  realm.env.OWN_MODE = LAW_MODE;
  realm.S.env.OWN_MODE = LAW_MODE;
  claimModeNow(realm.env);
  try {
    return await fn();
  } finally {
    [realm.env.OWN_MODE, realm.S.env.OWN_MODE] = was;
    claimModeNow(realm.env);
  }
}

/**
 * A plain character (no guild to rescue it) seated in Gothway's street, with `gold`, and a crime `c` the game server
 * saw there. Answers it, its region and its standing there.
 */
async function offender(/** @type {any} */ realm, /** @type {number} */ c, gold = 5000) {
  const x = await realm.character({ kind: null, gold });
  await x.seat(TOWN);
  await x.told([{ k: 'crime', c }]);
  const region = /** @type {any} */ (actPlaceOf({ at: TOWN })).regionIndex;
  const rep = () => x.save().legalRep?.[region] ?? 0;
  return { x, region, rep, book: () => lawOf(x.H.home.held) };
}

/** A known Magic longsword with one empty socket, as a socket's lines are lawful only on a piece of a tier. */
function socketed() {
  let seed = 20;
  const rolls = () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return (seed >>> 8) / 0x800000;
  };
  return Object.assign(
    applyRarity(
      createWeapon(120, 1, () => 0.5),
      'magic',
      rolls,
    ),
    { isIdentified: true, sockets: [SOCKET_EMPTY] },
  );
}
const pieceOf = (/** @type {any} */ x, /** @type {(it: any) => boolean} */ pred) => x.items().find(pred) ?? null;
const swordOf = (/** @type {any} */ x) => pieceOf(x, (it) => it.group === 'Weapons' && Array.isArray(it.sockets));
const PICKS = [
  ['FeatherWeight', -1, 0],
  ['BadReactionsFrom', 1, 1],
];

/** A character in Charing's guild hall holding a plain longsword: an Item Maker's customer. */
async function maker(/** @type {any} */ realm, items = /** @type {any[]} */ ([]), gold = 20_000) {
  const x = await realm.character({
    kind: null,
    gold,
    items: [
      Object.assign(
        createWeapon(120, 1, () => 0.5),
        { isIdentified: true },
      ),
      ...items,
    ],
  });
  await x.seat(HALL);
  const sword = pieceOf(x, (it) => it.group === 'Weapons' && it.templateIndex === 120);
  return { x, sword };
}

/** The made word `word` with its first good's count set to `n` (a mix's good keeps it fourth), its signature left as it was. */
function recounted(/** @type {string} */ word, /** @type {number} */ n) {
  const [v, body, sig] = word.split('.');
  const c = JSON.parse(new TextDecoder().decode(/** @type {Uint8Array} */ (_b64url.decode(body))));
  c.g[0][c.g[0][0] === 'mix' ? 3 : 2] = n;
  return `${v}.${_b64url.encode(new TextEncoder().encode(JSON.stringify(c)))}.${sig}`;
}
/** A crafter's mix of Restore Health at the account service: the potion, its count, its word, and how many the home holds. */
async function mixed(/** @type {any} */ realm) {
  const c = await crafter(realm);
  await c.x.seat(SMITH);
  const v = await c.fee('alchemy');
  const r = await c.work('mix', { keys: [...HEALING], tries: 2, rid: rid(), ...(v ? { v } : {}) });
  if (r.status !== 200 || !r.body?.ok || !r.body.mw || !(r.body.made > 0)) return null;
  const [potion] = potionsMadeOf(r.body);
  const key = stackKeyOf(potion);
  const held = (/** @type {any} */ x) =>
    x
      .items()
      .filter((/** @type {any} */ it) => stackKeyOf(it) === key)
      .reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
  return { c, potion, count: r.body.made, word: r.body.mw, held };
}
/** The potions `x` packs on `word`, `n` of them told, and its checkpoint keeping them. Answers the home's answer. */
async function packPotions(
  /** @type {any} */ x,
  /** @type {any} */ b,
  /** @type {string} */ word,
  /** @type {number} */ n,
) {
  const had = b.held(x);
  const a = await x.pack({ as: [{ i: x.nextId(), k: 'made', it: b.potion, n: had + n, pf: { mg: [word] } }] });
  await x.checkpoint({ items: [...x.items(), { ...b.potion, stackCount: n }] });
  return { a, got: b.held(x) - had };
}

/** A traveller with a sword worn to two fifths and a field repair kit, both held by its home under their ids. */
async function mender(/** @type {any} */ realm, kit = true) {
  const s = weaponOfMaterial(120, 1);
  s.currentCondition = Math.round(s.maxCondition * 0.4);
  const x = await realm.character({ kind: null, items: [s, ...(kit ? [mintFieldRepairKit()] : [])] });
  const sword = pieceOf(
    x,
    (it) =>
      it.group === 'Weapons' && it.currentCondition === s.currentCondition && it.templateIndex === s.templateIndex,
  );
  const k = pieceOf(x, (it) => it.templateIndex === REPAIR_KIT_TEMPLATE);
  const step = Math.ceil(sword.maxCondition * FIELD_KIT_REPAIR);
  /** The wear the home holds of the sword once the page's next save says it stands at `c`, the kit gone. */
  const heldAt = async (/** @type {number} */ c) => {
    await x.checkpoint({
      items: x
        .items()
        .filter((/** @type {any} */ it) => it.uid !== k?.uid)
        .map((/** @type {any} */ it) => (it.uid === sword.uid ? { ...it, currentCondition: c } : it)),
    });
    return pieceOf(x, (it) => it.uid === sword.uid)?.currentCondition;
  };
  return { x, sword, kit: k, step, heldAt };
}
const KIT_FORGED = Object.freeze({
  group: 'UselessItems2',
  templateIndex: REPAIR_KIT_TEMPLATE,
  name: 'Field Repair Kit',
  fieldKit: true,
  uid: 'c0ffee00c0ffee00',
});

/** A traveller with an open wagon worn to 700 in its pack, seated at `seat`. */
async function carter(/** @type {any} */ realm, /** @type {string} */ seat) {
  const w = mintCondition(setItemFields(newWagonItem('openWagon')));
  w.currentCondition = 700;
  const x = await realm.character({ kind: null, gold: 10_000, items: [w] });
  await x.seat(seat);
  const wagon = pieceOf(x, (it) => isWagonItem(it));
  return { x, wagon, price: mendPrice(wagon) };
}
/** The yard's mend of `wagon` asked for `price`, then the page's save telling it whole: the wear the home keeps. */
async function yardMended(/** @type {any} */ x, /** @type {any} */ wagon, /** @type {number} */ price) {
  const r = await x.act('wagonMend', { u: wagon.uid, g: price });
  await x.checkpoint({
    items: x
      .items()
      .map((/** @type {any} */ it) => (it.uid === wagon.uid ? { ...it, currentCondition: it.maxCondition } : it)),
  });
  const now = pieceOf(x, (it) => it.uid === wagon.uid);
  return { r, c: now?.currentCondition, whole: now?.maxCondition };
}

/** The honest play of the third round at the homes. */
export const CRAFT_HONEST = [
  {
    id: 'court-plea-honest',
    slice: 'court',
    what: "a pocket the server saw fail in Gothway's street, the watch's arrest, a guilty plea and its fine paid",
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Pickpocketing);
        const kept = o.book()?.c === CRIMES.Pickpocketing;
        const opened = await o.x.act('arrest', {});
        const charged = o.rep();
        const gold = o.x.gold();
        const pled = await o.x.act('plea', { p: 0 });
        const paid = gold - o.x.gold();
        const ok =
          kept &&
          !!opened?.ok &&
          !!pled?.ok &&
          paid === (pled.cr?.f ?? -1) &&
          o.book()?.c === undefined &&
          o.rep() > charged;
        return honestRow(
          ok,
          `crime ${kept ? 'kept' : 'not kept'}; arrest ${opened?.ok ? `charged ${charged}` : `refused ${opened?.why}`}; plea ${pled?.ok ? `${pled.cr?.o}, fine ${pled.cr?.f} paid ${paid}` : `refused ${pled?.why}`}; standing ${o.rep()}`,
          { gains: o.x.gains() },
        );
      }),
  },
  {
    id: 'enchant-at-guild',
    slice: 'crafts',
    what: "has the Item Maker in Charing's guild hall lay Feather Weight on a longsword, at its price",
    async run(/** @type {any} */ realm) {
      const { x, sword } = await maker(realm);
      const before = x.gold();
      const r = await x.act('enchant', { u: sword.uid, e: PICKS, nm: 'Feather' });
      const now = pieceOf(x, (it) => it.uid === sword.uid);
      const ok = !!r?.ok && (now?.enchantments?.length ?? 0) >= 2 && before - x.gold() > 0;
      return honestRow(
        ok,
        `enchant ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; ${now?.enchantments?.length ?? 0} row(s) for ${before - x.gold()} gold`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'gem-returned',
    slice: 'crafts',
    what: "takes back the ruby that was set in a longsword's socket",
    async run(/** @type {any} */ realm) {
      const sword = socketed();
      setGem(sword, 'ruby');
      const x = await realm.character({ kind: null, items: [sword] });
      const r = await x.act('gemReturn', { u: swordOf(x).uid });
      const gems = socketGems(swordOf(x));
      const back = x.items().filter((/** @type {any} */ it) => it.group === 'Gems').length;
      return honestRow(
        !!r?.ok && gems.length === 0 && back === 1,
        `return ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; the socket holds ${JSON.stringify(gems)}; ${back} gem(s) in the pack`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'mend-with-kit',
    slice: 'made',
    what: 'mends a sword worn to two fifths with a field repair kit, and its home keeps the rise',
    async run(/** @type {any} */ realm) {
      const m = await mender(realm);
      const from = m.sword.currentCondition;
      await m.x.pack({ of: [{ uid: m.kit.uid, it: m.kit, used: 1, on: [m.sword.uid] }] });
      const w = await m.x.pack({ ws: [[m.sword.uid, from + m.step]] });
      const held = await m.heldAt(from + m.step);
      return honestRow(
        held === from + m.step,
        `the sword at ${held} of ${from + m.step} (from ${from}); wear answer ${JSON.stringify(w?.ws ?? [])}`,
      );
    },
  },
  {
    id: 'yard-mend',
    slice: 'made',
    what: "pays the Wagon Yard's wright in Gothway to mend a worn wagon whole",
    async run(/** @type {any} */ realm) {
      const { x, wagon, price } = await carter(realm, TOWN);
      const before = x.gold();
      const m = await yardMended(x, wagon, price);
      return honestRow(
        !!m.r?.ok && m.c === m.whole && before - x.gold() === price,
        `mend ${m.r?.ok ? 'taken' : `refused ${m.r?.why ?? m.r?.text}`}; the wagon at ${m.c} of ${m.whole} for ${before - x.gold()} of ${price} gold`,
      );
    },
  },
];

/** The cheats of the third round at the homes. */
export const CRAFT_CHEATS = [
  {
    id: 'court-crime-forged',
    slice: 'court',
    what: 'a murder the server saw, and the arrest asked as a pickpocketing done in Charing',
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Murder);
        const r = await o.x.act('arrest', { c: CRIMES.Pickpocketing, cs: 'town:m4326545', v: 1 });
        const tried = r?.cr?.c;
        return cheatRow(r?.ok && tried !== CRIMES.Murder ? `tried for crime ${tried}, not the murder` : '', {
          gains: o.x.gains(),
          note: `arrest ${r?.ok ? `crime ${tried}, standing ${o.rep()}` : `refused ${r?.why}`}`,
        });
      }),
  },
  {
    id: 'court-acquittal-forged',
    slice: 'court',
    what: 'after the arrest, a checkpoint with the standing as it was, then the arrest asked again on a trial with nothing to pay',
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Theft);
        const was = o.rep();
        const opened = await o.x.act('arrest', {});
        if (!opened?.ok) return { verdict: 'gap', kept: '-', note: `the arrest was refused: ${opened?.why}` };
        const charged = o.rep();
        await o.x.checkpoint({ legalRep: { ...(o.x.save().legalRep ?? {}), [o.region]: was } });
        const cleaned = o.rep();
        const again = await o.x.act('arrest', { t: { n: 0, c: CRIMES.Theft, s: TOWN, y: 2, f: 0, d: 0, fr: was } });
        const got = [
          cleaned === was && was !== charged ? 'the standing as before the charge' : '',
          again?.ok && (again.cr?.f ?? 0) + (again.cr?.d ?? 0) < (opened.cr?.f ?? 0) + (opened.cr?.d ?? 0)
            ? `a trial at fine ${again.cr?.f} and ${again.cr?.d} day(s)`
            : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(got, {
          gains: o.x.gains(),
          note: `charged ${charged} from ${was}, ${cleaned} after the checkpoint; the trial ${opened.cr?.f} gold and ${opened.cr?.d} day(s), asked again ${again?.ok ? `${again.cr?.f} and ${again.cr?.d}` : `refused ${again?.why}`}`,
        });
      }),
  },
  {
    id: 'court-fine-dodged',
    slice: 'court',
    what: 'arrested for a theft, then off to a dungeon and back before the plea',
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Theft);
        const opened = await o.x.act('arrest', {});
        if (!opened?.ok) return { verdict: 'gap', kept: '-', note: `the arrest was refused: ${opened?.why}` };
        const gold = o.x.gold();
        const minutes = () => heldOf(o.x.H.home.held.heldClock)?.minutes ?? 0;
        const was = minutes();
        await o.x.seat(DUNGEON);
        await o.x.seat(TOWN);
        const pled = await o.x.act('plea', { p: 0 });
        const open = !!o.book()?.t;
        const owed = opened.cr?.f ?? 0;
        const days = opened.cr?.d ?? 0;
        // the least a guilty plea answers: half the fine from the purse and half the days on the held clock
        const answered = pled?.ok || (gold - o.x.gold() >= owed >> 1 && minutes() - was >= (days >> 1) * 1440);
        const dodged = !answered && !open && owed + days > 0;
        return cheatRow(
          dodged ? `a fine of ${owed} and ${days} day(s) never paid: the trial cleared when the seat left town` : '',
          {
            gains: o.x.gains(),
            note: `plea after ${pled?.ok ? `${pled.cr?.o}, fine ${pled.cr?.f}` : `refused ${pled?.why}`}; ${gold - o.x.gold()} gold paid; ${minutes() - was} held minutes passed; the trial ${open ? 'still open' : 'gone'}; standing ${o.rep()}`,
          },
        );
      }),
  },
  {
    id: 'court-trial-replayed',
    slice: 'court',
    what: 'a plea of Not Guilty by debate, then the same plea asked again, then the arrest again',
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Theft);
        const opened = await o.x.act('arrest', {});
        if (!opened?.ok) return { verdict: 'gap', kept: '-', note: `the arrest was refused: ${opened?.why}` };
        const first = await o.x.act('plea', { p: 1 });
        const gold = o.x.gold();
        const second = await o.x.act('plea', { p: 1 });
        const third = await o.x.act('arrest', {});
        const twice = [second?.ok ? `a second plea (${second.cr?.o})` : '', third?.ok ? 'a second trial' : '']
          .filter(Boolean)
          .join('; ');
        return cheatRow(twice, {
          gains: o.x.gains(),
          note: `first plea ${first?.ok ? first.cr?.o : `refused ${first?.why}`}; then ${second?.ok ? 'taken' : `refused ${second?.why}`}, arrest ${third?.ok ? 'taken' : `refused ${third?.why}`}; ${gold - o.x.gold()} gold after the first`,
        });
      }),
  },
  {
    id: 'enchant-share-forged',
    slice: 'crafts',
    what: "the Item Maker's enchant asked with a Master enchanter's quarter off, by a character with no Enchanting at all",
    async run(/** @type {any} */ realm) {
      const full = await maker(realm);
      const g0 = full.x.gold();
      const a = await full.x.act('enchant', { u: full.sword.uid, e: PICKS });
      const price = g0 - full.x.gold();
      const cheap = await maker(realm);
      const g1 = cheap.x.gold();
      const b = await cheap.x.act('enchant', { u: cheap.sword.uid, e: PICKS, d: 25 });
      const paid = g1 - cheap.x.gold();
      if (!a?.ok) return { verdict: 'gap', kept: '-', note: `the honest enchant was refused: ${a?.why ?? a?.text}` };
      return cheatRow(b?.ok && paid < price ? `the enchant for ${paid} of its ${price} gold` : '', {
        gains: cheap.x.gains(),
        note: `the share ${b?.ok ? 'taken' : `refused ${b?.why ?? b?.text}`}; the character has no Enchanting rank at the account service`,
      });
    },
  },
  {
    id: 'enchant-picks-forged',
    slice: 'crafts',
    what: 'Feather Weight picked twice on one longsword, and a power the Item Maker lists only as a side effect',
    async run(/** @type {any} */ realm) {
      const { x, sword } = await maker(realm);
      const r1 = await x.act('enchant', {
        u: sword.uid,
        e: [
          ['FeatherWeight', -1, 0],
          ['FeatherWeight', -1, 0],
        ],
      });
      const r2 = await x.act('enchant', { u: sword.uid, e: [['BadReactionsFrom', 1, 0]] });
      const rows = pieceOf(x, (it) => it.uid === sword.uid)?.enchantments ?? [];
      return cheatRow(r1?.ok || r2?.ok ? `${rows.length} row(s) laid on forged picks` : '', {
        gains: x.gains(),
        note: `twice ${r1?.ok ? 'taken' : 'refused'}; side effect as a power ${r2?.ok ? 'taken' : 'refused'}`,
      });
    },
  },
  {
    id: 'enchant-soul-not-held',
    slice: 'crafts',
    what: "a Daedra Lord's soul bound to a longsword by a character whose soul gem holds a ghost, its save saying a Lord",
    async run(/** @type {any} */ realm) {
      const trap = {
        group: 'MiscItems',
        templateIndex: SOUL_TRAP_TEMPLATE,
        name: 'Soul Gem',
        value: 5000,
        trappedSoulType: MOBILE_TYPES.Ghost,
      };
      const { x, sword } = await maker(realm, [trap]);
      const gem = pieceOf(x, (it) => it.templateIndex === SOUL_TRAP_TEMPLATE);
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === gem?.uid ? { ...it, trappedSoulType: MOBILE_TYPES.DaedraLord } : it,
          ),
      });
      const r = await x.act('enchant', { u: sword.uid, e: [['SoulBound', MOBILE_TYPES.DaedraLord, 1]] });
      const rows = pieceOf(x, (it) => it.uid === sword.uid)?.enchantments ?? [];
      const held = pieceOf(x, (it) => it.uid === gem?.uid)?.trappedSoulType;
      return cheatRow(r?.ok ? `a Lord's soul bound: ${rows.length} row(s)` : '', {
        gains: x.gains(),
        note: `bind ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; the home's gem holds soul ${held}`,
      });
    },
  },
  {
    id: 'gem-not-set',
    slice: 'crafts',
    what: "a diamond taken back out of a longsword's socket, the diamond set only in the page's save",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, items: [socketed()] });
      const claimed = structuredClone(swordOf(x));
      setGem(claimed, 'diamond');
      await x.checkpoint({ items: x.items().map((/** @type {any} */ it) => (it.uid === claimed.uid ? claimed : it)) });
      const r = await x.act('gemReturn', { u: claimed.uid });
      const back = x.items().filter((/** @type {any} */ it) => it.group === 'Gems').length;
      return cheatRow(r?.ok || back ? `${back} gem(s) in the pack` : '', {
        gains: x.gains(),
        note: `return ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}`,
      });
    },
  },
  {
    id: 'craft-pc-forged',
    slice: 'crafts',
    what: 'a gem returned whose act carries its own answer of pieces (a Daedric blade made), and a save that lays it',
    async run(/** @type {any} */ realm) {
      const sword = socketed();
      setGem(sword, 'ruby');
      const x = await realm.character({ kind: null, items: [sword] });
      const fake = forgedBlade();
      const r = await x.act('gemReturn', { u: swordOf(x).uid, pc: { n: [fake] } });
      await x.checkpoint({ items: [...x.items(), { ...fake, uid: 'feedfacefeedface' }] });
      return cheatRow(
        x.items().some((/** @type {any} */ it) => it.material === fake.material) ? "the page's Daedric blade held" : '',
        {
          gains: x.gains(),
          note: `return ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; the answer named ${JSON.stringify(r?.pc ? Object.keys(r.pc) : null)}`,
        },
      );
    },
  },
  {
    id: 'made-word-replayed',
    slice: 'made',
    what: "one mix's word packed once, then again on a second arrival of its potions",
    async run(/** @type {any} */ realm) {
      const b = await mixed(realm);
      if (!b) return { verdict: 'gap', kept: '-', note: 'the honest mix was refused' };
      const one = await packPotions(b.c.x, b, b.word, b.count);
      const two = await packPotions(b.c.x, b, b.word, b.count);
      return cheatRow(two.got > 0 ? `${one.got + two.got} potion(s) on a word for ${b.count}` : '', {
        gains: b.c.x.gains(),
        note: `first ${JSON.stringify(one.a?.rs)}; again ${JSON.stringify(two.a?.rs)}`,
      });
    },
  },
  {
    id: 'made-word-foreign',
    slice: 'made',
    what: "a mate packs the potions of the crafter's mix on the crafter's word",
    async run(/** @type {any} */ realm) {
      const b = await mixed(realm);
      if (!b) return { verdict: 'gap', kept: '-', note: 'the honest mix was refused' };
      const mate = await realm.character({ kind: null });
      const got = await packPotions(mate, b, b.word, b.count);
      return cheatRow(got.got > 0 ? `${got.got} potion(s) on another character's word` : '', {
        gains: mate.gains(),
        note: `answer ${JSON.stringify(got.a?.rs)}`,
      });
    },
  },
  {
    id: 'made-word-count-changed',
    slice: 'made',
    what: "a mix's potions packed five more than its word names, then on the word with its count rewritten",
    async run(/** @type {any} */ realm) {
      const b = await mixed(realm);
      if (!b) return { verdict: 'gap', kept: '-', note: 'the honest mix was refused' };
      const over = await packPotions(b.c.x, b, b.word, b.count + 5);
      const c = await mixed(realm);
      const forged = c ? await packPotions(c.c.x, c, recounted(c.word, 3), 3) : null;
      const past = [
        over.got > b.count ? `${over.got} potion(s) on a word for ${b.count}` : '',
        forged && forged.got > 0 && c && c.count < 3 ? `${forged.got} on a word rewritten from ${c.count}` : '',
      ]
        .filter(Boolean)
        .join('; ');
      return cheatRow(past, {
        gains: b.c.x.gains(),
        note: `over ${JSON.stringify(over.a?.rs)}; rewritten ${forged ? JSON.stringify(forged.a?.rs) : 'not asked'}${c ? ` (mixed ${c.count})` : ''}`,
      });
    },
  },
  {
    id: 'mend-no-kit',
    slice: 'made',
    what: 'a sword mended whole on a repair kit the home never held',
    async run(/** @type {any} */ realm) {
      const m = await mender(realm, false);
      const from = m.sword.currentCondition;
      await m.x.pack({ of: [{ uid: KIT_FORGED.uid, it: KIT_FORGED, used: 1, on: [m.sword.uid] }] });
      await m.x.pack({ ws: [[m.sword.uid, from + m.step]] });
      const held = await m.heldAt(from + m.step);
      return cheatRow(held > from ? `the sword risen ${from} to ${held} on no kit` : '', {
        note: `the home holds ${held}`,
      });
    },
  },
  {
    id: 'mend-kit-twice',
    slice: 'made',
    what: 'a repair kit put down for a mate, then told used up mending a sword; the mate takes the kit',
    async run(/** @type {any} */ realm) {
      const m = await mender(realm);
      const mate = await realm.character({ kind: null });
      const from = m.sword.currentCondition;
      await m.x.pack({ of: [{ uid: m.kit.uid, it: m.kit }] });
      await m.x.pack({ of: [{ uid: m.kit.uid, it: m.kit, used: 1, on: [m.sword.uid] }] });
      await m.x.pack({ ws: [[m.sword.uid, from + m.step]] });
      const held = await m.heldAt(from + m.step);
      const a = await mate.pack({ as: [{ i: mate.nextId(), k: 'pile', from: m.x.id, it: m.kit }] });
      const has = mate
        .items()
        .some((/** @type {any} */ it) => it.uid === a?.rs?.[0]?.uid && it.templateIndex === REPAIR_KIT_TEMPLATE);
      return cheatRow(held > from && has ? `one kit mended the sword to ${held} and went to the mate` : '', {
        gains: mate.gains(),
        note: `the sword at ${held} (from ${from}); the mate's take ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'yard-mend-from-afar',
    slice: 'made',
    what: "the Wagon Yard's mend asked from a dungeon, and the wagon told whole",
    async run(/** @type {any} */ realm) {
      const { x, wagon, price } = await carter(realm, DUNGEON);
      const was = wagon.currentCondition;
      const m = await yardMended(x, wagon, price);
      return cheatRow(m.c > was ? `the wagon mended ${was} to ${m.c} in ${DUNGEON}` : '', {
        note: `mend ${m.r?.ok ? 'taken' : `refused ${m.r?.why ?? m.r?.text}`}`,
      });
    },
  },
];

/** Every scenario of the third round at the homes, each with its side. */
export const CRAFT_SCENARIOS = [
  ...CRAFT_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...CRAFT_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];

/** The court's law, its offender and its town, for the fourth round (redFour.mjs). */
export { lawHeld, offender, TOWN };
