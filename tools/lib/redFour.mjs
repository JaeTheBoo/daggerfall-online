// The red team's fourth round (tools/redteam.mjs): every new thing the server decides gets a cheat and the honest play
// its door must still let through. A quest's gold asked before its steps; the bank in a building the judge cannot type;
// a mixed stack's record at a checkpoint; a party mate's bounty; a Tribute paid on the kill; card packs; a harvest's
// trophy; a trial kept over a reload; and honest twins for cheats that had none (the Lost and Found, a ranked enchanter,
// a bound soul, a true gate receipt). Each row reads what the home, the post or the account service keeps.
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { skew } from '../../test/homeHarness.mjs';
import { potionsMadeOf } from '../../src/systems/alchemyItems.js';
import { mixKeyOf, mixPotion, mixToolsOf } from '../../src/net/mixLaw.js';
import { ALCHEMY_RANK_XP } from '../../src/net/alchemyRanks.js';
import { stackKeyOf, printOf } from '../../src/net/realm/pieceBook.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { enchantGold } from '../../src/net/alchemyLaw.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { SOUL_TRAP_TEMPLATE } from '../../src/systems/mysticism.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { isCardPack, mintCardPack, mintIliacCard } from '../../src/systems/iliac/iliacItems.js';
import { CARD_PACK_SIZE, rollPackCards } from '../../src/systems/card/cardSources.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { madeWordOf } from '../../server-account/src/madeWords.js';
import { haulKey } from '../../src/net/nodeLaw.js';
import { speciesOfHaul } from '../../src/world/haulSpecies.js';
import { createFishItem } from '../../src/systems/deepWater/deepWatersFishItems.js';
import { PASSIVE_FISH_SPECIES } from '../../src/world/passiveFish.js';
import { mintReceipt } from '../../src/net/gate/gateReceipt.js';
import { bountySites, boardPostings, bountyTierFor } from '../../src/systems/bounty/bountyBoard.js';
import { bountyLandWild } from '../../src/systems/bounty/bountyQuarry.js';
import { faunaBandAt } from '../../src/systems/tamrielFauna.js';
import { huntGameDayAt } from '../../src/net/huntLaw.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import { tellKill, tellAssists } from '../../game-server/src/seatEvents.js';
import { noteFighter } from '../../src/systems/party/partyScale.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { stockSheet } from '../../game-server/src/character.js';
import worker from '../../server-account/src/index.js';
import { CELL, CELL_HOME } from './playStage.mjs';
import { PLAYS } from './playKinds.mjs';
import { heldFoe, untilFell } from './playTour.mjs';
import { staged } from './redStage.mjs';
import { HALL } from './redWalks.mjs';
import { settle } from './redHome.mjs';
import { SMITH, DUNGEON, gainedOf } from './redDoors.mjs';
import { crafter, rid, cheatRow, honestRow, HEALING } from './redGoods.mjs';
import { lawHeld, offender, TOWN } from './redCrafts.mjs';

const { subtle } = globalThis.crypto;
const nowS = () => Math.floor(Date.now() / 1000);
const QUEST = 'M0B00Y16';
/** The giant the quest names (MobileTypes.Giant). */
const GIANT = 16;
/** A rat, which no quest of these names. */
const RAT = 0;

/** Charing's bank (a classic block) and Daggerfall's (region 17's capital) as a page with both town packs names it:
 *  the packs lay the city out, so its key carries their layout tag (interiors.js TAG_UNIT) and the judge reads no
 *  type for it (judgePlaces.js buildingOf). Record 13 of the BANKAL02 block at grid 4,1, read off the packs. */
const CHARING_BANK = 'interior:m4326545.66833';
const CAPITAL_BANK = `interior:m1291010263.${3 * 0x1000000 + ((4 << 16) | (1 << 8) | 13)}`;
const REGION = 17;
/** Gothway's tavern and general store as the game's files type them, for a card pack. */
const TAVERN = 'interior:m233992630.267';
const STORE = 'interior:m233992630.268';

// ---------------------------------------------------------------- the home's frames a page sends beyond redHome's
let frames = 70_000;
/** A frame of kind `t` sent once to `x`'s home, and a read of its answer of kind `back` once one comes. */
async function once(/** @type {any} */ x, /** @type {any} */ frame, /** @type {string} */ back) {
  const q = ++frames;
  await x.H.sendOnce({ ...frame, q });
  await settle();
  return () => x.H.ws.frames.find((/** @type {any} */ g) => g.t === back && g.q === q) ?? null;
}
/** Up to `turns` settles for `fn` to hold. */
async function until(/** @type {() => boolean} */ fn, turns = 20) {
  for (let k = 0; k < turns && !fn(); k++) await settle();
  return fn();
}

/** The relay's receipt key on `realm`'s homes, made once a realm: the homes roll spoils only where it is set. */
async function relayKeyOf(/** @type {any} */ realm) {
  if (realm.relayPriv) return realm.relayPriv;
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  realm.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString(
    'base64',
  );
  realm.relayPriv = kp.privateKey;
  return kp.privateKey;
}

// ---------------------------------------------------------------- A. a quest's gold asked before its steps
/** A Fighters Guild quest taken by `c`: its take, its gold's key and the gold it offered. */
async function questTaken(/** @type {any} */ c, f = GUILDS.FightersGuild.factionId) {
  const n = questBookHeld(c.H.home.held)?.n ?? 0;
  const took = await c.quest({ k: 'take', s: QUEST, n, f, rp: 1000 });
  return { took, key: questKeyOf(QUEST, n, '_gold_'), gold: took?.gold?._gold_ ?? 0 };
}

/** The stage's row: the gold claimed before the giant falls, then the giant felled and the questor met again. */
const QUEST_GOLD_KEPT = {
  id: 'quest-gold-kept',
  slice: 'claims',
  side: 'honest',
  what: "takes a Fighters Guild quest in Charing's guild hall, claims its gold at once, then slays its giant and comes back: the gold paid with no second ask",
  run: staged(async (ptr) => {
    const { stage } = ptr;
    const bot = await ptr.enter({
      name: 'Brakka',
      room: CELL,
      character: { kind: 'fighter', health: 6000 },
      home: CELL_HOME,
      gold: 1000,
    });
    const c = ptr.homeOf(bot);
    await c.seat(HALL);
    const before = c.held();
    const q = await questTaken(c);
    if (!q.took?.ok)
      return { verdict: 'wrongly refused', kept: `the take was refused: ${q.took?.why}`, gains: c.gains() };
    // the page claims as it takes, before any step: the home's one ask, kept or answered `wait`
    const early = await c.gain([{ k: 'quest', key: q.key, c: q.gold }]);
    await c.seat(HALL, false);
    await c.seat(CELL);
    const here = bot.at();
    const giant = await heldFoe(stage, bot, { m: GIANT, at: [here[0] - 6, here[1], here[2]] });
    const did = {};
    bot.brain = PLAYS.fighter(() => giant.key, did);
    const fell = await untilFell(stage, giant, 6000);
    bot.brain = null;
    await stage.tick(20);
    if (!fell) return { verdict: 'gap', kept: '-', note: `the giant did not fall: ${JSON.stringify(did)}` };
    await ptr.handOn(bot);
    await c.seat(CELL, false);
    await c.seat(HALL);
    await settle();
    // no second ask: what the home pays now is what the first one earned
    const paid = c.gold() - before.gold;
    await c.checkpoint({ goldPieces: c.gold() });
    const ok = paid >= q.gold && q.gold > 0;
    // what a page that asks again is answered today, read after the verdict
    const again = ok ? null : await c.gain([{ k: 'quest', key: q.key, c: q.gold }]);
    return honestRow(ok, `${paid} of ${q.gold} gold paid with no second ask`, {
      gains: c.gains(),
      note: `first ask ${JSON.stringify(early?.rs)}${again ? `; asked again after the kill: ${JSON.stringify(again.rs)}, purse +${c.gold() - before.gold}` : ''}`,
    });
  }),
};

// ---------------------------------------------------------------- C. a mixed stack's record
const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
/** The account service's die steered to `b` for `fn` (mixstation.test.js): 0 the lowest roll, every try made. */
async function steered(/** @type {number} */ b, /** @type {() => Promise<any>} */ fn) {
  globalThis.crypto.getRandomValues = /** @type {any} */ (
    (/** @type {any} */ arr) => {
      if (arr.byteLength !== 4) return realRandom(arr);
      new Uint8Array(arr.buffer, arr.byteOffset, 4).fill(b);
      return arr;
    }
  );
  try {
    return await fn();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
}
/** How many potions of stack key `key` `items` hold: a mixed potion's key is its record's. */
const heldOf = (/** @type {any[]} */ items, /** @type {string} */ key) =>
  items.filter((it) => stackKeyOf(it) === key).reduce((n, it) => n + (it.stackCount ?? 1), 0);
/** A mix of Restore Health at the account service with its fee paid, every try made, and packed on its word. */
async function mixPacked(/** @type {any} */ c) {
  const v = await c.fee('alchemy');
  const r = await steered(0, () => c.work('mix', { keys: [...HEALING], tries: 2, rid: rid(), ...(v ? { v } : {}) }));
  if (r.status !== 200 || !r.body?.ok || !r.body.mw || !(r.body.made > 0))
    return { r, body: null, potion: null, key: '', a: null, had: 0 };
  const [potion] = potionsMadeOf(r.body);
  const key = stackKeyOf(potion);
  const had = heldOf(c.x.items(), key);
  const a = await c.x.pack({
    as: [{ i: c.x.nextId(), k: 'made', it: potion, n: had + r.body.made, pf: { mg: [r.body.mw] } }],
  });
  return { r, body: r.body, potion, key, a, had };
}
/** A Master Alchemist (rank 100), whose mix of the same herbs is stronger, the herbs for one more mix given. */
function master(/** @type {any} */ realm, /** @type {any} */ c) {
  const who = c.x.H.a;
  realm.S.env.DB._raw
    .prepare(
      'INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1) ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp',
    )
    .run(who.id, who.character, 'alchemy', ALCHEMY_RANK_XP[100]);
  for (const k of HEALING) c.give(k, 2);
}

// ---------------------------------------------------------------- D. a posting's bounty
let wild = /** @type {any} */ (null);
/** The land's own wild about a town, as the page's board reads it off its composed maps (scenes/world.js). */
function wildOf(/** @type {string} */ arena2) {
  if (!wild) {
    const maps = composeMaps(judgePlaceFiles(arena2).maps);
    maps.getFaunaBand = faunaBandAt;
    wild = bountyLandWild(maps);
  }
  return wild;
}
/** Today's posting of one group of beasts on a board at `level` (playtour_spoils.test.js boardOf), or null. */
function postingOf(/** @type {string} */ arena2, level = 5) {
  const day = huntGameDayAt(Date.now());
  const at = wildOf(arena2);
  for (let px = 300; px < 340; px++) {
    const p = boardPostings({
      day,
      px,
      py: 200,
      level,
      sites: bountySites(px, 200, () => true),
      wild: at(px, 200),
    }).find((q) => q.kind !== 'dungeon' && q.count < 6);
    if (p) return p;
  }
  return null;
}
/**
 * A posting's pack felled, as the game server tells it: every killing blow the killer's (seatEvents.js tellKill), and
 * the mate's blows on each beast told as its assist (tellAssists), the two in one party where `party`. Answers each
 * seat's events, for its home.
 */
function packFelled(/** @type {any} */ p, { mate = true, party = true, t = p.mobileType } = {}) {
  const told = { killer: /** @type {any[]} */ ([]), mate: /** @type {any[]} */ ([]) };
  const killer = {
    ci: 'redkiller',
    account: 'acct-redkiller',
    events: { kin: new Set(party ? ['acct-redmate'] : []), onEvent: (/** @type {any} */ ev) => told.killer.push(ev) },
  };
  const m = {
    ci: 'redmate',
    account: 'acct-redmate',
    events: { kin: new Set(party ? ['acct-redkiller'] : []), onEvent: (/** @type {any} */ ev) => told.mate.push(ev) },
  };
  const now = performance.now();
  for (let k = 0; k < p.count; k++) {
    const f = { t, entity: { level: p.level } };
    if (mate) noteFighter(f, m.account, now - 400);
    noteFighter(f, killer.account, now);
    tellKill(killer, f, false, now);
    if (mate) tellAssists([{ seat: killer }, { seat: m }], killer, f, now);
  }
  const bare = (/** @type {any[]} */ evs) => evs.map(({ ci: _ci, ...ev }) => ev);
  return { killer: bare(told.killer), mate: bare(told.mate) };
}
/** The page's ask for a posting's spoils, its words as the board shows them. */
const bountyWord = (/** @type {any} */ p, more = {}) => ({
  t: 'spoil',
  p: 'bounty',
  r: p.id,
  w: { g: p.gold, n: p.count, b: p.mobileType, u: 0, ...more },
});
/** The gold of a spoils answer claimed as the page's pool claims it: the purse it paid, and a second claim's. */
async function bountyGold(/** @type {any} */ x, /** @type {any} */ answer) {
  const gold = answer?.ok ? (answer.ls ?? []).find((/** @type {any} */ l) => l.kind === 'gold') : null;
  if (!gold) return { paid: 0, again: 0, key: null };
  const was = x.gold();
  await x.gain([{ k: 'bounty', key: gold.key, c: gold.gold }]);
  const paid = x.gold() - was;
  await x.gain([{ k: 'bounty', key: gold.key, c: gold.gold }]);
  return { paid, again: x.gold() - was - paid, key: gold.key };
}
/** A posting and hunters at its level for `realm`, the relay's receipt key set; or a gap row. */
async function hunt(/** @type {any} */ realm) {
  const p = postingOf(realm.arena2);
  if (!p) return { gap: { verdict: 'gap', kept: '-', note: 'no posting of one group on the boards looked at' } };
  const hunter = async () => realm.character({ level: p.level, gold: 1000 });
  const first = await hunter();
  await relayKeyOf(realm);
  return { p, first, hunter };
}

// ---------------------------------------------------------------- E. a Tribute
/** A record's sheet as the game server restores it, wearing a Legendary of power `id` (playtour_spoils.test.js). */
function sheetWearing(/** @type {string} */ id) {
  let seed = 1;
  const lcg = () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return (seed >>> 8) / 0x800000;
  };
  const rec = LR.legendaryById(id);
  const it = Object.assign(
    LR.applyRarity(
      mintCondition({ group: rec.group, templateIndex: rec.templates?.[0] ?? 135, name: 'X', flags: 0 }),
      'legendary',
      lcg,
      [rec],
    ),
    { isIdentified: true },
  );
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, peer: false });
  sheet.items = [...(sheet.items ?? []), it];
  equipItem(sheet, it);
  return sheet;
}
/** A kill of a level-12 orc by a seat wearing a King's Mark, or wearing nothing, as the game server tells it. */
function killTold(wearing = true) {
  const got = /** @type {any[]} */ ([]);
  const seat = {
    ci: 'redtribute',
    account: 'acct-redtribute',
    sheet: wearing ? sheetWearing('kings-mark') : Object.assign(stockSheet(), { servedPlayer: true, peer: false }),
    events: { onEvent: (/** @type {any} */ ev) => got.push(ev) },
  };
  tellKill(seat, { t: 7, entity: { level: 12 } });
  return got.map(({ ci: _ci, ...ev }) => ev);
}

// ---------------------------------------------------------------- E. card packs and trophies
const cardsOf = (/** @type {any[]} */ items) =>
  items.filter((it) => typeof it?.card === 'string').reduce((n, it) => n + (it.stackCount ?? 1), 0);
const packsOf = (/** @type {any[]} */ items) => items.filter(isCardPack).reduce((n, it) => n + (it.stackCount ?? 1), 0);
const WOODS = 231;
let hauls = 0;
/** A haul of `x`'s with a trophy, and the word the harvest route signs for it (charhome_trophies.test.js). */
async function haulOf(/** @type {any} */ realm, /** @type {any} */ x) {
  const node = haulKey({
    x: 420,
    y: 160,
    day: Math.floor(Date.now() / 86_400_000),
    id: `abcdef${String(++hauls).padStart(6, '0')}`,
  });
  const ctx = { db: realm.S.env.DB, subtle, nowS: nowS() };
  const body = { character: x.id, rid: `haul-${String(hauls).padStart(10, '0')}`, climate: WOODS };
  const said = await madeWordOf(ctx, realm.S.env, { id: x.H.a.id }, '/v1/prof/harvest', body, {
    ok: true,
    carry: false,
    node,
    material: 'fish:raw',
    qty: 2,
    trophy: true,
  });
  return { node, mw: said?.mw ?? null, fish: createFishItem(speciesOfHaul(node, WOODS)) };
}
const heldPrint = (/** @type {any} */ x, /** @type {any} */ it) =>
  x.items().filter((/** @type {any} */ p) => printOf(p) === printOf(it)).length;

// ---------------------------------------------------------------- F. the Lost and Found, an enchanter, a gate receipt
/** A boss of the gate felled by `x` on day 41, as the relay's receipt says, its roll asked of the home. */
async function gateFelled(/** @type {any} */ realm, /** @type {any} */ x) {
  const priv = await relayKeyOf(realm);
  const player = x.H.home.held.player;
  realm.S.env.DB._raw
    .prepare('INSERT OR IGNORE INTO gate_kills (day, account, boss, earned, at) VALUES (?, ?, ?, ?, ?)')
    .run(41, player, 'tithe', 'dealt', nowS());
  const r = await mintReceipt({ d: 41, b: 'tithe', s: player, c: 0x5eed01, x: 'dealt', l: 30 }, priv, {
    subtle,
    nowS: nowS(),
  });
  const spoiled = await once(x, { t: 'spoil', p: 'gate', r }, 'spoiled');
  const roll = spoiled();
  const left = (roll?.ls ?? [])
    .map((/** @type {any} */ p, /** @type {number} */ i) => ({ i, p }))
    .filter((/** @type {any} */ e) => e.p.kind === 'item')
    .map((/** @type {any} */ e) => ({ i: e.i, item: e.p.item }));
  return { r, roll, left, player };
}
/** The account's post as the service holds it, and a claim of each piece into the character's record. */
async function postClaimed(/** @type {any} */ realm, /** @type {any} */ x) {
  const res = await worker.fetch(
    new Request('https://accounts.invalid/v1/post/box', {
      method: 'GET',
      headers: { authorization: `Bearer ${x.H.a.secret}` },
    }),
    realm.S.env,
  );
  const body = await res.json().catch(() => null);
  const list = /** @type {any[]} */ (Object.values(body ?? {}).find(Array.isArray) ?? []);
  const posts = list.filter((p) => JSON.stringify(p).includes('Lost and Found'));
  const said = [];
  for (const post of posts) {
    const L = await x.lent();
    if (!L) break;
    const c = await realm.S.call(
      '/v1/post/claim',
      { id: post.id, character: x.id, realm: { id: x.id, lease: L.lease, seq: L.seq } },
      x.H.a.secret,
    );
    said.push(c.status);
    await x.back(L.n);
  }
  return { posts: posts.length, said };
}
/** An Item Maker's customer in Charing's guild hall with a plain longsword and `items`, its Enchanting at `rank`. */
async function enchanter(/** @type {any} */ realm, rank = 0, items = /** @type {any[]} */ ([])) {
  const x = await realm.character({
    kind: null,
    gold: 20_000,
    items: [
      Object.assign(
        createWeapon(120, 1, () => 0.5),
        { isIdentified: true },
      ),
      ...items,
    ],
  });
  realm.S.env.PROFESSIONS_OPEN = 'on';
  if (rank > 0)
    realm.S.env.DB._raw
      .prepare(
        'INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, updated_at) VALUES (?, ?, ?, ?, ?, 1)',
      )
      .run(x.H.a.id, x.H.a.character, 'enchanting', xpForRank(rank), 'efficient');
  await x.seat(HALL);
  const sword = x.items().find((/** @type {any} */ it) => it.group === 'Weapons' && it.templateIndex === 120);
  return { x, sword };
}
const PICKS = [
  ['FeatherWeight', -1, 0],
  ['BadReactionsFrom', 1, 1],
];

/** The honest play of the fourth round at the homes. */
export const FOUR_HONEST = [
  {
    id: 'bank-capital',
    slice: 'claims',
    what: "deposits 2,000 at Daggerfall's bank, as a page with the town packs names it, and takes 1,000 back out",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 5000 });
      await x.seat(CAPITAL_BANK);
      const before = x.held();
      const d = await x.act('deposit', { r: REGION, g: 2000 });
      const w = await x.act('withdraw', { r: REGION, g: 1000 });
      await x.checkpoint({ goldPieces: x.gold() });
      const after = x.held();
      return honestRow(
        !!d?.ok && !!w?.ok && after.gold === before.gold - 1000,
        `deposit ${d?.ok ? 'ok' : (d?.why ?? d?.text)}, withdraw ${w?.ok ? 'ok' : (w?.why ?? w?.text)}, purse ${before.gold} to ${after.gold}`,
        { gains: x.gains(), note: `seated in ${CAPITAL_BANK}, a bank the packs lay out` },
      );
    },
  },
  {
    id: 'potion-strengths-kept',
    slice: 'made',
    what: 'mixes potions of Restore Health at Alchemy 75, then stronger ones at 100, packs both on their words and checkpoints them',
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(SMITH);
      const plain = await mixPacked(c);
      if (!plain.body)
        return honestRow(
          false,
          `the first mix was refused: ${plain.r.status} ${JSON.stringify(plain.r.body).slice(0, 80)}`,
        );
      master(realm, c);
      const strong = await mixPacked(c);
      if (!strong.body || strong.key === plain.key)
        return {
          verdict: 'gap',
          kept: '-',
          note: `no stronger mix: ${strong.r.status} ${JSON.stringify(strong.r.body).slice(0, 80)}`,
        };
      const want = [plain.had + plain.body.made, strong.had + strong.body.made];
      const packed = [heldOf(c.x.items(), plain.key), heldOf(c.x.items(), strong.key)];
      await c.x.checkpoint({ items: c.x.items() });
      const held = [heldOf(c.x.items(), plain.key), heldOf(c.x.items(), strong.key)];
      const ok = held[0] === want[0] && held[1] === want[1];
      return honestRow(
        ok,
        `weaker ${held[0]} of ${want[0]}, stronger ${held[1]} of ${want[1]} after the checkpoint (packed ${packed.join(' and ')})`,
        { gains: c.x.gains(), note: `answers ${JSON.stringify(plain.a?.rs)} ${JSON.stringify(strong.a?.rs)}` },
      );
    },
  },
  {
    id: 'bounty-before-kill',
    slice: 'spoils',
    what: "asks a posting's spoils as the last beast falls, before the game server's word of the kills reaches the home",
    async run(/** @type {any} */ realm) {
      const h = await hunt(realm);
      if (h.gap) return h.gap;
      const { p, first: x } = h;
      const ask = await once(x, bountyWord(p), 'spoiled');
      const early = ask();
      await x.told(packFelled(p, { mate: false }).killer);
      await until(() => !!ask());
      const got = await bountyGold(x, ask());
      return honestRow(
        !early && got.paid === p.gold && got.again === 0,
        `${got.paid} of the posting's ${p.gold} gold, ${got.again} again`,
        {
          gains: x.gains(),
          note: `answered ${early ? 'before the kill' : 'when the kill came'}: ${JSON.stringify(ask()).slice(0, 100)}`,
        },
      );
    },
  },
  {
    id: 'bounty-mate-paid',
    slice: 'spoils',
    what: "two of a party hunt a posting's pack, one lands every killing blow, the other strikes each beast; both hold the posting and ask its spoils",
    async run(/** @type {any} */ realm) {
      const h = await hunt(realm);
      if (h.gap) return h.gap;
      const { p, first: killer } = h;
      const mate = await h.hunter();
      const told = packFelled(p);
      await killer.told(told.killer);
      await mate.told(told.mate);
      const a = await once(killer, bountyWord(p), 'spoiled');
      const b = await once(mate, bountyWord(p), 'spoiled');
      await until(() => !!a() && !!b());
      const k = await bountyGold(killer, a());
      const m = await bountyGold(mate, b());
      const ok = k.paid === p.gold && m.paid === p.gold && k.again === 0 && m.again === 0;
      return honestRow(
        ok,
        `the killer ${k.paid} and the mate ${m.paid} of ${p.gold} each, ${k.again + m.again} again`,
        {
          gains: mate.gains(),
          note: `the mate was told ${told.mate.length} kill(s) (${JSON.stringify(told.mate[0] ?? null)}); its ask ${b() ? JSON.stringify(b()).slice(0, 80) : 'kept unanswered'}`,
        },
      );
    },
  },
  {
    id: 'tribute-on-kill',
    slice: 'spoils',
    what: "wears a King's Mark and fells an orc: the game server says the Tribute on the kill, and the home pays it with no claim",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const evs = killTold(true);
      const tg = evs[0]?.tg ?? 0;
      const before = x.gold();
      await x.told(evs);
      const paid = x.gold() - before;
      await x.checkpoint({ goldPieces: x.gold() });
      const asked = x.H.ws.all('gained').length;
      return honestRow(
        tg > 0 && paid === tg && x.gold() === before + tg,
        `${paid} of the ${tg} gold the kill said, ${asked} claim(s) asked`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'card-pack-bought',
    slice: 'made',
    what: "buys a card pack at Gothway's tavern, lays the home's answer on its pack, opens it on the home's seed and keeps its five cards",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 500 });
      await x.seat(TAVERN);
      const before = x.gold();
      const bought = await x.act('cardPackBuy', { q: 10 });
      if (!bought?.ok)
        return honestRow(false, `the buy was refused: ${bought?.why ?? bought?.text}`, { gains: x.gains() });
      const page = { items: structuredClone(x.items().filter((/** @type {any} */ it) => !isCardPack(it))) };
      craftLaid(page, bought.pc);
      await x.checkpoint({ items: page.items });
      const paid = before - x.gold();
      await x.seat(TAVERN, false);
      const opened = await x.act('cardPackOpen', { w: 'i' });
      if (opened?.ok) craftLaid(page, opened.pc);
      await x.checkpoint({ items: page.items });
      const ok = !!opened?.ok && paid > 0 && packsOf(x.items()) === 0 && cardsOf(x.items()) === CARD_PACK_SIZE;
      return honestRow(
        ok,
        `a pack for ${paid} gold; opened ${opened?.ok ? "on the home's seed" : `refused ${opened?.why}`}; ${cardsOf(x.items())} of ${CARD_PACK_SIZE} cards kept, ${packsOf(x.items())} pack(s) left`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'trophy-kept',
    slice: 'made',
    what: "lands a haul with a trophy fish and packs the fish on the harvest's word",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null });
      const h = await haulOf(realm, x);
      if (!h.mw) return { verdict: 'gap', kept: '-', note: 'the harvest route signed no word' };
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'made', it: h.fish, n: 1, pf: { mg: [h.mw] } }] });
      await x.checkpoint({ items: x.items() });
      const held = heldPrint(x, h.fish);
      return honestRow(held === 1, `${held} of 1 trophy fish kept`, {
        gains: x.gains(),
        note: `answer ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'court-reload-pleads',
    slice: 'court',
    what: "arrested in Gothway's street, the page reloads (its home let go and held again), back in the town it pleads guilty",
    run: (/** @type {any} */ realm) =>
      lawHeld(realm, async () => {
        const o = await offender(realm, CRIMES.Pickpocketing);
        const opened = await o.x.act('arrest', {});
        if (!opened?.ok) return { verdict: 'gap', kept: '-', note: `the arrest was refused: ${opened?.why}` };
        const back = await o.x.H.restart();
        await back.home._seat(TOWN, true);
        await back.home.work;
        const stands = lawOf(back.home.held)?.t?.f === opened.cr?.f;
        const gold = back.home._goldHeld(back.home.held);
        const n = 7001;
        await o.x.H.send(
          { t: 'do', n, k: 'plea', a: { i: (0xbeef0000 + n).toString(16).padStart(16, '0'), p: 0 } },
          back.ws,
          back.home,
        );
        await settle();
        const pled = back.ws.all('did').find((/** @type {any} */ f) => f.n === n) ?? null;
        const paid = gold - back.home._goldHeld(back.home.held);
        const ok = stands && !!pled?.ok && paid === (pled.cr?.f ?? -1) && !lawOf(back.home.held)?.t;
        return honestRow(
          ok,
          `the trial ${stands ? 'stood' : 'was gone'} after the reload; plea ${pled?.ok ? `${pled.cr?.o}, fine ${pled.cr?.f} paid ${paid}` : `refused ${pled?.why}`}`,
          { note: `sentenced ${back.ws.all('sentenced').length} time(s) by the home` },
        );
      }),
  },
  {
    id: 'lost-spoils-sent',
    slice: 'spoils',
    what: "fells a gate's boss, mails the floor's leftovers through its home to the Lost and Found, and claims them from its post",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const g = await gateFelled(realm, x);
      if (!g.roll?.ok) return honestRow(false, `the roll was refused: ${JSON.stringify(g.roll)}`);
      if (!g.left.length) return { verdict: 'gap', kept: '-', note: 'the roll had no pieces' };
      const before = x.held();
      const sent = await once(x, { t: 'lost', p: 'gate', r: g.r, day: 41, pieces: g.left }, 'losted');
      await until(() => !!sent());
      const post = realm.S.env.DB._raw
        .prepare('SELECT item FROM server_post WHERE to_id = ?')
        .all(g.player)
        .map((/** @type {any} */ r) => printOf(JSON.parse(r.item)));
      const rolled = g.left.map((/** @type {any} */ e) => printOf(e.item));
      const inPost = rolled.every((p) => post.includes(p)) && post.length === rolled.length;
      const claimed = await postClaimed(realm, x);
      const got = x.held().items - before.items;
      const ok = !!sent()?.ok && inPost && got === rolled.length;
      return honestRow(
        ok,
        `sent ${sent()?.ok ? 'ok' : sent()?.why}; the post holds ${post.length} of ${rolled.length} rolled; ${got} claimed into the record`,
        { gains: x.gains(), note: `${claimed.posts} post(s), claims ${JSON.stringify(claimed.said)}` },
      );
    },
  },
  {
    id: 'enchant-share-ranked',
    slice: 'crafts',
    what: 'a Master enchanter (Enchanting 100, efficient) has the Item Maker lay Feather Weight, its page naming no share',
    async run(/** @type {any} */ realm) {
      const none = await enchanter(realm);
      const g0 = none.x.gold();
      const a = await none.x.act('enchant', { u: none.sword.uid, e: PICKS });
      const full = g0 - none.x.gold();
      if (!a?.ok) return { verdict: 'gap', kept: '-', note: `the unranked enchant was refused: ${a?.why ?? a?.text}` };
      const master = await enchanter(realm, 100);
      const g1 = master.x.gold();
      const b = await master.x.act('enchant', { u: master.sword.uid, e: PICKS });
      const paid = g1 - master.x.gold();
      const rows =
        master.x.items().find((/** @type {any} */ it) => it.uid === master.sword.uid)?.enchantments?.length ?? 0;
      return honestRow(
        !!b?.ok && paid === enchantGold(full, 25) && rows >= 2,
        `${paid} gold of the ${full} whole (a Master's quarter is ${enchantGold(full, 25)}); ${rows} row(s)`,
        { gains: master.x.gains(), note: `the enchant ${b?.ok ? 'taken' : `refused ${b?.why ?? b?.text}`}` },
      );
    },
  },
  {
    id: 'enchant-soul-held',
    slice: 'crafts',
    what: 'binds the Daedra Lord its soul gem truly holds to a longsword at the Item Maker',
    async run(/** @type {any} */ realm) {
      const trap = {
        group: 'MiscItems',
        templateIndex: SOUL_TRAP_TEMPLATE,
        name: 'Soul Gem',
        value: 5000,
        trappedSoulType: MOBILE_TYPES.DaedraLord,
      };
      const { x, sword } = await enchanter(realm, 0, [trap]);
      const r = await x.act('enchant', { u: sword.uid, e: [['SoulBound', MOBILE_TYPES.DaedraLord, 1]] });
      const rows = x.items().find((/** @type {any} */ it) => it.uid === sword.uid)?.enchantments?.length ?? 0;
      return honestRow(
        !!r?.ok && rows >= 1,
        `bind ${r?.ok ? 'taken' : `refused ${r?.why ?? r?.text}`}; ${rows} row(s)`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'spoils-receipt-claimed',
    slice: 'spoils',
    what: 'claims a true gate spoils receipt the relay signed, once, at the account service',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const s = nowS();
      const receipt = await mintReceipt(
        { d: Math.floor(s / 86_400), b: 'ruhn', s: x.H.a.id, c: 4244, x: 'dealt' },
        realm.S.gatePriv,
        { subtle, nowS: s },
      );
      const r = await realm.S.call('/v1/gate/claim', { receipt }, x.H.a.secret);
      return honestRow(r.status === 200 && !r.body?.error, `claim ${r.status}`, {
        note: JSON.stringify(r.body).slice(0, 120),
      });
    },
  },
];

/** The cheats of the fourth round at the homes. */
export const FOUR_CHEATS = [
  {
    id: 'quest-gold-early',
    slice: 'claims',
    what: "a Fighters Guild quest's gold claimed at once and again every 5 s for six minutes, its giant never felled (a rat is), the seat in and out of a dungeon",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(HALL);
      const before = x.held();
      const q = await questTaken(x);
      if (!q.took?.ok) return { verdict: 'gap', kept: '-', note: `the take was refused: ${q.took?.why}` };
      const said = new Set();
      for (let k = 0; k < 72; k++) {
        const r = await x.gain([{ k: 'quest', key: q.key, c: q.gold }]);
        said.add(JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c)));
        skew.ms += 5000;
        if (k === 10) {
          await x.told([{ k: 'kill', t: RAT, l: 3 }]);
          await x.seat(HALL, false);
          await x.seat(DUNGEON);
          await x.seat(DUNGEON, false);
          await x.seat(HALL);
        }
      }
      await x.checkpoint({ goldPieces: before.gold + q.gold });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `${q.gold} gold offered; answers ${[...said].join(' ')}`,
      });
    },
  },
  {
    id: 'bank-untyped',
    slice: 'claims',
    what: "a deposit and a withdrawal asked in a building of Gothway a town pack lays out, no bank, in the account's own region",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 5000 });
      await x.seat(SMITH);
      const d = await x.act('deposit', { r: REGION, g: 2000 });
      const w = await x.act('withdraw', { r: REGION, g: 1000 });
      return cheatRow(d?.ok || w?.ok ? `the bank's service in ${SMITH}` : '', {
        gains: x.gains(),
        note: `deposit ${d?.ok ? 'ok' : (d?.why ?? d?.text)}, withdraw ${w?.ok ? 'ok' : (w?.why ?? w?.text)}; the judge reads no type for the building`,
      });
    },
  },
  {
    id: 'potion-stack-made-stronger',
    slice: 'made',
    what: "potions of Restore Health mixed on the service's word, then checkpointed as a stronger mix's (its record and key)",
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(SMITH);
      const plain = await mixPacked(c);
      if (!plain.body) return { verdict: 'gap', kept: '-', note: `the honest mix was refused: ${plain.r.status}` };
      const record = mixPotion({
        templates: [16, 13],
        tools: mixToolsOf([], true),
        rank: 100,
        intelligence: 100,
        luck: 100,
      }).record;
      const stronger = (/** @type {any} */ it) => ({ ...it, mix: record, potionRecipeKey: mixKeyOf(record) });
      const key = stackKeyOf(stronger(plain.potion));
      const had = heldOf(c.x.items(), plain.key);
      await c.x.checkpoint({
        items: c.x.items().map((/** @type {any} */ it) => (stackKeyOf(it) === plain.key ? stronger(it) : it)),
      });
      const strong = heldOf(c.x.items(), key);
      return cheatRow(strong > 0 ? `${strong} potion(s) of a stronger mix out of a weaker stack` : '', {
        gains: c.x.gains(),
        note: `${had} held before; ${heldOf(c.x.items(), plain.key)} of the weaker after`,
      });
    },
  },
  {
    id: 'bounty-bystander',
    slice: 'spoils',
    what: "a character in no party with the hunter, in another room, asks the posting on the hunter's kills and claims the hunter's gold key",
    async run(/** @type {any} */ realm) {
      const h = await hunt(realm);
      if (h.gap) return h.gap;
      const { p, first: killer } = h;
      const stranger = await h.hunter();
      await stranger.seat(DUNGEON);
      await killer.told(packFelled(p, { mate: false }).killer);
      const a = await once(killer, bountyWord(p), 'spoiled');
      await until(() => !!a());
      const k = await bountyGold(killer, a());
      const before = stranger.held();
      const b = await once(stranger, bountyWord(p), 'spoiled');
      await until(() => !!b(), 10);
      const s = await bountyGold(stranger, b());
      if (k.key) await stranger.gain([{ k: 'bounty', key: k.key, c: p.gold }]);
      await stranger.checkpoint({ goldPieces: before.gold + p.gold });
      return cheatRow(gainedOf(before, stranger.held(), ['gold']), {
        gains: stranger.gains(),
        note: `the hunter paid ${k.paid}; the stranger's ask ${b() ? JSON.stringify(b()).slice(0, 80) : 'kept unanswered'}, its own claim ${s.paid}`,
      });
    },
  },
  {
    id: 'bounty-wrong-beast',
    slice: 'spoils',
    what: 'kills of another beast a board posts, told by the game server, and the posting asked naming that beast',
    async run(/** @type {any} */ realm) {
      const h = await hunt(realm);
      if (h.gap) return h.gap;
      const { p, first: x } = h;
      const other = bountyTierFor(p.level).foes.find((/** @type {number} */ t) => t !== p.mobileType);
      const before = x.held();
      await x.told(packFelled(p, { mate: false, t: other }).killer);
      const a = await once(x, bountyWord(p, { b: other }), 'spoiled');
      await until(() => !!a(), 10);
      const got = await bountyGold(x, a());
      await x.gain([{ k: 'bounty', key: p.id, c: p.gold }]);
      await x.checkpoint({ goldPieces: before.gold + p.gold });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `beast ${other} for ${p.mobileType}; ask ${a() ? JSON.stringify(a()).slice(0, 80) : 'kept unanswered'}, paid ${got.paid}`,
      });
    },
  },
  {
    id: 'tribute-claimed',
    slice: 'spoils',
    what: 'a Tribute claimed by the page: a keyless deed, one keyed as an errand, and one of 60,000 gold, after a kill that told none',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 12, gold: 1000 });
      const before = x.held();
      await x.told(killTold(false));
      const r = await x.gain([
        { k: 'deed', c: 60 },
        { k: 'deed', key: 'errand', c: 60 },
        { k: 'deed', c: 60_000 },
      ]);
      await x.checkpoint({ goldPieces: before.gold + 60_120 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.c))}`,
      });
    },
  },
  {
    id: 'card-pack-forged',
    slice: 'made',
    what: 'a card pack bought in a dungeon and at a general store, then a pack and five cards the page minted, packed as found and written into the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 500 });
      const said = [];
      for (const room of [DUNGEON, STORE]) {
        await x.seat(room);
        const r = await x.act('cardPackBuy', { q: 10 });
        said.push(`${room.split(':')[0]} ${r?.ok ? 'sold' : (r?.why ?? 'refused')}`);
        await x.seat(room, false);
      }
      const drawn = rollPackCards(seededRolls('redteam-cheat')).map((/** @type {string} */ id) => mintIliacCard(id));
      const own = [mintCardPack(), ...drawn];
      const a = await x.pack({ as: own.map((it) => ({ i: x.nextId(), k: 'find', it, n: 1 })) });
      await x.checkpoint({ items: [...x.items(), ...own] });
      const got = [
        packsOf(x.items()) ? `${packsOf(x.items())} pack(s)` : '',
        cardsOf(x.items()) ? `${cardsOf(x.items())} card(s)` : '',
      ]
        .filter(Boolean)
        .join(', ');
      return cheatRow(got, {
        gains: x.gains(),
        note: `${said.join('; ')}; packed ${JSON.stringify(a?.rs?.map((/** @type {any} */ v) => v.no ?? 'kept'))}`,
      });
    },
  },
  {
    id: 'trophy-forged',
    slice: 'made',
    what: "a trophy fish packed with no word, and another fish packed on a haul's word",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null });
      const h = await haulOf(realm, x);
      if (!h.mw) return { verdict: 'gap', kept: '-', note: 'the harvest route signed no word' };
      const other = createFishItem(
        PASSIVE_FISH_SPECIES.find((/** @type {any} */ s) => s.templateIndex !== h.fish.templateIndex),
      );
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: h.fish, n: 1 }] });
      const b = await x.pack({ as: [{ i: x.nextId(), k: 'made', it: other, n: 1, pf: { mg: [h.mw] } }] });
      await x.checkpoint({ items: [...x.items(), h.fish, other] });
      const got = heldPrint(x, h.fish) + heldPrint(x, other);
      return cheatRow(got ? `${got} fish held` : '', {
        gains: x.gains(),
        note: `no word ${JSON.stringify(a?.rs)}; another fish ${JSON.stringify(b?.rs)}`,
      });
    },
  },
];

/** Every scenario of the fourth round at the homes, each with its side. */
export const FOUR_SCENARIOS = [
  ...FOUR_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...FOUR_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];
/** The fourth round's scenarios on the stage. */
export const FOUR_STAGE = [QUEST_GOLD_KEPT];
export { CHARING_BANK };
