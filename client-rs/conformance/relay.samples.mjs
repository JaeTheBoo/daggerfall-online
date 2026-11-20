// Hand-built sample frames for the relay wire, each checked against the JS validators that judge it.
// C2R: client -> relay frames that parseClient admits; C2R_BAD: frames past the envelope that the kind's body law refuses.
// R2C: relay -> client frames that the client's own reader admits; R2C_BAD: frames that reader refuses.
// Run `node client-rs/conformance/relay.samples.mjs` to check every sample.
// NOT BUILT: none - every receipt reader checks the shape alone, so a stand-in seal passes.
import { fileURLToPath } from 'node:url';
import {
  parseClient, validTradeData, validCastData, validCardData, validPageData, validDuelData, validWedData, validWildData, wildDirected,
  validDuelRefOut, validWildOut, validVitOut, validWildRefOut, readArenaOut, validGateOut, validSiegeOut, validRaidOut,
  validSerpentOut, validDragonOut, validWdunOut, validRiteOut, validDelveOut, validStarOut, validSdOut, validKetchOut, validEgOut,
  validOwOut, validParkYeet, validHoldemOut, validIliacOut, validGambitOut, validHomeFrame, validSocialFrame, validPartyFrame,
  validAmapFrame, validQuestFrame, validTravellerFrame, SD_PZ_STONES, EG_NO_WORDS,
} from '../../src/net/wire.js';
import { validGrantAsk, validGrantOut, GRANT_REFUSALS } from '../../src/net/grantLaw.js';
import { validStaffEventOut } from '../../src/net/staffEvent/staffEventLaw.js';
import { validStaffTeleportOut } from '../../src/net/staffTeleport.js';
import { validFollowOut } from '../../src/net/staffFollow.js';
import { validRelayCfgOut } from '../../src/net/relayCfg.js';
import { readWatchReceipt } from '../../src/net/watchReceipt.js';
import { readMaulProof } from '../../src/net/maulProof.js';
import { validYardFrame } from '../../src/net/yardWordLaw.js';
import { hubHopOf } from '../../src/net/hubShards.js';
import { gsPassOf } from '../../src/net/gsPass.js';
import { restartHeard } from '../../src/net/restartSoon.js';
import { HEALTH_SHARE_WHOLE } from '../../src/net/siege/refereeHealthShare.js';
import { HOLDEM_BBS } from '../../src/net/holdemTable.js';

// A peer id, a session id and an account id in the wire's own alphabets.
const PEER = 'peer-b0001';
const SID = 'abc123';
const ACCT = 'acct-b0001';
// A look with nothing worn: what a fresh character says.
const LOOK = { race: 'Breton', gender: 'male', faceIndex: 0, items: [] };
// A party pose as the hub's party view reads it.
const PARTY_POSE = { px: 300, py: 200, in: 0, loc: 'Daggerfall', h: 100, hm: 100, f: 100, fm: 100, m: 50, mm: 50, race: 'Breton', gender: 'male', face: 0 };
// A spell record through the cast frame's law: one Heal effect, touch range.
const HEAL_SPELL = { name: 'Heal', element: 0, rangeType: 1, icon: 0, effects: [{ type: 9, subType: -1, magnitudeBaseLow: 5, magnitudeBaseHigh: 10 }] };

/** Client -> relay: every frame here passes parseClient on a hello'd socket. */
export const C2R = {
  trade: [
    { name: 'trade ask', frame: { t: 'trade', data: { to: PEER, k: 'ask', s: SID } }, hasHello: true },
    { name: 'trade offer', frame: { t: 'trade', data: { to: PEER, k: 'offer', s: SID, r: 1, items: [{ templateIndex: 1, group: 'Weapons' }], g: 50 } }, hasHello: true },
  ],
  cast: [
    { name: 'cast heal', frame: { t: 'cast', data: { to: PEER, level: 5, spell: HEAL_SPELL } }, hasHello: true },
  ],
  card: [
    { name: 'card ask', frame: { t: 'card', data: { to: PEER, ask: true } }, hasHello: true },
    { name: 'card answer', frame: { t: 'card', data: { to: PEER, card: { level: 7, attrs: [50, 50, 50, 50, 50, 50, 50, 50], vitals: [80, 120, 60], look: LOOK } } }, hasHello: true },
  ],
  page: [
    { name: 'page shown', frame: { t: 'page', data: { to: PEER, page: { head: '1st of Morning Star, Daggerfall', lines: ['I arrived at the city today.'] } } }, hasHello: true },
  ],
  duel: [
    { name: 'duel ask', frame: { t: 'duel', data: { to: PEER, k: 'ask', s: SID } }, hasHello: true },
    { name: 'duel strike', frame: { t: 'duel', data: { to: PEER, k: 'strike', s: SID, n: 1, by: 'melee', p: [100, 0, 200], d: 12 } }, hasHello: true },
  ],
  vit: [
    { name: 'vit report', frame: { t: 'vit', n: 1, s: HEALTH_SHARE_WHOLE, seen: [[1, 0]] }, hasHello: true },
  ],
  wed: [
    { name: 'wed ask', frame: { t: 'wed', data: { to: PEER, k: 'ask', s: SID } }, hasHello: true },
    { name: 'wed no', frame: { t: 'wed', data: { to: PEER, k: 'no', s: SID, why: 'declined' } }, hasHello: true },
  ],
  wdun: [
    { name: 'wdun hi', frame: { t: 'wdun', k: 'hi' }, hasHello: true },
    { name: 'wdun in', frame: { t: 'wdun', k: 'in', h: '100,200' }, hasHello: true },
  ],
  wild: [
    { name: 'wild zone', frame: { t: 'wild', data: { k: 'zone', z: 1 } }, hasHello: true },
    { name: 'wild strike', frame: { t: 'wild', data: { to: PEER, k: 'strike', n: 1, by: 'melee', p: [100, 0, 200], d: 12 } }, hasHello: true },
  ],
  park: [
    { name: 'park none', frame: { t: 'park', data: { c: 'abc12345' } }, hasHello: true },
  ],
  caravan: [
    { name: 'caravan empty', frame: { t: 'caravan', data: { c: 'abc12345', d: null } }, hasHello: true },
  ],
  gate: [
    { name: 'gate in', frame: { t: 'gate', k: 'in', lv: 12 }, hasHello: true },
    { name: 'gate hit', frame: { t: 'gate', k: 'hit', q: 1, d: 12.5, r: 0 }, hasHello: true },
  ],
  siege: [
    { name: 'siege in', frame: { t: 'siege', k: 'in' }, hasHello: true },
    { name: 'siege blow', frame: { t: 'siege', k: 'blow', to: PEER, w: 120, m: 3, d: 10, r: 0 }, hasHello: true },
  ],
  arena: [
    { name: 'arena queue', frame: { t: 'arena', k: 'q', lv: 10 }, hasHello: true },
    { name: 'arena hit', frame: { t: 'arena', k: 'hit', i: 'a0', d: 12.5, r: 0, w: 120, m: 3, q: 7 }, hasHello: true },
  ],
  raid: [
    { name: 'raid word', frame: { t: 'raid', k: 'w', key: '17:5:20000', st: 600, tg: 20, ty: 1, px: 207, py: 213, n: 3, s: 0 }, hasHello: true },
  ],
  sev: [
    { name: 'sev word', frame: { t: 'sev', k: 'w', id: 'abc123', px: 207, py: 213, n: 4, s: 1 }, hasHello: true },
  ],
  serpent: [
    { name: 'serpent ward', frame: { t: 'serpent', k: 'wr', w: 1 }, hasHello: true },
    { name: 'serpent in', frame: { t: 'serpent', k: 'in', d: 200, bv: 1, lv: 12, hl: 0, sx: 1000, sz: 2000 }, hasHello: true },
  ],
  dragon: [
    { name: 'dragon ask', frame: { t: 'dragon', k: 'ask', w: 5 }, hasHello: true },
    { name: 'dragon in', frame: { t: 'dragon', k: 'in', w: 5, bv: 1, lv: 12, sx: 1000, sz: 2000 }, hasHello: true },
  ],
  rite: [
    { name: 'rite word', frame: { t: 'rite', d: 200, px: 999, py: 499, s: 1, f: 0 }, hasHello: true },
  ],
  star: [
    { name: 'star word', frame: { t: 'star', n: 100, k: 1, px: 300, py: 200, lv: 12, s: 1, o: 0, kw: 2, kn: 3, wc: 1, hb: 40, mf: 0 }, hasHello: true },
  ],
  dv: [
    { name: 'dv vault', frame: { t: 'dv', k: 'v', h: 123456, i: 0 }, hasHello: true },
    { name: 'dv word', frame: { t: 'dv', k: 'w', h: 123456, i: 0, lv: 10, o: 0, kw: 0, kn: 0, wc: 0, cf: 0, st: -1, hb: 0, iw: 1 }, hasHello: true },
  ],
  kt: [
    { name: 'kt in', frame: { t: 'kt', k: 'in', lv: 10 }, hasHello: true },
    { name: 'kt bank', frame: { t: 'kt', k: 'bank', s: 13 }, hasHello: true },
  ],
  eg: [
    { name: 'eg home', frame: { t: 'eg', k: 'home' }, hasHello: true },
    { name: 'eg hit', frame: { t: 'eg', k: 'hit', i: 1, q: 1, d: 10, r: 0 }, hasHello: true },
  ],
  sd: [
    { name: 'sd orrery turn', frame: { t: 'sd', k: 'pz', i: 0, a: 1, q: 1 }, hasHello: true },
    { name: 'sd body', frame: { t: 'sd', k: 'vt', v: 500 }, hasHello: true },
  ],
  raidtowns: [
    { name: 'raidtowns chunk', frame: { t: 'raidtowns', data: { h: 'a'.repeat(64), n: 1, i: 0, c: '[]' } }, hasHello: true },
  ],
  ow: [
    { name: 'ow dungeon rows', frame: { t: 'ow', k: 'dg', rows: [[100, 200, 40, 65]] }, hasHello: true },
    { name: 'ow graves', frame: { t: 'ow', k: 'gr', rows: [[100, 200, 3]] }, hasHello: true },
  ],
  holdem: [
    { name: 'holdem sit', frame: { t: 'holdem', op: 'sit', table: 0, chair: 0, chairs: 4, bb: HOLDEM_BBS[0] }, hasHello: true },
    { name: 'holdem raise', frame: { t: 'holdem', op: 'act', table: 2, action: { type: 'raise', to: 40 } }, hasHello: true },
  ],
  iliac: [
    { name: 'iliac ack', frame: { t: 'iliac', op: 'ack', table: 0, j: '00000000000000c1' }, hasHello: true },
    { name: 'iliac commit', frame: { t: 'iliac', op: 'commit', table: 0, gameNo: 1, turn: 1, plays: [{ card: 1, holding: 2 }] }, hasHello: true },
  ],
  gambit: [
    { name: 'gambit ack', frame: { t: 'gambit', op: 'ack', table: 0, j: '0123456789abcdef' }, hasHello: true },
  ],
  stp: [
    { name: 'stp ask by name', frame: { t: 'stp', k: 'ask', nonce: 'n1', name: 'Bran' }, hasHello: true },
    { name: 'stp landed', frame: { t: 'stp', k: 'landed', ticket: 't1' }, hasHello: true },
  ],
  cfg: [
    { name: 'cfg set', frame: { t: 'cfg', k: 'gateRole', v: '1555589839825670258' }, hasHello: true },
    { name: 'cfg hand back', frame: { t: 'cfg', k: 'bossBody', v: null }, hasHello: true },
  ],
  social: [
    { name: 'social friend request', frame: { t: 'social', k: 'friend.request', acct: ACCT }, hasHello: true },
    { name: 'social party leave', frame: { t: 'social', k: 'party.leave' }, hasHello: true },
  ],
  trav: [
    { name: 'trav mark', frame: { t: 'trav', p: { px: 300, py: 200, fx: 12, fy: 34, h: 5, m: 0, tv: 0 } }, hasHello: true },
    { name: 'trav clear', frame: { t: 'trav', p: null }, hasHello: true },
  ],
  party: [
    { name: 'party pose', frame: { t: 'party', p: PARTY_POSE }, hasHello: true },
  ],
  amap: [
    { name: 'amap rows', frame: { t: 'amap', k: "12/Privateer's Hold", r: ['3:12345', 'act:4:99'] }, hasHello: true },
  ],
  look: [
    { name: 'look again', frame: { t: 'look', look: LOOK }, hasHello: true },
  ],
  grant: [
    { name: 'grant mint', frame: { t: 'grant', k: 'mint', id: 1, kind: 'enc', n: 2 }, hasHello: true },
    { name: 'grant free', frame: { t: 'grant', k: 'free', id: 2, gs: [41, 42] }, hasHello: true },
  ],
};

/** Client -> relay: every frame here passes the envelope and is refused by its kind's body law (`why` the error). */
export const C2R_BAD = {
  trade: [{ name: 'trade unknown kind', frame: { t: 'trade', data: { to: PEER, k: 'steal', s: SID } }, hasHello: true, why: 'bad trade' }],
  cast: [{ name: 'cast area range', frame: { t: 'cast', data: { to: PEER, level: 5, spell: { ...HEAL_SPELL, rangeType: 4 } } }, hasHello: true, why: 'bad cast' }],
  card: [{ name: 'card ask and answer', frame: { t: 'card', data: { to: PEER, ask: true, card: {} } }, hasHello: true, why: 'bad card' }],
  page: [{ name: 'page no words', frame: { t: 'page', data: { to: PEER, page: { head: '', lines: [] } } }, hasHello: true, why: 'bad page' }],
  duel: [{ name: 'duel end without why', frame: { t: 'duel', data: { to: PEER, k: 'end', s: SID } }, hasHello: true, why: 'bad duel' }],
  vit: [{ name: 'vit share past whole', frame: { t: 'vit', n: 1, s: HEALTH_SHARE_WHOLE + 1, seen: [] }, hasHello: true, why: 'bad vit' }],
  wed: [{ name: 'wed why on ask', frame: { t: 'wed', data: { to: PEER, k: 'ask', s: SID, why: 'busy' } }, hasHello: true, why: 'bad wed' }],
  wdun: [{ name: 'wdun hall off the world', frame: { t: 'wdun', k: 'in', h: '9000,200' }, hasHello: true, why: 'bad wdun' }],
  wild: [{ name: 'wild zone two', frame: { t: 'wild', data: { k: 'zone', z: 2 } }, hasHello: true, why: 'bad wild' }],
  park: [{ name: 'park no character', frame: { t: 'park', data: { a: [1, 3] } }, hasHello: true, why: 'bad park' }],
  caravan: [{ name: 'caravan array doc', frame: { t: 'caravan', data: { c: 'abc12345', d: [] } }, hasHello: true, why: 'bad caravan' }],
  gate: [{ name: 'gate hit half two', frame: { t: 'gate', k: 'hit', q: 1, d: 12.5, r: 0, b: 2 }, hasHello: true, why: 'bad gate' }],
  siege: [{ name: 'siege blow on bad id', frame: { t: 'siege', k: 'blow', to: 'gx', w: 120, m: 3, d: 10, r: 0 }, hasHello: true, why: 'bad siege' }],
  arena: [{ name: 'arena hit kind three', frame: { t: 'arena', k: 'hit', i: 'a0', d: 1, r: 3 }, hasHello: true, why: 'bad arena' }],
  raid: [{ name: 'raid target low', frame: { t: 'raid', k: 'w', key: '17:5:20000', st: 600, tg: 5, ty: 1, px: 207, py: 213, n: 3 }, hasHello: true, why: 'bad raid' }],
  sev: [{ name: 'sev bad id', frame: { t: 'sev', k: 'w', id: 'AB', px: 207, py: 213, n: 4 }, hasHello: true, why: 'bad sev' }],
  serpent: [{ name: 'serpent hull five', frame: { t: 'serpent', k: 'in', d: 200, bv: 1, lv: 12, hl: 5, sx: 1000, sz: 2000 }, hasHello: true, why: 'bad serpent' }],
  dragon: [{ name: 'dragon ask negative watch', frame: { t: 'dragon', k: 'ask', w: -1 }, hasHello: true, why: 'bad dragon' }],
  rite: [{ name: 'rite off the map', frame: { t: 'rite', d: 200, px: 1000, py: 499, s: 1, f: 0 }, hasHello: true, why: 'bad rite' }],
  star: [{ name: 'star province on bay map', frame: { t: 'star', n: 100, k: 10, px: 300, py: 200, lv: 12, s: 1, o: 0, kw: 2, kn: 3, wc: 1, hb: 40, mf: 0 }, hasHello: true, why: 'bad star' }],
  dv: [{ name: 'dv unknown kind', frame: { t: 'dv', k: 'q', h: 123456, i: 0 }, hasHello: true, why: 'bad dv' }],
  kt: [{ name: 'kt hit no body', frame: { t: 'kt', k: 'hit', o: 0, q: 3, d: 40, r: 1 }, hasHello: true, why: 'bad kt' }],
  eg: [{ name: 'eg down hall zero', frame: { t: 'eg', k: 'down', h: 0 }, hasHello: true, why: 'bad eg' }],
  sd: [{ name: 'sd turn two', frame: { t: 'sd', k: 'pz', i: 0, a: 2, q: 1 }, hasHello: true, why: 'bad sd' }],
  raidtowns: [{ name: 'raidtowns bad hash', frame: { t: 'raidtowns', data: { h: 'xyz', n: 1, i: 0, c: '[]' } }, hasHello: true, why: 'bad raid towns' }],
  ow: [{ name: 'ow empty rows', frame: { t: 'ow', k: 'dg', rows: [] }, hasHello: true, why: 'bad ow' }],
  holdem: [{ name: 'holdem ack bad stake', frame: { t: 'holdem', op: 'ack', table: 0, j: 'not-a-stake' }, hasHello: true, why: 'bad holdem' }],
  iliac: [{ name: 'iliac ack bad stake', frame: { t: 'iliac', op: 'ack', table: 0, j: 'nope' }, hasHello: true, why: 'bad iliac' }],
  gambit: [{ name: 'gambit command without game', frame: { t: 'gambit', op: 'act', table: 0, cmd: { type: 'end' } }, hasHello: true, why: 'bad gambit' }],
  stp: [{ name: 'stp ask by id and name', frame: { t: 'stp', k: 'ask', nonce: 'n1', name: 'Bran', id: PEER }, hasHello: true, why: 'bad stp' }],
  cfg: [{ name: 'cfg unknown key', frame: { t: 'cfg', k: 'noSuchSetting', v: '1' }, hasHello: true, why: 'bad cfg' }],
  social: [{ name: 'social lead to a tab', frame: { t: 'social', k: 'party.lead', peer: PEER }, hasHello: true, why: 'bad social' }],
  trav: [{ name: 'trav extra key', frame: { t: 'trav', p: { px: 300, py: 200, fx: 12, fy: 34, h: 5, m: 0, tv: 0, bd: 1 } }, hasHello: true, why: 'bad trav' }],
  party: [{ name: 'party pose no pixel', frame: { t: 'party', p: { ...PARTY_POSE, px: 'here' } }, hasHello: true, why: 'bad party' }],
  amap: [{ name: 'amap no rows', frame: { t: 'amap', k: "12/Privateer's Hold", r: [] }, hasHello: true, why: 'bad amap' }],
  look: [{ name: 'look missing', frame: { t: 'look', look: null }, hasHello: true, why: 'bad look' }],
  // parseClient carries any grant ask; the cell's validGrantAsk refuses this one.
  grant: [{ name: 'grant relay kind asked', frame: { t: 'grant', k: 'mint', id: 1, kind: 'encr', n: 1 }, hasHello: true, why: 'validGrantAsk null' }],
};

// A second peer and my own id, for the relay -> client frames.
const PEER2 = 'peer-c0001';
const ME = 'peer-a0001';
// A remains id in the open zone's alphabet.
const REMAINS = 'rrrrrr01';
// A traveller mark: a map pixel, its fine place, a heading and a mode.
const MARK = { px: 300, py: 200, fx: 12, fy: 34, h: 5, m: 0, tv: 0 };
// A staff destination outside: a map pixel, a point in the world, and a view.
const HERE = { kind: 'exterior', pixel: { x: 300, y: 200 }, pos: [9_830_400, 12, 9_830_400], yaw: 0, pitch: 0 };
// The room a game-server pass arrives on.
const GP_ROOM = 'cell:18,12';
// A receipt string of the given version: a body of claims and a stand-in seal (readers check the shape, never the seal).
const receipt = (v, claims) => `${v}.${Buffer.from(JSON.stringify(claims)).toString('base64url')}.c2VhbA`;
// The Watch's tick: account, pixel, count, issued and expiry seconds.
const WATCH_R = receipt('k1', { s: ACCT, x: 300, y: 200, c: 3, i: 1_800_000_000, e: 1_800_003_600 });
// A Colossus kill proof: account, ask id, issued and expiry seconds.
const MAUL_P = receipt('o1', { s: ACCT, n: '0123456789abcdef', i: 1_800_000_000, e: 1_800_001_800 });

/** Relay -> client: every frame here passes the validator the client's `_frame` arm runs on it. */
export const R2C = {
  dref: [
    { name: 'dref no', frame: { t: 'dref', k: 'no', s: SID, why: 'declined' } },
    { name: 'dref end', frame: { t: 'dref', k: 'end', s: SID, w: PEER, why: 'yield' } },
  ],
  wild: [
    { name: 'wild remains gone', frame: { t: 'wild', k: 'gone', r: REMAINS } },
    { name: 'wild remains taken from', frame: { t: 'wild', k: 'rm', r: REMAINS, i: 0, n: 1 } },
  ],
  vit: [
    { name: 'vit ask', frame: { t: 'vit', k: 'ask' } },
    { name: 'vit health', frame: { t: 'vit', k: 'h', h: 50, m: 100, e: 1, w: 3, n: 2 } },
  ],
  wref: [
    { name: 'wref bar', frame: { t: 'wref', k: 'bar', id: PEER, h: 42, s: 100 } },
    { name: 'wref flag', frame: { t: 'wref', k: 'flag', id: PEER, f: 1, a: 30_000 } },
  ],
  arena: [
    { name: 'arena queued', frame: { t: 'arena', k: 'qd', n: 3, band: 1 } },
    { name: 'arena no', frame: { t: 'arena', k: 'no', m: 'the arena is closed' } },
  ],
  gate: [
    { name: 'gate hp', frame: { t: 'gate', k: 'hp', h: 500, m: 1000 } },
    { name: 'gate no', frame: { t: 'gate', k: 'no', m: 'the gate is closed' } },
  ],
  siege: [
    { name: 'siege hp', frame: { t: 'siege', k: 'hp', id: PEER, h: 500, m: 1000 } },
    { name: 'siege fell', frame: { t: 'siege', k: 'fell', id: PEER, by: PEER2 } },
  ],
  raid: [
    { name: 'raid receipt', frame: { t: 'raid', k: 'rc', r: 'w1.abc.def' } },
    { name: 'raid towns asked', frame: { t: 'raid', k: 'tw', h: 'a'.repeat(64) } },
  ],
  sev: [
    { name: 'sev end', frame: { t: 'sev', k: 'end', id: 'abc123', why: 'boss' } },
    { name: 'sev state', frame: { t: 'sev', k: 'st', id: 'abc123', n: 4 } },
  ],
  serpent: [
    { name: 'serpent no', frame: { t: 'serpent', k: 'no', m: 'the serpent is gone' } },
    { name: 'serpent receipt', frame: { t: 'serpent', k: 'rcpt', r: 'l1.abc.def' } },
  ],
  dragon: [
    { name: 'dragon no', frame: { t: 'dragon', k: 'no', m: 'far' } },
    { name: 'dragon omen', frame: { t: 'dragon', k: 'omen', w: 5, s: null } },
  ],
  wdun: [
    { name: 'wdun crows', frame: { t: 'wdun', k: 'cr', crows: [['1,2', 5]] } },
    { name: 'wdun ok', frame: { t: 'wdun', k: 'ok', h: '100,200', ep: 3 } },
  ],
  rite: [
    { name: 'rite closed', frame: { t: 'rite', k: 'cl', d: 200, px: 999, py: 499, at: 1_800_000_000_000 } },
    { name: 'rite broken', frame: { t: 'rite', k: 'br', d: 200, px: 999, py: 499, at: 1_800_000_000_000, by: ['Bran'], n: 1 } },
  ],
  dv: [
    { name: 'dv plan asked', frame: { t: 'dv', k: 'pl?' } },
    { name: 'dv no', frame: { t: 'dv', k: 'no', m: 1 } },
  ],
  star: [
    { name: 'star receipt', frame: { t: 'star', k: 'rc', r: 'j1.abc.def' } },
    { name: 'star held none', frame: { t: 'star', k: 'hds', l: [] } },
  ],
  sd: [
    { name: 'sd body down', frame: { t: 'sd', k: 'bd' } },
    { name: 'sd orrery', frame: { t: 'sd', k: 'pz', s: 1, st: Array(SD_PZ_STONES).fill(0), f: 0, lit: 0, ok: false } },
  ],
  kt: [
    { name: 'kt no', frame: { t: 'kt', k: 'no', m: 0 } },
    { name: 'kt wave', frame: { t: 'kt', k: 'wave', w: 1, at: 1000 } },
  ],
  eg: [
    { name: 'eg no', frame: { t: 'eg', k: 'no', m: EG_NO_WORDS[0] } },
    { name: 'eg receipt', frame: { t: 'eg', k: 'rcpt', r: 'e1.abc.def' } },
  ],
  watch: [
    { name: 'watch tick', frame: { t: 'watch', r: WATCH_R } },
  ],
  grant: [
    { name: 'grant off', frame: { t: 'grant', k: 'off', id: 1 } },
    { name: 'grant no', frame: { t: 'grant', k: 'no', id: 3, r: GRANT_REFUSALS[0] } },
  ],
  ow: [
    { name: 'ow dungeon rows', frame: { t: 'ow', k: 'dg', rows: [[100, 200, 40, 65]] } },
    { name: 'ow graves', frame: { t: 'ow', k: 'gr', rows: [[100, 200, 3, 40, ACCT, 'Bran']] } },
  ],
  parkYeet: [
    { name: 'parkYeet thrown', frame: { t: 'parkYeet', at: 1, from: [1000, 2000], to: [1010, 2010], k: 'b'.repeat(24) } },
  ],
  holdem: [
    { name: 'holdem refusal', frame: { t: 'holdem', table: 0, error: 'taken' } },
    { name: 'holdem hole cards', frame: { t: 'holdem', table: 0, hole: { handNo: 1, cards: [0, 51] } } },
  ],
  iliac: [
    { name: 'iliac refusal', frame: { t: 'iliac', table: 0, error: 'taken' } },
  ],
  gambit: [
    { name: 'gambit refusal', frame: { t: 'gambit', table: 1, error: 'turn' } },
  ],
  home: [
    { name: 'home word', frame: { t: 'home', l: [{ m: 12345, u: [1], d: [], i: 1 }] } },
  ],
  social: [
    { name: 'social note', frame: { t: 'social', k: 'note', code: 'friend.requested', acct: ACCT, name: 'Bran' } },
    { name: 'social error', frame: { t: 'social', k: 'error', m: 'busy' } },
  ],
  stp: [
    { name: 'stp capture', frame: { t: 'stp', k: 'capture', ticket: 't1' } },
    { name: 'stp result', frame: { t: 'stp', k: 'result', nonce: 'n1', id: PEER, name: 'Bran', dest: HERE } },
    { name: 'stp result offline', frame: { t: 'stp', k: 'result', nonce: 'n1', error: 'offline' } },
  ],
  fol: [
    { name: 'fol gone', frame: { t: 'fol', k: 'gone', sub: ACCT } },
    { name: 'fol on', frame: { t: 'fol', k: 'on', sub: ACCT } },
  ],
  cfg: [
    { name: 'cfg taken', frame: { t: 'cfg', k: 'sdRole', v: '' } },
    { name: 'cfg refused', frame: { t: 'cfg', k: 'sdRole', error: 'no' } },
  ],
  party: [
    { name: 'party pose', frame: { t: 'party', acct: ACCT, p: PARTY_POSE } },
  ],
  amap: [
    { name: 'amap rows', frame: { t: 'amap', acct: ACCT, name: 'Ana', k: "12/Privateer's Hold", r: ['0:1'] } },
  ],
  quest: [
    { name: 'quest shared', frame: { t: 'quest', acct: ACCT, name: 'Ana', quest: { questName: 'S0000011', displayName: 'A Rat Problem', data: { stage: 1 } } } },
  ],
  trav: [
    { name: 'trav mark', frame: { t: 'trav', id: PEER, name: 'Bran', p: MARK } },
    { name: 'trav cleared', frame: { t: 'trav', id: PEER, name: 'Bran', p: null } },
  ],
  trade: [{ name: 'trade ask routed', frame: { t: 'trade', id: PEER, sub: ACCT, data: { to: ME, k: 'ask', s: SID } } }],
  cast: [{ name: 'cast routed', frame: { t: 'cast', id: PEER, sub: ACCT, data: { to: ME, level: 5, spell: HEAL_SPELL } } }],
  card: [{ name: 'card ask routed', frame: { t: 'card', id: PEER, sub: ACCT, data: { to: ME, ask: true } } }],
  page: [{ name: 'page routed', frame: { t: 'page', id: PEER, sub: ACCT, data: { to: ME, page: { head: '', lines: ['Hello.'] } } } }],
  duel: [{ name: 'duel ask routed', frame: { t: 'duel', id: PEER, sub: ACCT, data: { to: ME, k: 'ask', s: SID } } }],
  wed: [{ name: 'wed ask routed', frame: { t: 'wed', id: PEER, sub: ACCT, data: { to: ME, k: 'ask', s: SID } } }],
  wildTo: [{ name: 'wild strike routed', frame: { t: 'wild', id: PEER, sub: ACCT, data: { to: ME, k: 'strike', n: 1, by: 'melee', p: [100, 0, 200], d: 12 } } }],
  yard: [{ name: 'yard words', frame: { t: 'yard', l: [[12345, 3, 1]] } }],
  hub: [{ name: 'hub hop', frame: { t: 'hub', key: 'chat:region.7' } }],
  maul: [{ name: 'maul proof', frame: { t: 'maul', p: MAUL_P } }],
  gp: [{ name: 'gp pass', frame: { t: 'gp', gp: 'abc.def' } }],
  restart: [{ name: 'restart soon', frame: { t: 'restart', s: 300 } }],
};

/** Relay -> client: every frame here is refused by the validator the client's `_frame` arm runs (`why` names it). */
export const R2C_BAD = {
  dref: [{ name: 'dref hp without vitals', frame: { t: 'dref', k: 'hp', s: SID, by: PEER, to: PEER2, d: 5, r: 0 }, why: 'validDuelRefOut null' }],
  wild: [{ name: 'wild got without item', frame: { t: 'wild', k: 'got', r: REMAINS, i: 1 }, why: 'validWildOut null' }],
  vit: [{ name: 'vit health past max', frame: { t: 'vit', k: 'h', h: 150, m: 100, e: 1, w: 3, n: 2 }, why: 'validVitOut null' }],
  wref: [{ name: 'wref bar past whole', frame: { t: 'wref', k: 'bar', id: PEER, h: 200 }, why: 'validWildRefOut null' }],
  arena: [{ name: 'arena queued negative', frame: { t: 'arena', k: 'qd', n: -1, band: 1 }, why: 'readArenaOut null' }],
  gate: [{ name: 'gate hp past max', frame: { t: 'gate', k: 'hp', h: 2000, m: 1000 }, why: 'validGateOut null' }],
  siege: [{ name: 'siege hp past bound', frame: { t: 'siege', k: 'hp', id: PEER, h: 2000, m: 2000 }, why: 'validSiegeOut null' }],
  raid: [{ name: 'raid receipt wrong version', frame: { t: 'raid', k: 'rc', r: 'x1.abc.def' }, why: 'validRaidOut null' }],
  sev: [{ name: 'sev bad id', frame: { t: 'sev', k: 'end', id: 'AB' }, why: 'validStaffEventOut null' }],
  serpent: [{ name: 'serpent no unknown words', frame: { t: 'serpent', k: 'no', m: 'nope' }, why: 'validSerpentOut null' }],
  dragon: [{ name: 'dragon no unknown words', frame: { t: 'dragon', k: 'no', m: 'nope' }, why: 'validDragonOut null' }],
  wdun: [{ name: 'wdun no without left', frame: { t: 'wdun', k: 'no', h: '100,200' }, why: 'validWdunOut null' }],
  rite: [{ name: 'rite no instant', frame: { t: 'rite', k: 'cl', d: 200, px: 999, py: 499, at: 0 }, why: 'validRiteOut null' }],
  dv: [{ name: 'dv no word past bound', frame: { t: 'dv', k: 'no', m: 9 }, why: 'validDelveOut null' }],
  star: [{ name: 'star receipt wrong version', frame: { t: 'star', k: 'rc', r: 'x' }, why: 'validStarOut null' }],
  sd: [{ name: 'sd orrery short', frame: { t: 'sd', k: 'pz', s: 1, st: [0], f: 0, lit: 0, ok: false }, why: 'validSdOut null' }],
  kt: [{ name: 'kt no word past bound', frame: { t: 'kt', k: 'no', m: 9 }, why: 'validKetchOut null' }],
  eg: [{ name: 'eg no unknown words', frame: { t: 'eg', k: 'no', m: 'nope' }, why: 'validEgOut null' }],
  watch: [{ name: 'watch wrong version', frame: { t: 'watch', r: WATCH_R.replace(/^k1/, 'k2') }, why: 'readWatchReceipt null' }],
  grant: [{ name: 'grant no in other words', frame: { t: 'grant', k: 'no', id: 3, r: 'because' }, why: 'validGrantOut null' }],
  ow: [{ name: 'ow rows not a list', frame: { t: 'ow', k: 'dg', rows: 'x' }, why: 'validOwOut null' }],
  parkYeet: [{ name: 'parkYeet bad key', frame: { t: 'parkYeet', at: 1, from: [1000, 2000], to: [1010, 2010], k: 'nope' }, why: 'validParkYeet null' }],
  holdem: [{ name: 'holdem refusal too long', frame: { t: 'holdem', table: 0, error: 'x'.repeat(41) }, why: 'validHoldemOut null' }],
  iliac: [{ name: 'iliac events without state', frame: { t: 'iliac', table: 0, events: [] }, why: 'validIliacOut null' }],
  gambit: [{ name: 'gambit no table', frame: { t: 'gambit', error: 'turn' }, why: 'validGambitOut null' }],
  home: [{ name: 'home no words', frame: { t: 'home', l: [] }, why: 'validHomeFrame null' }],
  social: [{ name: 'social unknown note', frame: { t: 'social', k: 'note', code: 'friend.stolen' }, why: 'validSocialFrame null' }],
  stp: [{ name: 'stp pull nowhere', frame: { t: 'stp', k: 'pull', ticket: 't1', dest: null }, why: 'validStaffTeleportOut null' }],
  fol: [{ name: 'fol unknown kind', frame: { t: 'fol', k: 'bogus', sub: ACCT }, why: 'validFollowOut null' }],
  cfg: [{ name: 'cfg no value', frame: { t: 'cfg', k: 'sdRole' }, why: 'validRelayCfgOut null' }],
  party: [{ name: 'party no account', frame: { t: 'party', p: PARTY_POSE }, why: 'validPartyFrame null' }],
  amap: [{ name: 'amap bad row', frame: { t: 'amap', acct: ACCT, k: "12/Privateer's Hold", r: ['bad'] }, why: 'validAmapFrame null' }],
  quest: [{ name: 'quest no data', frame: { t: 'quest', acct: ACCT, quest: { questName: 'S0000011' } }, why: 'validQuestFrame null' }],
  trav: [{ name: 'trav bad id', frame: { t: 'trav', id: 'x', p: MARK }, why: 'validTravellerFrame null' }],
  trade: [{ name: 'trade unknown kind routed', frame: { t: 'trade', id: PEER, data: { to: ME, k: 'steal', s: SID } }, why: 'validTradeData null' }],
  cast: [{ name: 'cast level zero routed', frame: { t: 'cast', id: PEER, data: { to: ME, level: 0, spell: HEAL_SPELL } }, why: 'validCastData null' }],
  card: [{ name: 'card nothing routed', frame: { t: 'card', id: PEER, data: { to: ME } }, why: 'validCardData null' }],
  page: [{ name: 'page empty routed', frame: { t: 'page', id: PEER, data: { to: ME, page: { head: '', lines: [] } } }, why: 'validPageData null' }],
  duel: [{ name: 'duel bad sid routed', frame: { t: 'duel', id: PEER, data: { to: ME, k: 'ask', s: 'x' } }, why: 'validDuelData null' }],
  wed: [{ name: 'wed unknown kind routed', frame: { t: 'wed', id: PEER, data: { to: ME, k: 'elope', s: SID } }, why: 'validWedData null' }],
  wildTo: [{ name: 'wild room word as directed', frame: { t: 'wild', id: PEER, data: { k: 'zone', z: 1 } }, why: 'validWildData null' }],
  yard: [{ name: 'yard no words', frame: { t: 'yard', l: [] }, why: 'validYardFrame null' }],
  hub: [{ name: 'hub hop to a cell', frame: { t: 'hub', key: 'cell:1,2' }, why: 'hubHopOf null' }],
  maul: [{ name: 'maul unsealed', frame: { t: 'maul', p: MAUL_P.replace(/\.[^.]*$/, '.') }, why: 'readMaulProof null' }],
  gp: [{ name: 'gp pass too long', frame: { t: 'gp', gp: 'x'.repeat(600) }, why: 'gsPassOf null' }],
  restart: [{ name: 'restart too soon', frame: { t: 'restart', s: 2 }, why: 'restartHeard null' }],
};

// The directed frame's data law: a routed frame carries the sender's `id`, its `data`, and the sender's account `sub`.
const directed = (valid) => (m) => (typeof m.id === 'string' ? valid(m.data) : null);
/** The client-side check for each relay -> client kind, as `_frame` runs it. */
export const R2C_VALIDATORS = {
  dref: validDuelRefOut,
  // a room's word on its remains carries no `data` (a frame with `data` is a directed blow, `wildTo`)
  wild: (m) => (m.data === undefined ? validWildOut(m) : null),
  vit: validVitOut,
  wref: validWildRefOut,
  arena: readArenaOut,
  gate: validGateOut,
  siege: validSiegeOut,
  raid: validRaidOut,
  sev: validStaffEventOut,
  serpent: validSerpentOut,
  dragon: validDragonOut,
  wdun: validWdunOut,
  rite: validRiteOut,
  dv: validDelveOut,
  star: validStarOut,
  sd: validSdOut,
  kt: validKetchOut,
  eg: validEgOut,
  watch: (m) => readWatchReceipt(m.r),
  grant: validGrantOut,
  ow: validOwOut,
  parkYeet: validParkYeet,
  holdem: validHoldemOut,
  iliac: validIliacOut,
  gambit: validGambitOut,
  home: validHomeFrame,
  social: validSocialFrame,
  stp: validStaffTeleportOut,
  fol: validFollowOut,
  cfg: validRelayCfgOut,
  party: validPartyFrame,
  amap: validAmapFrame,
  quest: validQuestFrame,
  trav: validTravellerFrame,
  trade: directed(validTradeData),
  cast: directed(validCastData),
  card: directed(validCardData),
  page: directed(validPageData),
  duel: directed(validDuelData),
  wed: directed(validWedData),
  wildTo: directed((d) => { const v = validWildData(d); return v && wildDirected(v) ? v : null; }),
  // hearYardFrame's own check, without the hub link it needs
  yard: validYardFrame,
  hub: hubHopOf,
  // hearMaulProof hands on what readMaulProof reads
  maul: (m) => readMaulProof(m.p),
  gp: (m) => gsPassOf(m, GP_ROOM),
  restart: (m) => restartHeard(m.s),
};

/** Runs one client sample: the parse result, or for a grant the cell's law on it. */
function judgeC2R(kind, s) {
  const r = parseClient(JSON.stringify(s.frame), { hasHello: s.hasHello });
  if (kind === 'grant' && !r.error) return validGrantAsk(r) ? r : { error: 'validGrantAsk null' };
  return r;
}

/** Runs every sample through its validator; throws naming each mismatch. Returns the counts. */
export function check() {
  const bad = [];
  const counts = { C2R: 0, C2R_BAD: 0, R2C: 0, R2C_BAD: 0 };
  for (const [kind, list] of Object.entries(C2R)) for (const s of list) {
    const r = judgeC2R(kind, s);
    if (r.error) bad.push(`C2R ${s.name}: refused (${r.error})`);
    counts.C2R++;
  }
  for (const [kind, list] of Object.entries(C2R_BAD)) for (const s of list) {
    const r = judgeC2R(kind, s);
    if (r.error !== s.why) bad.push(`C2R_BAD ${s.name}: got ${r.error ?? 'accepted'}, want ${s.why}`);
    counts.C2R_BAD++;
  }
  for (const [kind, list] of Object.entries(R2C)) for (const s of list) {
    if (!R2C_VALIDATORS[kind](s.frame)) bad.push(`R2C ${s.name}: refused`);
    counts.R2C++;
  }
  for (const [kind, list] of Object.entries(R2C_BAD)) for (const s of list) {
    if (R2C_VALIDATORS[kind](s.frame)) bad.push(`R2C_BAD ${s.name}: accepted`);
    counts.R2C_BAD++;
  }
  if (bad.length) throw new Error(`relay samples mismatch:\n${bad.join('\n')}`);
  return counts;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const c = check();
  console.log(`relay samples ok: C2R ${c.C2R}, C2R_BAD ${c.C2R_BAD}, R2C ${c.R2C}, R2C_BAD ${c.R2C_BAD}`);
}
