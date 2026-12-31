// A rest's encounter in a dungeon the server runs. A resting player's client asks the server for it on the game
// server's socket, where it would ask the room's host on the relay, and the server stands it as one of the room's
// foes: it hunts, swings and takes blows as a layout foe does, and once killed it stays dead. The ask is judged by
// the checks the room's host makes (src/systems/dungeon/roomEncounters.js). The species is the server's own roll on
// the dungeon's encounter table and the spot its own search round the asker's body, so a client says only that its
// rest was broken, never what broke it or where.
import { wildsTermsOf } from './wilds.js';
import { seatScaleOf } from './seatChallenge.js';
import { takeCarried, putCarried } from './ledCarry.js';
import { restoreHealthLost } from './unprovedKills.js';
import { ENEMY_BASICS, isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { chooseRandomEnemy, SPAWNER_ARMS } from '../../src/systems/encounters.js';
import { encounterTable } from '../../src/characters/encounterTableDoor.js';
import { restAskDue, encounterSpotIn, SHARED_FOES_MAX } from '../../src/systems/dungeon/roomEncounters.js';
import { placeFoeEnv, entityOccupancy } from '../../src/scenes/quest/questFoeHost.js';
import { dungeonFirePlan, colliderFireProbe, fireLayoutInputs, layoutHearths, inFireWard } from '../../src/world/dungeon/dungeonFires.js';
import { dungeonTier } from '../../src/systems/dungeon/dungeonTier.js';
import { classicBillboardSize } from '../../src/world/rmbFlats.js';
import { FOE_LEVEL_MAX } from '../../src/net/wire.js';
import { enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { ledStandRefusal } from './ledFoes.js';
import { allyRecord, heldOnSide } from './heldBlows.js';
import { namedFoeLevelOf } from '../../src/systems/dungeon/foeMarks.js';
import { GS_LOOT_NUMBER_MAX } from '../../src/net/gsWire.js';
import { grantedPay } from '../../src/net/standGrant.js';
import { EVENT_STANDING_MAX, EVENT_ASKS_PER_WINDOW, EVENT_ASKS_WINDOW_MS, EVENT_ROLE_CHIEF } from '../../src/net/eventKillLaw.js';
import { streetRevenant, heldRevenant, revenantCarried } from './ledRevenant.js';
import { undercroftHallNear } from '../../src/world/arena/arenaUndercroft.js';
import { drownedSpawn, abyssFires } from './abyssFoes.js';
import { eventAskRefusal } from './eventAsks.js';
import { layDown } from './downBody.js';
import { askTier, tierMark, greaterGiantRefusal, holdGreaterGiant } from './tierFoes.js';
import { farFoeTurner, farTermsOf } from '../../src/characters/farFoes.js';
import { partyToughness } from '../../src/systems/party/partyScale.js';

/** How far an ask's feet may stand from where the server believes the asker's body: a resting body stands still. */
export const ASK_FEET_SLACK_M = 2;
/**
 * The most of one account's encounters standing in a room at once. A rest breaks at its first encounter, so an honest
 * player has one standing, and a second lets one who ran from it rest again. With more, one player fills the room.
 */
export const ASKER_STANDING_MAX = 2;
/** The most of one account's asked foes standing in a walled room at once: a quest's wave, a pack round its bounty. */
export const ASKED_STANDING_MAX = 8;
/** The most foes one account asks a room to stand in ASKED_WINDOW_MS while its body stays put (asksAllowed). */
export const ASKED_PER_WINDOW = 12;
/** And in a room with no walls, where the largest pack a page stands in one turn is twice a walled room's. */
export const LED_ASKED_PER_WINDOW = ASKED_PER_WINDOW + ASKED_STANDING_MAX;
export const ASKED_WINDOW_MS = 10_000;
/** How far outside the room's walls an asked foe's feet may be named, in metres. */
export const ASKED_BOUNDS_SLACK_M = 10;
/** The one band and sight test a rest's encounter in a dungeon is placed by (IntermittentEnemySpawn's dungeon arm). */
export const REST_ARM = SPAWNER_ARMS.dungeonRest;
/**
 * The tries the server's search makes for an ask. A client asks only once its own search found a spot, so one is
 * there; DFU's spawner tries every frame until it stands the foe. A narrow hall finds one in a hundred tries, and a
 * try costs about a microsecond.
 */
export const REST_SEARCH_TRIES = 256;
/**
 * The most foes and bodies a room with no walls holds. A cell of the open world is thirteen kilometres wide and a
 * town's whole crowd stands in one, so its count is not one frame's: each seat is told its own and the others'
 * near its body (recordsBySeat).
 */
export const LED_ROOM_FOES_MAX = 2048;
/**
 * The most of one account's asked foes standing at once in a room with no walls, where every foe of its page's
 * pools is asked for. The largest group the game stands for one player there is a raid's (MAX_RAID_ENEMIES, 25)
 * with its leader, and the watch may send a wave of five beside it; a bounty's pack is 8 and a camp 5. It is one
 * frame's worth, so a seat is told every standing foe of its own (recordsBySeat).
 */
export const LED_ASKED_STANDING_MAX = SHARED_FOES_MAX;
/**
 * How far a body moves in a room with no walls before its page has let go every foe it stood there: the page lets
 * an encounter's foe go this far behind its player (src/scenes/exteriorFoes.js ENCOUNTER_CULL_DISTANCE). A fast
 * journey meets new foes at that rate, so each this many metres its body moved lets its account ask for a whole
 * LED_ASKED_STANDING_MAX more in the window (asksAllowed).
 */
export const ASKED_RENEW_M = 120;
/**
 * The most standing sets a body earns by moving in one window. The server believes a cell's body as fast as a
 * journey's top (fieldBody.js fieldMps), and where an unexplained placement puts it while GS_PLACES is off, so the
 * distance alone bounds nothing: a page that takes its foes down could ask again as fast as it says it moved.
 */
export const ASKED_MOVING_SETS = 2;
/**
 * How many foes one account may ask a room to stand in ASKED_WINDOW_MS: ASKED_PER_WINDOW, or in a room with no
 * walls (`led`) LED_ASKED_PER_WINDOW and LED_ASKED_STANDING_MAX more for each ASKED_RENEW_M its body moved across the ground since the first
 * of the window's asks (`lately`, the oldest first) that knew where it stood, to `feet`, where the server believes it
 * stands now, up to ASKED_MOVING_SETS sets. A body that stands still, or walks back and forth, asks for no more.
 * @param {boolean} led @param {{ at: number, feet: number[] | null }[]} lately @param {ArrayLike<number> | null} feet
 * @returns {number}
 */
export function asksAllowed(led, lately, feet) {
  const from = led && feet ? lately.find((s) => s.feet)?.feet : null;
  const still = led ? LED_ASKED_PER_WINDOW : ASKED_PER_WINDOW;
  if (!from || !feet) return still;
  const sets = Math.min(ASKED_MOVING_SETS, Math.hypot(feet[0] - from[0], feet[2] - from[2]) / ASKED_RENEW_M);
  return still + Math.floor(sets * LED_ASKED_STANDING_MAX);
}
/** How far from a seat's body another seat's held foe is told to it, in metres. */
export const LED_TOLD_M = 300;
/**
 * The most of its own held foes a seat's frame carries in a room with no walls: every foe and every ally that can
 * stand at once, every one of a world event's, and room for their bodies. A foe its page was never told would stand
 * there at the health it last heard, and never die.
 */
export const LED_OWN_TOLD_MAX = 2 * (EVENT_STANDING_MAX + 2 * LED_ASKED_STANDING_MAX);
/** How long a body lies in a room with no walls after the seat that asked for it has left: it may come back. */
export const LED_ORPHAN_BODY_MS = 5 * 60_000;

/** Whether ask `ask` names the foe `carried` is: its species, and for a foe that stands the marks it wears. A page
 *  numbers its foes afresh when it loads, so a number alone may name another foe than the one carried under it. */
const sameFoe = (/** @type {any} */ carried, /** @type {any} */ ask) => {
  const { mobileType, street } = carried.rec ?? {};
  if (mobileType !== ask.t) return false;
  if (carried.dead) return true;
  if ((carried.rec?.ally === true) !== (ask.ally === true)) return false;
  // a revenant is its record's alone: another record's ask, or a plain foe's, is another foe
  if ((street?.revenant?.id ?? null) !== (ask.revenant?.id ?? null)) return false;
  // a Greater Giant is its index's alone, and a Giant that is none is another foe
  if ((street?.tier?.giant ?? null) !== (ask.giant ?? null)) return false;
  const special = (street?.leader ?? 0) === (ask.leader ?? 0) && !!street?.boss === !!ask.boss && (street?.side ?? null) === (ask.side ?? null);
  return special && (street?.eliteFoe === true) === (ask.elite === true) && (street?.champion ?? null) === (ask.champion ?? null);
};

/**
 * The rest encounters of one room's foes (foes.js RoomFoes), by the room's number for each: from 1, in the order they
 * stood, as a room host numbers its shared ones, and round from 1 again past the loot key's bound (`_number`).
 * A frame carries at most SHARED_FOES_MAX, the standing first and then the newest bodies, so an ask is refused while
 * that many are held: standing, or dead with no frame to tell it yet. Past the cap the body that died first is
 * forgotten. A room with no walls holds LED_ROOM_FOES_MAX, and tells each seat the ones about it.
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
    /** Each account's asks taken whose foe is still being built. @type {Map<unknown, number>} */
    this.building = new Map();
    /** When each account asked the room to stand a foe of its own, and where its body stood then, within the window.
     *  @type {Map<unknown, { at: number, feet: number[] | null }[]>} */
    this.standsAt = new Map();
    /** The same for the foes of a world event, the newest EVENT_ASKS_PER_WINDOW. @type {Map<unknown, number[]>} */
    this.eventStandsAt = new Map();
    /** The dungeon's own campfires, laid out on the first ask. */
    this.fires = null;
    /** How many rest encounters the room has rolled in an abyss, which numbers each as its page numbers a spawn. */
    this.abyssSpawns = 0;
    /** Whether the cap has forgotten a body, which a client may still hold. */
    this.shed = false;
    this.stood = 0;
    this.refused = 0;
  }

  get size() {
    return this.byId.size;
  }

  /** The most the room holds: one frame's worth where every seat is told every one, more in a room with no walls. */
  get most() {
    return this.room.led ? LED_ROOM_FOES_MAX : SHARED_FOES_MAX;
  }

  /** The most of one account's asked foes standing at once: a walled room's, or a room's with no walls. */
  get askedMost() {
    return this.room.led ? LED_ASKED_STANDING_MAX : ASKED_STANDING_MAX;
  }

  get(id) {
    return this.byId.get(id) ?? null;
  }

  /**
   * Whether the room still has foe `f`. One a page asked for leaves it when its page takes it down or its seat walks
   * on. Nothing that lands on it here may count then: it stands in the next room, and would die in both.
   * @param {any} f
   */
  holds(f) {
    return !f.enc || this.get(f.i) === f;
  }

  values() {
    return this.byId.values();
  }

  /**
   * How many of the room's encounters a frame must still carry: the ones standing or being built, and the bodies whose
   * death no frame has told. With `who`, that account's alone.
   */
  held(who = undefined) {
    const mine = (asker) => who === undefined || asker === who;
    let n = 0;
    for (const [asker, k] of this.building) if (mine(asker)) n += k;
    for (const f of this.byId.values()) if (!(f.dead && f.told) && mine(f.asker)) n++;
    return n;
  }

  /**
   * One account's held foes of a world event: the standing, or with `bodies` every one a frame must still carry.
   * An event's pack is as large as the event makes it, so it never spends the count a quest's wave or a bounty's
   * pack is held to, nor they its. Its bound counts no body: one that fell a moment ago is no foe of the pack's.
   */
  eventsOf(who, bodies) {
    let n = 0;
    for (const f of this.byId.values()) if (f.evt && f.asker === who && (bodies ? !(f.dead && f.told) : !f.dead)) n++;
    return n;
  }

  /** Why an ask for a world event's foe comes too fast, or null, noted as it is asked: an event's own pace is far
   *  under EVENT_ASKS_PER_WINDOW, which bounds what a page can make the room build. */
  _eventAsksRefusal(who, nowMs) {
    const lately = (this.eventStandsAt.get(who) ?? []).filter((at) => nowMs - at < EVENT_ASKS_WINDOW_MS);
    if (lately.length >= EVENT_ASKS_PER_WINDOW) return 'too many asks';
    this.eventStandsAt.set(who, [...lately, nowMs]);
    return null;
  }

  /** Whether a full frame lists every encounter a client of the room may hold. */
  whole() {
    return !this.shed && this.byId.size <= this.most;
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
    // an abyss takes its light fixtures, and the fires go with a hearth that burns in one
    if (this.room.level.abyss) this.fires = abyssFires(dungeon.blocks, this.fires, plan.fires.length);
    return this.fires;
  }

  /** The dungeon's own encounter table, as its clients' mods pick it for this dungeon. */
  _table() {
    return encounterTable(this.room.level.location?.mapTableData?.dungeonType, this.room.place) ?? [];
  }

  /**
   * The next encounter's number: one past the last, and 1 again past the loot key's bound (gsWire.js
   * GS_LOOT_NUMBER_MAX), so a room that never empties numbers on. A number an encounter of the room still holds is
   * passed over: the room holds far fewer than the bound, so one is always free. A body the room let go may have
   * left its container under the number, which goes: the number names the new foe's alone.
   */
  _number() {
    do this.seq = this.seq >= GS_LOOT_NUMBER_MAX ? 1 : this.seq + 1;
    while (this.byId.has(this.seq));
    this.room.loot.rose(`enc:${this.seq}`);
    return this.seq;
  }

  /** Why the room stands no encounter for this body, or null: its layout not stood, no body. */
  _closed(body) {
    if (!this.room.laidOut) return 'the room has no foes yet';
    if (!body) return 'no body';
    return null;
  }

  /** Why an ask is refused before any spot is sought, or null. The gap is spent last, so a refused ask spends none. */
  _refusal(body, ask, who, nowMs) {
    const closed = this._closed(body);
    if (closed) return closed;
    // the arena's undercroft breaks no rest in its hall's reach, where its page asks for none
    if (undercroftHallNear(this.room.hall, body)) return "in the fighters' hall";
    if (ask.lo !== REST_ARM.minDistance || ask.hi !== REST_ARM.maxDistance || ask.v !== REST_ARM.lineOfSightCheck) return "not a rest's band";
    if (!this._table().includes(ask.t)) return 'a species the table cannot give';
    if (Math.hypot(ask.f[0] - body[0], ask.f[1] - body[1], ask.f[2] - body[2]) > ASK_FEET_SLACK_M) return 'feet away from the body';
    if (this.held() >= this.most) return 'the room is full';
    if (this.held(who) >= ASKER_STANDING_MAX) return 'the asker has its most standing';
    if (!restAskDue(this.askedAt, who, nowMs)) return 'inside the gap';
    return null;
  }

  /**
   * A seat's ask (gsWire.js readGsRest). Answers `{ refused }` with the reason, or `{ stood }`, a promise of the foe
   * or of null where no spot or no foe stands.
   * @param {any} seat @param {import('../../src/systems/dungeon/roomEncounters.js').RestAsk} ask @param {number} nowMs
   */
  ask(seat, ask, nowMs) {
    return this._taken(
      seat,
      (body, who) => this._refusal(body, ask, who, nowMs),
      (who, body) => this._stand(seat, who, body, ask.y),
    );
  }

  /**
   * One ask taken, a rest's or a named foe's: the asker is its seat's account and its body the one the server
   * believes, `refusal(body, who)` gives the reason it is refused, and `build(who, body)` promises its foe, held
   * against the asker's count while it is built.
   */
  _taken(seat, refusal, build) {
    const who = seat.account ?? seat;
    const body = seat.shadow?.anchored && seat.shadow.motor?.pos ? [...seat.shadow.motor.pos] : null;
    const refused = refusal(body, who);
    if (refused) {
      this.refused++;
      return { refused };
    }
    this.building.set(who, (this.building.get(who) ?? 0) + 1);
    const stood = build(who, body).finally(() => {
      const left = (this.building.get(who) ?? 1) - 1;
      if (left > 0) this.building.set(who, left);
      else this.building.delete(who);
    });
    return { stood };
  }

  /** Why the room's walls take no foe on the feet asked, or null: inside them, and on a floor unless it flies. */
  _wallsRefusal(ask, basics, led = false) {
    const box = this.room.level.collider.bounds?.();
    const out = (k) => ask.p[k] < box.min[k] - ASKED_BOUNDS_SLACK_M || ask.p[k] > box.max[k] + ASKED_BOUNDS_SLACK_M;
    if (!box || out(0) || out(1) || out(2)) return 'outside the walls';
    const lands = led || (basics.behaviour ?? 'General') === 'Flying' || floorLanding(this.room.level.collider, [ask.p[0], ask.p[1] + 0.2, ask.p[2]]);
    return lands ? null : 'no floor there';
  }

  /** Why an ask to stand a named foe is refused, or null: the checks a room's host makes of a guest's own stand. */
  _standRefusal(body, ask, who, nowMs, carried = false) {
    const closed = this._closed(body);
    if (closed) return closed;
    const basics = ENEMY_BASICS[ask.t];
    const kind = basics?.maleTexture ? enemyEntityType(ask.t) : null;
    if (kind !== 'monster' && kind !== 'class') return 'no such foe';
    // A led foe stands near the body that asks for it; in a walled room inside the walls, on the page's own floor.
    const led = this.room.led || ask.led === true;
    const placed = (this.room.led ? null : this._wallsRefusal(ask, basics, led)) ?? (led ? ledStandRefusal(body, ask) : null);
    if (placed) return placed;
    // a world event's foes are counted by the event's own bound, and every other foe by its side's without them
    const apart = ask.ally === true ? 0 : this.eventsOf(who, true);
    const mine = ask.event ? this.eventsOf(who, false) + (this.building.get(who) ?? 0) >= EVENT_STANDING_MAX : heldOnSide(this, who, ask.ally === true) - apart >= this.askedMost;
    const most = this.held() >= this.most ? 'the room is full' : mine ? 'the asker has its most standing' : null;
    if (most) return most;
    // A foe its character carried in was counted where it was first asked for. A player who fights at a cell's
    // edge crosses it again and again, and each crossing asks for every foe at its heels.
    if (carried) return null;
    // a world event's foe is one the event itself stood (eventAsks.js)
    const wrong = eventAskRefusal(ask, this.room.key, Date.now());
    if (wrong) return wrong;
    if (ask.event) return this._eventAsksRefusal(who, nowMs);
    const lately = (this.standsAt.get(who) ?? []).filter((s) => nowMs - s.at < ASKED_WINDOW_MS);
    if (lately.length >= asksAllowed(!!this.room.led, lately, body)) return 'too many asks';
    this.standsAt.set(who, [...lately, { at: nowMs, feet: body ? [body[0], body[1], body[2]] : null }]);
    return null;
  }

  /**
   * A seat's ask to stand a foe it names where it names (gsWire.js readGsStand): a quest's foe, a loose one of the
   * page's own. The server builds it by the roster's own build at the room's level, so its health, its kit and its
   * brain are the server's, and it hunts, swings, takes blows and leaves a body as a rest's encounter does. Answers
   * `{ refused }` with the reason, or `{ stood }`, a promise of the foe or of null where none stands.
   * @param {any} seat @param {{ n: number, t: number, p: number[], y: number|null, gender: string, passive: boolean }} ask @param {number} nowMs
   */
  stand(seat, ask, nowMs) {
    // What its character carries from the room it left (ledCarry.js): that foe, with the health it has, or that
    // body with its list, stands again here in place of a new one. The ask's own word of what it is counts for nothing.
    // Only a room with no walls is left on foot with a foe at the heels: a dungeon's and a building's foes go with it.
    const carried = this.room.led ? takeCarried(seat, ask.n, this.room.loot.clock()) : null;
    if (carried && carried.dead === (ask.carry === true) && sameFoe(carried, ask)) return this._standCarried(seat, ask, carried, nowMs);
    // a foe felled as its page's socket closed is asked for as standing, since its page never heard of the death:
    // it stays dead, and its body is stood for the ask, so the record tells the page (ledCarry.js `unheard`)
    if (carried?.dead && carried.unheard && !ask.carry && sameFoe(carried, ask)) return this._standCarried(seat, ask, carried, nowMs);
    // a body its page has not asked for as one stays carried; a foe its page calls a body fell there alone, and
    // one its page asks for as another kind of foe is a number used again: both are carried no more
    if (carried?.dead && !ask.carry) putCarried(seat, carried);
    if (ask.carry) return this._standKept(seat, ask);
    // a new foe's marks stand on the relay's grant for it (spawnGrant.js); a carried foe was asked for where it first stood
    const ungranted = this.room.spawnGrants?.refusal(this, seat, ask);
    if (ungranted) return ungranted;
    return this._taken(
      seat,
      (body, who) => this._giantRefusal(body, ask) ?? this._standRefusal(body, ask, who, nowMs),
      (who, body) => this._standNamed(who, ask, seat, body),
    );
  }

  /** Why an ask naming one of Cyrodiil's Greater Giants is refused, or null (tierFoes.js greaterGiantRefusal). */
  _giantRefusal(body, ask) {
    if (ask.giant == null) return null;
    return greaterGiantRefusal(askTier(this.room.level, body, ask), ask, this.room.wallMs());
  }

  /** A carried foe stood again: a body where it lay, with no ask of the room; a standing foe where its page leads
   *  it, by the room's own checks. One the room cannot place yet goes back into the carries for the next ask. */
  _standCarried(seat, ask, carried, nowMs) {
    const answer = this._taken(
      seat,
      (body, who) => (carried.dead ? null : this._standRefusal(body, ask, who, nowMs, true)),
      (who) => this._standAgain(who, ask, seat, carried),
    );
    if (answer.refused) putCarried(seat, carried);
    return answer;
  }

  /** An ask for a body its seat left lying here while another seat stood in the room: the body is its asker's again. */
  _standKept(seat, ask) {
    const mine = seat.account ?? seat;
    for (const f of this.byId.values()) {
      if (!f.led || !f.dead || f.asker !== mine || f.askN !== ask.n || f.rec?.mobileType !== ask.t) continue;
      f.askSeat = seat;
      f.askSent = false;
      return { stood: Promise.resolve(f) };
    }
    this.refused++;
    return { refused: 'nothing carried' };
  }

  /** The carried foe built from what it was first built from, with the health it had, and a body with its box. */
  async _standAgain(who, ask, seat, carried) {
    const at = carried.dead ? carried.feet : ask.p;
    const foe = await this.room._build({ ...carried.rec, x: at[0], y: at[1], z: at[2] }, carried.level, null, true);
    if (!foe) return null;
    foe.ai.yaw = carried.dead ? carried.yaw : (ask.y ?? carried.yaw);
    const e = foe.entity;
    // its health is for the group of the room it left, and this room may stand for another
    const raise = partyToughness(e.groupSize ?? 1) / partyToughness(carried.group ?? 1);
    e.maxHealth = Math.round(carried.maxHealth * raise);
    // rounded up, so one that stands keeps a point, and one laid down with none, as a revenant is, stays down
    e.health = carried.dead ? 0 : Math.min(e.maxHealth, Math.ceil(carried.health * raise));
    Object.assign(foe, { enc: true, asked: true, asker: who, askSeat: seat, askN: ask.n, led: true, i: this._number(), rec: carried.rec, builtLevel: carried.level });
    if (e.eliteFoe === true || e.champion != null) foe.marks = { elite: e.eliteFoe === true && carried.rec.street?.ownDrop !== true, champion: e.champion != null ? (carried.rec.street?.champion ?? null) : null };
    if (carried.quest) foe.quest = true;
    if (carried.rec?.evt) foe.evt = carried.rec.evt;
    if (carried.rev) revenantCarried(foe, carried.rev);
    restoreHealthLost(foe, carried);
    // a Greater Giant at its asker's heels is still its one standing copy
    const giant = carried.rec?.street?.tier?.giant;
    if (Number.isInteger(giant) && !carried.dead) holdGreaterGiant(giant, foe, this.byId);
    if (carried.dead) {
      foe.dead = true;
      foe.ai.moving = false;
      foe.killedMs = this.room.nowMs ?? 0;
      if (carried.down) layDown(foe);
      if (carried.box) this.room.loot.carryIn(`enc:${foe.i}`, foe, carried.box);
      // its asker's own kill is named so on its record, for a page that asked for it as standing
      if (carried.mine) foe.killedBy = seat;
    }
    this.byId.set(foe.i, foe);
    this.stood++;
    return foe;
  }

  /**
   * The named foe built where it was asked and numbered among the room's encounters, or null where none stands.
   * `body` is where the server believes its asker's body, which a cell's tiered ground is read under.
   */
  async _standNamed(who, ask, seat, body = null) {
    const record = { mobileType: ask.t, gender: ask.gender, x: ask.p[0], y: ask.p[1], z: ask.p[2], spawnDistanceType: 0, ...(ask.passive ? { reaction: 'passive' } : {}) };
    // A led foe is built at its asker's level, as that page's own spawner draws it; a walled room's at the room's.
    const led = this.room.led === true || ask.led === true;
    const asked = led ? Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(seat.level) || this.room.playerLevel)) : this.room.playerLevel;
    // a dungeon's foe its page stood at a level of its own is built near it, and takes no scaling, as its page's build
    const named = led && !ask.ally && ask.level != null ? namedFoeLevelOf(ask.level, asked) : null;
    const level = named ?? asked;
    // What a foe of the street wears (dungeon/foeMarks.js): the marks its page stood it with, an elite and its traits
    // (or a plain foe's traits) or a champion's trait, and in a cell the wilderness's scaling by the server's own
    // terms (wilds.js).
    const wilds = led ? wildsTermsOf(this.room.level, seat, ask, this.room.loot.clock()) : null;
    // and the tiered ground under its asker's body: Cyrodiil's tiers and the open sea's rings (tierFoes.js)
    const tier = led ? tierMark(askTier(this.room.level, body, ask), ask) : null;
    // In a dungeon a led foe is one its page stood loose: its page's build scales it by the place and by its
    // player (foes.js _build), so the server's copy takes its asker's terms.
    const place = this.room.level?.location;
    // a class foe its page stood as a revenant there is built at its rank's level, and its page scales it no more
    const ranked = !!ask.revenant && ask.revenant.named !== true && isClassEnemyId(ask.t);
    const dungeon = led && named == null && !ranked && !this.room.led && !place?.building && Number.isInteger(place?.mapTableData?.dungeonType) ? seatScaleOf(seat) : null;
    if (!led) record.encounter = true;
    const pay = grantedPay(ask.grant);
    if (pay < 1) record.packPay = pay;
    // A raid's leader, the season's Colossus, a staff event's mini boss and a spawner's side are marks too, worn by
    // the same rule.
    const special = { leader: ask.leader ?? 0, boss: ask.boss ?? null, ownDrop: ask.ownDrop === true, side: ask.side ?? null };
    if (ask.elite || ask.champion != null || ask.traits || ask.side != null || wilds || tier || dungeon || ask.boss) record.street = { eliteFoe: ask.elite === true, traits: ask.traits ?? 0, champion: ask.champion ?? null, wilds, tier, dungeon, ...special };
    // an ally wears no mark and no scaling: its side, and the level its maker named (heldBlows.js)
    if (ask.ally) allyRecord(record, ask);
    // A revenant's terms are a mark too, worn over the rest; a class foe of it is built its rank's levels higher (foes.js _build).
    if (ask.revenant) record.street = { eliteFoe: ask.elite === true, traits: ask.traits ?? 0, champion: ask.champion ?? null, wilds, tier, dungeon, ...special, revenant: streetRevenant(ask.revenant, ask.t, this.room.loot.clock()) };
    const foe = await this.room._build(record, level, null, led);
    if (!foe) return null;
    if (ask.y != null) foe.ai.yaw = ask.y;
    Object.assign(foe, { enc: true, asked: true, asker: who, askSeat: seat, askN: ask.n, led, i: this._number() });
    // what it was built from, kept for the room its asker stands in next (ledCarry.js)
    if (led) Object.assign(foe, { rec: record, builtLevel: level });
    // a world event's foe: its kill is told with the event's tag, and with the chief's role where the server
    // itself holds the mark that makes it one (seatEvents.js tellKill)
    if (ask.event) foe.evt = record.evt = { k: ask.event.k, r: ask.boss || ask.leader ? EVENT_ROLE_CHIEF : ask.event.r };
    // and the room it was stood in, which holds its event's ledger: what it was built from goes with it over an edge.
    // That is the relay's room its asker stands in: a dungeon's foes are keyed by its location id, which no room is.
    if (ask.event) record.evtRoom = seat?.roomKey ?? this.room.key;
    // What it wears is what its body's list is rolled by (loot.js), and a quest's foe's body is its asker's alone.
    const { eliteFoe, champion } = foe.entity;
    // a hunter's mark is an elite whose body carries its kind's own drop, never an elite's pieces
    if (eliteFoe === true || champion != null) foe.marks = { elite: eliteFoe === true && ask.ownDrop !== true, champion: champion != null ? ask.champion : null };
    if (ask.ownDrop === true) foe.hunt = 1;
    if (ask.quest) foe.quest = true;
    // what the server keeps of a revenant past its sheet: its last stands, and whether it is down (ledRevenant.js)
    if (record.street?.revenant) foe.rev = heldRevenant(record.street.revenant);
    this.byId.set(foe.i, foe);
    if (Number.isInteger(tier?.giant)) holdGreaterGiant(/** @type {number} */ (tier?.giant), foe, this.byId);
    this.stood++;
    return foe;
  }

  /** The led foes an account asked for are taken down: its page took one down (`only`), or its seat left the room.
   *  A led foe is its page's to move, so with no page it is nobody's. With `bodiesStay` its bodies lie on, for the
   *  seats still here: all of them, or those a test given in its place answers for. Answers how many went. */
  ledGone(who, only = null, bodiesStay = false) {
    let gone = 0;
    for (const [i, f] of this.byId) {
      if (!f.led || f.asker !== who || (only != null && i !== only)) continue;
      // `bodiesStay` true keeps every body, and a test of its own keeps the bodies it answers for
      if (f.dead && (bodiesStay === true || (typeof bodiesStay === 'function' && bodiesStay(f)))) continue;
      this.byId.delete(i);
      gone++;
    }
    return gone;
  }

  /** The species rolled at the asker's level, as its own rest rolls it, and in a dungeon far from a city turned into a
   *  stronger one as its other foes are; null where the table gives none. */
  _species(seat) {
    const level = Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(seat.level ?? this.room.playerLevel) || 1));
    const dungeonType = this.room.level.location?.mapTableData?.dungeonType;
    const rolled = chooseRandomEnemy({ ...this.room.place, dungeonType, playerLevel: level }, this.room.rolls);
    if (rolled === -1 || !ENEMY_BASICS[rolled]) return null;
    const turn = farFoeTurner({ terms: farTermsOf(this.room.farGrade, level), dungeonType });
    const t = turn ? turn(rolled, this.room.rolls) : rolled;
    // an Ocean Hole's abyss destroys a flame foe it spawns and may make another one of the deep's, by its count of spawns
    const abyss = this.room.level.abyss;
    return abyss ? drownedSpawn(t, abyss.pit, ++this.abyssSpawns) : t;
  }

  /**
   * The host's own search round the body the server believes, as an honest asker's placement searches round its feet.
   * The client's spot is never read: the search bounds its height and passes its back faces as the asker's does. The
   * rest's arm takes any bearing, so no field of view is read.
   */
  _spot(body, yaw) {
    const { collider } = this.room.level;
    const fires = this._fires();
    const occupied = entityOccupancy(
      (f) => f.ai?.feet,
      () => [...this.room.foes, ...this.byId.values()],
      body,
    );
    const playerFeet = [body[0], body[1] + 0.9, body[2]];
    const env = placeFoeEnv({ collider, playerFeet, playerYawRad: yaw, fovDegrees: 0, rolls: this.room.rolls, isOccupied: occupied });
    return encounterSpotIn(env, REST_ARM, (p) => inFireWard(fires, p), REST_SEARCH_TRIES);
  }

  /** The foe built by the roster's own build at the room's level, as a room host builds an asked one at its own. */
  async _stand(seat, who, body, yaw) {
    const t = this._species(seat);
    const spot = t == null ? null : this._spot(body, yaw);
    if (!spot) return null;
    const fly = (ENEMY_BASICS[t].behaviour ?? 'General') === 'Flying';
    const record = { mobileType: t, gender: 'unspecified', x: spot.x, y: fly ? spot.y + 1.5 : spot.y, z: spot.z, spawnDistanceType: 0, encounter: true };
    const foe = await this.room._build(record, this.room.playerLevel);
    if (!foe) return null;
    foe.ai.yaw = Math.atan2(body[0] - spot.x, body[2] - spot.z);
    foe.enc = true;
    foe.asker = who;
    foe.i = this._number();
    this.byId.set(foe.i, foe);
    this.stood++;
    return foe;
  }

  /**
   * Their records for a foes frame (`x`): what changed, or every one when `full`. The standing go first, then the
   * newest bodies, at most SHARED_FOES_MAX, as the room host's frame carries its own. Then the cap sheds.
   */
  records(nowMs, full) {
    const list = [...this.byId.values()].sort((a, b) => (a.dead ? 1 : 0) - (b.dead ? 1 : 0) || (a.dead ? b.killedMs - a.killedMs : 0));
    const out = [];
    for (const f of list.slice(0, SHARED_FOES_MAX)) {
      const r = this.room._record(f, nowMs, full);
      if (r) out.push(r);
      // A dead foe's record is this frame's, or one sent before that said it died.
      if (f.dead) f.told = true;
    }
    this._shed();
    return out;
  }

  /**
   * A room with no walls: what each seat's frame carries of the held foes. Every record is read once, as `records`
   * reads them. A seat is told its own, the standing first and then its newest bodies, LED_OWN_TOLD_MAX at most. While
   * those are under SHARED_FOES_MAX it is told the others' within LED_TOLD_M of its body too, the standing and the
   * nearest first, up to that many in all. Answers `(seat) => records`, `any` on it saying whether any record changed.
   */
  recordsBySeat(nowMs, full) {
    /** Each asker's own, and every one by the square of ground it stands on. @type {Map<unknown, any[]>} */
    const own = new Map();
    /** @type {Map<string, any[]>} */
    const ground = new Map();
    const put = (map, key, entry) => (map.get(key) ?? map.set(key, []).get(key)).push(entry);
    const squareOf = (p) => `${Math.floor(p[0] / LED_TOLD_M)},${Math.floor(p[2] / LED_TOLD_M)}`;
    let any = false;
    for (const f of this.byId.values()) {
      const r = this.room._record(f, nowMs, full);
      if (!r) continue;
      any = true;
      const entry = { f, r };
      put(own, f.asker, entry);
      put(ground, squareOf(f.ai.feet), entry);
      // its asker's frame carries it now, or its asker is gone: either way its death is told
      if (f.dead && !f.told) f.told = true;
    }
    this._shed(nowMs);
    const bodiesLast = (a, b) => (a.f.dead ? 1 : 0) - (b.f.dead ? 1 : 0);
    for (const list of own.values()) list.sort((a, b) => bodiesLast(a, b) || (a.f.dead ? b.f.killedMs - a.f.killedMs : 0));
    const toldTo = (/** @type {any} */ seat) => {
      const me = seat.account ?? seat;
      const out = (own.get(me) ?? []).slice(0, LED_OWN_TOLD_MAX).map((e) => e.r);
      const at = seat.shadow?.anchored ? seat.shadow.motor?.pos : null;
      if (!at || out.length >= SHARED_FOES_MAX) return out;
      const [cx, cz] = [Math.floor(at[0] / LED_TOLD_M), Math.floor(at[2] / LED_TOLD_M)];
      const near = [];
      for (let dx = -1; dx <= 1; dx++) {
        for (let dz = -1; dz <= 1; dz++) {
          for (const e of ground.get(`${cx + dx},${cz + dz}`) ?? []) {
            if (e.f.asker === me) continue;
            const far = Math.hypot(e.f.ai.feet[0] - at[0], e.f.ai.feet[2] - at[2]);
            if (far <= LED_TOLD_M) near.push({ f: e.f, r: e.r, far });
          }
        }
      }
      near.sort((a, b) => bodiesLast(a, b) || a.far - b.far);
      for (const e of near.slice(0, SHARED_FOES_MAX - out.length)) out.push(e.r);
      return out;
    };
    toldTo.any = any;
    return toldTo;
  }

  /**
   * Past the cap, the bodies that died first, each once a frame has told its death. A later full frame that does not
   * list a body tells the client to keep it (XF_STANDING); a death no frame has told would take a standing foe away.
   * In a room with no walls a body whose asker's seat has left goes after LED_ORPHAN_BODY_MS, whatever the count.
   * A page may show a body let go here a while yet, so its container is kept that while (loot.js sweep).
   */
  _shed(nowMs = null) {
    const letGo = (/** @type {any} */ f) => {
      this.byId.delete(f.i);
      f.shedWall = this.room.loot.clock();
      this.shed = true;
    };
    if (this.room.led && nowMs != null) {
      for (const f of this.byId.values()) {
        if (!f.dead || !f.told || f.askSeat?.left !== true || nowMs - f.killedMs < LED_ORPHAN_BODY_MS) continue;
        letGo(f);
      }
    }
    while (this.byId.size > this.most) {
      let first = null;
      for (const f of this.byId.values()) if (f.dead && f.told && !(first && first.killedMs <= f.killedMs)) first = f;
      if (!first) return;
      letGo(first);
    }
  }
}
