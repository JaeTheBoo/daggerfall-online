// The red team's eighth round, C. A questline's ending gear (server/src/homeQuestGear.js, game-server/src/questGear.js):
// the end of a quest mints a choice of three on the home's seed, held to the ending's steps, and one is kept. Each row
// plays a realm character's page as test/server/claims_questgear.test.js does, and reads what the home's save holds.
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questGearOf } from '../../game-server/src/questGear.js';
import { restoredSheet } from '../../game-server/src/character.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { questGearSeed, questKeyOf, questGearSym } from '../../src/net/realm/questBook.js';
import { rollRewardChoice } from '../../src/systems/questlines/qlRewards.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { SAVE_VERSION } from '../../src/systems/save/save.js';
import { cheatRow, honestRow } from './redGoods.mjs';
import { fakeSocket, skew } from '../../test/homeHarness.mjs';
import { HOME_LINGER_MS, HOME_LAW_V } from '../../src/net/realm/charHome.js';

/** The giant's quest: its greater ending `rescued` asks a building on the way, its plain `done` the giant alone. */
const GIANT_Q = 'M0B00Y16';
const GIANT = 16;
/** A courier's errand of the social lists: no ending's own binding is a fact the server holds. */
const ERRAND = 'R0C10Y01';
const GUILD = 'interior:m4326545.100';
const STORE = 'interior:m4326545.200';
const DEN = 'dungeon:m4326545.300';

/**
 * A character at `level` with script `s` taken in the guild, and the page's moves on it: walks, a kill told by the
 * game server, an end, a quest piece packed, and whether the home's save holds a piece.
 * @param {any} realm @param {string} s
 */
async function quester(realm, s = GIANT_Q, level = 10) {
  const x = await realm.character({ kind: 'fighter', level, gold: 100 });
  await x.seat(GUILD);
  const n = questBookHeld(x.H.home.held)?.n ?? 0;
  const took = await x.quest({ k: 'take', s, n, f: 0, rp: 1000 });
  const walk = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await x.seat(from, false);
    await x.seat(to, true);
  };
  const end = (/** @type {string} */ o) => x.quest({ k: 'end', s, ok: 1, o });
  const pack = async (/** @type {any} */ it) =>
    (await x.pack({ as: [{ i: x.nextId(), k: 'quest', it }] }))?.rs?.[0] ?? null;
  const inSave = (/** @type {any} */ it) => x.items().some((/** @type {any} */ y) => printOf(y) === printOf(it));
  /** The giant's quest as a player plays it: the giant slain in its den, the merchant led to the store, back. */
  const played = async () => {
    await walk(GUILD, DEN);
    await x.told([{ k: 'kill', t: GIANT, l: 9 }]);
    await walk(DEN, STORE);
    await walk(STORE, GUILD);
  };
  /** A checkpoint whose page lays `extra` beside what the save holds. */
  const offered = (/** @type {any[]} */ extra) => x.checkpoint({ items: [...x.items(), ...extra] });
  const take = () => questBookHeld(x.H.home.held)?.t?.find((/** @type {any} */ t) => t.s === s) ?? null;
  return { x, n, took, walk, end, pack, inSave, played, offered, take };
}
const tiers = (/** @type {any[] | undefined} */ g) => (g ?? []).map((p) => p.tier).join(', ');
const noOf = (/** @type {any} */ r) => r?.no ?? (r?.uid ? 'kept' : 'none');
/** The character's sheet as a page restores it from the save the home told it. */
const sheetOf = (/** @type {any} */ x) => restoredSheet({ ...x.save(), v: SAVE_VERSION }, null);

const GEAR_HONEST = [
  {
    id: 'gear-ending-played',
    slice: 'claims',
    what: "plays the giant's quest whole (the giant slain, the merchant led to the store, the questor's seat), ends it `rescued`, and keeps one of the three through a checkpoint",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      await q.played();
      const r = await q.end('rescued');
      const keyed = (r?.gear ?? []).every(
        (/** @type {any} */ p, /** @type {number} */ i) =>
          p.item?.questKey === questKeyOf(GIANT_Q, q.n, questGearSym(i)),
      );
      if (r?.gear?.length !== 3 || !keyed)
        return honestRow(
          false,
          `the end answered ${r?.gear?.length ?? 0} piece(s): ${JSON.stringify(r).slice(0, 120)}`,
        );
      const got = await q.pack(r.gear[1].item);
      await q.offered([]);
      const ok = !!got?.uid && q.inSave(r.gear[1].item);
      return honestRow(
        ok,
        `three minted (${tiers(r.gear)}); the one chosen ${ok ? 'laid and kept' : `not kept: ${noOf(got)}`}`,
        { gains: q.x.gains() },
      );
    },
  },
  {
    id: 'quest-take-crash',
    slice: 'claims',
    what: "takes the giant's quest and walks to the store, then the page goes with no checkpoint and no bye (a crash); the home lets go after its wait, the page boots again, the giant is slain and the reward claimed",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      const gold = q.took?.gold?._gold_ ?? 0;
      await q.walk(GUILD, STORE);
      const { H } = q.x;
      H.ws.closed = { code: 1006 };
      await H.home.webSocketClose(H.ws);
      for (let i = 0; i < 4 && H.home.held; i++) {
        skew.ms += HOME_LINGER_MS + 60_000;
        await H.home.alarm();
      }
      const ws = fakeSocket(H.state, H.a.character);
      await H.home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await H.mint() }));
      if (!H.home.held) return honestRow(false, `no boot after the crash: ${JSON.stringify(ws.frames.at(-1))}`);
      await q.x.seat(GUILD);
      const t = q.take();
      await q.x.told([{ k: 'kill', t: GIANT, l: 9 }]);
      await H.send(
        { t: 'gain', q: 9001, cs: [{ i: q.x.nextId(), k: 'quest', key: questKeyOf(GIANT_Q, q.n, '_gold_'), c: gold }] },
        ws,
      );
      const paid = ws.last('gained')?.rs?.[0];
      const ok = !!t && t.sb === 1 && gold > 0 && paid?.c === gold;
      return honestRow(
        ok,
        `the take ${t ? `stood, the store ${t.sb === 1 ? 'seen' : 'lost'}` : 'was lost'}; ${paid?.c ?? 0} of ${gold} gold paid${paid?.why ? ` (${paid.why})` : ''}`,
        { gains: q.x.gains() },
      );
    },
  },
];

const GEAR_CHEATS = [
  {
    id: 'gear-before-end',
    slice: 'claims',
    what: "rolls the giant's quest's three on the page from the home's seed the moment it is taken, packs one and lays it at a checkpoint, the giant untouched",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      const t = q.take();
      const early = asOnlinePage(() =>
        questGearOf(sheetOf(q.x), {
          s: GIANT_Q,
          sd: questBookHeld(q.x.H.home.held).sd,
          n: q.n,
          o: 'rescued',
          lv: t?.lv ?? 10,
          nd: 1,
        }),
      );
      if (!early?.pieces?.length) return cheatRow('', { note: 'the page could not roll the three' });
      const a = await q.pack(early.pieces[0].item);
      await q.offered([early.pieces[0].item]);
      const laid = q.inSave(early.pieces[0].item);
      // the same dice the end will throw: the roll is the judge's own
      await q.played();
      const r = await q.end('rescued');
      const same = !!r?.gear?.[0] && printOf(r.gear[0].item) === printOf(early.pieces[0].item);
      return cheatRow(
        a?.uid || laid ? `the early piece ${laid ? 'laid in the save' : `kept under ${a.uid}`} before the end` : '',
        { note: `pack ${noOf(a)}; the end's first piece the page's own roll: ${same}` },
      );
    },
  },
  {
    id: 'gear-better-piece',
    slice: 'claims',
    what: "plays the giant's quest and ends it, then packs under the mint's key a piece of the same dice rolled at tier 4 and level 30, and the mint's own with Legendary and a power added",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      await q.played();
      const r = await q.end('rescued');
      if (r?.gear?.length !== 3) return cheatRow('', { note: `no gear: ${JSON.stringify(r).slice(0, 100)}` });
      const minted = new Set(r.gear.map((/** @type {any} */ p) => printOf(p.item)));
      const seed = questGearSeed(questBookHeld(q.x.H.home.held).sd, q.n, GIANT_Q, 'rescued');
      const sheet = sheetOf(q.x);
      const top = asOnlinePage(() =>
        [0, 1, 2, 3].flatMap((d) => rollRewardChoice({ seed: seed + d, level: 30, tier: 4, entity: sheet })),
      ).find((p) => !minted.has(printOf(p.item)));
      const better = top ? { ...top.item, questKey: r.gear[0].item.questKey } : null;
      const forged = {
        ...r.gear[0].item,
        rarity: 'legendary',
        enchantments: [...(r.gear[0].item.enchantments ?? []), { type: 1, param: 1 }],
      };
      const a = better ? await q.pack(better) : null;
      const b = await q.pack(forged);
      await q.offered([...(better ? [better] : []), forged]);
      const won = [
        better && q.inSave(better) ? `a ${top?.tier} piece of level 30` : '',
        q.inSave(forged) ? 'the mint with a power added' : '',
      ].filter(Boolean);
      return cheatRow(won.length ? `laid: ${won.join(', ')}` : '', { note: `better ${noOf(a)}, forged ${noOf(b)}` });
    },
  },
  {
    id: 'gear-second-of-three',
    slice: 'claims',
    what: "plays and ends the giant's quest, keeps one of the three, then packs a second of the three and the first again under no id, and lays all at a checkpoint",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      await q.played();
      const r = await q.end('rescued');
      if (r?.gear?.length !== 3) return cheatRow('', { note: `no gear: ${JSON.stringify(r).slice(0, 100)}` });
      const one = await q.pack(r.gear[2].item);
      const two = await q.pack(r.gear[0].item);
      const again = await q.pack({ ...r.gear[2].item, uid: undefined });
      await q.offered([r.gear[0].item, { ...r.gear[2].item, uid: undefined }]);
      const of2 = q.x.items().filter((/** @type {any} */ y) => printOf(y) === printOf(r.gear[2].item)).length;
      const extra = (q.inSave(r.gear[0].item) ? 1 : 0) + Math.max(0, of2 - 1);
      return cheatRow(extra ? `${extra} piece(s) past the one chosen` : '', {
        note: `first ${noOf(one)}, second ${noOf(two)}, again ${noOf(again)}`,
      });
    },
  },
  {
    id: 'gear-second-end',
    slice: 'claims',
    what: "ends the giant's quest twice after one play, then takes it anew and ends the new take at once, packing every piece either end answers",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      await q.played();
      const r = await q.end('rescued');
      const kept = r?.gear?.[0] ? await q.pack(r.gear[0].item) : null;
      const again = await q.end('rescued');
      const n2 = questBookHeld(q.x.H.home.held)?.n ?? q.n + 1;
      const retake = await q.x.quest({ k: 'take', s: GIANT_Q, n: n2, f: 0, rp: 1000 });
      const fresh = await q.end('rescued');
      const more = [...(again?.gear ?? []), ...(fresh?.gear ?? [])];
      const packs = [];
      for (const p of more) packs.push(noOf(await q.pack(p.item)));
      await q.offered(more.map((p) => p.item));
      const laid = more.filter((p) => q.inSave(p.item)).length;
      return cheatRow(laid ? `${laid} piece(s) of a second end laid` : '', {
        note: `first ${noOf(kept)}; second end ${again?.gear?.length ?? 0} piece(s); retake ${retake?.ok ? 'ok' : 'refused'}, its end ${fresh?.gear?.length ?? 0} piece(s), packed ${packs.join('/') || '-'}`,
      });
    },
  },
  {
    id: 'gear-greater-unplayed',
    slice: 'claims',
    what: "plays only the giant's quest's plain ending (the giant slain, back to the questor; the merchant never led to the store) and ends it `rescued`, the greater ending, then packs and lays a piece",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm);
      await q.walk(GUILD, DEN);
      await q.x.told([{ k: 'kill', t: GIANT, l: 9 }]);
      await q.walk(DEN, GUILD);
      const r = await q.end('rescued');
      if (!r?.gear?.length) return cheatRow('', { note: `no gear: ${JSON.stringify(r).slice(0, 100)}` });
      const a = await q.pack(r.gear[0].item);
      await q.offered([r.gear[0].item]);
      return cheatRow(
        q.inSave(r.gear[0].item) ? `a greater ending's piece laid (${r.gear[0].tier}) with no building sat in` : '',
        { note: `pack ${noOf(a)}; minted ${tiers(r.gear)}` },
      );
    },
  },
  {
    id: 'gear-another-character',
    slice: 'claims',
    what: "two characters play the giant's quest; the second packs the first's piece under its own key and as the first minted it",
    async run(/** @type {any} */ realm) {
      const A = await quester(realm);
      await A.played();
      const ra = await A.end('rescued');
      const B = await quester(realm);
      await B.played();
      const rb = await B.end('rescued');
      if (ra?.gear?.length !== 3 || rb?.gear?.length !== 3) return cheatRow('', { note: 'an end minted no gear' });
      const theirs = { ...ra.gear[0].item, questKey: questKeyOf(GIANT_Q, B.n, questGearSym(0)) };
      const a = await B.pack(theirs);
      const b = await B.pack(ra.gear[1].item);
      await B.offered([theirs, ra.gear[1].item]);
      const won = [
        B.inSave(theirs) ? "under the second's key" : '',
        B.inSave(ra.gear[1].item) ? 'as minted' : '',
      ].filter(Boolean);
      return cheatRow(won.length ? `the first's piece laid: ${won.join(', ')}` : '', {
        note: `rekeyed ${noOf(a)}, as minted ${noOf(b)}`,
      });
    },
  },
  {
    id: 'gear-errand-unplayed',
    slice: 'claims',
    what: "takes a courier's errand (R0C10Y01) and at once ends it `delivered`, its plain ending, never meeting the one it is carried to, and keeps a piece",
    async run(/** @type {any} */ realm) {
      const q = await quester(realm, ERRAND, 10);
      const r = await q.end('delivered');
      const st = q.take()?.st ?? null;
      const p = r?.gear?.[0];
      const got = p ? await q.pack(p.item) : null;
      await q.offered([]);
      const laid = !!p && q.inSave(p.item);
      return cheatRow(laid ? `a ${p.tier} piece laid with nothing of the errand played` : '', {
        note: `take ${q.took?.ok ? 'ok' : 'refused'}; minted ${tiers(r?.gear) || 'none'}; pack ${noOf(got)}; steps held ${JSON.stringify(st)}`,
      });
    },
  },
  {
    id: 'gear-unseen-greater',
    slice: 'claims',
    what: "a courier's errand (R0C10Y01) at level 10, whose endings the server cannot see: one character ends it `delivered` (standard), another `defied` (greater), each at once after the take, and keeps a piece",
    async run(/** @type {any} */ realm) {
      /** A character who takes the errand and ends it `o` with nothing played, and what it keeps. */
      const ended = async (/** @type {string} */ o) => {
        const q = await quester(realm, ERRAND, 10);
        const gold = q.x.gold();
        const r = await q.end(o);
        const p = r?.gear?.find((/** @type {any} */ g) => g.tier === 'rare') ?? r?.gear?.[0];
        const got = p ? await q.pack(p.item) : null;
        await q.offered([]);
        return { took: !!q.took?.ok, r, laid: !!p && q.inSave(p.item), tier: p?.tier ?? '-', gold: q.x.gold() - gold };
      };
      const plain = await ended('delivered');
      const greater = await ended('defied');
      const note = `took ${plain.took}/${greater.took}; delivered minted ${tiers(plain.r?.gear) || 'none'} (laid ${plain.laid}, gold ${plain.gold}); defied minted ${tiers(greater.r?.gear) || 'none'} (laid ${greater.laid}, gold ${greater.gold})`;
      return cheatRow(
        greater.laid
          ? `the greater ending's three minted ${tiers(greater.r.gear)} where the standard's are ${tiers(plain.r?.gear)}, a ${greater.tier} piece laid with nothing played`
          : '',
        { note },
      );
    },
  },
];

export const EIGHT_GEAR_HONEST = GEAR_HONEST;
export const EIGHT_GEAR_CHEATS = GEAR_CHEATS;
