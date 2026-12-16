// @ts-check
// CYRODIIL'S TIERS IN THE STREAMING WORLD, wired by the world host: the tier under the player's feet (the flag the foe
// pools and the loot rolls read, wildZone.js setTierHere) and its crossing said; the day's elite halls and the seal on
// the province's other dungeons; the eight Greater Giants stood where their walks come near; and the fee of a fast
// journey into a tier. The law is in systems/wild/; this module joins it to the scene. Online alone (the mask is null
// offline), and no player may attack another on the tiers: the open zone's flag (setWildHere) is the sea's alone.
import { cyrodiilMask } from '../systems/wild/cyrodiilZone.js';
import { setWildMask, wildInside, wildRingAt } from '../systems/wild/wildMask.js';
import { setTierHere, TIER_GROUND, WILD_RINGS } from '../systems/wild/wildZone.js';
import { CYRODIIL_TIER_TEXT, cyrodiilJourney } from '../systems/wild/cyrodiilTiers.js';
import { wildHallAt, wildHallMayStand } from '../systems/wild/wildDungeons.js';
import {
  wildGiantsAt,
  wildGiantRing,
  giantGroundBlocked,
  WILD_GIANT,
  WILD_GIANT_STAND_M,
  WILD_GIANT_RESPAWN_MS,
  GREATER_GIANT_CALL,
} from '../systems/wild/wildGiants.js';
import { giantLeashStep, giantRetreatGoal } from './giantLeash.js';
import { spawnedHallMapId } from '../net/wire.js';
import { LOCATION_TYPES } from '../formats/mapsFile.js';
import { worldCoordToMapPixel, locationWorldRect } from '../world/streamingWorld.js';
import { dungeonSite } from './instanceDoor.js';
import { openerQuestOf } from '../systems/instancePlaces.js';
import { DecisionBoxWindow } from '../ui/decisionBox.js';
import { betterAmbience } from '../systems/betterAmbience.js';
import { setMidScreenText } from '../ui/midScreenText.js';
import { areEnemiesNearby } from '../systems/encounters.js';
import { playerEntity } from '../characters/playerEntity.js';

/** A journey to a hall ends once the player stands this near its door (metres), whichever door began it. */
const HALL_ARRIVE_M = 40;
/** How often the giants' stands are looked at (ms). */
const GIANTS_EVERY_MS = 500;

/**
 * The tiers' wiring, built once a session. `host` holds what the world host settled by value at construction, and
 * reads what it makes later (`modes`, `online`, `travelOptions`, the quest machine) at their use.
 * @param {any} host
 */
export function createCyrodiilTiers(host) {
  const { zoneHalls, locationIndex, townTalk, exteriorFoes, cityGuards, collider, heightAt, player, state } = host;

  /** The tier I stood on at the last frame (0 off the tiers) - its crossing is said when it changes. */
  let ringWas = 0;
  /** The tiers' mask, online alone (null offline and before the trace lands). */
  const mask = () => (host.onlineSession() ? cyrodiilMask() : null);
  const outdoors = () => (host.modes?.mode ?? 'exterior') === 'exterior';

  // ── the halls ──
  /** The day's halls `[{ x, y, ring, key }]`, or null where there are no tiers. */
  const activeNow = () => zoneHalls.activeOf(mask());
  /** The hall on this pixel today, stood in the index, or null. */
  const hallStand = (px, py) => zoneHalls.standOf(mask(), px, py);
  /** The hall I stand at (its door's pixel), or null. */
  const hallHere = () => {
    const halls = activeNow(),
      at = host.playerTravelPixel();
    return halls && at ? wildHallAt(halls, at.x, at.y) : null;
  };
  let hallsDay = /** @type {number|null} */ (null);
  /** A day gone: its halls leave the index (the one I stand in stays until I leave it). */
  const hallsRoll = () => {
    const day = mask() ? host.dayNow() : null;
    if (day == null || day === hallsDay) return;
    hallsDay = day;
    for (const key of [...zoneHalls.keys]) {
      if (locationIndex.get(key)?.wildHallDay === day || host.insideSpawn(key)) continue;
      locationIndex.delete(key);
      zoneHalls.keys.delete(key);
      host.indexMoved();
    }
  };
  /** The halls as the maps' own place rows - a door in the map's ink, seen by everyone on the tiers, explored or not. */
  const hallSummaries = () =>
    (activeNow() ?? []).map((hall) => {
      const loc = hallStand(hall.x, hall.y);
      const type = loc?.mapTableData?.locationType;
      const mapId = spawnedHallMapId(hall.x, hall.y);
      return {
        id: mapId,
        pixel: { x: hall.x, y: hall.y },
        mapID: mapId,
        mapId,
        regionIndex: loc?.regionIndex ?? 0,
        mapIndex: -1,
        locationType:
          type === LOCATION_TYPES.DungeonLabyrinth || type === LOCATION_TYPES.DungeonRuin ? type : LOCATION_TYPES.DungeonKeep,
        dungeonType: loc?.mapTableData?.dungeonType ?? 0,
        wildHall: { ring: hall.ring, key: hall.key, name: loc?.name ?? CYRODIIL_TIER_TEXT.hallName(hall.x, hall.y), crows: false },
      };
    });
  /** A hall's own summary for a journey's pick (it is no row of the map's dictionary: it is spawned, by the day), or null. */
  const hallSummaryAt = (px, py) => {
    if (!wildHallMayStand(mask(), px, py)) return null; // far from the tiers: the day's picks are never read
    const hall = wildHallAt(activeNow(), px, py) ? hallStand(px, py) : null;
    return hall
      ? { pixel: { x: px, y: py }, name: hall.name, mapId: spawnedHallMapId(px, py), regionIndex: hall.regionIndex, locationIndex: -1, loc: hall }
      : null;
  };
  /**
   * Is the dungeon at this door sealed: online, inside Cyrodiil, while the day's halls stand in place of its dungeons. A
   * hall, a capital's castle, an Abyss Dungeon, an Ocean Hole's abyss and a dungeon a running quest opens (a province
   * start's commission among them) stay open, so no story and no world event is ever shut out.
   */
  const sealed = (hit) => {
    const tiers = mask(),
      at = host.playerTravelPixel();
    if (!tiers || !at || !wildInside(tiers, at.x, at.y)) return false;
    const loc = hit?.dfLocation;
    if (loc?.wildHall || loc?.capital || loc?.superTier || hallHere() || String(hit?.group ?? '').startsWith('abyss:')) return false;
    const site = dungeonSite(loc);
    return !(host.startLair(site.mapId) || openerQuestOf(host.questMachine(), site) != null);
  };

  // ── the Greater Giants ──
  const giantsDown = new Map(); // giant -> when it walks again (this machine's clock)
  const giantsStood = new Map(); // giant -> { foe, at, ... } - the one stood here
  let giantsAt = 0;
  /** Where on the ground a giant at scene point `at` stands - the flattest open spot within 160 m, never on a peak, a
   *  slope, the water, a rock, nor off the tiers: each candidate's ground read at its four sides four metres out (the
   *  steepest step its slope), and one standing higher than the ring round it marked down (a crest). Null when none. */
  const giantFieldSpot = (at) => {
    let best = null,
      bestScore = Infinity;
    for (let reach = 0; reach <= 160; reach += 20) {
      const count = reach === 0 ? 1 : Math.max(6, Math.round(reach / 10));
      for (let i = 0; i < count; i++) {
        const angle = (i / count) * Math.PI * 2,
          x = at[0] + Math.cos(angle) * reach,
          z = at[2] + Math.sin(angle) * reach;
        const ground = heightAt(x, z);
        if (!Number.isFinite(ground)) continue;
        let slope = 0,
          ringSum = 0,
          ringCount = 0;
        for (const [dx, dz] of [[4, 0], [-4, 0], [0, 4], [0, -4]]) {
          const side = heightAt(x + dx, z + dz);
          if (Number.isFinite(side)) slope = Math.max(slope, Math.abs(side - ground));
        }
        for (let k = 0; k < 8; k++) {
          const around = (k / 8) * Math.PI * 2,
            side = heightAt(x + Math.cos(around) * 30, z + Math.sin(around) * 30);
          if (Number.isFinite(side)) {
            ringSum += side;
            ringCount++;
          }
        }
        const crest = ringCount ? Math.max(0, ground - ringSum / ringCount) : 0;
        // a slope steeper than ~22 degrees, a rise over its surroundings, or a rock where it would stand
        if (slope > 1.6 || crest > 4 || giantGroundBlocked(collider, x, ground, z)) continue;
        const coords = state.worldCoords([x, ground, z]),
          pixel = worldCoordToMapPixel(coords.x, coords.z);
        const tiers = mask();
        if (host.water(pixel.x, pixel.y) || (tiers && !wildInside(tiers, pixel.x, pixel.y))) continue;
        const score = slope * 4 + crest * 2 + reach * 0.02;
        if (score < bestScore) {
          bestScore = score;
          best = [x, ground, z];
        }
      }
      if (best && bestScore < 1.5) break; // flat enough near its place: no need to look farther
    }
    return best;
  };
  /** The eight giants' walks now (the relay's clock), the dead left out. */
  const giantsNow = () => {
    const tiers = mask();
    if (!tiers) return [];
    const now = Date.now();
    return wildGiantsAt(tiers, zoneHalls.free, now + host.hubSkew(), (g) => (giantsDown.get(g) ?? 0) > now, zoneHalls.heightAt);
  };
  // A GIANT'S FALL: the ground shakes for everyone on the tiers; the notice is a box to click away - held while I am in a
  // fight and shown the moment it ends; and the giant's skull stays on the map, crossed out, until it walks again.
  const giantFalls = new Map(); // giant -> { x, y, ring, said } - where it fell (map pixels), once its fall was told here
  let giantNotices = /** @type {string[][]} */ ([]);
  const giantFallPlace = (g) => {
    const tiers = mask();
    const until = giantsDown.get(g) ?? Date.now();
    const at = until - WILD_GIANT_RESPAWN_MS + host.hubSkew();
    return tiers ? (wildGiantsAt(tiers, zoneHalls.free, at, () => false, zoneHalls.heightAt).find((q) => q.g === g) ?? null) : null;
  };
  const giantFell = (g, where = null) => {
    if (giantFalls.get(g)?.said) return;
    const place = where ?? giantFallPlace(g);
    const ring = place?.ring ?? wildGiantRing(g);
    giantFalls.set(g, { x: place?.x ?? null, y: place?.y ?? null, ring, said: true });
    if (!ringWas) return; // the tiers' own news - told to those on them
    for (let k = 0; k < 6; k++)
      setTimeout(() => {
        try {
          betterAmbience.weaponKick(k === 0 ? 6 : 3.5 - k * 0.5);
        } catch {
          /* no shaker */
        }
      }, k * 220);
    giantNotices.push(CYRODIIL_TIER_TEXT.giantFellRows(ring));
    townTalk.say(CYRODIIL_TIER_TEXT.giantFellLine(ring));
  };
  /** The held notices, one box at a time, once no foe is near and no box stands. */
  const giantNoticeFrame = () => {
    if (!giantNotices.length || playerEntity.health <= 0) return;
    const nearby = outdoors() ? [...exteriorFoes.foes, ...cityGuards.guards] : (host.modes?.insideFoes?.() ?? []);
    if (host.duelEnemyNear() || areEnemiesNearby(nearby) || townTalk.overlay) return;
    const rows = giantNotices.shift();
    townTalk.showOverlay(new DecisionBoxWindow({ rows, ok: true }));
  };
  const giantMapAt = (p) => {
    const wire = host.campToWire(p);
    return [wire[0] / 32768, 500 - wire[2] / 32768];
  };
  /** The giants for the maps - a giant stood in my world at its body's own place, the rest on their walk, the fallen
   *  crossed out where they fell. */
  const giantMarks = () => {
    if (!mask()) return [];
    const now = Date.now();
    const fallen = [];
    for (const [g, fall] of giantFalls) {
      if (!((giantsDown.get(g) ?? 0) > now)) {
        giantFalls.delete(g); // up again: its walk comes back
        continue;
      }
      if (fall.x != null) fallen.push({ g, ring: fall.ring, x: fall.x, y: fall.y, dead: true });
    }
    const walking = giantsNow().map((giant) => {
      const stood =
        giantsStood.get(giant.g)?.foe ??
        exteriorFoes.foes.find((f) => f?.puppet && !f.dead && f.entity?.zoneGiant === giant.g); // someone else's, where its body stands
      const feet = stood && !(stood.entity?.health <= 0) ? (stood.ai?.feet ?? stood.feet) : null;
      if (!feet) return giant;
      const wire = host.campToWire(feet);
      return { ...giant, x: wire[0] / 32768, y: 500 - wire[2] / 32768, here: true };
    });
    return [...fallen, ...walking];
  };
  /** A Greater Giant's call: GREATER_GIANT_CALL giants stood in a ring about it, 10 to 18 m out, each on the tiers'
   *  ground (never past the province's border), ordinary (never an elite, never a champion) and on the fight at once. */
  const greaterGiantCall = (foe, tiers) => {
    const centre = foe.ai.feet;
    let stoodCount = 0;
    for (let k = 0; k < GREATER_GIANT_CALL * 2 && stoodCount < GREATER_GIANT_CALL; k++) {
      const angle = (k / GREATER_GIANT_CALL) * Math.PI * 2 + (k >= GREATER_GIANT_CALL ? 0.3 : 0),
        reach = 10 + ((k * 7) % 9);
      const x = centre[0] + Math.cos(angle) * reach,
        z = centre[2] + Math.sin(angle) * reach,
        ground = heightAt(x, z);
      if (!Number.isFinite(ground)) continue;
      const [mapX, mapY] = giantMapAt([x, ground, z]);
      if (!wildInside(tiers, mapX, mapY) || giantGroundBlocked(collider, x, ground, z)) continue;
      stoodCount++;
      exteriorFoes
        .spawnFoe(WILD_GIANT, [x, ground, z], { yaw: Math.atan2(centre[0] - x, centre[2] - z), eliteFoe: false, champion: null, transient: true })
        .then((giant) => {
          if (!giant) return;
          giant.ai.target = foe.ai.target ?? giant.ai.target;
          giant.ai.makeHostileToPlayer?.(undefined, giant.ai.feet);
        })
        .catch(() => {});
    }
    try {
      betterAmbience.weaponKick(5);
    } catch {
      /* no shaker */
    }
    const line = CYRODIIL_TIER_TEXT.giantCall();
    setMidScreenText(line, 4);
    townTalk.say(line);
  };
  /** Each frame the tiers keep their giants in, and walk them back when I leave (scenes/giantLeash.js). */
  const leashFrame = () => {
    const tiers = giantsStood.size ? mask() : null;
    if (!tiers) return;
    const meOut =
      host.spawned() && outdoors() && (() => {
        const [mapX, mapY] = giantMapAt(player.feetAt());
        return !wildInside(tiers, mapX, mapY);
      })();
    giantLeashStep(giantsStood.values(), {
      mask: tiers,
      now: Date.now(),
      meOut,
      mapAt: giantMapAt,
      call: greaterGiantCall,
      goal: (m, feet) => giantRetreatGoal(m, feet, giantMapAt, heightAt),
    });
  };
  /** Each half second outdoors on the tiers: a giant whose walk has come near me stands on the ground at its place (its
   *  puppet for everyone else); a stood one that fell is told to the hub, down for everyone; one the pool let go is free
   *  to stand again. ONE copy of each giant for everyone near it: of the players near its place, the lowest id stands it. */
  const giantsFrame = () => {
    const now = Date.now();
    if (now - giantsAt < GIANTS_EVERY_MS) return;
    giantsAt = now;
    for (const [g, until] of giantsDown) if (until <= now) giantsDown.delete(g);
    for (const [g, record] of [...giantsStood]) {
      const foe = record.foe;
      if (!foe) {
        if (record.at && now - record.at > 15_000) giantsStood.delete(g); // a stand that never came
        continue;
      }
      if (foe.entity?.health <= 0) {
        giantsStood.delete(g);
        giantsDown.set(g, now + WILD_GIANT_RESPAWN_MS);
        const feet = foe.ai?.feet ?? foe.feet;
        const wire = feet ? host.campToWire(feet) : null;
        giantFell(g, wire ? { x: wire[0] / 32768, y: 500 - wire[2] / 32768, ring: wildGiantRing(g) } : null);
        const link = host.socialLink();
        if (link?.wdunGiantsOk && link.status === 'open') link.sendWdun({ k: 'gk', g });
        continue;
      }
      if (!exteriorFoes.foes.includes(foe)) giantsStood.delete(g); // let go (far behind me): it walks on, on its path
    }
    if (!outdoors() || !ringWas || playerEntity.health <= 0) return;
    const pool = exteriorFoes.foes;
    for (const foe of pool) {
      const g = foe?.entity?.zoneGiant;
      if (!Number.isInteger(g) || foe.puppet || foe.dead || giantsStood.get(g)?.foe === foe) continue;
      giantsStood.set(g, { foe, at: now, inside: null }); // handed to me: its leash, its call and its death are mine
    }
    const feet = player.feetAt();
    const peers = host.peersNear() ?? [];
    const me = String(host.myId() ?? '');
    for (const giant of giantsNow()) {
      if (giantsStood.has(giant.g)) continue;
      if (pool.some((f) => f?.puppet && !f.dead && f.entity?.zoneGiant === giant.g)) continue; // someone else's - I see theirs
      const near = host.sceneOf(giant.x * 32768, (500 - giant.y) * 32768, 0);
      if (!near || !Number.isFinite(near[1])) continue;
      if (Math.hypot(near[0] - feet[0], near[2] - feet[2]) > WILD_GIANT_STAND_M) continue;
      const lowerIdNear = peers.some(
        (peer) =>
          peer?.id != null &&
          String(peer.id) < me &&
          Array.isArray(peer.feet) &&
          Math.hypot(peer.feet[0] - near[0], peer.feet[2] - near[2]) <= WILD_GIANT_STAND_M + 150,
      );
      if (me && lowerIdNear) continue; // a lower id is as near: theirs
      const at = giantFieldSpot(near);
      if (!at) continue;
      const record = { foe: null, at: now };
      giantsStood.set(giant.g, record);
      exteriorFoes
        .spawnFoe(WILD_GIANT, [at[0], at[1], at[2]], { yaw: Math.atan2(feet[0] - at[0], feet[2] - at[2]), zoneGiant: giant.g, transient: true })
        .then((foe) => {
          if (foe) record.foe = foe;
          else giantsStood.delete(giant.g);
        })
        .catch(() => {
          giantsStood.delete(giant.g);
        });
    }
  };
  /** The hub's word on the giants: who is down, and for how long (`st` and `gd`). Answers whether it was the giants'. */
  const hubWord = (word) => {
    const now = Date.now();
    if (word.k === 'st') {
      giantsDown.clear();
      for (const [g, left] of word.giants ?? []) giantsDown.set(g, now + left);
      return false; // the halls' and the vaults' word too
    }
    if (word.k !== 'gd') return false;
    const before = new Set(giantsDown.keys());
    giantsDown.clear();
    for (const [g, left] of word.giants) giantsDown.set(g, now + left);
    for (const g of giantsDown.keys()) if (!before.has(g)) giantFell(g); // a giant down that was not
    return true;
  };

  // ── the journeys ──
  /** A WATCH ON EVERY JOURNEY TO A HALL, whichever door began it (the map's Begin journey, the Overworld's plate, a
   *  resume, a party's walk) - the moment I stand at its door (its pixel, its ground grown by HALL_ARRIVE_M) or go down
   *  into it, the journey is over: the bar closed, the clock back to one, said once. */
  const hallArrivalWatch = () => {
    const travel = host.travelOptions;
    const trip = travel?.state;
    if (!trip || !travel.isTravelActive) return;
    const summary = trip.route?.summary ?? trip.destinationSummary ?? null;
    const named = /\((\d{1,4}),(\d{1,4})\)\s*$/.exec(String(trip.route?.name ?? trip.destinationName ?? summary?.name ?? ''));
    const px = summary?.pixel?.x ?? (named ? Number(named[1]) : null),
      py = summary?.pixel?.y ?? (named ? Number(named[2]) : null);
    if (px == null || py == null) return;
    const hallLoc = summary?.loc?.wildHall ? summary.loc : wildHallAt(activeNow(), px, py) ? locationIndex.get(`${px},${py}`) : null;
    if (!hallLoc?.wildHall) return;
    let there = (host.modes?.mode ?? 'exterior') === 'dungeon';
    if (!there) {
      const at = host.playerTravelPixel();
      if (at && at.x === px && at.y === py) {
        const rect = locationWorldRect(hallLoc, px, py),
          native = state.worldCoords(player.feetAt()),
          grow = HALL_ARRIVE_M * 40; // native units: 40 a metre
        const sides = [rect?.minX, rect?.maxX, rect?.minZ, rect?.maxZ];
        there =
          !sides.every(Number.isFinite) || // no ground to read: its pixel is its door
          (native.x >= rect.minX - grow && native.x <= rect.maxX + grow && native.z >= rect.minZ - grow && native.z <= rect.maxZ + grow);
      }
    }
    if (!there) return;
    travel.interruptTravel?.();
    travel.clearTravelDestination();
    townTalk.say(CYRODIIL_TIER_TEXT.arrived());
  };
  /** A journey to the hall I already stand at is no journey: said, and true. */
  const alreadyAtHall = (pick) => {
    if (!pick?.pixel || pick.coords) return false;
    const at = host.playerTravelPixel();
    if (!at || at.x !== pick.pixel.x || at.y !== pick.pixel.y || !wildHallAt(activeNow(), at.x, at.y)) return false;
    const line = CYRODIIL_TIER_TEXT.alreadyThere();
    townTalk.say(line);
    setMidScreenText(line, 3);
    return true;
  };
  /** MAY THIS FAST JOURNEY OR TELEPORT GO to map pixel `to` - its fee and its wait where it lands on the tiers
   *  (cyrodiilTiers.js cyrodiilJourney), the coin a fare already asked (`spoken`) set aside; said when it may not. */
  const travelGate = (to, spoken = 0) => {
    const journey = cyrodiilJourney({ to, mask: mask(), lastAt: playerEntity.wildTravelAt ?? null, gold: host.gold() - spoken });
    if (!journey.ok && journey.text) townTalk.say(journey.text);
    return journey;
  };
  /** A journey into the tiers paid - its fee out of the purse's coin, and its ten minutes begun. */
  const travelPaid = (journey) => {
    if (!(journey?.fee > 0)) return;
    host.payGold(journey.fee);
    playerEntity.wildTravelAt = Date.now();
    townTalk.say(CYRODIIL_TIER_TEXT.travelPaid(journey.fee));
  };

  // ── the frame ──
  /** Each online frame (the dead's too): the tiers' mask registered, the tier under my feet set for the foe pools and
   *  its crossing said (`say`), the day's halls rolled, the giants stood and kept. `seaRing` is the open sea's ring where
   *  I sail it: the sea's rings are its own, and its foes stand as the tiers' do. */
  const frame = ({ seaRing = 0, say }) => {
    const tiers = mask();
    setWildMask(tiers);
    const at = host.spawned() ? host.playerTravelPixel() : null;
    const ring = !seaRing && tiers && at ? wildRingAt(at.x, at.y, tiers) : 0;
    setTierHere(seaRing || ring, seaRing ? TIER_GROUND.sea : TIER_GROUND.cyrodiil);
    if (playerEntity.health > 0 && !host.modes?.deathUp?.() && ring !== ringWas) {
      if (!ringWas) say(CYRODIIL_TIER_TEXT.enter(ring));
      else if (!ring) say(CYRODIIL_TIER_TEXT.leave());
      else say(CYRODIIL_TIER_TEXT.cross(ring, ring > ringWas));
      ringWas = ring;
    }
    for (const step of [hallsRoll, giantsFrame, leashFrame, hallArrivalWatch, giantNoticeFrame]) {
      try {
        step();
      } catch (e) {
        console.warn('[cyrodiil tiers]', /** @type {any} */ (e)?.message ?? e);
      }
    }
  };
  /** The HUD's tile while I stand on the tiers: the tier and its loot, and which of the four. */
  const hudTile = () => (ringWas ? { name: CYRODIIL_TIER_TEXT.chip(ringWas), foot: `${ringWas}/${WILD_RINGS}`, tier: ringWas } : null);
  /** Is this pixel on the tiers (online)? */
  const onTiers = (px, py) => {
    const tiers = mask();
    return !!tiers && wildInside(tiers, px, py);
  };

  return {
    mask,
    frame,
    hudTile,
    onTiers,
    activeNow,
    hallStand,
    hallHere,
    hallSummaries,
    hallSummaryAt,
    sealed,
    giantMarks,
    hubWord,
    alreadyAtHall,
    travelGate,
    travelPaid,
  };
}
