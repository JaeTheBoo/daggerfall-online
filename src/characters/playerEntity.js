// The shared player entity (E3a/E3b; chargen S3 mutates it in
// place). These initial values are the PRE-CHARGEN state only:
// createCharacter (systems/chargen) rolls the real career the first
// time a chargen-running context boots, and every host runs it
// through systems/chargenSession.js - dungeonContext.js:"GameManager.AreEnemiesNearby",
// testPresetHost.js:"dependency already", exterior.js:"createChargenFlow(fetchBytes)" and applyHeadlessChargen for the
// test room (AUDIT 23).
//
// NOT A GAP (recorded): the stand-ins below - flat skills 30,
// maxHealth 50, the fatigue they imply - are DFU's own pre-chargen
// shape rather than pending work. CharacterDocument.cs:70-90
// SetDefaultValues (its own comment: some default values for testing
// during development) hands a Breton/male/Mage entity the same
// all-100 armorValues table, and SetupPlayerFromCharacterDocument
// replaces the lot. Matching the NUMBERS would mean reading Mage's
// CLASS00.CFG off the Arena2 path (DaggerfallEntity.cs:907-915
// GetClassCareerTemplate), which a module-level literal cannot await
// - and nothing reads these once chargen resolves. armor 0 until
// player equipment. LiveSpeed lives in PlayerMotor stats.
import { registerNoClip } from '../player/noClip.js';
import { pvpLevitateBarred } from '../systems/wild/pvpRules.js';   // PVP-RULES: no Levitate under the flag
import { SKILL_COUNT, SKILLS_RECENTLY_RAISED_WORDS } from '../systems/skills.js';
import { SOCIAL_GROUP_COUNT } from '../formats/factionFile.js';   // AUDIT 65 SL-4: PlayerEntity.cs:128's socialGroupCount = 11
import { pageHas } from '../systems/pageQuery.js';   // AUDIT ANTICHEAT A1: the probe gate's one parse a search
import { openGuardCeiling, closeGuardCeiling } from '../systems/powerCeiling.js';   // POWER-CEILING: the guards composed, held to one share kept
import { shieldTake, shieldRuleFor, validShieldRule } from '../systems/spell/shieldRule.js';
import { atFullHealth } from '../combat/armourSaved.js';
import { foeThornsLanding } from '../systems/foeThorns.js';
import { harmCauseLanding } from '../systems/harmCause.js';
import { foeHarmLanding } from '../systems/harmMark.js';
import { tellShieldBroke } from '../systems/shieldBroke.js';
import { healWhole } from '../systems/playerHeal.js';

export const playerEntity = {
  isPlayer: true,
  // S3c/U9: the identity chargen writes; the paperdoll and the race
  // art tables read it. Breton/male/0 until chargen runs.
  race: 'Breton',
  raceId: 1,
  faceIndex: 0,
  gender: 'male',
  level: 1,
  reflexes: 2,      // 0 VeryHigh .. 4 VeryLow; 2 = Average (classic default)
  maxHealth: 50,    // the header's stand-in; chargen rolls career HP
  health: 50,
  armor: 0,      // legacy scalar fallback (armorValues wins in the to-hit)
  // U8h: the 7-part armor table (CharacterDocument: 100 each = no
  // armor; equip subtracts material*5 - the classic law makes an
  // UNARMORED player far easier to hit than the old armor:0 scalar)
  armorValues: [100, 100, 100, 100, 100, 100, 100],
  skills: 30,       // the header's stand-in, and a HANDLED shape: permanentSkillValue (skills.js:"if (typeof s === 'number')") returns a numeric `skills` whole, so no reader ever indexes it
  stats: { strength: 50, agility: 50, luck: 50 },
  fatigue: 3200,    // (Str 50 + End 0) x 64 over the stand-in stats above - maxFatigue's own arithmetic (statMods.js:"const max = (liveStat(entity, 'strength') + liveStat(entity, 'endurance'))"), no dropped term; applyCharacter re-derives it from the rolled stats (S15)
  items: [],        // the inventory (S2); gold rides as a Currency stack
  // THE ONE CONSTRUCTION SEAM, sixth occurrence (U24). DFU's
  // PlayerEntity is constructed WITH its skill-use counters, and
  // TallySkill writes them unconditionally; this literal had none, so
  // `if (!entity.skillUses) return` silently swallowed EVERY tally on
  // a pre-chargen entity - guild training took the gold and taught
  // nothing, and raiseSkills had nothing to read. Found by the U24
  // live probe.
  skillUses: new Array(SKILL_COUNT).fill(0),
  // A4, the same seam once more: DFU's PlayerEntity is constructed
  // with `new uint[2]` here too (PlayerEntity.cs:76) and both
  // accessors INDEX into it - Get reads a word, Set ORs into one - so
  // the field can never legitimately be absent (PlayerEntity.cs:70).
  // PlayerEntity.skillsRecentlyRaised (:70) - the uint[2] the char
  // sheet highlights from. Constructed here for the same reason
  // skillUses is: DFU's entity is built WITH it, and the save lane
  // reads the field by this name.
  skillsRecentlyRaised: new Array(SKILLS_RECENTLY_RAISED_WORDS).fill(0),
  // AUDIT 65 SL-4, the same seam a third time: PlayerEntity.cs:129's
  // `int[] reactionMods = new int[socialGroupCount]` is a FIELD
  // INITIALIZER, and PlayerEntity.Reset() (:794-819) does not clear
  // it - DFU's live array exists from construction and nothing ever
  // serializes it ("do not serialize, set by live effects"). While
  // the envelope carried the member, the restore minted it; SL-4
  // took the member back out, so the ABSENT state became reachable
  // after a boot load or a classic import and the eleven-wide
  // guarantee AUDIT 63 F6 bought had to come from the constructor
  // instead. The three `??=` mints downstream (enchantments.js:"mods = (entity.reactionMods ??= new Array(SOCIAL_GROUP_COUNT).fill(0))"
  // and :825, artifactEffects.js:"mods = (entity.reactionMods ??= new Array(SOCIAL_GROUP_COUNT).fill(0))") and talk.js's
  // ensureReactionState stay as the belt to this brace.
  reactionMods: new Array(SOCIAL_GROUP_COUNT).fill(0),

};

/** Debug/probe surface: one place writes window.__player (audit
 *  2026-07-06b collapsed seven scattered assignments).
 *  ANTICHEAT (#955): the live entity is published on a `?shot` boot alone -
 *  the probes' (tools/*Probe.mjs) - and an online boot drops `?shot`
 *  (onlineLane.js ONLINE_REFUSED_FLAGS), so a page that is played never
 *  carries the one-line handle. It hides a handle; it is not a lock: what
 *  another player sees, takes or is ranked against is the Integrity arc's,
 *  decided where no client reaches (06-Systems/Integrity-Arc.md).
 *  AUDIT ANTICHEAT A1: the gate reads pageQuery's memo - this runs in the
 *  frame, and a URLSearchParams minted a call is PERF-URL's waste. */
export function surfacePlayer() {
  if (typeof window === 'undefined') return;
  if (pageHas('shot')) window.__playerEntity = playerEntity;
  else if ('__playerEntity' in window) delete window.__playerEntity;
}

// ── AUDIT 21 (hosts lane, F6): THE ONE DAMAGE DOOR ───────────────────
//
// DYING OUTSIDE A DUNGEON DID NOTHING AT ALL. A city guard beat you to 0 HP
// in the street and the game carried on - you kept walking, kept swinging,
// and the guards kept hitting a corpse. Same for a fatal fall outdoors or in
// a building, and same for disease and poison damage off the ticker.
//
// The dungeon had ONE damage door that minted the death screen
// (dungeonContext's hurtPlayer). Every other path wrote `entity.health =
// Math.max(0, ...)` inline and checked nothing: guard damage in world.js and
// exterior.js, fall damage in shared.js's applyFallLanding, and the ticker's
// own `hurt` sink. Four writers, one of which remembered.
//
// So the check moves to where the write happens, and the PRESENTER is
// registered by whichever host is live - the same shape AUDIT 21 F2 gave the
// world clock, and for the same reason: there is one player, so there is one
// death. A host that mounts registers; nothing else has to remember anything.
let _deathPresenter = null;

/** Register the live host's death presenter. Returns the previous one, so a
 *  host that mounts another (worldModes mounting a dungeon) can restore it. */
export function setDeathPresenter(fn) {
  const prev = _deathPresenter;
  _deathPresenter = fn ?? null;
  return prev;
}

/** DEATH-KEPT (FIELD BUGS 2026-09-30b): the live presenter asked again for a death already raised - a player at zero
 *  whose screen a window took (a direct write over the host's slot, a replace over the stack's top). Not a blow: the
 *  door below consulted the saves, the shield and AvoidDeath on the transition, once. False (nothing asked) alive. */
export function presentPlayerDeath(entity = playerEntity) {
  if (!(entity.health <= 0)) return false;
  hearDeath(entity);
  _deathPresenter?.(entity);
  return true;
}

// AUDIT LEGACY (2026-10-05): THE DEATH'S LISTENERS - DFU's `PlayerEntity.OnDeath` event, which mods subscribe to (Project
// Legacy's HandlePlayerDeath did). The presenter is ONE host's screen; a listener is a system that must know the death
// THE MOMENT IT IS DECIDED, before any screen, mode exit or reload can intervene - Project Legacy records a permadeath
// and pays Arkay's toll here (scenes/legacyHost.js onDeath), so an F11 under the screen or a closed tab cannot undo it.
// Heard on the door's transition and on the DEATH-KEPT re-ask alike, so a death raised around the door is heard too;
// a listener is therefore idempotent per death (the host's own latch). Keyed, so a host that mounts twice replaces.
const _deathListeners = new Map();

/** Hear every death of the player as it is decided: `fn(entity)`. A null `fn` removes `key`. */
export function setDeathListener(key, fn) {
  if (fn) _deathListeners.set(key, fn);
  else _deathListeners.delete(key);
}
function hearDeath(entity) {
  for (const [key, fn] of _deathListeners) {
    try { fn(entity); } catch (e) { console.error(`[death] the ${key} listener failed:`, e?.message ?? e); }   // a listener never keeps the screen from rising
  }
}

// AUDIT 26 F117: GuildManager.AvoidDeath, consulted by SetHealth at
// the zero crossing (PlayerEntity.cs:1205-1211). The hook is the
// host's - it closes over the live submersion state Temple.AvoidDeath
// reads globally, rolls the rank-in-fifty, and speaks the HUD line
// (DFU shows it from INSIDE Temple.AvoidDeath, the consulted side).
// Answering true cancels the death; the 10% restore below is
// SetHealth's own consequence and stays on the door.
let _avoidDeathHook = null;

/** Register the live host's avoid-death consult. Same idiom as the
 *  presenter above: returns the previous hook. */
export function setAvoidDeathHook(fn) {
  const prev = _avoidDeathHook;
  _avoidDeathHook = fn ?? null;
  return prev;
}

/** THE damage door. Every path that can take player health goes through here.
 *  Returns true when this blow killed. */
/** EG-ZR (2026-10-12, bible/11-Multiplayer/Elite-Gates.md section 15 - Shieldweaver: "your Shield spell soaks +20 / 35 /
 *  50%", applied by "client (`hurtPlayer`'s pool)"): THE SHIELD POOL'S SOAK MODIFIERS, a named registry as the damage
 *  modifiers below are (registerShieldSoakMod) - `fn(entity, entry) -> multiplier`, how much damage one point of that live
 *  Shield entry's pool soaks (1 Daggerfall's; above 1 a pool that holds longer). With none registered, or every one
 *  answering 1, the pool is X1's exactly. */
const _shieldSoaks = new Map();
/** The soak of one point of a Shield entry's pool - the product of every modifier over 1 (a modifier that throws is none). */
function shieldSoakOf(entity, a) {
  let k = 1;
  for (const fn of _shieldSoaks.values()) { try { const v = fn(entity, a); if (Number.isFinite(v) && v > 1) k *= v; } catch { /* a Vestige is not the blow's problem */ } }
  return k;
}
/**
 * Runs `dmg` through the first live Shield pool on `entity` and answers the damage that lands. The pool takes its share
 * of the hit, up to its cap (spell/shieldRule.js), where Daggerfall's Shield.cs DamageShield takes the whole hit.
 * Emptying the pool ends the effect at once (ResignAsIncumbent, RoundsRemaining = 0), and zeroing it exactly still
 * busts it. A point of pool takes `soak` of damage (shieldSoakOf), so a pool with soak above 1 lasts longer.
 * @param {any} entity the one struck: the player, or a foe a Shield was cast on
 * @param {number} dmg the damage that reached the Shield
 * @returns {number} the damage that gets through
 */
export function damageShieldPool(entity, dmg) {
  for (const a of entity?.activeEffects ?? []) {
    if (a.kind !== 'shield' || a.ended) continue;
    if (!(a.shieldRemaining > 0)) continue;   // a busted pool absorbs nothing
    const soak = _shieldSoaks.size ? shieldSoakOf(entity, a) : 1;
    const { taken, spent } = shieldTake(dmg, a.shieldRemaining, shieldRuleOfEntry(entity, a), soak);
    a.shieldRemaining -= spent;
    if (a.shieldRemaining <= 0) {
      a.shieldRemaining = 0;
      a.ended = true;
      a.roundsRemaining = 0;
      tellShieldBroke(entity);
    }
    return dmg - taken;
  }
  return dmg;
}

/**
 * The rule a Shield entry keeps (effects.js stores it at the cast). An entry with no rule, from a save that kept
 * none, reads its wearer's own Alteration, as most Shields are self-cast.
 * @param {any} entity the wearer @param {any} entry the live Shield entry
 * @returns {import('../systems/spell/shieldRule.js').ShieldRule}
 */
function shieldRuleOfEntry(entity, entry) {
  return validShieldRule({ share: entry.shieldShare, cap: entry.shieldCap }) ?? shieldRuleFor(entity);
}

/**
 * ARREST-SHIELD (2026-09-22, Revverie: "when guards come to arrest you
 * and you go to trial, you still can die which happened to me (idk if
 * a guard continue to aggro me or if it was a bandit of sorts) ... the
 * game crashed when that happened ... just froze and I had to kill
 * it"): THE ONE DAMAGE DOOR TAKES A VETO.
 *
 * The arrest flow already withheld a GUARD's blow while a trial is up
 * online (scenes/arrestFlow.js onGuardHit), and its own note says why:
 * "the player can still be standing in the street". Online the court
 * sequence cannot pause the world - WORLD5 makes the clock the
 * room's - so the boxes are read standing in the open. But the guard
 * arm is the only arm there was, and a town's foes hunt every player
 * in the cell (WORLD6b-ii). A bandit's blow, a spell, a fall, drowning:
 * none of them was a guard, so none of them was withheld, and dying
 * inside the court sequence is a death screen fighting a modal trial
 * for the same window. That is the freeze.
 *
 * The veto sits in FRONT of the shield pool and in front of the
 * bypassShield door both, because "you are in a trial" outranks even
 * DFU's SetHealth(0) collapses - drowning during your own sentencing
 * is exactly as wrong as the bandit was. It is a READ: it withholds a
 * blow, it never queues one, which is the law onGuardHit already
 * states ("every guard swing that landed WHILE the box was up is
 * simply never delivered, not queued for later").
 *
 * One veto, registered by the flow that owns the question - a second
 * copy of "am I in a trial" is a second chance to disagree with the
 * first.
 */
let _damageVeto = null;
const _staff = { god: false, fly: false, noclip: false };   // STAFF1: the staff's switches (setStaffPowers, below) - declared above their readers (BOOT-TDZ)
/** STAFF-PANEL5-FREEZE (net/staffChat.js; design doc "Daggerfall Online Staff Panel: design", Freeze player): STAFF FROZE THIS PLAYER until
 *  then (epoch seconds) - the relay's word, never saved. While it stands the motor is held as paralysis holds it (every
 *  host's paralysis gate ORs `staffFrozen()`) and no blow is delivered (the veto's door below): "the player can only
 *  look around". Only this screen's - the relay and the account service hold a game that ignores it. */
let _frozenUntil = 0;
export function setStaffFrozen(/** @type {unknown} */ until) { _frozenUntil = Number.isSafeInteger(until) && /** @type {number} */ (until) > 0 ? /** @type {number} */ (until) : 0; }
export const staffFrozen = (nowS = Date.now() / 1000) => _frozenUntil > nowS;
export function registerPlayerDamageVeto(fn) { _damageVeto = typeof fn === 'function' ? fn : null; }
/** For a caller that needs to know a blow would be withheld before it
 *  spends anything on delivering one. */
export const playerDamageWithheld = () => { if (_staff.god || staffFrozen()) return true; try { return !!_damageVeto?.(); } catch { return false; } };   // STAFF1: /god withholds every blow at the veto's own door; STAFF-PANEL5-FREEZE: and so does a staff freeze

/** STAFF1 (net/staffCommands.js): THE STAFF'S OWN TWO SWITCHES - /god (no blow delivered: the veto's door above, so a
 *  caller asking before it spends a blow is told too) and /fly (levitation without the spell: every host's motor-flag
 *  write ORs `staffFly()` beside the Levitate effect). The typer's alone and never saved. /god is said to the
 *  listener below as it changes, and so is a /heal: a game server that counts this player's health must know of both.
 *  @param {{ god?: boolean, fly?: boolean, noclip?: boolean }} [powers] */
export function setStaffPowers({ god, fly, noclip } = {}) {
  // a switch set as it stands says nothing: every page that is not staff sets god off at each token it is issued
  if (typeof god === 'boolean' && god !== _staff.god) {
    _staff.god = god;
    staffSaid({ k: 'god', on: god });
  }
  if (typeof fly === 'boolean') _staff.fly = fly;
  if (typeof noclip === 'boolean') _staff.noclip = noclip;
}
/** What hears a staff power used: the game server's socket (scenes/gsShadowHost.js), or nothing. */
let _staffHeard = null;
export function setStaffListener(fn) { _staffHeard = typeof fn === 'function' ? fn : null; }
function staffSaid(word) { try { _staffHeard?.(word); } catch (e) { console.warn('[staff] the listener failed', e); } }
/** /heal ran. Answers nothing, so its caller may say it inside its own line. */
export const staffHealed = () => staffSaid({ k: 'heal' });
export const staffPowers = () => ({ ..._staff });
// The toybox's no-clip flies as /fly does (the motor's levitation, set where /fly is read) and moves through the world
// (player/noClip.js, which reads this switch)
export const staffFly = () => _staff.fly || _staff.noclip;
registerNoClip(() => _staff.noclip);
/** AUDIT-SEATS G5 (Seats-Arc 6.1: "Teleport, Recall and Levitate do nothing in a siege room"): THE WARD ON THE LEVITATE
 *  EFFECT, registered by the host that knows where the player stands (scenes/world.js - a siege's own room): while it
 *  answers true, the motor-flag write reads the effect as lifting nothing - inside that ONE write (scenes/shared.js
 *  applyMotorEffectFlags), never a second: the motor cancels a step on every change of the flag. The staff's /fly is
 *  the typer's own and is not warded. A ward that throws wards nothing. */
let _levitateWard = null;
export function registerLevitateWard(fn) { _levitateWard = typeof fn === 'function' ? fn : null; }
/** EG-H2 (bible/11-Multiplayer/Elite-Gates.md section 10.7): ONE WARD. The Spire's ward is OR'd into the one
 *  registration (scenes/world.js - the made level's law, systems/madeLevel.js `levitate`, beside the siege's room), as
 *  the page asks; EG-PLAY's second seam beside it (registerSpireLevitateWard) is retired. */
export const levitateWarded = () => { try { return !!_levitateWard?.() || pvpLevitateBarred(); } catch { return false; } };   // PVP-RULES: and a flagged fighter's, in the open zone (systems/wild/pvpRules.js)
/** AUDIT-SEATS G4 (Seats-Arc 6.6: "a free camera over the town"; 19: "a free camera (WASD, the mouse, the pad's
 *  sticks)"): A SPECTATOR'S FLIGHT, registered by the host that knows who watches a battle from its room (scenes/
 *  world.js): while it answers true, the motor-flag write lifts the body as the staff's /fly does - the motor's own
 *  levitation, so the keys, the mouse and the pad's sticks move it and the float keys raise and lower it; the host puts
 *  the spectator back where it stood when the watching ends. A flight that throws lifts nothing. */
let _freeFlight = null;
export function registerFreeFlight(fn) { _freeFlight = typeof fn === 'function' ? fn : null; }
export const freeFlight = () => { try { return !!_freeFlight?.(); } catch { return false; } };

/** DUEL1: THE DUEL'S WORD THAT ITS PLAYER FELL, registered by the host that runs the duel (scenes/world.js - the duel
 *  law's `fell`) and reached through `duelSpare`, the `spare` every duel-sourced blow passes (the opponent's strike, the
 *  instant half of their spell, and its damage over time off the one ticker every host shares). One registration, as
 *  the damage veto's: a second copy of "am I in a duel" is a second chance to disagree. */
let _duelFell = null;
export function registerDuelFell(fn) { _duelFell = typeof fn === 'function' ? fn : null; }
export const duelSpare = (entity) => { _duelFell?.(entity); };

// ── SET2: THE PORT'S OWN SAY OVER A BLOW ON THE PLAYER ──────────────
// Sigil sets (bible/11-Multiplayer/Sigil-Sets.md) have three things to say about damage the player takes, and this is
// the ONE door every source comes through (a foe's blow, a spell, a fall, a poison's round), so they are said here, each
// a named registry like the entity folds' (a name re-registered replaces, `null` removes):
//   - a DAMAGE MODIFIER: `fn(entity, dmg) -> dmg`, over the damage before the shield pool (Malacath's Unbroken halves);
//   - a DEATH SAVE: `fn(entity, dmg) -> boolean`, asked when the damage would take a live player to zero - one that
//     answers true leaves them at 1 instead, before the guild's avoid-death is asked (Malacath's Unbroken itself);
//   - a HURT LISTENER: `fn(entity, { dmg, before, after })`, told after the damage lands (Ruhn's Wrath of the Warden) -
//     AUDIT 625 P1: and `saved: true` when a death save turned it aside, a killing blow told as what it did (to 1).
// NONE of them is asked on a SetHealth(0) door (`bypassShield`: drowning and the exhaustion collapse mean death, not
// damage) or on a duel's own blow (`spare`: the duel's floor is its law), and a veto or a shield that takes the whole
// blow leaves them all untold.
const _damageMods = new Map();
const _deathSaves = new Map();
const _hurtListeners = new Map();
const namedRegistry = (map) => (name, fn) => { if (typeof fn === 'function') map.set(name, fn); else map.delete(name); };
export const registerPlayerDamageMod = namedRegistry(_damageMods);
export const registerPlayerDeathSave = namedRegistry(_deathSaves);
export const registerPlayerHurtListener = namedRegistry(_hurtListeners);
/**
 * A HARM WITNESS hears every harm that takes the player's health, with its cause: also those a hurt listener is never
 * told (a drowning, a collapse, a duel's blow). It records the harm and answers nothing. `fn(entity, harm)`, where the
 * harm is `{ dmg, took, cause, foe }`: what came, the health it took, its cause (systems/harmCause.js) or null, and the
 * enemy behind that cause, when it is known.
 */
const _harmWitnesses = new Map();
export const registerPlayerHarmWitness = namedRegistry(_harmWitnesses);
/** AUDIT WORLD-EVENTS L1-4 (RAISE BEFORE THE FALL): a HOLD on the player's body - `fn() -> boolean`, true while it lies down
 *  where it fell for a made level's raise (scenes/ketch/ketchClient.js): the motor held as paralysis holds it (the hosts'
 *  paralysis gate ORs `playerHeld()`, as it does `staffFrozen()`). */
const _holds = new Map();
export const registerPlayerHold = namedRegistry(_holds);
export const playerHeld = () => { for (const fn of _holds.values()) { try { if (fn()) return true; } catch { /* a hold that throws holds nothing */ } } return false; };
/** EG-ZR: a Shield pool's soak modifier (damageShieldPool, above - `fn(entity, entry) -> multiplier`). */
export const registerShieldSoakMod = namedRegistry(_shieldSoaks);
/** @typedef {{ held: (entity: any, dmg: number) => number, owe: (entity: any, points: number) => void }} HurtDelay */
/** @type {HurtDelay | null} */
let _hurtDelay = null;
/**
 * Sets what brings part of an enemy's hit later: `held` answers the whole points of a hit that come later, and `owe` is
 * told to pay them once the player still stands after the rest. A hit a death save or a guild's mercy turns owes nothing.
 * @param {HurtDelay | null} delay
 */
export function setHurtDelay(delay) { _hurtDelay = delay; }
// AUDIT FINAL F10: THE DOOR OPENS - a DOOR-OPEN LISTENER, `fn(entity)`, told FIRST on every call, before the veto (a
// SetHealth(0) door and a duel's too): each call is one hurt's word, so a foe's blow its door never landed - the veto, a
// halving to nothing, a Shield that took it whole, or a party's weighing that called no door at all
// (playerBlowCameToNothing) - leaves no mark for the next hurt, a spell's or a fall's, to be read as that blow.
const _doorOpen = new Map();
export const registerPlayerDoorOpen = namedRegistry(_doorOpen);
function tellDoorOpen(entity) {
  for (const fn of _doorOpen.values()) { try { fn(entity); } catch { /* a set is not the blow's problem */ } }
}
/** A foe's blow at me came to nothing before any door was called (a shared foe's, weighed to nothing for the party
 *  beside me - partyScale.js partyFoeHits): the door's word on it all the same. */
export function playerBlowCameToNothing(entity) { tellDoorOpen(entity); }
// FULL-GUARD (FIELD BUGS 2026-10-11b): WHETHER THE HURT IN HAND IS A FOE'S BLOW. The one law of what a blow is stays the set
// powers' (sigilSetPowers.js pendingPlayerBlow - the formula's struck tail's mark, taken as the door opened), handed in
// here so this leaf imports none of it; until it is, no hurt is a blow.
let _foeBlow = () => false;
export function setFoeBlowProbe(fn) { _foeBlow = typeof fn === 'function' ? fn : () => false; }
// AUDIT SCHOOLS (L1 M3): A FOE'S BLOW EVADED - named listeners `fn(entity) -> boolean`, asked once a foe's blow (the
// struck tail's mark, setFoeBlowProbe) reaches a door that may say (no SetHealth(0) door, no duel's blow) and BEFORE any
// modifier: one that answers true makes the blow land nothing - no modifier spends a charge on it (Iron Hide's ward,
// Gearward's winding, Hold the Line's carry), no shield pool drinks it and no hurt listener hears it (the Seer's
// Foresight). A blow at full health, a fall, a poison's round, a spell is never asked.
const _evasions = new Map();
export const registerPlayerBlowEvasion = namedRegistry(_evasions);
function playerBlowEvaded(entity) {
  for (const [name, fn] of _evasions) { try { if (fn(entity) === true) return name; } catch { /* as below */ } }
  return null;
}
// THE DOOR'S TRACE: what each step of the door did to the foe's blows it took while a trace is open - the evasion that
// turned one aside, each damage modifier's points, the Shield pool's, the death save or the guild's mercy. A server that
// rolls a blow counts what it took, and this client tells it what its door kept off (scenes/gsVitalsHost.js).
let _trace = null;
/** Opens a trace; `closeDoorTrace` hands back what the door did since, one entry a blow. */
export function openDoorTrace() { _trace = []; }
export function closeDoorTrace() { const trace = _trace ?? []; _trace = null; return trace; }
// A hurt the game server took off its count that is no foe's blow: a spell it landed, a round of one. The server
// counts it as it counts a blow, so the door traces what it kept off it while `fn` runs, as it does for a blow.
let _servedHurt = false;
export function withServedHurt(fn) {
  const was = _servedHurt;
  _servedHurt = true;
  try { return fn(); } finally { _servedHurt = was; }
}
/** Whether the hurt landing now is one the game server counted (withServedHurt). @returns {boolean} */
export const servedHurtLanding = () => _servedHurt;
/** Whether the hurt landing now came off a game server's count already: a blow it rolled, or one of withServedHurt. */
export const hurtCountedByServer = () => _trace !== null || _servedHurt;
/** The landings of foes' spells and rounds (harmMark.js) that met the player at full health. */
const _landingsAtFull = new WeakSet();
/**
 * Whether the hurt in hand is of a foe's one hit that met `entity` at full health: a blow, a shot, a spell, or a round
 * of what one left. A spell of two harms is one hit, so its second is part of what met full health too. A spell the
 * game server landed is one hurt, and so is each round it ran.
 * @param {any} entity @returns {boolean}
 */
function foeHitAtFull(entity) {
  const full = atFullHealth(entity);
  const landing = foeHarmLanding();
  if (!landing) return full && (_foeBlow() || _servedHurt);
  if (full) _landingsAtFull.add(landing);
  return _landingsAtFull.has(landing);
}
/** The damage through every registered modifier, in registration order - a modifier that throws is skipped. POWER-CEILING:
 *  inside one share (powerCeiling.js) - each guard asks guardRoom, so together they keep GUARD_LEAST of the hurt. */
export function playerDamageMods(entity, dmg, kept = null) {
  let d = dmg;
  const was = openGuardCeiling();
  try {
    for (const [name, fn] of _damageMods) {
      try {
        const n = fn(entity, d);
        if (!Number.isFinite(n)) continue;
        if (kept && n < d) kept.push([name, d - Math.max(0, n)]);
        d = Math.max(0, n);
      } catch { /* a set is not the blow's problem */ }
    }
  } finally { closeGuardCeiling(was); }
  return d;
}
/** Does any registered death save take this blow? The first that answers true, in registration order. */
function playerDeathSaved(entity, dmg) {
  for (const [name, fn] of _deathSaves) { try { if (fn(entity, dmg) === true) return name; } catch { /* as above */ } }
  return null;
}
function tellHurt(entity, dmg, before, after, saved = false) {
  const hurt = saved ? { dmg, before, after, saved: true } : { dmg, before, after };   // AUDIT 625 P1: a death turned aside says so
  for (const fn of _hurtListeners.values()) { try { fn(entity, hurt); } catch { /* as above */ } }
}
/** Tells the witnesses of a harm of `dmg` that has just taken `entity` down from `before` health. `named` is the cause
 *  the hurt gave itself; without one it is the cause landing now (systems/harmCause.js withHarmCause). */
function tellHarm(entity, dmg, before, named) {
  const took = before - entity.health;
  if (!(took > 0)) return;
  const landing = named ? { cause: named, foe: null } : harmCauseLanding();
  const harm = { dmg, took, cause: landing?.cause ?? null, foe: landing?.foe ?? null };
  for (const witness of _harmWitnesses.values()) { try { witness(entity, harm); } catch { /* as above */ } }
}

/**
 * INT9 (AUDIT): A DEATH ANOTHER'S WORD DECIDED - the open zone's referee's fall (net/wild/wildRef.js): no withholding, no guild's
 * AvoidDeath, no death save - the referee called it, and its drop follows it whatever this machine says (hurtPlayer's
 * doors turned it aside, and the fallen stood up with a fall already called on it). OnDeath's subscribers and the
 * presenter, as the transition always tells them. Answers whether it was a death.
 * @param {any} entity
 */
export function forcePlayerDeath(entity) {
  if (!((entity?.health ?? 0) > 0)) return false;
  entity.health = 0;
  surfacePlayer();
  hearDeath(entity);
  _deathPresenter?.(entity);
  return true;
}

/**
 * WILD-REJOIN: A DEATH ANOTHER PAGE ALREADY HEARD - the open zone's referee telling a page that came back that its
 * character is still down from a fall its closed game died of (net/wild/wildRef.js wildDownWord). That page ran the
 * death's door: OnDeath's subscribers decided it there (Project Legacy wrote its toll or its fall at once). So this
 * death is presented alone - the health at zero and the host's screen - and no subscriber hears it a second time.
 * Answers whether it was a death.
 * @param {any} entity
 */
export function presentHeardDeath(entity) {
  if (!((entity?.health ?? 0) > 0)) return false;
  entity.health = 0;
  surfacePlayer();
  _deathPresenter?.(entity);
  return true;
}

/** Gives the player `points` of health, never past the most they hold, and shows it. @param {any} entity
 *  @param {number} points */
export function mendPlayer(entity, points) {
  if (!(points > 0)) return;
  healWhole(entity, points);
  surfacePlayer();
}

/**
 * DUEL1: `spare` - A DUEL'S BLOW NEVER KILLS. Mac: "Loser drops to 1HP". A blow that would take a live player to zero
 * leaves them at ONE instead, and `spare(entity)` is told (the duel's law: the side that falls says so and has lost);
 * the avoid-death hook and the death presenter are never reached, because nobody died. Only the duel's own doors pass
 * it (a strike resolved from the opponent, the opponent's spell and its damage over time); anything else - a wolf in
 * the ring - kills as it always has. AUDIT SD III (F10): and the Hour's own costs (scenes/world.js sdCastBack, the void;
 * sdHallHeard, the Orrery's lash) - a setback with one life a Hollow, never the death that ends it.
 */
export function hurtPlayer(entity, dmg, { bypassShield = false, spare = null, cause = null } = {}) {   // `cause`: a harm no foe's blow dealt (systems/harmCause.js), told to the witnesses alone
  tellDoorOpen(entity);   // AUDIT FINAL F10: first - whatever the door says below, this call is its word
  if (playerDamageWithheld()) return false;   // ARREST-SHIELD: before the shield pool AND before the SetHealth(0) door
  if (!(dmg > 0)) return false;
  const portSays = !bypassShield && !spare;   // SET2: never on a SetHealth(0) door, never on a duel's blow
  const seen = _trace && portSays && (_foeBlow() || _servedHurt) ? { kept: [] } : null;   // the trace's entry for this blow, filled below
  if (seen) _trace.push(seen);
  if (portSays) {
    const evaded = _foeBlow() ? playerBlowEvaded(entity) : null;   // AUDIT SCHOOLS L1 M3: before any modifier spends a charge
    if (evaded) {
      if (seen) seen.evade = evaded;
      return false;
    }
    dmg = playerDamageMods(entity, dmg, seen?.kept);
    if (!(dmg > 0)) return false;
  }
  // X1: THE SHIELD POOL (Shield.cs DamageShield :78-98) sits in front
  // of the health subtraction, on the ONE door every damage source
  // already comes through. It takes its share of each hit, up to its
  // cap, and the rest lands (damageShieldPool).
  //
  // REVIEW FIX - bypassShield is the SetHealth(0) door. DFU's
  // drowning and lethal-exhaustion collapse SET health to zero rather
  // than dealing damage, so no shield stands between the player and
  // them; routing them through this one door (which the port does, so
  // the death presenter fires once) meant a Shield made drowning
  // survivable. The callers that mean "kill, do not damage" say so.
  if (!bypassShield) {
    const reached = dmg;
    dmg = damageShieldPool(entity, dmg);
    if (seen && dmg < reached) seen.shield = reached - dmg;
    if (!(dmg > 0)) return false;
  }
  const wasAlive = (entity.health ?? 0) > 0;
  if (spare && wasAlive && entity.health - dmg < 1) {
    const was = entity.health;
    entity.health = 1;
    surfacePlayer();
    tellHarm(entity, was - 1, was, cause);
    try { spare(entity); } catch { /* the duel's word is not the blow's problem */ }
    return false;
  }
  // A foe's thorns never take the last point: the player's own thorns never kill a foe (systems/playerDoor.js paidBack),
  // and a striker with no way to see the death coming is owed the same. Held here and not only where the thorns are
  // counted, since a price a power pays raises a hurt on its way through the modifiers above.
  if (portSays && wasAlive && entity.health - dmg < 1 && foeThornsLanding()) {
    dmg = entity.health - 1;
    if (!(dmg > 0)) return false;
  }
  // One hit of a foe never takes a player from full health to dead (foeHitAtFull): it leaves them at 1, told as what it
  // took, and no death save is spent on it. A fall, a trap, a poison's round and a world boss's strike are no such hit,
  // and the next hit at 1 kills. Asked of every hurt, since a spell's first harm may leave its second to kill.
  const metFull = portSays && wasAlive && foeHitAtFull(entity);
  if (metFull && entity.health - dmg < 1) {
    const was = entity.health;
    if (was <= 1) return false;   // the rest of a spell that has already left them at 1
    entity.health = 1;
    surfacePlayer();
    tellHarm(entity, was - 1, was, cause);
    tellHurt(entity, was - 1, was, 1);
    return false;
  }
  // part of an enemy's hit may come later (setHurtDelay): the rest lands now
  const foeHit = portSays && wasAlive && (_foeBlow() || _servedHurt || !!foeHarmLanding());
  const later = foeHit ? _hurtDelay?.held(entity, dmg) ?? 0 : 0;
  dmg -= later;
  // SET2: THE DEATH SAVE - damage that would take a live player to zero is asked of the registered saves first; one
  // that takes it leaves them at 1, and the blow is told as what it did (the health it took, down to 1).
  const save = portSays && wasAlive && entity.health - dmg < 1 ? playerDeathSaved(entity, dmg) : null;
  if (save) {
    if (seen) seen.save = save;
    const was = entity.health;
    entity.health = 1;
    surfacePlayer();
    tellHarm(entity, was - 1, was, cause);
    tellHurt(entity, was - 1, was, 1, true);
    return false;
  }
  const before = entity.health;
  entity.health = Math.max(0, entity.health - dmg);
  surfacePlayer();
  tellHarm(entity, dmg, before, cause);
  if (later > 0 && entity.health > 0) {
    _hurtDelay?.owe(entity, later);
    if (seen) seen.later = later;
  }
  if (portSays) tellHurt(entity, dmg, before, entity.health);
  // The TRANSITION, not the state. Firing on every call that finds health at
  // zero means an effect still ticking after the killing round re-presents the
  // screen once per round - the dungeon's version hid that behind an
  // `instanceof DeathScreen` guard in its presenter, which made the guard
  // load-bearing and every future presenter's problem.
  if (wasAlive && entity.health === 0) {
    // F117: `(int)(MaxHealth * 0.1f)` - SetHealth restores a tenth
    // instead of raising OnDeath when a guild answers AvoidDeath.
    // Consulted on the TRANSITION only, like the presenter: once dead,
    // further damage cannot resurrect the question.
    if (_avoidDeathHook?.(entity)) {
      if (seen) seen.mercy = true;
      entity.health = Math.trunc((entity.maxHealth ?? 0) * 0.1);
      surfacePlayer();
      return false;
    }
    hearDeath(entity);   // AUDIT LEGACY: OnDeath's subscribers, before the screen
    _deathPresenter?.(entity);
    return true;
  }
  return false;
}
