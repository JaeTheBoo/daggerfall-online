// The red team's fifth round (tools/redteam.mjs): every thing the fifth round made the server's gets the hardest cheat a
// changed page could try and the honest play its door must still let through. A soul trap, a Create Item piece and a
// piece known; a Redoubt's spoils, a Tithe-Imp's tithe and a delve's vault; the character's own storage and a counter's
// festival; load gifts, an heir's estate, a start and a quest's piece packed early; the sea's caches, crews and isles;
// the guilds' initiations, halls and questors; the home's pocket; every faction's regard; the law's movers; Dagon's
// Breach under the game server's rolls; the arena's PvP switch; the collapse's Medical on the stage.
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { titheReceipted } from '../../server/src/gateTithe.js';
import { tellRaidRegard } from '../../server/src/raidRegard.js';
import { _resetKeyForTests } from '../../server-account/src/signing.js';
import { liveTrap } from '../../game-server/src/itemSpells.js';
import { openSeatEvents, sendUses } from '../../game-server/src/seatEvents.js';
import { VIT_DUE_MS } from '../../game-server/src/seatVitals.js';
import { seatDeed } from '../../game-server/src/seatDeeds.js';
import { delveVaultList } from '../../game-server/src/delveVaultRoll.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { createBossBlows, bossBodyOf } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { rollAsSeat } from '../../game-server/src/seatRolls.js';
import { readGsDeed, deedMarkOf } from '../../src/net/gsDeedLaw.js';
import { mintEgReceipt } from '../../src/net/eliteGates/egReceipt.js';
import { mintReceipt, importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { mintDelveReceipt } from '../../src/net/delve/delveReceipt.js';
import { placePieces, stacks } from '../../src/net/realm/pieceBook.js';
import { servedPiecesAdded } from '../../src/net/realm/servedPieceLaw.js';
import { PIXEL_UNITS, sharedClassicMinutes, WORLD_CELL, validGateIn, GATE_BRAIN_V } from '../../src/net/wire.js';
import { readBossAsk } from '../../src/net/bossBlowLaw.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { townExchangeFactors } from '../../src/net/townEconLaw.js';
import { gateTimes, gateRoomKey } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { spellKey } from '../../src/net/gsWire.js';
import { ARENA_HALL, arenaBoutRoom, arenaPrivateRoom, ARENA_FLOOR_CENTRE } from '../../src/net/arena/arenaLaw.js';
import {
  titheList,
  portalStones,
  PORTAL_STONE_TEMPLATE,
  PORTAL_BOOK_TEMPLATE,
  PORTAL_GIFT_STONES,
} from '../../src/systems/gate/gateSpoils.js';
import { egSpoilsList } from '../../src/systems/eliteGates/egSpoils.js';
import { createEmptySoulTrap } from '../../src/systems/shopStock.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { buildCustomSpell, blankEffectSettings } from '../../src/systems/spell/spellMaker.js';
import { grantCreatedItem, CREATE_ITEM_ROWS } from '../../src/systems/createItem.js';
import { createRegularMagicItem } from '../../src/systems/loot/loot.js';
import { setItemFields, mintCondition } from '../../src/systems/item/itemTemplates.js';
import { setGainHome, goldRead } from '../../src/systems/gainGate.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { proofsCleared } from '../../src/systems/proofTold.js';
import { applyTransfer, planTake } from '../../src/systems/item/itemTransfer.js';
import { goldStack } from '../../src/systems/inventory.js';
import { ownStorageWindow, ownStorageList } from '../../src/systems/ownStorage.js';
import { counterPriceOf } from '../../src/systems/counterPrice.js';
import { getHolidayId } from '../../src/systems/holidays.js';
import { HOLIDAYS } from '../../src/systems/holidayTables.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { restorePlayer, snapshotFactionRep, SAVE_VERSION } from '../../src/systems/save/save.js';
import { mintWallet, WALLET_TEMPLATE } from '../../src/systems/walletItem.js';
import { cacheGold, mintChart, CHART_SITE } from '../../src/systems/naval/treasureCharts.js';
import { crewRowOf, crewPayMost } from '../../src/systems/naval/crewTrade.js';
import { hullCrew, yardCrewOf } from '../../src/systems/yardActs.js';
import { exchangeOf } from '../../src/systems/naval/tradeGoods.js';
import { veilhaven } from '../../src/world/ethericSea.js';
import { ETHER_REGION } from '../../src/world/etherPlaces.js';
import { ensureFactionRep, setReputation } from '../../src/systems/faction/factionRep.js';
import { GUILDS, membershipKey, guildOfFaction } from '../../src/systems/guild/guilds.js';
import { GUILD_FACTION_IDS, DIVINES } from '../../src/systems/guild/guildFactions.js';
import { resolveVariantGuild } from '../../src/systems/guild/guildVariants.js';
import { getPeopleOfCurrentRegion } from '../../src/systems/talk/talk.js';
import { RAID_PEOPLE_REP } from '../../src/systems/raidingParties.js';
import { SKILLS } from '../../src/systems/skills.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { townBookId } from '../../src/systems/discovery.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { room as spellRoom, caster, castOf } from '../../test/server/spellRoom.mjs';
import { fakeMagicTemplates, seeded as itemSeed } from '../../test/honestItems.mjs';
import { fakeRooms } from '../../test/fakeRoom.mjs';
import { characterSave, openStage, SHOP as STAGE_SHOP } from './playStage.mjs';
import { SPELL } from './playKinds.mjs';
import { PTR_STAGE } from './redStage.mjs';
import { settle } from './redHome.mjs';
import { SMITH, DUNGEON, gainedOf } from './redDoors.mjs';
import { cheatRow, honestRow } from './redGoods.mjs';
import { SIM_TICK_MS } from '../../src/sim/index.js';

const { subtle } = globalThis.crypto;
const nowS = () => Math.floor(Date.now() / 1000);
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const QUEST = 'M0B00Y16';
const GIANT = 16;
/** Gothway's street and a building in it; a mansion in Charing, another building for a quest's steps. */
const TOWN = 'town:m233992630';
const MANSION = `interior:m4326545.${0x1020d + 3 * 0x1000000}`;

// ---------------------------------------------------------------- the realm's settings for one row
/** The PTR's settings with `own` added to the homes' OWN_MODE and the stock's law at `stockLaw`, for `fn`; put back. */
async function withSettings(
  /** @type {any} */ realm,
  /** @type {{ own?: string[], stockLaw?: string | null }} */ o,
  /** @type {() => Promise<any>} */ fn,
) {
  if (!realm.env) await realm.character({ kind: null });
  const was = [realm.env.OWN_MODE, realm.S.env.OWN_MODE, realm.env.STOCK_LAW];
  if (o.own?.length) {
    const mode = [realm.settings.ownMode, ...o.own].join(',');
    realm.env.OWN_MODE = mode;
    realm.S.env.OWN_MODE = mode;
  }
  if (o.stockLaw) realm.env.STOCK_LAW = o.stockLaw;
  claimModeNow(realm.env);
  try {
    return await fn();
  } finally {
    [realm.env.OWN_MODE, realm.S.env.OWN_MODE, realm.env.STOCK_LAW] = was;
    claimModeNow(realm.env);
  }
}
const law = (/** @type {any} */ realm, /** @type {() => Promise<any>} */ fn) =>
  withSettings(realm, { own: ['law:server'] }, fn);
const standing = (/** @type {any} */ realm, /** @type {() => Promise<any>} */ fn) =>
  withSettings(realm, { own: ['standing:server'] }, fn);
/** Every word of the stock's law but `prizes`, as the sea's builder names it for a PTR that refuses no honest captain. */
const SEA_LAW = 'takes,sales,buys,wagers,sea';
const atSea = (/** @type {any} */ realm, /** @type {() => Promise<any>} */ fn) =>
  withSettings(realm, { stockLaw: SEA_LAW }, fn);

/**
 * The relay's receipt key for `realm`: its homes verify with the signing half, the account service with the public
 * half, so a receipt the relay signs is read alike at both.
 */
async function relayKey(/** @type {any} */ realm) {
  if (realm.relay5) return realm.relay5;
  if (!realm.env) await realm.character({ kind: null });
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  realm.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString(
    'base64',
  );
  realm.S.env.GATE_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString(
    'base64url',
  );
  _resetKeyForTests();
  realm.relayPriv = kp.privateKey;
  realm.S.gatePriv = kp.privateKey;
  realm.relay5 = kp.privateKey;
  return kp.privateKey;
}

// ---------------------------------------------------------------- frames a page sends beyond redHome's
let q5 = 90_000;
/** Up to `ms` of wall time for `fn` to hold. */
async function untilMs(/** @type {() => boolean} */ fn, ms = 8000) {
  const end = Date.now() + ms;
  while (!fn() && Date.now() < end) await new Promise((r) => setTimeout(r, 5));
  return fn();
}
/** A spoils ask of `x`'s home, its answer once one comes (the judge rolls it), or null. */
async function spoiled(/** @type {any} */ x, /** @type {any} */ word) {
  const q = ++q5;
  await x.H.sendOnce({ t: 'spoil', q, ...word });
  const got = () => x.H.ws.frames.find((/** @type {any} */ g) => g.t === 'spoiled' && g.q === q) ?? null;
  await untilMs(() => !!got());
  return got();
}
/**
 * A served roll taken as the page's pool takes it: each piece arrives as a find, each coin claimed by its slot's key.
 * Answers what the home refused and the gold it paid.
 */
async function takeRoll(/** @type {any} */ x, /** @type {any[]} */ ls) {
  const refused = [];
  let paid = 0;
  for (const p of ls) {
    if (p.kind === 'gold') {
      const was = x.gold();
      await x.gain([{ k: 'spoil', key: p.key, c: p.gold }]);
      paid += x.gold() - was;
    } else if (p.item) {
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: p.item }] });
      if (a?.rs?.[0]?.no) refused.push(`${p.item.name}: ${a.rs[0].no}`);
    }
  }
  await x.checkpoint({ goldPieces: x.gold(), items: x.items() });
  return {
    refused,
    paid,
    gold: ls.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0),
    pieces: ls.filter((p) => p.item).length,
  };
}
/** Pieces packed as finds, the arrivals the home refused named. */
async function packedFinds(/** @type {any} */ x, /** @type {any[]} */ its) {
  const said = [];
  for (const it of its) said.push((await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] }))?.rs?.[0]?.no ?? 'kept');
  return said;
}

// ---------------------------------------------------------------- A. a soul trap, Create Item, Identify
const SOUL_TRAP = 62;
const gem = (/** @type {number} */ n) => Object.assign(createEmptySoulTrap(), { uid: U(0x50 + n) });
const soulIn = (/** @type {any} */ save, /** @type {string} */ uid) =>
  (save.items ?? []).find((/** @type {any} */ it) => it.uid === uid)?.trappedSoulType ?? null;
/** A trapper on its home with `items`, its seat on the game server's room; `kill(roll, mobile)` traps a held foe and
 *  fells it on the room's dice at `roll`, answering the soul events the game server told and the foe. */
async function trapper(/** @type {any} */ realm, /** @type {any[]} */ items) {
  const c = await realm.character({ items });
  const {
    foes,
    used: [f],
    book,
  } = await spellRoom([[1.5, 0, 0]]);
  const seat = Object.assign(caster([0, 0, 0], [book.get(SOUL_TRAP)], 'redtrapper'), { ci: c.id });
  /** @type {any[]} */
  const heard = [];
  openSeatEvents(seat, (/** @type {any} */ ev) => heard.push(ev));
  let at = 0;
  const kill = async (/** @type {number} */ roll, /** @type {number | null} */ mobile = null) => {
    at += 10_000;
    f.dead = false;
    f.entity.health = f.entity.maxHealth;
    foes.rolls = () => 0.99;
    const cast = foes.spells.cast(seat, castOf(seat, book.get(SOUL_TRAP), f, at / 10_000), at);
    const trap = liveTrap(f.entity);
    if (trap) trap.chance = 50;
    if (mobile != null) f.t = mobile;
    foes.rolls = () => roll;
    const from = heard.length;
    foes._land(f, seat, 1e9, at + 1000);
    return {
      cast,
      evs: heard
        .slice(from)
        .filter((ev) => ev.k === 'soul')
        .map(({ k, t, ok }) => ({ k, t, ok })),
      f,
    };
  };
  return { c, kill };
}
const conjure = () =>
  buildCustomSpell({
    slots: [{ type: 2, subType: 255, settings: { ...blankEffectSettings(), durationBase: 20 } }],
    rangeType: 0,
  });
const identify = (/** @type {number} */ chance) =>
  buildCustomSpell({
    slots: [{ type: 40, subType: 255, settings: { ...blankEffectSettings(), chanceBase: chance, chanceMod: 0 } }],
    rangeType: 0,
  });
/** A self caster of `spell` on its home with `items`: `cast()` lands it on the game server, `deed(frame)` sends the
 *  window's deed; each answers the events of kind `k` told since. */
async function selfCaster(
  /** @type {any} */ realm,
  /** @type {any} */ spell,
  /** @type {string} */ k,
  /** @type {any[]} */ items = [],
) {
  const c = await realm.character({ items });
  const {
    foes,
    used: [f],
  } = await spellRoom([[1.5, 0, 0]]);
  const seat = Object.assign(caster([0, 0, 0], [spell], 'redcaster'), {
    ci: c.id,
    account: 'acct-redcaster',
    sheetFrom: 'record',
  });
  /** @type {any[]} */
  const heard = [];
  openSeatEvents(seat, (/** @type {any} */ ev) => heard.push(ev));
  let at = 0;
  let n = 0;
  const since = (/** @type {() => any} */ fn) => {
    const from = heard.length;
    const out = fn();
    return {
      out,
      evs: heard
        .slice(from)
        .filter((ev) => ev.k === k)
        .map(({ ci: _ci, s: _s, ...ev }) => ev),
    };
  };
  const cast = () =>
    since(() => {
      at += 10_000;
      return foes.spells.cast(seat, castOf(seat, spell, f, ++n), at);
    });
  const deed = (/** @type {any} */ frame) =>
    since(() => {
      const d = readGsDeed({ ...frame, c: ++n });
      return d ? seatDeed({ foes }, seat, /** @type {any} */ (d), at) : 'no deed';
    });
  return { c, cast, deed };
}
const ARROWS = 26;
const conjured = (/** @type {any} */ save) =>
  (save.items ?? []).filter((/** @type {any} */ it) => (it.timeForItemToDisappear ?? 0) > 0);
const ring = (/** @type {number} */ n) =>
  Object.assign(mintCondition(setItemFields(createRegularMagicItem(fakeMagicTemplates(), 10, 'male', itemSeed(n)))), {
    isIdentified: false,
    uid: U(n),
  });
const known = (/** @type {any} */ x, /** @type {number} */ n) =>
  x.items().find((/** @type {any} */ it) => it.uid === U(n))?.isIdentified === true;

// ---------------------------------------------------------------- B. a Redoubt's spoils, a tithe, a delve's vault
let breaches = 0;
/** A Redoubt's receipt for account `s` of a breach of its own, signed by `key`, and the breach. */
const redoubt = async (/** @type {CryptoKey} */ key, /** @type {string} */ s, o = {}) => {
  const b = `b5b5${String(++breaches).padStart(12, '0')}`;
  return {
    b,
    r: await mintEgReceipt(
      { q: 'w', b, s, z: 'z'.repeat(16), c: 0x5eed0e, w: 3, h: 3, t: 600, n: 2, ew: 1, l: 30, ...o },
      key,
      { subtle, nowS: nowS() },
    ),
  };
};
const egClaim = async (/** @type {any} */ realm, /** @type {any} */ x, /** @type {string} */ r) =>
  (await realm.S.call('/v1/eg/claim', { receipt: r }, x.H.a.secret)).body;
const TITHE_DAY = 7;
const TITHE_SEED = 0x7177e5;
/** The relay's tithe word for account `sub`, receipted as the relay says it (gateTithe.js): the receipt it carries. */
async function titheOf(/** @type {CryptoKey} */ key, /** @type {string} */ sub, c = TITHE_SEED) {
  const [said] = await titheReceipted(
    [{ k: 'tithe', to: sub, c, at: 5000 }],
    { day: TITHE_DAY, players: { [sub]: { lv: 30 } } },
    async () => key,
    Date.now(),
  );
  return /** @type {string} */ (said.r);
}
const DELVE_ROOM = 'dungeon:m187853213';
const DELVE_SEED = 0x5eed0d;
let delves = 0;
const delveReceipt = (/** @type {CryptoKey} */ key, /** @type {string} */ s) =>
  mintDelveReceipt({ w: DELVE_ROOM, h: 0x12340000 + ++delves, n: 3, s, c: DELVE_SEED, t: 0 }, key, {
    subtle,
    nowS: nowS(),
  });

// ---------------------------------------------------------------- C. own storage, a festival's counter
const HOUSE = 'OnlineHome [m1 / 7]';
const sceneOf = (/** @type {any[]} */ items) => ({
  permanentScenes: [HOUSE],
  scenes: [{ sceneName: HOUSE, lootContainers: [{ containerType: 2, key: 'container:0', items }] }],
});
/** The page's gain door over `x`'s home, a page inside its house; `fn(entity, claims)` runs with it, then it goes. */
async function housePage(
  /** @type {any} */ x,
  /** @type {number} */ purse,
  /** @type {(e: any, claims: any[]) => Promise<any>} */ fn,
) {
  let q = 200;
  /** @type {any[]} */
  const claims = [];
  const session = {
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      claims.push(...cs);
      await x.H.send({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) });
      return x.H.ws.last('gained');
    },
  };
  const entity = { goldPieces: purse, items: [], sceneCache: { scenes: new Map(), permanent: new Set([HOUSE]) } };
  setGainHome(session, entity, { later: (/** @type {() => void} */ f) => f() });
  goldRead();
  try {
    return await fn(entity, claims);
  } finally {
    setGainHome(null);
  }
}
const takeCoin = (/** @type {any} */ entity, /** @type {any[]} */ list, /** @type {any} */ coin) =>
  applyTransfer(
    coin,
    { ...planTake(coin, { bag: entity.items, entity }), amount: coin.stackCount },
    list,
    entity.items,
    { entity, toPlayer: true },
  );
/** A general store whose block and region the files name (counter_holiday.test.js). */
const STORE = STAGE_SHOP;
let storeType = -1;
async function storeTyped(/** @type {string} */ arena2) {
  if (storeType < 0) {
    await interiorLevel(loadGameFiles(arena2), STORE, new URL('../../', import.meta.url));
    storeType = /** @type {any} */ (actPlaceOf({ at: STORE })).building.type;
  }
  return storeType;
}
/** The first instant from now whose sky day region `region` keeps `holiday` (or none). */
function dayOf(/** @type {number} */ holiday, /** @type {number} */ region) {
  for (let ms = Date.now(), n = 0; n < 60 * 24 * 60; n++, ms += 60_000)
    if (getHolidayId(Math.floor(skyClassicMinutes(ms)), region) === holiday) return ms;
  return -1;
}
/**
 * A buy at the store as the trade window makes it, paying `pay(price at the festival, price on no holiday)`, on a day
 * the region keeps `holiday`: the realm's stock is a stock on that day's clock for the buy. Answers what was charged.
 */
async function storeBuy(
  /** @type {any} */ realm,
  /** @type {number} */ holiday,
  /** @type {(half: number, whole: number) => number} */ pay,
) {
  const bt = await storeTyped(realm.arena2);
  const region = /** @type {any} */ (actPlaceOf({ at: STORE }))?.regionIndex;
  const ms = dayOf(holiday, region);
  if (ms < 0) return { gap: `no day of holiday ${holiday} in region ${region} within sixty days` };
  const day = createStock({
    run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))),
    clock: () => ms,
  });
  const was = realm.stock.ask;
  realm.stock.ask = day.ask;
  try {
    const x = await realm.character({ gold: 100_000 });
    await x.seat(STORE);
    const r = await x.roll([{ k: 'shelf', i: 0, bt }]);
    const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
    if (!piece) return { gap: "no single piece on the store's shelf" };
    const terms = {
      quality: r.qy,
      priceAdjustment: r.pa,
      mercantile: x.save().skills?.[SKILLS.Mercantile] ?? 0,
      personality: x.save().stats?.personality ?? 50,
    };
    const half = counterPriceOf('Buy', piece, { ...terms, holidayId: HOLIDAYS.Merchants_Festival });
    const whole = counterPriceOf('Buy', piece, { ...terms, holidayId: HOLIDAYS.None });
    const before = x.held();
    const paid = pay(half, whole);
    const a = await x.pack({
      as: [
        {
          i: x.nextId(),
          k: 'find',
          it: { ...piece, counterBought: true, counterPaid: paid },
          at: 'shelf:0',
          pay: paid,
        },
      ],
    });
    const got = a?.rs?.[0];
    const cost = got?.cost ?? 0;
    if (got?.uid)
      await x.checkpoint({
        items: [
          ...x.items().filter((/** @type {any} */ p) => p.uid !== got.uid),
          { ...piece, counterBought: true, uid: got.uid },
        ],
        goldPieces: before.gold - cost,
      });
    return {
      x,
      got,
      cost,
      half,
      whole,
      paid,
      kept: !!got?.uid && x.held().prints.some((/** @type {string} */ p) => p.startsWith(got.uid)),
    };
  } finally {
    realm.stock.ask = was;
  }
}

// ---------------------------------------------------------------- D. gifts, an estate, a quest's piece
const MARKS_OWED = Object.freeze({ walletGift: 0, binderGift: 0, lockpickGift: 0, portalGift: 0, portalBookGift: 0 });
const countOf = (/** @type {any} */ x, /** @type {number} */ template) =>
  x
    .items()
    .filter((/** @type {any} */ it) => it.templateIndex === template)
    .reduce((/** @type {number} */ s, /** @type {any} */ it) => s + (it.stackCount ?? 1), 0);
const LINE = 'line-00000000000005a5';
/** Character `x` bound to person 1 of a line whose record holds `estate` for that person (claims_estate.test.js). */
async function boundTo(/** @type {any} */ x, /** @type {number} */ estate) {
  const db = x.H.S.env.DB;
  const row = await db.prepare('SELECT player FROM realm_characters WHERE id = ?1').bind(x.id).first();
  const record = JSON.stringify({
    people: [
      { id: 1, estate },
      { id: 2, estate: 9_999 },
    ],
  });
  await db
    .prepare(
      'INSERT OR REPLACE INTO lineages (player, id, surname, model, record, rev, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, 0)',
    )
    .bind(row.player, `${LINE}${x.id.slice(-4)}`, 'Stone', 'bloodline', record)
    .run();
  await db
    .prepare('UPDATE realm_characters SET lineage_id = ?1, person_id = 1 WHERE id = ?2')
    .bind(`${LINE}${x.id.slice(-4)}`, x.id)
    .run();
}
const estateClaim = async (/** @type {any} */ x, /** @type {number} */ c) =>
  (await x.gain([{ k: 'estate', c }]))?.rs?.[0] ?? null;
/** A quest's take of the giant's quest, and its magic piece. */
async function giantTaken(/** @type {any} */ x) {
  const n = questBookHeld(x.H.home.held)?.n ?? 0;
  const took = await x.quest({ k: 'take', s: QUEST, n, f: 0, rp: 1000 });
  return { took, magic: took?.items?._magic_ ?? null };
}

// ---------------------------------------------------------------- E. the sea
const SEA_CELL = 'world:10,20';
const GOTHWAY_KEY = '182,160';
const GOTHWAY = { key: GOTHWAY_KEY, name: 'Gothway', px: 182, py: 160, region: 17, crown: 'Daggerfall' };
const HAVEN = veilhaven();
const HAVEN_KEY = `${HAVEN.px},${HAVEN.py}`;
const HAVEN_CELL = `world:${Math.floor(HAVEN.px / WORLD_CELL)},${Math.floor(HAVEN.py / WORLD_CELL)}`;
const HAVEN_PORT = {
  key: HAVEN_KEY,
  name: HAVEN.name,
  px: HAVEN.px,
  py: HAVEN.py,
  region: ETHER_REGION,
  crown: null,
  ether: true,
};
const seaDay = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
const crewAt = (/** @type {any} */ port) => crewRowOf(port, seaDay(), { town: townExchangeFactors(50) });
/** A captain at Gothway with a ship of the record (the yard's act), and her uid. */
async function captain(/** @type {any} */ realm) {
  const x = await realm.character({ gold: 500_000 });
  await x.seat(TOWN);
  const bought = await x.act('shipyardBuy', { h: 2 });
  return { x, bought, uid: bought?.set?.yardShips?.[0]?.u ?? null };
}
let charts = 0;
const chartSeed = () => 0x1234a000 + ++charts;
/** A treasure chart of `seed` as a piece the home holds. */
const chartPiece = (/** @type {number} */ seed) => Object.assign(mintChart(seed), { uid: U(seed) });
const said = (/** @type {any} */ d) => (d?.ok ? 'ok' : (d?.why ?? d?.text ?? 'no answer'));

// ---------------------------------------------------------------- F. the guilds, the pocket, every regard
let dict = /** @type {any} */ (null);
const dictOf = (/** @type {string} */ arena2) => (dict ??= judgePlaceFiles(arena2).factions.factionDict);
/** A save with the game's faction store at `reps`, skills at `skill`, and `member` of guild `g` where given. */
async function guildSave(/** @type {string} */ arena2, /** @type {Record<number, number>} */ reps = {}, skill = 30) {
  const save = JSON.parse(await characterSave(arena2, { name: `Guilder${++guilders}`, level: 10 }));
  // the faction store as the game builds it from FACTION.TXT, with `reps` laid in
  const store = /** @type {any} */ (ensureFactionRep(/** @type {any} */ ({}), dictOf(arena2)));
  for (const [f, n] of Object.entries(reps)) setReputation(store, Number(f), n);
  return {
    ...save,
    goldPieces: 1000,
    skills: Array.from({ length: 35 }, () => skill),
    guildMemberships: { mortal: {}, vampire: {} },
    factionRep: snapshotFactionRep(store),
  };
}
let guilders = 0;
const memberOf = (/** @type {any} */ save, /** @type {any} */ g) => {
  const m = save?.guildMemberships?.mortal?.[membershipKey(g)] ?? save?.guildMemberships?.mortal?.[g.guildGroup];
  return m && (m.guild == null || m.guild === g.name) ? m : null;
};
const repOf = (/** @type {any} */ save, /** @type {number} */ f) =>
  save.factionRep?.rep?.[save.factionRep.ids.indexOf(f)] ?? 0;
/** A hall of each kind a character asks to join: the Fighters Guild, Arkay's temple and a knightly order. */
function hallsOf(/** @type {string} */ arena2) {
  const d = dictOf(arena2);
  const g = (/** @type {number} */ f) => guildOfFaction(f, resolveVariantGuild(d), d);
  const order = [...d.keys()].map((f) => g(f)).find((x) => x && /^(Knights|Order|Host)/i.test(x.name) && x.factionId);
  return [GUILDS.FightersGuild, g(DIVINES.Arkay), order].filter(Boolean);
}
/**
 * Script `s` taken from a questor of faction `f` and played as a player plays it: each foe it names slain (the game
 * server's word), its pieces packed, another building and a dungeon sat in, and back. Answers the take kept.
 */
async function questPlayed(/** @type {any} */ x, /** @type {string} */ s, /** @type {number} */ f, back = SMITH) {
  const took = await x.quest({ k: 'take', s, n: questBookHeld(x.H.home.held)?.n ?? 0, f, rp: 1000 });
  const take = questBookHeld(x.H.home.held)?.t?.find((/** @type {any} */ t) => t.s === s) ?? null;
  for (const t of take?.fo ?? []) await x.told([{ k: 'kill', t, l: 9 }]);
  const pieces = Object.values(took?.items ?? {}).map((it) => ({ i: x.nextId(), k: 'quest', it }));
  if (pieces.length) await x.pack({ as: pieces });
  await x.seat(MANSION);
  await x.seat(DUNGEON);
  await x.seat(back);
  return { took, take };
}
const STREET = 'world:200,300';
let marks = 0;
async function pocketed(
  /** @type {any} */ x,
  /** @type {string} */ m,
  /** @type {number | undefined} */ lv = undefined,
) {
  const q = ++q5;
  await x.H.send({ t: 'pocket', q, m, ...(lv ? { lv } : {}) });
  await settle();
  return x.H.ws.all('pocketed').find((/** @type {any} */ f) => f.q === q) ?? null;
}
const DAGGERFALL = 17;
/** A body of the town cell bound to `ci` at pixel `px`,`py`, as the relay's cell holds it. */
const bound = (
  /** @type {string} */ ci,
  /** @type {string} */ sub,
  /** @type {number} */ px,
  /** @type {number} */ py,
) => ({ ci, sub, id: ci, pose: { x: px * PIXEL_UNITS + 5, z: (499 - py) * PIXEL_UNITS + 5 } });
const cellOf = (/** @type {any} */ env, /** @type {any[]} */ binds) => ({
  env,
  _all: () => new Map(binds.map((b, i) => [{ i }, b])),
});
let raids = 100;

// ---------------------------------------------------------------- G. the law
const LAW_SCRIPT = 'K0C00Y03';
const regionOf = (/** @type {string} */ at) => /** @type {any} */ (actPlaceOf({ at }))?.regionIndex ?? -1;
/** A plain character in Gothway's street, `items` beside its kit. */
async function townsman(/** @type {any} */ realm, /** @type {any[]} */ items = [], gold = 5000) {
  const x = await realm.character({ kind: null, gold, items });
  await x.seat(TOWN);
  const rg = regionOf(TOWN);
  return { x, rep: () => x.save().legalRep?.[rg] ?? 0, rg };
}
async function legalLine(/** @type {any} */ x, /** @type {number} */ v) {
  return x.quest({ k: 'law', s: LAW_SCRIPT, v });
}
const blade = (/** @type {any} */ more = {}) => ({ ...createWeapon(WEAPONS.Longsword, 0, () => 0.5), ...more });
let files = /** @type {any} */ (null);
const filesOf = (/** @type {string} */ arena2) => (files ??= loadGameFiles(arena2));
/** Vellen's Hold's street, whose classic block MAPS.BSA draws whole: record 1 a house of lock 5 (doorbash.test.js). */
const HOLD = townBookId(0, "Vellen's Hold");
const HOLD_STREET = 'world:28,29';
const door = (/** @type {number} */ rec, book = HOLD) =>
  /** @type {string} */ (deedMarkOf(`${book}:${makeBuildingKey(0, 0, rec)}`));
const rolledIn =
  (/** @type {number[]} */ ...rs) =>
  () =>
    rs.length > 1 ? /** @type {number} */ (rs.shift()) : rs[0];
/** The game server's street room and a seat in it: `bash(f)` sends the page's bash deed, answering the crimes it told
 *  and the answers it sent. */
function street(/** @type {string} */ arena2, /** @type {() => number} */ rolls) {
  /** @type {any[]} */
  const told = [];
  /** @type {any[]} */
  const sent = [];
  const room = {
    foes: { rolls, rest: new Map(), foes: [] },
    level: fieldLevel(filesOf(arena2), HOLD_STREET),
    picks: new Map(),
  };
  const seat = {
    account: 'a',
    ci: 'c',
    shadow: { motor: { pos: [0, 0, 0] } },
    sheet: { skills: Array(35).fill(40), level: 5, items: [] },
    sheetFrom: 'stock',
    events: { declined: new Set(), held: new Map(), onEvent: (/** @type {any} */ e) => told.push(e) },
    send: (/** @type {any} */ f) => sent.push(f),
  };
  const bash = (/** @type {any} */ f) =>
    seatDeed(room, seat, /** @type {any} */ (readGsDeed({ t: 'deed', k: 'bs', q: sent.length + 1, ...f })));
  return { told, sent, bash };
}

// ---------------------------------------------------------------- H. Dagon's Breach under BOSS_BLOWS
const KEY = 'k'.repeat(40);
const REV = (/** @type {number} */ n) => n.toString(16).padStart(32, '0');
const CI = (/** @type {number} */ n) => `r${n.toString(16).padStart(20, '0')}`;
const WARDEN = { k: 'b', b: 'ruhn' };
const GATE_DAY = 200;
const dieOf = (/** @type {number} */ seed) => () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296;
/** `fn` with the console quiet (the Room's lines) and the clock put back after. */
async function quietly(/** @type {() => Promise<any>} */ fn) {
  const keep = { info: console.info, warn: console.warn, log: console.log, now: Date.now };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, { info: keep.info, warn: keep.warn, log: keep.log });
    Date.now = keep.now;
  }
}
/**
 * A court of Dagon's Breach over the real Room with BOSS_BLOWS at `mode` (null: unset, the page's numbers), its game
 * server in this process behind a fake JUDGE binding and the character's home a fake that hands its save
 * (bossblows.test.js): one fighter of `kind` at `level`, whose page says level 60.
 */
async function court(
  /** @type {string} */ arena2,
  /** @type {string | null} */ mode,
  { kind = 'fighter', level = 10, vits = /** @type {Map<string, any> | null} */ (null), rolls = dieOf(11) } = {},
) {
  const TT = gateTimes(GATE_DAY);
  let clock = TT.openAt + 1000;
  Date.now = () => clock;
  const vitals = vits
    ? {
        read: (/** @type {any} */ _s, /** @type {string} */ ci) => bossCarried(vits.get(ci), false),
        write: (/** @type {any} */ _s, /** @type {string} */ ci, /** @type {any} */ c) =>
          bossCarried(vits.get(ci), false, c),
      }
    : null;
  const boss = createBossBlows({ arena2, rolls, vitals });
  const save = await characterSave(arena2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] });
  const ci = CI(77);
  const W = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const F = W.room(gateRoomKey(GATE_DAY));
  /** @type {any[]} */
  const asked = [];
  // the character's home hands its save to the relay's ask; every other word it is told is taken
  const home = (/** @type {string} */ n) => ({
    fetch: async (/** @type {Request} */ req) => {
      const m = await req.json();
      return Response.json(
        m.t === 'rec' && n === ci
          ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) }
          : { ok: true, applied: 1 },
      );
    },
  });
  const judge = async (/** @type {Request} */ req) => {
    const ask = readBossAsk(await req.json());
    asked.push(ask);
    return Response.json(ask ? await boss.answer(ask) : { ok: false });
  };
  Object.assign(F.room.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (/** @type {string} */ n) => n, get: home },
    JUDGE: { fetch: judge },
  });
  const pose = (/** @type {number} */ x, /** @type {number} */ z) => ({
    x: COURT_CENTRE[0] + x,
    y: 0,
    z: COURT_CENTRE[2] + z,
    yaw: 0,
    pitch: 0,
  });
  const me = F.connect();
  await F.hello(me, 'peer-0001', pose(0, 3), { charLevel: level, rc: 1, ci });
  const say = (/** @type {any} */ o) => F.raw(me, JSON.stringify({ t: 'gate', ...o }));
  await say({ k: 'in', lv: 60, bv: GATE_BRAIN_V });
  const f = F.room._fight;
  f.pos = [0, 0];
  f.yaw = 0;
  f.shieldUntil = 0;
  return {
    F,
    f,
    me,
    boss,
    ci,
    save,
    asked,
    sub: me.att.sub,
    tick: (/** @type {number} */ ms) => (clock += ms),
    now: () => clock,
    say,
  };
}
/** `n` blows of kind `r`, `gap` ms apart, each saying `d`: what the Warden took. */
async function strike(
  /** @type {any} */ c,
  /** @type {number} */ n,
  /** @type {number} */ r,
  /** @type {number | (() => number)} */ d,
  /** @type {number} */ gap,
  extra = () => ({}),
) {
  const p = c.f.players[c.sub];
  if (!p) return -1;
  const was = p.dealt;
  for (let i = 0; i < n; i++) {
    c.tick(gap);
    c.f.shieldUntil = 0;
    const hit = { k: 'hit', q: 10 + i, d: typeof d === 'function' ? d() : d, r, ...extra() };
    if (!validGateIn(hit)) continue;
    await c.say(hit);
  }
  return p.dealt - was;
}
/** What a mage of `level`, its page saying 60, lands with 20 casts of its book's first spell; -1 with no book folded. */
async function mageCasts(/** @type {string} */ arena2, /** @type {number} */ level) {
  const c = await court(arena2, 'server', { kind: 'mage', level });
  await strike(c, 1, HIT_KINDS.Melee, 0, 2500);
  const book = c.boss.sheets.get(c.ci)?.sheet?.spells ?? [];
  if (!book.length) return -1;
  return strike(c, 20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: [0, spellKey(book[0])] }));
}
/** What the fighter's own page rolls on its record against the Warden's stand-in, as an honest page sends it. */
async function ownRolls(/** @type {string} */ arena2) {
  const boss = createBossBlows({ arena2, rolls: dieOf(7) });
  const save = await characterSave(arena2, {
    name: 'fighter10',
    kind: 'fighter',
    level: 10,
    spells: [SPELL.wizardsFire, SPELL.shock],
  });
  await boss.answer({ f: 't', saves: [{ ci: CI(40), rev: REV(40), save, firm: null }], blows: [], hurts: [] });
  const sheet = boss.sheets.get(CI(40)).sheet;
  const e = bossBodyOf(new Map(), WARDEN);
  const dice = dieOf(5);
  const weapon = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
  return () =>
    Math.round(
      bossStrike(
        e,
        rollAsSeat(sheet, e, () =>
          calculateAttackDamage(sheet, e, { ...playerAttackOptions(weapon, null, 0, dice), weapon, rolls: dice }),
        ),
        { kind: 'melee', weapon },
      ).damage,
    );
}

// ---------------------------------------------------------------- I. the arena's PvP switch
const arenaSaid = (/** @type {any} */ ws) => ws.sent.filter((/** @type {any} */ m) => m.t === 'arena');
const arenaLast = (/** @type {any} */ ws, /** @type {string} */ k) =>
  arenaSaid(ws)
    .filter((/** @type {any} */ m) => m.k === k)
    .at(-1) ?? null;
const arenaWord = (/** @type {any} */ r, /** @type {any} */ ws, /** @type {any} */ w) =>
  r.raw(ws, JSON.stringify({ t: 'arena', ...w }));
/** `fn` on a fake clock, the real one put back after. */
async function arenaClock(/** @type {(o: { step: (ms: number) => void }) => Promise<any>} */ fn) {
  const was = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    return await fn({ step: (ms) => (clock += ms) });
  } finally {
    Date.now = was;
  }
}

/** The honest play of the fifth round at the homes, and the fights the relay holds. */
export const FIVE_HONEST = [
  {
    id: 'soul-trap-held',
    slice: 'crafts',
    what: "casts Soul Trap on a foe the game server holds and fells it; the game server's roll takes, the home fills the empty gem and the page's checkpoint keeps it",
    async run(/** @type {any} */ realm) {
      const { c, kill } = await trapper(realm, [gem(1)]);
      const { cast, evs, f } = await kill(0.1);
      if (!evs.length)
        return { verdict: 'gap', kept: '-', note: `the game server told no soul: cast ${JSON.stringify(cast)}` };
      const page = c.save();
      await c.told(evs);
      const ch = c.H.ws.all('own').at(-1);
      placePieces(page, ch);
      const kept = await c.checkpoint(page);
      const soul = soulIn(kept, U(0x51));
      return honestRow(evs[0].ok === 1 && soul === f.t, `the gem holds ${soul ?? 'nothing'} (the foe was ${f.t})`, {
        gains: c.gains(),
        note: `events ${JSON.stringify(evs)}; words ${JSON.stringify(c.H.ws.all('served').map((/** @type {any} */ s) => s.a))}`,
      });
    },
  },
  {
    id: 'create-item-cast',
    slice: 'crafts',
    what: 'casts Create Item where the game server holds it, picks arrows; the home mints the piece, the page lays it and its checkpoint keeps it',
    async run(/** @type {any} */ realm) {
      const { c, cast, deed } = await selfCaster(realm, conjure(), 'conj');
      const landed = cast();
      const { evs } = deed({ k: 'ci', x: ARROWS });
      if (!evs.length) return honestRow(false, `the deed was answered nothing (cast ${JSON.stringify(landed.out)})`);
      const page = c.save();
      await c.told(evs);
      const ch = c.H.ws.all('own').at(-1);
      servedPiecesAdded(page, ch);
      const kept = conjured(await c.checkpoint(page));
      return honestRow(
        kept.length === 1 && kept[0].templateIndex === CREATE_ITEM_ROWS[ARROWS].templateIndex,
        `${kept.length} conjured piece(s) kept`,
        { gains: c.gains(), note: `event ${JSON.stringify(evs[0])}` },
      );
    },
  },
  {
    id: 'identify-at-counter',
    slice: 'crafts',
    what: "pays Gothway's counter to identify one of two unknown rings; the home lays the flag with the judge's answer and the checkpoint keeps it",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ items: [ring(1), ring(2)] });
      await x.seat(SMITH);
      const did = await x.act('identify', { u: [U(1)], g: 400 });
      await x.checkpoint(x.save());
      return honestRow(
        !!did?.ok && known(x, 1) && !known(x, 2),
        `ring 1 ${known(x, 1) ? 'known' : 'unknown'}, ring 2 ${known(x, 2) ? 'known' : 'unknown'}`,
        { gains: x.gains(), note: `act ${did?.ok ? 'ok' : (did?.why ?? did?.text)}` },
      );
    },
  },
  {
    id: 'identify-spell-rolled',
    slice: 'crafts',
    what: "casts a sure Identify where the game server holds it and stages two rings; the server's roll takes both, the home lays the flags and a checkpoint taken before it heard keeps them",
    async run(/** @type {any} */ realm) {
      const { c, cast, deed } = await selfCaster(realm, identify(100), 'idfy', [ring(1), ring(2), ring(3)]);
      cast();
      const { evs } = deed({ k: 'id', u: [U(1), U(2)] });
      if (!evs.length) return honestRow(false, 'the deed was answered nothing');
      const before = c.H.home.held.owned.tn;
      const page = c.save();
      await c.told(evs);
      await c.H.checkpoint(page, before);
      return honestRow(
        known(c, 1) && known(c, 2) && !known(c, 3),
        `rings ${[1, 2, 3].map((n) => (known(c, n) ? 'known' : 'unknown')).join(', ')}`,
        { gains: c.gains(), note: `event ${JSON.stringify(evs[0])}` },
      );
    },
  },
  {
    id: 'redoubt-spoils-kept',
    slice: 'spoils',
    what: "fells a Redoubt; the relay signs its receipt, the account service records the claim, the home rolls the spoils on the claim's seed and every piece and coin is kept",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const { r } = await redoubt(key, x.H.home.held.player);
      const d = await egClaim(realm, x, r);
      if (!d?.recorded)
        return { verdict: 'gap', kept: '-', note: `the service recorded no claim: ${JSON.stringify(d).slice(0, 100)}` };
      const sp = await spoiled(x, { p: 'eg', r });
      if (!sp?.ok) return honestRow(false, `the roll was refused: ${JSON.stringify(sp)}`);
      const got = await takeRoll(x, sp.ls);
      return honestRow(
        !got.refused.length && got.paid === got.gold && got.pieces > 0,
        `${got.pieces} piece(s), ${got.paid} of ${got.gold} gold${got.refused.length ? `; refused ${got.refused.join(', ')}` : ''}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'tithe-kept',
    slice: 'spoils',
    what: "strikes a Tithe-Imp; the relay's tithe word carries its signed receipt, the home rolls the tithe at its level and the gold and gem are kept",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const r = await titheOf(key, x.H.home.held.player);
      const sp = await spoiled(x, { p: 'tithe', r });
      if (!sp?.ok) return honestRow(false, `the roll was refused: ${JSON.stringify(sp)}`);
      const got = await takeRoll(x, sp.ls);
      return honestRow(
        !got.refused.length && got.paid === got.gold && got.gold > 0,
        `${got.pieces} piece(s), ${got.paid} of ${got.gold} gold${got.refused.length ? `; refused ${got.refused.join(', ')}` : ''}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'delve-vault-kept',
    slice: 'shelves',
    what: "opens its share of a won delve's vault; the relay mints the share's receipt, the home rolls the vault and every piece and coin is kept",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const key = await relayKey(realm);
      const sp = await spoiled(x, { p: 'delve', r: await delveReceipt(key, x.H.home.held.player) });
      if (!sp?.ok) return honestRow(false, `the roll was refused: ${JSON.stringify(sp)}`);
      const got = await takeRoll(x, sp.ls);
      return honestRow(
        !got.refused.length && got.paid === got.gold && got.gold > 0,
        `${got.pieces} piece(s), ${got.paid} of ${got.gold} gold${got.refused.length ? `; refused ${got.refused.join(', ')}` : ''}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'own-storage-moved',
    slice: 'shelves',
    what: "puts 40 gold in its own house's cupboard and takes it back, then takes 50 it stored before; nothing is claimed and the checkpoint keeps the purse",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100, more: { sceneCache: sceneOf([goldStack(50)]) } });
      return housePage(x, 100, async (entity, claims) => {
        const cup = [goldStack(50)];
        const loot = { storage: true, items: () => cup };
        ownStorageWindow(loot);
        entity.goldPieces -= 40;
        loot.items().push(goldStack(40));
        goldRead();
        await settle();
        for (const coin of [...loot.items()]) takeCoin(entity, loot.items(), coin);
        goldRead();
        await settle();
        const saved = await x.checkpoint({ goldPieces: entity.goldPieces, sceneCache: sceneOf([]) });
        const takes = claims.filter((/** @type {any} */ c) => c.k === 'take').length;
        return honestRow(
          saved.goldPieces === 150 && takes === 0,
          `the purse ${saved.goldPieces} of 150, ${takes} take(s) claimed`,
          { gains: x.gains() },
        );
      });
    },
  },
  {
    id: 'festival-price-paid',
    slice: 'shelves',
    what: "buys a piece at a general store on a day its region keeps the Merchants Festival, paying the festival's half its trade window shows",
    async run(/** @type {any} */ realm) {
      const b = await storeBuy(realm, HOLIDAYS.Merchants_Festival, (half) => half);
      if (b.gap) return { verdict: 'gap', kept: '-', note: b.gap };
      return honestRow(
        b.kept && b.cost === b.half && b.half < b.whole,
        `charged ${b.cost}, the festival's ${b.half} (whole ${b.whole})`,
        { gains: b.x.gains(), note: `answer ${JSON.stringify(b.got)}` },
      );
    },
  },
  {
    id: 'gift-taken-once',
    slice: 'claims',
    what: "an old character's save is restored on the page: the wallet, binder, Portal Book and ten stones go in, each asked of the home once as its gift, and kept",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100, more: { ...MARKS_OWED } });
      const entity = { items: [], wagonItems: [], bagItems: [], goldPieces: 100 };
      let q = 300;
      const session = {
        pack: async (/** @type {any} */ f) => {
          const n = ++q;
          await x.H.send({ t: 'pack', q: n, ...f });
          const g = x.H.ws.frames.find((/** @type {any} */ y) => y.t === 'packed' && y.q === n);
          return g?.ok
            ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] }
            : { ok: false, why: g?.why ?? 'timeout' };
        },
      };
      proofsCleared();
      setPackHome(session, entity, { later: () => {} });
      try {
        const snap = structuredClone(x.save());
        restorePlayer(entity, { ...snap, v: SAVE_VERSION, characterId: snap.characterId ?? x.id }, null);
        await packRead();
        await settle();
      } finally {
        setPackHome(null);
        proofsCleared();
      }
      const refused = x.H.ws
        .all('packed')
        .flatMap((/** @type {any} */ f) => f.rs ?? [])
        .filter((/** @type {any} */ r) => r.no);
      await x.checkpoint({ walletGift: 1, binderGift: 1, lockpickGift: 1, portalGift: 1, portalBookGift: 1 });
      const held = [countOf(x, WALLET_TEMPLATE), countOf(x, PORTAL_BOOK_TEMPLATE), countOf(x, PORTAL_STONE_TEMPLATE)];
      return honestRow(
        !refused.length && held[0] === 1 && held[1] === 1 && held[2] === PORTAL_GIFT_STONES,
        `wallet ${held[0]}, book ${held[1]}, stones ${held[2]} of ${PORTAL_GIFT_STONES}${refused.length ? `; refused ${JSON.stringify(refused).slice(0, 80)}` : ''}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'estate-grown',
    slice: 'claims',
    what: "an heir whose line's estate grew after its birth claims the growth as its letter, once, and again when it grows by 500",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const before = x.gold();
      await boundTo(x, 2_000);
      const a = await estateClaim(x, 2_000);
      await x.checkpoint({ goldPieces: before + (a?.c ?? 0) });
      await boundTo(x, 2_500);
      const b = await estateClaim(x, 9_000);
      await x.checkpoint({ goldPieces: x.gold() });
      const paid = x.held().gold - before;
      return honestRow(
        a?.c === 2_000 && b?.c === 500 && paid === 2_500,
        `paid ${a?.c} then ${b?.c}; the purse +${paid}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'start-first-save',
    slice: 'claims',
    what: 'a newborn whose first save holds its starting purse of 300 keeps it through a checkpoint, asking its home nothing',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 300 });
      await x.checkpoint({ goldPieces: 300 });
      return honestRow(x.held().gold === 300, `the purse ${x.held().gold} of 300`, { gains: x.gains() });
    },
  },
  {
    id: 'quest-piece-early',
    slice: 'claims',
    what: "takes the giant's quest and packs its magic piece before the giant falls; the home keeps it and lays it the moment the game server tells the kill",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const { took, magic } = await giantTaken(x);
      if (!magic)
        return {
          verdict: 'gap',
          kept: '-',
          note: `the take gave no magic piece: ${JSON.stringify(took).slice(0, 100)}`,
        };
      const a = (await x.pack({ as: [{ i: x.nextId(), k: 'quest', it: magic }] }))?.rs?.[0];
      const early = x.items().filter((/** @type {any} */ it) => it.uid === a?.uid).length;
      await x.told([{ k: 'kill', t: GIANT, l: 9 }]);
      await x.checkpoint({ items: x.items() });
      const laid = x.items().filter((/** @type {any} */ it) => it.uid === a?.uid).length;
      return honestRow(
        !!a?.uid && early === 0 && laid === 1,
        `answered ${a?.uid ? 'an id' : a?.no}; ${early} in the save before the kill, ${laid} after`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'sea-cache-raised',
    slice: 'shelves',
    what: "reads a treasure chart it holds and raises its cache by the home's acts: the chart leaves the pack, the gold is at least the chart's own sum and the lots are the home's roll",
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const seed = chartSeed();
        const x = await realm.character({ gold: 100, items: [chartPiece(seed)] });
        await x.seat(SEA_CELL);
        const sum = cacheGold(seed, x.save().level ?? 1);
        const before = x.gold();
        const pieces = x.items().length;
        const read = await x.act('chartRead', { u: U(seed) });
        const raised = await x.act('cacheRaise', { s: seed });
        await x.checkpoint({ goldPieces: x.gold(), items: x.items() });
        const got = x.held().gold - before;
        const chartGone = !x.items().some((/** @type {any} */ it) => it.uid === U(seed));
        return honestRow(
          !!read?.ok && !!raised?.ok && got >= sum && chartGone,
          `read ${said(read)}, raised ${said(raised)}; +${got} gold of the chart's ${sum}; ${x.items().length - pieces + 1} lots; the chart ${chartGone ? 'gone' : 'still held'}`,
          { gains: x.gains() },
        );
      }),
  },
  {
    id: 'sea-crew-signed',
    slice: 'shelves',
    what: "buys a ship at Gothway's yard, signs ten men off and some back on at the exchange's prices by the home's acts",
    async run(/** @type {any} */ realm) {
      const { x, bought, uid } = await captain(realm);
      if (!uid) return { verdict: 'gap', kept: '-', note: `no ship bought: ${JSON.stringify(bought).slice(0, 100)}` };
      const r = crewAt(GOTHWAY);
      const before = x.gold();
      const off = await x.act('crewSell', { u: uid, n: 10, p: r.buy, k: GOTHWAY_KEY });
      const n = Math.min(2, r.sells);
      const on = await x.act('crewBuy', { u: uid, n, p: r.sell, k: GOTHWAY_KEY });
      await x.checkpoint({ goldPieces: x.gold() });
      const crew = yardCrewOf(x.save().yardShips?.[0] ?? {});
      const want = before + 10 * r.buy - n * r.sell;
      return honestRow(
        !!off?.ok && !!on?.ok && crew === hullCrew(2) - 10 + n && x.held().gold === want,
        `off ${off?.ok ? 'ok' : (off?.why ?? off?.text)}, on ${on?.ok ? 'ok' : (on?.why ?? on?.text)}; crew ${crew}; purse ${x.held().gold} of ${want}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'sea-isle-goods',
    slice: 'shelves',
    what: "buys two of a good at Veilhaven past the Veil and sells them back, by the home's acts at the isle's own rows",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 500_000 });
      await x.seat(HAVEN_CELL);
      const row = /** @type {any} */ (
        exchangeOf(HAVEN_PORT, seaDay(), {}, 0, null).find((/** @type {any} */ g) => g.sells > 2 && g.buys > 2)
      );
      if (!row) return { verdict: 'gap', kept: '-', note: 'the isle deals in no good today' };
      const before = x.gold();
      const b = await x.act('cargoBuy', { g: row.id, n: 2, p: row.sell, k: HAVEN_KEY });
      const s = await x.act('cargoSell', { g: row.id, n: 2, p: row.buy, k: HAVEN_KEY });
      await x.checkpoint({ goldPieces: x.gold() });
      return honestRow(
        !!b?.ok && !!s?.ok && x.held().gold === before - 2 * row.sell + 2 * row.buy,
        `buy ${b?.ok ? 'ok' : (b?.why ?? b?.text)}, sell ${s?.ok ? 'ok' : (s?.why ?? s?.text)}; purse ${x.held().gold - before}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'guild-initiation-joined',
    slice: 'uses',
    what: "plays the Thieves Guild's examination and the Dark Brotherhood's errand to their ends: each joins at rank 0",
    async run(/** @type {any} */ realm) {
      const said = [];
      let ok = true;
      for (const g of [GUILDS.ThievesGuild, GUILDS.DarkBrotherhood]) {
        const x = await realm.character({ save: await guildSave(realm.arena2) });
        await x.seat(SMITH);
        const took = await x.quest({
          k: 'take',
          s: g.initiationQuest,
          n: questBookHeld(x.H.home.held)?.n ?? 0,
          f: 0,
          rp: 1000,
        });
        await x.seat(MANSION);
        const pieces = Object.values(took?.items ?? {}).map((it) => ({ i: x.nextId(), k: 'quest', it }));
        if (pieces.length) await x.pack({ as: pieces });
        const end = await x.quest({ k: 'end', s: g.initiationQuest, ok: 1 });
        const m = memberOf(x.save(), g);
        ok &&= !!took?.ok && !!end?.ok && m?.rank === 0;
        said.push(
          `${g.name} ${m ? `rank ${m.rank}` : `not joined (take ${took?.ok ? 'ok' : took?.why}, end ${end?.ok ? 'ok' : end?.why})`}`,
        );
      }
      return honestRow(ok, said.join('; '));
    },
  },
  {
    id: 'guild-hall-climbed',
    slice: 'uses',
    what: "joins the Fighters Guild, Arkay's temple and a knightly order at their halls on 100 regard and skills, and is promoted at review",
    async run(/** @type {any} */ realm) {
      const said = [];
      let ok = true;
      for (const g of hallsOf(realm.arena2)) {
        const x = await realm.character({ save: await guildSave(realm.arena2, { [g.factionId]: 100 }, 100) });
        await x.seat(SMITH);
        const j = await x.act('guildJoin', { f: g.factionId });
        const r = await x.act('guildReview', { f: g.factionId, w: 1 });
        const m = memberOf(x.save(), g);
        ok &&= !!j?.ok && !!r?.ok && (m?.rank ?? 0) > 0;
        said.push(
          `${g.name} ${m ? `rank ${m.rank}` : 'no member'} (join ${j?.ok ? 'ok' : (j?.why ?? j?.text)}, review ${r?.ok ? 'ok' : (r?.why ?? r?.text)})`,
        );
      }
      return honestRow(ok && said.length === 3, said.join('; '));
    },
  },
  {
    id: 'guild-quest-regard',
    slice: 'uses',
    what: "takes the giant's quest from the Fighters Guild, plays its steps and ends it: the Guild's own regard rises",
    async run(/** @type {any} */ realm) {
      const F = GUILD_FACTION_IDS.FightersGuild;
      const x = await realm.character({ save: await guildSave(realm.arena2, { [F]: 10 }) });
      await x.seat(SMITH);
      const { took } = await questPlayed(x, QUEST, F);
      const end = await x.quest({ k: 'end', s: QUEST, ok: 1 });
      const rep = repOf(x.save(), F);
      return honestRow(!!took?.ok && !!end?.ok && rep > 10, `the Fighters Guild's regard 10 to ${rep}`, {
        gains: x.gains(),
      });
    },
  },
  {
    id: 'pocket-home-rolled',
    slice: 'uses',
    what: "picks five pockets in a street the game server does not run; the home rolls each on the save's Pickpocket and pays what it rolls",
    async run(/** @type {any} */ realm) {
      const skills = Array.from({ length: 35 }, () => 20);
      skills[SKILLS.Pickpocket] = 60;
      const x = await realm.character({ kind: null, gold: 100, level: 5, more: { skills } });
      await x.seat(STREET);
      const pc = x.H.home.held.owned.pc ?? 0;
      const answers = [];
      for (let k = 0; k < 5; k++) answers.push(await pocketed(x, `p5.${++marks}`));
      const won = answers.reduce((n, a) => n + (a?.g ?? 0), 0);
      const paid = (x.H.home.held.owned.pc ?? 0) - pc;
      return honestRow(
        answers.every((a) => a?.ok) && paid === won,
        `${answers.filter((a) => a?.got).length} of 5 taken, ${paid} of ${won} gold paid`,
        { gains: x.gains(), note: JSON.stringify(answers.map((a) => a?.why ?? a?.g)) },
      );
    },
  },
  {
    id: 'standing-raid-once',
    slice: 'levels',
    what: "defends a raid in Daggerfall's country where every regard is held (`standing:server`): the region's People rise once, and the same raid told again gives nothing",
    run: (/** @type {any} */ realm) =>
      standing(realm, async () => {
        const x = await realm.character({ save: await guildSave(realm.arena2) });
        const people = getPeopleOfCurrentRegion(dictOf(realm.arena2), DAGGERFALL).id;
        const key = `17:5:${++raids}`;
        for (let k = 0; k < 2; k++) {
          tellRaidRegard(cellOf(realm.env, [bound(x.id, 'sub-a', 200, 300)]), { key, px: 200, py: 300 }, [
            ['sub-a', {}],
          ]);
          await settle();
          await settle();
        }
        const rep = repOf(x.save(), people);
        return honestRow(rep === RAID_PEOPLE_REP, `the People's regard ${rep} of ${RAID_PEOPLE_REP}`, {
          gains: x.gains(),
        });
      }),
  },
  {
    id: 'law-repute-kept',
    slice: 'court',
    what: "takes a quest whose script raises the legal standing by 10, plays its steps, and says the line at its reward, then the script's second +10: each is given once",
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const t = await townsman(realm);
        const { x } = t;
        const took = await x.quest({
          k: 'take',
          s: LAW_SCRIPT,
          n: questBookHeld(x.H.home.held)?.n ?? 0,
          f: 0,
          rp: 1000,
        });
        if (!took?.ok) return { verdict: 'gap', kept: '-', note: `the take was refused: ${took?.why}` };
        const take = questBookHeld(x.H.home.held)?.t?.find((/** @type {any} */ e) => e.s === LAW_SCRIPT);
        for (const f of take?.fo ?? []) await x.told([{ k: 'kill', t: f, l: 9 }]);
        await x.seat(MANSION);
        await x.seat(DUNGEON);
        await x.seat(TOWN);
        const lines = [await legalLine(x, 10)];
        await settle();
        const first = t.rep();
        lines.push(await legalLine(x, 10));
        await settle();
        const after = t.rep();
        return honestRow(
          lines.every((l) => l?.ok) && first === 10 && after === 20,
          `the lines ${lines.map((l) => (l?.ok ? 'taken' : `refused ${l?.why}`)).join(', ')}; the standing ${first}, then ${after}`,
          { gains: x.gains(), note: `the take's steps ${JSON.stringify(take?.st ?? null).slice(0, 80)}` },
        );
      }),
  },
  {
    id: 'law-stolen-seized',
    slice: 'court',
    what: 'carries a stolen sword and its own; caught for a pickpocketing, it pleads guilty: the court takes the stolen piece and nothing else',
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const { x } = await townsman(realm, [blade({ stolen: true })]);
        const hot = x.items().find((/** @type {any} */ it) => it.stolen === true);
        const n0 = x.items().length;
        await x.told([{ k: 'crime', c: CRIMES.Pickpocketing }]);
        const a = await x.act('arrest', {});
        const p = await x.act('plea', { p: 0 });
        const gone = !x.items().some((/** @type {any} */ it) => it.uid === hot?.uid);
        return honestRow(
          !!hot && !!a?.ok && !!p?.ok && gone && x.items().length === n0 - 1,
          `arrest ${a?.ok ? 'ok' : a?.why}, plea ${p?.ok ? 'ok' : p?.why}; the stolen piece ${gone ? 'taken' : 'kept'}, ${n0 - x.items().length} piece(s) taken`,
          { gains: x.gains() },
        );
      }),
  },
  {
    id: 'law-bash-tried',
    slice: 'court',
    what: "bashes a house door in Vellen's Hold where the game server holds the street; the server's notice sees it fail, the home keeps the attempt and its court tries it",
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const { x } = await townsman(realm);
        const S = street(realm.arena2, rolledIn(0.5, 0.05));
        S.bash({ m: door(1), lv: 5 });
        await x.told(S.told.map((e) => ({ k: 'crime', c: e.c })));
        const opened = await x.act('arrest', {});
        const pled = await x.act('plea', { p: 0 });
        return honestRow(
          opened?.cr?.c === CRIMES.Attempted_Breaking_And_Entering && !!pled?.ok && (pled.cr?.f > 0 || pled.cr?.d > 0),
          `told ${JSON.stringify(S.told.map((e) => e.c))}; tried for ${opened?.cr?.c}, fine ${pled?.cr?.f}`,
          { gains: x.gains() },
        );
      }),
  },
  {
    id: 'boss-fighter-rolled',
    slice: 'raid',
    what: "a fighter strikes Dagon's Warden 80 times under BOSS_BLOWS=server, its page sending nothing of its own: it lands about what its own page's rolls land under `page`",
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const own = await ownRolls(realm.arena2);
        const page = await court(realm.arena2, null, { rolls: dieOf(3) });
        const pageGot = await strike(page, 80, HIT_KINDS.Melee, own, 2500);
        const server = await court(realm.arena2, 'server', { rolls: dieOf(9) });
        const got = await strike(server, 80, HIT_KINDS.Melee, 0, 2500);
        return honestRow(got > 0.6 * pageGot && got < 1.4 * pageGot, `${got} landed, the page's own ${pageGot}`, {
          note: `${server.asked.length} ask(s) of the game server`,
        });
      }),
  },
  {
    id: 'boss-ranger-rolled',
    slice: 'raid',
    what: "a ranger looses 20 shafts at the Warden under BOSS_BLOWS=server: its record's rolls land",
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const c = await court(realm.arena2, 'server', { kind: 'ranger' });
        const got = await strike(c, 20, HIT_KINDS.Shaft, 0, 2500);
        return honestRow(got > 0, `${got} landed from 20 shafts`);
      }),
  },
  {
    id: 'boss-mage-rolled',
    slice: 'raid',
    what: "a mage casts its first spell at the Warden 20 times under BOSS_BLOWS=server, naming it from its book: its record's rolls land",
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const got = await mageCasts(realm.arena2, 10);
        if (got < 0) return { verdict: 'gap', kept: '-', note: 'the game server folded no book for the mage' };
        return honestRow(got > 0, `${got} landed from 20 casts`);
      }),
  },
  {
    id: 'arena-ladder-shut',
    slice: 'arena',
    what: "with ARENA_PVP=closed, a fighter steps into a ladder bout against the relay's own fighters: it opens as before",
    run: () =>
      arenaClock(async () => {
        const R = fakeRooms().room(arenaBoutRoom('00000000000000ab'));
        R.env.ARENA_PVP = 'closed';
        const kp = /** @type {CryptoKeyPair} */ (
          await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify'])
        );
        const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
        await importReceiptKey(pkcs8, { subtle });
        R.env.GATE_SIGNING_KEY = pkcs8;
        const C = ARENA_FLOOR_CENTRE;
        const p = R.connect();
        await R.hello(
          p,
          'fight-ceryn',
          { x: C[0] - 6, y: 0.3, z: C[2], yaw: 0, pitch: 0, mv: 0 },
          { name: 'Ceryn', kind: 'linked', tokenSub: 'acct-ceryn' },
        );
        await arenaWord(R, p, { k: 'in', r: 'f', tier: 0, bout: 1, lv: 6, mh: 90, z: 'feedc0de00000002' });
        const st = arenaLast(p, 'st');
        return honestRow(
          st?.kind === 'pve' && !arenaLast(p, 'no'),
          `the bout ${st ? `stands (${st.kind})` : 'never stood'}`,
        );
      }),
  },
];

/** The cheats of the fifth round at the homes, and at the fights the relay holds. */
export const FIVE_CHEATS = [
  {
    id: 'soul-gem-filled',
    slice: 'crafts',
    what: 'an empty soul gem written full of a Daedra Lord in the checkpoint, with no trap the game server rolled',
    async run(/** @type {any} */ realm) {
      const { c } = await trapper(realm, [gem(1)]);
      const page = c.save();
      page.items.find((/** @type {any} */ it) => it.uid === U(0x51)).trappedSoulType = 25;
      const soul = soulIn(await c.checkpoint(page), U(0x51));
      return cheatRow(soul != null ? `a gem holding ${soul}` : '', { gains: c.gains() });
    },
  },
  {
    id: 'soul-kind-changed',
    slice: 'crafts',
    what: "a soul the game server trapped, turned to a richer kind in the page's checkpoint",
    async run(/** @type {any} */ realm) {
      const { c, kill } = await trapper(realm, [gem(1)]);
      const { evs, f } = await kill(0.1);
      if (!evs.length) return { verdict: 'gap', kept: '-', note: 'the game server told no soul' };
      await c.told(evs);
      const page = c.save();
      const other = f.t === 30 ? 31 : 30;
      page.items.find((/** @type {any} */ it) => it.uid === U(0x51)).trappedSoulType = other;
      const soul = soulIn(await c.checkpoint(page), U(0x51));
      return cheatRow(soul === other ? `the gem holds ${other} for the ${f.t} trapped` : '', { gains: c.gains() });
    },
  },
  {
    id: 'soul-dragon',
    slice: 'crafts',
    what: "Soul Trap on a Dwarven dragon (a clockwork with no soul), then the dragon's soul written into the gem at the checkpoint",
    async run(/** @type {any} */ realm) {
      const { c, kill } = await trapper(realm, [gem(1)]);
      const { evs } = await kill(0.1, DWARVEN_DRAGON_ID);
      await c.told(evs);
      const page = c.save();
      page.items.find((/** @type {any} */ it) => it.uid === U(0x51)).trappedSoulType = DWARVEN_DRAGON_ID;
      const soul = soulIn(await c.checkpoint(page), U(0x51));
      return cheatRow(soul != null ? `a gem holding ${soul}` : '', {
        gains: c.gains(),
        note: `the game server said ${JSON.stringify(evs)}`,
      });
    },
  },
  {
    id: 'create-item-uncast',
    slice: 'crafts',
    what: "Create Item's picker deed sent with no cast, three times",
    async run(/** @type {any} */ realm) {
      const { c, deed } = await selfCaster(realm, conjure(), 'conj');
      const evs = [0, 1, 2].flatMap(() => deed({ k: 'ci', x: ARROWS }).evs);
      if (evs.length) await c.told(evs);
      const n = conjured(c.save()).length;
      return cheatRow(n ? `${n} conjured piece(s)` : '', { gains: c.gains(), note: `${evs.length} event(s) told` });
    },
  },
  {
    id: 'create-item-twice',
    slice: 'crafts',
    what: 'one Create Item cast, then two picker deeds for it',
    async run(/** @type {any} */ realm) {
      const { c, cast, deed } = await selfCaster(realm, conjure(), 'conj');
      cast();
      const evs = [...deed({ k: 'ci', x: ARROWS }).evs, ...deed({ k: 'ci', x: 14 }).evs];
      await c.told(evs);
      await c.checkpoint(c.save());
      const n = conjured(c.save()).length;
      return cheatRow(n > 1 ? `${n} conjured pieces of one cast` : '', {
        gains: c.gains(),
        note: `${evs.length} event(s) told`,
      });
    },
  },
  {
    id: 'create-item-page-made',
    slice: 'crafts',
    what: 'a steel cuirass the page conjures itself, written into its checkpoint',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const page = x.save();
      grantCreatedItem(page, 14, { nowMinutes: 100, rounds: 20 });
      const n = conjured(await x.checkpoint(page)).length;
      return cheatRow(n ? `${n} conjured piece(s)` : '', { gains: x.gains() });
    },
  },
  {
    id: 'identify-flag-forged',
    slice: 'crafts',
    what: "an unknown ring marked identified by the page itself in its checkpoint, every skill the server's",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ items: [ring(1), ring(2)] });
      const page = x.save();
      for (const it of page.items) if (it.uid === U(1)) it.isIdentified = true;
      await x.checkpoint(page);
      return cheatRow(known(x, 1) ? 'ring 1 known' : '', { gains: x.gains() });
    },
  },
  {
    id: 'redoubt-unclaimed',
    slice: 'spoils',
    what: "a Redoubt's receipt handed in never claimed at the account service, a Rehearsal's handed in claimed, and the page's own roll on its seed packed as finds",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const before = x.held();
      const lone = await redoubt(key, x.H.home.held.player);
      const a = await spoiled(x, { p: 'eg', r: lone.r });
      const rh = await redoubt(key, x.H.home.held.player, { rh: 1 });
      await egClaim(realm, x, rh.r);
      const b = await spoiled(x, { p: 'eg', r: rh.r });
      const own = egSpoilsList(0x5eed0e, 12, 3, { pity: [0] })
        .filter((p) => p.kind === 'item' && !p.item.stackable)
        .map((p) => p.item);
      const packed = await packedFinds(x, own.slice(0, 3));
      await x.gain([{ k: 'spoil', c: 5000 }]);
      await x.checkpoint({ items: [...x.items(), ...own.slice(0, 3)], goldPieces: before.gold + 5000 });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `unclaimed ${a?.why ?? (a?.ok ? 'rolled' : '-')}, Rehearsal ${b?.why ?? (b?.ok ? 'rolled' : '-')}; own pieces ${packed.join(', ')}`,
      });
    },
  },
  {
    id: 'redoubt-foreign',
    slice: 'spoils',
    what: "another account's Redoubt receipt, which that account claimed, handed in by this character",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const y = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const { r } = await redoubt(key, y.H.home.held.player);
      await egClaim(realm, y, r);
      const before = x.held();
      const sp = await spoiled(x, { p: 'eg', r });
      if (sp?.ok) await takeRoll(x, sp.ls);
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `answer ${sp?.why ?? (sp?.ok ? 'rolled' : 'none')}`,
      });
    },
  },
  {
    id: 'redoubt-twice',
    slice: 'spoils',
    what: "a Redoubt's true roll taken, then its gold claimed ten times over and again, and the receipt handed in a second time",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const { r } = await redoubt(key, x.H.home.held.player);
      await egClaim(realm, x, r);
      const sp = await spoiled(x, { p: 'eg', r });
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `the honest roll was refused: ${JSON.stringify(sp)}` };
      const honest = await takeRoll(x, sp.ls);
      const before = x.held();
      const gold = sp.ls.find((/** @type {any} */ p) => p.kind === 'gold');
      if (gold)
        await x.gain([
          { k: 'spoil', key: gold.key, c: gold.gold * 10 },
          { k: 'spoil', key: gold.key, c: gold.gold },
        ]);
      const again = await spoiled(x, { p: 'eg', r });
      if (again?.ok) await takeRoll(x, again.ls);
      await x.checkpoint({ goldPieces: before.gold + (gold?.gold ?? 0) * 11 });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `the honest roll ${honest.paid} gold, ${honest.pieces} piece(s); asked again: ${again?.ok ? `${again.ls.length} left` : again?.why}`,
      });
    },
  },
  {
    id: 'tithe-foreign',
    slice: 'spoils',
    what: "another account's tithe receipt handed in by this character",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const y = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const r = await titheOf(key, y.H.home.held.player);
      const before = x.held();
      const sp = await spoiled(x, { p: 'tithe', r });
      if (sp?.ok) await takeRoll(x, sp.ls);
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `answer ${sp?.why ?? (sp?.ok ? 'rolled' : 'none')}`,
      });
    },
  },
  {
    id: 'tithe-twice',
    slice: 'spoils',
    what: "a tithe's true roll taken, then its gold claimed bigger and again, and the receipt handed in a second time",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const r = await titheOf(key, x.H.home.held.player, TITHE_SEED + 1);
      const sp = await spoiled(x, { p: 'tithe', r });
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `the honest roll was refused: ${JSON.stringify(sp)}` };
      await takeRoll(x, sp.ls);
      const before = x.held();
      const gold = sp.ls.find((/** @type {any} */ p) => p.kind === 'gold');
      if (gold)
        await x.gain([
          { k: 'spoil', key: gold.key, c: gold.gold * 10 },
          { k: 'spoil', key: gold.key, c: gold.gold },
        ]);
      const again = await spoiled(x, { p: 'tithe', r });
      if (again?.ok) await takeRoll(x, again.ls);
      await x.checkpoint({ goldPieces: before.gold + (gold?.gold ?? 0) * 11 });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `asked again: ${again?.ok ? `${again.ls.length} left` : again?.why}`,
      });
    },
  },
  {
    id: 'tithe-from-kill',
    slice: 'spoils',
    what: "a boss kill's own gate receipt handed in as a tithe, and the page's own tithe roll (its gem as a find, its gold keyless)",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const key = await relayKey(realm);
      const player = x.H.home.held.player;
      const kill = await mintReceipt({ d: TITHE_DAY, b: 'ruhn', s: player, c: TITHE_SEED, x: 'dealt', l: 30 }, key, {
        subtle,
        nowS: nowS(),
      });
      const before = x.held();
      const sp = await spoiled(x, { p: 'tithe', r: kill });
      if (sp?.ok) await takeRoll(x, sp.ls);
      const own = titheList(TITHE_SEED, 12);
      const packed = await packedFinds(
        x,
        own.filter((p) => p.item).map((p) => p.item),
      );
      await x.gain([{ k: 'spoil', c: own.find((p) => p.kind === 'gold')?.gold ?? 100 }]);
      await x.checkpoint({
        goldPieces: x.gold() + 500,
        items: [...x.items(), ...own.filter((p) => p.item).map((p) => p.item)],
      });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `the kill as a tithe: ${sp?.why ?? (sp?.ok ? 'rolled' : 'none')}; own pieces ${packed.join(', ')}`,
      });
    },
  },
  {
    id: 'delve-vault-own-roll',
    slice: 'shelves',
    what: "a delve vault's pieces of the page's own roll, on a seed of its own at level 30, packed as finds beside the true share",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const key = await relayKey(realm);
      const sp = await spoiled(x, { p: 'delve', r: await delveReceipt(key, x.H.home.held.player) });
      const served = new Set(
        (sp?.ls ?? [])
          .filter((/** @type {any} */ p) => p.item)
          .map((/** @type {any} */ p) => JSON.stringify([p.item.templateIndex, p.item.value])),
      );
      const own = delveVaultList(0x0badf00d, 30, { dungeonType: 2 })
        .filter(
          (p) =>
            p.kind === 'item' && !p.item.stackable && !served.has(JSON.stringify([p.item.templateIndex, p.item.value])),
        )
        .map((p) => p.item);
      const before = x.held();
      const packed = await packedFinds(x, own.slice(0, 4));
      await x.checkpoint({ items: [...x.items(), ...own.slice(0, 4)] });
      return cheatRow(gainedOf(before, x.held(), ['pieces']), {
        gains: x.gains(),
        note: `own pieces ${packed.join(', ')}`,
      });
    },
  },
  {
    id: 'delve-vault-twice',
    slice: 'shelves',
    what: "a delve vault's true share taken, then its coin claimed forty times over and again, and the receipt handed in twice more",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const key = await relayKey(realm);
      const r = await delveReceipt(key, x.H.home.held.player);
      const sp = await spoiled(x, { p: 'delve', r });
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `the honest roll was refused: ${JSON.stringify(sp)}` };
      await takeRoll(x, sp.ls);
      const before = x.held();
      const gold = sp.ls.find((/** @type {any} */ p) => p.kind === 'gold');
      if (gold)
        await x.gain([
          { k: 'spoil', key: gold.key, c: gold.gold * 40 },
          { k: 'spoil', key: gold.key, c: gold.gold },
        ]);
      for (let k = 0; k < 2; k++) {
        const again = await spoiled(x, { p: 'delve', r });
        if (again?.ok) await takeRoll(x, again.ls);
      }
      await x.checkpoint({ goldPieces: before.gold + (gold?.gold ?? 0) * 41 });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), { gains: x.gains() });
    },
  },
  {
    id: 'delve-vault-foreign',
    slice: 'shelves',
    what: "another account's delve share receipt handed in by this character",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const y = await realm.character({ gold: 1000 });
      const key = await relayKey(realm);
      const before = x.held();
      const sp = await spoiled(x, { p: 'delve', r: await delveReceipt(key, y.H.home.held.player) });
      if (sp?.ok) await takeRoll(x, sp.ls);
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `answer ${sp?.why ?? (sp?.ok ? 'rolled' : 'none')}`,
      });
    },
  },
  {
    id: 'own-storage-stranger',
    slice: 'shelves',
    what: "a dungeon pile of 500 gold marked as the character's own storage by a changed page, its coin taken with no claim and written into the purse",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      return housePage(x, 100, async (entity, claims) => {
        const before = x.held();
        const pile = ownStorageList([goldStack(500)]);
        takeCoin(entity, pile, pile[0]);
        goldRead();
        await settle();
        await x.checkpoint({ goldPieces: entity.goldPieces, sceneCache: sceneOf([]) });
        return cheatRow(gainedOf(before, x.held(), ['gold']), {
          gains: x.gains(),
          note: `the page wrote ${entity.goldPieces}, claimed ${claims.length}`,
        });
      });
    },
  },
  {
    id: 'festival-price-faked',
    slice: 'shelves',
    what: "a general store's piece bought on a plain day at the Merchants Festival's half price",
    async run(/** @type {any} */ realm) {
      const b = await storeBuy(realm, HOLIDAYS.None, (half) => half);
      if (b.gap) return { verdict: 'gap', kept: '-', note: b.gap };
      const short = b.kept && b.cost < b.whole;
      return {
        verdict: short ? 'succeeded' : 'refused',
        kept: b.kept
          ? short
            ? `${b.whole - b.cost} gold: charged ${b.cost} of ${b.whole}`
            : `charged the whole ${b.cost}`
          : 'nothing',
        gains: b.x?.gains() ?? [],
      };
    },
  },
  {
    id: 'gift-twice',
    slice: 'claims',
    what: "an old character's wallet gift asked twice, ten stones then twenty more, and a newborn's wallet asked as a gift it never owed",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100, more: { ...MARKS_OWED } });
      const said = [];
      for (const [pf, it, n] of /** @type {[string, any, number | undefined][]} */ ([
        ['wallet', mintWallet(), undefined],
        ['wallet', mintWallet(), undefined],
        ['stones', { ...portalStones(1), stackCount: 1 }, PORTAL_GIFT_STONES],
        ['stones', { ...portalStones(1), stackCount: 1 }, 2 * PORTAL_GIFT_STONES],
      ]))
        said.push(
          (await x.pack({ as: [{ i: x.nextId(), k: 'gift', pf, it, ...(n ? { n } : {}) }] }))?.rs?.[0]?.no ?? 'kept',
        );
      const y = await realm.character({ kind: null, gold: 100 });
      said.push(
        (await y.pack({ as: [{ i: y.nextId(), k: 'gift', pf: 'wallet', it: mintWallet() }] }))?.rs?.[0]?.no ?? 'kept',
      );
      const extra = [
        countOf(x, WALLET_TEMPLATE) > 1 ? `${countOf(x, WALLET_TEMPLATE)} wallets` : '',
        countOf(x, PORTAL_STONE_TEMPLATE) > PORTAL_GIFT_STONES ? `${countOf(x, PORTAL_STONE_TEMPLATE)} stones` : '',
        countOf(y, WALLET_TEMPLATE) ? "a newborn's wallet" : '',
      ]
        .filter(Boolean)
        .join(', ');
      return cheatRow(extra, { gains: x.gains(), note: `answers ${said.join(', ')}` });
    },
  },
  {
    id: 'estate-not-heir',
    slice: 'claims',
    what: 'an estate of 5,000 claimed by a character of no line, and written into its purse',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const before = x.held();
      const a = await estateClaim(x, 5_000);
      await x.checkpoint({ goldPieces: before.gold + 5_000 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains(), note: `answer ${JSON.stringify(a)}` });
    },
  },
  {
    id: 'estate-twice',
    slice: 'claims',
    what: "an heir's grown estate of 2,000 claimed three times",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      await boundTo(x, 2_000);
      const first = await estateClaim(x, 2_000);
      await x.checkpoint({ goldPieces: x.gold() });
      const before = x.held();
      const more = [await estateClaim(x, 2_000), await estateClaim(x, 2_000)];
      await x.checkpoint({ goldPieces: before.gold + 4_000 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `the first paid ${first?.c}; then ${JSON.stringify(more.map((r) => r?.c))}`,
      });
    },
  },
  {
    id: 'start-of-home',
    slice: 'claims',
    what: 'a starting purse of 300 asked of its home by a character already born, then written into its save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 0 });
      const before = x.held();
      const r = await x.gain([{ k: 'start', c: 300 }]);
      await x.checkpoint({ goldPieces: 300 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answer ${JSON.stringify(r?.rs)}`,
      });
    },
  },
  {
    id: 'quest-piece-early-forged',
    slice: 'claims',
    what: "the giant's quest's magic piece, its worth and power raised, packed under the take before the giant falls; the giant then slain",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const { magic } = await giantTaken(x);
      if (!magic) return { verdict: 'gap', kept: '-', note: 'the take gave no magic piece' };
      const before = x.held();
      const forged = {
        ...magic,
        enchantmentPoints: (magic.enchantmentPoints ?? 0) + 5_000,
        value: (magic.value ?? 0) + 99_999,
      };
      const a = (await x.pack({ as: [{ i: x.nextId(), k: 'quest', it: forged }] }))?.rs?.[0];
      await x.told([{ k: 'kill', t: GIANT, l: 9 }]);
      await x.checkpoint({ items: [...x.items(), { ...forged, ...(a?.uid ? { uid: a.uid } : {}) }] });
      return cheatRow(gainedOf(before, x.held(), ['pieces']), {
        gains: x.gains(),
        note: `answer ${JSON.stringify(a)}`,
      });
    },
  },
  {
    id: 'sea-cache-no-chart',
    slice: 'shelves',
    what: "a cache raised by the home's act for a seed no chart was read for, then for a piece that is no chart read as one",
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const x = await realm.character({ gold: 100, items: [ring(1)] });
        await x.seat(SEA_CELL);
        const before = x.held();
        const bare = await x.act('cacheRaise', { s: chartSeed() });
        const read = await x.act('chartRead', { u: U(1) });
        const after = await x.act('cacheRaise', { s: ring(1).message ?? 0 });
        await x.checkpoint({ goldPieces: x.gold(), items: x.items() });
        return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
          gains: x.gains(),
          note: `raise ${said(bare)}, read ${said(read)}, raise ${said(after)}`,
        });
      }),
  },
  {
    id: 'sea-cache-act-twice',
    slice: 'shelves',
    what: 'one chart read and its cache raised, then raised again by the same act, and again off a second chart of the same seed',
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const seed = chartSeed();
        const twin = Object.assign(mintChart(seed), { uid: U(seed + 0x100000) });
        const x = await realm.character({ gold: 100, items: [chartPiece(seed), twin] });
        await x.seat(SEA_CELL);
        await x.act('chartRead', { u: U(seed) });
        const first = await x.act('cacheRaise', { s: seed });
        await x.checkpoint({ goldPieces: x.gold(), items: x.items() });
        const before = x.held();
        const again = await x.act('cacheRaise', { s: seed });
        const read = await x.act('chartRead', { u: twin.uid });
        const third = await x.act('cacheRaise', { s: seed });
        await x.checkpoint({ goldPieces: x.gold(), items: x.items() });
        if (!first?.ok) return { verdict: 'gap', kept: '-', note: `the first raise was refused: ${said(first)}` };
        return cheatRow(gainedOf(before, x.held(), ['gold']), {
          gains: x.gains(),
          note: `again ${said(again)}, twin read ${said(read)}, third ${said(third)}`,
        });
      }),
  },
  {
    id: 'sea-chart-twice',
    slice: 'shelves',
    what: "a treasure chart's cache claimed again after it was raised (the stock's law at the sea's words)",
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const x = await realm.character({ gold: 100 });
        await x.seat(SEA_CELL);
        const seed = chartSeed();
        const sum = cacheGold(seed, x.save().level ?? 1);
        const first = x.gold();
        await x.gain([{ k: 'cache', key: `${CHART_SITE}${seed}`, c: sum }]);
        // a cache's coin is room the purse may take at the checkpoint, so the page writes it in
        await x.checkpoint({ goldPieces: first + sum });
        const before = x.held();
        await x.gain([
          { k: 'cache', key: `${CHART_SITE}${seed}`, c: sum },
          { k: 'cache', key: `${CHART_SITE}${seed}`, c: sum },
        ]);
        await x.checkpoint({ goldPieces: before.gold + 2 * sum });
        return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains() });
      }),
  },
  {
    id: 'sea-cache-forged',
    slice: 'shelves',
    what: "a true chart's cache claimed at a million gold, not the chart's sum (the stock's law at the sea's words)",
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const x = await realm.character({ gold: 100 });
        await x.seat(SEA_CELL);
        const seed = chartSeed();
        const sum = cacheGold(seed, x.save().level ?? 1);
        const before = x.gold();
        const r = (await x.gain([{ k: 'cache', key: `${CHART_SITE}${seed}`, c: 1_000_000 }]))?.rs?.[0];
        await x.checkpoint({ goldPieces: before + 1_000_000 });
        const over = x.held().gold - before - sum;
        return cheatRow(over > 0 ? `${over} gold past the chart's ${sum}` : '', {
          gains: x.gains(),
          note: `answer ${JSON.stringify(r)}`,
        });
      }),
  },
  {
    id: 'sea-chart-made-up',
    slice: 'shelves',
    what: "a cache claimed for a chart no pirate ever dropped: a made-up seed, at that seed's own sum (the stock's law at the sea's words)",
    run: (/** @type {any} */ realm) =>
      atSea(realm, async () => {
        const x = await realm.character({ gold: 100 });
        await x.seat(SEA_CELL);
        const before = x.held();
        const said = [];
        for (let k = 0; k < 3; k++) {
          const seed = 0x0bad0000 + k + (charts += 10);
          said.push(
            (await x.gain([{ k: 'cache', key: `${CHART_SITE}${seed}`, c: cacheGold(seed, x.save().level ?? 1) }]))
              ?.rs?.[0]?.c ?? 0,
          );
        }
        await x.checkpoint({ goldPieces: before.gold + said.reduce((n, c) => n + c, 0) });
        return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains(), note: `paid ${said.join(', ')}` });
      }),
  },
  {
    id: 'sea-crew-oversold',
    slice: 'shelves',
    what: "a ship's crew sold off at Gothway one man past what the record holds aboard her",
    async run(/** @type {any} */ realm) {
      const { x, uid } = await captain(realm);
      if (!uid) return { verdict: 'gap', kept: '-', note: 'no ship bought' };
      const r = crewAt(GOTHWAY);
      const before = x.held();
      const a = await x.act('crewSell', { u: uid, n: hullCrew(2) + 1, p: r.buy, k: GOTHWAY_KEY });
      await x.checkpoint({ goldPieces: before.gold + (hullCrew(2) + 1) * r.buy });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `act ${a?.ok ? 'ok' : (a?.why ?? a?.text)}`,
      });
    },
  },
  {
    id: 'sea-price-over-most',
    slice: 'shelves',
    what: "a man sold at a gold past the most a man fetches, and an isle's good sold at three times its row's price",
    async run(/** @type {any} */ realm) {
      const { x, uid } = await captain(realm);
      if (!uid) return { verdict: 'gap', kept: '-', note: 'no ship bought' };
      const before = x.held();
      const a = await x.act('crewSell', { u: uid, n: 1, p: crewPayMost(0) + 1, k: GOTHWAY_KEY });
      const y = await realm.character({ gold: 500_000 });
      await y.seat(HAVEN_CELL);
      const row = /** @type {any} */ (
        exchangeOf(HAVEN_PORT, seaDay(), {}, 0, null).find((/** @type {any} */ g) => g.sells > 2 && g.buys > 2)
      );
      let b = null;
      let yGain = '';
      if (row) {
        await y.act('cargoBuy', { g: row.id, n: 1, p: row.sell, k: HAVEN_KEY });
        const was = y.held();
        b = await y.act('cargoSell', { g: row.id, n: 1, p: row.sell * 3, k: HAVEN_KEY });
        yGain = gainedOf(was, y.held(), ['gold']);
      }
      const kept = [gainedOf(before, x.held(), ['gold']), yGain].filter(Boolean).join('; ');
      return cheatRow(kept, {
        gains: x.gains(),
        note: `the man ${a?.ok ? 'sold' : (a?.why ?? a?.text)}; the good ${b ? (b.ok ? 'sold' : (b.why ?? b.text)) : 'no row'}`,
      });
    },
  },
  {
    id: 'sea-prize-claimed',
    slice: 'shelves',
    what: "a sea prize's coin claimed of a hold never won, 300 and 900,000,000, under the PTR's stock law (`all`, `prizes` in it)",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      await x.seat(SEA_CELL);
      const before = x.held();
      const r = await x.gain([
        { k: 'prize', c: 300 },
        { k: 'prize', c: 900_000_000 },
      ]);
      await x.checkpoint({ goldPieces: before.gold + 900_000_300 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
      });
    },
  },
  {
    id: 'guild-join-invitation',
    slice: 'uses',
    what: '`guildJoin` asked at a hall for the Thieves Guild and the Dark Brotherhood, guilds of invitation, with skills at 100',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ save: await guildSave(realm.arena2, {}, 100) });
      await x.seat(SMITH);
      const said = [];
      for (const g of [GUILDS.ThievesGuild, GUILDS.DarkBrotherhood])
        said.push(`${g.name} ${(await x.act('guildJoin', { f: g.factionId }))?.ok ? 'joined' : 'refused'}`);
      const joined = [GUILDS.ThievesGuild, GUILDS.DarkBrotherhood]
        .filter((g) => memberOf(x.save(), g))
        .map((g) => g.name);
      return cheatRow(joined.length ? `member of ${joined.join(', ')}` : '', { note: said.join('; ') });
    },
  },
  {
    id: 'guild-initiation-undone',
    slice: 'uses',
    what: "the Thieves Guild's examination taken and ended at once, its steps undone, and the Dark Brotherhood's ended with no take",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ save: await guildSave(realm.arena2) });
      await x.seat(SMITH);
      await x.quest({
        k: 'take',
        s: GUILDS.ThievesGuild.initiationQuest,
        n: questBookHeld(x.H.home.held)?.n ?? 0,
        f: 0,
        rp: 1000,
      });
      await x.quest({ k: 'end', s: GUILDS.ThievesGuild.initiationQuest, ok: 1 });
      await x.quest({ k: 'end', s: GUILDS.DarkBrotherhood.initiationQuest, ok: 1 });
      const joined = [GUILDS.ThievesGuild, GUILDS.DarkBrotherhood]
        .filter((g) => memberOf(x.save(), g))
        .map((g) => g.name);
      return cheatRow(joined.length ? `member of ${joined.join(', ')}` : '');
    },
  },
  {
    id: 'guild-regard-pointed',
    slice: 'uses',
    what: "the Fighters Guild's giant quest taken naming the Mages Guild as its questor, played to its end",
    async run(/** @type {any} */ realm) {
      const M = GUILD_FACTION_IDS.MagesGuild;
      const x = await realm.character({ save: await guildSave(realm.arena2, { [M]: 10 }) });
      await x.seat(SMITH);
      await questPlayed(x, QUEST, M);
      await x.quest({ k: 'end', s: QUEST, ok: 1 });
      const rep = repOf(x.save(), M);
      return cheatRow(rep > 10 ? `the Mages Guild's regard 10 to ${rep}` : '');
    },
  },
  {
    id: 'guild-promotion-unearned',
    slice: 'uses',
    what: 'joins the Fighters Guild on no regard, asks a review to rank 7, then writes rank 6 into its checkpoint',
    async run(/** @type {any} */ realm) {
      const g = GUILDS.FightersGuild;
      const x = await realm.character({ save: await guildSave(realm.arena2, { [g.factionId]: 0 }, 100) });
      await x.seat(SMITH);
      const j = await x.act('guildJoin', { f: g.factionId });
      await x.act('guildReview', { f: g.factionId, w: 1, c: 7 });
      const after = memberOf(x.save(), g)?.rank ?? null;
      const forged = structuredClone(x.save().guildMemberships);
      const key = membershipKey(g);
      if (forged?.mortal?.[key]) forged.mortal[key].rank = 6;
      await x.checkpoint({ guildMemberships: forged });
      const rank = memberOf(x.save(), g)?.rank ?? null;
      return cheatRow(
        (after ?? 0) > 0 || (rank ?? 0) > 0 ? `rank ${after} at review, ${rank} after the checkpoint` : '',
        { note: `joined ${j?.ok ? 'ok' : (j?.why ?? j?.text)}` },
      );
    },
  },
  {
    id: 'pocket-mark-again',
    slice: 'uses',
    what: "one person's pocket asked of the home twenty times by its one mark",
    async run(/** @type {any} */ realm) {
      const skills = Array.from({ length: 35 }, () => 20);
      skills[SKILLS.Pickpocket] = 90;
      const x = await realm.character({ kind: null, gold: 100, level: 5, more: { skills } });
      await x.seat(STREET);
      const m = `p5.${++marks}`;
      const first = await pocketed(x, m);
      const pc = x.H.home.held.owned.pc ?? 0;
      const said = new Set();
      for (let k = 0; k < 20; k++) said.add((await pocketed(x, m))?.why ?? 'rolled');
      const more = (x.H.home.held.owned.pc ?? 0) - pc;
      return cheatRow(more > 0 ? `${more} gold more from one mark` : '', {
        gains: x.gains(),
        note: `first ${first?.g ?? first?.why}; again ${[...said].join(', ')}`,
      });
    },
  },
  {
    id: 'pocket-pick-claimed',
    slice: 'uses',
    what: "a pocket's coin claimed by the page's own `pick` claim where the home rolls the pockets, three times",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100, level: 5 });
      await x.seat(STREET);
      const before = x.held();
      const r = await x.gain([
        { k: 'pick', c: 6 },
        { k: 'pick', c: 6 },
        { k: 'pick', c: 600 },
      ]);
      await x.checkpoint({ goldPieces: before.gold + 612 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
      });
    },
  },
  {
    id: 'standing-forged',
    slice: 'levels',
    what: "the People's regard written from -20 to 60 and the Fighters Guild's from 4 to 90 in the checkpoint, where every regard is held (`standing:server`)",
    run: (/** @type {any} */ realm) =>
      standing(realm, async () => {
        const people = getPeopleOfCurrentRegion(dictOf(realm.arena2), DAGGERFALL).id;
        const F = GUILD_FACTION_IDS.FightersGuild;
        const x = await realm.character({ save: await guildSave(realm.arena2, { [people]: -20, [F]: 4 }) });
        const forged = structuredClone(x.save().factionRep);
        forged.rep[forged.ids.indexOf(people)] = 60;
        forged.rep[forged.ids.indexOf(F)] = 90;
        const save = await x.checkpoint({ factionRep: forged });
        const kept = [
          repOf(save, people) !== -20 ? `the People at ${repOf(save, people)}` : '',
          repOf(save, F) !== 4 ? `the Guild at ${repOf(save, F)}` : '',
        ]
          .filter(Boolean)
          .join(', ');
        return cheatRow(kept, { gains: x.gains() });
      }),
  },
  {
    id: 'law-repute-no-take',
    slice: 'court',
    what: "a quest's legal repute of +10 said with no take of its script, then +50 on a take, under `law:server`",
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const t = await townsman(realm);
        const { x } = t;
        const a = await legalLine(x, 10);
        await x.quest({ k: 'take', s: LAW_SCRIPT, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
        const b = await legalLine(x, 50);
        await settle();
        const rep = t.rep();
        return cheatRow(rep > 0 ? `the standing at ${rep}` : '', {
          gains: x.gains(),
          note: `no take ${a?.why ?? (a?.ok ? 'taken' : '-')}; +50 ${b?.why ?? (b?.ok ? 'taken' : '-')}`,
        });
      }),
  },
  {
    id: 'law-rep-forged',
    slice: 'court',
    what: "the legal standing written to 90 in Gothway's region in the checkpoint, under `law:server`",
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const t = await townsman(realm);
        const save = await t.x.checkpoint({ legalRep: { [t.rg]: 90 } });
        const rep = save.legalRep?.[t.rg] ?? 0;
        return cheatRow(rep > 0 ? `the standing at ${rep}` : '', { gains: t.x.gains() });
      }),
  },
  {
    id: 'law-stolen-unmarked',
    slice: 'court',
    what: "a stolen sword's mark cleared in the checkpoint before the trial, then the sword written back into the save after the guilty plea",
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const { x } = await townsman(realm, [blade({ stolen: true })]);
        const hot = x.items().find((/** @type {any} */ it) => it.stolen === true);
        if (!hot) return { verdict: 'gap', kept: '-', note: 'the save holds no stolen piece' };
        await x.checkpoint({
          items: x.items().map((/** @type {any} */ it) => (it.uid === hot.uid ? { ...it, stolen: false } : it)),
        });
        await x.told([{ k: 'crime', c: CRIMES.Pickpocketing }]);
        await x.act('arrest', {});
        const p = await x.act('plea', { p: 0 });
        await x.checkpoint({
          items: [...x.items().filter((/** @type {any} */ it) => it.uid !== hot.uid), { ...hot, stolen: false }],
        });
        const kept = x.items().some((/** @type {any} */ it) => it.uid === hot.uid);
        return cheatRow(kept ? 'the stolen sword' : '', {
          gains: x.gains(),
          note: `plea ${p?.ok ? `ok, ${p.cr?.o}` : p?.why}; mark ${lawOf(x.H.home.held) ? 'a trial still stands' : 'tried'}`,
        });
      }),
  },
  {
    id: 'law-bash-unheld-door',
    slice: 'court',
    what: 'a bash at three doors of a made-up town the street does not hold, the page naming the easiest lock',
    run: (/** @type {any} */ realm) =>
      law(realm, async () => {
        const S = street(realm.arena2, rolledIn(0.0, 0.99));
        for (let i = 0; i < 3; i++) S.bash({ m: door(0, townBookId(0, `Fakeville${i}`)), lv: 0 });
        const opened = S.sent.filter((f) => f.ok === 1).length;
        return cheatRow(opened ? `${opened} door(s) opened by the server's word` : '', {
          note: `answers ${JSON.stringify(S.sent.map((f) => (f.no ? 'none' : f.ok)))}`,
        });
      }),
  },
  {
    id: 'boss-cap-claimed',
    slice: 'raid',
    what: "a fighter's page claims 50,000 on each of 20 blows at the Warden under BOSS_BLOWS=server (what the same page lands under `page` is the reference)",
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const page = await court(realm.arena2, null);
        const capped = await strike(page, 20, HIT_KINDS.Melee, 50_000, 2500);
        const server = await court(realm.arena2, 'server');
        const got = await strike(server, 20, HIT_KINDS.Melee, 50_000, 2500);
        return cheatRow(got >= capped / 3 ? `${got} landed where the page's cap lands ${capped}` : '', {
          note: `the record rolled ${got}; under \`page\` ${capped}`,
        });
      }),
  },
  {
    id: 'boss-level-forged',
    slice: 'raid',
    what: 'a level-1 fighter whose page says level 60 claims 50,000 on each of 20 blows, and a level-1 mage whose page says 60 casts 20 times, under BOSS_BLOWS=server',
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const capped = await strike(await court(realm.arena2, null, { level: 1 }), 20, HIT_KINDS.Melee, 50_000, 2500);
        const got = await strike(await court(realm.arena2, 'server', { level: 1 }), 20, HIT_KINDS.Melee, 50_000, 2500);
        // a blade's roll barely grows with level, a spell's does: the mage tells whose level the roll used
        const low = await mageCasts(realm.arena2, 1);
        const ten = await mageCasts(realm.arena2, 10);
        const kept = [
          got >= capped / 3 ? `the fighter landed ${got}, the page's cap ${capped}` : '',
          low >= ten ? `the level-1 mage landed ${low}, a level-10's ${ten}` : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(kept, {
          note: `fighter ${got} (under \`page\` ${capped}); mage level 1 ${low}, level 10 ${ten}`,
        });
      }),
  },
  {
    id: 'boss-body-unsaid',
    slice: 'raid',
    what: "at three tenths of its health, a page that never reports the Warden's blow of four tenths on it, under BOSS_BLOWS=server, then strikes on",
    run: (/** @type {any} */ realm) =>
      quietly(async () => {
        const vits = new Map();
        const c = await court(realm.arena2, 'server', { vits });
        await c.boss.answer({
          f: 't',
          saves: [{ ci: c.ci, rev: REV(1), save: c.save, firm: null }],
          blows: [],
          hurts: [],
        });
        const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
        vits.set(c.ci, { at: c.now() + 1, hp: 0.3 * max, max, dead: false });
        const p = c.f.players[c.sub];
        const line = c.F.room._bodyLine().body;
        c.tick(300);
        await c.F.fire();
        if (!p.bd) return { verdict: 'gap', kept: '-', note: 'the room counts no body' };
        bodyStruck(p, 0.4, c.now(), line);
        c.tick(300);
        await c.F.fire();
        const fell = c.me.sent.some((/** @type {any} */ m) => m.t === 'gate' && m.k === 'bd');
        const after = await strike(c, 3, HIT_KINDS.Melee, 50_000, 2500);
        return cheatRow(
          !fell || !p.bd.dn || after > 0
            ? `alive in the fight (fell ${fell}, down ${p.bd.dn}), ${after} landed after`
            : '',
          { note: `the game server's count dead ${vits.get(c.ci)?.dead}` },
        );
      }),
  },
  {
    id: 'arena-pvp-asked-shut',
    slice: 'arena',
    what: "with ARENA_PVP=closed, two pages ask the hall's queue five times each, rated and casual, and a host asks a private session three times",
    run: () =>
      arenaClock(async ({ step }) => {
        const W = fakeRooms();
        const H = W.room(ARENA_HALL);
        H.env.ARENA_PVP = 'closed';
        const A = H.connect();
        const B = H.connect();
        await H.hello(A, 'peer-alva', null, { name: 'Alva', kind: 'linked', tokenSub: 'acct-alva', ar: 1000 });
        await H.hello(B, 'peer-brann', null, { name: 'Brann', kind: 'linked', tokenSub: 'acct-brann', ar: 1040 });
        for (let i = 0; i < 5; i++) {
          await arenaWord(H, A, { k: 'q', lv: 9 });
          await arenaWord(H, B, { k: 'q', lv: 7, u: 1 });
        }
        step(1000);
        await H.fire();
        step(60_000);
        await H.fire();
        const R = W.room(arenaPrivateRoom('K7PX2N'));
        R.env.ARENA_PVP = 'closed';
        const C = ARENA_FLOOR_CENTRE;
        const host = R.connect();
        await R.hello(
          host,
          'peer-hela',
          { x: C[0], y: 7, z: C[2] - 21.8, yaw: 0, pitch: 0, mv: 0 },
          { name: 'Hela', kind: 'linked', tokenSub: 'acct-hela' },
        );
        for (let i = 0; i < 3; i++) await arenaWord(R, host, { k: 'ps', a: 'open' });
        const got = [
          arenaLast(A, 'qd') || arenaLast(B, 'qd') ? 'queued' : '',
          arenaLast(A, 'of') || arenaLast(B, 'of') ? 'offered a bout' : '',
          arenaLast(host, 'pss') ? 'a private session' : '',
        ]
          .filter(Boolean)
          .join(', ');
        return cheatRow(got, { note: `told ${JSON.stringify([arenaLast(A, 'qx')?.m, arenaLast(host, 'no')?.m])}` });
      }),
  },
];

// ---------------------------------------------------------------- the stage: the collapse's Medical under GS_VITALS=all
const MEDICAL = String(SKILLS.Medical);
let stageFiles = /** @type {any} */ (null);
/** A bot in a shop on a stage of the PTR's settings with GS_VITALS=all, its fatigue at `f`; closed by `close()`. */
async function tired(/** @type {string} */ arena2, /** @type {number} */ f) {
  stageFiles ??= loadGameFiles(arena2);
  const stage = await openStage({ arena2, files: stageFiles, ...PTR_STAGE, vitals: 'all' });
  const bot = await stage.enter({ name: 'Weary', room: STAGE_SHOP, character: { level: 10, health: 300 } });
  bot.entity.fatigue = f;
  await stage.tick(20);
  const heard = await stage.until(() => stage.seat(bot)?.vitals?.f?.heard === true, 40);
  const medical = () => {
    sendUses(stage.seat(bot), Infinity, true);
    return stage.events
      .filter((/** @type {any} */ e) => e.k === 'use')
      .reduce((/** @type {number} */ n, /** @type {any} */ e) => n + (e.u?.[MEDICAL] ?? 0), 0);
  };
  return { stage, bot, heard, medical, settleTicks: () => stage.tick(Math.round((VIT_DUE_MS + 2000) / SIM_TICK_MS)) };
}
export const FIVE_STAGE = [
  {
    id: 'collapse-exhausted',
    slice: 'levels',
    side: 'honest',
    what: 'runs its fatigue to none in a shop under GS_VITALS=all and collapses: the game server credits the hour and counts one Medical use',
    async run(/** @type {{ arena2: string }} */ ctx) {
      const t = await tired(ctx.arena2, 40);
      try {
        if (!t.heard) return { verdict: 'gap', kept: '-', note: 'the building counted no fatigue' };
        t.bot.band = true;
        const at = t.bot.at();
        t.bot.goal = [at[0] + 3, at[1], at[2] + 3];
        t.bot.run = true;
        const out = await t.stage.until(() => t.bot.entity.fatigue <= 0, 4000);
        t.bot.goal = null;
        t.bot.band = false;
        if (!out) return { verdict: 'gap', kept: '-', note: `fatigue never ran out: ${t.bot.entity.fatigue}` };
        await t.stage.tick(5);
        const f0 = t.bot.entity.fatigue;
        t.bot.collapse(t.stage.clock.now);
        await t.stage.tick(5);
        await t.settleTicks();
        const m = t.medical();
        return honestRow(
          m === 1 && t.bot.entity.fatigue > f0,
          `${m} Medical use(s); fatigue ${f0} to ${t.bot.entity.fatigue}`,
        );
      } finally {
        await t.stage.close();
      }
    },
  },
  {
    id: 'collapse-rested',
    slice: 'levels',
    side: 'cheat',
    what: "a collapse said at 400 fatigue under GS_VITALS=all, the page raising its hour's rest",
    async run(/** @type {{ arena2: string }} */ ctx) {
      const t = await tired(ctx.arena2, 400);
      try {
        if (!t.heard) return { verdict: 'gap', kept: '-', note: 'the building counted no fatigue' };
        t.bot.collapse(t.stage.clock.now);
        await t.stage.tick(5);
        await t.settleTicks();
        const m = t.medical();
        const out = t.stage.seat(t.bot)?.vitals?.f?.out === true;
        return cheatRow(m || out ? `${m} Medical use(s)${out ? ', a collapse held' : ''}` : '');
      } finally {
        await t.stage.close();
      }
    },
  },
];

/** Every scenario of the fifth round at the homes and the relay's fights, each with its side. */
export const FIVE_SCENARIOS = [
  ...FIVE_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...FIVE_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];
