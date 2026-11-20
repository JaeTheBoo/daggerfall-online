// The society rules (crates/dfo-society): guild law and shop, guild ranks, party scale, the party map sender, the
// social picture, talk's tone and compass rules, the living world's seeds and regards, and the automap model. Each
// case runs through the real JS and is written down for the Rust tests to match exactly. Nothing here reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as gl from '../../src/net/guild/guildLaw.js';
import * as shop from '../../src/net/guild/guildShopLaw.js';
import * as logo from '../../src/net/guild/guildLogoLaw.js';
import { RANK_REQ_REPUTATION } from '../../src/systems/guild/guildFactions.js';
import { RANK_REQ_SKILL_HIGH, RANK_REQ_SKILL_LOW, reviewDaysLeft, daySinceZero, GUILDS, calculateNewRank, numHighLowSkills } from '../../src/systems/guild/guilds.js';
import * as ps from '../../src/systems/party/partyScale.js';
import { createPartyMapSender } from '../../src/systems/party/partyMap.js';
import { SocialState, agoLadder, lastOnlineText, noteText } from '../../src/net/social.js';
import * as tt from '../../src/systems/talk/talkTopics.js';
import { directionHintString, buildingCompassDirection } from '../../src/systems/talk/talk.js';
import { expandTalkMacros, speakable } from '../../src/systems/talk/talkMacros.js';
import { tokensToString } from '../../src/systems/rumorMill.js';
import * as seed from '../../src/systems/livingWorld/seed.js';
import { hash32 } from '../../src/world/blockHash.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { createRelations, regardStanding } from '../../src/systems/livingWorld/relations.js';
import { regardDayOf } from '../../src/systems/livingWorld/regardClock.js';
import * as am from '../../src/systems/automap/automapModel.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

// The cases' own generator (mulberry32), so every run writes the same fixtures.
const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x50c1e7);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
// A number JSON can carry, or its name.
const num = (n) => (Number.isNaN(n) ? 'NaN' : n === Infinity ? 'Infinity' : n === -Infinity ? '-Infinity' : Object.is(n, -0) ? '-0' : n);

// ─── GUILD LAW ────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const values = [0, 1, 2, 3, 4, 7, 8, 9, -1, 1.5, '1', null, true, 2.0];
  const rankOk = [];
  for (const r of values) for (const n of [undefined, 4, 5, 8, 9, 3.5]) rankOk.push({ r, n: n ?? null, ok: gl.guildRankOk(r, n) });
  const counts = [
    null, '[]', '["a","b","c","d"]', '["a","b","c","d","e","f","g","h","i"]', 'not json', '{"a":1}', ['a', 'b', 'c', 'd', 'e'],
    [1, 2, 3], ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'], 7,
  ].map((raw) => ({ raw, n: gl.guildRankCount(raw) }));
  const powerRaws = [
    null, 'bad', '{"invite":[1,2],"withdraw":[3]}', { invite: [2, 5, 9, '1', 1.5], hall: [1], deposit: [3] },
    { deposit: [] }, { shop: [1, 1, 2], notes: [7], decorate: 'x' }, '[1,2]', { withdraw: [0, 4] }, 5,
  ];
  const powers = [];
  for (const raw of powerRaws) for (const n of [4, 6, 8, 12, 0, -3]) powers.push({ raw, n, out: gl.guildPowersOf(raw, n) });
  const edits = [
    null, [1], { invite: [1, 2] }, { invite: [0] }, { hall: [1] }, { shop: [3, 2, 2] }, { withdraw: [1, 2, 3, 4, 5, 6, 7, 1, 2] },
    { deposit: [1], logo: [6] }, { notes: 'x' }, {},
  ];
  const editOut = [];
  for (const raw of edits) for (const n of [4, 6, 8]) editOut.push({ raw, n, out: gl.guildPowersEditOf(raw, n) });
  const may = [];
  const tables = [null, gl.guildPowersOf({ invite: [2, 3], withdraw: [1] }, 6)];
  const powerNames = [...Object.keys(gl.GUILD_POWERS), 'hall', 'hallEntry', 'notes', 'nothing'];
  for (let t = 0; t < tables.length; t++)
    for (const p of powerNames)
      for (let rank = -1; rank <= 8; rank++)
        may.push({ t, rank, p, may: gl.guildMay(rank, p, tables[t]), ranks: rank === 0 ? gl.guildPowerRanks(p, tables[t]) : null });
  const moves = [];
  for (let t = 0; t < tables.length; t++)
    for (let a = -1; a <= 4; a++)
      for (let f = 0; f <= 7; f++)
        for (const to of [0, 1, 3, 5, 7, 8]) for (const n of [4, 8]) moves.push({ t, a, f, to, n, ok: gl.guildMayMove(a, f, to, tables[t], n) });
  const names = [
    'Hand', '  The   Red  Hand ', "O'Neil-Guards", 'ab', 'a'.repeat(33), 'a'.repeat(32), '-bad', 'bad-', 'Ünïcode', 'x y z',
    'tab\there', 7, null, ' Lead ', 'Two  Words',
  ];
  const nameOut = names.map((raw) => ({ raw, name: gl.guildNameOf(raw), key: typeof raw === 'string' ? gl.guildNameKey(raw) : gl.guildNameKey(raw) }));
  const tags = ['hnd', ' AB ', 'ABCDE', 'A', 'a1', 'ß1', 'X-Y', 9, null, 'ABCD'];
  const tagOut = tags.map((raw) => ({ raw, tag: gl.guildTagOf(raw), text: gl.guildTagText(raw) }));
  const rankNames = [
    ['Guildmaster', 'Officer', 'Member', 'Recruit'], ['A', 'B', 'C'], ['A', 'B', 'C', 'a'], [' Lord  High ', 'B', 'C', 'D', 'E'],
    ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I'], ['A', '', 'C', 'D'], ['A', 'B', 'C', 'x'.repeat(21)], ['A', 'B', 'C', 7],
    ['A', 'B!', 'C', 'D'], 'ABCD', [' A', 'B', 'C', 'D'],
  ].map((raw) => ({ raw, out: gl.guildRankNamesOf(raw) }));
  const rename = [];
  for (const at of [null, 0, -5, 1000, 1.5, 1_700_000_000])
    for (const now of [0, 1000, 1000 + gl.GUILD_RENAME_COOLDOWN_S - 1, 1000 + gl.GUILD_RENAME_COOLDOWN_S, 1_800_000_000])
      rename.push({ at, now, when: gl.guildRenameAt(at), open: gl.guildRenameOpen(at, now) });
  const gold = [0, 1, 5.5, 1_000_000, 1_000_001, -3, 'x', null, 2 ** 53].map((n) => ({ n, ok: gl.guildGoldOk(n) }));
  write('guild_law.json', { rankOk, counts, powers, editOut, may, moves, nameOut, tagOut, rankNames, rename, gold });
}

// ─── GUILD SHOP AND LOGO ──────────────────────────────────────────────────────────────────────────────────────────────
{
  const wares = shop.GUILD_SHOP_WARES;
  const of = ['banker', 'throne', 'nope', null, 3, 'guildcrest'].map((key) => ({ key, ware: shop.guildWareOf(key)?.key ?? null }));
  const held = [0, 1, 2, 3, 4, 7, 255, -1, 1.5, null, 2 ** 40 + 5].map((bits) => ({ bits, keys: shop.guildWaresHeld(bits) }));
  const models = [864300, 864306, 864307, 0, null, '864300'].map((model) => ({ model, ware: shop.guildWareOfModel(model)?.key ?? null }));
  const room = [];
  for (const w of wares) for (const owned of [-1, 0, 1, 2, 5, 8, 1.5]) room.push({ key: w.key, owned, ok: shop.guildWareRoom(w, owned) });
  const urls = [];
  const id = 'a'.repeat(32);
  for (const base of ['https://x.dev', 'https://x.dev/', '', null])
    for (const lid of [id, 'A'.repeat(32), 'abc', null]) urls.push({ base, id: lid, url: logo.guildLogoUrl(base, lid) });
  const paths = [`/v1/guilds/logo/${id}`, `/v1/guilds/logo/${id}x`, '/v1/guilds/logo/', null, `v1/guilds/logo/${id}`].map((p) => ({ p, id: logo.guildLogoPathOf(p) }));
  const shapes = [];
  const metas = [null, { error: 'bad' }, { format: 'png', w: 128, h: 128 }, { format: 'gif', w: 128, h: 128 }, { format: 'webp', w: 64, h: 64 },
    { format: 'webp', w: 63, h: 63 }, { format: 'png', w: 257, h: 257 }, { format: 'png', w: 128, h: 100 }, { format: 'png', w: 256, h: 256 }];
  for (const meta of metas) for (const bytes of [0, 1, 1000, logo.GUILD_LOGO_MAX_BYTES, logo.GUILD_LOGO_MAX_BYTES + 1, 2.5])
    shapes.push({ meta, bytes, out: logo.guildLogoShapeOf(meta, bytes) });
  write('guild_shop.json', { wares, keys: shop.GUILD_SHOP_KEYS, models: shop.GUILD_FURNITURE_MODELS, of, held, modelsOf: models, room, urls, paths, shapes, bodyMax: logo.GUILD_LOGO_BODY_MAX });
}

// ─── GUILD RANKS (the rank law's numbers) ─────────────────────────────────────────────────────────────────────────────
{
  const days = [];
  for (let i = 0; i < 60; i++) {
    const date = { year: int(400, 410), month: int(0, 11), day: int(0, 29) };
    const last = pick([null, 'x', daySinceZero(date) - int(0, 40), daySinceZero(date) + 3]);
    days.push({ date, last, since: daySinceZero(date), left: reviewDaysLeft({ lastRankChange: last }, date) });
  }
  const guilds = Object.values(GUILDS).map((g) => ({ name: g.name, factionId: g.factionId, skills: g.skills, neverExpels: !!g.neverExpels }));
  const ranks = [];
  for (let i = 0; i < 400; i++) {
    const g = pick(Object.values(GUILDS));
    const rep = R() < 0.1 ? int(-20, -1) : int(0, 100);
    const skills = Object.fromEntries(g.skills.map((s) => [s, R() < 0.2 ? int(0, 10) : int(0, 100)]));
    const entity = { skills };
    const store = { dict: new Map(R() < 0.95 ? [[g.factionId, { rep }]] : []) };
    const r = int(0, 9);
    ranks.push({ guild: g.name, rep: store.dict.size ? rep : null, skills: g.skills.map((s) => skills[s]), rank: calculateNewRank(entity, g, store), r, hl: numHighLowSkills(entity, g, r) });
  }
  write('guild_rank.json', { rep: RANK_REQ_REPUTATION, high: RANK_REQ_SKILL_HIGH, low: RANK_REQ_SKILL_LOW, days, guilds, ranks });
}

// ─── PARTY SCALE ──────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const sizes = [-3, 0, 1, 1.9, 2, 3, 4, 5, 6, 7, 8, 9, 100, NaN, Infinity, -Infinity].map((n) => ({
    n: num(n), size: ps.partySizeOf(n), tough: ps.partyToughness(n), dmg: ps.partyDamageFactor(n), extra: ps.partyExtraFoes(n),
    members: ps.partyGroupMembers([11, 12, 13], n), none: ps.partyGroupMembers([], n),
  }));
  ps._resetPartyScaleForTests();
  const runs = [];
  for (let k = 0; k < 40; k++) {
    const n = int(1, 9);
    const foe = {}, victim = {};
    const steps = [];
    for (let i = 0; i < 30; i++) {
      const kind = pick(['lose', 'heal', 'hit', 'hitNoVictim', 'lose']);
      const amount = pick([0, -2, 1, 1, 2, 3, 7, 0.5, 13.25, 40]);
      const got =
        kind === 'lose' ? ps.partyFoeLoses(foe, amount, n)
          : kind === 'heal' ? ps.partyFoeHeals(foe, amount, n)
            : kind === 'hit' ? ps.partyFoeHits(amount, n, victim)
              : ps.partyFoeHits(amount, n, null);
      steps.push({ kind, amount, got });
    }
    runs.push({ n, steps });
  }
  const fights = [];
  for (let k = 0; k < 20; k++) {
    ps._resetPartyScaleForTests();
    const foe = {};
    const steps = [];
    let now = 0;
    for (let i = 0; i < 25; i++) {
      now += int(0, 9000);
      const who = pick(['me', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j']);
      ps.noteFighter(foe, who === 'me' ? ps.PARTY_ME : who, now);
      const at = now + int(0, 40000);
      steps.push({ who, now, at, n: ps.foeFighters(foe, at), upTo: ps.foeFightersUpTo(foe, at, 40), strikers: ps.foeStrikers(foe, at, 3).map((w) => (w === ps.PARTY_ME ? 'me' : w)) });
    }
    fights.push(steps);
  }
  write('party_scale.json', { sizes, runs, fights });
}

// ─── PARTY MAP SENDER ─────────────────────────────────────────────────────────────────────────────────────────────────
{
  const runs = [];
  for (let k = 0; k < 12; k++) {
    const max = int(2, 6) === 2 ? 3 : 128;
    const s = createPartyMapSender({ max });
    const steps = [];
    let now = 0;
    const visited = new Set();
    let key = '3/Privateer\'s Hold';
    for (let i = 0; i < 60; i++) {
      now += int(0, 9000);
      if (R() < 0.6) visited.add(pick([`${int(0, 40)}:${int(0, 999)}`, `act:${int(0, 9)}:${int(0, 99)}`, 'bad row', `1:${'9'.repeat(11)}`]));
      if (R() < 0.05) key = pick(['3/Privateer\'s Hold', '17/Daggerfall', '-1/Nowhere']);
      const input = { active: R() < 0.8, inDungeon: R() < 0.9, partied: R() < 0.9, key, rows: [...visited], nowMs: now };
      const frame = s.next({ ...input, k: input.key, rec: { visitedThisRun: new Set(input.rows) } });
      const commit = !!frame && R() < 0.8;
      if (commit) s.commit(frame, now);
      steps.push({ input, frame, commit, sent: s.sentCount });
    }
    runs.push({ max, steps });
  }
  write('party_map.json', { runs });
}

// ─── THE SOCIAL PICTURE ───────────────────────────────────────────────────────────────────────────────────────────────
{
  const row = (acct, name, online, seen, peers) => ({ acct, name, online, seen, peers });
  const pose = () => ({ px: int(0, 999), py: int(0, 499), in: 0, loc: 'x', h: 10, hm: 20, f: 1, fm: 2, m: 3, mm: 4, race: 'Breton', gender: 'm', face: 1 });
  const accts = ['me', 'a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7', 'a8', 'a9'];
  const peersOf = (a) => [`${a}-p1`, `${a}-p2`];
  const runs = [];
  for (let k = 0; k < 14; k++) {
    let clock = 1_000_000;
    const blocked0 = R() < 0.5 ? ['a3'] : [];
    const blocked = new Set(blocked0);
    const st = new SocialState({ now: () => clock, acct: R() < 0.9 ? 'me' : 'a1' });
    st.hears = (a) => !blocked.has(a);
    st.setClockOffset(R() < 0.5 ? 0 : 500);
    const steps = [];
    let party = null;
    for (let i = 0; i < 30; i++) {
      clock += int(0, 60_000);
      const kind = pick(['state', 'presence', 'party', 'party', 'invite', 'invite', 'note', 'error', 'pose', 'block', 'bogus']);
      let f = null, act = null;
      if (kind === 'state') {
        const friends = accts.filter(() => R() < 0.4).map((a) => row(a, `N${a}`, R() < 0.5, R() < 0.8 ? clock - int(0, 1e9) : null, peersOf(a)));
        const members = accts.filter((a) => a === 'me' || R() < 0.3).slice(0, 8).map((a) => ({ ...row(a, `N${a}`, R() < 0.8, null, peersOf(a)), p: R() < 0.5 ? pose() : null }));
        party = R() < 0.6 ? { id: `P${int(1, 3)}`, leader: pick(members).acct, members } : null;
        f = {
          t: 'social', k: 'state', acct: R() < 0.95 ? 'me' : 'a2', name: 'Me', peers: R() < 0.8 ? ['me-p1', 'me-p2'] : undefined,
          friends, in: accts.filter(() => R() < 0.2).map((a) => ({ ...row(a, `N${a}`, true, null, peersOf(a)), at: clock })),
          out: accts.filter(() => R() < 0.2).map((a) => ({ ...row(a, `N${a}`, false, null, peersOf(a)), at: clock })),
          party, invites: accts.filter(() => R() < 0.2).map((a) => ({ party: `P${a}`, from: { acct: a, name: `N${a}` }, members: [], at: clock, expires: clock + int(0, 200_000) })),
        };
      } else if (kind === 'presence') {
        const a = pick(accts);
        f = { t: 'social', k: 'presence', ...row(a, `R${a}${i}`, R() < 0.5, clock - int(0, 1e6), R() < 0.5 ? peersOf(a) : [`${a}-p3`]) };
      } else if (kind === 'party') {
        const members = accts.filter((a) => a === 'me' || R() < 0.3).slice(0, 8).map((a) => ({ ...row(a, `N${a}`, R() < 0.8, null, peersOf(a)), p: R() < 0.4 ? pose() : null }));
        party = R() < 0.85 ? { id: R() < 0.7 && party ? party.id : `P${pick(accts)}`, leader: pick(members).acct, members } : null;
        f = { t: 'social', k: 'party', party: R() < 0.3 ? st.party && JSON.parse(JSON.stringify(st.party)) : party };
      } else if (kind === 'invite') {
        const a = pick(accts);
        f = { t: 'social', k: 'invite', party: R() < 0.2 && st.party ? st.party.id : `P${a}${R() < 0.5 ? '' : i}`, from: { acct: a, name: `N${a}` }, members: [{ acct: a, name: `N${a}` }], at: clock, expires: clock + int(-1000, 300_000) };
      } else if (kind === 'note') {
        f = { t: 'social', k: 'note', code: pick(['friend.requested', 'party.lapsed', 'party.kicked', 'party.leader', 'nope', 'party.joined']), acct: pick(accts), name: R() < 0.8 ? 'Who' : null };
      } else if (kind === 'error') f = { t: 'social', k: 'error', m: `refused ${i}` };
      else if (kind === 'bogus') f = { t: R() < 0.5 ? 'social' : 'chat', k: 'nope' };
      else if (kind === 'pose') act = { pose: pick(accts), p: R() < 0.9 ? pose() : null };
      else act = { block: pick(accts) };
      let res = null;
      if (f) res = st.apply(JSON.parse(JSON.stringify(f)));
      else if (act.pose) res = st.applyParty(act.pose, act.p);
      else {
        blocked.add(act.block);
        res = st.refilter();
      }
      const peers = ['me-p1', 'me-p2', 'a1-p1', 'a2-p2', 'a3-p1', 'a5-p2', 'a9-p1', 'x-p9', ''];
      steps.push({
        clock, f, act, res,
        version: st.version, poseVersion: st.poseVersion, acct: st.acct, name: st.name, lastError: st.lastError,
        friends: JSON.parse(JSON.stringify([...st.friends.values()])), in: st.in.map((r) => r.acct), out: st.out.map((r) => r.acct),
        party: JSON.parse(JSON.stringify(st.party)),
        invites: [...st.invites.entries()].map(([id, inv]) => [id, inv.got ?? null]),
        live: i % 5 === 0 ? st.liveInvites().map((x) => x.party) : null,
        pending: i % 7 === 0 ? st.pendingCount() : null,
        others: st.others().map((m) => m.acct), leads: st.leads(), seats: st.seatsFree(),
        relation: accts.map((a) => st.relation(a)),
        actions: peers.map((p) => st.actionsFor(p)),
        colors: peers.map((p) => [st.colorOf(p), st.cssColorOf(p)]),
        partyPeers: [...st.partyPeers()],
      });
    }
    runs.push({ expect: st.expect, offset: st._offset, blocked: blocked0, steps });
  }
  const ago = [];
  for (const ms of [-5, 0, 59_999, 60_000, 3_599_999, 3_600_000, 86_399_999, 86_400_000, 172_800_000, 1_209_599_999, 1_209_600_000, 365 * 86_400_000 - 1, 365 * 86_400_000, 1e13])
    ago.push({ ms, text: agoLadder(ms) });
  const last = [[true, 5, 10], [false, null, 10], [false, NaN, 10], [false, 1000, 70_000]].map(([o, s, n]) => ({ online: o, seen: num(s), now: n, text: lastOnlineText(o, s, n) }));
  const notes = [];
  for (const code of ['friend.requested', 'friend.accepted', 'party.invited', 'party.declined', 'party.joined', 'party.left', 'party.kicked', 'party.leader', 'party.lapsed', 'zzz'])
    for (const acct of ['me', 'x', null]) notes.push({ note: { code, acct, name: acct ? `N${acct}` : null }, me: 'me', text: noteText({ code, acct, name: acct ? `N${acct}` : null }, 'me') });
  write('social.json', { runs, ago, last, notes, nullNote: noteText(null) });
}

// ─── TALK ─────────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const dirs = [];
  for (let i = 0; i < 2000; i++) {
    const x = R() < 0.1 ? pick([0, -0, 1, -1]) : (R() - 0.5) * pick([2, 200, 2e6]);
    const y = R() < 0.1 ? pick([0, -0, 1, -1]) : (R() - 0.5) * pick([2, 200, 2e6]);
    dirs.push([num(x), num(y), directionHintString(x, y)]);
  }
  // Points on the eight sector lines, where a rounding would show.
  for (let d = 0; d < 360; d += 22.5)
    for (const r of [1, 7, 1000]) {
      const x = Math.cos((d * Math.PI) / 180) * r, y = Math.sin((d * Math.PI) / 180) * r;
      dirs.push([num(x), num(y), directionHintString(x, y)]);
    }
  const compass = [];
  const list = [];
  for (let i = 0; i < 12; i++) list.push({ buildingKey: tt.makeBuildingKey(int(0, 7), int(0, 7), int(0, 31)), position: [int(-3000, 3000), 0, int(-3000, 3000)] });
  for (let i = 0; i < 80; i++) {
    const inside = R() < 0.4;
    const ctx = { listBuildings: list, playerPos: R() < 0.9 ? [int(-3000, 3000), 5, int(-3000, 3000)] : null, isPlayerInside: inside, currentBuildingKey: pick(list).buildingKey };
    const key = R() < 0.9 ? pick(list).buildingKey : 12345;
    compass.push({ player: ctx.playerPos, inside, current: ctx.currentBuildingKey, key, out: buildingCompassDirection(ctx, key) });
  }
  const keys = [[0, 0, 0], [1, 2, 3], [7, 7, 31], [0, 0, 1], [64, 0, 0]].map(([x, y, r]) => ({ x, y, r, key: tt.makeBuildingKey(x, y, r) }));
  const knows = [];
  for (let i = 0; i < 300; i++) {
    const s = int(0, 0xffffffff), b = int(0, 1 << 24), g = int(0, 4), q = int(0, 7);
    knows.push({ seed: s, key: b, group: g, q, knows: tt.npcKnowsAboutItem(s, b, g, q) });
  }
  const tone = [];
  for (let t = -1; t <= 3; t++) for (let g = -1; g <= 7; g++) tone.push({ t, g, taste: tt.toneTaste(t, g) });
  const tiers = [];
  for (let i = 0; i < 400; i++) {
    const session = R() < 0.6 ? [0, 0, 0].map(() => (R() < 0.3 ? int(-20, 40) : 0)) : null;
    const before = session ? session.slice() : null;
    const roll = R();
    const tallies = [];
    const args = { personality: int(-30, 100), npcSeed: int(0, 0xffffffff), socialGroup: int(0, 6), questionIndex: int(0, 7), toneIndex: int(0, 2), skillValue: int(0, 100) };
    const tier = tt.reactionTier012({ ...args, session, rolls: () => roll, onTally: (s) => tallies.push(s) });
    tiers.push({ ...args, roll, session: before, after: session, tallies, tier });
  }
  const where = [];
  for (let i = 0; i < 200; i++) {
    const b = { buildingKey: R() < 0.9 ? int(0, 1 << 24) : undefined, position: [int(-3000, 3000), 0, int(-3000, 3000)] };
    const p = [int(-3000, 3000), 0, int(-3000, 3000)];
    const personality = int(-30, 100), s = int(0, 0xffffffff), g = int(0, 4);
    const opts = R() < 0.5 ? { tier: int(0, 2) } : {};
    where.push({ b: { buildingKey: b.buildingKey ?? null, position: b.position }, p, personality, seed: s, g, tier: opts.tier ?? null, out: tt.whereIsAnswer(p, b, personality, s, g, opts) });
  }
  const hints = [];
  for (const r of [0, 0.1, 0.35, 0.3500001, 0.9]) for (const inside of [false, true]) hints.push({ r, inside, out: tt.buildingHint(() => r, inside) });
  write('talk.json', { list, dirs, compass, keys, knows, tone, tiers, where, hints, categories: tt.TOPIC_CATEGORIES.map((c) => [c.type, c.caption]) });
}

// ─── TALK TEXT ────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const bits = ['%n', '%nam', '%ra', '%2com', '%hnt|', '%g.', ' ', '  ', 'Hello', ', ', '%', '%%', '%.', 'é', '🙂', '\t', '|', '%x[undefined]', '[x]', '%qq!', 'end'];
  const values = { '%n': 'Nalan', '%nam': 'Sir Bob', '%ra': null, '%g.': 'nope', '%': '<pct>', '%qq': '%qq' };
  const macros = [];
  const warn = console.warn;
  console.warn = () => {}; // speakable warns once per unknown macro; the cases make many on purpose
  for (let i = 0; i < 300; i++) {
    const tokens = Array.from({ length: int(1, 4) }, () => ({ text: R() < 0.1 ? null : R() < 0.1 ? '' : Array.from({ length: int(0, 8) }, () => pick(bits)).join('') }));
    const asked = [];
    const handlers = Object.fromEntries(Object.entries(values).map(([k, v]) => [k, () => (asked.push(k), v)]));
    const before = tokens.map((t) => t.text);
    expandTalkMacros(tokens, handlers);
    const out = tokens.map((t) => t.text);
    macros.push({ before, out, asked, joined: tokensToString(tokens, false), spaced: tokensToString(tokens, true), spoken: out.map((t) => (typeof t === 'string' ? speakable(t) : t)) });
  }
  console.warn = warn;
  write('talk_text.json', { values: Object.entries(values), macros });
}

// ─── LIVING WORLD SEEDS ───────────────────────────────────────────────────────────────────────────────────────────────
{
  const hashes = [];
  for (let i = 0; i < 200; i++) {
    const parts = Array.from({ length: int(0, 5) }, () => (R() < 0.2 ? pick([-1, -2147483648, 4294967295, 4294967296, 1.7]) : int(0, 0xffffffff)));
    const rng = seed.lwRng(...parts);
    hashes.push({ parts, h: hash32(...parts), lw: seed.lwSeed(...parts), roll: seed.lwRoll(...parts), draws: [rng(), rng(), rng()] });
  }
  const rngs = [];
  for (let i = 0; i < 30; i++) {
    const s = int(0, 0xffffffff);
    const g = seededRng(s);
    const lo = int(-5, 5), hi = lo + int(0, 9);
    const list = Array.from({ length: int(1, 6) }, (_, j) => `e${j}`);
    const weights = Object.fromEntries(Array.from({ length: int(0, 5) }, (_, j) => [`w${j}`, pick([0, -1, 1, 2.5, 10])]));
    const draws = [];
    for (let j = 0; j < 8; j++) draws.push({ int: seed.rollInt(g, lo, hi), of: seed.pickOf(g, list), w: seed.pickWeighted(g, weights) });
    rngs.push({ s, lo, hi, list, weights: Object.entries(weights), draws });
  }
  const texts = ['', 'a', 'Daggerfall', 'Ünïcode 🙂', 'x'.repeat(100)].map((s) => ({ s, h: seed.textSeed(s) }));
  write('lw_seed.json', { hashes, rngs, texts });
}

// ─── REGARDS ──────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const standing = [-100, -70, -69.9, -40, -39.5, 0, 39.9, 40, 100].map((r) => ({ r, s: regardStanding(r) }));
  const days = [-1, 0, 239, 240, 1679, 1680, 1e6].map((m) => ({ m, d: regardDayOf(m) }));
  const kinds = ['talk', 'polite', 'gift', 'helped', 'saved', 'struck', 'crime', 'slain', 'insulted', 'poached', 'compliment', 'embrace', 'kiss', 'nope'];
  const runs = [];
  for (let k = 0; k < 25; k++) {
    const record = R() < 0.4
      ? { v: 1, people: { a: { r: 50, met: 1, seen: 2, talked: 2 }, b: { r: '-80', met: 'x', seen: 3, talked: null, polite: 3, gift: 'y' }, c: { r: 'bad' }, ['x'.repeat(41)]: { r: 5 }, d: 5, e: { r: 101, met: 0, seen: 0, kiss: 9 } } }
      : null;
    const rel = createRelations(record ? JSON.parse(JSON.stringify(record)) : null);
    const ids = Array.from({ length: int(3, 12) }, (_, j) => (j === 0 ? '' : `id${j}`));
    const steps = [];
    let day = int(0, 5);
    const crowd = R() < 0.15;
    for (let i = 0; i < (crowd ? 700 : 60); i++) {
      day += R() < 0.3 ? int(1, 30) : 0;
      const id = crowd ? `c${i}` : pick(ids);
      const op = crowd ? 'note' : pick(['note', 'note', 'note', 'inherit', 'seen', 'regard']);
      let got = null, kind = null, amount = null;
      if (op === 'note') {
        kind = pick(kinds);
        amount = R() < 0.15 ? pick([5, -12.25, NaN]) : null;
        got = rel.note(id, kind, day, amount ?? undefined);
      } else if (op === 'inherit') {
        amount = pick([0, 7.5, -30, NaN]);
        got = rel.inherit(id, amount, day);
      } else if (op === 'seen') rel.seen(id, day);
      else {
        kind = pick(['gift', 'kiss', 'nope']);
        got = [rel.regard(id, day), rel.standing(id, day), rel.known(id), rel.deedDay(id, kind)];
      }
      steps.push({ op, id, day, kind, amount: amount == null ? null : num(amount), got: Array.isArray(got) ? got : got == null ? null : num(got), people: (crowd ? i === 699 : i % 4 === 3) ? rel.snapshot().people : null });
    }
    runs.push({ record: record ? JSON.stringify(record) : null, steps });
  }
  write('regard.json', { standing, days, runs });
}

// ─── AUTOMAP MODEL ────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const runs = [];
  for (let k = 0; k < 15; k++) {
    const entries = [];
    for (let i = 0; i < int(0, 40); i++) {
      const x = int(-60, 60), y = int(-20, 20), z = int(-60, 60);
      const w = R() < 0.05 ? int(40, 200) : int(1, 12), h = int(1, 6), d = R() < 0.05 ? int(40, 200) : int(1, 12);
      const box = R() < 0.5 ? [x, y, z, x + w, y + h, z + d] : { min: [x, y, z], max: [x + w, y + h, z + d] };
      entries.push({
        key: R() < 0.05 ? null : `k${int(0, 30)}`, aabb: R() < 0.05 ? [1, 2, 3] : box, blockIndex: R() < 0.2 ? undefined : int(-1, 4),
        blockName: R() < 0.3 ? undefined : `B${int(0, 4)}.RDB`, elementIndex: R() < 0.2 ? undefined : int(0, 1), modelIndex: R() < 0.2 ? undefined : int(0, 30),
      });
    }
    const m = am.buildAutomapModel(entries);
    const rec = { revealed: new Set(m.rows.filter(() => R() < 0.5).map((r) => r.key)), visitedThisRun: new Set(m.rows.filter(() => R() < 0.3).map((r) => r.key)) };
    if (R() < 0.5) rec.revealed.add('stale');
    const points = [];
    for (let i = 0; i < 60; i++) {
      const p = [int(-65, 65) + R(), int(-22, 22) + R(), int(-65, 65) + R()];
      points.push({ p, q: m.queryPoint(p).map((r) => r.key), at: m.resolveAt(p)?.key ?? null });
    }
    const part = m.partition(rec);
    const saved = [m.blockNames, [...m.blockNames, 'X'], m.blockNames.map((n) => n ?? undefined), null, m.blockNames.map((n, i) => (i === 0 ? 'Z' : n))];
    runs.push({
      entries, rows: m.rows.map((r) => [r.key, r.blockIndex, r.elementIndex, r.modelIndex]), blockNames: m.blockNames, points,
      revealed: [...rec.revealed], visited: [...rec.visitedThisRun],
      part: [part.visited.map((r) => r.key), part.revealed.map((r) => r.key), part.undiscovered.map((r) => r.key)],
      explored: m.exploredPercentage(rec), matches: saved.map((s) => (s ? am.restoreMatchesLayout(m, s) : am.restoreMatchesLayout(m, undefined))),
    });
  }
  const water = [null, 10000, 0, 1000, -250, 3].map((w) => ({ w, y: am.automapWaterLevel(w) }));
  write('automap.json', { runs, water });
}
