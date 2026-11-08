// The moderator who staged a toybox event earns nothing from it. The account service names their account on the event
// (`nr`, server-account/src/devEvents.js); the hub keeps it and tells it to no game (server/src/staffEvents.js); an
// invasion's earners leave it out, so it takes no receipt and no place on the board (staffEventLaw.js staffEventEarned);
// a called dragon's cell signs it no receipt, and the hub signs it no party share (server/src/dragonFights.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as Law from '../../src/net/dragon/dragonLaw.js';
import { cellRoomOfWire, SOCIAL_ROOM, DRAGON_RC_PREFIX } from '../../src/net/wire.js';
import { DRAGON_TICK_MS } from '../../src/net/dragon/dragonBrain.js';
import { readDragonReceipt } from '../../src/net/dragon/dragonReceipt.js';
import { ID_RE } from '../../src/net/identityToken.js';
import { toyboxStaffEvent } from '../../src/net/staffEvent/toyboxEvent.js';
import {
  validStaffEvent, staffEventFault, staffEventForGame, staffEventEarned, staffEventBoard, TB_UNREWARDED_RE,
} from '../../src/net/staffEvent/staffEventLaw.js';
import { takeStaffEventOrder } from '../../server/src/staffEvents.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { RELAY_KEY } from '../dragonOmen.mjs';

const AT = 1_800_000_000_000;
const BAY = { rg: 17, loc: 0, px: 207, py: 213, nm: 'Daggerfall', ct: 1 };
const PAST = { rg: 64, loc: -1000123, px: 1450, py: -220, nm: 'Mournhold', ct: 1 };
const words = (ws, k) => ws.sent.filter((m) => m.t === 'dragon' && (!k || m.k === k));

test('UNREWARDED law: a toybox event keeps the account, a bad one is refused, a game hears none; the earners leave it out and the next fighter is first (mutants: the account dropped; a bad one taken; the account kept as an earner)', () => {
  assert.equal(TB_UNREWARDED_RE.source, ID_RE.source, 'the account shape is the identity token\'s');
  const { ev } = /** @type {any} */ (toyboxStaffEvent({ kind: 'invasion', place: PAST, family: 'orcs', id: 'nr12cd34ef', at: AT, by: 'Moira', unrewarded: 'acct-mod-0001' }));
  assert.equal(validStaffEvent(ev)?.nr, 'acct-mod-0001', 'past the Bay too');
  assert.equal(staffEventFault({ ...ev, nr: 'bad account!' }), 'staffer');
  assert.equal('nr' in /** @type {any} */ (validStaffEvent({ ...ev, tb: 0, fm: 0, go: undefined })), false, 'a plain staff event carries none');
  assert.equal('nr' in staffEventForGame(/** @type {any} */ (validStaffEvent(ev))), false);
  const led = /** @type {any} */ ({
    id: ev.id, kb: 'acct-mod-0001',
    a: {
      'acct-mod-0001': { nm: 'Moira', n: 0, s: 1, last: 0, h: 40 },
      'acct-ann-0001': { nm: 'Ann', n: 0, s: 1, last: 0, h: 9 },
    },
  });
  assert.deepEqual(staffEventEarned(led, ev).map((x) => [x.acct, x.rank]), [['acct-ann-0001', 1]]);
  assert.deepEqual(staffEventBoard(led, ev).map((row) => row[0]), ['Ann']);
  assert.deepEqual(staffEventEarned(led, { ...ev, nr: undefined }).map((x) => x.acct), ['acct-mod-0001', 'acct-ann-0001'], 'a developer\'s event: everyone');
});

/** A called dragon of a moderator's (peer-0001) at its city, fought by them, Ann (peer-0002, who deals) and Cat
 *  (peer-0003), one party; `modDeals` whether the moderator dealt enough to earn, else they and Cat earn nothing and are
 *  the hub's party share. Answers what each was paid. */
async function calledFall(modDeals) {
  const { ev } = /** @type {any} */ (toyboxStaffEvent({ kind: 'dragon', place: BAY, id: 'dm12cd34ef', at: AT, by: 'Moira', unrewarded: 'acct-peer-0001' }));
  const o = Law.dragonCalledOf(ev), S = Law.pixelCentreNative(BAY.px, BAY.py);
  const realNow = Date.now;
  let clock = ev.go + 30_000;
  try {
    Date.now = () => clock;
    const world = fakeRooms({ now: () => clock });
    const room = (key) => { const r = world.room(key); r.env.GATE_SIGNING_KEY = RELAY_KEY.pkcs8; return r; };
    const hub = room(SOCIAL_ROOM);
    assert.equal((await takeStaffEventOrder(hub.room, { o: 'sevent', s: 'acct', op: 'start', ev }, clock)).ok, true);
    const party = ['acct-peer-0001', 'acct-peer-0002', 'acct-peer-0003'];
    for (const id of party) await hub.room._putAcct(id, { ...((await hub.room._acct(id)) ?? {}), name: id, party: 'pty-a' });
    await hub.room._putParty({ id: 'pty-a', leader: 'acct-peer-0002', members: party, invites: [], away: {}, at: clock });
    const r = room(cellRoomOfWire(S.sx, S.sz)), mod = r.connect(), ann = r.connect(), cat = r.connect();
    const near = { x: S.sx + 40 * Law.DRAGON_NATIVE_PER_M, y: 0, z: S.sz, yaw: 0, pitch: 0 };
    await r.hello(mod, 'peer-0001', near);
    await r.hello(ann, 'peer-0002', near);
    await r.hello(cat, 'peer-0003', near);
    const inWord = { t: 'dragon', k: 'in', w: o.w, bv: Law.DRAGON_BRAIN_V, lv: 20, sx: S.sx, sz: S.sz, ev: ev.id };
    for (const ws of [mod, ann, cat]) await r.raw(ws, JSON.stringify(inWord));
    const f = r.room._dg.fights.get(Law.dragonFightId(o.w, S.sx, S.sz));
    assert.equal(f?.nr, 'acct-peer-0001', 'the fight keeps whose event it is');
    clock += DRAGON_TICK_MS; if (r.alarm.at != null && clock >= r.alarm.at) await r.fire();
    f.hp = 5;
    f.liveMs = 1e9;
    for (const sub of party) { f.players[sub].dealt = 0; f.players[sub].stoodMs = 0; }
    f.players['acct-peer-0002'].dealt = 1000;
    if (modDeals) f.players['acct-peer-0001'].dealt = 1000;
    await r.raw(ann, JSON.stringify({ t: 'dragon', k: 'hit', d: 40, r: 1 }));
    const kept = (id) => readDragonReceipt(hub.store.get(`${DRAGON_RC_PREFIX}${id}`)?.l?.[0]?.r);
    return {
      ann: readDragonReceipt(words(ann, 'rcpt')[0]?.r)?.s ?? null,
      modWords: words(mod, 'rcpt').length,
      modCell: Object.keys(f.rc ?? {}).includes('acct-peer-0001'),
      mod: kept('acct-peer-0001'),
      cat: kept('acct-peer-0003') ? [kept('acct-peer-0003').s, kept('acct-peer-0003').x] : null,
    };
  } finally { Date.now = realNow; }
}

test('UNREWARDED relay: a called dragon staged by a moderator who dealt - its fall signs no receipt for them, one for the fighter beside them (mutants: the cell pays them; the fight never told whose it is)', async () => {
  const paid = await calledFall(true);
  assert.equal(paid.ann, 'acct-peer-0002', 'the fighter is paid');
  assert.deepEqual([paid.modWords, paid.modCell, paid.mod], [0, false, null], 'the moderator is not');
});

test('UNREWARDED relay: a moderator who only stood is the party share the fall tells the hub - passed by, while a party-mate who stood is shared the kill (mutants: the account not told the hub; the share pays them)', async () => {
  const paid = await calledFall(false);
  assert.equal(paid.ann, 'acct-peer-0002');
  assert.deepEqual(paid.cat, ['acct-peer-0003', 'stood'], 'a party-mate is shared the kill');
  assert.equal(paid.mod, null, 'the moderator is shared nothing');
});
