// A rest's encounter in a dungeon the server runs. A resting player's client asks the server for it on the game
// server's socket, where it would ask the room's host on the relay, and the server stands it as one of the room's
// foes: it hunts, swings and takes blows as a layout foe does, and once killed it stays dead. The ask is judged by
// the checks the room's host makes (src/systems/dungeon/roomEncounters.js), and the species is the server's own roll
// on the dungeon's encounter table, so a client says only that its rest was broken, never what broke it.
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { chooseRandomEnemy, SPAWNER_ARMS } from '../../src/systems/encounters.js';
import { encounterTableChoices } from '../../src/characters/encounterTableDoor.js';
import { restAskDue, askedSpotStands, encounterSpotIn, SHARED_FOES_MAX } from '../../src/systems/dungeon/roomEncounters.js';
import { placeFoeEnv, entityOccupancy } from '../../src/scenes/quest/questFoeHost.js';
import { dungeonFirePlan, colliderFireProbe, fireLayoutInputs, layoutHearths, inFireWard } from '../../src/world/dungeon/dungeonFires.js';
import { dungeonTier } from '../../src/systems/dungeon/dungeonTier.js';
import { classicBillboardSize } from '../../src/world/rmbFlats.js';
import { FOE_LEVEL_MAX } from '../../src/net/wire.js';

/** How far an ask's feet may stand from where the server believes the asker's body: a resting body stands still. */
export const ASK_FEET_SLACK_M = 2;
/** The one band and sight test a rest's encounter in a dungeon is placed by (IntermittentEnemySpawn's dungeon arm). */
export const REST_ARM = SPAWNER_ARMS.dungeonRest;

/**
 * The rest encounters of one room's foes (foes.js RoomFoes), by the room's number for each: from 1, in the order they
 * stood, as a room host numbers its shared ones. At most SHARED_FOES_MAX are kept, standing or dead, so a full frame
 * lists them all; past that the oldest body is forgotten, and an ask while that many stand is refused.
 */
export class RestEncounters {
  /** @param {any} room the RoomFoes these stand among */
  constructor(room) {
    this.room = room;
    /** @type {Map<number, any>} */
    this.byId = new Map();
    this.seq = 0;
    /** Each account's last ask, so a seat that joins again keeps its gap. */
    this.askedAt = new Map();
    /** Asks taken whose foe is still being built. */
    this.building = 0;
    /** The dungeon's own campfires, laid out on the first ask. */
    this.fires = null;
    this.stood = 0;
    this.refused = 0;
  }

  get size() {
    return this.byId.size;
  }

  get(id) {
    return this.byId.get(id) ?? null;
  }

  values() {
    return this.byId.values();
  }

  /** How many of the room's encounters stand, with the ones still being built. */
  standing() {
    let n = this.building;
    for (const f of this.byId.values()) if (!f.dead) n++;
    return n;
  }

  /**
   * The fires the room's host wards a spot by: the fire law's, laid out on the server's own walls with the inputs
   * the host reads. A Super dungeon has none.
   */
  _fires() {
    if (this.fires) return this.fires;
    const { dungeon, location, collider } = this.room.level;
    const sizeOf = (archive, record) => {
      try {
        const t = this.room._texture(archive);
        return record < t.recordCount ? classicBillboardSize(t, record) : null;
      } catch {
        return null;
      }
    };
    const { doors, existing } = fireLayoutInputs(dungeon.blocks, layoutHearths(dungeon.blocks, sizeOf));
    const plan = dungeonFirePlan({
      blocks: dungeon.blocks,
      probe: colliderFireProbe(collider),
      doors,
      existing,
      seed: location?.dungeon?.recordElement?.header?.locationId ?? 0,
      elite: !!location?.elite,
      cold: dungeonTier(location) === 'super',
    });
    this.fires = plan.doorFire ? [plan.doorFire, ...plan.fires] : plan.fires;
    return this.fires;
  }

  /** Why an ask is refused before any spot is sought, or null. The gap is spent last, so a refused ask spends none. */
  _refusal(seat, ask, nowMs) {
    if (!this.room.ready) return 'the room has no foes yet';
    const body = seat.shadow?.anchored ? seat.shadow.motor?.pos : null;
    if (!body) return 'no body';
    if (ask.lo !== REST_ARM.minDistance || ask.hi !== REST_ARM.maxDistance || ask.v !== REST_ARM.lineOfSightCheck) return "not a rest's band";
    const dungeonType = this.room.level.location?.mapTableData?.dungeonType;
    if (!encounterTableChoices(dungeonType).some((table) => table.includes(ask.t))) return 'a species the table cannot give';
    if (Math.hypot(ask.f[0] - body[0], ask.f[1] - body[1], ask.f[2] - body[2]) > ASK_FEET_SLACK_M) return 'feet away from the body';
    if (this.standing() >= SHARED_FOES_MAX) return 'the room is full';
    if (!restAskDue(this.askedAt, seat.account ?? seat, nowMs)) return 'inside the gap';
    return null;
  }

  /**
   * A seat's ask (gsWire.js readGsRest). Answers `{ refused }` with the reason, or `{ stood }`, a promise of the foe
   * or of null where no spot or no foe stands.
   * @param {any} seat @param {import('../../src/systems/dungeon/roomEncounters.js').RestAsk} ask @param {number} nowMs
   */
  ask(seat, ask, nowMs) {
    const refused = this._refusal(seat, ask, nowMs);
    if (refused) {
      this.refused++;
      return { refused };
    }
    this.building++;
    const stood = this._stand(seat, ask).finally(() => this.building--);
    return { stood };
  }

  /** The species rolled at the asker's level, as its own rest rolls it; null where the table gives none. */
  _species(seat) {
    const level = Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(seat.level ?? this.room.playerLevel) || 1));
    const dungeonType = this.room.level.location?.mapTableData?.dungeonType;
    const t = chooseRandomEnemy({ dungeonType, playerLevel: level }, this.room.rolls);
    return t === -1 || !ENEMY_BASICS[t] ? null : t;
  }

  /**
   * The spot the asker's placement found where it holds on the server's walls, else the host's own search round the
   * feet. The rest's arm takes any bearing, so no field of view is read.
   */
  _spot(ask) {
    const { collider } = this.room.level;
    const fires = this._fires();
    const warded = (p) => inFireWard(fires, p);
    const occupied = entityOccupancy(
      (f) => f.ai?.feet,
      () => [...this.room.foes, ...this.byId.values()],
      ask.f,
    );
    const held = ask.s && askedSpotStands(ask.s, REST_ARM, ask.f, { collider, occupied, warded });
    if (held) return held;
    const playerFeet = [ask.f[0], ask.f[1] + 0.9, ask.f[2]];
    const env = placeFoeEnv({ collider, playerFeet, playerYawRad: ask.y, fovDegrees: 0, rolls: this.room.rolls, isOccupied: occupied });
    return encounterSpotIn(env, REST_ARM, warded);
  }

  /** The foe built by the roster's own build at the room's level, as a room host builds an asked one at its own. */
  async _stand(seat, ask) {
    const t = this._species(seat);
    const spot = t == null ? null : this._spot(ask);
    if (!spot) return null;
    const fly = (ENEMY_BASICS[t].behaviour ?? 'General') === 'Flying';
    const record = { mobileType: t, gender: 'unspecified', x: spot.x, y: fly ? spot.y + 1.5 : spot.y, z: spot.z, spawnDistanceType: 0 };
    const foe = await this.room._build(record, this.room.playerLevel);
    if (!foe) return null;
    foe.ai.yaw = Math.atan2(ask.f[0] - spot.x, ask.f[2] - spot.z);
    foe.enc = true;
    foe.i = ++this.seq;
    this.byId.set(foe.i, foe);
    for (const [id, f] of this.byId) {
      if (this.byId.size <= SHARED_FOES_MAX) break;
      if (f.dead) this.byId.delete(id);
    }
    this.stood++;
    return foe;
  }

  /** Their records for a foes frame (`x`), the standing first: what changed, or every one when `full`. */
  records(nowMs, full) {
    const out = [];
    const list = [...this.byId.values()].sort((a, b) => (a.dead ? 1 : 0) - (b.dead ? 1 : 0));
    for (const f of list) {
      const r = this.room._record(f, nowMs, full);
      if (r) out.push(r);
    }
    return out;
  }
}
