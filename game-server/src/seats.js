// A seat: one player in one room, once the main thread believes its hello. The same code holds a
// seat whether its room lives in the server's own process or on a room worker (roomWorker.js), so
// a seat behaves alike in both. A seat reaches its socket only through `conn`: `send(frame)` takes
// any frame, `close(code, why)` ends it, and `open()` says whether the socket still stands.
import { SIM_TICK_HZ } from '../../src/sim/index.js';
import { isStaff } from '../../src/net/staffCommands.js';
import { readGsAllyBlow, readGsFoeCast, readGsCharge } from '../../src/net/gsWire.js';
import { readGsNamed } from '../../src/net/gsWire.js';
import { readInputBatch, readGsHit, readGsRest, readGsStand, readGsLed, readGsSwing, readGsFate, readGsGone, readGsShot, readGsCast, readGsGift, readGsReflect, readGsClaim, readGsVit, readGsStaff, readGsPick, readGsFilesDiffer, ACT_RECORDS_MAX, CLOSE_NO_WALLS } from '../../src/net/gsWire.js';
import { readStandGrant } from '../../src/net/standGrant.js';
import { whoIdOf } from '../../src/net/wire.js';
import { MovementShadow } from './shadow.js';
import { FieldBody } from './fieldBody.js';
import { PlaceCauses, GRANT_MS } from './placeCause.js';
import { SeatTrail } from './seatLag.js';
import { interiorKeyParts } from './interiors.js';
import { boundStats, readSeatStats } from './character.js';
import { unreadStats, holdUnread } from './seatUnread.js';
import { RoomFoes } from './foes.js';
import { sheetOpened } from './spells.js';
import { standLootSeat } from './loot.js';
import { fileMarksOf } from './levels.js';
import { standSheet, sheetLevel } from './sheet.js';
import { openSeatEvents, tallyMotion, sendUses, seatJoined, seatLeft, carryLetGo } from './seatEvents.js';
import { mintSeatNonce } from '../../src/net/realm/ownSeats.js';
import { picksOf, pickCount } from './seatPicks.js';
import { deedFrame } from './seatDeeds.js';
import { readGsDeed } from '../../src/net/gsDeedLaw.js';
import { welcomeFailed } from './threadFaults.js';
import { answerOut } from './seatOut.js';
import { openPassGate, holdUnpassed } from './seatPassGate.js';
import { wearAct, wearPump, wearWelcomed, wearLeft, kitTold } from './seatWear.js';
import { readGsWear } from '../../src/net/gsWear.js';
import { rereadSeat } from './seatReread.js';
import { parkVitals, letVitalsGo } from './vitalsCarry.js';
import { exerted } from './poolDue.js';
import { readGsPull } from '../../src/net/gsWire.js';
import { staffPulls, pulledHere } from './staffPull.js';
import { tripFrame, tripPace, onTripLine } from './seatTrip.js';
import { tell, tellError, measureOn } from './measure.js';
import { noteVisitEnded } from './balanceLog.js';
import { swingWatchEnded } from './swingWatch.js';
import { zoneAsked } from './seatZones.js';
import { gemWordHeard } from './seatGems.js';
import { readGemWord } from '../../src/net/gemWire.js';

export const CLOSE_BAD_HELLO = 4001;
export const CLOSE_BAD_FRAME = 4002;
/** A frame that threw is logged at most once this often, with the count since the last line. */
export const THROWN_LOG_MS = 10_000;

/** The home a building room's key names, as the account service keys homes. */
function homeOf(roomKey) {
  const parts = interiorKeyParts(roomKey);
  return parts && { mapId: parts.mapId, buildingKey: (parts.x << 16) | (parts.y << 8) | parts.record };
}

/** A dungeon level the server can run foes in: one it laid out from the game's files. */
const foesCanStand = (level) => !!(level?.dungeon?.blocks && level.location && level.bytes);

/**
 * Seats a believed hello in `rooms` and welcomes it once the room's level and the player's record
 * are read. The seat is returned at once, so frames that come meanwhile find it; they go unread
 * until its shadow stands. `who` is the token's claims, `hello` the hello frame itself. The hello's
 * `id` names the seat in the foes stream until an `id` frame renews it (renewSeatId), unless another
 * seat of the room answers to it. With the relay's key it is the id the relay's pass vouched for.
 * @param {{ rooms: import('./rooms.js').RoomTable, conn: { send: (f: object) => void, close: (code: number, why: string) => void, open: () => boolean },
 *   roomKey: string, who: { s: string, n: string, rc?: number, ci?: string, lv?: number, cl?: number, wa?: [number, 0|1] }, hello: { tok: string, stats?: any, id?: string, sheet?: any, vt?: number },
 *   seatOf?: ((tok: string, ci: string|null, home: object|null, nonce?: string|null, account?: string|null) => Promise<any>)|null, log: (line: string) => void, clock: () => number,
 *   enforce?: boolean, foes?: boolean, vitals?: string, feel?: import('./seatFeel.js').ThreadFeel|null,
 *   passOpen?: ((pass: unknown, who: object, room: string) => Promise<string|null>)|null }} deps `enforce` makes the seat's shadow correct what it flags, and the welcome says so.
 *   `foes` makes the server run a dungeon's foes, and the welcome says so. A hello that reports its health (`vt`) has it
 *   counted there (seatVitals.js), in the `vitals` mode; under `enforce` one that does not is seated without the foes.
 *   `feel` is the thread's tally of what its seats feel (seatFeel.js), which sees every frame the seat is sent.
 *   `passOpen` reads an `id` frame's pass (seatPass.js); with none, the frame's id is the client's word.
 */
export function seatPlayer({ rooms, conn, roomKey, who, hello, seatOf = null, log, clock, enforce = false, foes = false, vitals = 'measure', foeSpells = 'page', heldSwings = 'page', rise = 'log', bank = 'on', spawnGrants = null, feel = null, passOpen = null }) {
  const own = feel?.seat(clock) ?? null;
  const send = own
    ? (frame) => {
        own.sent(frame);
        return conn.send(frame);
      }
    : conn.send;
  const seat = { account: who.s, name: who.n, staff: isStaff(who.g), send, close: conn.close, shadow: null, roomKey, left: false, rid: whoIdOf(hello), sheet: null, arms: who.wa ?? null, ci: who.rc === 1 ? (who.ci ?? null) : null, signedLevel: sheetLevel(who), log, feel: own, passOf: passOpen ? (pass) => passOpen(pass, who, roomKey) : null, idAsked: 0, nonce: mintSeatNonce() };
  // its token's glyphs: a staff pull is an Admin's or the Shadow Fang's alone (staffPull.js)
  seat.glyphs = Array.isArray(who.g) ? who.g : [];
  // with the relay's key the seat is in the fight only once a pass for this room opens (seatPassGate.js)
  openPassGate(seat, clock);
  // What the seat's character does that the server sees goes to its home, when the table sends events.
  openSeatEvents(seat, rooms.onEvent, rooms.carries);
  const room = rooms.join(roomKey, seat);
  // Asked once the room holds the seat: joining put out an older seat of the same account, whose id this one keeps.
  if (seat.rid && !ridFree(room, seat, seat.rid)) {
    log(`seat: ${seat.name} in ${roomKey} named ${seat.rid}, which another seat answers to: named nobody`);
    seat.rid = null;
  }
  const home = homeOf(roomKey);
  seat.welcomed = Promise.all([room.ready, seatOf ? seatOf(hello.tok, who.rc === 1 ? who.ci : null, home, seat.nonce, who.s) : null]).then(([, read]) => {
    if (!conn.open()) return;
    // A room with no walls checks nothing, so it is no room to stand in.
    if (!room.level) {
      rooms.leave(roomKey, seat, clock());
      seat.left = true;
      return conn.close(CLOSE_NO_WALLS, 'no walls for this room');
    }
    if (read?.hidden && home) room.level?.standHidden?.(read.hidden);
    const { stats, over } = boundStats(readSeatStats(hello.stats), read?.record ?? null);
    // no claim stands: a seat the server reads records for but has none of moves on the stock body's (seatUnread.js)
    if (seatOf && !read?.record) unreadStats(stats, readSeatStats(hello.stats), over);
    if (over.length) log(`stats: ${seat.name} claimed past the record: ${over.join(', ')}`);
    const report = (flag) => {
      log(`shadow: ${seat.name} in ${roomKey} ${flag.why} ${flag.metres} m at ${flag.at.join(',')}`);
      seat.send({ t: 'flag', ...flag });
      tell('move', flag.why, seat, { m: flag.metres });
    };
    // a fix the shadow sends puts the body back: counted for the staff's measure where one is kept
    const fixed = !measureOn()
      ? seat.send
      : (frame) => {
          if (frame.t === 'fix') tell('move', 'put-back', seat, { why: frame.why });
          return seat.send(frame);
        };
    // Its trail keeps where its body stood lately, for a foe's landing judged as the seat saw it (windups.js).
    seat.trail = new SeatTrail();
    const moved = seat.events ? (m, dt) => tallyMotion(seat, m, dt) : null;
    // A lock picked from a body the server stands counts Lockpicking once a character in the room (seatPicks.js).
    const lot = picksOf(room, seat);
    const picked = seat.events ? pickCount(room, seat, lot) : null;
    // A room with no walls replays no steps: the body is where its page says, at the open world's pace (fieldBody.js).
    seat.shadow = room.level.field
      ? new FieldBody({ level: room.level, clock, trail: seat.trail })
      : new MovementShadow({ level: room.level, stats, report, enforce, send: fixed, clock, trail: seat.trail, moved, picked, lot });
    // a body is held to its character's own pace, on the sheet the seat stands now: a cell's every step, a walled
    // room's free batches (fieldBody.js fieldMps, shadow.js freePaceOf)
    seat.shadow.sheetOf = () => seat.sheet;
    // a cell's steps owe the fatigue its page's band charges, as a replayed body's do (poolDue.js)
    if (seat.shadow instanceof FieldBody) seat.shadow.exerted = (m, dt) => exerted(seat, m, dt);
    // a journey's pace counts only while one the server let go runs, a placement on its line is its step, and another
    // seat of the room may carry the body (seatTrip.js)
    if (seat.shadow instanceof FieldBody) Object.assign(seat.shadow, { tripOf: (atMs, from, to) => tripPace(seat, room, atMs, from, to), tripOn: (atMs, to) => onTripLine(seat, atMs, to), peersOf: () => room.players.values() });
    // what explains a long placement of the body here (placeCause.js): the room's spots, its save, where it stood
    if (seat.shadow instanceof MovementShadow || seat.shadow instanceof FieldBody) seat.shadow.causes = new PlaceCauses({ level: room.level, room: roomKey, carry: seat.events?.carry ?? null, sheet: read?.record?.sheet ?? null, staff: seat.staff });
    if (seat.shadow instanceof MovementShadow || seat.shadow instanceof FieldBody) seat.shadow.said = (line) => log(`shadow: ${seat.name} in ${roomKey} ${line}`);
    // a cell's body held to its pace, or placed with no cause, is a flag as a walled room's is
    if (seat.shadow instanceof FieldBody && measureOn()) seat.shadow.flagged = (why, metres) => tell('move', why, seat, { m: metres });
    // a dead count's respawn lands at its temple or town, which in the open may stand in the same cell
    if (seat.shadow instanceof FieldBody) seat.shadow.causes.fallen = (atMs) => seat.vitals?.dead === true || atMs - (seat.vitals?.roseMs ?? -Infinity) <= GRANT_MS;
    // a staff member in this room who pulls this player lets its body land at the member's feet
    pulledHere(room, seat, clock());
    // the server's hold on a paralysed seat (seatMagic.js): past the hold's grace its replayed frames carry no input
    seat.shadow.held = (atMs) => room.foes?.spells?.magic?.stilled(seat, atMs) === true;
    standSheet(seat, { who, hello, read, log });
    seatJoined(seat);
    read?.late?.then(() => seatJoined(seat));
    const level = room.level;
    if (foes && foesCanStand(level)) {
      room.foes ??= new RoomFoes({ level, log, spawnGrants, onGrant: (grant) => rooms.onGrant?.(grant), kept: room.kept, vitals, foeSpells, heldSwings, rise, bank, askLead: room.askLead });
      // The seat's level rolls its rest's encounter, as the player's own rest rolls it.
      seat.level = read?.record?.level ?? sheetLevel(who);
      // A Spell Reflection the record saved runs its rounds from the welcome on.
      sheetOpened(seat.sheet, clock());
      standLootSeat(seat, { who, read, asked: !!seatOf });
      room.foes.stand(seat.level, seat).catch((e) => log(`foes: ${roomKey} did not stand: ${e?.message ?? e}`));
      room.foes.owed = true;
      room.foes.vitals?.join(seat, { vt: hello.vt === 1, signed: sheetLevel(who) }, clock());
      // A seat out of the fight counts no uses: dead under enforce, or seated without a count (seatVitals.js out).
      if (seat.events) seat.events.out = () => room.foes?.vitals?.out(seat) === true;
    }
    const served = !!room.foes && !seat.unserved;
    // a room that counts nothing of the seat lets its carried count go: its page is its own there (vitalsCarry.js)
    if (!served) letVitalsGo(seat);
    const vt = served && hello.vt === 1 ? { vt: 1 } : {};
    seat.send({ t: 'welcome', room: roomKey, id: seat.rid ?? null, hz: SIM_TICK_HZ, tick: room.tick, built: !!(level?.dungeon || level?.interior), stats, rt: 1, ...(level?.field ? { led: 1 } : {}), ...(enforce ? { enforce: true } : {}), ...(served ? { foes: true, loot: room.foes.key, ...(seat.lootServed ? { lb: 1 } : {}), ...vt } : {}) });
    if (served) room.foes.loot?.welcome(seat);
    // the seat's record read again: when a set it wears names a piece its copy lacks (seatWear.js), and a moment after a
    // take refused for its weight (lootCarry.js)
    seat.rereadRecord = seatOf ? () => rereadSeat(seat, seat.nonce, { seatOf, clock }) : null;
    // what the seat wears is the server's from here: its page tells each set, the room is told what it wears (seatWear.js)
    wearWelcomed(seat, { clock, reread: seat.rereadRecord, room });
    // the wards the server judged in the room the character left stand in this one (seatMagic.js)
    if (served) room.foes.spells?.magic?.arrive(seat, room.foes.wallMs(), clock());
    if (served) room.foes.spells?.magic?.welcomed(seat);
    // and waits on its record, asked again a few times, out of the fight and the loot where the server runs the foes
    const ci = who.rc === 1 ? (who.ci ?? null) : null;
    const rejoin = () => room.foes?.vitals?.join(seat, { vt: hello.vt === 1, signed: sheetLevel(who) }, clock());
    if (seatOf) holdUnread(seat, { read, ci, served, again: () => seatOf(hello.tok, ci, home, seat.nonce, who.s), claim: readSeatStats(hello.stats), rejoin, log });
    holdUnpassed(seat, clock, log);
    // The marks of the files this room was built from: a page whose copies differ says so (`gfx`, below).
    const marks = fileMarksOf(level?.arena2);
    if (marks?.length) seat.send({ t: 'files', gf: marks });
  });
  // A welcome that rejects ends this seat alone: unheard, it would end the thread and every seat on it.
  seat.welcomed = seat.welcomed.catch((e) => welcomeFailed(seat, conn, e, log));
  return seat;
}

/** Whether no seat of `room` but `seat` answers to relay id `rid`. */
function ridFree(room, seat, rid) {
  for (const other of room?.players.values() ?? []) if (other !== seat && other.rid === rid) return false;
  return true;
}

/**
 * The seat takes relay id `rid`, unless another seat of the room answers to it, so no seat takes another player's
 * name in the foes stream. Answers whether the seat took it.
 */
export function renewRid(room, seat, rid) {
  if (!ridFree(room, seat, rid)) return false;
  seat.rid = rid;
  return true;
}

/**
 * An `id` frame: the player's relay id changed while the seat stands, or the relay's pass for it came after the
 * hello. Without the relay's key the id is the client's word, as the hello's was. With it the id stands only on the
 * relay's pass for it. The seat is answered with the id it answers to now and whether it took this one. A later
 * frame's answer replaces an earlier one still being read.
 */
export function renewSeatId(rooms, seat, rid, pass) {
  const asked = (seat.idAsked = (seat.idAsked ?? 0) + 1);
  const settle = (vouched) => {
    if (seat.left || asked !== seat.idAsked) return;
    const took = vouched && renewRid(rooms.get(seat.roomKey), seat, rid);
    seat.send({ t: 'id', id: seat.rid ?? null, ok: took ? 1 : 0 });
    // the others of the room know the seat by its id now: they are told what it wears
    if (took) kitTold(seat);
  };
  if (!seat.passOf) return settle(true);
  seat.passOf(pass).then(
    (id) => settle(id === rid),
    () => settle(false),
  );
  return undefined;
}

const thrown = { n: 0, at: -Infinity };

/** The seat's room's foes, or null where the room holds the seat out of the fight (seatVitals.js) for a frame of `kind`. */
function foesFor(rooms, seat, kind) {
  const foes = rooms.get(seat.roomKey)?.foes;
  return foes && !foes.vitals?.refuses(seat, kind) ? foes : null;
}

/**
 * One frame a seated socket sent, as its text. A malformed one closes the socket. A frame whose handling throws
 * closes that seat's socket alone, and the thread goes on for every other seat.
 */
export function seatFrame(rooms, seat, text) {
  const startedAt = seat.feel ? seat.feel.clock() : 0;
  try {
    const out = readFrame(rooms, seat, text);
    seat.feel?.judged(startedAt);
    rooms.get(seat.roomKey)?.answer?.();
    return out;
  } catch (e) {
    thrown.n++;
    tellError('frame', e, seat.roomKey);
    const now = Date.now();
    if (now - thrown.at >= THROWN_LOG_MS) {
      (seat.log ?? console.log)(`frame: ${thrown.n} threw, the last from ${seat.name} in ${seat.roomKey}: ${e?.stack ?? e}`);
      thrown.at = now;
      thrown.n = 0;
    }
    seat.close(CLOSE_BAD_FRAME, 'frame threw');
    return undefined;
  }
}

function readFrame(rooms, seat, text) {
  let m = null;
  try {
    m = JSON.parse(text);
  } catch {
    m = null;
  }
  if (!m || typeof m !== 'object') return seat.close(CLOSE_BAD_HELLO, 'not a frame');
  if (seat.left) return undefined;
  seat.feel?.arrived(m.t);
  // a seat out of the fight is answered each kind's own refusal, where the kind has one (seatOut.js)
  if (answerOut(rooms, seat, m)) return undefined;
  // a journey's word is judged on what the server holds (seatTrip.js)
  if (m.t === 'trip') return tripFrame(rooms, seat, m) ? undefined : seat.close(CLOSE_BAD_FRAME, 'bad trip');
  if (m.t === 'act') {
    if (!Array.isArray(m.a) || m.a.length > ACT_RECORDS_MAX) return seat.close(CLOSE_BAD_FRAME, 'bad act');
    return seat.shadow?.act(m.a, rooms.get(seat.roomKey)?.players.size === 1);
  }
  if (m.t === 'pick') {
    const pick = readGsPick(m);
    if (!pick) return seat.close(CLOSE_BAD_FRAME, 'bad pick');
    return seat.shadow?.pick(pick);
  }
  if (m.t === 'id') {
    const rid = whoIdOf(m);
    if (!rid) return seat.close(CLOSE_BAD_FRAME, 'bad id');
    return renewSeatId(rooms, seat, rid, m.pass);
  }
  if (m.t === 'hit') {
    const hit = readGsHit(m);
    if (!hit) return seat.close(CLOSE_BAD_FRAME, 'bad hit');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'blow')?.hit(seat, hit);
  }
  if (m.t === 'ally') {
    const blow = readGsAllyBlow(m);
    if (!blow) return seat.close(CLOSE_BAD_FRAME, 'bad ally');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'ally')?.allies.blow(seat, blow);
  }
  if (m.t === 'fcast') {
    const cast = readGsFoeCast(m);
    if (!cast) return seat.close(CLOSE_BAD_FRAME, 'bad fcast');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'fcast')?.foeCast(seat, cast);
  }
  if (m.t === 'charge') {
    const charge = readGsCharge(m);
    if (!charge) return seat.close(CLOSE_BAD_FRAME, 'bad charge');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'charge')?.charge(seat, charge);
  }
  if (m.t === 'cast') {
    const cast = readGsCast(m);
    if (!cast) return seat.close(CLOSE_BAD_FRAME, 'bad cast');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'cast')?.spells.cast(seat, cast);
  }
  if (m.t === 'gift') {
    const gift = readGsGift(m);
    if (!gift) return seat.close(CLOSE_BAD_FRAME, 'bad gift');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'gift')?.spells.gift(seat, gift);
  }
  if (m.t === 'reflect') {
    const back = readGsReflect(m);
    if (!back) return seat.close(CLOSE_BAD_FRAME, 'bad reflect');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'reflect')?.spells.reflect(seat, back);
  }
  if (m.t === 'gem') {
    const word = readGemWord(m);
    if (!word) return seat.close(CLOSE_BAD_FRAME, 'bad gem');
    const foes = seat.shadow ? rooms.get(seat.roomKey)?.foes : null;
    if (!foes) return undefined;
    return word.e === 'technique' ? zoneAsked(foes, seat, word) : gemWordHeard(foes, seat, word);
  }
  if (m.t === 'shot') {
    const shot = readGsShot(m);
    if (!shot) return seat.close(CLOSE_BAD_FRAME, 'bad shot');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'shot')?.shots.loose(seat, shot);
  }
  if (m.t === 'rest') {
    const ask = readGsRest(m);
    if (!ask) return seat.close(CLOSE_BAD_FRAME, 'bad rest');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'rest')?.ask(seat, ask);
  }
  if (m.t === 'stand') {
    const ask = readGsStand(m);
    if (!ask) return seat.close(CLOSE_BAD_FRAME, 'bad stand');
    // the relay's grant its foe stands on, where the page showed one (src/net/standGrant.js)
    const grant = readStandGrant(m);
    if (grant) ask.grant = grant;
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'stand')?.askStand(seat, ask);
  }
  if (m.t === 'led') {
    const list = readGsLed(m);
    if (!list) return seat.close(CLOSE_BAD_FRAME, 'bad led');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.ledMoved(seat, list);
  }
  if (m.t === 'gone') {
    const gone = readGsGone(m);
    if (!gone) return seat.close(CLOSE_BAD_FRAME, 'bad gone');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.ledGone(seat, gone);
  }
  if (m.t === 'fate') {
    const fate = readGsFate(m);
    if (!fate) return seat.close(CLOSE_BAD_FRAME, 'bad fate');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.fate(seat, fate);
  }
  if (m.t === 'named') {
    const named = readGsNamed(m);
    if (!named) return seat.close(CLOSE_BAD_FRAME, 'bad named');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.named(seat, named);
  }
  if (m.t === 'swing') {
    const swing = readGsSwing(m);
    if (!swing) return seat.close(CLOSE_BAD_FRAME, 'bad swing');
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'swing')?.swing(seat, swing);
  }
  if (m.t === 'sneak') {
    if (!seat.shadow) return undefined;
    return foesFor(rooms, seat, 'sneak')?.sneak(seat);
  }
  // a pocket, a question's tone, a plea or a front door: rolled and counted here (seatDeeds.js)
  if (m.t === 'deed') {
    const deed = readGsDeed(m);
    if (!deed) return seat.close(CLOSE_BAD_FRAME, 'bad deed');
    return deedFrame(rooms, seat, deed);
  }
  if (m.t === 'claim') {
    const claim = readGsClaim(m);
    if (!claim) return seat.close(CLOSE_BAD_FRAME, 'bad claim');
    if (!seat.shadow) return undefined;
    // a seat out of the fight takes nothing from a body or a chest
    return foesFor(rooms, seat, 'claim')?.loot.claim(seat, claim);
  }
  if (m.t === 'staff') {
    const word = readGsStaff(m);
    if (!word) return seat.close(CLOSE_BAD_FRAME, 'bad staff');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.vitals?.staffWord(seat, word);
  }
  if (m.t === 'pull') {
    const ask = readGsPull(m);
    if (!ask) return seat.close(CLOSE_BAD_FRAME, 'bad pull');
    const room = seat.shadow ? rooms.get(seat.roomKey) : null;
    return room ? staffPulls(room, seat, ask, seat.shadow.nowMs) : undefined;
  }
  // its page laid a Recall's anchor: kept where the server believes the body stands, never where the page says
  if (m.t === 'mark') return seat.shadow?.anchored ? seat.shadow.causes?.mark(seat.shadow.motor.pos) : undefined;
  if (m.t === 'vit') {
    const vit = readGsVit(m);
    if (!vit) return seat.close(CLOSE_BAD_FRAME, 'bad vit');
    if (!seat.shadow) return undefined;
    return rooms.get(seat.roomKey)?.foes?.vitals?.report(seat, vit);
  }
  if (m.t === 'wear') {
    const wear = readGsWear(m);
    if (!wear) return seat.close(CLOSE_BAD_FRAME, 'bad wear');
    if (!seat.shadow) return undefined;
    return wearAct(seat, wear);
  }
  if (m.t === 'gfx') {
    const differ = readGsFilesDiffer(m);
    if (!differ) return seat.close(CLOSE_BAD_FRAME, 'bad gfx');
    if (!seat.filesTold) (seat.log ?? console.log)(`files: ${seat.name} in ${seat.roomKey} plays on game files that are not the server's: ${differ.join(', ')}`);
    seat.filesTold = true;
    return undefined;
  }
  if (m.t !== 'in') return undefined;
  const batch = readInputBatch(m);
  if (!batch) return seat.close(CLOSE_BAD_FRAME, 'bad input');
  // its steps say its page stands in the room: a count whose rise nothing explained is answered (seatVitals.js stayed)
  if (seat.vitals?.unrisenAt != null) rooms.get(seat.roomKey)?.foes?.vitals?.stayed(seat);
  // a worn set that waits on the record is judged again as the seat plays
  wearPump(seat);
  return seat.shadow?.push(batch);
}

/** A seat's socket closed: it leaves its room, and the log says how it was watched. */
export function seatLeave(rooms, seat, nowMs, log) {
  // a seat that never stood (no walls) left before; its carries still let it go
  if (seat.left) return carryLetGo(seat);
  seat.left = true;
  const foes = rooms.get(seat.roomKey)?.foes;
  // a led foe is its page's to move: with its seat gone it is nobody's
  foes?.ledLeft(seat, (rooms.get(seat.roomKey)?.players.size ?? 0) <= 1);
  // a cast still waiting on its record is judged now: the leave line counts it, and the count carries no heal it was refused
  foes?.spells?.waits?.left(seat, foes.nowMs);
  // the wards the server judged on the seat go with its character to the room it sits in next
  foes?.spells?.magic?.park(seat, foes.wallMs());
  // and so does its count: health, pools, death, what a foe's spell left on it and its timed guards (vitalsCarry.js)
  if (foes) parkVitals(foes, seat, foes.wallMs(), nowMs);
  rooms.leave(seat.roomKey, seat, nowMs);
  wearLeft(seat);
  sendUses(seat, nowMs, true);
  seatLeft(seat);
  if (seat.shadow?.level) log(`left: ${seat.name} from ${seat.roomKey}: ${seat.shadow.summary()}${foes ? `, ${foes.summary(seat)}` : ''}`);
  // a seat that fought here writes its visit's balance line (balanceLog.js) and how fast it swung (swingWatch.js)
  if (foes) {
    noteVisitEnded(foes, seat, foes.nowMs);
    swingWatchEnded(foes, seat);
  }
}
