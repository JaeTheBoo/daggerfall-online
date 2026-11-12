// The town layout editor mounted over the streaming world (`?layout`, with `?wg2=` and the town's region). It takes the
// host's in-world editor slot (`poiEditor`), so the frame drives it as it drives the POI editor: the eye its own, the
// body held, its lines drawn after the world. It waits for the world to stand the town's region, takes the body to the
// town, and opens over it. Leaving: back to the body, or onto the ground under the camera. Never online: a room
// stands the published ground alone.
import { actionOf, isTextEntryTarget } from '../ui/input.js';
import { createPoiEditorRouter, POI_EDITOR_EVENTS } from './poiEditorHost.js';
import { createTownLayoutEditor } from './townLayoutEditor.js';
import { createTownLayoutLive } from './townLayoutLive.js';
import { createTownLayoutPanel } from '../ui/townLayout/townLayoutPanel.js';
import { cursorActive, releaseLook, requestLook, setCursorActive } from '../player/pointerLock.js';
import { fieldOfView } from '../ui/viewSettings.js';
import { floorLanding, heldInSolid, openGroundNear } from '../player/enterExit.js';
import { holdHotbarKeys } from '../ui/enhanced/enhancedHotbar.js';
import { isOnFoot } from '../systems/transport.js';
import { overlayOpen } from '../ui/enhanced/enhancedOverlays.js';
import { PoiGizmoPass } from '../render/poiGizmoPass.js';
import { registerPlayerDamageMod } from '../characters/playerEntity.js';
import { worldViewportRect } from '../ui/hud/hudLarge.js';
import { hudRenderEnabled, toggleHudRender } from '../ui/hud/hudShortcuts.js';
import { isOnlinePage } from '../systems/online/onlineLane.js';
import { appStorage } from '../systems/appStorage.js';
import { gen2Regions } from '../world/gen2/gen2Ground.js';
import { TEST_SETTLEMENTS } from '../world/gen2/settle/testSettlements.js';
import { settlementOnPixel } from '../world/settlement/settlementPlaces.js';
import TOWN_LEDGER from '../world/gen2/data/townBooks.json' with { type: 'json' };
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';

/** The browser's store of laid-out towns, a region at a time. */
export const TOWN_LAYOUT_STORE = 'dfo.townLayout.';

/** Mounted when the page asks (`?layout`, or `?layout=<town id>`; never beside `?editor`, the POI editor's).
 *  @param {any} host the POI editor mount's own bag (scenes/poiEditorMount.js) @param {URLSearchParams} params the page's
 *  query @param {any} terrainGen the terrain client (its bakes installed again) @param {any} swap pixels built behind their view */
export function createTownLayoutMount(host, params, terrainGen, swap) {
  const { _mode, _teleportToPixel, built, cam, canvas, climbFeel, collider, csaRuntime, gamePaused, keys, latch, player, pointerSurfaces, renderer, state, surfaceAt, townTalk, tvSeaY, walkMode } = host;
  const store = {
    read(/** @type {string} */ region) { try { return JSON.parse(appStorage()?.getItem(`${TOWN_LAYOUT_STORE}${region}`) ?? '{}') ?? {}; } catch { return {}; } },
    write(/** @type {string} */ region, /** @type {any} */ towns) { try { appStorage()?.setItem(`${TOWN_LAYOUT_STORE}${region}`, JSON.stringify(towns)); } catch { /* a private window keeps nothing: the files still save */ } },
  };

  /** Mount it, to open over a town (its id; null the first the world holds) once the world stands its region. @param {string|null} townId */
  function mountTownLayout(townId) {
    if (isOnlinePage(globalThis.location?.search ?? '')) return;
    let panel = null;
    const live = createTownLayoutLive({ install: (bakes) => terrainGen.setWg2(bakes), rebuild: (pixels) => swap.rebuild(pixels, { front: true }) });
    const editor = createTownLayoutEditor({
      view: () => (host._lastProj && host._lastView ? {
        proj: host._lastProj, view: host._lastView, eye: cam.pos, fovY: fieldOfView() + climbFeel.fovRad(), w: canvas.clientWidth, h: canvas.clientHeight,
        rect: worldViewportRect(canvas.clientWidth, canvas.clientHeight), canvasRect: canvas.getBoundingClientRect(),
      } : null),
      translation: (px, py, out) => state.pixelTranslation(px, py, out),
      surfaceAt: (x, z) => surfaceAt(x, z),
      live, store,
      towns: () => TEST_SETTLEMENTS,
      held: (px, py) => settlementOnPixel(px, py)?.name ?? null,
      ordinals: () => Object.values(TOWN_LEDGER.towns ?? {}).map((row) => row.ordinal),
      pass: new PoiGizmoPass(renderer.gl),
      viewport: () => renderer.worldViewportPx,
      actionOf: (e) => actionOf(e, keys),
      onChange: () => panel?.refresh(),
      onHover: (why) => panel?.hover(why),
      gone: () => _mode() !== 'exterior',
      onGone: () => exit('away'),
    });
    registerPlayerDamageMod('town-layout', (_, dmg) => (editor.active() ? 0 : dmg));   // the body left standing takes no blow
    const route = createPoiEditorRouter({ editor, canvas, cam, acts: () => null, owns: (target) => !!panel?.owns(target), overlayUp: () => townTalk.overlayActive, textEntry: isTextEntryTarget, win: window });
    let from = null, cursorWas = false, hotbarKeysBack = null, hudWas = true;
    const worldKeysUp = () => { keys.clear(); for (const ring of Object.values(latch.edge)) /** @type {Set<any>} */ (ring).clear(); };
    function enter() {
      if (editor.active()) return;
      if (_mode() !== 'exterior' || host.travelView?.active || !isOnFoot(player.transportMode) || !!csaRuntime?.isSailing?.()) {
        townTalk.say('The town layout editor opens outdoors, on foot.');
        return;
      }
      from = { yaw: cam.yaw, pitch: cam.pitch };
      cursorWas = cursorActive();
      setCursorActive(true);
      releaseLook();
      hotbarKeysBack = holdHotbarKeys();
      worldKeysUp();
      hudWas = hudRenderEnabled();
      if (hudWas) toggleHudRender();   // the game's own HUD switch (F10): the town under the camera, the panels over it
      for (const type of POI_EDITOR_EVENTS) window.addEventListener(type, route.onEvent, { capture: true, passive: false });
      if (!editor.enter(townId)) { leaveListeners(); townTalk.say('No World 2.0 town is in the world. Open the game with ?wg2= and a region.'); return; }
      panel.setOn(true);
    }
    function leaveListeners() {
      for (const type of POI_EDITOR_EVENTS) window.removeEventListener(type, route.onEvent, { capture: true });
      if (hudWas && !hudRenderEnabled()) toggleHudRender();
      hotbarKeysBack?.(); hotbarKeysBack = null;
      setCursorActive(cursorWas);
    }
    /** Leaving: 'back' to the body, 'here' onto the ground under the camera, 'away' as the world changed under it. */
    function exit(/** @type {string} */ how) {
      if (!editor.active()) return;
      let landing = null;
      if (how === 'here' && walkMode) {
        const below = surfaceAt(cam.pos[0], cam.pos[2]);
        if (!Number.isFinite(below)) { townTalk.say('The ground here has not loaded yet.'); return; }
        landing = floorLanding(collider, [cam.pos[0], below + 3, cam.pos[2]], 10, 0);
        if (heldInSolid(collider, landing)) landing = openGroundNear(collider, landing[0], landing[2], { dry: (floor) => floor >= tvSeaY() }) ?? landing;
      }
      editor.exit();
      panel.setOn(false);
      for (const type of POI_EDITOR_EVENTS) window.removeEventListener(type, route.onEvent, { capture: true });
      hotbarKeysBack?.(); hotbarKeysBack = null;
      if (hudWas && !hudRenderEnabled()) toggleHudRender();
      worldKeysUp();
      if (landing) { player.spawn(landing[0], landing[1], landing[2]); host.playerSpawned = true; }
      else if (from && how !== 'away') {
        cam.yaw = from.yaw; cam.pitch = from.pitch;
        const zero = state.pixelTranslation(0, 0, [0, 0, 0]), px = Math.floor((player.pos[0] - zero[0]) / TERRAIN_SIZE), py = Math.ceil((zero[2] - player.pos[2]) / TERRAIN_SIZE);
        if (walkMode && !built.has(`${px},${py}`)) _teleportToPixel(px, py, null, { grounded: true }).catch((e) => console.warn('[layout] back to the body', e?.message ?? e));
      }
      if (walkMode && how !== 'away') cam.pos = player.eyeAt();
      setCursorActive(cursorWas);
      townTalk.say('Ctrl+Shift+L opens the town layout editor again.');
      if (!cursorWas && !gamePaused() && !pointerSurfaces.size && !(host.modes?.modalWindowUp?.() ?? false) && !overlayOpen()) requestLook(canvas);
    }
    panel = createTownLayoutPanel({ editor, onExit: exit });
    for (const type of ['keydown', 'keyup']) panel.root.addEventListener(type, route.onPanelKey);
    document.body.append(panel.root);
    host.poiEditor = editor;
    host.poiEditorLeave = exit;
    // the world first: its region installed, the body stood outdoors; then the body to the town, and the editor over it
    const saved = () => TEST_SETTLEMENTS.flatMap((one) => Object.values(store.read(one.region))).map((entry) => /** @type {any} */ (entry).spec);
    const spec = () => [...TEST_SETTLEMENTS, ...saved()].find((one) => one?.id === townId) ?? TEST_SETTLEMENTS.find((one) => gen2Regions().some((region) => region.id === one.region));
    let went = false;
    const wait = globalThis.setInterval(() => {
      const town = spec();
      if (!host.playerSpawned || _mode() !== 'exterior' || !town || !gen2Regions().some((region) => region.id === town.region)) return;
      if (!went) {
        went = true;
        _teleportToPixel(Math.floor(town.x), Math.floor(town.y), null, { grounded: true }).then(() => { globalThis.clearInterval(wait); enter(); }, (e) => { globalThis.clearInterval(wait); console.warn('[layout] to the town', e?.message ?? e); enter(); });
      }
    }, 500);
    window.addEventListener('keydown', (e) => { if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'l' && !editor.active() && went) { e.preventDefault(); enter(); } });   // back in after leaving
  }
  if (params?.has?.('layout') && !params.has('editor')) mountTownLayout(params.get('layout') || null);
  return { mountTownLayout };
}
