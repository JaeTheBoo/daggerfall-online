// The game server: the process that becomes the authority. A player connects to /play, proves
// who they are with the identity token the relay already checks, and joins one room. Every
// room steps 20 times a second (tick.js). Run it with `node game-server/src/gameServer.js`. With
// ARENA2_PATH set it builds each dungeon's level from the game's files (levels.js); a room it
// cannot build reads its walls from game-server/places/, or from GS_PLACES when it is set. A realm
// character's stats come from its record on the account service (GS_ACCOUNT_URL), not the client.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { WebSocketServer } from 'ws';
import { verifyToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { SIM_TICK_HZ } from '../../src/sim/index.js';
import { readInputBatch, readStats, ACT_RECORDS_MAX, CLOSE_NO_WALLS } from '../../src/net/gsWire.js';
import { RoomTable, roomAccepted } from './rooms.js';
import { startTicking, percentile } from './tick.js';
import { loadPlace, PLACES_DIR } from './places.js';
import { createLevelSource } from './levels.js';
import { MovementShadow } from './shadow.js';
import { interiorKeyParts } from './interiors.js';
import { boundStats, createSeatSource } from './character.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';

export const DEFAULT_PORT = 8790;
export const HELLO_DEADLINE_MS = 5000;
export const FRAME_BYTES_MAX = 16 * 1024;
export const CLOSE_BAD_HELLO = 4001;
export const CLOSE_BAD_FRAME = 4002;
export const CLOSE_BAD_ROOM = 4003;

const { subtle } = globalThis.crypto;

/** The home a building room's key names, as the account service keys homes. */
function homeOf(roomKey) {
  const parts = interiorKeyParts(roomKey);
  return parts && { mapId: parts.mapId, buildingKey: (parts.x << 16) | (parts.y << 8) | parts.record };
}

/**
 * Starts a game server; resolves once it listens. `port` 0 picks a free one. `nowMs` is the
 * token clock; `clock` is the tick's, which rooms and shadows are timed by. `seatOf` reads a
 * player's record and home (character.js createSeatSource); without it the hello's stats stand.
 * `enforce` makes every shadow correct what it flags (shadow.js), and the welcome says so.
 */
export async function createGameServer({ port = DEFAULT_PORT, publicKey, nowMs = Date.now, clock = () => performance.now(), placeOf = (key) => loadPlace(PLACES_DIR, key), seatOf = null, enforce = false, log = console.log }) {
  const rooms = new RoomTable({ placeOf });
  const http = createServer((_req, res) => {
    res.writeHead(404).end();
  });
  const wss = new WebSocketServer({ server: http, path: '/play', maxPayload: FRAME_BYTES_MAX });

  wss.on('connection', (ws) => {
    let player = null;
    let roomKey = null;
    let helloHeard = false;
    const close = (code, why) => ws.close(code, why);
    const deadline = setTimeout(() => close(CLOSE_BAD_HELLO, 'no hello'), HELLO_DEADLINE_MS);

    ws.on('message', async (data, isBinary) => {
      let m = null;
      try {
        m = isBinary ? null : JSON.parse(String(data));
      } catch {
        m = null;
      }
      if (!m || typeof m !== 'object') return close(CLOSE_BAD_HELLO, 'not a frame');
      if (helloHeard) {
        if (!player) return;
        if (m.t === 'act') {
          if (!Array.isArray(m.a) || m.a.length > ACT_RECORDS_MAX) return close(CLOSE_BAD_FRAME, 'bad act');
          player.shadow?.act(m.a, rooms.get(roomKey)?.players.size === 1);
          return;
        }
        if (m.t !== 'in') return;
        const batch = readInputBatch(m);
        if (!batch) return close(CLOSE_BAD_FRAME, 'bad input');
        return player.shadow?.push(batch);
      }
      if (m.t !== 'hello' || typeof m.tok !== 'string' || typeof m.room !== 'string') return close(CLOSE_BAD_HELLO, 'hello first');
      helloHeard = true;
      clearTimeout(deadline);
      const r = await verifyToken(m.tok, publicKey, { subtle, nowS: Math.floor(nowMs() / 1000), maxTtlS: MAX_TTL_S });
      if (!r.ok) return close(CLOSE_BAD_HELLO, `token ${r.why}`);
      if (!roomAccepted(m.room)) return close(CLOSE_BAD_ROOM, 'room not served here');
      if (ws.readyState !== ws.OPEN) return;
      roomKey = m.room;
      const seat = { account: r.claims.s, name: r.claims.n, send: (f) => ws.send(JSON.stringify(f)), close, shadow: null };
      const room = rooms.join(roomKey, seat);
      player = seat;
      const home = homeOf(roomKey);
      const [, read] = await Promise.all([room.ready, seatOf ? seatOf(m.tok, r.claims.rc === 1 ? r.claims.ci : null, home) : null]);
      if (ws.readyState !== ws.OPEN) return;
      // A room with no walls checks nothing, so it is no room to stand in.
      if (!room.level) {
        rooms.leave(roomKey, seat, clock());
        player = null;
        return close(CLOSE_NO_WALLS, 'no walls for this room');
      }
      if (read?.hidden && home) room.level?.standHidden?.(read.hidden);
      const { stats, over } = boundStats(readStats(m.stats), read?.record ?? null);
      if (over.length) log(`stats: ${seat.name} claimed past the record: ${over.join(', ')}`);
      const report = (flag) => {
        log(`shadow: ${seat.name} in ${roomKey} ${flag.why} ${flag.metres} m at ${flag.at.join(',')}`);
        seat.send({ t: 'flag', ...flag });
      };
      seat.shadow = new MovementShadow({ level: room.level, stats, report, enforce, send: seat.send });
      const level = room.level;
      seat.send({ t: 'welcome', room: roomKey, hz: SIM_TICK_HZ, tick: room.tick, built: !!(level?.dungeon || level?.interior), stats, ...(enforce ? { enforce: true } : {}) });
    });

    ws.on('close', () => {
      clearTimeout(deadline);
      if (!player) return;
      rooms.leave(roomKey, player, clock());
      if (player.shadow?.level) log(`left: ${player.name} from ${roomKey}: ${player.shadow.summary()}`);
    });
  });

  const stopTicking = startTicking(rooms, (spent) => {
    log(`rooms ${rooms.size} ticks ${spent.length} p50 ${percentile(spent, 0.5).toFixed(2)} ms p99 ${percentile(spent, 0.99).toFixed(2)} ms`);
  }, clock);

  await new Promise((resolve) => http.listen(port, resolve));
  return {
    port: /** @type {import('node:net').AddressInfo} */ (http.address()).port,
    rooms,
    close: () => {
      stopTicking();
      for (const ws of wss.clients) ws.terminate();
      return new Promise((resolve) => {
        wss.close(() => http.close(() => resolve(undefined)));
      });
    },
  };
}

/** The relay's own verifying key, so the game server believes exactly the tokens the relay does. */
function relayPublicKeyB64() {
  const toml = readFileSync(new URL('../../server/wrangler.toml', import.meta.url), 'utf8');
  return /^IDENTITY_PUBLIC_KEY\s*=\s*"([^"]+)"/m.exec(toml)?.[1] ?? null;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const raw = process.env.IDENTITY_PUBLIC_KEY || relayPublicKeyB64();
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const placesDir = process.env.GS_PLACES || PLACES_DIR;
  const arena2 = process.env.ARENA2_PATH;
  const levelOf = arena2 ? createLevelSource(arena2) : () => null;
  const placeOf = (key) => Promise.resolve(levelOf(key)).then((level) => level ?? loadPlace(placesDir, key));
  const seatOf = createSeatSource({ url: process.env.GS_ACCOUNT_URL || DEFAULT_ACCOUNT_SERVICE, log: console.log });
  const enforce = process.env.GS_ENFORCE === '1';
  const gs = await createGameServer({ port: Number(process.env.GS_PORT) || DEFAULT_PORT, publicKey, placeOf, seatOf, enforce });
  console.log(`game server listening on ws://localhost:${gs.port}/play${enforce ? ', correcting movement' : ''}${arena2 ? '' : ' - set ARENA2_PATH to build levels from the game files'}`);
}
