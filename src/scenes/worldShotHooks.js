// HOST-SPLIT: moved verbatim out of src/scenes/world.js's bootWorld (bible/01-Overview/Host-Split.md) by tools/hostMove.mjs.
// The host constructs it where the code stood. What it reads of the host's scope comes through `host`: the
// settled names by value at construction, every live one (a `let` someone writes, a `const` made below) read at its
// use as `host.<name>` - as the code read them where it was.
import { areEnemiesNearby } from '../systems/encounters.js';
import { arenaLadderRestore, exhibitionFor } from '../systems/arena/arenaLadder.js';
import { forestAt } from '../world/terrain/terrainNature.js';
import { GRASS_TONES, GRASS_TONES_CLASSIC } from '../render/labGrass.js';
import { pastBayPlacesIn } from '../world/pastBayPlaces.js';
import { playerEntity } from '../characters/playerEntity.js';
import { PUDDLE_RECORDS, puddleWetAt } from '../world/puddleMask.js';
import { REPOSITION } from '../systems/ship.js';
import { SEASON } from '../world/climateSwaps.js';
import { surfaceNormalAt, TERRAIN_TILE_DIM } from '../world/terrain/terrainSurface.js';
import { WATER_DRAW_MASK_TABLE, waterCorners } from '../world/water/waterCorners.js';
import { worldMinutes } from '../systems/worldTick.js';
import { timeScale as worldTimeScale } from '../systems/timeScale.js';

/** @param {any} host */
export function createWorldShotHooks(host) {
  const {
    _teleportToPixel,
    arenaBouts,
    arenaCityPixel,
    arenaCityStage,
    arenaGate,
    arenaHerald,
    arenaHeraldAt,
    arenaStageNow,
    buildPixel,
    buildingDoors,
    built,
    cam,
    csaActivationPick,
    csaRuntime,
    deepWaters,
    destroyPixel,
    duelEnemyNear,
    exteriorFoePool,
    gamePaused,
    grassRecords,
    groundPuddles,
    heightAt,
    inFlight,
    labGrass,
    locationIndex,
    lookFilter,
    pauseDoorHooks,
    player,
    playerTravelPixel,
    queue,
    renderer,
    shotMode,
    state,
    townTalk,
    walkMode,
  } = host;
  // Shot-mode hooks: __move displaces the camera; __streamIdle reports
  // whether the build queue has drained.
  if (shotMode) {
    window.__move = (dx, dy, dz) => {
      cam.pos[0] += dx;
      cam.pos[1] += dy;
      cam.pos[2] += dz;
    };
    window.__pose = (x, y, z, yaw, pitch) => {
      // walk mode: the camera FOLLOWS the motor - move the player
      // (a bare cam.pos write is overwritten next frame; T1 probe fix)
      if (walkMode) {
        player.spawn(x, y, z);
        host.playerSpawned = true;
      } else cam.pos = [x, y, z];
      cam.yaw = yaw;
      cam.pitch = pitch;
    };
    window.__look = (yaw, pitch) => {
      cam.yaw = yaw;
      cam.pitch = pitch;
      lookFilter.settle();
    }; // CSA-F probe: the view turned in place (the helm pins the body, not the look)
    window.__streamIdle = () => queue.length === 0 && !host.building && inFlight.size === 0; // AUDIT EV: teleport builds count too - the probe told the truth only for pump's
    window.__builtCount = () => built.size;
    // LOAD-OWED probe surface (tools/pixelBuildSweep.mjs - the frame held by the probe, so nothing else runs): THE PUMP'S
    // OWN BUILD driven over the map, one pixel at a time - the stream re-centred on it as a teleport re-centres it (every
    // pixel down, the grid inited there), then `buildPixel`, a throw answered as the pump's catch answers it (torn down,
    // let go) and handed back with its stack. `again`: built, torn down and built once more, as a re-skin or a return
    // rebuilds a pixel after its release; `swap`: that rebuild under the other season (tickSeason's flip, both seasons'
    // sets in the session's caches), the season put back after.
    window.__pixelBuild = async (px, py, { again = false, swap = false } = {}) => {
      await Promise.allSettled([...inFlight.values()]); // a build the stream had under way finishes first
      for (const k of [...built.keys()]) {
        const [bx, by] = k.split(',').map(Number);
        destroyPixel(bx, by, { collectLoose: false });
        state.release(bx, by);
      }
      queue.length = 0;
      state.init(px, py);
      queue.length = 0;
      const t0 = performance.now();
      const one = async () => {
        try {
          await buildPixel(px, py);
          return null;
        } catch (e) {
          destroyPixel(px, py, { collectLoose: false });
          state.release(px, py);
          return { message: String(e?.message ?? e), stack: String(e?.stack ?? '') };
        }
      };
      let error = await one();
      if (!error && (again || swap)) {
        destroyPixel(px, py, { collectLoose: false });
        const was = host.season;
        if (swap) host.season = host.season === SEASON.Winter ? SEASON.Summer : SEASON.Winter;
        try {
          error = await one();
        } finally {
          host.season = was;
        }
      }
      const p = built.get(`${px},${py}`);
      return { error, ms: Math.round(performance.now() - t0), built: !!p, location: p?.location ?? null };
    };
    window.__locationPixels = () => [...locationIndex.keys()]; // the sweep's places: every location the index stands, mods' rows with the map's
    // the sweep's journey (tools/pixelBuildSweep.mjs --journey): the Overworld raised, and the clock, its hold and the stream read
    window.__overworld = () => ({
      entered: host.travelView?.enter() ?? false,
      allowed: host.travelViewAllowed(),
      danger: !!(duelEnemyNear() || areEnemiesNearby(host.wildSeen(exteriorFoePool()))),
      paused: gamePaused(),
      modal: host.modes?.modalWindowUp?.() ?? false,
    });
    window.__journeyState = () => {
      let owed = 0;
      for (const k of state.loaded.keys()) if (!built.has(k)) owed++;
      return {
        scale: worldTimeScale(),
        held: host.tvHeld,
        why: host.tvHeldWhy,
        walking: host.tvWalking,
        view: host.travelView?.state ?? null,
        pixel: playerTravelPixel(),
        built: built.size,
        owed,
        failed: state.failed.size,
        queue: queue.length,
      };
    };

    window.__currentPixel = () => `${state.current.x},${state.current.y}`;
    // TESA2 probe surface (bible/03-World/Arena-Provinces.md): a jump to a pixel, as a fast travel lands (its start marker),
    // and what a built pixel stands - its place's name, its Arena slot, its blocks and buildings
    window.__tesaJump = (x, y) => _teleportToPixel(x, y, null, { reposition: REPOSITION.RandomStartMarker });
    // TESA13 probe surface (tools/tesa13MapProbe.mjs): the held map's read of the countryside and the lairs in a rectangle -
    // TESA15: the places the roads' regions laid
    window.__tesaPlaces = (x0, y0, x1, y1) => pastBayPlacesIn(x0, y0, x1, y1);
    window.__tesaPlace = (x, y) => {
      const b = built.get(`${x},${y}`),
        loc = locationIndex.get(`${x},${y}`);
      return {
        built: !!b,
        location: b?.location ?? null,
        arenaKey: b?.arenaSlot ? `${b.arenaSlot.provinceIndex}|${b.arenaSlot.id}` : null,
        name: loc?.name ?? null,
        arena: loc?.arena ?? null,
        mapId: loc?.mapTableData?.mapId ?? null,
        blocks: loc ? [loc.exterior?.exteriorData?.width, loc.exterior?.exteriorData?.height] : null,
        buildings: loc?.exterior?.buildings?.length ?? null,
        region: loc?.regionName ?? null,
        // TESA4: the Arena roads' layer it was painted with, whether they reached it, and the tiles the painter wrote
        roads: b
          ? {
              epoch: b.arenaRoadsEpoch,
              painted: b.arenaRoadsPainted,
              tiles: b.paths ? b.paths.reduce((n, t) => n + (t ? 1 : 0), 0) : null,
            }
          : null,
        // TESA6: its harbour byte, and the shipyard's and the lighthouse's sites its build stood
        port: loc ? (loc.exterior?.exteriorData?.portTownAndUnknown ?? 0) : null,
        portSites: b?.portSites?.length ?? null,
        country: loc?.country ?? null,
        type: loc?.mapTableData?.locationType ?? null,
      }; // TESA7: a country place's pixel, kind and template
    };
    // ARENA2 probe surface (tools/arenaProbe.mjs): the city floor's sand and the Herald's place, the bout standing (its
    // phase, its fighters' health, the crowd's mood and how many sit), and the Herald's three doors pressed as his choice
    window.__arena = () => {
      const b = arenaBouts.bout(),
        c = arenaBouts.crowd();
      return {
        centre: arenaCityPixel() ? [...arenaCityStage.centre()] : null,
        herald: arenaHeraldAt(),
        stage: arenaBouts.stageKind(),
        kind: arenaBouts.kind(),
        phase: b?.phase ?? null,
        result: b?.result ?? null,
        fighters: b
          ? b.fighters.map((f) => ({
              id: f.id,
              name: f.name,
              side: f.side,
              health: f.health,
              max: f.maxHealth,
              out: f.out,
            }))
          : [],
        mood: c?.mood ?? null,
        crowd: arenaBouts.batches().length,
        ladder: arenaLadderRestore(playerEntity.arenaLadder),
        mode: host.modes?.mode ?? 'exterior',
        near: arenaCityPixel()
          ? Math.hypot(player.pos[0] - arenaCityStage.centre()[0], player.pos[2] - arenaCityStage.centre()[2])
          : null,
        walk: !!walkMode && !!host.playerSpawned,
        hour: exhibitionFor(worldMinutes()),
        ran: host._arenaHourRun,
        pending: arenaBouts.pending()?.kind ?? null,
        frames: host._arenaFrames,
        paused: gamePaused(),
        stageNow: arenaStageNow()?.kind ?? null,
      };
    };
    window.__arenaHerald = () => arenaHerald();
    // ARENA3 probe surface (tools/arena3Probe.mjs): the gate's people and the window, the league and the purse
    window.__arenaGate = {
      recruiter: (r) => arenaGate.recruiter(r),
      bookmaker: () => arenaGate.bookmaker(),
      open: (p) => arenaGate.openWindow(p),
      board: () => arenaGate.board(),
    };
    window.__arenaLeague = () => ({
      league: playerEntity.arenaLeague ?? null,
      gold: playerEntity.goldPieces ?? 0,
      pauseDoor: !!pauseDoorHooks().arenaJoined?.(),
    });
    window.__arenaCloseOverlays = () => {
      let n = 0;
      while (townTalk.overlayActive && n < 40) {
        townTalk.closeOverlay?.();
        n++;
      }
      return n;
    }; // the tutorial's pages and the main quest's box, put away for a probe
    window.__arenaStrike = (dmg = 20) => {
      // a blow of mine on my bout's first opponent, through its pool's own door (a probe's swing)
      const b = arenaBouts.bout();
      const st = (host.modes?.mode ?? 'exterior') === 'dungeon' ? host.modes?.arenaFloorStage?.() : null;
      if (!b || !st) return false;
      const ctx = host.modes?.dungeonCtx;
      const foe = (ctx?.foes ?? ctx?.enemies ?? []).find((f) => f?.entity?.bout && !f.entity.bout.out);
      if (!foe) return false;
      ctx.damageFoe?.(foe, dmg, player.pos, null, { fromPlayer: true });
      return true;
    };
    /** GRASS-LOOK probe (tools/grassLookProbe.mjs): where to stand to see a FIELD - the centre of the first `r`-tile
     *  square of grass the archive's own records call grass (the player's pixel first), off any location's tiles, and
     *  the yaw that looks along it. `skip` passes over the first so many such squares, for a second look. GRASS-LIT2:
     *  `steep` asks for a hillside - the square's far half leaning at least that much (the ground normal's xz, off the
     *  near grid's normals), and the yaw that looks up or down it. */
    window.__grassSpot = (r = 6, skip = 0, steep = 0) => {
      r = Math.max(1, r | 0); // AUDIT GRASS-LIT2 B5: a zero step never left the loop
      const cur = built.get(`${state.current.x},${state.current.y}`);
      for (const p of [cur, ...built.values()]) {
        const grass = p?.tilemapBytes ? grassRecords.get(p.groundArchive) : null;
        if (!grass?.size) continue;
        const t = state.pixelTranslation(p.px, p.py, [0, 0, 0]);
        for (let tz = r; tz < 128 - r * 3; tz += r)
          for (let tx = r; tx < 128 - r; tx += r) {
            let all = true;
            for (let dz = -r; dz <= r * 3 && all; dz++)
              for (let dx = -r; dx <= r && all; dx++)
                all = grass.has(p.tilemapBytes[(tz + dz) * TERRAIN_TILE_DIM + tx + dx] >> 2);
            if (!all) continue;
            const x = t[0] + (tx + 0.5) * 6.4,
              z = t[2] + (tz + 0.5) * 6.4;
            const n =
              steep > 0 && p.groundNormals
                ? surfaceNormalAt(p.groundNormals, (tx + 0.5) * 6.4, (tz + r * 2 + 0.5) * 6.4, [0, 1, 0])
                : null; // AUDIT B5: the far half's middle
            if (steep > 0 && !(n && Math.hypot(n[0], n[2]) >= steep)) continue;
            if (skip-- > 0) continue;
            return {
              feet: [x, heightAt(x, z), z],
              yaw: n ? Math.atan2(n[0], n[2]) : 0,
              pixel: [p.px, p.py],
              archive: p.groundArchive,
              normal: n,
            }; // AUDIT B5: a hillside's yaw looks down it
          }
      }
      return null;
    };
    /** GRASS-LOOK probe: the field painted with other tones (render/labGrass.js GRASS_TONES' shape, four [r, g, b]
     *  ratios), or the shipped ones again with none */
    window.__grassTones = (tones, classic = false) => {
      if (labGrass) labGrass.setTones(tones ?? (classic ? GRASS_TONES_CLASSIC : GRASS_TONES), classic);
      return !!labGrass;
    }; // GRASS-LIT2: or the classic lane's; AUDIT MEADOW1: the meadow's art ground with them
    /** GRASS-LIT2 probe (tools/grassLookProbe.mjs): the heart of the deepest wood in the built pixels - the tile whose
     *  `r`-tile square reads the most forest (FOREST1's field, terrainNature.js forestAt) on ground the archive grows
     *  grass on, its feet and its pixel, the square's mean forest, and the pixel's origin. Where to look down on a wood
     *  from. `here` keeps to the player's own pixel, so a camera posed off it does not cross into the next. */
    window.__forestSpot = (r = 10, here = false) => {
      r = Math.max(1, r | 0); // AUDIT GRASS-LIT2 B5
      let best = null;
      const cur = built.get(`${state.current.x},${state.current.y}`);
      for (const p of here ? [cur] : built.values()) {
        const grass = p?.tilemapBytes ? grassRecords.get(p.groundArchive) : null;
        if (!grass?.size) continue;
        for (let tz = r; tz < 128 - r; tz += r)
          for (let tx = r; tx < 128 - r; tx += r) {
            if (!grass.has(p.tilemapBytes[tz * TERRAIN_TILE_DIM + tx] >> 2)) continue;
            let w = 0,
              k = 0;
            for (let dz = -r; dz <= r; dz += 2)
              for (let dx = -r; dx <= r; dx += 2) {
                w += forestAt(p.px * 128 + tx + dx, -p.py * 128 + tz + dz);
                k++;
              }
            if (!best || w / k > best.wood) best = { p, tx, tz, wood: w / k };
          }
      }
      if (!best) return null;
      const t = state.pixelTranslation(best.p.px, best.p.py, [0, 0, 0]);
      const x = t[0] + (best.tx + 0.5) * 6.4,
        z = t[2] + (best.tz + 0.5) * 6.4;
      return { feet: [x, heightAt(x, z), z], pixel: [best.p.px, best.p.py], wood: best.wood, origin: [t[0], t[2]] };
    };
    window.__csaPicker = () => (host._csaPicker ? { rows: [...host._csaPicker.items] } : null);
    window.__csaOarWatch = (i = 0) => {
      const l = csaRuntime?.AllBoats[i]?.RudderObject?.getComponent?.('RudderAnimationEventListener');
      if (!l) return false;
      window.__csaOarCounts = { OarEvent_In: 0, OarEvent_Sweep: 0, OarEvent_Out: 0 };
      for (const n of Object.keys(window.__csaOarCounts)) {
        const f0 = l[n];
        l[n] = () => {
          window.__csaOarCounts[n]++;
          f0();
        };
      }
      return true;
    };
    window.__csaPick = (o, d) => {
      const p = csaActivationPick(
        o ?? cam.pos,
        d ?? [Math.sin(cam.yaw) * Math.cos(cam.pitch), Math.sin(cam.pitch), Math.cos(cam.yaw) * Math.cos(cam.pitch)],
      );
      return p ? { key: p.key, distance: +p.distance.toFixed(3), modelId: p.modelId, node: p.hit.node?.name } : null;
    };
    window.__cam = () => cam.pos.slice();
    window.__player = {
      get pos() {
        return [...player.pos];
      },
      warp: (x, y, z) => {
        player.spawn(x, y, z);
        host.playerSpawned = true;
      },
    };
    // FIX-C probe surface: is the player STANDING - spawned, on a built
    // pixel, at its ground - or in the sky (never spawned) or the ground
    // (no terrain under the feet). classicStartProbe reads it after the exit.
    window.__standing = () =>
      JSON.stringify({
        spawned: host.playerSpawned,
        y: +player.pos[1].toFixed(2),
        ground: heightAt(player.pos[0], player.pos[2]),
        built: built.has(`${state.current.x},${state.current.y}`),
      });
    // WATER-DRAW1 probe surface: THE TILE UNDER THE PLAYER, BY NUMBER.
    // The water pass discards a tile whose record the corner table gives
    // no water corners for, and the only way to name the record from a
    // screenshot is to stand on it. Prints the record, the transform,
    // the corners the DRAW gives it and the corners the FEET do - so a
    // tile that looks wrong reports itself in one line.
    window.__tileHere = () => {
      const p = built.get(`${state.current.x},${state.current.y}`);
      if (!p?.tilemapBytes) return JSON.stringify({ built: false });
      const t = state.pixelTranslation(p.px, p.py);
      const tx = Math.floor((cam.pos[0] - t[0]) / 6.4),
        tz = Math.floor((cam.pos[2] - t[2]) / 6.4);
      if (tx < 0 || tz < 0 || tx >= TERRAIN_TILE_DIM || tz >= TERRAIN_TILE_DIM)
        return JSON.stringify({ offPixel: true });
      const byte = p.tilemapBytes[tz * TERRAIN_TILE_DIM + tx];
      return JSON.stringify({
        pixel: `${p.px},${p.py}`,
        tile: `${tx},${tz}`,
        archive: p.groundArchive,
        record: byte >> 2,
        transform: byte & 3,
        byte,
        drawnWet: waterCorners(byte, WATER_DRAW_MASK_TABLE),
        feetWet: waterCorners(byte),
        // WATER-PUDDLE: a puddle record draws only where its art is water - is it, under the eye?
        artWet:
          PUDDLE_RECORDS.includes(byte >> 2) && groundPuddles.get(p.groundArchive)?.[byte >> 2]
            ? puddleWetAt(
                groundPuddles.get(p.groundArchive)[byte >> 2],
                byte,
                (cam.pos[0] - t[0]) / 6.4 - tx,
                (cam.pos[2] - t[2]) / 6.4 - tz,
              )
            : null,
        path: p.paths?.[tz * TERRAIN_TILE_DIM + tx] ? 1 : 0, // GRASS-PATH1
        location: p.location ?? null,
      });
    };
    // WATER-NEXT probe: the sea's surface in scene y at the camera's pixel (Iliac Puddle No More's ocean line), or null
    window.__seaY = () => {
      const at = playerTravelPixel();
      return deepWaters && at ? state.pixelTranslation(at.x, at.y, [0, 0, 0])[1] + deepWaters.oceanLocalY : null;
    };
    // WATER-PUDDLE probe: every tile of these records in the built pixels, as world centres on the ground
    window.__findTiles = (records, max = 40) => {
      const want = new Set(records),
        out = [];
      for (const p of built.values()) {
        if (!p.tilemapBytes) continue;
        const t = state.pixelTranslation(p.px, p.py);
        for (let i = 0; i < p.tilemapBytes.length && out.length < max; i++) {
          const byte = p.tilemapBytes[i];
          if (!want.has(byte >> 2)) continue;
          const x = t[0] + ((i % TERRAIN_TILE_DIM) + 0.5) * 6.4,
            z = t[2] + (Math.floor(i / TERRAIN_TILE_DIM) + 0.5) * 6.4;
          out.push({
            pixel: `${p.px},${p.py}`,
            record: byte >> 2,
            byte,
            x: +x.toFixed(2),
            y: +heightAt(x, z).toFixed(2),
            z: +z.toFixed(2),
          });
        }
      }
      return out;
    };
    // M3 probe surface: the live climb state (the wall probe + the
    // check machine ride the real collider and the real skill rolls).
    window.__climb = () =>
      JSON.stringify({
        climbing: !!player.climb?.isClimbing,
        slipping: !!player.climb?.isSlipping,
        mantling: !!player.mantling,
        move: player._pkMove?.kind ?? null, // AUDIT CLIMB1 F9: the enhanced climb's move, for the probe
        wall: player._wall?.mode ?? null,
        grip: +player.grip.toFixed(3), // CLIMB2: the hold (hang | climb) and the grip
        y: +player.pos[1].toFixed(2),
        grounded: !!player.grounded,
      });
    // M3 probe surface: building-door spots - a door IS a wall with a
    // known outward normal, so the climb probe can stand square to
    // real geometry (centre/normal ride the door matrix per
    // staticDoors' own contract).
    window.__doorSpots = () =>
      JSON.stringify(
        buildingDoors.slice(0, 80).map((e) => {
          const d = host.shiftedDoor(e);
          const m = d.matrix,
            c = d.centre,
            n = d.normal;
          const wc = [
            m[0] * c.x + m[4] * c.y + m[8] * c.z + m[12],
            m[1] * c.x + m[5] * c.y + m[9] * c.z + m[13],
            m[2] * c.x + m[6] * c.y + m[10] * c.z + m[14],
          ];
          const wn = [
            m[0] * n.x + m[4] * n.y + m[8] * n.z,
            m[1] * n.x + m[5] * n.y + m[9] * n.z,
            m[2] * n.x + m[6] * n.y + m[10] * n.z,
          ];
          const l = Math.hypot(wn[0], wn[2]) || 1;
          return { pos: wc.map((v) => +v.toFixed(2)), n: [+(wn[0] / l).toFixed(3), 0, +(wn[2] / l).toFixed(3)] };
        }),
      );
    window.__frame = 0;
    window.__renderer = renderer; // EV2: the probe surface every host carries now (the dungeon's U38 precedent) - draw counts land against renderer.stats
    window.__playerEntity = playerEntity; // DW-D: the probe's entity - a shot's stub has no Endurance, so a dive drowns it at once unless the probe hands it breath
  }
}
