// The game server: the process that becomes the authority. A player connects to /play, proves
// who they are with the identity token the relay already checks, and joins one room. Every
// room steps 20 times a second (tick.js). Run it with `node game-server/src/gameServer.js`. With
// ARENA2_PATH set it builds each dungeon's level from the game's files (levels.js); a room it
// cannot build reads its walls from game-server/places/, or from GS_PLACES when it is set. A realm
// character's stats come from its record on the account service (GS_ACCOUNT_URL), not the client.
// GS_WORKERS room workers hold the rooms (pool.js), half the machine's threads unless it is set;
// GS_WORKERS=0 holds them all on this thread. GS_HOST names the one address to listen on.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { WebSocketServer } from 'ws';
import { verifyToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { RoomTable, roomAccepted } from './rooms.js';
import { startTicking, percentile, REPORT_MS } from './tick.js';
import { loadPlace, PLACES_DIR } from './places.js';
import { levelSourceFor } from './levels.js';
import { createSeatSource } from './character.js';
import { seatPlayer, seatFrame, seatLeave, CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from './seats.js';
import { createRoomPool, defaultWorkers } from './pool.js';
import { noteLag, pingSeat } from './seatLag.js';
import { ThreadFeel, roundTripAnswer, ROUND_TRIPS_HZ } from './seatFeel.js';
import { take } from './bucket.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';
import { grantFeedFromEnv } from './grantFeed.js';
import { VITALS_MODES } from './seatVitals.js';
import { seatPassOf } from './seatPass.js';
import { whoIdOf } from '../../src/net/wire.js';

export { CLOSE_BAD_HELLO, CLOSE_BAD_FRAME };
export const DEFAULT_PORT = 8790;
export const HELLO_DEADLINE_MS = 5000;
export const FRAME_BYTES_MAX = 16 * 1024;
export const CLOSE_BAD_ROOM = 4003;

const { subtle } = globalThis.crypto;

/** Every room on this thread, one tick for all, as `join` hands seats to it. */
function createLocalRooms({ placeOf, seatOf, log, clock, reportMs, enforce, foes, vitals, onGrant, passOpen }) {
  const rooms = new RoomTable({ placeOf, log, onGrant });
  const feel = new ThreadFeel();
  const seats = new Set();
  const stopTicking = startTicking(rooms, (spent) => {
    log(`rooms ${rooms.size} ticks ${spent.length} p50 ${percentile(spent, 0.5).toFixed(2)} ms p99 ${percentile(spent, 0.99).toFixed(2)} ms`);
    const felt = feel.line('rooms', seats, reportMs);
    if (felt) log(felt);
  }, clock, { every: reportMs });
  return {
    rooms,
    join({ ws, room, who, hello }) {
      let seat = null;
      const send = (f) => {
        const text = JSON.stringify(f);
        if (seat?.feel) seat.feel.bytes += text.length;
        ws.send(text);
      };
      const conn = { send, close: (code, why) => ws.close(code, why), open: () => ws.readyState === ws.OPEN };
      seat = seatPlayer({ rooms, conn, roomKey: room, who, hello, seatOf, log, clock, enforce, foes, vitals, feel, passOpen });
      seats.add(seat);
      const leave = () => {
        seats.delete(seat);
        seatLeave(rooms, seat, clock(), log);
      };
      return { frame: (text) => seatFrame(rooms, seat, text), leave, lag: (ms) => noteLag(seat, ms) };
    },
    close: stopTicking,
  };
}

/**
 * Starts a game server on `host` (every address when unset); resolves once it listens. `port` 0
 * picks a free one. `nowMs` is the token clock; `clock` the tick's. `seatOf` reads a player's record
 * and home (character.js createSeatSource); without it the hello's stats stand. With `workers` above
 * 0 that many room workers hold the rooms, each reading `setup` ({ arena2, places, accountUrl }) in
 * place of `placeOf` and `seatOf`. The tick's log lines come every `reportMs`. `enforce` makes every
 * shadow correct what it flags (shadow.js), and the welcome says so. `foes` (GS_FOES=1) makes the
 * server run the foes of each dungeon it lays out from the game files (foes.js), and the welcome says so. `vitals`
 * (GS_VITALS) is how the foes' rooms count each seat's health: `measure` or `enforce` (seatVitals.js). `onGrant`
 * takes each take the rooms' loot grants (grantFeed.js), on this thread whichever thread holds the room.
 */
export async function createGameServer({ port = DEFAULT_PORT, host = undefined, publicKey, nowMs = Date.now, clock = () => performance.now(), placeOf = (key) => loadPlace(PLACES_DIR, key), seatOf = null, log = console.log, workers = 0, setup = {}, reportMs = REPORT_MS, enforce = false, foes = false, vitals = 'measure', onGrant = null, passKey = null }) {
  // `passKey` is GS_PASS_KEY, the relay's: with it a seat takes its relay id only from the relay's pass, and a token
  // opens one seat (seatPass.js).
  const pass = await seatPassOf(passKey);
  const holder = workers > 0 ? createRoomPool({ count: workers, setup: { ...setup, enforce, foes, vitals, passKey: pass ? passKey : null }, log, reportMs, onGrant }) : createLocalRooms({ placeOf, seatOf, log, clock, reportMs, enforce, foes, vitals, onGrant, passOpen: pass?.open ?? null });
  const http = createServer((_req, res) => {
    res.writeHead(404).end();
  });
  const wss = new WebSocketServer({ server: http, path: '/play', maxPayload: FRAME_BYTES_MAX });

  wss.on('connection', (ws) => {
    let seat = null;
    let stopLag = null;
    let helloHeard = false;
    const roundTrips = { n: ROUND_TRIPS_HZ, at: clock() };
    const close = (code, why) => ws.close(code, why);
    const deadline = setTimeout(() => close(CLOSE_BAD_HELLO, 'no hello'), HELLO_DEADLINE_MS);
    const believe = async (m) => {
      const nowS = Math.floor(nowMs() / 1000);
      const r = await verifyToken(m.tok, publicKey, { subtle, nowS, maxTtlS: MAX_TTL_S });
      if (!r.ok) return close(CLOSE_BAD_HELLO, `token ${r.why}`);
      // A character the realm does not hold plays nowhere online: the relay refuses it in every room too.
      if (r.claims.rc === 0) return close(CLOSE_BAD_HELLO, 'not a realm character');
      if (!roomAccepted(m.room)) return close(CLOSE_BAD_ROOM, 'room not served here');
      if (pass && !pass.spend(m.tok, r.claims.e, nowS)) return close(CLOSE_BAD_HELLO, 'token spent');
      const id = pass ? await pass.open(m.pass, r.claims, m.room, nowS) : whoIdOf(m);
      if (pass && m.pass !== undefined && !id) log(`pass: ${r.claims.n} in ${m.room} showed a pass the relay did not seal for it`);
      if (ws.readyState !== ws.OPEN) return undefined;
      seat = holder.join({ ws, room: m.room, who: r.claims, hello: { ...m, id: id ?? undefined } });
      // The seat's round trip, which holds a foe's landing at it (windups.js).
      if (seat) stopLag = pingSeat(ws, seat.lag, clock);
      return undefined;
    };

    ws.on('message', (data, isBinary) => {
      if (isBinary) return close(CLOSE_BAD_HELLO, 'not a frame');
      // After the hello this thread reads nothing, and makes no promise a frame: the seat's own thread reads it. A round
      // trip's ask is answered here, so it measures the road and not a busy room.
      if (helloHeard) {
        const text = String(data);
        const answer = seat && roundTripAnswer(text);
        if (answer) return take(roundTrips, clock(), ROUND_TRIPS_HZ, ROUND_TRIPS_HZ) ? ws.send(answer) : undefined;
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
      helloHeard = true;
      clearTimeout(deadline);
      return believe(m);
    });

    ws.on('close', () => {
      clearTimeout(deadline);
      stopLag?.();
      seat?.leave();
    });
  });

  await new Promise((resolve) => http.listen(port, host, resolve));
  return {
    port: /** @type {import('node:net').AddressInfo} */ (http.address()).port,
    /** The rooms, when they live on this thread; null when room workers hold them. */
    rooms: holder.rooms ?? null,
    /** The room workers, when there are any. */
    pool: workers > 0 ? holder : null,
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

/** GS_VITALS as a mode of the health count (seatVitals.js), `measure` when it is unset; another value stops the start. */
export function vitalsFromEnv(raw) {
  if (raw == null || raw === '') return VITALS_MODES[0];
  if (!VITALS_MODES.includes(raw)) throw new Error(`GS_VITALS must be one of ${VITALS_MODES.join(', ')}: ${raw}`);
  return raw;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const raw = process.env.IDENTITY_PUBLIC_KEY || relayPublicKeyB64();
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const workers = workersFromEnv(process.env.GS_WORKERS);
  const arena2 = process.env.ARENA2_PATH || null;
  const setup = { arena2, places: process.env.GS_PLACES || null, accountUrl: process.env.GS_ACCOUNT_URL || DEFAULT_ACCOUNT_SERVICE };
  const local = workers > 0 ? {} : { placeOf: levelSourceFor(setup), seatOf: createSeatSource({ url: setup.accountUrl, arena2, log: console.log }) };
  const enforce = process.env.GS_ENFORCE === '1';
  const foes = process.env.GS_FOES === '1';
  const vitals = vitalsFromEnv(process.env.GS_VITALS);
  // GS_GRANT_KEY signs what the rooms grant for the account service; with none, nothing is sent and saves judge as before
  const feed = await grantFeedFromEnv(process.env, { url: setup.accountUrl });
  const passKey = process.env.GS_PASS_KEY || null;
  const gs = await createGameServer({ port: Number(process.env.GS_PORT) || DEFAULT_PORT, host: process.env.GS_HOST || undefined, publicKey, ...local, workers, setup, enforce, foes, vitals, onGrant: feed.on ? feed.push : null, passKey });
  const held = workers > 0 ? `${workers} room workers` : 'every room on one thread';
  console.log(`game server listening on ws://localhost:${gs.port}/play, ${held}${enforce ? ', correcting movement' : ''}${foes ? `, running dungeon foes, health ${vitals === 'enforce' ? 'enforced' : 'measured'}` : ''}${passKey ? ', relay ids on the relay\'s pass' : ''}${arena2 ? '' : ' - set ARENA2_PATH to build levels from the game files'}`);
  // A stop closes the sockets and the workers and leaves as a process should, so what is owed on exit is written.
  process.once('SIGTERM', () => {
    gs.close()
      .then(() => feed.close())
      .then(() => process.exit(0));
  });
}
