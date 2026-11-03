// The client's half of movement in shadow (game-server/src/shadow.js). With `?gs=<url>` on the
// page, every update the motor takes is sent to the game server, which replays it on its own walls
// and says when this client got ahead of it. Nothing here changes how the player moves.
import { encodeFrame, placeOfCollider, placeFileName, IN_FRAMES_MAX, ACT_RECORDS_MAX, CLOSE_NO_WALLS } from '../net/gsWire.js';
import { isWorldRoom } from '../net/wire.js';
import { registerCommand } from '../systems/consoleCommands.js';
import { timeScale } from '../systems/timeScale.js';
import { runSpeedMult, footSpeedMult, flySpeedMult } from '../player/motor.js';

export const SEND_MS = 50;
export const RETRY_MS = 3000;
/** The motor's own ways of placing or pushing the body: each one re-anchors the server. */
export const PLACEMENTS = Object.freeze(['spawn', 'pinFeet', 'carryBy', 'offsetOrigin', 'restoreFall', 'blowPush', 'blowKnockDown', 'techniqueLaunch']);

const pageGs = () => {
  try {
    return new URLSearchParams(globalThis.location?.search ?? '').get('gs');
  } catch {
    return null;
  }
};

/**
 * Movement the server does not model yet, which it holds only to a speed and the walls. A PvP cap
 * is not here: it only slows a body, and the server flags only a client ahead of it. `held` is the
 * stats the server runs this body on: a buff past them is movement it cannot replay either.
 */
export function unmodelled(motor, held = null) {
  const stats = motor.stats;
  return !!(motor.onWall || motor._pkMove || motor.levitating || motor.riding || motor.climb?.isClimbing
    || timeScale() !== 1 || runSpeedMult() !== 1 || footSpeedMult() !== 1 || flySpeedMult() !== 1
    || (held && (stats.speed > held.speed || stats.running > held.running || stats.swimming > held.swimming)));
}

/**
 * Where the room's frame stands: a building is judged in its own frame, turned as it stands but at
 * no place, so the server needs no town layout. Zero for a dungeon; null while a building is still
 * being built. `turn` is the frame's [m0, m2, m8, m10], for the server to check against its own.
 */
export function roomFrame(modes) {
  if (modes?.mode !== 'interior') return { at: [0, 0, 0], turn: null };
  const ctx = modes.interiorCtx;
  const m = ctx?.origin;
  return m ? { at: [m[12], m[13], m[14]], turn: [m[0], m[2], m[8], m[10]] } : null;
}

/** The live level's ActionSystem (its doors and platforms), or null outside a dungeon or a building. */
export const liveActions = (modes) =>
  (modes?.mode === 'dungeon' ? modes.dungeonCtx?.actions : modes?.mode === 'interior' ? modes.interiorCtx?.actions : null) ?? null;

/**
 * Tokens come from the online session's own minter, so the game server believes what the relay does.
 * `modes` is the world's mode machine, read for the level's doors.
 * @param {any} motor @param {() => any} session @param {any} [modes]
 * @param {{ mint?: (room: string) => any, url?: string|null, WebSocketImpl?: any, now?: () => number, log?: (line: string) => void }} [opts]
 */
export function createGsShadowHost(motor, session, modes = null, { mint = (room) => session()?.mintToken?.(room) ?? null, url = pageGs(), WebSocketImpl = globalThis.WebSocket, now = () => performance.now(), log = console.info } = {}) {
  if (!url) return null;
  const playUrl = url.endsWith('/play') ? url : `${url.replace(/\/$/, '')}/play`;
  let ws = null;
  let wsRoom = null;
  let open = false;
  let retryAt = 0;
  let lastSend = 0;
  let frames = [];
  let free = false;
  let anchor = true;
  let failed = false;
  let held = null;
  const mirrored = new WeakSet();
  log(`[gs] on: dungeons and buildings shadow on ${playUrl}`);

  /** Door and platform records up to the server, as many frames as they need. */
  const sendActs = (records) => {
    if (!open || !Array.isArray(records)) return;
    for (let i = 0; i < records.length; i += ACT_RECORDS_MAX) ws.send(JSON.stringify({ t: 'act', a: records.slice(i, i + ACT_RECORDS_MAX) }));
  };

  /** Every change this client sends the relay goes to the server too. */
  const mirrorActs = (live) => {
    if (!live || mirrored.has(live) || typeof live.sendAct !== 'function') return;
    mirrored.add(live);
    const own = live.sendAct.bind(live);
    live.sendAct = (data) => {
      sendActs(data?.a);
      return own(data);
    };
  };

  const connect = (room) => {
    try { ws?.close(1000, 'leaving'); } catch { /* already closed */ }
    ws = null;
    open = false;
    wsRoom = room;
    if (!room) return;
    if (!isWorldRoom(room)) return log(`[gs] ${room} is not a dungeon or a building: nothing to shadow`);
    Promise.resolve(mint(room)).then((tok) => {
      if (wsRoom !== room) return;
      if (!tok) return log(`[gs] no identity token (${session()?.mintToken?.lastWhy ?? 'not signed in'}) - sign in to shadow movement`);
      const sock = new WebSocketImpl(playUrl);
      ws = sock;
      const stats = motor.stats;
      sock.onopen = () => sock.send(JSON.stringify({ t: 'hello', tok, room, stats: { speed: stats.speed, running: stats.running, swimming: stats.swimming } }));
      sock.onmessage = (e) => {
        const frame = JSON.parse(String(e.data));
        if (frame.t === 'welcome') {
          open = true;
          anchor = true;
          failed = false;
          held = frame.stats ?? null;
          sendActs(liveActions(modes)?.collectSaveData());
          log(`[gs] shadowing ${room}`);
        } else if (frame.t === 'flag') log(`[gs] flagged: ${frame.why} ${frame.metres} m at ${frame.at.join(', ')}`);
      };
      sock.onclose = (e) => {
        if (ws !== sock) return;
        if (e?.code === CLOSE_NO_WALLS) {
          log(`[gs] the server has no walls for ${room}: run gs_place`);
          ws = null;
          open = false;
          return;
        }
        // Once a streak: a server that is down would say so every retry.
        if (!failed) log(`[gs] ${open ? 'lost' : 'could not join'} ${playUrl} (close ${e?.code ?? '?'}${e?.reason ? ` ${e.reason}` : ''}) - retrying`);
        failed = true;
        ws = null;
        open = false;
        wsRoom = null;
        retryAt = now() + RETRY_MS;
      };
    }, (err) => log(`[gs] the token mint failed: ${err?.message ?? err}`));
  };

  const pump = () => {
    mirrorActs(session());
    const room = session()?.room ?? null;
    if (room !== wsRoom && now() >= retryAt) connect(room);
    const frame = open ? roomFrame(modes) : null;
    if (!frame) {
      frames = [];
      anchor = true;
      return;
    }
    if (now() - lastSend < SEND_MS && frames.length < IN_FRAMES_MAX) return;
    const at = frame.at;
    const p = [motor.pos[0] - at[0], motor.pos[1] - at[1], motor.pos[2] - at[2]];
    const w = motor.waterSurfaceY == null ? null : motor.waterSurfaceY - at[1];
    ws.send(JSON.stringify({ t: 'in', f: frames, p, w, free, anchor, ...(anchor && frame.turn ? { o: frame.turn } : {}) }));
    frames = [];
    free = false;
    anchor = false;
    lastSend = now();
  };

  const update = motor.update.bind(motor);
  motor.update = (dt, input, yaw, pitch = 0) => {
    update(dt, input, yaw, pitch);
    frames.push(encodeFrame(dt, input, yaw, pitch));
    if (unmodelled(motor, held)) free = true;
    pump();
  };
  for (const name of PLACEMENTS) {
    const own = motor[name]?.bind(motor);
    if (own) motor[name] = (...args) => {
      anchor = true;
      return own(...args);
    };
  }

  registerCommand('gs_place', 'Saves the walls of the room you stand in, for the game server', 'gs_place', () => {
    const room = session()?.room;
    if (!room || !isWorldRoom(room)) return 'Stand in a dungeon or a building first.';
    const name = placeFileName(room);
    const place = placeOfCollider(room, motor.collider);
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([JSON.stringify(place)], { type: 'application/json' }));
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 10_000);
    return `Saved ${name}. Put it in game-server/places and restart the game server.`;
  });

  return { url: playUrl, get room() { return wsRoom; }, get open() { return open; } };
}
