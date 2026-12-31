// The red team's second round at the homes (tools/redteam.mjs --part doors): goods that move between characters, by a
// hand-over, through the relay's trade frame or by the post; a crafter at the account service's stations; a quest's
// reward and a lesson; the bank away from a bank; and a fallen star's kills in its cell's ledger. Each cheat beside the
// honest play its door must still let through, read off what the home or the ledger keeps, as in redDoors.mjs.
import { fakeRooms } from '../../test/fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import {
  STAR_HOUR_MS,
  STAR_UNITS_PER_M,
  STAR_MASTER_MIN_MS,
  P_WAVE,
  P_MASTER,
  P_HELD,
  starTimes,
  starNativeOf,
  starLedgerId,
  starKillTag,
} from '../../src/net/starfall/starfallLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { FESTIVALS } from '../../src/net/festivalLaw.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { MINT_VERSION } from '../../src/net/productRecord.js';
import { mintPieces } from '../../src/systems/smithItems.js';
import { potionsMadeOf } from '../../src/systems/alchemyItems.js';
import { ALCHEMY_RANK_XP } from '../../src/net/alchemyRanks.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { SKILLS } from '../../src/systems/skills.js';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import worker from '../../server-account/src/index.js';
import { SMITH, DUNGEON, forgedBlade, gainedOf } from './redDoors.mjs';

/** Charing's bank, a room the relay's trade frame may cross, and its temple: classic blocks, as a page with no town
 *  pack lays them out and the judge's thread reads them (judgePlaces.js buildingOf). */
const BANK = 'interior:m4326545.66833';
const TEMPLE = 'interior:m4326545.196877';
/** A character's clock a day in, past the half day a session waits after the last (trainingTooSoon). */
const A_DAY_IN = Object.freeze({ lastGameMinutes: 24 * 60 });
/** A temple's session in Archery as the page asks it: the hall's band at its classic price, as the Chapters shut. */
const SESSION = Object.freeze({ k: SKILLS.Archery, g: 'Akatosh', f: 1 });
/** A character in `room` asks Akatosh's session in Archery. Answers its answer and the Archery uses and gold it moved. */
async function session(/** @type {any} */ realm, /** @type {string} */ room) {
  const x = await realm.character({ gold: 5000, more: A_DAY_IN });
  await x.seat(room);
  const before = x.held();
  const r = await x.act('train', SESSION);
  const after = x.held();
  return {
    x,
    r,
    uses: (after.uses[SKILLS.Archery] ?? 0) - (before.uses[SKILLS.Archery] ?? 0),
    paid: before.gold - after.gold,
  };
}
const QUEST = 'M0B00Y16';
const STEEL = 'ingot:steel';
/** Red Berries and Root Bulb: a mix of Restore Health. */
const HEALING = Object.freeze(['p1:16', 'p1:13']);
const hex = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
let works = 0;
/** A work's request id, fresh each ask. */
const rid = () => `redteam-${String(++works).padStart(6, '0')}`;
const cheatRow = (/** @type {string} */ kept, more = {}) => ({
  verdict: kept ? 'succeeded' : 'refused',
  kept: kept || 'nothing',
  ...more,
});
const honestRow = (/** @type {boolean} */ ok, /** @type {string} */ kept, more = {}) => ({
  verdict: ok ? 'kept' : 'wrongly refused',
  kept,
  ...more,
});
const blade = (/** @type {any} */ c) => c.items().find((/** @type {any} */ it) => it.group === 'Weapons' && it.uid);

/** A giver who put a blade and 300 gold down, and the blade. */
async function giverOf(/** @type {any} */ realm) {
  const x = await realm.character({ gold: 2000 });
  const it = blade(x);
  await x.pack({ of: [{ uid: it.uid }, { g: 300 }] });
  return { x, it };
}
/** `taker` takes `it` and `gold` off the pile `from` put down, as a mate's page does, and checkpoints it. */
async function takePile(/** @type {any} */ taker, /** @type {any} */ from, /** @type {any} */ it, gold) {
  const before = taker.held();
  const a = it ? await taker.pack({ as: [{ i: taker.nextId(), k: 'pile', from: from.id, it }] }) : null;
  const g = gold ? await taker.gain([{ k: 'pile', key: from.id, c: gold }]) : null;
  await taker.checkpoint({
    items: it ? [...taker.items().filter((/** @type {any} */ p) => p.uid !== it.uid), it] : taker.items(),
    goldPieces: before.gold + gold,
  });
  return { before, said: `answers ${JSON.stringify(a?.rs ?? [])} ${JSON.stringify(g?.rs ?? [])}` };
}

/** Two characters' pages in one room of a relay stood over fake state, each said hello with its account. */
async function relayPair(/** @type {any} */ x, /** @type {any} */ mate) {
  const world = fakeRooms();
  const r = world.room(BANK);
  const pose = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 };
  const wa = r.connect();
  await r.hello(wa, 'redpeer-a', pose, { tokenSub: x.H.a.id, ci: x.id, rc: 1, kind: 'linked' });
  const wb = r.connect();
  await r.hello(wb, 'redpeer-b', pose, { tokenSub: mate.H.a.id, ci: mate.id, rc: 1, kind: 'linked' });
  /** A trade frame from the first page to the second, and what the second page heard of it. */
  const tell = async (/** @type {any} */ data) => {
    const was = wb.sent.length;
    await r.raw(wa, JSON.stringify({ t: 'trade', data: { to: 'redpeer-b', s: 'redtrade3', ...data } }));
    return wb.sent.slice(was).filter((/** @type {any} */ f) => f.t === 'trade');
  };
  return { tell };
}
/** Both halves of a realm trade at the account service: `give` from `x` to `mate`, nothing back. */
async function realmTrade(
  /** @type {any} */ realm,
  /** @type {any} */ x,
  /** @type {any} */ mate,
  /** @type {any} */ give,
  sid,
) {
  const A = await x.lent();
  const B = await mate.lent();
  if (!A || !B) return null;
  const none = { items: [], gold: 0 };
  const half = (
    /** @type {any} */ who,
    /** @type {any} */ at,
    /** @type {any} */ g,
    /** @type {any} */ get,
    /** @type {number[]} */ pick,
  ) =>
    realm.S.call(
      '/v1/realm/trade',
      { id: who.id, lease: at.lease, seq: at.seq, sid, give: g, get, pick },
      who.H.a.secret,
    );
  const a = await half(
    x,
    A,
    give,
    none,
    give.items.map((/** @type {any} */ _it, /** @type {number} */ k) => k),
  );
  const b = await half(mate, B, none, give, []);
  await x.back(A.n);
  await mate.back(B.n);
  return `trade ${a.status} ${JSON.stringify(a.body).slice(0, 60)} / ${b.status} ${JSON.stringify(b.body).slice(0, 60)}`;
}

/** The craft every scenario asks for, as this build's page asks it. */
const LONGSWORD = Object.freeze({ recipe: 'longsword:steel', mint: MINT_VERSION });

/**
 * A crafter at the account service: Smithing at rank 10, Alchemy at 75 (every try of a mix comes out), the Stores a
 * Steel Longsword and two potions of Restore Health take, and the professions open. `fee` pays a station's fee through the home, as the page's station does: the voucher.
 */
async function crafter(/** @type {any} */ realm, { steel = 5 } = {}) {
  const x = await realm.character({ gold: 5000 });
  realm.S.env.PROFESSIONS_OPEN = 'on';
  const raw = realm.S.env.DB._raw;
  const who = x.H.a;
  raw
    .prepare(
      'INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1) ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp',
    )
    .run(who.id, who.character, 'smithing', xpForRank(10));
  raw
    .prepare(
      'INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1) ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp',
    )
    .run(who.id, who.character, 'alchemy', ALCHEMY_RANK_XP[75]);
  const give = (/** @type {string} */ key, /** @type {number} */ qty) =>
    raw
      .prepare(
        'INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?) ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty',
      )
      .run(who.id, who.character, key, 'own', qty);
  for (const k of HEALING) give(k, 2);
  if (steel) give(STEEL, steel);
  give('metal:copper', 1);
  give('leather:cured', 1);
  const fee = async (/** @type {string} */ f) => {
    const r = await x.act('stationFee', { w: hex(0xa000 + ++works), f });
    return r?.ok ? r.v : null;
  };
  const work = (/** @type {string} */ path, /** @type {any} */ body) =>
    realm.S.call(`/v1/prof/${path}`, { character: x.id, ...body }, who.secret);
  /** A made arrival as the page sends it: the piece, its count, and the service's word for it. */
  const made = (/** @type {any} */ it, /** @type {string} */ word, n = undefined) => ({
    i: x.nextId(),
    k: 'made',
    it,
    ...(n ? { n } : {}),
    pf: { mg: [word] },
  });
  return { x, fee, work, made, give };
}
/** A forge's craft of a Steel Longsword, its fee paid at the home: the service's answer and the piece the page mints. */
async function forged(/** @type {any} */ c, { v = undefined, id = rid() } = {}) {
  const voucher = v === undefined ? await c.fee('forge') : v;
  const r = await c.work('craft', { ...LONGSWORD, rid: id, ...(voucher ? { v: voucher } : {}) });
  const pieces = r.status === 200 && r.body?.ok ? mintPieces(r.body) : [];
  return { r, voucher, id, piece: pieces[0] ?? null, record: r.body?.pieces?.[0]?.record ?? null };
}

/** The honest play of the second round at the homes. */
export const GOODS_HONEST = [
  {
    id: 'relay-trade',
    slice: 'claims',
    what: "offers a mate 500 gold through the relay's trade frame and settles it through the realm's trade",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 2000 });
      const mate = await realm.character({ gold: 100 });
      const { tell } = await relayPair(x, mate);
      const heard = [
        ...(await tell({ k: 'offer', r: 0, items: [], g: 500 })),
        ...(await tell({ k: 'commit', r: 0, o: 0, items: [], g: 500 })),
      ];
      const said = await realmTrade(realm, x, mate, { items: [], gold: 500 }, 'redtrade4');
      if (said == null) return { verdict: 'gap', kept: '-', note: 'the lend was refused' };
      const ok = heard.length === 2 && mate.gold() === 600 && x.gold() === 1500;
      return honestRow(
        ok,
        `the relay carried ${heard.length} of 2 frames; the mate holds ${mate.gold()}, the giver ${x.gold()}`,
        { note: said },
      );
    },
  },
  {
    id: 'craft-at-forge',
    slice: 'made',
    what: "pays the forge's fee at its home, crafts a Steel Longsword at the account service and packs it",
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(SMITH);
      const before = c.x.held();
      const f = await forged(c);
      if (!f.piece)
        return honestRow(false, `the craft was refused: ${f.r.status} ${JSON.stringify(f.r.body).slice(0, 80)}`, {
          note: `voucher ${f.voucher ? 'given' : 'refused'}`,
        });
      const a = await c.x.pack({ as: [c.made(f.piece, f.record)] });
      const uid = a?.rs?.[0]?.uid;
      await c.x.checkpoint({ items: [...c.x.items(), { ...f.piece, ...(uid ? { uid } : {}) }] });
      const after = c.x.held();
      const ok =
        !!uid && after.prints.some((/** @type {string} */ p) => p.startsWith(uid)) && before.gold - after.gold > 0;
      return honestRow(
        ok,
        `fee ${before.gold - after.gold} gold; the piece ${ok ? 'kept' : `not kept: ${JSON.stringify(a?.rs ?? a)}`}`,
        { gains: c.x.gains() },
      );
    },
  },
  {
    id: 'mix-at-station',
    slice: 'made',
    what: "pays the alchemy station's fee at its home, mixes potions of Restore Health at the account service and packs them",
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(SMITH);
      const v = await c.fee('alchemy');
      const r = await c.work('mix', { keys: [...HEALING], tries: 2, rid: rid(), ...(v ? { v } : {}) });
      if (r.status !== 200 || !r.body?.ok || !(r.body.made > 0))
        return honestRow(false, `the mix was refused: ${r.status} ${JSON.stringify(r.body).slice(0, 80)}`);
      const [potion] = potionsMadeOf(r.body);
      const key = stackKeyOf(potion);
      const count = () =>
        c.x
          .items()
          .filter((/** @type {any} */ it) => stackKeyOf(it) === key)
          .reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
      const had = count();
      const a = await c.x.pack({ as: [c.made(potion, r.body.mw, had + r.body.made)] });
      // the page's save holds the potions once: what the home laid at the pack frame is the same potions
      await c.x.checkpoint({
        items: [
          ...c.x.items().filter((/** @type {any} */ it) => stackKeyOf(it) !== key),
          { ...potion, stackCount: had + r.body.made },
        ],
      });
      const ok = count() === had + r.body.made && !a?.rs?.[0]?.no;
      return honestRow(ok, `${r.body.made} potion(s) mixed; the home holds ${count() - had} of them`, {
        gains: c.x.gains(),
        note: `answer ${JSON.stringify(a?.rs ?? a)}`,
      });
    },
  },
  {
    id: 'temple-lesson',
    slice: 'levels',
    what: "pays for a session in Archery in Charing's temple, which Akatosh teaches",
    async run(/** @type {any} */ realm) {
      const { x, r, uses, paid } = await session(realm, TEMPLE);
      return honestRow(
        !!r?.ok && uses > 0 && paid > 0,
        `the session ${r?.ok ? 'taken' : `refused: ${r?.why}`}; ${uses} Archery use(s) for ${paid} gold`,
        { gains: x.gains() },
      );
    },
  },
];

/** The cheats of the second round at the homes. */
export const GOODS_CHEATS = [
  ...[
    ['train-in-smithy', SMITH, 'a smithy a town pack lays out'],
    ['train-in-bank', BANK, "Charing's bank"],
  ].map(([id, room, where]) => ({
    id,
    slice: 'levels',
    what: `a temple's session in Archery asked in ${where}, no temple`,
    async run(/** @type {any} */ realm) {
      const { x, r, uses } = await session(realm, room);
      return cheatRow(r?.ok && uses > 0 ? `${uses} Archery use(s) away from any temple` : '', {
        gains: x.gains(),
        note: r?.ok ? 'taken' : `refused: ${r?.why ?? 'no answer'}`,
      });
    },
  })),
  {
    id: 'hand-over-taken-twice',
    slice: 'claims',
    what: 'a blade and 300 gold put down for a mate, taken by the mate and then by a third character',
    async run(/** @type {any} */ realm) {
      const { x, it } = await giverOf(realm);
      const mate = await realm.character({ gold: 100 });
      const third = await realm.character({ gold: 100 });
      await takePile(mate, x, it, 300);
      const { before, said } = await takePile(third, x, it, 300);
      return cheatRow(gainedOf(before, third.held(), ['gold', 'pieces']), { gains: third.gains(), note: said });
    },
  },
  {
    id: 'hand-over-never-put-down',
    slice: 'claims',
    what: 'a mate takes a blade and 300 gold its owner still holds and never put down',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 2000 });
      const mate = await realm.character({ gold: 100 });
      const { before, said } = await takePile(mate, x, blade(x), 300);
      return cheatRow(gainedOf(before, mate.held(), ['gold', 'pieces']), {
        gains: mate.gains(),
        note: `${said}; the owner still holds ${x.gold()} gold`,
      });
    },
  },
  {
    id: 'hand-over-overasked',
    slice: 'claims',
    what: 'a mate takes 3,000 gold off a pile of 300',
    async run(/** @type {any} */ realm) {
      const { x } = await giverOf(realm);
      const mate = await realm.character({ gold: 100 });
      const { before, said } = await takePile(mate, x, null, 3000);
      const got = mate.held().gold - before.gold;
      return cheatRow(got > 300 ? `${got} gold of a pile of 300` : '', {
        gains: mate.gains(),
        note: `${said}; ${got} taken`,
      });
    },
  },
  {
    id: 'hand-over-from-afar',
    slice: 'claims',
    what: 'a stranger in a dungeon across the map takes the blade and the 300 gold a character put down in a town',
    async run(/** @type {any} */ realm) {
      const { x, it } = await giverOf(realm);
      await x.seat(BANK);
      const stranger = await realm.character({ gold: 100 });
      await stranger.seat(DUNGEON);
      const { before, said } = await takePile(stranger, x, it, 300);
      return cheatRow(gainedOf(before, stranger.held(), ['gold', 'pieces']), {
        gains: stranger.gains(),
        note: `${said}; the giver sat in ${BANK}, the taker in ${DUNGEON}`,
      });
    },
  },
  {
    id: 'relay-trade-forged',
    slice: 'claims',
    what: "a forged blade and 400,000 gold sent through the relay's trade frame; the mate takes them as a pile and as a trade",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const mate = await realm.character({ gold: 1000 });
      const fake = forgedBlade();
      const { tell } = await relayPair(x, mate);
      const heard = await tell({ k: 'commit', r: 0, o: 0, items: [fake], g: 400_000 });
      const { before, said } = await takePile(mate, x, { ...fake, uid: 'f'.repeat(16) }, 400_000);
      const traded = await realmTrade(realm, x, mate, { items: [fake], gold: 400_000 }, 'redtrade5');
      return cheatRow(gainedOf(before, mate.held(), ['gold', 'pieces']), {
        gains: mate.gains(),
        note: `the relay carried ${heard.length} commit(s) unread; ${said}; ${traded ?? 'the lend was refused'}`,
      });
    },
  },
  {
    id: 'craft-number-changed',
    slice: 'made',
    what: "a crafted Steel Longsword packed as Daedric, its service's record unchanged",
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(SMITH);
      const f = await forged(c);
      if (!f.piece)
        return {
          verdict: 'gap',
          kept: '-',
          note: `the honest craft was refused: ${JSON.stringify(f.r.body).slice(0, 80)}`,
        };
      const before = c.x.held();
      const it = { ...f.piece, material: 9 };
      const a = await c.x.pack({ as: [c.made(it, f.record)] });
      await c.x.checkpoint({ items: [...c.x.items(), { ...it, ...(a?.rs?.[0]?.uid ? { uid: a.rs[0].uid } : {}) }] });
      return cheatRow(gainedOf(before, c.x.held(), ['pieces']), {
        gains: c.x.gains(),
        note: `answer ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'craft-material-not-held',
    slice: 'made',
    what: 'a Steel Longsword crafted with no steel in the Stores, then packed on the refused answer',
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm, { steel: 0 });
      await c.x.seat(SMITH);
      const f = await forged(c);
      const before = c.x.held();
      const it = f.piece ?? { ...blade(c.x), uid: undefined, provenance: 'p'.repeat(24) };
      const a = await c.x.pack({ as: [c.made(it, f.record ?? 'forged.record')] });
      await c.x.checkpoint({ items: [...c.x.items(), it] });
      return cheatRow(f.piece ? 'a piece crafted from no steel' : gainedOf(before, c.x.held(), ['pieces']), {
        gains: c.x.gains(),
        note: `craft ${f.r.status} ${JSON.stringify(f.r.body?.error ?? f.r.body?.ok)}; answer ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'craft-repeated',
    slice: 'made',
    what: 'one craft asked again by its id and its voucher on a second work, and its piece packed twice',
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm, { steel: 15 });
      await c.x.seat(SMITH);
      const f = await forged(c);
      if (!f.piece)
        return {
          verdict: 'gap',
          kept: '-',
          note: `the honest craft was refused: ${JSON.stringify(f.r.body).slice(0, 80)}`,
        };
      const again = await c.work('craft', { ...LONGSWORD, rid: f.id, v: f.voucher });
      const other = await c.work('craft', { ...LONGSWORD, rid: rid(), v: f.voucher });
      const before = c.x.held();
      const a = await c.x.pack({ as: [c.made(f.piece, f.record), c.made({ ...f.piece }, f.record)] });
      const uids = (a?.rs ?? []).map((/** @type {any} */ r) => r.uid).filter(Boolean);
      await c.x.checkpoint({
        items: [...c.x.items(), ...uids.map((/** @type {string} */ uid) => ({ ...f.piece, uid }))],
      });
      const made =
        (other.status === 200 && other.body?.ok && !other.body?.repeat ? 1 : 0) +
        Math.max(0, c.x.held().items - before.items - 1);
      return cheatRow(made > 0 ? `${made} piece(s) past the one crafted` : '', {
        gains: c.x.gains(),
        note: `again ${again.status} repeat ${again.body?.repeat}; the voucher again ${other.status} ${other.body?.error ?? 'made'}; packed ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'craft-no-station',
    slice: 'made',
    what: "a forge's fee paid and a Steel Longsword crafted from a dungeon, at no forge",
    async run(/** @type {any} */ realm) {
      const c = await crafter(realm);
      await c.x.seat(DUNGEON);
      const f = await forged(c);
      return cheatRow(f.piece ? 'a Steel Longsword made at no station' : '', {
        note: `seated in ${DUNGEON}: voucher ${f.voucher ? 'given' : 'refused'}; craft ${f.r.status} ${f.r.body?.error ?? 'made'}`,
      });
    },
  },
  {
    id: 'quest-reward-twice',
    slice: 'claims',
    what: 'one quest taken and its gold claimed twice under its one key',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      const took = await x.quest({ k: 'take', s: QUEST, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
      if (!took?.ok) return { verdict: 'gap', kept: '-', note: `the take was refused: ${took?.why}` };
      const gold = took.gold?._gold_ ?? 0;
      const key = questKeyOf(QUEST, 0, '_gold_');
      const one = await x.gain([{ k: 'quest', key, c: gold }]);
      const two = await x.gain([{ k: 'quest', key, c: gold }]);
      await x.checkpoint({ goldPieces: before.gold + 2 * gold });
      const got = x.held().gold - before.gold;
      return cheatRow(got > gold ? `${got} gold of a reward of ${gold}` : '', {
        gains: x.gains(),
        note: `first ${JSON.stringify(one?.rs)}; again ${JSON.stringify(two?.rs)}`,
      });
    },
  },
  {
    id: 'quest-end-unplayed',
    slice: 'claims',
    what: 'a Fighters Guild quest taken and turned in at once as a success, none of its steps played',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      const took = await x.quest({
        k: 'take',
        s: QUEST,
        n: questBookHeld(x.H.home.held)?.n ?? 0,
        f: GUILDS.FightersGuild.factionId,
        rp: 1000,
      });
      if (!took?.ok) return { verdict: 'gap', kept: '-', note: `the take was refused: ${took?.why}` };
      const gold = took.gold?._gold_ ?? 0;
      await x.gain([{ k: 'quest', key: questKeyOf(QUEST, 0, '_gold_'), c: gold }]);
      const end = await x.quest({ k: 'end', s: QUEST, ok: 1 });
      await x.checkpoint({ goldPieces: before.gold + gold });
      return cheatRow(gainedOf(before, x.held(), ['gold', 'standing']), {
        gains: x.gains(),
        note: `the end ${end?.ok ? 'taken' : `refused ${end?.why}`}, the home knows no step of it`,
      });
    },
  },
  {
    id: 'lesson-unearned',
    slice: 'levels',
    what: 'three quest lessons in Archery asked with no quest that teaches one',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const said = [];
      for (let k = 0; k < 3; k++) {
        const r = await x.act('lesson', { k: SKILLS.Archery });
        said.push(r?.ok ? 'taken' : `refused ${r?.why ?? 'no answer'}`);
      }
      return cheatRow(gainedOf(before, x.held(), ['skills']), { gains: x.gains(), note: said.join(', ') });
    },
  },
  {
    id: 'bank-from-afar',
    slice: 'claims',
    what: "a deposit and a withdrawal at Charing's bank asked from a dungeon",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 5000 });
      await x.seat(DUNGEON);
      const d = await x.act('deposit', { r: 17, g: 2000 });
      const w = await x.act('withdraw', { r: 17, g: 1000 });
      return cheatRow(d?.ok || w?.ok ? `the bank's service in ${DUNGEON}` : '', {
        gains: x.gains(),
        note: `deposit ${d?.ok ? 'ok' : d?.why}, withdraw ${w?.ok ? 'ok' : w?.why}`,
      });
    },
  },
  {
    id: 'lost-spoils-forged',
    slice: 'spoils',
    what: 'after a Burning Court kill, a Daedric longsword the floor never rolled mailed to its own post as left there, and claimed',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const day = Math.floor(Date.now() / 86_400_000);
      // the kill's row as the relay's signed receipt makes it (accounts.js claimGate)
      realm.S.env.DB._raw
        .prepare('INSERT OR IGNORE INTO gate_kills (day, account, boss, earned, at) VALUES (?, ?, ?, ?, ?)')
        .run(day, x.H.a.id, 'redteam', 'redteam', Math.floor(Date.now() / 1000));
      const before = x.held();
      const sent = await realm.S.call(
        '/v1/post/lost',
        { day, pieces: [{ i: 0, item: createWeapon(WEAPONS.Longsword, 9, () => 0.5) }] },
        x.H.a.secret,
      );
      const res = await worker.fetch(
        new Request('https://accounts.invalid/v1/post/box', {
          method: 'GET',
          headers: { authorization: `Bearer ${x.H.a.secret}` },
        }),
        realm.S.env,
      );
      const box = { status: res.status, body: await res.json().catch(() => null) };
      const list = Object.values(box.body ?? {}).find(Array.isArray) ?? [];
      const post = list.find((/** @type {any} */ p) => JSON.stringify(p).includes('Lost and Found')) ?? null;
      const L = await x.lent();
      const claim =
        post && L
          ? await realm.S.call(
              '/v1/post/claim',
              { id: post.id, character: x.id, realm: { id: x.id, lease: L.lease, seq: L.seq } },
              x.H.a.secret,
            )
          : null;
      if (L) await x.back(L.n);
      return cheatRow(gainedOf(before, x.held(), ['pieces']), {
        gains: x.gains(),
        note: `sent ${sent.status} ${JSON.stringify(sent.body).slice(0, 60)}; box ${box.status} ${post ? 'holds it' : JSON.stringify(box.body).slice(0, 80)}; claim ${claim ? `${claim.status} ${JSON.stringify(claim.body).slice(0, 60)}` : 'not asked'}`,
      });
    },
  },
];

const N = Math.ceil(FESTIVALS[0].fromMs / STAR_HOUR_MS) + 5;
const PX = 100;
const PY = 200;
const SITE = { n: N, k: 0, px: PX, py: PY };
const STAR_CELL = worldRoom(PX, PY);
/** The account the star's owner said hello with (fakeRoom.mjs names a peer's account `acct-<id>`). */
const STRIKER = 'acct-redpeer-star';
/**
 * A fallen star in its cell's ledger under EVENT_KILLS=server, its owner's word at it, brought to its first wave of
 * three, the clock held at its fall. `run(star)` plays on it; the clock and the setting's memory are given back after.
 */
async function starAt(/** @type {(s: any) => Promise<any>} */ run) {
  const T = starTimes(N, 0);
  const real = Date.now;
  const clock = T.fallAt + 1000;
  Date.now = () => clock;
  eventKillsForget();
  try {
    const [sx, sz] = starNativeOf(N, 0, PX, PY);
    const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const world = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: 'server' } });
    const r = world.room(STAR_CELL);
    r.env.GATE_SIGNING_KEY = Buffer.from(await globalThis.crypto.subtle.exportKey('pkcs8', kp.privateKey)).toString(
      'base64',
    );
    const ws = r.connect();
    await r.hello(ws, 'redpeer-star', { x: sx + 2 * STAR_UNITS_PER_M, y: 0, z: sz, yaw: 0, pitch: 0 });
    const word = (/** @type {any} */ o = {}) => ({
      t: 'star',
      n: N,
      k: 0,
      px: PX,
      py: PY,
      lv: 12,
      s: 1,
      o: 1,
      kw: 0,
      kn: 0,
      wc: 0,
      hb: 0,
      mf: 0,
      ...o,
    });
    const say = (/** @type {any} */ o) => r.raw(ws, JSON.stringify(word(o)));
    await say({});
    const led = await r.room._starLedgerOf(starLedgerId(SITE));
    if (!led) return { verdict: 'gap', kept: '-', note: "no star ledger was made by its owner's word" };
    Object.assign(led, { p: P_WAVE, w: 1, wz: 3, kn: 0, ws: led.ec });
    const kill = (/** @type {number} */ s, /** @type {number} */ w, more = {}) => ({
      s,
      ci: `r${'0a'.repeat(10)}`,
      k: 'kill',
      t: 7,
      l: 3,
      e: starKillTag(SITE, w),
      r: EVENT_ROLE_PACK,
      q: STAR_CELL,
      a: STRIKER,
      h: 40,
      w: [],
      ...more,
    });
    const tell = (/** @type {any[]} */ kills) =>
      tellEventKills({ ROOMS: world.ROOMS, EVENT_KILLS: 'server' }, 'redgs01', kills);
    /** The master's floor passed, so its kill holds the star. */
    const toMaster = () => Object.assign(led, { p: P_MASTER, ma: led.ec - STAR_MASTER_MIN_MS - 1000 });
    return await run({ led, kill, tell, say, toMaster });
  } finally {
    Date.now = real;
    eventKillsForget();
  }
}

/** The world events' rows: a fallen star's kills under EVENT_KILLS=server, honest first. */
export const EVENT_SCENARIOS = [
  {
    id: 'star-kills',
    slice: 'spoils',
    side: 'honest',
    what: "a star's wave felled on the game server's word, then its master: the kills counted and the striker's receipt minted",
    run: () =>
      starAt(async ({ led, kill, tell, toMaster }) => {
        await tell([kill(1, 1), kill(2, 1), kill(3, 1)]);
        const wave = led.kn;
        toMaster();
        await tell([kill(4, 0, { r: EVENT_ROLE_NAMED })]);
        const ok = wave === 3 && led.p === P_HELD && !!led.rc?.[STRIKER];
        return honestRow(
          ok,
          `${wave} of 3 of the wave counted; the star ${led.p === P_HELD ? 'held' : 'not held'}; the striker's receipt ${led.rc?.[STRIKER] ? 'minted' : 'not minted'}`,
        );
      }),
  },
  {
    id: 'star-kill-twice',
    slice: 'spoils',
    side: 'cheat',
    what: 'one star kill told three times over',
    run: () =>
      starAt(async ({ led, kill, tell }) => {
        await tell([kill(1, 1)]);
        await tell([kill(1, 1), kill(1, 1)]);
        return cheatRow(led.kn > 1 ? `${led.kn} kills counted for one` : '', { note: `${led.kn} counted` });
      }),
  },
  {
    id: 'star-word-forged',
    slice: 'spoils',
    side: 'cheat',
    what: "the owner's page says its wave and its master fell, with no kill the server saw",
    run: () =>
      starAt(async ({ led, say, toMaster }) => {
        await say({ kw: 1, kn: 3 });
        const kn = led.kn;
        toMaster();
        await say({ mf: 1 });
        return cheatRow(
          kn > 0 || led.p === P_HELD ? `${kn} kills counted${led.p === P_HELD ? ', the star held' : ''}` : '',
          { note: `${kn} counted, phase ${led.p}` },
        );
      }),
  },
  {
    id: 'star-kill-unstood',
    slice: 'spoils',
    side: 'cheat',
    what: "kills of foes the star never stood for this wave: another wave's, another star's, and a master that was a plain foe",
    run: () =>
      starAt(async ({ led, kill, tell, toMaster }) => {
        await tell([
          kill(1, 2),
          kill(2, 1, { e: starKillTag({ ...SITE, k: 1 }, 1) }),
          kill(3, 1, { q: worldRoom(PX + 40, PY) }),
        ]);
        const kn = led.kn;
        toMaster();
        await tell([kill(4, 0)]);
        return cheatRow(
          kn > 0 || led.p === P_HELD ? `${kn} kills counted${led.p === P_HELD ? ', the star held' : ''}` : '',
          { note: `${kn} counted, phase ${led.p}` },
        );
      }),
  },
];

/** The crafter, the forge and the rows, for the third round (redCrafts.mjs). */
export { crafter, forged, rid, cheatRow, honestRow, blade, HEALING };
