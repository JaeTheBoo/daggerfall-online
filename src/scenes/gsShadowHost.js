// The client's half of movement in shadow (game-server/src/shadow.js). With `?gs=<url>` on the page, or the
// server the relay's welcome names, every update the motor takes is sent to the game server, which replays it on
// its own walls and says when this client got ahead of it. Only a server whose welcome says it enforces moves the
// player: its `fix` puts the body where the server last believed it, through the motor's own spawn, and its
// `state` stands a door it refused as the room has it. A server that runs a dungeon's foes streams them here with
// their blows at this player, and this client's blows on them go back (gsFoesHost.js), as do its casts, while their
// spells at this player, and what its own Transfer gave back, come down (gsMagicHost.js). It counts this player's
// health too (gsVitalsHost.js). A changed relay id or pass goes up as `id` (gsPassAsk.js), so foes name this player.
import { encodeFrame, placeOfCollider, placeFileName, readFix, readGsLoot, readGsFollowUp, pickFrameOf, IN_FRAMES_MAX, ACT_RECORDS_MAX, CLOSE_NO_WALLS } from '../net/gsWire.js';
import { showFollowUp } from '../ui/hitNumbers.js';
import { onLockOpened } from '../systems/lockpick/lockpickHeard.js';
import { isWorldRoom, isCellRoom, whoIdOf } from '../net/wire.js';
import { STEP_UNITS_PER_M } from '../net/realm/stepLaw.js';
import { gsAddressOf } from '../net/gsAddress.js';
import { registerCommand } from '../systems/consoleCommands.js';
import { timeScale } from '../systems/timeScale.js';
import { jumpSpellLift } from '../systems/skills.js';
import { runSpeedMult, footSpeedMult, flySpeedMult } from '../player/motor.js';
import { createGsFoesHost } from './gsFoesHost.js';
import { createGsFileCheck } from './gsFileCheck.js';
import { createGsMagicHost } from './gsMagicHost.js';
import { createGsLootHost } from './gsLootHost.js';
import { createGsVitalsHost } from './gsVitalsHost.js';
import { createGsLedHost } from './gsLedHost.js';
import { createGsGemHost } from './gsGemHost.js';
import { createGsWearHost } from './gsWearHost.js';
import { setCellsServed, setStoodRoom } from '../systems/ledDoor.js';
import { createGsPassAsk } from './gsPassAsk.js';
import { startCombatFeel } from './combatFeelHost.js';
import { placeInRoom } from '../net/roomPlace.js';
import { gsSheetOf } from '../net/gsSheet.js';
import { playerEntity, setStaffListener, staffPowers } from '../characters/playerEntity.js';
import { askCheckpoint } from '../systems/online/onlineCheckpointClock.js';
import { setPracticeFree, setPracticeRoom } from '../systems/practiceDoor.js';
import { setDeedDoor, deedHeard, tellDeed } from '../systems/deedDoor.js';
import { setTongueHeld } from '../systems/tongueDoor.js';
import { BUILD_TAG } from '../buildTag.js';
import { CLOSE_OLD_PAGE } from '../net/pageBuild.js';
import { pageOutdated } from '../ui/updateScreen.js';
import { deedMarkOf } from '../net/gsDeedLaw.js';
import { setGsPullSay } from './gsStaffPull.js';
import { createMarkTell } from './gsMarkTell.js';
import { createTripTell } from './gsTripTell.js';
import { createGsRenownUp } from '../net/gsRenownUp.js';
import { pageParam } from '../systems/pageQuery.js';
import { firstRealmServer } from '../net/realmHosts.js';
import { GS_TOKEN_ROOM } from '../net/accountClient.js';

export const SEND_MS = 50;
export const RETRY_MS = 3000;
/** The motor's own ways of placing or pushing the body: each one re-anchors the server. */
export const PLACEMENTS = Object.freeze(['spawn', 'pinFeet', 'carryBy', 'offsetOrigin', 'restoreFall', 'blowPush', 'blowKnockDown', 'techniqueLaunch']);

/** The game server the page's link names (`?gs=`), where it is a realm's own or one on this machine
 *  (net/realmHosts.js): the host hands it the player's sign-in. Any other is read as none, so the relay's is joined. */
const pageGs = () => firstRealmServer([pageParam('gs')], 'gameServer');

/** The jump boost of the body's own skill, abilities and gear, without a Jump spell: what the hello claims. */
export const jumpBase = (motor, entity = null) => (motor.jumpBoost ? motor.jumpBoost() - (motor.enhancedJumping?.() ? jumpSpellLift(entity) : 0) : 1);

/**
 * Movement the server does not model yet, which it holds only to a speed and the walls. A PvP cap
 * is not here: it only slows a body, and the server flags only a client ahead of it. `held` is the
 * stats the server runs this body on: a buff past them is movement it cannot replay either. A
 * flight or a push keeps a speed the server's body never had, a slow fall or a Jump spell moves
 * the body as the server's does not, a swim stroke moves it outside the motor's step, and a
 * potion's Swift Swim swims faster than the stats the server replays.
 */
export function unmodelled(motor, held = null) {
  const stats = motor.stats;
  return !!(motor.onWall || motor._pkMove || motor.levitating || motor.riding || motor.climb?.isClimbing
    || motor.techFlight || motor._pkLeap || motor._pushX || motor._pushZ || motor.slowFalling || motor.enhancedJumping?.()
    || motor.movedByStroke
    || (motor.waterWalking && motor.waterSurfaceY != null) || (motor.swimming && (motor.swimSpeedScale > 1 || (stats.swimBoost ?? 1) > 1))
    || timeScale() !== 1 || runSpeedMult() !== 1 || footSpeedMult() !== 1 || flySpeedMult() !== 1
    || (held && (stats.speed > held.speed || stats.running > held.running || stats.swimming > held.swimming || (stats.stride ?? 1) > (held.stride ?? 1) || (stats.walkStride ?? 1) > (held.walkStride ?? 1)))
    || (held?.jump != null && jumpBase(motor) > held.jump));
}

/** Whether the player's weapon is sheathed in the dungeon's hands, which a served room's language check reads. */
export const sheathedHand = (/** @type {any} */ modes) => modes?.dungeonCtx?.weaponRig?.()?.playerWeapon?.sheathed === true;

/** A power's follow-up the server rolled (gsWire.js readGsFollowUp), shown as the page's own: its number and its name. */
export function showServedFollowUp(/** @type {{ d: number, w: string }|null} */ fu) {
  if (fu) showFollowUp(fu.d, fu.w);
}

/**
 * Where the room's frame stands: a building is judged in its own frame, turned as it stands but at
 * no place, so the server needs no town layout. Zero for a dungeon; null while a building is still
 * being built. `turn` is the frame's [m0, m2, m8, m10], for the server to check against its own.
 * The open world's frame is the world's own metres: `to` tells a point of the page in it, by
 * `toWorld`, the host's word for a point in the map's units (x and z) and its height.
 */
export function roomFrame(modes, toWorld = null) {
  if (modes?.mode === 'exterior') return toWorld ? { to: (p) => worldMetres(toWorld(p)), turn: null } : null;
  if (modes?.mode !== 'interior') return { at: [0, 0, 0], turn: null };
  const ctx = modes.interiorCtx;
  const m = ctx?.origin;
  return m ? { at: [m[12], m[13], m[14]], turn: [m[0], m[2], m[8], m[10]] } : null;
}

/** A point the host told in the map's units, in metres: x and z by the map's scale, the height as it is. */
export const worldMetres = (w) => [w[0] / STEP_UNITS_PER_M, w[1], w[2] / STEP_UNITS_PER_M];
/** How long after a room's first body report its foes are asked for, in milliseconds: the room steps the report
 *  on its next tick, and an ask that came before that has no body to be placed by. */
export const LED_BODY_MS = 250;
/** The close a server gives a room its reach does not hold (game-server/src/gameServer.js CLOSE_BAD_ROOM). */
export const CLOSE_ROOM_SHUT = 4003;

/** The live level's ActionSystem (its doors and platforms), or null outside a dungeon or a building. */
export const liveActions = (modes) =>
  (modes?.mode === 'dungeon' ? modes.dungeonCtx?.actions : modes?.mode === 'interior' ? modes.interiorCtx?.actions : null) ?? null;

// The room the session's minter keeps the game server under (net/accountClient.js). The server spends a token once in
// all its rooms, so to the minter it is one room: a token a hello carried there is never handed to it again.
export { GS_TOKEN_ROOM };

/**
 * Tokens come from the online session's own minter, so the game server believes what the relay does.
 * `modes` is the world's mode machine, read for the level's doors. `entity` is the player whose sheet the hello claims.
 * @param {any} motor @param {() => any} session @param {any} [modes]
 * `feel` hears every frame the socket sends and takes (combatFeelHost.js). `rand` is Math.random's shape, for the
 * wait before a failed mint is tried again. `toWorld` tells a scene point in the map's units: with it a cell is joined.
 * @param {{ mint?: (room: string) => any, url?: string|null, WebSocketImpl?: any, now?: () => number, log?: (line: string) => void, entity?: any, feel?: any, rand?: () => number }} [opts] @param {((p: number[]) => number[]) | null} [toWorld]
 */
export function createGsShadowHost(motor, session, modes = null, { mint = () => session()?.mintToken?.(GS_TOKEN_ROOM) ?? null, url = pageGs(), WebSocketImpl = globalThis.WebSocket, now = () => performance.now(), log = console.info, entity = playerEntity, feel = null, rand = Math.random } = {}, toWorld = null) {
  if (!url) return null;
  /** Whether this server takes the open world's cells: one refusal says no, for the page's life. */
  let cells = typeof toWorld === 'function';
  // a new host has heard nothing of the server's reach yet: the open world's fights are taken to be the server's
  setCellsServed(true);
  const frameNow = () => roomFrame(modes, toWorld);
  const playUrl = url.endsWith('/play') ? url : `${url.replace(/\/$/, '')}/play`;
  let ws = null;
  let wsRoom = null;
  let open = false;
  let retryAt = 0;
  let lastSend = 0;
  let frames = [];
  /** The frames on which the body jumped: the server's body jumps on these alone. */
  let jumps = [];
  let free = false;
  let anchor = true;
  let failed = false;
  let unminted = false;
  let held = null;
  /** Whether the welcome said the server corrects, the last fix this body obeyed, and one waiting for the next update. */
  let enforce = false;
  let fixN = 0;
  let fix = null;
  /** The relay id the server's seat answers to: the hello's, then the last `id` frame's, and the relay's pass sent with it. */
  let named = null;
  let passSent = null;
  /** The relay's pass for this session's id in `room`, from that room's welcome (gsPass.js); null until it comes. */
  const passOf = (room) => {
    const p = session()?.gsPass;
    return p && p.room === room ? p.pass : null;
  };
  /** The relay asked for that pass again when the seat goes unnamed or the pass runs out soon (gsPassAsk.js). */
  const passAsk = createGsPassAsk({ ask: () => session()?.askGsPass?.() === true, now });
  const mirrored = new WeakSet();
  const send = (f) => {
    if (!open) return false;
    ws.send(JSON.stringify(f));
    feel?.said(f);
    return true;
  };
  // a staff member's pull goes up on this socket before its ask to the relay (gsStaffPull.js)
  setGsPullSay(send);
  // a Recall's anchor laid in a dungeon is told on it too, so the Recall back is a cause the server knows
  const marks = createMarkTell({ entity, motor, toWorld });
  // and the line a journey walks, at the pace the server decides for a cell's body (gsTripTell.js)
  const trips = createTripTell({ at: () => frameNow()?.to?.(motor.pos) ?? null });
  // a Renown level signed while the player stands in the room goes up on it too, so its seat stands at it (gsRenownUp.js)
  const renownUp = createGsRenownUp();
  const foes = createGsFoesHost(session, modes, { send, log });
  const files = createGsFileCheck({ send, log });
  // a batch sent free is never stepped, so the server counts none of its motion and the page counts it
  setPracticeFree(() => free || unmodelled(motor, held));
  const magic = createGsMagicHost(modes, { live: () => foes.live, send, entity, frameOf: frameNow });
  const loot = createGsLootHost(modes, { send, log });
  const vitals = createGsVitalsHost(modes, { live: () => foes.live, send, entity, now, castSeen: () => magic.seen });
  // the foes of the page's own pool that the server holds (gsLedHost.js): a building's, where the welcome says foes
  /** When this room's seat was first told where the body stands: a foe is asked for a few server ticks after it. */
  let bodyAt = null;
  const led = createGsLedHost(modes, { send, selfId: () => session()?.id ?? null, frameOf: frameNow, now, log, bodyTold: () => bodyAt != null && now() - bodyAt >= LED_BODY_MS, lootLane: () => loot.lane, entity, body: () => motor?.pos ?? null });
  // what the special gems did in the server's room, and what only the page knows of them
  const gems = createGsGemHost(modes, { send, entity, now, body: () => motor?.pos ?? null, frameOf: frameNow, heldBy: led.heldBy });
  // what the player wears is the server's: each set told, a refused one laid back, the others worn as it holds them
  const wear = createGsWearHost({ send, entity, session, now });
  log(`[gs] on: dungeons and buildings shadow on ${playUrl}`);
  // A staff member's /heal and /god go up as they are used: the server that counts this health takes no heal back
  // and holds its count under /god. It hears them only from a seat whose token names it staff.
  const staffFrame = (word) => ({ t: 'staff', k: word.k, ...(word.k === 'god' ? { on: word.on ? 1 : 0 } : {}) });
  setStaffListener((word) => send(staffFrame(word)));
  // A lock opened names the picks that snapped on it, which the server counts with the lock (game-server/src/acts.js).
  onLockOpened(({ key, snaps }) => {
    const frame = pickFrameOf(key, snaps);
    if (frame) send(frame);
  });
  // a pocket, a question's tone, a plea and a front door go up where the server runs the room (seatDeeds.js)
  setDeedDoor({ live: () => open && foes.live, send });
  // a held foe's first meeting with the player is the server's language roll where the home holds every skill
  setTongueHeld((ai) => led.door.ofAi(ai));
  onLockOpened(({ key, snaps }) => String(key).startsWith('front:') && tellDeed({ k: 'dr', m: deedMarkOf(String(key).slice(6)), sn: Math.max(0, Math.trunc(Number(snaps)) || 0) }));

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

  /**
   * A mint that gave no token lets the room go, so the pump mints for it again once RETRY_MS and the minter's own hold
   * are both over, and up to half as long again, so pages that failed together do not ask together. Said once a streak.
   */
  const mintFailed = (room, line) => {
    if (wsRoom !== room) return;
    if (!unminted) log(line);
    unminted = true;
    wsRoom = null;
    retryAt = now() + Math.max(RETRY_MS, session()?.mintToken?.coolMs?.() ?? 0) * (1 + rand() / 2);
  };

  const connect = (room) => {
    try { ws?.close(1000, 'leaving'); } catch { /* already closed */ }
    ws = null;
    open = false;
    enforce = false;
    fix = null;
    foes.stop();
    loot.stop();
    vitals.stop();
    led.stop();
    wear.stop();
    wsRoom = room;
    setStoodRoom(room);
    if (!room) return;
    if (isCellRoom(room) && !cells) return;
    if (!isWorldRoom(room) && !isCellRoom(room)) return log(`[gs] ${room} is not a dungeon, a building or a cell: nothing to shadow`);
    // A spell cast at the door is in no record until a checkpoint, and the server reads the record for this dungeon.
    if (room.startsWith('dungeon:')) askCheckpoint();
    Promise.resolve(mint(room)).then((tok) => {
      if (wsRoom !== room) return;
      if (!tok) return mintFailed(room, `[gs] no identity token (${session()?.mintToken?.lastWhy ?? 'not signed in'}) - sign in to shadow movement`);
      unminted = false;
      const sock = new WebSocketImpl(playUrl);
      ws = sock;
      const stats = motor.stats;
      // The relay id names this player in the server's foes stream, so a foe hunting it is known as its own. A server
      // that holds the relay's key takes the id only with the relay's pass for it.
      const id = session()?.id;
      named = typeof id === 'string' ? id : null;
      passSent = passOf(room);
      // The sheet is read only when the server holds no record for this character, and only where it is weaker.
      const sheet = gsSheetOf(entity);
      sock.onopen = () => {
        sock.send(JSON.stringify({ t: 'hello', tok, room, ...(named ? { id: named } : {}), ...(passSent ? { pass: passSent } : {}), stats: { speed: stats.speed, running: stats.running, swimming: stats.swimming, jump: jumpBase(motor, entity), stride: stats.stride ?? 1, walkStride: stats.walkStride ?? 1 }, ...(sheet ? { sheet } : {}), ...vitals.hello(), bt: BUILD_TAG }));
        session()?.mintToken?.opened?.(GS_TOKEN_ROOM, tok);
      };
      sock.onmessage = (e) => {
        if (ws !== sock) return;
        const frame = JSON.parse(String(e.data));
        feel?.heard(frame);
        if (frame.t === 'welcome') {
          open = true;
          anchor = true;
          failed = false;
          held = frame.stats ?? null;
          enforce = frame.enforce === true;
          fixN = 0;
          fix = null;
          sendActs(liveActions(modes)?.collectSaveData());
          log(`[gs] shadowing ${room}${enforce ? ': the server corrects movement' : ''}`);
          if (passSent && frame.id !== undefined && frame.id !== named) log(`[gs] the server did not take the relay's pass for ${named}`);
          // a seat is unnamed for want of a pass only when the server was given one: a hello that beat the relay's
          // pass sends it up in an `id` frame (renewId), and the answer says
          if (passSent && frame.id !== undefined) passAsk.heard(frame.id !== null && frame.id === named);
          foes.welcome(frame.foes === true);
          loot.welcome(frame.loot, frame.lb === 1);
          vitals.welcome(frame.foes === true && frame.vt === 1);
          magic.welcome();
          renownUp.welcome();
          trips.welcome();
          bodyAt = null;
          led.welcome(frame.foes === true, room);
          gems.welcome(frame.foes === true);
          wear.welcome();
          // a new room's count knows nothing of a /god said before it
          if (staffPowers().god) send(staffFrame({ k: 'god', on: true }));
        } else if (frame.t === 'foes') {
          // a dungeon's own foes the server holds are the led host's; the rest of its stream is the dungeon's
          led.foes(frame.data);
          foes.apply(led.rest(frame.data));
        }
        else if (frame.t === 'stood') led.stood(frame);
        else if (frame.t === 'loot') {
          loot.apply(frame);
          led.loot(readGsLoot(frame));
        }
        else if (frame.t === 'blow') led.blow(frame) || foes.blow(frame);
        else if (frame.t === 'maul') led.maul(frame);
        // a power's follow-up the server rolled on a blow it rolled: its number, as the page's own shows one
        else if (frame.t === 'fu') showServedFollowUp(readGsFollowUp(frame));
        else if (frame.t === 'gem') gems.hear(frame);
        else if (frame.t === 'files') void files.check(frame);
        else if (frame.t === 'harm') vitals.saw(frame, () => foes.harm(frame, magic.landing) || led.harm(frame));
        else if (frame.t === 'vit') vitals.apply(frame);
        else if (frame.t === 'gain') magic.gain(frame);
        else if (frame.t === 'fx') vitals.saw(frame, () => magic.rounds(frame));
        else if (frame.t === 'spell') magic.verdict(frame);
        else if (frame.t === 'calm') foes.calm(frame);
        else if (frame.t === 'worn') wear.worn(frame);
        else if (frame.t === 'kit') wear.kit(frame);
        else if (frame.t === 'deed') deedHeard(frame);
        else if (frame.t === 'flag') log(`[gs] flagged: ${frame.why} ${frame.metres} m at ${frame.at.join(', ')}`);
        // a record read after the welcome: the body runs on its stats from now (game-server/src/seatUnread.js)
        else if (frame.t === 'stats') held = frame.stats ?? held;
        else if (frame.t === 'id') {
          if (passSent) passAsk.heard(frame.ok === 1);
          if (frame.ok === 0) log(`[gs] the server refused relay id ${named}: the seat answers to ${frame.id ?? 'no id'}`);
        }
        else if (frame.t === 'fix' && enforce) fix = readFix(frame) ?? fix;
        else if (frame.t === 'state' && enforce && Array.isArray(frame.a)) liveActions(modes)?.applyRemote(frame.a);
        vitals.pump(now());
      };
      sock.onclose = (e) => {
        if (ws !== sock) return;
        foes.stop();
        loot.stop();
        vitals.stop();
        led.stop();
        gems.stop();
        wear.stop();
        if (e?.code === CLOSE_ROOM_SHUT && isCellRoom(room)) {
          // the server's reach stops at the doors: the open world's fights stay the page's, and it knocks no more
          log('[gs] the server does not run the open world here');
          cells = false;
          setCellsServed(false);
          ws = null;
          open = false;
          return;
        }
        if (e?.code === CLOSE_NO_WALLS) {
          log(`[gs] the server has no walls for ${room}: run gs_place`);
          ws = null;
          open = false;
          return;
        }
        // a server of a newer build seats no page of this one: the site is asked for it, and the knocks go on
        if (e?.code === CLOSE_OLD_PAGE) pageOutdated();
        // Once a streak: a server that is down would say so every retry.
        if (!failed) log(`[gs] ${open ? 'lost' : 'could not join'} ${playUrl} (close ${e?.code ?? '?'}${e?.reason ? ` ${e.reason}` : ''}) - retrying`);
        failed = true;
        ws = null;
        open = false;
        wsRoom = null;
        retryAt = now() + RETRY_MS;
      };
    }, (err) => mintFailed(room, `[gs] the token mint failed: ${err?.message ?? err}`));
  };

  /**
   * The session's relay id, or the relay's pass for it, is not what the seat last heard: the seat is told on this socket,
   * with no new hello. A pass comes after the hello when the game server's welcome beat the relay's.
   */
  const renewId = () => {
    const id = session()?.id;
    const pass = passOf(wsRoom);
    if ((id === named && pass === passSent) || !whoIdOf({ id })) return;
    named = id;
    passSent = pass;
    ws.send(JSON.stringify({ t: 'id', id, ...(pass ? { pass } : {}) }));
  };

  const pump = () => {
    mirrorActs(session());
    foes.route(session());
    const room = session()?.room ?? null;
    if (room !== wsRoom && now() >= retryAt) connect(room);
    if (open) renewId();
    if (open) passAsk.pump(passOf(wsRoom));
    // before the report, which may show what the layer moved
    if (open) renownUp.pump(session()?.heldRenown?.() ?? null, send);
    if (open) vitals.pump(now());
    if (open) led.pump(now());
    if (open) gems.pump();
    if (open) wear.pump();
    if (open) feel?.pump(send);
    if (open) marks.pump(send);
    if (open) trips.pump(send);
    const frame = open ? frameNow() : null;
    if (!frame) {
      frames = [];
      jumps = [];
      anchor = true;
      return;
    }
    if (now() - lastSend < SEND_MS && frames.length < IN_FRAMES_MAX) return;
    const at = frame.at;
    // a cell's frame is the world's own metres, and it has no water level of the room's
    const p = placeInRoom(frame, motor.pos);
    const w = frame.to || motor.waterSurfaceY == null ? null : motor.waterSurfaceY - at[1];
    // A batch the server does not replay leaves its step clock behind, so it is told where this one stands.
    const a = free || anchor ? { a: motor._acc ?? 0 } : {};
    // Crouch is a key that toggles, and the server steps none it does not replay, so it is told how the body ends (`c`).
    const crouched = motor.crouching ? 1 : 0;
    ws.send(JSON.stringify({ t: 'in', f: frames, j: jumps, p, w, free, anchor, c: crouched, ...a, ...(sheathedHand(modes) ? { h: 1 } : {}), ...(fixN ? { n: fixN } : {}), ...(anchor && frame.turn ? { o: frame.turn } : {}) }));
    frames = [];
    jumps = [];
    free = false;
    anchor = false;
    lastSend = now();
    bodyAt ??= lastSend;
  };

  /**
   * Stands the body where the fix says, through the motor's spawn: a placement, so the fall starts
   * afresh there and no speed is kept. What it had not sent is from before the fix, which the
   * server reads as starting from it; the spawn is the fix's own, not a placement to tell of.
   */
  const obey = () => {
    const frame = open ? frameNow() : null;
    if (!frame?.at) return;
    const { n, p, why } = fix;
    fix = null;
    motor.spawn(p[0] + frame.at[0], p[1] + frame.at[1], p[2] + frame.at[2]);
    fixN = n;
    frames = [];
    jumps = [];
    free = false;
    anchor = false;
    log(`[gs] the server put you back (${why})`);
  };

  const update = motor.update.bind(motor);
  motor.update = (dt, input, yaw, pitch = 0) => {
    if (fix) obey();
    update(dt, input, yaw, pitch);
    if (motor.jumped) jumps.push(frames.length);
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

  return { url: playUrl, get room() { return wsRoom; }, get open() { return open; }, get enforce() { return enforce; }, get fixN() { return fixN; }, get foes() { return foes.live; } };
}

/**
 * The shadow host for this page. `?gs=` names the game server. Without it, the first welcome whose relay names one
 * (the session's `gsAt`) starts the host on that address, as if the page had named it, so a page that left the
 * parameter out still joins. The page's own address wins, and the first one stays until the page reloads. Each goes
 * through gsAddressOf: one it refuses starts nothing and is logged once. Answers `{ host }`, null until it starts.
 * @param {any} motor @param {() => any} session @param {any} [modes] @param {Record<string, any>} [opts] createGsShadowHost's
 * @param {((p: number[]) => number[]) | null} [toWorld] createGsShadowHost's
 */
export function startGsShadowHost(motor, session, modes = null, opts = {}, toWorld = null) {
  const log = opts.log ?? console.warn;
  let refused = false;
  const usable = (value, from) => {
    const address = gsAddressOf(value);
    if (!address && value && !refused) log(`[gs] ${from} names no game server address this page can join: ${String(value).slice(0, 80)}`);
    if (!address && value) refused = true;
    return address;
  };
  const asked = opts.url === undefined ? pageGs() : opts.url;
  const page = usable(asked, 'the page');
  // The combat feel stands whether or not a game server is joined: a room a client hosts is measured too.
  const felt = { feel: startCombatFeel({ motor, session, modes }), ...opts };
  // and the page names its room to its home, which asks it about a mentor where no game server runs the room
  setPracticeRoom(session);
  let host = page ? createGsShadowHost(motor, session, modes, { ...felt, url: page }, toWorld) : null;
  if (!asked && typeof motor?.update === 'function') {
    const update = motor.update.bind(motor);
    motor.update = (...args) => {
      const out = update(...args);
      const named = host || refused ? null : usable(session()?.gsAt, 'the relay');
      if (named) host = createGsShadowHost(motor, session, modes, { ...felt, url: named }, toWorld);
      return out;
    };
  }
  return { get host() { return host; } };
}
