// The game server: the process that becomes the authority. A player connects to /play, proves
// who they are with the identity token the relay already checks, and joins one room. Every
// room steps 20 times a second (tick.js). Run it with `node game-server/src/main.js`.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { WebSocketServer } from 'ws';
import { verifyToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { SIM_TICK_HZ } from '../../src/sim/index.js';
import { RoomTable, roomAccepted } from './rooms.js';
import { startTicking, percentile } from './tick.js';

export const DEFAULT_PORT = 8790;
export const HELLO_DEADLINE_MS = 5000;
export const FRAME_BYTES_MAX = 16 * 1024;
export const CLOSE_BAD_HELLO = 4001;
export const CLOSE_BAD_ROOM = 4003;

const { subtle } = globalThis.crypto;

/** Starts a game server; resolves once it listens. `port` 0 picks a free one. */
export async function createGameServer({ port = DEFAULT_PORT, publicKey, nowMs = Date.now, log = console.log }) {
  const rooms = new RoomTable();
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
      if (helloHeard) return;   // a seated player's frames (movement, actions) arrive in the next steps
      if (m.t !== 'hello' || typeof m.tok !== 'string' || typeof m.room !== 'string') return close(CLOSE_BAD_HELLO, 'hello first');
      helloHeard = true;
      clearTimeout(deadline);
      const r = await verifyToken(m.tok, publicKey, { subtle, nowS: Math.floor(nowMs() / 1000), maxTtlS: MAX_TTL_S });
      if (!r.ok) return close(CLOSE_BAD_HELLO, `token ${r.why}`);
      if (!roomAccepted(m.room)) return close(CLOSE_BAD_ROOM, 'room not served here');
      if (ws.readyState !== ws.OPEN) return;
      roomKey = m.room;
      player = { account: r.claims.s, name: r.claims.n, send: (f) => ws.send(JSON.stringify(f)), close };
      const room = rooms.join(roomKey, player);
      player.send({ t: 'welcome', room: roomKey, hz: SIM_TICK_HZ, tick: room.tick });
    });

    ws.on('close', () => {
      clearTimeout(deadline);
      if (player) rooms.leave(roomKey, player, nowMs());
    });
  });

  const stopTicking = startTicking(rooms, (spent) => {
    log(`rooms ${rooms.size} ticks ${spent.length} p50 ${percentile(spent, 0.5).toFixed(2)} ms p99 ${percentile(spent, 0.99).toFixed(2)} ms`);
  });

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
  const gs = await createGameServer({ port: Number(process.env.GS_PORT) || DEFAULT_PORT, publicKey });
  console.log(`game server listening on ws://localhost:${gs.port}/play`);
}
