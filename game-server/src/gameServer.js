// The game server: the process that becomes the authority. A player connects to /play, proves who they are with the
// identity token the relay already checks, and joins one room. Every room steps 20 times a second (tick.js). Run it
// with `node game-server/src/gameServer.js`. With ARENA2_PATH set it builds each dungeon's level from the game's files
// (levels.js); a room it cannot build reads its walls from game-server/places/, or from GS_PLACE_FILES when it is set. A
// realm character's stats come from its record, not the client: the save its home on the relay holds (GS_HOME_URL),
// else the account service's (GS_ACCOUNT_URL). GS_WORKERS room workers hold the rooms (pool.js), half the machine's
// threads unless it is set; GS_WORKERS=0 holds them all on this thread. GS_HOST names the one address to listen on.
// GS_JUDGE_KEY opens the judge of the realm acts on 127.0.0.1, with threads of its own (actJudge.js).
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { WebSocketServer } from 'ws';
import { verifyToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { RoomTable, roomAccepted, CharacterSeats } from './rooms.js';
import { startTicking, percentile, REPORT_MS } from './tick.js';
import { loadPlace, PLACES_DIR } from './places.js';
import { levelSourceFor } from './levels.js';
import { gsReachOf } from '../../src/net/gsReach.js';
import { createSeatSource } from './character.js';
import { seatPlayer, seatFrame, seatLeave, CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from './seats.js';
import { createRoomPool, defaultWorkers } from './pool.js';
import { noteLag, pingSeat, PONG_DEAD_MS } from './seatLag.js';
import { ThreadFeel, roundTripAnswer, ROUND_TRIPS_HZ } from './seatFeel.js';
import { take } from './bucket.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';
import { grantFeedFromEnv } from './grantFeed.js';
import { charactersFromEnv } from './live/characterHost.js';
import { homeFeedFromEnv, lootEventOf } from './homeFeed.js';
import { rereadSeat } from './seatReread.js';
import { VITALS_MODES, RISE_MODES, BANK_MODES } from './seatVitals.js';
import { FOE_SPELL_MODES } from './seatMagic.js';
import { HELD_SWING_MODES } from './ledFoes.js';
import { DECLARED_MODES, setDeclared } from './ledFoes.js';
import { spawnGrantsFromEnv } from './spawnGrant.js';
import { seatPassOf } from './seatPass.js';
import { kinAskerOf, pupilLost } from './seatKin.js';
import { seatWord } from './seatWords.js';
import { renownHearer } from './seatRenown.js';
import { whoIdOf } from '../../src/net/wire.js';
import { judgeFromEnv } from './actJudge.js';
import { lootRatesPullFromEnv, lootRatesPosts } from './lootRatesPull.js';
import { setLootRates } from '../../src/systems/loot/lootLevelGate.js';
import { socketFaults } from './socketFault.js';
import { faultLines, hearRejections, CLOSE_FAULT } from './threadFaults.js';
import { healthAsked, answerHealth } from './health.js';
import { openRoomMemory, prepareRoomMemory, memoryFromEnv } from './roomMemory.js';
import { readCarries, writeCarries } from './carryMemory.js';
import { carryIn, carryOut, carryKeyOf } from './seatEvents.js';
import { bossCarried } from './bossCarry.js';
import { createBossBlows } from './bossBlows.js';
import { journeyed } from './journeyCarry.js';
import { giftWaits } from './giftCarry.js';
import { pageGate } from './pageGate.js';
import { pageBuildOf, CLOSE_OLD_PAGE, OLD_PAGE_WORD } from '../../src/net/pageBuild.js';
import { staffMeasureFromEnv } from './metricsFeed.js';
import { roomMeterFor, threadReport } from './roomMeter.js';
import { tell } from './measure.js';

export { CLOSE_BAD_HELLO, CLOSE_BAD_FRAME };
export const DEFAULT_PORT = 8790;
export const HELLO_DEADLINE_MS = 5000;
export const FRAME_BYTES_MAX = 16 * 1024;
export const CLOSE_BAD_ROOM = 4003;

const { subtle } = globalThis.crypto;

/** Every room on this thread, one tick for all, as `join` hands seats to it. */
function createLocalRooms({ placeOf, seatOf, log, clock, reportMs, enforce, foes, vitals, foeSpells, heldSwings, rise, bank = 'on', spawnGrants, onGrant, onEvent, passOpen, kin = null, memoryDir = null, wall = Date.now, measure = null, onMeasure = null }) {
  // the rooms' memory on disk (roomMemory.js), as one worker's: read before any join
  const memory = memoryDir ? openRoomMemory({ dir: memoryDir, gen: prepareRoomMemory(memoryDir, { count: 1, slotOf: () => 0, now: wall, log }), index: 0, clock: wall, log }) : null;
  // under STAFF_METRICS each room's step is timed, and the report hands the rooms' times on (roomMeter.js)
  const meter = roomMeterFor(measure, clock);
  const rooms = new RoomTable({ placeOf, log, onGrant, onEvent, kin, memory, meter });
  for (const [key, kept] of memory?.keeps ?? []) rooms.offer(key, kept);
  // the carries the last stop kept, as a worker's join brings them (carryMemory.js)
  if (memoryDir) for (const [key, data] of readCarries(memoryDir, { log })) rooms.carries.set(key, carryIn(data));
  const feel = new ThreadFeel();
  const seats = new Set();
  const stopTicking = startTicking(rooms, (spent, late) => {
    if (meter) onMeasure?.(threadReport(meter, rooms, seats.size, spent, late), 0);
    log(`rooms ${rooms.size} ticks ${spent.length} p50 ${percentile(spent, 0.5).toFixed(2)} ms p99 ${percentile(spent, 0.99).toFixed(2)} ms`);
    const felt = feel.line('rooms', seats, reportMs);
    if (felt) log(felt);
  }, clock, { every: reportMs });
  return {
    rooms,
    /** The loot rates the rooms roll by, installed on this thread. @param {import('../../src/systems/loot/lootLevelGate.js').LootRates | null} rates */
    lootRates(rates) {
      setLootRates(rates);
    },
    join({ ws, room, who, hello }) {
      let seat = null;
      const send = (f) => {
        const text = JSON.stringify(f);
        if (seat?.feel) seat.feel.bytes += text.length;
        ws.send(text);
      };
      const conn = { send, close: (code, why) => ws.close(code, why), open: () => ws.readyState === ws.OPEN };
      seat = seatPlayer({ rooms, conn, roomKey: room, who, hello, spawnGrants, seatOf, log, clock, bank, enforce, foes, vitals, foeSpells, heldSwings, rise, feel, passOpen });
      seats.add(seat);
      const leave = () => {
        seats.delete(seat);
        seatLeave(rooms, seat, clock(), log);
      };
      return { frame: (text) => seatFrame(rooms, seat, text), leave, lag: (ms) => noteLag(seat, ms), reread: (nonce) => rereadSeat(seat, nonce, { seatOf, clock }), pupilLost: () => pupilLost(seat), word: (/** @type {any} */ w) => seatWord(rooms, seat, w) };
    },
    /** A journey the judge let go for realm character `ci`, noted on its carries for its next join (journeyCarry.js). */
    journeyed(ci, trip) {
      for (const [key, c] of rooms.carries) if (key.endsWith(`\n${ci}`)) journeyed(c, trip);
    },
    /** A gift the judge gave realm character `ci` while no seat of it was live, kept on its carries (giftCarry.js). */
    gifted(/** @type {string} */ ci, /** @type {any} */ gift) {
      let kept = false;
      for (const [key, c] of rooms.carries) if (key.endsWith(`\n${ci}`)) kept = giftWaits(c, gift) || kept;
      return kept;
    },
    /** A character's count in its carries, read or written by a boss's bridge while no live seat holds it (bossCarry.js). */
    bossVit(/** @type {string} */ s, /** @type {string} */ ci, /** @type {any} */ count = null) {
      const c = rooms.carries.get(carryKeyOf(s, ci));
      return bossCarried(c?.vit, !!c?.tally?.seat && !c.tally.seat.left, count);
    },
    close: () => {
      stopTicking();
      // what the rooms keep, written and synced as the stop leaves (roomMemory.js)
      memory?.close(rooms);
      if (memoryDir) writeCarries(memoryDir, [...rooms.carries].map(([key, c]) => [key, carryOut(c)]), { log });
    },
  };
}

/**
 * Starts a game server on `host` (every address when unset), resolving once it listens; `port` 0 picks a free one.
 * `nowMs` is the token clock, `clock` the tick's. `seatOf` reads a seat's record (character.js createSeatSource), else
 * the hello's stats stand. With `workers` above 0, room workers hold the rooms and read `setup` ({ arena2, places,
 * accountUrl }) for `placeOf` and `seatOf`. The welcome says `enforce` (each shadow corrects what it flags) and `foes`
 * (GS_FOES: the server runs each dungeon's foes, foes.js). `vitals` counts health and `rise` judges a rise in place
 * (seatVitals.js). `onGrant` takes each loot grant and `onEvent` each use, kill and death, here. Lines every `reportMs`.
 * With `setup.measure` on, `onMeasure` takes what each thread of rooms measured, with its report (measureKeep.js).
 */
export async function createGameServer({ port = DEFAULT_PORT, host = undefined, publicKey, nowMs = Date.now, clock = () => performance.now(), placeOf = (key) => loadPlace(PLACES_DIR, key), seatOf = null, log = console.log, workers = 0, setup = {}, reportMs = REPORT_MS, enforce = false, foes = false, vitals = 'measure', foeSpells = 'page', heldSwings = 'page', rise = 'log', bank = 'on', spawnGrants = null, onGrant = null, onEvent = null, onMeasure = null, passKey = null, live = null, wall = Date.now, build = null, lootRates = undefined }) {
  // `passKey` is GS_PASS_KEY, the relay's: with it a seat takes its relay id only from the relay's pass, and a token
  // opens one seat (seatPass.js).
  const pass = await seatPassOf(passKey);
  // GS_DECLARED rides the setup to each room worker, and is this thread's for the rooms it keeps itself
  setDeclared(setup.declared);
  const holder = workers > 0 ? createRoomPool({ count: workers, setup: { ...setup, enforce, foes, vitals, foeSpells, heldSwings, rise, passKey: pass ? passKey : null, spawnGrants, bank }, log, reportMs, onGrant, onEvent, onMeasure }) : createLocalRooms({ placeOf, seatOf, log, clock, reportMs, bank, enforce, foes, vitals, foeSpells, heldSwings, rise, onGrant, onEvent, passOpen: pass?.open ?? null, spawnGrants, kin: onEvent ? await kinAskerOf({ url: setup.homeUrl, secret: pass ? passKey : null, log }) : null, memoryDir: setup.memory ?? null, wall, measure: setup.measure ?? null, onMeasure });
  // the loot rates read before the server opens (lootRatesPull.js), installed before any seat can roll
  if (lootRates !== undefined) holder.lootRates(lootRates);
  const http = createServer((req, res) => {
    // this machine's own ask after its room workers (health.js); the world's is answered as any other path
    if (healthAsked(req)) return answerHealth(holder, res, build);
    res.writeHead(404).end();
  });
  const wss = new WebSocketServer({ server: http, path: '/play', maxPayload: FRAME_BYTES_MAX });
  const characters = new CharacterSeats();
  const hearFaults = socketFaults(log);
  const fault = faultLines(log, clock);
  // `build` is GS_BUILD: a page of another build is seated nowhere (pageGate.js)
  const pageOk = pageGate(build, log);

  wss.on('connection', (ws) => {
    let seat = null;
    /** The realm character this socket seats, once its hello is believed. */
    let ci = null;
    let stopLag = null;
    let helloHeard = false;
    let left = false;
    /** The reader of its page's renown orders, once its hello is believed (seatRenown.js). */
    let renown = null;
    /** The seat leaves once: at its close, or at once when a newer socket takes its character. */
    const leave = () => {
      if (left) return;
      left = true;
      seat?.leave();
    };
    /** Who the socket seats, for a fault's line. */
    let named = null;
    hearFaults(ws, () => named);
    const roundTrips = { n: ROUND_TRIPS_HZ, at: clock() };
    const close = (code, why) => ws.close(code, why);
    const deadline = setTimeout(() => close(CLOSE_BAD_HELLO, 'no hello'), HELLO_DEADLINE_MS);
    const believe = async (m) => {
      const nowS = Math.floor(nowMs() / 1000);
      // a token minted for a relay room or a home seats nobody here (identityToken.js TOKEN_AUDIENCES)
      const r = await verifyToken(m.tok, publicKey, { subtle, nowS, maxTtlS: MAX_TTL_S, aud: 'gs' });
      if (!r.ok) return close(CLOSE_BAD_HELLO, `token ${r.why}`);
      // A character the realm does not hold plays nowhere online: the relay refuses it in every room too.
      if (r.claims.rc === 0) return close(CLOSE_BAD_HELLO, 'not a realm character');
      if (!roomAccepted(m.room, setup.reach)) return close(CLOSE_BAD_ROOM, 'room not served here');
      if (pass && !pass.spend(m.tok, r.claims.e, nowS)) return close(CLOSE_BAD_HELLO, 'token spent');
      const id = pass ? await pass.open(m.pass, r.claims, m.room, nowS) : whoIdOf(m);
      if (pass && m.pass !== undefined && !id) log(`pass: ${r.claims.n} in ${m.room} showed a pass the relay did not seal for it`);
      if (pass && m.pass !== undefined && !id) tell('cheat', 'pass', { account: r.claims.s, ci: r.claims.ci, roomKey: m.room });
      if (ws.readyState !== ws.OPEN) return undefined;
      ci = r.claims.rc === 1 && typeof r.claims.ci === 'string' ? r.claims.ci : null;
      named = `${r.claims.n} in ${m.room}`;
      if (ci) characters.take(ci, ws, leave, (nonce) => seat?.reread?.(nonce), () => seat?.pupilLost?.(), (w) => seat?.word?.(w));
      // the character is read into this server's memory as it joins (live/characterHost.js): nothing waits on it
      if (ci && live) live.seat(ci);
      seat = holder.join({ ws, room: m.room, who: r.claims, hello: { ...m, id: id ?? undefined } });
      renown = renownHearer({ who: r.claims, publicKey, subtle, nowS: () => Math.floor(nowMs() / 1000), word: (w) => seat?.word?.(w) });
      // The seat's round trip, which holds a foe's landing at it (windups.js).
      // a socket that answers no ping for PONG_DEAD_MS is a line that is gone: it is ended, and its seat leaves
      if (seat) stopLag = pingSeat(ws, seat.lag, clock, undefined, undefined, () => log(`lag: ${named} answered no ping for ${PONG_DEAD_MS / 1000} s, so its socket was ended`));
      return undefined;
    };

    ws.on('message', (data, isBinary) => {
      // a socket being closed is read no more, though its client never answers the close
      if (ws.readyState !== ws.OPEN) return undefined;
      if (isBinary) return close(CLOSE_BAD_HELLO, 'not a frame');
      // After the hello this thread reads nothing, and makes no promise a frame: the seat's own thread reads it. A round
      // trip's ask is answered here, so it measures the road and not a busy room.
      if (helloHeard) {
        const text = String(data);
        const answer = seat && roundTripAnswer(text);
        if (answer) return take(roundTrips, clock(), ROUND_TRIPS_HZ, ROUND_TRIPS_HZ) ? ws.send(answer) : undefined;
        // a Renown order is read here, where the key is, and goes no further (seatRenown.js)
        if (seat && renown?.(text)) return undefined;
        return seat?.frame(text);
      }
      let m = null;
      try {
        m = JSON.parse(String(data));
      } catch {
        m = null;
      }
      if (!m || typeof m !== 'object') return close(CLOSE_BAD_HELLO, 'not a frame');
      if (m.t !== 'hello' || typeof m.tok !== 'string' || typeof m.room !== 'string') return close(CLOSE_BAD_HELLO, 'hello first');
      if (!pageOk(m)) return close(CLOSE_OLD_PAGE, OLD_PAGE_WORD);
      helloHeard = true;
      clearTimeout(deadline);
      // A hello whose seating throws is that socket's own: unheard, its rejection would end the process.
      return believe(m).catch((e) => {
        fault('hello', `the hello of a socket for ${String(m.room).slice(0, 80)}`, e);
        close(CLOSE_FAULT, 'join failed');
      });
    });

    ws.on('close', () => {
      clearTimeout(deadline);
      stopLag?.();
      try {
        leave();
      } catch (e) {
        fault('leave', `the leave of ${named ?? 'a socket'}`, e);
      }
      if (ci) characters.drop(ci, ws);
      if (ci && live) live.unseat(ci);
    });
  });

  await new Promise((resolve) => http.listen(port, host, resolve));
  // the bridge to the big bosses' rooms (bossBlows.js): their blows rolled on the records, their hurts on the carries
  const bossVit = (/** @type {string} */ s, /** @type {string} */ ci, /** @type {any} */ count = null) => (characters.held.has(ci) ? null : (holder.bossVit?.(s, ci, count) ?? null));
  const boss = createBossBlows({ arena2: setup.arena2 ?? null, log, onEvent, vitals: { read: (s, ci) => bossVit(s, ci), write: (s, ci, c) => bossVit(s, ci, c) } });
  return {
    port: /** @type {import('node:net').AddressInfo} */ (http.address()).port,
    /** The rooms, when they live on this thread; null when room workers hold them. */
    rooms: holder.rooms ?? null,
    /** The room workers, when there are any. */
    pool: workers > 0 ? holder : null,
    /** Character `ci`'s home asks its seat of nonce `nonce` to read its record again (seatReread.js). */
    reread: (/** @type {string} */ ci, /** @type {string} */ nonce) => characters.reread(ci, nonce),
    /** Character `ci`'s home holds no pupil state, so its seat has the relay tell it again (seatKin.js). */
    pupilLost: (/** @type {string} */ ci) => characters.pupilLost(ci),
    /** The judge let character `ci` go on a journey: its next join in the open world takes the trip (journeyCarry.js). */
    journeyed: (/** @type {string} */ ci, /** @type {{ minutes: number, cautious: boolean, to?: number[] }} */ trip) => {
      holder.journeyed?.(ci, trip);
      // and its live seat's landing at the far end, where the journey stays in its cell, is a cause (placeCause.js)
      if (Array.isArray(trip?.to)) characters.word(ci, { k: 'journey', to: trip.to });
    },
    /** The judge gave character `ci` a session's hours: its live seat's count takes their rounds (judgedGifts.js), or,
     *  with none live, its next seat's (giftCarry.js). Answers whether a seat heard it or its carries kept it. */
    judged: (/** @type {string} */ ci, /** @type {{ minutes: number, id?: string }} */ gift) => characters.word(ci, { k: 'gift', ...gift }) || holder.gifted?.(ci, gift) === true,
    /** A big boss's room's ask (src/net/bossBlowLaw.js readBossAsk), answered by the bridge (bossBlows.js). */
    boss: (/** @type {any} */ ask) => boss.answer(ask),
    /** The loot rates every room rolls by, from the account service (lootRatesPull.js), or null for none. */
    lootRates: (/** @type {import('../../src/systems/loot/lootLevelGate.js').LootRates | null} */ rates) => holder.lootRates(rates),
    /** The bridge itself, for its own tests. */
    bossBlows: boss,
    close: async () => {
      for (const ws of wss.clients) ws.terminate();
      await new Promise((resolve) => {
        wss.close(() => http.close(() => resolve(undefined)));
      });
      await holder.close();
    },
  };
}

/** The relay's own verifying key, so the game server believes exactly the tokens the relay does. */
function relayPublicKeyB64() {
  const toml = readFileSync(new URL('../../server/wrangler.toml', import.meta.url), 'utf8');
  return /^IDENTITY_PUBLIC_KEY\s*=\s*"([^"]+)"/m.exec(toml)?.[1] ?? null;
}

/** GS_WORKERS as a count, half the machine's threads when it is unset; a value that is no count stops the start. */
export function workersFromEnv(raw) {
  if (raw == null || raw === '') return defaultWorkers();
  const n = Number(raw);
  if (!Number.isInteger(n) || n < 0) throw new Error(`GS_WORKERS must be a count of room workers, 0 for none: ${raw}`);
  return n;
}

/** GS_VITALS as a mode of the health count (seatVitals.js), `enforce` when it is unset; another value stops the start. */
export function vitalsFromEnv(raw) {
  if (raw == null || raw === '') return 'enforce';
  if (!VITALS_MODES.includes(raw)) throw new Error(`GS_VITALS must be one of ${VITALS_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** GS_HELD_SWINGS as who says when a led foe swings (ledFoes.js ledClock), `page` when it is unset; another value stops the start. */
export function heldSwingsFromEnv(raw) {
  if (raw == null || raw === '') return 'page';
  if (!HELD_SWING_MODES.includes(raw)) throw new Error(`GS_HELD_SWINGS must be one of ${HELD_SWING_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** GS_DECLARED as what a page's own number on a held foe meets (ledFoes.js ledDeclared), `log` when it is unset; another value stops the start. */
export function declaredFromEnv(raw) {
  if (raw == null || raw === '') return 'log';
  if (!DECLARED_MODES.includes(raw)) throw new Error(`GS_DECLARED must be one of ${DECLARED_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** GS_FOE_SPELLS as who lands a foe's spell on a seat (seatMagic.js), `page` when it is unset; another value stops the start. */
export function foeSpellsFromEnv(raw) {
  if (raw == null || raw === '') return 'page';
  if (!FOE_SPELL_MODES.includes(raw)) throw new Error(`GS_FOE_SPELLS must be one of ${FOE_SPELL_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** GS_RISE as what a rise in place with no reason meets (seatVitals.js), `log` when it is unset; another value stops the start. */
export function riseFromEnv(raw) {
  if (raw == null || raw === '') return 'log';
  if (!RISE_MODES.includes(raw)) throw new Error(`GS_RISE must be one of ${RISE_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** GS_VIT_BANK as whether a count keeps a bank no cause filled (seatVitals.js BANK_MODES), `on` when it is unset; another value stops the start. */
export function bankFromEnv(raw) {
  if (raw == null || raw === '') return 'on';
  if (!BANK_MODES.includes(raw)) throw new Error(`GS_VIT_BANK must be one of ${BANK_MODES.join(', ')}: ${raw}`);
  return raw;
}

/** What the start line says of the foes: how health is counted, who lands a foe's spell, a held foe's swings, and a rise with no reason. */
export const foesWord = ({ vitals, foeSpells, heldSwings, rise }) =>
  `, running dungeon foes, health ${vitals === 'all' ? 'and pools enforced' : vitals === 'enforce' ? 'enforced' : 'measured'}${foeSpells === 'server' ? ", landing foes' spells" : ''}${heldSwings === 'page' ? '' : `, held foes' swings ${heldSwings === 'server' ? 'clocked' : 'logged'}`}, rises with no reason ${rise === 'refuse' ? 'refused' : 'logged'}`;

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const raw = process.env.IDENTITY_PUBLIC_KEY || relayPublicKeyB64();
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const workers = workersFromEnv(process.env.GS_WORKERS);
  const arena2 = process.env.ARENA2_PATH || null;
  // GS_REACH: how far the rooms go past the Bay's public dungeons (src/net/gsReach.js); unset, as they went before
  // the folder of place files has a name of its own: GS_PLACES is the placement law (placeCause.js), `log` or `on`
  const setup = { arena2, places: process.env.GS_PLACE_FILES || null, accountUrl: process.env.GS_ACCOUNT_URL || DEFAULT_ACCOUNT_SERVICE, homeUrl: process.env.GS_HOME_URL || null, reach: gsReachOf(process.env.GS_REACH) };
  const local = workers > 0 ? {} : { placeOf: levelSourceFor(setup), seatOf: createSeatSource({ url: setup.accountUrl, homeUrl: setup.homeUrl, arena2, log: console.log, passKey: process.env.GS_PASS_KEY || null }) };
  const enforce = process.env.GS_ENFORCE === '1';
  const foes = process.env.GS_FOES === '1';
  const vitals = vitalsFromEnv(process.env.GS_VITALS);
  const foeSpells = foeSpellsFromEnv(process.env.GS_FOE_SPELLS);
  const heldSwings = heldSwingsFromEnv(process.env.GS_HELD_SWINGS);
  const rise = riseFromEnv(process.env.GS_RISE);
  const bank = bankFromEnv(process.env.GS_VIT_BANK);
  setup.declared = declaredFromEnv(process.env.GS_DECLARED);
  // GS_MEMORY=on: the rooms' dead and loot, the carries and the stock are kept on disk under GS_FEED_DIR, so a restart
  // forgets none (roomMemory.js, carryMemory.js, stockKeep.js)
  const remembers = memoryFromEnv(process.env.GS_MEMORY) === 'on';
  if (remembers && process.env.GS_FEED_DIR) setup.memory = `${process.env.GS_FEED_DIR}/rooms`;
  if (remembers && !process.env.GS_FEED_DIR) console.log('game server: GS_MEMORY=on keeps nothing without GS_FEED_DIR');
  // GS_GRANTS: whether a marked foe a page asks for must stand on the relay's spawn grant, read with GS_SPAWN_KEY
  const spawnGrants = spawnGrantsFromEnv(process.env.GS_GRANTS, process.env.GS_SPAWN_KEY, console.log);
  // GS_GRANT_KEY signs what the rooms grant for the account service; with none, nothing is sent and saves judge as before
  const feed = await grantFeedFromEnv(process.env, { url: setup.accountUrl });
  // STAFF_METRICS=on: the staff's measure, counted in memory and sent a batch a minute under the same key (metricsFeed.js)
  const measure = await staffMeasureFromEnv(process.env, { url: setup.accountUrl });
  if (measure.on) setup.measure = 'on';
  // The same key signs what the server decides for the characters' homes on the relay at GS_HOME_URL: each grant's
  // loot, and its seats' skill uses, kills and deaths
  // a home's ask that its seat read the record again reaches the seat once the server stands
  const asked = { reread: (/** @type {string} */ _ci, /** @type {string} */ _nonce) => {}, pupilLost: (/** @type {string} */ _ci) => {} };
  const homes = await homeFeedFromEnv(process.env, { reread: (ci, nonce) => asked.reread(ci, nonce), pupilLost: (ci) => asked.pupilLost(ci) });
  const onGrant =
    feed.on || homes.on
      ? (grant) => {
          feed.push(grant);
          homes.push(lootEventOf(grant));
        }
      : null;
  const passKey = process.env.GS_PASS_KEY || null;
  // a journey the judge lets go reaches the rooms' carries once the server stands (journeyCarry.js)
  const trips = { journeyed: (/** @type {string} */ _ci, /** @type {any} */ _trip) => {}, judged: (/** @type {string} */ _ci, /** @type {any} */ _gift) => false };
  // and a big boss's room's ask reaches the bridge once the server stands (bossBlows.js); before, it is answered empty
  const bossed = { ask: (/** @type {any} */ _ask) => Promise.resolve({ ok: true, d: [], need: [], v: [] }) };
  const judge = await judgeFromEnv(process.env, { url: setup.accountUrl, onJourney: (ci, trip) => trips.journeyed(ci, trip), onGift: (ci, gift) => trips.judged(ci, gift), onBoss: (ask) => bossed.ask(ask) });
  // GS_CHARACTERS=load: each realm character that joins is held in this server's memory, read from the store
  const live = await charactersFromEnv(process.env);
  hearRejections(process, faultLines(console.log));
  const pageBuild = pageBuildOf(process.env.GS_BUILD);
  // the loot rates are read before the server takes a player, so no room rolls ungated while the first read is out
  const ratesPosts = lootRatesPosts({ judge });
  const lootRates = await lootRatesPullFromEnv(process.env, { url: setup.accountUrl, post: ratesPosts.post });
  await lootRates?.first;
  const startRates = ratesPosts.held();
  const gs = await createGameServer({ port: Number(process.env.GS_PORT) || DEFAULT_PORT, host: process.env.GS_HOST || undefined, publicKey, ...local, spawnGrants, workers, setup, bank, enforce, foes, vitals, foeSpells, heldSwings, rise, onGrant, onEvent: homes.on ? homes.push : null, onMeasure: measure.heard, passKey, live, build: pageBuild, lootRates: startRates });
  asked.reread = gs.reread;
  asked.pupilLost = gs.pupilLost;
  trips.journeyed = gs.journeyed;
  trips.judged = gs.judged;
  bossed.ask = gs.boss;
  ratesPosts.toRooms(gs.lootRates, startRates);
  const held = workers > 0 ? `${workers} room workers` : 'every room on one thread';
  if (foes) console.log(`game server: a page's own shaft or spell number on a held foe is ${setup.declared === 'refuse' ? 'refused' : 'logged, and stands'}`);
  console.log(`game server: ${pageBuild ? `seats pages of build ${pageBuild} alone` : 'seats a page of any build'}`);
  console.log(`game server listening on ws://localhost:${gs.port}/play, ${held}${enforce ? ', correcting movement' : ''}${foes ? foesWord({ vitals, foeSpells, heldSwings, rise }) : ''}${foes && spawnGrants.mode !== 'off' ? `, marked foes' spawn grants ${spawnGrants.mode === 'on' ? 'required' : 'logged'}` : ''}${setup.homeUrl ? ', records from the homes first' : ''}${passKey ? ', relay ids on the relay\'s pass' : ''}${judge ? `, judging acts on ${judge.host}:${judge.port}` : ''}, staff measure ${measure.on ? 'on' : 'off'}${arena2 ? '' : ' - set ARENA2_PATH to build levels from the game files'}`);
  // A stop closes the sockets and the workers and leaves as a process should, so what is owed on exit is written.
  process.once('SIGTERM', () => {
    lootRates?.close();
    gs.close()
      .then(() => Promise.all([feed.close(), homes.close(), judge?.close(), live?.close(), measure.close()]))
      .then(() => process.exit(0));
  });
}
