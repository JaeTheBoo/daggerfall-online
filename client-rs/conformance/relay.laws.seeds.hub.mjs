// More inputs for the hub family's laws (relay.laws.mjs), by law name: each one a law's whole input.

/** A receipt or proof: its version, its claims as base64url JSON, and a signature (empty for none). */
const sealed = (v, claims, sig = 'c2VhbA') => `${v}.${Buffer.from(JSON.stringify(claims)).toString('base64url')}.${sig}`;
const WATCH = { s: 'acct-b0001', x: 300, y: 200, c: 3, i: 1800000000, e: 1800003600 };
const MAUL = { s: 'acct-b0001', n: '0123456789abcdef', i: 1800000000, e: 1800001800 };

const POSE = { px: 300, py: 200, in: 0, loc: 'Daggerfall', h: 50, hm: 100, f: 40, fm: 80, m: 10, mm: 20, race: 'Nord', gender: 'female', face: 3 };
const FULL_POSE = {
  ...POSE, wx: 9830400.4, wy: 12.345, wz: -1736704.6, rest: { mode: 1, hoursRemaining: 4.6, totalHours: 8, kind: 'camp' },
  restPending: { mode: 2, hours: 120 }, ready: true, readyAt: 12.5, rz: { to: 'acct-b0002', at: 99.5 }, fg: 1, voteAt: -3,
  dd: { k: 'world:9,4', x: 1, y: 2, z: 3, fy: 4, at: 5.5 }, tv: { x: 9000 - 900, y: -50, o: 7, at: 1.5, go: 2.5 },
  fx: [{ i: 3, r: 12.7, n: 'Shield', d: 1 }, { i: 99, r: 1, n: 'x' }, { i: 4, r: 3, n: 'Heal  me' }], rs: 1,
  tw: { x: 10, y: 20, at: 1, go: 2, h: 3.4, sx: -5, sz: 6 }, ts: 4.5, nr: 1, lv: 12, cl: 30, ly: 3, rk: 'world:9,4',
  bq: [{ i: '123.-4.5.2.10', s: 1, c: 1, k: 3, a: 1, t: 77 }, { i: 'bad' }, { i: '1.2.3.0.1', k: 0 }],
  qk: [{ q: 'Q0C00Y00.txt', s: 'Foe#1', i: 4 }, { q: 'x', s: 'y', i: -1 }], tr: 1.5, td: 2.5,
  pg: { k: 'world:9,4', x: 1.234, y: 2.345, z: 3.456, at: 7.5, n: "Ser Bran's", e: 1 },
};
const DEST = { kind: 'exterior', pixel: { x: 300, y: 200 }, pos: [1, 2, 3], yaw: 0.5, pitch: 0 };
const ROOM = `owned:${'a'.repeat(32)}.${'b'.repeat(16)}`;
const GRANT = { g: 1, o: 'sock-0001', q: 'world:9,4', a: 'acct-b0001', k: 'enc', p: [300, 200], m: 5, l: 3, r: 0, n: 3, s: 77, e: 5, c: [-1, 2, -1], h: -1, x: 99 };

export const SEEDS = {
  validSocialAct: [{ k: 'party.leave' }, { k: 'friend.request', peer: 'peer-0001' }, { k: 'party.kick', acct: 'acct-0001', peer: 'peer-0001' }],
  validPartyPose: [FULL_POSE, { ...FULL_POSE, in: 2, bk: 131590, ins: `interior:m206728581.131590.i${'a'.repeat(16)}.${'b'.repeat(8)}` }, { ...POSE, in: 1, rk: 'dungeon:m12.m.c2' }, { ...POSE, rk: `${ROOM}:5.6` }, { ...POSE, loc: 7, px: -9000.5 }],
  validTravellerMark: [{ px: 300, py: 200, fx: 1, fy: 2, h: 3, m: 3, tv: 1 }, { px: -8000, py: 8000, fx: 0, fy: 255, h: 255, m: 0 }],
  validTravWords: [
    { p: { px: 300, py: 200, fx: 1, fy: 2, h: 3, m: 0 }, bd: [['b1.2.3', 300 * 32768, (499 - 200) * 32768, 1], ['b-1.-2.4', 0, 0, 2]], sr: [['r5.6.7', 0, 0, 2]] },
    { p: { px: 300, py: 200, fx: 1, fy: 2, h: 3, m: 0 }, bd: [], sr: [['r5.6.7', 310 * 32768, 0, 1]] },
    { p: { px: -20, py: 600, fx: 1, fy: 2, h: 3, m: 1 }, sr: [['r-1.-2.3', -19 * 32768, (499 - 604) * 32768 + 5, 1], ['r9.9.9', 0, 0, 2]] },
    { p: { px: 300, py: 200, fx: 1, fy: 2, h: 3, m: 2 }, bd: null, sr: null },
    { p: { px: 300, py: 200, fx: 1, fy: 2, h: 3, m: 2 }, bd: [['b1.1.1', 0, 0, 2], ['b1.1.2', 0, 0, 2], ['b1.1.3', 0, 0, 2]] },
  ],
  amapBody: [{ k: '-1/Castle Daggerfall', r: ['1:2', 'act:3:4', '1:2'] }, { k: '61/Ruins of Ébonhold', r: ['99999:1234567890'] }],
  hubHopOf: [
    { t: 'hub', key: 'chat:world' }, { t: 'hub', key: 'chat:world.15' }, { t: 'hub', key: 'chat:world.16' }, { t: 'hub', key: 'chat:world.05' },
    { t: 'hub', key: 'chat:region.61.3' }, { t: 'hub', key: 'chat:region.62.0' }, { t: 'hub', key: 'chat:region.70' }, { t: 'hub', key: 'chat:region.71' },
    { t: 'hub', key: ['chat:world.1'] }, { t: 'hub', key: 'chat:region.0.0' }, { t: 'hub', key: 'chat:region.9.4' }, { t: 'hub', key: 'chat:world.0' }, { t: 'hub', key: 'chat:region.0' }, { t: 'hub', key: 'chat:region.61.0' },
  ],
  validStaffEventOut: [{ k: 'ev', l: [{ id: 'abc123', rg: 17, loc: -1, px: -50, py: 9, nm: ' <b>Fete</b> ', ct: 1, mt: [1, 2, 1], n: 20, m: 5, b: 7, bs: 200, at: 5, ue: 0, eb: 1, by: 'Mac' }, { id: 'abc124', rg: 62, loc: -5, px: 1200, py: -40, mt: [3], n: 20, m: 20, b: 7, bs: 150, bh: 50, hp: 900, at: 5, ue: 6, fb: 2 }] }],
  validStaffTeleportIn: [
    { k: 'pull', nonce: 'n1', acct: 'acct-1', dest: { ...DEST, boat: { owner: 'acct-1', slot: 2, uid: 9, local: [1, 2, 3] } } },
    { k: 'pull', nonce: 'n1', name: '  Bran ', dest: { ...DEST, kind: 'dungeon', mapId: 5, locationKey: 'dungeon:5', ins: `${'a'.repeat(16)}.${'b'.repeat(8)}` } },
    { k: 'answer', ticket: 't1', dest: { ...DEST, kind: 'interior', layout: 'beautiful-villages@1.2.3+beautiful-cities@4.5.6', door: { blockIndex: 1, recordIndex: 2, doorIndex: 3, buildingKey: 6 }, privateRoom: `${ROOM}:5.6` } },
    { k: 'answer', ticket: 't1', dest: { ...DEST, kind: 'interior', sailingCabin: { v: 1, uid: 9, hull: 3, origin: [1, 2, 3], deck: [4, 5, 6], yaw: 1 }, privateRoom: `${ROOM}:boat.9`, cabinOwner: 'acct-1' } },
    { k: 'answer', ticket: 't1', dest: { ...DEST, kind: 'gate', gate: { day: 100000005, px: 1200, py: -40, spot: [1, 2], near: 'Stros M\'Kai', c: 3 } } },
    { k: 'answer', ticket: 't1', dest: { ...DEST, kind: 'abyss', abyss: { PitMapX: 1, PitMapY: 2, TemplateMapX: 3, TemplateMapY: 4, TemplateRegionIndex: 5, TemplateLocationIndex: 6, ReturnWorldX: 7, ReturnWorldZ: 8, ReturnPitDepth: 9, HasReturnPitDepth: true, DungeonName: 'The Pit' } } },
    { k: 'landed', ticket: 't1', no: 'busy' },
  ],
  validStaffTeleportOut: [{ k: 'result', nonce: 'n1', id: 'peer-1', name: ' Bran', acct: 'acct-1', via: 'note', note: POSE, ag: 4 }, { k: 'result', nonce: 'n1', id: 'peer-1', name: 'Bran', pulled: 1 }],
  validFollowOut: [
    { t: 'fol', k: 'on', sub: 'acct-b0001' }, { t: 'fol', k: 'note', sub: 'acct-b0001', p: POSE, ag: 3 },
    { t: 'fol', k: 'in', sub: 'acct-b0001', room: 'world:9,4', ly: 2, id: 'peer-0001' }, { t: 'fol', k: 'out', sub: 'acct-b0001', room: 'dungeon:m12' },
    { t: 'fol', k: 'in', sub: 'acct-b0001', room: `${ROOM}:5.6` }, { t: 'fol', k: 'in', sub: 'acct-b0001', room: `caravan:${'c'.repeat(24)}` },
    { t: 'fol', k: 'in', sub: 'acct-b0001', room: `interior:m5.6.i${'a'.repeat(16)}.${'b'.repeat(8)}` },
  ],
  validGrantOut: [
    { k: 'ok', id: 2, gm: 'enforce', gr: GRANT }, { k: 'heir', id: 3, gm: 'off', gr: { ...GRANT, h: 2, sg: 'A'.repeat(86) } },
    { k: 'carry', id: 4, grs: [GRANT, null] }, { k: 'renew', id: 5, grs: [GRANT] }, { k: 'no', id: 6, r: 'cell', gm: 'measure' },
  ],
  readWatchReceipt: [
    sealed('k1', WATCH), sealed('k1', WATCH, ''), sealed('k1', { ...WATCH, x: -8000, y: 8000, extra: 1.5 }), sealed('k1', { ...WATCH, x: 100, y: -3000 }),
    sealed('k1', { ...WATCH, e: WATCH.i + 172800 }), sealed('k1', { ...WATCH, n: 1 }), `﻿${sealed('k1', WATCH)}`,
    `k1.${Buffer.from(`﻿${JSON.stringify(WATCH)}`).toString('base64url')}.x`, sealed('k1', { ...WATCH, c: 0 }), sealed('k1', { ...WATCH, s: 'acct-b0002' }),
  ],
  readMaulProof: [
    sealed('o1', MAUL), sealed('o1', MAUL, ''), sealed('o1', { ...MAUL, e: MAUL.i + 3600 }), sealed('o1', { ...MAUL, x: 1 }), sealed('o1', { ...MAUL, n: 'fedcba9876543210' }),
    sealed('o1', { ...MAUL, i: 0, e: 1 }), sealed('o1', { ...MAUL, s: 'acct-b0002' }), sealed('o1', { e: MAUL.e, i: MAUL.i, n: MAUL.n, s: MAUL.s }),
  ],
};
