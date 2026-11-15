// The dungeon's block build: every laid block's models, doors, flats, markers, lights, water and exits, into the lists
// and the collider the dungeon host draws, walks and saves by. The host runs it where it lays the dungeon out, and hands
// over what it reads through `dc`: the settled names by value, each one that changes (`colliderTris`, `meshTopY`) live.
import { ANIMAL_SOUND_BY_RECORD, ANIMALS_ARCHIVE, TORCH_ARCHIVE, TORCH_RECORDS } from '../systems/soundClips.js';
import { automapWaterLevel, ELEMENT_NAMES } from '../systems/automap/automapModel.js';
import { billboardSize, classicBillboardSize } from '../world/rmbFlats.js';
import { boundsTopY, showsText } from '../world/dungeon/dungeonBlockLaw.js';
import { classifyPlacementAction, hasActionCollision } from '../world/actionSystem.js';
import { collectDungeonLights } from '../world/dungeon/dungeonLights.js';
import { GLOBAL_SCALE } from '../world/meshReader.js';
import { IIL_LIGHT_ARCHIVE } from '../systems/improvedInteriorLighting.js';
import { isBedModel } from '../systems/roleplayRealism/rrRealism.js';
import { isDungeonExitDoor } from '../world/dungeon/dungeonLayout.js';
import { isHearthFlat } from '../systems/survival/hearth.js';
import { isShopShelfModel } from '../systems/shopStock.js';
import { MOVE_ACTION_FLAGS, RDB_SIDE } from '../world/rdbLayout.js';
import { multiply, trs } from '../world/mat4.js';
import { NO_CLIMATE_REMAP } from '../world/customModels.js';
import { NPC_CONTEXT } from '../characters/staticNpc.js';
import { searchableKind } from '../systems/searchables.js';
import { worldAabb } from '../player/activate.js';

/** @param {any} dc */
export async function standDungeonBlocks(dc) {
  const {
    _undercroftHall, actions, ambientAnimals, automapEntries, castleShelves, collider, cpuModels, drawList, dungeon,
    dungeonBeds, dungeonHearths, dynamicDraws, ensureRemap, exitDoors, flatGroups, getGpuMesh, getTexture,
    iilLightFlats, lights, opts, ownTexKey, palace, people, positionIndex, registerFlatAction, resolveTexKey,
    searchables, staticBuilder, torches, triggerSurfaces, waterQuads
  } = dc;
  for (const [bi, b] of dungeon.blocks.entries()) {
    const originMatrix = trs(b.originX, 0, b.originZ, 0, 0, 0);
    // DFU's automap discovery record is positional - block, element, model (Automap.cs:66-79). The two elements are
    // RDBLayout's Models and Action Models nodes in creation order (:165-168), a model landing in one by whether it
    // acts (:644). The `${bi}:${position}` key stays the save's key; this address rides beside it.
    const amapModelCount = [0, 0];
    const amapWater = automapWaterLevel(b.layout.waterLevel);
    // The row also carries the CPU triangles and their placement matrix, so the automap's picker answers a mouse with
    // a triangle, not a box. Both are references to arrays this loop already holds, so a row costs two pointers.
    const amapRow = (key, aabb, hasAction, cpu = null, matrix = null) => {
      const elementIndex = hasAction ? 1 : 0;
      return {
        key,
        aabb,
        blockIndex: bi,
        blockName: b.name,
        elementIndex,
        elementName: ELEMENT_NAMES[elementIndex],
        modelIndex: amapModelCount[elementIndex]++,
        waterLevel: amapWater,
        positions: cpu?.positions ?? null,
        indices: cpu?.indices ?? null,
        normals: cpu?.normals ?? null,   // The file's facing - the enhanced map tells a floor from a ceiling by it
        matrix,
      };
    };
    for (const [pos, e] of b.layout.objectPositions) {
      positionIndex.set(`${bi}:${pos}`, { pos: [e.x + b.originX, e.y, e.z + b.originZ], yawDeg: e.yawDeg });
    }
    for (const p of b.layout.placements) {
      const matrix = multiply(originMatrix, p.matrix);
      const gpu = await getGpuMesh(p.modelIdNum);
      if (!gpu) continue;
      const climateFree = (await ensureRemap(p.modelIdNum)) === NO_CLIMATE_REMAP;   // The colosseum wears its own pictures (levelModelRemap)
      const cpu = cpuModels.get(p.modelIdNum);
      // Every placement's world box, once: the action arms below and the automap's reveal index both read it.
      const aabb = worldAabb(cpu.positions, matrix);
      if (b.layout.castleBlock && isShopShelfModel(p.modelIdNum)) castleShelves.push({ aabb });   // A crown's Hall of Records
      if (!p.action && isBedModel(p.modelIdNum) && !palace) dungeonBeds.push({ aabb });   // A bed is a rest point - never a palace's, which is a court, not a camp
      dc.meshTopY = Math.max(dc.meshTopY, boundsTopY(cpu.positions, matrix));
      let standable = null;   // The effect or relay this model is, for triggerSurfaces below
      if (p.action) {
        // AddActionModelHelper's classification, every arm: a chain through a teleport, a relay or a text object
        // lives only if each object on it is registered.
        const cls = classifyPlacementAction(p.action.actionFlag, false);
        if (cls === 'move') {
          const o = actions.addAction(bi, p.position, cpu, matrix, p.action);
          // Movers carry their at-rest bounds, so a step-on platform triggers; the pass tests a mover only while it is
          // parked at 'start', where the static box is true.
          o.aabb = aabb;
          o.restOnlyTrigger = true;
          dynamicDraws.push({ gpu, object: o });
          automapEntries.push(amapRow(o.key, aabb, true, cpu, matrix));   // Revealed at its at-rest bounds
          continue;
        }
        if (cls === 'specialDoor') {
          // DaggerfallActionDoorSpecial: OpenDoor (or CloseDoor on a non-door) makes a plain model a hinged door with its
          // own bucket, swung by its chain or the player's hand.
          const o = actions.addSpecialDoor(bi, p.position, cpu, matrix, p.action);
          // A special door went through AddActionModelHelper, so AddAction (RDBLayout.cs:897) gives it the collision
          // trigger any model gets (:992-996). It needs a box to be walked into.
          o.aabb = aabb;
          o.restOnlyTrigger = true;
          dynamicDraws.push({ gpu, object: o });
          automapEntries.push(amapRow(o.key, aabb, true, cpu, matrix));
          continue;
        }
        if (cls === 'effect') {
          // Hurt, Poison, DrainMagicka, CastSpell: a logic object on the chain; the model stays static (drawn and
          // collided below). CastSpell fires from the placement's translation, 40 units up, as DFU does.
          const eo = actions.addEffect(bi, p.position, p.action, [matrix[12], matrix[13], matrix[14]], p.modelIdNum);
          eo.aabb = aabb;   // collision triggers test against this
          standable = eo;
        } else {
          // A relay: its delegate is routed (a teleport, a text) or does nothing, but the chain through it must live,
          // and its collider makes it a target for a press, a blow or a walk.
          standable = actions.addRelay(bi, p.position, p.action, aabb, [matrix[12], matrix[13], matrix[14]], p.modelIdNum);
        }
      }
      // The entry carries its key and world box, so the automap filters this live list by what is revealed rather
      // than copying the level's geometry as Automap.cs does.
      drawList.push({ mesh: gpu, matrix, key: `${bi}:${p.position}`, aabb, ...(climateFree ? { texRemap: NO_CLIMATE_REMAP } : {}) });   // Drawn by its own (empty) table
      { const sk = p.action ? null : searchableKind(p.modelIdNum); if (sk) searchables.push({ kind: sk, aabb, key: `${bi}:${p.position}`, lock: 0, items: [], records: !!(b.layout.castleBlock && isShopShelfModel(p.modelIdNum)) }); }   // `items` is its find once searched; `records` marks a crown's Hall of Records shelf; a model that acts is its action's
      // The remap for this model is in the map (ensureRemap above); the entry stays in drawList for the automap
      if (cpu.normals && cpu.uvs) { staticBuilder.add(cpu, matrix, climateFree ? ownTexKey : resolveTexKey); drawList[drawList.length - 1]._batched = true; }
      automapEntries.push(amapRow(`${bi}:${p.position}`, aabb, !!p.action, cpu, matrix));
      collider.addMesh('dungeon', cpu.positions, cpu.indices, matrix);
      if (standable && hasActionCollision(standable)) triggerSurfaces.addMesh(standable.key, cpu.positions, cpu.indices, matrix);   // Every collision-trigger model's, for its contact
      dc.colliderTris += cpu.indices.length / 3;
    }
    for (const d of b.layout.actionDoors) {
      if (d.disabled) { const c = cpuModels.get(d.modelIdNum) ?? null; if (c) dc.meshTopY = Math.max(dc.meshTopY, boundsTopY(c.positions, multiply(originMatrix, d.matrix))); continue; }   // An overlapping door is SetActive(false), still a DaggerfallMesh the flood's GetComponentsInChildren(true) reads
      const matrix = multiply(originMatrix, d.matrix);
      const gpu = await getGpuMesh(d.modelIdNum);
      // A door model the player's ARCH3D lacks is skipped like any placement: its remap, its door and its draw entry
      // would each read a model that is not there.
      const cpu = cpuModels.get(d.modelIdNum);
      if (!gpu || !cpu) {
        console.warn(`[dungeon] action-door model ${d.modelIdNum} is not in this ARCH3D - the door is skipped`);
        continue;
      }
      await ensureRemap(d.modelIdNum);
      dc.meshTopY = Math.max(dc.meshTopY, boundsTopY(cpu.positions, matrix));   // The door at rest
      // The chain key, the door's own action record and its starting lock: a chained door is reachable, and its lock
      // has a state for the player's hand to read.
      const o = actions.addDoor(cpu, matrix, {
        ns: bi, positionKey: d.position, action: d.action, startingLockValue: d.startingLockValue,
        loadID: d.loadID,   // RDBLayout.cs:242 - the Castle Daggerfall foyer hack names its two doors by this
      });
      // An action door with a record is a collision trigger too: RDBLayout.cs:255-259 runs AddActionModelHelper on it,
      // and AddAction (:992-996) adds the trigger with no door exclusion. Without a box, bumping such a door never fires
      // its record. Only a closed door triggers: Open() makes it a trigger (DaggerfallActionDoor.cs:293, :354-358).
      if (d.action) {
        o.aabb = worldAabb(cpu.positions, matrix);
        o.restOnlyTrigger = true;
      }
      dynamicDraws.push({ gpu, object: o });
      // Action doors are not on the automap: AddModels skips them and AddActionDoors never runs for the map's copy
      // (RDBLayout.cs:625-627). A door still matters to the map as the blocker its three-ray scan reads off the door's
      // own collider bucket.
    }
    for (const f of b.layout.flats) {
      // A person's StaticNPC identity (RDBLayout.cs:1226-1231), in the parent frame like every coordinate here. `y`
      // stays the flat's raw pivot; the batch below stands it on its base.
      const pn = f.npc ? {
        x: f.x + b.originX, y: f.y, z: f.z + b.originZ,
        textureArchive: f.archive, textureRecord: f.record,
        factionID: f.factionID, flags: f.flags,
        // StaticNPC.cs:149-151 hashes the RAW, UN-NEGATED record ints.
        rawX: f.rawX, rawY: f.rawY, rawZ: f.rawZ,
        // StaticNPC.cs:155 seeds the name off the flat resource's offset, not the object's the actions key on.
        position: f.flatPosition,
        // StaticNPC.cs:159; buildingKey stays 0 (:158), as a dungeon has no building.
        context: NPC_CONTEXT.Dungeon,
        // PlayerActivate.cs:745-751 keeps its own copy of the flat's action: a person carrying a non-dialog action is
        // not activated as a person.
        action: f.action,
        active: true, questBehaviour: null,
        arenaRole: f.role ?? null,   // An undercroft person's office (the Pit Master, the Keeper of the Hall, ...)
      } : null;
      if (pn) people.push(pn);
      // SetupIndividualStaticNPC runs for every flat with a faction id (RDBLayout.cs:1233-1236).
      if (f.factionID) {
        const host = {
          staticNpcFactionId: f.factionID,
          isActive: () => (pn ? pn.active !== false : true),
          setActive: (a) => { if (pn) pn.active = !!a; },
          destroy: () => { if (pn) pn.active = false; },
        };
        const setup = opts.setupStaticNpc?.(f, host);
        if (setup && setup !== true && pn) pn.questBehaviour = setup;
        // A quest that placed this person elsewhere has turned them off (QuestMachine.cs:1334-1341): out of the draw,
        // the ray and their own chain. The flat is held back here, before a shared batch bakes it in.
        if (setup === false) continue;
      }
      const key = `${f.archive}_${f.record}`;
      // A move-flag flat is drawn by a batch of its own (registerFlatAction mints it): one member of a grouped batch
      // cannot move alone.
      if (!(f.action && MOVE_ACTION_FLAGS.has(f.action.actionFlag))) {
        const at = [f.x + b.originX, f.y, f.z + b.originZ];
        if (pn) at.noCover = true;   // A person is no cover
        // A person's flat stands ALONE - a batch of their own (minted below, as the groups are), so their
        // Morrowind body can take their place and their billboard cast alone; every other flat groups as it did
        if (pn) pn._flatAt = at;
        else { if (!flatGroups.has(key)) flatGroups.set(key, []); flatGroups.get(key).push(at); }
      }
      // Ambient sources: a burning torch (RDBLayout.IsTorchFlat) loops near by; an animal flat (201) calls on the classic
      // random cadence.
      if (f.archive === IIL_LIGHT_ARCHIVE) iilLightFlats.push({ x: f.x + b.originX, y: f.y, z: f.z + b.originZ, record: f.record });   // Every light billboard's centre (an RDB flat's y is its centre)
      if (f.archive === TORCH_ARCHIVE && TORCH_RECORDS.has(f.record)) {
        torches.push({ pos: [f.x + b.originX, f.y, f.z + b.originZ], handle: null });
      } else if (f.archive === ANIMALS_ARCHIVE && ANIMAL_SOUND_BY_RECORD[f.record] != null) {
        ambientAnimals.push({ pos: [f.x + b.originX, f.y, f.z + b.originZ], sound: ANIMAL_SOUND_BY_RECORD[f.record] });
      }
      if (f.action) await registerFlatAction(bi, f.position, f.action, f.x + b.originX, f.y, f.z + b.originZ, f.archive, f.record, true, !!pn && !showsText(pn));
      // A brazier or fire bowl is a hearth to cook and warm at. A dungeon's lights are RDB light resources with no
      // texture, so its fires are read off its flats here. An RDB flat's y is its centre, so the foot is half the
      // flat's height under it.
      if (isHearthFlat(f.archive, f.record)) {
        const t = await getTexture(f.archive);
        const size = t && f.record < t.recordCount ? billboardSize(t, f.record) : null;
        const lawSize = t && f.record < t.recordCount ? classicBillboardSize(t, f.record) : null;   // The fires' law reads the classic height: a texture mod's scale is one client's, and every client places the same fires
        dungeonHearths.push({ x: f.x + b.originX, y: f.y, z: f.z + b.originZ, foot: size ? f.y - size.h / 2 : undefined, w: size?.w, h: size?.h, lawFoot: lawSize ? f.y - lawSize.h / 2 : undefined, archive: f.archive, record: f.record });   // And its flat, which the abyss asks of a fixture
      }
    }
    for (const m of b.layout.markers) {
      // Acting markers join the runtime too: AddActionFlatHelper runs for every flat that acts, editor flats included.
      // Foe markers (15, 16) are inactive in DFU, so their actions never fire; they are skipped.
      if (!m.action || m.record === 15 || m.record === 16) continue;
      await registerFlatAction(bi, m.position, m.action, m.x + b.originX, m.y, m.z + b.originZ, m.archive ?? 199, m.record, false);
    }
    for (const l of collectDungeonLights(b.dfBlock)) {
      lights.push({ x: l.x + b.originX, y: l.y, z: l.z + b.originZ, range: l.range });
    }
    if (_undercroftHall && bi === 0) for (const l of _undercroftHall.lights) lights.push({ ...l });   // The hall's lamps (the dungeon's frame), once
    // A block with water stands its plane at the level DFU's AddWater puts it. The level is read, never written:
    // a spawned dungeon's blocks are its template's own array, so a write would drain the real dungeon too.
    if (b.layout.waterLevel !== 10000) {
      waterQuads.push({
        x: b.originX, z: b.originZ, size: RDB_SIDE,
        y: -b.layout.waterLevel * GLOBAL_SCALE,
      });
    }
    for (const door of b.layout.exitDoors) {
      // The layout lists every door face its models carry; only a DungeonExit door leaves (PlayerActivate.cs:649).
      // Any other is the model's own, and its action answers the press.
      if (!isDungeonExitDoor(door)) continue;
      // Exit-door matrices are model-local under the block origin.
      exitDoors.push({ ...door, matrix: multiply(originMatrix, door.matrix) });
    }
  }
}
