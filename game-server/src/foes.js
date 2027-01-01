// A dungeon's foes, run by the server when it starts with GS_FOES=1. The roster is the layout's, read as the
// client's dungeon build reads it, and each foe wears the room's marks by the client's own rule. Each foe steps on
// the client's own motor, attack machine and sprite, on the server's walls. A melee blow a seat claims is judged
// and rolled here, so no client says what its sword did, and so is a foe's blow at the seat it hunts. Shots both
// ways fly here (shots.js), and spells' missiles on the same flights (spellFlight.js). What goes out is the room
// host's foes frame: a client stands these foes as puppets, as it stands another host's foes.
// The mods an online client loads stand its foes here too (mods.js), so the server rolls the client's tables.
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { collectDungeonEnemies, dungeonPlace, layoutFoeYawDeg } from '../../src/characters/dungeonEnemies.js';
import { farTermsOf, standLayoutFoes } from '../../src/characters/farFoes.js';
import { dungeonFarGrade } from '../../src/systems/dungeon/farDungeon.js';
import { standInDungeon } from '../../src/systems/dungeon/dungeonFoeStand.js';
import { ENEMY_BASICS, enemyEntityType, isClassEnemyId } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity, loadEnemyCareer, applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { EnemyAI, foeFrameDt } from '../../src/characters/enemy/enemyMotor.js';
import { EnemyAttack } from '../../src/characters/enemy/enemyAttack.js';
import { enemyControllerHeight, idleSpriteHeight, flyerStandFeet } from '../../src/characters/enemy/enemyAnchor.js';
import { bumpAtkCount, PLAYER_TARGET } from '../../src/characters/enemy/enemyTargets.js';
import { MobileUnit } from '../../src/characters/mobile/mobileUnit.js';
import { TextureFile, texName } from '../../src/formats/textureFile.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { calculateAttackDamage, chooseEnemyWeapon } from '../../src/combat/formulas.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
import { equipTableOf, EQUIP_SLOTS, fistsForbidden } from '../../src/systems/equip.js';
import { liveStat } from '../../src/systems/statMods.js';
import { hasBowAttack, makeEnemiesHostile, foeMeleeReaches, equipEnemy, SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';
import { blowScaled, withBlowRoom } from '../../src/ai/foeBlows.js';
import { releaseTactics, withTacticsScope } from '../../src/ai/tactics.js';
import { noteFighter, foeFightersUpTo, partyFoeHits } from '../../src/systems/party/partyScale.js';
import { fightersWeighed } from '../../src/systems/party/groupStand.js';
import { foeRosterSeed } from '../../src/systems/dungeon/foeRoster.js';
import { dungeonDayOf } from '../../src/world/dungeon/dungeonDayRoll.js';
import { instanceOf } from '../../src/net/instanceRoom.js';
import { isStaffBoss, staffBossTaken, STAFF_BOSS_FIGHTERS_MAX, refusesInstantDeath } from '../../src/systems/eliteFoes.js';
import { FOES_FULL_MS, FOE_HEALTH_MAX, FOE_LEVEL_MAX, HIT_HZ_MAX } from '../../src/net/wire.js';
import { OWNER_TM_MOD } from '../../src/net/ownerClock.js';
import { GS_FOES_MS } from '../../src/net/gsWire.js';
import { inflictPoison } from '../../src/systems/poisons.js';
import { ledMoved, ledSwing, ledReaches, ledDeclared, ledClock, ledStandOff, LED_STAND_M } from './ledFoes.js';
import { unaskedSummary } from './ledClockWhy.js';
import { heldSwingAt, heldAlly } from './heldBlows.js';
import { heldAllies, huntsAlly } from './allyHunt.js';
import { giantReach } from '../../src/systems/specialGems/giantForm.js';
import { bodySees, swingNear } from './sight.js';

// Ticks are stamped by the clock, so one can land a hair under GS_FOES_MS after the last send. Without
// slack that tick waits for the next and the stream runs every third tick. Half a tick of slack keeps it on
// every other tick, and still never sends on two ticks in a row.
export const FOES_DUE_MS = GS_FOES_MS - SIM_TICK_MS / 2;
import { dungeonRespawnMsAt, dungeonRespawnDue, sweepRespawns, RESPAWN_SWEEP_S } from '../../src/systems/dungeon/dungeonRespawn.js';
import { XF_WHOLE, XF_STANDING, REST_ASK_GAP_MS } from '../../src/systems/dungeon/roomEncounters.js';
import { stockSheet } from './character.js';
import { rollNotedAsSeat, rollWords } from './seatRolls.js';
import { inCrowd, seatAtSea, seatFollowUps, seatThorns } from './seatPowers.js';
import { gemGuarded, gemsAnswered, gemsDodged, stepSeatGems } from './seatGems.js';
import { foeLure, holdsWord } from '../../src/systems/specialGems/foeHolds.js';
import { SeatWounds } from './seatWounds.js';
import { RestEncounters } from './restEncounters.js';
import { createSpawnGate } from './spawnGrant.js';
import { AllyBlows } from './allyBlows.js';
import { RoomLoot } from './loot.js';
import { lootBuiltOf } from '../../src/systems/loot/lifeAdds.js';
import { restoreDead, settleKeptDead } from './roomKeep.js';
import { installRoomMods, foeTexture } from './mods.js';
import { magicFiles } from './magicFiles.js';
import { RoomSpells } from './spells.js';
import { strikeCtx, strikeWords } from './itemSpells.js';
import { take } from './bucket.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { lingerList } from './seatMagic.js';
import { RoomShots } from './shots.js';
import { spellFlight } from './spellFlight.js';
import { wearDungeonMarks, wearStreetMarks } from '../../src/systems/dungeon/foeMarks.js';
import { wearAllyTeam, allyLevelOf } from '../../src/systems/dungeon/foeMarks.js';
import { wildsScalingOf } from './wilds.js';
import { answersSeatHero, buildScaling, roomChallenge, seatScaleOf } from './seatChallenge.js';
import { parkLed, bodyStays } from './ledCarry.js';
import { bossStrikeAt, bossTakeAt, bossClockS, bossTraitsTick } from '../../src/systems/bossTraits.js';
import { traitWire, traitWireKey } from '../../src/scenes/foeTraitsHost.js';
import { armourWords, blockWords, dodgingWords, rollAtSeatHeard } from './seatRolls.js';
import { holdWindup, noteSeat, windupWire } from './windups.js';
import { RoomVitals } from './seatVitals.js';
import { BLOW_REFUSALS, countRefusal, refusalReasons } from './refusalTally.js';
import { tallySwing, tallyDodge, tallyBackstab, seatBehind, noteChallenge } from './seatEvents.js';
import { foeFell } from './killPay.js';
import { judgeUnprovedKill, noteHealthLost } from './unprovedKills.js';
import { watchStruck } from './seatCrimes.js';
import { swingFloorOf, SWING_BANK } from './seatHands.js';
import { watchSwing } from './swingWatch.js';
import { handWeapon } from './seatHand.js';
import { seatSwing } from './seatSwing.js';
import { senseBag } from './seatSenses.js';
import { unveil } from './seatConceal.js';
import { senseSeat, sneakSeat, realmMinute } from './seatSenses.js';
import { revenantDown, revenantRoars, revenantFalls, revenantFate, revenantWire } from './ledRevenant.js';
import { revenantNamed } from './ledRevenant.js';
import { greaterGiantFell, hallAllows, hallTier, hallLayoutFoes, wearHallTier } from './tierFoes.js';
import { builtLevel } from '../../src/systems/revenant/revenantSheet.js';
import { armHeldReflect } from './heldReflect.js';
import { heldCastAt } from './heldCasts.js';
import { chargeAt } from './seatCharge.js';
import { standElite } from './eliteStand.js';
import { roomPackLevel } from './packLead.js';
import { standRoomPacks } from './roomPacks.js';
import { RoomGroup } from './groupStand.js';
import { isArenaUndercroft } from '../../src/world/arena/arenaCity.js';
import { undercroftPopulation, undercroftFoes } from '../../src/world/arena/arenaUndercroft.js';
import { drownFoes } from './abyssFoes.js';
import { noteFelledBlow, noteFoeStruck, noteRoomStood } from './balanceLog.js';

/** A foe hunts the seat that struck it last for this long, whoever stands nearer. */
export const STRUCK_BY_MS = 5000;
/** A foe turns from the seat it hunts to another only when that one stands this much nearer. */
export const TARGET_SWITCH_M = 3;
/** How far past a weapon's reach a melee blow may land: each body moves between the client's swing and the server's judgement. */
export const MELEE_SLACK_M = 1;
/** The most height between a striker's feet and a foe's that a swing reaches across, as the duel referee holds it.
 *  A foe the striker's eyes are within reach of is near too, as its page measures (sight.js swingNear). */
export const MELEE_UP_M = 3;
/** The ticks of each foe's feet a blow is judged against: the half second a client's puppet trails the server's foe. */
export const TRAIL_TICKS = 10;
/** The quickest melee swing the shared weapon machine allows, in seconds. */
export { SWING_FLOOR_S };
export { SWING_BANK };
/** A dead foe's record names the seat that killed it this long, as the client host's record does. */
export const KILLED_BY_MS = 4000;
/** How often a seat's blows of one kind that took nothing are written to the log: the first at once, then at most
 *  once in this long, so a burst is dated without a line for every swing. */
export const BLOW_TOLD_MS = 10_000;
/** A sight line's start and end above the feet. */
const CHEST_M = 1;
/** The leave line's words for a seat's blows on a foe the server does not hold or holds fallen, or '' for none. */
const struckNothingWords = (tally) =>
  `${tally.unheld ? `, ${tally.unheld} blows on a foe the server does not hold` : ''}${tally.fallen ? `, ${tally.fallen} on a fallen foe` : ''}`;
/** A foe's height where its brain names none: a player's capsule. */
const FOE_HEIGHT_M = 1.8;

/** A blow that names nothing of itself, for a foe's boss traits: a melee blow with no weapon. */
const PLAIN_BLOW = Object.freeze({});

const q2 = (v) => Math.round(v * 100) / 100;
const q3 = (v) => Math.round(v * 1000) / 1000;

/** The weapon in a sheet's right hand, or null for bare hands. */
export function weaponOf(sheet) {
  try {
    const item = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
    return item?.group === 'Weapons' ? item : null;
  } catch {
    return null;
  }
}

export class RoomFoes {
  /**
   * @param {{ level: any, log?: (line: string) => void, rolls?: () => number, onGrant?: ((grant: any) => void) | null, kept?: any, vitals?: string }} deps
   *   `level` a dungeon level from levels.js: its walls, its laid-out blocks, its location and the game's files.
   *   `onGrant` is told of each piece the room's loot grants (loot.js). `kept` is what the room kept at its last
   *   drop (roomKeep.js), which this build takes back. `vitals` is GS_VITALS, the seats' counts' mode (seatVitals.js),
   *   and `rise` GS_RISE, whether they refuse a rise in place that nothing explains; `bank` GS_VIT_BANK.
   */
  constructor({ level, log = () => {}, rolls = Math.random, onGrant = null, kept = null, vitals = 'measure', foeSpells = 'page', heldSwings = 'page', rise = 'log', bank = 'on', spawnGrants = null, askLead = null }) {
    installRoomMods({ log });
    /** Who says the level of a party's leader (packLead.js), or null. */
    this.askLead = askLead;
    /** The level its packs grow by, 0 where they do not. */
    this.packLevel = 0;
    this.level = level;
    this.log = log;
    this.rolls = rolls;
    this.place = dungeonPlace(level.location);
    /** The dungeon as the client keys its foes stream; a building or a cell is its own room's key. */
    this.key = level.foesKey ?? `dungeon:${this.place.locationId}`;
    /** A room with no walls: its foes are led by the pages that asked for them (ledFoes.js). */
    this.led = level.field === true;
    /** @type {any[]} */
    this.foes = [];
    /** The arena's undercroft's hall (arenaUndercroft.js undercroftPopulation), or null in any other room. */
    this.hall = null;
    /** How far from a city the dungeon stands (systems/dungeon/farDungeon.js), 0 in any other room. */
    this.farGrade = 0;
    /** The level the roster was drawn at: the first seat's. */
    this.playerLevel = 1;
    /** The UTC day a player's own copy rolled its foes for (systems/dungeon/foeRoster.js), null before they stand. */
    this.rosterDay = null;
    /** The seed of every roll of its foes: the dungeon's own until they stand. */
    this.rosterSeed = this.place.locationId;
    this.ready = null;
    /** Whether the layout's foes stand. No encounter stands before them, so a full frame's count is the layout's. */
    this.laidOut = false;
    /** The dungeon's respawn time: a Cyrodiil hall's is a tiered ground's. */
    this.respawnMs = dungeonRespawnMsAt(level.location, { wild: hallTier(level) !== null });
    this.sweptAt = -Infinity;
    this.seq = 0;
    this.sentAt = -Infinity;
    this.fullAt = -Infinity;
    /** The layout's foes a blow changed since they were last told: each goes to the seats at once (struck). */
    this.hurt = new Set();
    /** A seat joined since the last full frame. */
    this.owed = true;
    this.lastMs = null;
    this.nowMs = 0;
    this.textures = new Map();
    /** Per seat: its blows landed and refused, and its frame bucket. */
    this.seats = new WeakMap();
    /** The rest encounters the room's seats asked for, which hunt beside the layout's foes and never respawn. */
    this.rest = new RestEncounters(this);
    /** The group its foes stand for (groupStand.js). */
    this.group = new RoomGroup(this);
    /** The seats' companions' blows on the room's foes, rolled here from each companion's species. */
    this.allies = new AllyBlows(this);
    /** The seats' casts, the foes' own casts and the rounds of what lingers on a foe. */
    this.spells = new RoomSpells(this);
    /** The seats' bodies the last step hunted: `{ seat, feet }`. */
    this.bodies = [];
    /** The shots in the air, the seats' and the foes'. Spells' missiles fly on its flights too. */
    this.shots = new RoomShots(this);
    /** The wounds the seats' hits left on its foes. */
    this.wounds = new SeatWounds();
    this.spells.flight = spellFlight(this.shots.flights);
    /** The room's loot: each body's and pile's terms, and every take. */
    this.loot = new RoomLoot({ foes: this, onGrant, log });
    this.kept = kept;
    /** Restored deaths wait for a tick to put them on its clock. */
    this.keptDead = false;
    /** Each seat's health, magicka and fatigue as the server counts them. */
    this.vitals = new RoomVitals(this, { mode: vitals, rise, bank });
    /** GS_HELD_SWINGS: who says when a led foe swings (ledFoes.js ledClock), and the clock's marks by seat. */
    this.heldSwings = heldSwings;
    /** GS_GRANTS: the gate on the marks a page's ask names, read by the relay's spawn grant (spawnGrant.js). */
    this.spawnGrants = createSpawnGate({ ...spawnGrants, log });
    this.ledStruck = new WeakMap();
    /** The blows the clock found, by seat: how many, and how many of each cause (ledClockWhy.js). */
    this.ledUnasked = new WeakMap();
    // what a seat's own casts, gifts and bottles lay on it is the server's to keep, whoever lands a foe's spell
    this.spells.keepsSeats();
    // GS_FOE_SPELLS=server: a foe's spell lands on the server's own target for the seat (seatMagic.js)
    if (foeSpells === 'server') this.spells.landsOnSeats();
    /** The wall clock the realm's game minute is read on (seatSenses.js). */
    this.wallMs = Date.now;
  }

  /** Stands the layout's foes at a player's level, once; later calls get the same promise. A room built again
   *  stands at the level it stood at and by its day's roll, so its roster and its bodies are the ones it kept. */
  stand(playerLevel, seat = null) {
    if (!this.ready) {
      // The room's layout is scaled for the seat it first stands for, as a page's build scales it for its player.
      this.scaleFor = seat ? seatScaleOf(seat) : null;
      this.rosterDay = this.kept ? (this.kept.day ?? null) : dungeonDayOf(this.wallMs());
    }
    this.group.join(seat);
    this.ready ??= this._stand(Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(this.kept?.level ?? playerLevel) || 1)), seat);
    return this.ready;
  }

  async _stand(playerLevel, seat = null) {
    this.playerLevel = playerLevel;
    const { dungeon, location } = this.level;
    this.packLevel = await roomPackLevel({ location, kept: this.kept, account: seat?.account, level: playerLevel, askLead: this.askLead });
    if (dungeon.blocks.length) this.rosterSeed = foeRosterSeed(location, { owner: instanceOf(this.level.roomKey)?.owner, day: this.rosterDay });
    // an abyss's foes are drawn by the water its blocks were laid out with, before its flood
    const blocks = dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.laidWaterLevel ?? b.layout.waterLevel, originX: b.originX, originZ: b.originZ }));
    // A building has no blocks and lays out none: every foe in it is one a page asked for. A Cyrodiil hall's low tiers
    // are its tier's high ones, before an Elite dungeon's copies are stood, as its page swaps them.
    const collected = blocks.length ? collectDungeonEnemies(blocks, { ...this.place, locationId: this.rosterSeed, dungeonType: location.mapTableData.dungeonType, playerLevel, alternate: false }) : [];
    const laid = hallLayoutFoes(collected, this.level, this.rosterSeed);
    // the arena's undercroft stands its hall's chained beasts and, past the hall's reach, the layout's own foes
    this.hall = isArenaUndercroft(location) ? undercroftPopulation(dungeon.blocks) : null;
    const stood = this.hall ? undercroftFoes(this.hall, laid) : laid;
    // an Elite dungeon's copies at every marker, as its page stands them, before the marks are picked over them
    standElite(stood, location, this.level.collider);
    // each group of one kind mixed over its kin, and far from a city some turned into stronger creatures and more stood
    // as champions and elites, as on its page; a building's list is empty and names no dungeon
    this.farGrade = dungeonFarGrade(location);
    const far = farTermsOf(this.farGrade, playerLevel);
    const own = stood.length ? standLayoutFoes(stood, { level: playerLevel, allows: hallAllows(this.level), terms: far, dungeonType: location.mapTableData?.dungeonType, seed: this.rosterSeed }) : stood;
    this.spells.book = (await magicFiles({ arena2: this.level.arena2 ?? null, log: this.log }))?.spellsByIndex ?? null;
    // The marks are picked before the build, so each foe wears its own as it stands.
    this.loot.mark(own, far);
    const list = standRoomPacks(own, { seed: this.rosterSeed, level: playerLevel, packLevel: this.packLevel, collider: this.level.collider, loot: this.loot, allows: hallAllows(this.level) });
    // an Ocean Hole's abyss destroys its flame foes and gives the deep some of the rest, after the marks as its page does
    if (this.level.abyss) drownFoes(list, this.level.abyss.pit);
    const built = [];
    for (const e of list) {
      try {
        const foe = await this._build(e, playerLevel, this.loot.wornBy(e));
        if (foe) built.push(Object.assign(foe, { src: e }));
      } catch (err) {
        // The client skips a foe it cannot build, so the server does too and the indices stay the same.
        this.log(`foes: ${this.key} skipped a ${e.mobileType}: ${err?.message ?? err}`);
      }
    }
    built.forEach((f, i) => (f.i = i));
    // a destroyed foe is dead from the first, with no body, no killer and no hour to rise at, so no keep stamps it
    for (const f of built) if (f.src.abyssGone) Object.assign(f, { dead: true, killedMs: -Infinity, killedBy: null }).entity.health = 0;
    if (this.kept) restoreDead(built, this.kept);
    this.foes = built;
    // a member who came in while they were built raised the group
    this.group.wearAll();
    // the balance log's line of what the room stood, and for whom
    noteRoomStood(this, seat, built, this.scaleFor);
    await this.loot.laidOut();
    if (this.kept) this.loot.restore(this.kept.boxes);
    this.keptDead = !!this.kept;
    this.kept = null;
    this.laidOut = true;
    this.owed = true;
  }

  /** The texture header a foe's capsule is measured from; the game files are read once an archive. */
  _texture(archive) {
    if (!this.textures.has(archive)) {
      const name = texName(archive);
      const t = new TextureFile();
      this.textures.set(archive, t.load(this.level.bytes(name), name) ? t : null);
    }
    const t = this.textures.get(archive);
    if (!t) throw new Error(`no ${texName(archive)}`);
    return t;
  }

  /**
   * One layout record as the client's dungeon build stands it, or null for one it stands no foe for. `worn` is the
   * record with the room's marks (loot.js wornBy), which the foe wears by the client's own rule; null for none.
   */
  /** What scales a led foe, as its page's build scales it: the wilds' terms in a cell, the dungeon's and its
   *  asker's in a dungeon, and nothing on a town's ground or in a building. */
  _ledScaling(entity, basics, street) {
    if (street.wilds) return wildsScalingOf(entity, basics, street.wilds);
    return street.dungeon ? buildScaling(entity, basics, (this.buildTerms ??= roomChallenge(this.level?.location)), street.dungeon) : null;
  }

  async _build(e, playerLevel, worn = null, asTold = false) {
    // an ally its page asked for stands at the level its maker named, held to its asker's
    if (e.ally) playerLevel = allyLevelOf(e.allyLevel, playerLevel);
    const basics = ENEMY_BASICS[e.mobileType];
    const kind = basics ? enemyEntityType(e.mobileType) : null;
    if (!basics?.maleTexture || (kind !== 'monster' && kind !== 'class')) return null;
    const gender = MobileUnit.resolveGender(e.gender, basics, e.mobileType);
    const tex = await foeTexture(gender === 'female' ? basics.femaleTexture : basics.maleTexture, (archive) => this._texture(archive));
    const idleH = idleSpriteHeight(tex);
    const behaviour = basics.behaviour ?? 'General';
    const { collider, waterSurfaceYAt } = this.level;
    const flies = kind === 'monster' && behaviour === 'Flying';
    // `asTold`: a room with no walls lands nothing, so a led foe stands on the feet its page named.
    const pos = asTold ? [e.x, e.y, e.z] : flies ? flyerStandFeet(collider, [e.x, e.y, e.z], idleH) : floorLanding(collider, [e.x, e.y + 0.2, e.z]);
    const career = await loadEnemyCareer(e.mobileType, this.level.bytes);
    // a class foe stood as a revenant is built its rank's levels over its player's, as its page builds it
    const entity = makeEnemyEntity(e.mobileType, basics, career, builtLevel(e.mobileType, playerLevel, e.street?.revenant), this.rolls);
    // Its marks, before its kit, as the client's build puts them on: its health, its traits and its speed.
    if (worn) wearDungeonMarks(entity, worn);
    // A dungeon's foe takes the place's scaling, and a layout's foe its room's player's too, as its page's build
    // gives them (seatChallenge.js buildScaling). A record that names its level takes none, nor does a led foe here.
    if (!asTold && e.level == null) {
      const who = e.encounter || !this.scaleFor ? null : e.allied ? { ...this.scaleFor, hero: null } : this.scaleFor;
      applyProgressionScaling(entity, buildScaling(entity, basics, (this.buildTerms ??= roomChallenge(this.level?.location)), who));
    }
    // A foe of the street stood on its page's ask wears the marks that page named, by the street's own rule.
    if (e.street) wearStreetMarks(entity, { ...e.street, scaling: this._ledScaling(entity, basics, e.street) });
    // A Cyrodiil hall's tier over its marks and its scaling, on every foe but an ally, as its page's build has it.
    wearHallTier(entity, e, this.level);
    // Over them, what the dungeon itself makes of a foe. One led here is one its page stood loose.
    standInDungeon(entity, e, this.level.location, this.farGrade, playerLevel);
    this.group.wear(entity, e);
    if (answersSeatHero(e, asTold)) entity.answersHero = true;
    if (e.ally) wearAllyTeam(entity);
    // Its kit, as the client's build puts it on (spawnEnemyLoot): a class foe's weapon, armour and poison are its
    // blow and its guard. Its body's list is rolled apart (loot.js), and a piece past its kit reached it alive.
    entity.items = [];
    equipEnemy(entity, e.mobileType, playerLevel, this.rolls);
    const built = lootBuiltOf(entity);
    const speed = () => liveStat(entity, 'speed');
    let foe = null;
    const ai = new EnemyAI(collider, pos, (layoutFoeYawDeg(e) * Math.PI) / 180, {
      liveSpeed: speed,
      isHostile: e.reaction !== 'passive',
      seesThroughInvisibility: basics.seesThroughInvisibility ?? false,
      ...(kind === 'monster' ? { behaviour, mobileId: e.mobileType, waterSurfaceY: waterSurfaceYAt } : {}),
      height: enemyControllerHeight(idleH, behaviour),
      centreOffset: idleH / 2,
      spawnDistanceType: e.spawnDistanceType ?? 0,
      hasBowAttack: hasBowAttack(basics),
      vitals: () => entity,
      ...this.spells.motorDeps(entity, () => foe),
    });
    const attack = new EnemyAttack({ liveSpeed: speed, playerLevel: () => this.playerLevel, rolls: this.rolls });
    attack.rangedAttack = hasBowAttack(basics);
    // The sprite the client draws: its damage frame is the moment a melee blow lands, as on the client.
    const mobile = new MobileUnit(e.mobileType, basics, (rec) => tex.getFrameCount(rec), this.rolls, gender);
    // a chained beast of the arena's undercroft hunts nobody and never falls (arenaUndercroft.js chainTag)
    foe = { i: -1, t: e.mobileType, gender, entity, ai, attack, mobile, dead: false, chained: e.arenaChained != null, a: 0, swings: 0, target: null, scope: null, by: null, byMs: -Infinity, killedBy: null, killedMs: -Infinity, sent: null, maxSent: false, trail: new Float64Array(TRAIL_TICKS * 3), trailN: 0, banks: new WeakMap(), _lootBuilt: built };
    this.spells.arm(foe);
    return foe;
  }

  /** Once each RESPAWN_SWEEP_S, the dead foes past the dungeon's respawn time stand again, by the client host's own sweep. */
  _respawn(nowMs) {
    if (nowMs - this.sweptAt < RESPAWN_SWEEP_S * 1000) return;
    this.sweptAt = nowMs;
    this.loot.sweep();
    const due = (foe) => !foe.rising && dungeonRespawnDue(foe.killedMs, nowMs, this.respawnMs);
    sweepRespawns(this.foes, this.foes.length, due, (i) => this._rise(i));
  }

  /**
   * The dead foe at `i` built again from its layout record by the roster's own build: a new entity at full health on
   * its marker, with its layout's hostility, the room's level, its own gender and its marks. The new foe has no killer,
   * no trail and no record sent, so the next frame says the index is alive. A build that fails leaves the body for the
   * next sweep.
   */
  _rise(i) {
    const dead = this.foes[i];
    dead.rising = true;
    const fail = (why) => {
      dead.rising = false;
      this.log(`foes: ${this.key} did not stand the ${dead.t} at ${i} again: ${why}`);
    };
    this._build({ ...dead.src, gender: dead.gender }, this.playerLevel, this.loot.wornBy(dead.src)).then(
      (foe) => {
        if (this.foes[i] !== dead) return;
        if (!foe) return fail('no foe for its record');
        foe.i = i;
        foe.src = dead.src;
        this.foes[i] = foe;
        this.loot.rose(`corpse:${i}`);
      },
      (err) => fail(err?.message ?? err),
    );
    return true;
  }

  /** The seat a foe hunts: the one that struck it last while that is fresh, else the nearest, held unless another is much nearer. */
  _targetOf(f, bodies, nowMs) {
    if (f.by && nowMs - f.byMs < STRUCK_BY_MS) {
      const struck = bodies.find((b) => b.seat === f.by);
      if (struck) return struck;
    }
    let best = null;
    let bestD = Infinity;
    let held = null;
    let heldD = Infinity;
    for (const b of bodies) {
      const d = Math.hypot(b.feet[0] - f.ai.feet[0], b.feet[1] - f.ai.feet[1], b.feet[2] - f.ai.feet[2]);
      if (d < bestD) {
        best = b;
        bestD = d;
      }
      if (b.seat === f.target) {
        held = b;
        heldD = d;
      }
    }
    return held && heldD - bestD < TARGET_SWITCH_M ? held : best;
  }

  /** One tick: every live foe hunts the seat it chose, on the motor's own fixed step. A room with no body in it holds still. */
  step(nowMs, players) {
    const dt = this.lastMs == null ? SIM_TICK_MS / 1000 : foeFrameDt(Math.max(0, nowMs - this.lastMs) / 1000);
    this.lastMs = this.nowMs = nowMs;
    if (this.keptDead) {
      settleKeptDead(this, nowMs);
      this.keptDead = false;
    }
    if (this.vitals.pending.size) this.vitals.step(nowMs);
    if (this.vitals.waiting?.size) this.vitals.stepWaits(nowMs);
    if (this.spells.waits?.size) this.spells.waits.step(nowMs);
    const bodies = [];
    // A seat out of the fight (dead on the server's count) is no body: no foe hunts it.
    for (const seat of players.values()) if (seat.shadow?.anchored && seat.shadow.motor && !this.vitals.out(seat)) bodies.push({ seat, feet: seat.shadow.motor.pos, height: seat.shadow.motor.height });
    // The bodies are kept in a room with no foe as well: a gift to a mate is credited by where each seat stands.
    this.bodies = bodies;
    stepSeatGems(this, nowMs);
    // what lingers on a seat runs its rounds where no foe stands too: a hold it brought out of a dungeon ends on time
    if (!this.foes.length && !this.rest.size) this.spells.magic?.step(nowMs);
    if (!this.foes.length && !this.rest.size) return;
    this._respawn(nowMs);
    const minute = realmMinute(this.wallMs());
    // the held allies a foe whose brain runs here hunts as well as the seats (allyHunt.js)
    const allies = this.rest.size ? heldAllies(this) : [];
    for (const f of this.rest.size ? [...this.foes, ...this.rest.values()] : this.foes) {
      if (f.dead) continue;
      // A wrath come due turns on the traits' clock, struck or not, as on the client that steps its own foes.
      if (f.entity.bossWrathFrom != null) bossTraitsTick(f.entity, bossClockS());
      const j = (f.trailN++ % TRAIL_TICKS) * 3;
      f.trail[j] = f.ai.feet[0];
      f.trail[j + 1] = f.ai.feet[1];
      f.trail[j + 2] = f.ai.feet[2];
      // A led foe has no brain here: its page moves it and says when its blow is due, under the clock's eye.
      if (f.led) {
        ledClock(this, f, nowMs, this.heldSwings);
        continue;
      }
      if (huntsAlly(this, f, bodies, allies, dt, nowMs)) continue;
      const body = bodies.length && !f.chained ? this._targetOf(f, bodies, nowMs) : null;
      f.target = body?.seat ?? null;
      if (f.scope !== f.target) this._unscope(f);
      if (!body) {
        f.ai.moving = false;
        continue;
      }
      // Each seat rations its own tokens, as each player's board does on a client host: the foe's brain runs on the
      // board of the seat it hunts, so the foes on one seat never hold back the foes on another.
      f.scope = body.seat;
      const feet = [body.feet[0], body.feet[1], body.feet[2]];
      // A paralysed foe's brain holds it still, and it neither swings, casts nor moves its sprite, as on the client.
      const held = entityIsParalyzed(f.entity);
      // The brain's player is the seat it hunts, so it winds up at that seat and reads its back. A wind-up it begins
      // is held for that seat's lag (windups.js).
      noteSeat(body, nowMs, f);
      // Its eye aims at the seat's own capsule, crouched or standing, as a page's foe aims at its player's.
      f.ai.seatHeight = body.height;
      // it hunts with the seat's senses: its Stealth, its pace, and what hides it as the server knows it
      const senses = senseBag(this, f, body, minute, nowMs);
      withBlowRoom(this, () =>
        withTacticsScope(f.scope, () => {
          f.ai.update(dt, feet, senses, held);
          holdWindup(f, body.seat);
          if (held) return;
          f.attack.update(dt, f.ai, feet);
          if (f.caster && f.ai.isHostile) this.spells.decide(f, body, dt);
        }),
      );
      senseSeat(this, f, body, minute, nowMs);
      if (f.ai._perfectAt != null) {
        f.ai._perfectAt = null;
        gemsDodged(this, body.seat, f, nowMs);
      }
      if (held) continue;
      const swung = f.attack.swingSeq !== f.swings;
      if (swung) {
        f.swings = f.attack.swingSeq;
        f.a = bumpAtkCount(f.a, f.attack.firedRanged);
      }
      this._animate(f, dt, swung, body, nowMs);
    }
    noteSeat(null);
    // The held effects' rounds run though the shots' step throws: the room's guard still hears of the throw.
    try {
      this.shots.step(dt, bodies);
    } finally {
      this.spells.step(nowMs, dt);
      this.wounds.step(this, nowMs);
    }
  }

  /**
   * The foe hands back its token and place on the board of the seat it hunted: it turned to another, lost it, or died.
   * Each step keeps a holder's token fresh, so one left on the old seat's board would never go stale.
   */
  _unscope(f) {
    if (f.scope) withBlowRoom(this, () => withTacticsScope(f.scope, () => releaseTactics(f.ai)));
    f.scope = null;
  }

  /**
   * The foe's sprite, stepped with the inputs the client's dungeon gives it, so its damage frame comes as the client's
   * does. At that frame the blow lands on the seat the foe hunts; at a shaft's frame the foe looses at it. The melee
   * frame goes first and the shaft's waits for a later step, as the client's EnemyAttack order has it.
   */
  _animate(f, dt, swung, body, nowMs) {
    const ranged = !!f.attack.firedRanged;
    const intent = { moving: f.ai.moving, striking: swung && !ranged, rangedStriking: swung && ranged, hurting: !!(f.ai.hurtKnock || f.ai.staggered), hold: f.ai._blowHold ?? false };
    f.mobile.update(dt, intent, f.ai.yaw, f.ai.feet, body.feet);
    if (f.mobile.doMeleeDamage) {
      f.mobile.doMeleeDamage = false;
      this.blow(f, body.seat, nowMs);
    } else if (f.mobile.shootArrow) {
      f.mobile.shootArrow = false;
      this.shots.foeLoose(f, body, nowMs);
    }
  }

  /**
   * A foe's melee blow at a seat, judged as the client judges a blow at its player: the client's reach rule on the body
   * the server believes, then the roll from the seat's sheet, weighed by the players fighting the foe and by a
   * telegraphed blow's shape. The struck seat alone is told, by a `harm` frame (dmg 0 a miss). Answers that frame.
   * The foe's own scale is held out of the roll: the struck client applies it (seatRolls.js rollAtSeat). A blow that
   * hurt comes off the seat's count, and its frame carries the count's word (`w`).
   */
  blow(f, seat, nowMs = this.nowMs) {
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m || f.dead) return null;
    const harm = { t: 'harm', i: f.i, dmg: 0 };
    if (f.enc) harm.xs = 1;
    if (!(f.led ? ledReaches(f, m.pos) : foeMeleeReaches(f.ai, m.pos))) harm.far = 1;
    else {
      tallyDodge(seat, nowMs);
      const hits = [];
      seat.sheet ??= stockSheet();
      const weapon = chooseEnemyWeapon(f.entity.weapon, ENEMY_BASICS[f.t]);
      armHeldReflect(this, f, seat, nowMs);
      const { dmg: rolled, resolution } = rollAtSeatHeard(f.entity, seat, () =>
        this.blowRoll(f, seat.sheet, weapon, {
          onMonsterHit: (_attacker, _target, hit) => hits.push(hit),
          onInflictPoison: (_attacker, _target, poison) => (harm.pt = poison),
          onStruckPart: (part) => part >= 0 && (harm.bp = part),
        }),
      );
      noteChallenge(seat, f, nowMs, this);
      harm.dmg = blowScaled(f.ai, partyFoeHits(Math.max(0, rolled), fightersWeighed(f, nowMs), seat));
      Object.assign(harm, dodgingWords(resolution, harm.dmg), armourWords(resolution, harm.dmg), blockWords(seat, resolution));
      if (hits.length) harm.mh = hits;
      const missed = !(harm.dmg > 0);
      harm.dmg = gemGuarded(this, seat, f, harm.dmg, 'melee', nowMs);
      this.vitals.harm(seat, f, harm.dmg, nowMs, harm);
      gemsAnswered(this, seat, f, harm, resolution, 'melee', missed, nowMs);
      seatThorns(this, seat, f, harm, nowMs, resolution);
    }
    seat.send?.(harm);
    return harm;
  }

  /** A foe's melee blow rolled on the sheet it strikes, a seat's or another foe's (heldBlows.js): the one roll of
   *  every blow a foe swings. `hooks` are the roll's riders. Answers the roll. */
  blowRoll(f, sheet, weapon, hooks) {
    return calculateAttackDamage(f.entity, sheet, { ...hooks, weapon, rolls: this.rolls });
  }

  _seat(seat, nowMs) {
    let s = this.seats.get(seat);
    if (!s) {
      s = { landed: 0, refused: 0, why: new Map(), unheld: 0, fallen: 0, toldAt: new Map(), asksRefused: 0, askToldAt: -Infinity, bank: { n: HIT_HZ_MAX, at: nowMs } };
      this.seats.set(seat, s);
    }
    return s;
  }

  /**
   * Whether a swing from where the server believes the striker stands reaches the foe anywhere along its trail,
   * with no wall between. The striker sees the foe by its chest or its middle, from its own chest or its eyes
   * (sight.js): the page swings at a foe whose middle its eye sees, so a table between the two refuses nothing.
   */
  reaches(seat, f) {
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m) return false;
    const half = (f.ai.height ?? FOE_HEIGHT_M) / 2;
    const reach = WEAPON_REACH + giantReach(seat.sheet);
    const n = Math.min(f.trailN, TRAIL_TICKS);
    for (let k = -1; k < n; k++) {
      const p = k < 0 ? f.ai.feet : f.trail.subarray(k * 3, k * 3 + 3);
      if (!swingNear(m.pos, p, half, reach + MELEE_SLACK_M, MELEE_UP_M)) continue;
      const marks = [[p[0], p[1] + CHEST_M, p[2]], [p[0], p[1] + half, p[2]]];
      if (bodySees((a, b) => this.sees(a, b), m.pos, marks)) return true;
    }
    return false;
  }

  /** Whether no wall stands between two bodies' chests, the bodies' feet at `a` and `b`. */
  _clear(a, b) {
    return this.sees([a[0], a[1] + CHEST_M, a[2]], [b[0], b[1] + CHEST_M, b[2]]);
  }

  /** Whether no wall stands on the straight line from `p` to `q`. */
  sees(p, q) {
    const d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    const len = Math.hypot(d[0], d[1], d[2]);
    if (len < 1e-6) return true;
    return !(this.level.collider.raycast(p, [d[0] / len, d[1] / len, d[2] / len], len) < len);
  }

  /**
   * A blow a seat claims on foe `hit.i`: a melee blow that reaches, no quicker than a swing (a pair's flurry quicker,
   * seatHands.js), rolled from the seat's sheet and the piece the swing names where the record holds it, else the right
   * hand's (seatHand.js), its Cast When Strikes spells cast on a hit (itemSpells.js). Any other kind is refused: the
   * server flies a `shot` and lands a `cast` itself. Answers the damage that landed (the damage rolled where the roll
   * felled the foe: blowOnFelledFoe), or null, told at once in a `blow` frame (`no`, `pz`, `q`, `cr`, `bs`, `ss`).
   * @param {any} seat @param {{ i: number, kind: string, dmg: number, q?: number }} hit
   */
  hit(seat, hit, nowMs = this.nowMs) {
    const told = { pz: null, noted: null, strikeDamages: [] };
    const landed = this._hit(seat, hit, nowMs, told);
    if (told.pz != null) this._dose(hit.xs ? this.rest.get(hit.i) : this.foes[hit.i], seat, told.pz);
    const refused = landed == null ? { no: 1 } : {};
    seat.send?.({ t: 'blow', i: hit.i, ...(hit.xs ? { xs: 1 } : {}), d: landed ?? 0, ...refused, ...(told.pz != null ? { pz: 1 } : {}), ...(hit.q != null ? { q: hit.q } : {}), ...rollWords(told.noted, landed ?? 0), ...strikeWords(told.strikeDamages) });
    return landed;
  }

  /** A blade's dose the seat's blow spent, on the foe it struck: the foe's own saving throw, and its rounds from now. */
  _dose(f, seat, poison) {
    if (!f || f.dead) return;
    if (inflictPoison(f.entity, poison, false, { rolls: this.rolls, currentMinute: this.spells.minute })) this.spells._hold(f, seat);
  }

  /** The blow itself (hit, above): the damage that landed, or null for one refused. `told.pz` takes the dose it spent,
   *  `told.noted` what the roll said of the blow (seatRolls.js rollNotedAsSeat), and `told.strikeDamages` what each
   *  of the weapon's strike spells took (itemSpells.js strikeCtx). */
  _hit(seat, hit, nowMs, told) {
    const s = this._seat(seat, nowMs);
    const f = hit.xs ? this.rest.get(hit.i) : this.foes[hit.i];
    if (!f || f.dead) return this._struckNothing(seat, s, hit.i, f, nowMs);
    // an ally is its asker's: no other seat's blow reaches it
    if (heldAlly(f) && f.asker !== (seat.account ?? seat)) return this._refuse(seat, s, BLOW_REFUSALS.othersAlly, nowMs);
    if (f.led && hit.kind !== 'melee') return ledDeclared(this, f, seat, s, hit, nowMs);
    if (hit.kind !== 'melee') return this._refuse(seat, s, BLOW_REFUSALS.notMelee, nowMs);
    if (!take(s.bank, nowMs, HIT_HZ_MAX, HIT_HZ_MAX)) return this._refuse(seat, s, BLOW_REFUSALS.blowRate, nowMs);
    // a seat the server holds paralysed swings at nothing
    if (this.spells.magic?.paralysed(seat)) return this._refuse(seat, s, BLOW_REFUSALS.paralysed, nowMs);
    let dmg = hit.dmg;
    let weapon = null;
    let felledByRoll = false;
    if (hit.kind === 'melee') {
      // the swing's own terms, judged against the record: its way, its hand, its technique and that one's reach, read
      // from the piece the swing names where the pack holds it, as a blade drawn since the read carries its own line
      const swing = seatSwing(this, seat, f, hit, handWeapon(seat, hit.hand, weaponOf(seat.sheet)), nowMs);
      if (!swing.far && !this.reaches(seat, f)) return this._unreached(seat, s, f, nowMs);
      let bank = f.banks.get(seat);
      if (!bank) f.banks.set(seat, (bank = { n: SWING_BANK, at: nowMs }));
      if (!take(bank, nowMs, 1 / swingFloorOf(seat.sheet), SWING_BANK)) return this._refuse(seat, s, BLOW_REFUSALS.swingPace, nowMs);
      seat.sheet ??= stockSheet();
      weapon = weaponOf(seat.sheet);
      // the piece the swing named, where the record's pack holds it (seatHand.js)
      weapon = handWeapon(seat, hit.hand, weapon);
      // a class that forbids Hand-to-Hand throws no punch (equip.js fistsForbidden): its page swings none
      if (!weapon && fistsForbidden(seat.sheet.career)) return this._refuse(seat, s, BLOW_REFUSALS.forbiddenFists, nowMs);
      watchSwing(this, seat, f, { weapon, technique: swing.technique }, nowMs);
      const enchantCtx = strikeCtx(this.spells, seat, f, told.strikeDamages);
      const onInflictPoison = (_attacker, _target, poison) => (told.pz = poison);
      const roll = () => calculateAttackDamage(seat.sheet, f.entity, { ...swing.opts, weapon, rolls: this.rolls, enchantCtx, onInflictPoison });
      told.noted = inCrowd(this, seat, () => rollNotedAsSeat(seat.sheet, f.entity, roll, seatAtSea(this, seat)));
      dmg = told.noted.dmg;
      seatFollowUps(this, seat, f.entity, dmg, weapon, nowMs, { behind: swing.opts.backstabSkill > 0, landing: { times: swing.times } });
      dmg = swing.weigh(dmg);
      // the weapon's strike spell or a power's follow-up may have taken the foe's last health inside the roll
      felledByRoll = f.dead;
    }
    s.landed++;
    this.vitals.spent(seat, 'f', SWING_FATIGUE_COST, nowMs);
    // The page's order: the back is read before the roll, the roll notes the foe, and the swing is counted after it.
    tallyBackstab(seat, seatBehind(seat, f), f, nowMs);
    noteChallenge(seat, f, nowMs, this);
    tallySwing(seat, weapon, nowMs);
    // the seat's own blade reached a led foe: the two stand in reach of each other (ledFoes.js ledClock)
    if (f.led) f.ledMeleeMs = nowMs;
    // a blow that lands ends the seat's normal concealments, as its page's own blow ends them
    if (dmg > 0) unveil(this, seat, nowMs);
    const how = { kind: 'melee', weapon };
    const landed = this._land(f, seat, Math.max(0, dmg), nowMs, how);
    return felledByRoll ? this.blowOnFelledFoe(seat, f, dmg, nowMs, how) : landed;
  }

  /**
   * A seat's blow refused for `reason`: counted by its reason for the leave line, and logged with `detail`, the first
   * at once and then once a BLOW_TOLD_MS. Answers null, a refused blow's answer.
   * @param {any} seat @param {any} tally the seat's counts (_seat) @param {string} reason one of BLOW_REFUSALS
   * @param {number} nowMs @param {string} [detail] what the log adds after the reason
   */
  _refuse(seat, tally, reason, nowMs, detail = '') {
    const count = countRefusal(tally, reason);
    this._tellBlows(seat, tally, reason, nowMs, `refused a blow for ${reason}${detail} (${count} so far)`);
    return null;
  }

  /**
   * A swing refused because it reached no place of the foe's trail: before the seat's body is placed, or with how far
   * its body stood from the foe's feet, which tells a foe the server holds far off from one a step away. Answers null.
   * @param {any} seat @param {any} tally the seat's counts (_seat) @param {any} foe @param {number} nowMs
   */
  _unreached(seat, tally, foe, nowMs) {
    const body = seat.shadow?.anchored ? seat.shadow.motor?.pos : null;
    if (!body) return this._refuse(seat, tally, BLOW_REFUSALS.noBody, nowMs);
    const feet = foe.ai.feet;
    const apartM = Math.hypot(body[0] - feet[0], body[1] - feet[1], body[2] - feet[2]);
    return this._refuse(seat, tally, BLOW_REFUSALS.outOfReach, nowMs, `, the foe ${apartM.toFixed(1)} m from its body`);
  }

  /**
   * A blow on a number the server holds no standing foe by: none, or one that fell, which its page still shows
   * standing. Neither is a refusal, but each is counted for the leave line and logged, a fallen foe with how long ago
   * it fell. Answers null, as a refused blow.
   * @param {any} seat @param {any} tally the seat's counts (_seat) @param {number} foeNumber the number the blow named
   * @param {any} foe the fallen foe, or nothing @param {number} nowMs
   */
  _struckNothing(seat, tally, foeNumber, foe, nowMs) {
    if (!foe) {
      tally.unheld++;
      this._tellBlows(seat, tally, 'unheld', nowMs, `struck foe ${foeNumber}, which the server does not hold (${tally.unheld} so far)`);
      return null;
    }
    tally.fallen++;
    const sinceS = Number.isFinite(foe.killedMs) ? `${((nowMs - foe.killedMs) / 1000).toFixed(1)} s ago` : 'before';
    this._tellBlows(seat, tally, 'fallen', nowMs, `struck foe ${foeNumber}, which fell on the server ${sinceS} (${tally.fallen} so far)`);
    return null;
  }

  /** Logs `words` of the seat's blows of `kind` where none of that kind was logged in the last BLOW_TOLD_MS. */
  _tellBlows(seat, tally, kind, nowMs, words) {
    if (nowMs - (tally.toldAt.get(kind) ?? -Infinity) < BLOW_TOLD_MS) return;
    tally.toldAt.set(kind, nowMs);
    this.log(`blows: ${seat.name ?? '?'} in ${this.key} ${words}`);
  }

  /**
   * A seat's blow or shot whose own roll felled its foe: the weapon's strike spell or a power's follow-up took the last
   * health first. The blow still connected, as DFU plays a hit whatever its Strikes payload did
   * (FormulaHelper.CalculateAttackDamage), so its on-hit powers run, its page is told the damage it rolled and the
   * balance log counts it (noteFelledBlow). Answers that damage, 0 for a miss. @param {any} seat
   * @param {any} foe the felled foe @param {number} rolledDamage @param {number} nowMs
   * @param {{ kind: string, weapon?: any }} how as `_land` had it @param {any} [source] as `_land` had it
   */
  blowOnFelledFoe(seat, foe, rolledDamage, nowMs, how, source = null) {
    noteFelledBlow(foe, seat, { dmg: Math.max(0, rolledDamage), how, source, ally: heldAlly(foe) }, nowMs);
    if (!(rolledDamage > 0)) return 0;
    this.vitals.weaponLanded(seat, nowMs, foe, rolledDamage, how);
    return rolledDamage;
  }

  /**
   * A landed blow: the foe turns on the striker and, if it stood passive, the room wakes with it. A blow with no seat
   * (another foe's spell, or a round no player cast) turns nobody and credits nobody. `how` names the blow for a foe's
   * boss traits: `{ kind, weapon, element, whole }`, and `quiet` for a hit of a fast series, which gives its striker
   * nothing. What a seat's blow took, and a kill, may heal it (seatVitals.js).
   * `source` names for the balance log what `how` does not (balanceLog.js sourceOf), and changes nothing of the blow.
   * Answers the damage that reached the foe's health.
   */
  _land(f, seat, dmg, nowMs, how = PLAIN_BLOW, source = null) {
    // one that left while a blow was on its way: it stands in another room now, or nowhere, and falls there if at all
    if (!this.rest.holds(f)) return 0;
    // a hard foe takes no instant death (a Disintegrate, a stat drained to zero): no blow at all, as its page's door
    if (refusesInstantDeath(f.entity, how)) return 0;
    const standing = !f.dead;
    const landing = { struck: dmg, taken: dmg, spared: false, paid: null };
    const reached = this._landBlow(f, seat, dmg, nowMs, how, landing, source);
    if (standing) noteFoeStruck(this, f, seat, { dmg, how, source, ...landing, reached, killed: f.dead === true, ally: heldAlly(f) }, nowMs);
    return reached;
  }

  /** The landing itself (`_land`, above). `landing` takes what a boss's traits and a staff boss's share left of the blow,
   *  whether a revenant took none of it, and what a kill told its killer's home (`paid`), for the balance log. `source`
   *  is `_land`'s, kept on the foe with the blow for the clock's log. */
  _landBlow(f, seat, dmg, nowMs, how, landing, source = null) {
    // a chained beast wakes nobody and turns on nobody: its page's bout gate answers such a blow
    if (seat && !f.chained) {
      if (!f.ai.isHostile) makeEnemiesHostile(this.foes);
      f.ai.makeEnemyHostileToAttacker(PLAYER_TARGET, seat.shadow?.motor?.pos ?? null);
      f.by = seat;
      f.byMs = nowMs;
      // the blow itself, so the clock can name what last held a held foe's fight (ledClockWhy.js)
      f.byHow = how;
      f.bySource = source;
    }
    if (!(dmg > 0) || f.dead) return 0;
    // a revenant that is down takes no blow: what comes next is its page's to say
    if (revenantDown(f)) {
      landing.spared = true;
      return 0;
    }
    if (seat) noteFighter(f, seat.account ?? seat, nowMs);
    const struck = f.entity.bossTraits ? this._traits(f, seat, dmg, how) : dmg;
    // a staff event's mini boss takes a tenth of a spell and a share of any hit, as its page's own door takes them
    const d = isStaffBoss(f.entity) ? staffBossTaken(struck, f.entity.maxHealth, foeFightersUpTo(f, nowMs, STAFF_BOSS_FIGHTERS_MAX), how.kind === 'spell') : struck;
    landing.struck = struck;
    landing.taken = d;
    // a roaring revenant's blow is rolled and told, as its page plays it, and takes no health
    if (revenantRoars(f, nowMs)) {
      landing.spared = true;
      return d;
    }
    // a chained beast is held at 1 by the yield floor, as its page holds a bout's fighter: no death, no body
    const before = f.entity.health;
    const left = before - d;
    f.entity.health = left > 0 || !f.chained ? Math.max(0, left) : 1;
    noteHealthLost(f, seat, source, before - f.entity.health);
    if (seat && !f.enc) this.hurt.add(f);
    if (seat) this.vitals.landed(seat, d, nowMs);
    // a blow on a watchman is a crime the home keeps, and his death a murder (seatCrimes.js)
    if (seat && d > 0) watchStruck(seat, f, f.entity.health <= 0 && !f.rev);
    // a weapon's blow, a bow's too: what the record's powers give back on one (seatVitals.js weaponLanded)
    if (seat && how.kind !== 'spell' && !how.quiet) this.vitals.weaponLanded(seat, nowMs, f, dmg, how);
    if (f.entity.health > 0) return d;
    // a revenant does not die here: it is down, with no body, until its page says what it did (ledRevenant.js)
    if (f.rev) {
      revenantFalls(f, seat, how);
      return d;
    }
    f.dead = true;
    f.ai.moving = false;
    this._unscope(f);
    f.killedBy = seat;
    f.killedMs = nowMs;
    // a Greater Giant felled is down for its wait, and no page stands it here again before then
    if (f.entity.wildGiant === true) greaterGiantFell(f.entity.zoneGiant, this.wallMs());
    this.spells.fell(f);
    judgeUnprovedKill(this, f);
    // what the kill pays, or a body that may yet get up and pays when a spell burns it (killPay.js)
    landing.paid = foeFell(this, f, seat, nowMs);
    // a quest's foe that fell is said, with whose blow it was: its kill is a step its quest's gold waits for
    if (f.quest) this.log(`quest foe: a ${f.t} fell in ${this.key} to ${seat?.name ?? 'nobody'}${seat && !seat.events ? ', whose home hears no kill' : ''}`);
    this.loot.fell(f, nowMs);
    return d;
  }

  /**
   * A blow on a foe with boss traits, both halves of the client's doors on the server's entity. A seat's blow is
   * resisted as its striker's machine resists it; its thorns are that client's own, at the verdict. Then the foe's curb
   * and ward take their part, and a seat's blow starts the wrath's clock.
   */
  _traits(f, seat, dmg, { kind = 'melee', weapon = null, element = null, whole = false }) {
    const struck = seat ? bossStrikeAt(f.entity, dmg, kind, weapon, element, whole, null) : dmg;
    return bossTakeAt(f.entity, struck, whole, bossClockS(), null, () => '', { blow: !!seat || kind !== 'melee', mine: !!seat });
  }

  /** A Stealth check a foe the seat's page runs made at it, counted in the realm's minute (seatSenses.js). */
  sneak(seat, nowMs = this.nowMs) {
    return sneakSeat(seat, realmMinute(this.wallMs()), nowMs);
  }

  /** A seat's ask for its rest's encounter (restEncounters.js): `{ refused }` with the reason, or `{ stood }`. */
  ask(seat, ask, nowMs = this.nowMs) {
    const answer = this._asked(seat, this.rest.ask(seat, ask, nowMs), nowMs, 'rest', 'an encounter');
    answer.stood?.then(
      (f) => this.log(`rest: ${seat.name ?? '?'} in ${this.key} asked for an encounter: ${f ? `a ${f.t} stands as ${f.i}` : 'no spot or no foe'}`),
      (err) => this.log(`rest: ${this.key} did not stand an encounter: ${err?.message ?? err}`),
    );
    return answer;
  }

  /** A seat's report of where its led foes stand, and its word that one's blow at it came due (ledFoes.js). */
  ledMoved(seat, list, nowMs = this.nowMs) {
    return ledMoved(this, seat, list, nowMs);
  }

  swing(seat, swing, nowMs = this.nowMs) {
    // a swing that names a held foe is one foe's blow at another, and never a blow at its seat
    if (swing.at != null) return heldSwingAt(this, seat, swing, nowMs);
    // and one that names a foe of the server's own is a held ally's blow at it
    if (swing.fo != null) return heldSwingAt(this, seat, swing, nowMs);
    return ledSwing(this, seat, swing, nowMs);
  }

  /** A seat's word of its own held foe's spell on held foes, or turned back off it (heldCasts.js). A word refused is counted on the seat. */
  foeCast(seat, cast, nowMs = this.nowMs) {
    const landed = heldCastAt(this, seat, cast, nowMs);
    if (landed == null) this._refuse(seat, this._seat(seat, nowMs), BLOW_REFUSALS.foeSpell, nowMs);
    return landed;
  }

  /** A seat's word that its mount charged a held foe (seatCharge.js). A charge refused is counted on the seat. */
  charge(seat, charge, nowMs = this.nowMs) {
    const landed = chargeAt(this, seat, charge, nowMs);
    if (landed == null) this._refuse(seat, this._seat(seat, nowMs), BLOW_REFUSALS.charge, nowMs);
    return landed;
  }

  /** A seat's word of what its held revenant did at no health (ledRevenant.js). A word refused is counted on the seat. */
  fate(seat, fate, nowMs = this.nowMs) {
    const taken = revenantFate(this.rest.get(fate.i), seat, fate, nowMs);
    if (!taken) this._refuse(seat, this._seat(seat, nowMs), BLOW_REFUSALS.revenantFate, nowMs);
    return taken;
  }

  /** A seat's word that its held foe took a revenant's name as it stood (ledRevenant.js). A word refused is counted on the seat. */
  named(seat, named, nowMs = this.nowMs) {
    const taken = revenantNamed(this.rest.get(named.i), seat, named.revenant, this.loot.clock());
    if (!taken) this._refuse(seat, this._seat(seat, nowMs), BLOW_REFUSALS.revenantName, nowMs);
    return taken;
  }

  /** A seat's page took down a led foe it asked for, or the seat left the room: its led foes go with it. */
  ledGone(seat, gone = null) {
    return this.rest.ledGone(seat.account ?? seat, gone?.i ?? null);
  }

  /** The seat left the room: its led foes go out of the room, and from a room with no walls into its character's
   *  carries (ledCarry.js). With another seat still here (`alone` false) a walled room's bodies stay where they lie,
   *  for that seat to take from. In a room with no walls only a body another seat fought for stays: any other
   *  went with its asker, where its character has carries to hold it. */
  ledLeft(seat, alone) {
    if (this.led) parkLed(this, seat, alone, this.loot.clock());
    const stays = this.led && seat.events?.carry ? (f) => bodyStays(this, f) : true;
    return this.rest.ledGone(seat.account ?? seat, null, alone ? false : stays);
  }

  /** An ask's answer, its refusal counted on its seat and logged under its lane's name. */
  _asked(seat, answer, nowMs, lane, what) {
    if (answer.refused) {
      // Counted for the leave line as a refused blow is, and told once a gap, so a flood of asks floods no log.
      const s = this._seat(seat, nowMs);
      s.asksRefused++;
      if (nowMs - s.askToldAt >= REST_ASK_GAP_MS) {
        s.askToldAt = nowMs;
        this.log(`${lane}: ${seat.name ?? '?'} in ${this.key} asked for ${what}: refused, ${answer.refused}`);
      }
    }
    return answer;
  }

  /** A led foe stood past its asker's reach, as GS_STAND_FAR=log lets one: counted, and said once a gap. */
  _farStood(seat, ask, off, nowMs) {
    const s = this._seat(seat, nowMs);
    s.farStood = (s.farStood ?? 0) + 1;
    if (nowMs - (s.farToldAt ?? -Infinity) < REST_ASK_GAP_MS) return;
    s.farToldAt = nowMs;
    this.log(`stand: ${seat.name ?? '?'} in ${this.key} asked for a ${ask.t}${off}: stood past the ${LED_STAND_M} m of its asker's reach, ${s.farStood} so far`);
  }

  /**
   * A seat's ask that the room stand a foe of the page's own (restEncounters.js stand). The seat is answered
   * `stood` with its ask's number: the foe's number among the room's encounters, or `no` 1 where none stands.
   */
  askStand(seat, ask, nowMs = this.nowMs) {
    const stand = this.rest.stand(seat, ask, nowMs);
    // a led foe's spot past its asker's reach is said with how far off it stands: refused, or stood under GS_STAND_FAR=log
    const body = (this.led || ask.led === true) && Array.isArray(ask.p) ? seat.shadow?.motor?.pos : null;
    const at = body ? ledStandOff(body, ask) : null;
    const off = at?.far ? `, ${Math.round(at.off)} m off and ${Math.round(at.up)} m up` : '';
    const answer = this._asked(seat, stand, nowMs, 'stand', `a ${ask.t}${stand.refused === 'too far from the asker' ? off : ''}`);
    if (off && !stand.refused) this._farStood(seat, ask, off, nowMs);
    const told = (i) => seat.send?.({ t: 'stood', n: ask.n, ...(i ? { i } : { no: 1 }) });
    this.spawnGrants.stood(ask, answer.stood);
    if (answer.refused) told(0);
    answer.stood?.then(
      (f) => told(f ? f.i : 0),
      (err) => {
        this.log(`stand: ${this.key} did not stand a ${ask.t}: ${err?.message ?? err}`);
        told(0);
      },
    );
    return answer;
  }

  /** A seat's blows, shots and casts on this room's foes, its loot claims refused and its count, for its leave line. */
  summary(seat) {
    const s = this.seats.get(seat);
    const casts = this.spells.summary(seat);
    const shots = this.shots.summary(seat);
    const loot = this.loot.summary(seat);
    const vitals = this.vitals.summary(seat);
    const told = s?.declared ? `, ${Math.round(s.declared)} damage on led foes as its page said` : '';
    const blows = s ? `${s.landed} blows landed, ${s.refused} refused${refusalReasons(s.why)}${struckNothingWords(s)}${s.asksRefused ? `, ${s.asksRefused} rest asks refused` : ''}${told}` : '0 blows';
    return `${blows}${this.spawnGrants.summary(seat)}${this.allies.summary(seat)}${unaskedSummary(this.ledUnasked, seat, this.heldSwings)}${shots}${casts ? `, ${casts}` : ''}${loot ? `, ${loot}` : ''}${vitals ? `, ${vitals}` : ''}`;
  }

  /** One foe's record, or null when nothing it streams changed since its last (every one when `full`). */
  _record(f, nowMs, full) {
    const e = f.entity;
    const r = {
      i: f.i,
      t: f.t,
      f: [q2(f.ai.feet[0]), q2(f.ai.feet[1]), q2(f.ai.feet[2])],
      y: q3(f.ai.yaw),
      h: Number.isFinite(e.health) ? Math.max(0, Math.min(FOE_HEALTH_MAX, e.health)) : 0,
      d: f.dead ? 1 : 0,
      a: f.a,
      m: f.ai.moving ? 1 : 0,
      // A foe that is not hostile (a pacify turned it) names no target, so no client turns its puppet on anyone.
      g: f.dead || f.ai.isHostile === false ? '' : (f.target?.rid ?? ''),
    };
    // A live foe that is not hostile, a passive one from its build or one a language check or a spell calmed: every
    // client's puppet stands down with it. A chained beast hunts nobody, woken or not.
    if (!f.dead && (f.ai.isHostile === false || f.chained)) r.pc = 1;
    // What the server holds on a led foe, which its page shows, since only its page moves it and swings it.
    const fx = f.led && !f.dead ? lingerList(e) : [];
    if (fx.length) r.fx = fx;
    // each drain that left a led foe with no fatigue: its page staggers its brain at each new count
    if (f.led && !f.dead && f.emptyDrains) r.xd = f.emptyDrains;
    // what the seats' gems hold on it, which its page obeys and every page draws, and a led foe's last shove
    const holds = f.dead ? 0 : holdsWord(e);
    if (holds) r.gh = holds;
    const lure = f.led && holds ? foeLure(e) : null;
    if (lure) r.gl = lure.map((at) => Math.round(at * 100) / 100);
    if (f.led && !f.dead && f.gemShove) r.gp = f.gemShove;
    // a body a spell burnt, so it never gets up: every page that shows it lays its ash
    if (f.down?.burnt) r.bu = 1;
    if (f.gender === 'female') r.x = 1;
    // An asked foe names its asker and the ask's number, so each page finds its own foe, or its puppet of it.
    if (f.asked && (full || !f.askSent)) {
      Object.assign(r, { an: f.askN, ao: f.askSeat?.rid ?? '', ...(f.led ? { ld: 1 } : {}) });
      f.askSent = true;
    }
    if (isClassEnemyId(f.t) && Number.isInteger(e.level)) r.l = Math.max(0, Math.min(FOE_LEVEL_MAX, e.level));
    if (f.dead && f.killedBy?.rid && nowMs - f.killedMs <= KILLED_BY_MS) r.v = f.killedBy.rid;
    // Whose Soul Trap it held as it fell, and its chance, for as long: that seat's client rolls it against its pack.
    if (f.dead && f.trapBy?.rid && nowMs - f.killedMs <= KILLED_BY_MS) Object.assign(r, { j: f.trapBy.rid, q: f.trapQ });
    // A caster's casts, as a room host streams them: each new count plays its spell's one-shot on every client.
    if (f.caster) {
      r.c = f.castN;
      r.s = f.castIdx;
    }
    // The room's marks, which a client built at another level takes over its own picks.
    if (full || !f.marksSent) {
      const mark = this.loot.markOf(f);
      r.z = mark.elite ? 1 : 0;
      if (mark.champion !== null) r.cp = mark.champion;
      f.marksSent = true;
    }
    // A traited foe's wrath and its ward's share, as a room host streams its own: each client's copy shows them.
    const traited = Array.isArray(e.bossTraits) && e.bossTraits.length > 0;
    if (traited) Object.assign(r, traitWire(e));
    // a held revenant that is down, and its last stands so far: its page plays what comes next
    Object.assign(r, revenantWire(f));
    const key = `${r.f},${r.y},${r.h},${r.d},${r.a},${r.m},${r.g},${r.pc ?? ''},${r.v ?? ''},${r.j ?? ''},${r.c ?? ''},${r.xd ?? ''},${r.bu ?? ''},${r.fx ?? ''},${r.gh ?? ''},${r.gp ?? ''},${r.gl ?? ''}${traited ? `,${traitWireKey(r)}` : ''}`;
    // Its wind-up, its stagger and its overreach, as a room host streams its own: each client draws them on its puppet.
    const sent = key + windupWire(f, r);
    if (!full && f.sent === sent && f.maxSent) return null;
    if ((full || !f.maxSent) && !f.dead && Number.isFinite(e.maxHealth) && e.maxHealth >= 1) {
      r.k = Math.min(FOE_HEALTH_MAX, e.maxHealth);
      f.maxSent = true;
    }
    f.sent = sent;
    return r;
  }

  /**
   * The foes frame, as the room host's stream has it, the rest encounters in `x` as its shared ones ride. A full one
   * lists every foe, the layout's count and every encounter, so a client takes down a puppet of one the room forgot.
   * Once the cap has shed a body it lists every standing one (XF_STANDING), and a client keeps the bodies it holds.
   */
  frame(nowMs, full = false) {
    const out = [];
    for (const f of this.foes) {
      const r = this._record(f, nowMs, full);
      if (r) out.push(r);
    }
    this.bySeat = null;
    if (this.led) return this._fieldFrame(out, nowMs, full);
    const shared = this.rest.records(nowMs, full);
    if (!out.length && !shared.length && !full) return null;
    const data = { n: ++this.seq, k: this.key, f: out, tm: ((Math.round(nowMs) % OWNER_TM_MOD) + OWNER_TM_MOD) % OWNER_TM_MOD };
    if (shared.length || full) data.x = shared;
    if (full) {
      data.lc = this.foes.length;
      data.xf = this.rest.whole() ? XF_WHOLE : XF_STANDING;
      Object.assign(data, this.group.words());
    }
    return data;
  }

  /**
   * A room with no walls: the frame without its held foes, which each seat hears as its own and the others' near its
   * body (restEncounters.js recordsBySeat, and seatFrame below). A full one never says the list is whole: a seat keeps
   * the bodies it holds.
   */
  _fieldFrame(out, nowMs, full) {
    const of = this.rest.recordsBySeat(nowMs, full);
    if (!out.length && !of.any && !full) return null;
    const data = { n: ++this.seq, k: this.key, f: out, tm: ((Math.round(nowMs) % OWNER_TM_MOD) + OWNER_TM_MOD) % OWNER_TM_MOD };
    if (full) Object.assign(data, { lc: this.foes.length, xf: XF_STANDING });
    this.bySeat = { data, of };
    return data;
  }

  /**
   * The frame `data` as `seat` hears it: as it is in a walled room, where every seat is told every foe. In a room
   * with no walls it carries the held foes this seat is told, and a frame with nothing for the seat is not sent.
   */
  seatFrame(data, seat) {
    if (this.bySeat?.data !== data) return data;
    const x = this.bySeat.of(seat);
    const full = data.lc !== undefined;
    if (!x.length && !data.f.length && !full) return null;
    return x.length || full ? { ...data, x } : data;
  }

  /**
   * A blow's answer, said at once: the record of each layout foe a seat's blow changed since it was last told, as a
   * frame of the stream. The striker sees the health it left on the next frame it hears, not at the stream's turn.
   * Null when no blow changed a foe.
   */
  struck(nowMs = this.nowMs) {
    if (!this.hurt.size) return null;
    const out = [];
    for (const f of this.hurt) {
      const r = this._record(f, nowMs, false);
      if (r) out.push(r);
    }
    this.hurt.clear();
    return out.length ? { n: ++this.seq, k: this.key, f: out, tm: ((Math.round(nowMs) % OWNER_TM_MOD) + OWNER_TM_MOD) % OWNER_TM_MOD } : null;
  }

  /** What to send this tick: a frame every GS_FOES_MS, a full one every FOES_FULL_MS and after a seat joins; null when nothing is due. */
  due(nowMs) {
    if ((!this.foes.length && !this.rest.size) || nowMs - this.sentAt < FOES_DUE_MS) return null;
    this.sentAt = nowMs;
    const full = this.owed || nowMs - this.fullAt >= FOES_FULL_MS;
    if (full) {
      this.fullAt = nowMs;
      this.owed = false;
    }
    return this.frame(nowMs, full);
  }
}
